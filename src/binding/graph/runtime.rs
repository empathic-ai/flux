//! Shared graph snapshots and one bounded scheduler.
use super::*;
use bevy::ecs::{change_detection::Tick, component::ComponentId, system::SystemState};
use crate::types::CloneValue;
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    sync::Arc,
};

pub(super) type Snapshot = Option<Arc<dyn PartialReflect>>;
type Key = (Entity, String);
type PathKey = BindingPath;
type ReadState = SystemState<(
    Query<'static, 'static, (Entity, All<&'static dyn Reactive>)>,
    Res<'static, DBConfig>,
)>;

pub(super) fn snapshot_copy(value: &Snapshot) -> BindingValue {
    value.as_ref().map(|value| value.as_ref().clone_value())
}
pub(super) fn snapshot_equal(a: &Snapshot, b: &Snapshot) -> Option<bool> {
    match (a, b) {
        (None, None) => Some(true),
        (Some(a), Some(b)) if Arc::ptr_eq(a, b) => Some(true),
        (Some(a), Some(b)) => match a.as_ref().reflect_partial_eq(b.as_ref()) {
            // A type's own comparison, such as a color's, only knows its type,
            // not a dynamic copy of the same value.
            Some(false) => a.as_ref().clone_value().reflect_partial_eq(b.as_ref().clone_value().as_ref()),
            equal => equal,
        },
        _ => Some(false),
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Dependency {
    pub key: Key,
    ticks: Option<(Tick, Tick)>,
    generation: u64,
}

pub(super) struct CachedPath {
    pub value: Snapshot,
    pub version: u64,
    pub route_version: u64,
    pub dependencies: Vec<Dependency>,
    mappings: Vec<(Id, Option<Entity>)>,
    component_demands: Vec<(Id, String)>,
    dirty: bool,
}

/// All that a graph looked at, when it last had nothing left to do. Until one
/// of these is different, it isn't evaluated.
pub(super) struct Rest {
    components: Vec<(Entity, ComponentId, Option<(Tick, Tick)>)>,
    mappings: Vec<(Id, Option<Entity>)>,
}

fn component_ticks(world: &World, entity: Entity, component: ComponentId) -> Option<(Tick, Tick)> {
    let ticks = world.get_entity(entity).ok()?.get_change_ticks_by_id(component)?;
    Some((ticks.added, ticks.changed))
}

impl Rest {
    fn lasts(&self, world: &World, db: &DBConfig) -> bool {
        self.components.iter().all(|(entity, component, ticks)| component_ticks(world, *entity, *component) == *ticks)
            && self.mappings.iter().all(|(id, entity)| db.get_entity(id) == *entity)
    }
}

struct TrackingResolver<'a, 'w, 's> {
    query: &'a Query<'w, 's, (Entity, All<&'static dyn Reactive>)>,
    db: &'a DBConfig,
    dependencies: RefCell<Vec<Dependency>>,
    mappings: RefCell<Vec<(Id, Option<Entity>)>>,
    component_demands: RefCell<Vec<(Id, String)>>,
    generations: &'a HashMap<Key, u64>,
    /// Components by the name that paths have for them.
    types: RefCell<&'a mut HashMap<String, std::any::TypeId>>,
}

impl TrackingResolver<'_, '_, '_> {
    fn ticks(&self, key: &Key) -> Option<(Tick, Tick)> {
        self.query
            .get(key.0)
            .ok()?
            .1
            .iter()
            .find(|value| value.reflect_short_type_path() == key.1)
            .map(|value| (value.added(), value.last_changed()))
    }
}

impl EntityResolver for TrackingResolver<'_, '_, '_> {
    fn get_reactive(
        &self,
        entity: Entity,
        component: &str,
    ) -> Option<(Option<String>, Box<dyn PartialReflect>)> {
        let key = (entity, component.to_owned());
        self.dependencies.borrow_mut().push(Dependency {
            ticks: self.ticks(&key),
            generation: self.generations.get(&key).copied().unwrap_or_default(),
            key,
        });
        self.query
            .get(entity)
            .ok()?
            .1
            .iter()
            .find(|value| value.reflect_short_type_path() == component)
            .map(|value| {
                let mut types = self.types.borrow_mut();
                if !types.contains_key(component) { types.insert(component.to_owned(), value.as_any().type_id()); }
                (None, value.clone_value())
            })
    }
    fn resolve_id(&self, id: &Id) -> Option<Entity> {
        let entity = self.db.get_entity(id);
        self.mappings.borrow_mut().push((id.clone(), entity));
        entity
    }
    fn resolve_record_component(&self, id: &Id, component: &str) -> Option<Entity> {
        let entity = self.resolve_id(id);
        if entity.is_none_or(|entity| self.ticks(&(entity, component.to_owned())).is_none()) {
            self.component_demands.borrow_mut().push((*id, component.to_owned()));
        }
        entity
    }
}

pub(super) struct PathReads {
    state: ReadState,
    paths: HashMap<PathKey, CachedPath>,
    generations: HashMap<Key, u64>,
    types: HashMap<String, std::any::TypeId>,
    revision: u64,
    #[cfg(test)]
    pub walks: usize,
}

impl PathReads {
    fn new(world: &mut World) -> Self {
        Self {
            state: SystemState::new(world),
            paths: HashMap::new(),
            generations: HashMap::new(),
            types: HashMap::new(),
            revision: 0,
            #[cfg(test)]
            walks: 0,
        }
    }

    pub fn read(&mut self, path: &BindingPath, world: &World) -> Result<&CachedPath> {
        ensure!(
            world.contains_resource::<DBConfig>(),
            "Binding path requires DBConfig"
        );
        let (query, db) = self.state.get(world).expect("system parameters were not available");
        let resolver = TrackingResolver {
            query: &query,
            db: &db,
            dependencies: Default::default(),
            mappings: Default::default(),
            component_demands: Default::default(),
            generations: &self.generations,
            types: RefCell::new(&mut self.types),
        };
        let valid = self.paths.get(path).is_some_and(|cached| {
            !cached.dirty
                && cached.dependencies.iter().all(|dep| {
                    resolver.ticks(&dep.key) == dep.ticks
                        && self.generations.get(&dep.key).copied().unwrap_or_default()
                            == dep.generation
                })
                && cached
                    .mappings
                    .iter()
                    .all(|(id, entity)| db.get_entity(id) == *entity)
        });
        if !valid {
            let walked = match resolver.get_reactive(path.entity, &path.component) {
                Some((_, root)) => walk(root, &path.parsed, &resolver),
                None => Ok(None),
            };
            let value: Snapshot = match walked {
                Ok(value) => value.map(Arc::from),
                Err(error) => {
                    drop(resolver);
                    // What comes after an error is new, whatever it is.
                    self.paths.remove(path);
                    return Err(error.into());
                }
            };
            let dependencies = resolver.dependencies.into_inner();
            let mappings = resolver.mappings.into_inner();
            let component_demands = resolver.component_demands.into_inner();
            let old = self.paths.get(path);
            let route_changed = old.is_none_or(|old| {
                old.mappings != mappings
                    || old.value.is_some() != value.is_some()
                    || old.dependencies.len() != dependencies.len()
                    || old.dependencies.iter().zip(&dependencies).any(|(a, b)| {
                        a.key != b.key || a.ticks.map(|t| t.0) != b.ticks.map(|t| t.0)
                    })
            });
            // Versions must not be reused after eviction (e.g. an error/recovery).
            self.revision = self.revision.wrapping_add(1);
            let version = old
                .filter(|old| !route_changed && snapshot_equal(&old.value, &value) == Some(true))
                .map_or(self.revision, |old| old.version);
            let route_version = old
                .filter(|_| !route_changed)
                .map_or(self.revision, |old| old.route_version);
            self.paths.insert(
                path.clone(),
                CachedPath {
                    value,
                    version,
                    route_version,
                    dependencies,
                    mappings,
                    component_demands,
                    dirty: false,
                },
            );
            #[cfg(test)]
            {
                self.walks += 1;
            }
        }
        Ok(&self.paths[path])
    }

    /// What a graph that has just been evaluated waits for, if all it depends
    /// on are paths.
    fn rest(&self, graph: &BindingGraph, world: &World) -> Option<Rest> {
        if !graph.can_rest() { return None; }
        let mut rest = Rest { components: Vec::new(), mappings: Vec::new() };
        for path in graph.paths() {
            let cached = self.paths.get(path).filter(|cached| !cached.dirty)?;
            for dependency in &cached.dependencies {
                let component = world.components().get_id(*self.types.get(&dependency.key.1)?)?;
                if rest.components.iter().any(|(entity, other, _)| (*entity, *other) == (dependency.key.0, component)) { continue; }
                rest.components.push((dependency.key.0, component, component_ticks(world, dependency.key.0, component)));
            }
            rest.mappings.extend(cached.mappings.iter().cloned());
        }
        Some(rest)
    }

    /// Whether the entity has the component a path starts at, but bindings can't see it.
    /// Known in debug builds.
    pub fn is_not_reactive(&self, path: &BindingPath, world: &World) -> bool {
        if self.types.contains_key(&path.component) { return false; }
        crate::binding::__macro_support::named(&path.component).is_some_and(|component| world.get_entity(path.entity).is_ok_and(|entity| entity.contains_type_id(component)))
    }
    pub fn invalidate(&mut self, dependencies: &[Dependency]) {
        for dependency in dependencies {
            let generation = self.generations.entry(dependency.key.clone()).or_default();
            *generation = generation.wrapping_add(1);
        }
    }
    pub fn invalidate_all(&mut self) {
        for cached in self.paths.values_mut() {
            cached.dirty = true;
        }
    }
    pub fn dependency_keys(&self) -> HashSet<Key> {
        self.paths
            .values()
            .flat_map(|path| path.dependencies.iter().map(|dep| dep.key.clone()))
            .collect()
    }
    fn dependencies(&self, path: &BindingPath) -> Vec<Key> {
        self.paths
            .get(path)
            .map(|cached| {
                cached
                    .dependencies
                    .iter()
                    .map(|dep| dep.key.clone())
                    .collect()
            })
            .unwrap_or_else(|| vec![(path.entity, path.component.clone())])
    }
}

impl BindingGraph {
    pub(super) fn change_driven(&self) -> bool {
        self.links.is_empty()
            && self.nodes.iter().all(|node| node.system.is_none())
            && self
                .sinks
                .iter()
                .all(|sink| sink.policy == BindingWritePolicy::OnSourceChange)
    }

    /// Whether nothing but its paths decides what it does.
    fn can_rest(&self) -> bool { self.links.is_empty() && self.nodes.iter().all(|node| node.pure) }

    /// The paths it reads and those it writes.
    fn paths(&self) -> impl Iterator<Item = &BindingPath> {
        self.nodes.iter().filter_map(|node| node.source_path.as_ref()).chain(self.sinks.iter().map(|sink| &sink.target_path))
    }
}

/// Which graphs read a component, and which write to it.
#[derive(Default)]
struct Dependents { readers: HashMap<Key, HashSet<usize>>, writers: HashMap<Key, HashSet<usize>> }

impl Dependents {
    fn note(&mut self, index: usize, graph: &BindingGraph, reads: &PathReads) {
        for path in graph.nodes.iter().filter_map(|node| node.source_path.as_ref()) {
            for key in reads.dependencies(path) { self.readers.entry(key).or_default().insert(index); }
        }
        for sink in &graph.sinks {
            for key in reads.dependencies(&sink.target_path) { self.writers.entry(key).or_default().insert(index); }
        }
    }
}

/// Evaluates the graphs that have something to do. All others only have the
/// change ticks of what they depend on compared.
pub fn evaluate_binding_graphs(world: &mut World) {
    world.init_resource::<BindingGraphs>();
    if world.resource::<BindingGraphs>().runtime.is_none() {
        let reads = PathReads::new(world);
        world.resource_mut::<BindingGraphs>().runtime = Some(reads);
    }
    world.resource_scope(|world, mut graphs: Mut<BindingGraphs>| {
        let count = graphs.graphs.len();
        graphs.graphs.retain(|graph| world.get_entity(graph.owner).is_ok());
        let changed_graphs = std::mem::take(&mut graphs.changed) || graphs.graphs.len() != count;
        let mut reads = graphs.runtime.take().unwrap();
        let count = graphs.graphs.len();
        // Most of the time, this is all there is to do.
        if let Some(db) = world.get_resource::<DBConfig>() {
            for owned in &mut graphs.graphs {
                if owned.rest.as_ref().is_some_and(|rest| !rest.lasts(world, db)) { owned.rest = None; }
            }
        }
        // Which graphs use what. Only needed once something is written.
        let mut dependents: Option<Dependents> = None;
        // Settle direct deliveries before ECS computations consume their inputs.
        let awake = |index: &usize| graphs.graphs[*index].rest.is_none();
        let mut queue: VecDeque<usize> = (0..count).filter(awake)
            .filter(|&index| graphs.graphs[index].graph.change_driven())
            .chain((0..count).filter(awake).filter(|&index| !graphs.graphs[index].graph.change_driven()))
            .collect();
        let mut queued = vec![false; count];
        for &index in &queue { queued[index] = true; }
        let mut ran = vec![false; count];
        // Give each graph its own share: one cycle must not starve unrelated work.
        let limit = (1024 / count.max(1)).max(64);
        let mut visits = vec![0_usize; count];
        while let Some(index) = queue.pop_front() {
            queued[index] = false;
            if visits[index] == limit {
                let message = "Binding cascade exceeded its work budget (possible cycle)";
                if graphs.graphs[index].error.as_deref() != Some(message) {
                    tracing::warn!(owner = ?graphs.graphs[index].owner, "{message}");
                }
                graphs.graphs[index].error = Some(message.into());
                continue;
            }
            visits[index] += 1;
            let owned = &mut graphs.graphs[index];
            if ran[index] && !owned.graph.change_driven() {
                continue;
            }
            ran[index] = true;
            let mut changed = HashSet::new();
            let error = owned
                .graph
                .evaluate(world, &mut reads, &mut changed)
                .err()
                .map(|e| e.to_string());
            if error != owned.error {
                if let Some(error) = &error {
                    tracing::warn!(owner = ?owned.owner, %error, "Binding graph failed");
                }
            }
            // After a write, it looks once more next time.
            owned.rest = if error.is_none() && changed.is_empty() { reads.rest(&owned.graph, world) } else { None };
            owned.error = error;
            match &mut dependents {
                Some(dependents) => dependents.note(index, &owned.graph, &reads),
                None if changed.is_empty() => continue,
                None => {
                    let all = dependents.insert(Dependents::default());
                    for (index, owned) in graphs.graphs.iter().enumerate() { all.note(index, &owned.graph, &reads); }
                }
            }
            let Some(dependents) = &dependents else { continue };
            for key in changed {
                // Two writes can share a tick, so ticks alone don't wake these.
                for &other in dependents.writers.get(&key).into_iter().flatten() { graphs.graphs[other].rest = None; }
                for &dependent in dependents.readers.get(&key).into_iter().flatten() {
                    graphs.graphs[dependent].rest = None;
                    if queued[dependent] { continue; }
                    if graphs.graphs[dependent].graph.change_driven() {
                        queued[dependent] = true;
                        queue.push_front(dependent);
                    } else if !ran[dependent] {
                        queued[dependent] = true;
                        queue.push_back(dependent);
                    }
                }
            }
        }
        if changed_graphs {
            let used: HashSet<&BindingPath> = graphs.graphs.iter().flat_map(|owned| owned.graph.paths()).collect();
            reads.paths.retain(|path, _| used.contains(path));
        }
        #[cfg(feature = "client")]
        if world.contains_resource::<crate::prelude::Session>() {
            let missing: HashSet<(Id, String)> = reads.paths.values()
                .flat_map(|cached| cached.component_demands.iter().cloned())
                .filter(|(id, _)| *id != Id::nil())
                .collect();
            if !missing.is_empty() {
                let mut state = SystemState::<(ResMut<DBConfig>, Commands)>::new(world);
                let (mut database, mut commands) = state.get_mut(world).expect("system parameters were not available");
                for (id, component) in missing {
                    crate::binding::load_record_component(id, component, &mut database, &mut commands);
                }
                state.apply(world);
            }
        }
        if changed_graphs || reads.generations.len() > 4 * reads.paths.len() {
            let live = reads.dependency_keys();
            reads.generations.retain(|key, _| live.contains(key));
        }
        graphs.runtime = Some(reads);
    });
}
