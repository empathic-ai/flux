use bevy::{
    ecs::{
        component::Mutable,
        system::{EntityCommands, RunSystemOnce, SystemId},
    },
    prelude::*,
    reflect::ReflectKind,
    utils::default,
};
use bevy_reflect::list::DynamicList;
//use bevy_cobweb_ui::prelude::*;
//use bevy_cobweb::prelude::*;

use crate::prelude::*;
use crate::elements::Button;
use common::prelude::*;
use nameof::{name_of, name_of_type};

use anyhow::Result;

pub struct EntityBuilder<'a> {
    entity_commands: EntityCommands<'a>,
    //custom_steps: Vec<Box<dyn Fn(&mut EntityCommands) + 'a>>, // Store closures for custom steps
}

impl<'a> EntityBuilder<'a> {
    pub fn new(parent: EntityCommands<'a>) -> Self {
        Self {
            entity_commands: parent,
            //custom_steps: Vec::new(),
        }
    }

    pub fn from(parent: &'a mut bevy::prelude::ChildSpawnerCommands<'_>) -> Self {
        let entity_commands: EntityCommands<'_> = parent.spawn_empty();

        Self {
            entity_commands: entity_commands,
            //custom_steps: Vec::new(),
        }
    }
}

impl<'a> Builder<'a> for EntityBuilder<'a> {
    fn get_commands(&mut self) -> &mut EntityCommands<'a> {
        &mut self.entity_commands
    }
}

/*
impl<'a> UiReactEntityCommandsExt for EntityBuilder<'a> {
    fn insert_reactive<T: ReactComponent>(&mut self, component: T) -> &mut Self {
        self.get_commands().insert_reactive(component);
        self
    }

    fn on_event<T: Send + Sync + 'static>(&mut self) -> OnEventExt<'_, T> {
        todo!()
    }

    fn despawn_on_event<T: Send + Sync + 'static>(&mut self) -> &mut Self {
        todo!()
    }

    fn despawn_on_broadcast<T: Send + Sync + 'static>(&mut self) -> &mut Self {
        todo!()
    }

    fn update_on<M, C, T, R>(&mut self, triggers: T, reactor: R) -> &mut Self
    where
        C: IntoSystem<(), (), M> + Send + Sync + 'static,
        T: ReactionTriggerBundle,
        R: FnOnce(Entity) -> C {
        self.get_commands().update_on(triggers, reactor);
        self
    }

    fn update<M, C: IntoSystem<UpdateId, (), M> + Send + Sync + 'static>(&mut self, reactor: C) -> &mut Self {
        todo!()
    }

    fn modify(&mut self, callback: impl FnMut(EntityCommands) + Send + Sync + 'static) -> &mut Self {
        todo!()
    }
}*/

// + UiReactEntityCommandsExt
pub trait BaseBuilder<'a>: Builder<'a> {
    fn dynamic_view(&mut self, prompt: String) -> &mut Self {
        self.insert(DynamicView { prompt: prompt })
    }

    fn stylized_image(&mut self, is_horizontal: bool, color: Color, image: &str) -> &mut Self {
        if is_horizontal {
            self.get_commands().insert(WidthLessThan {
                is_visible: false,
                width: 600.0,
            });
        } else {
            self.get_commands().insert(HideOnHeightLessThan(800.0));
        }
        self.insert((
            Control {
                is_visible: true,
                //ExpandHeight: true,
                fixed_height: 300.0,
                fixed_width: 300.0,
                BorderRadius: if is_horizontal {
                    Vec4::new(SMALL_SPACE, SMALL_SPACE, 0.0, 0.0)
                } else {
                    Vec4::new(0.0, SMALL_SPACE, SMALL_SPACE, 0.0)
                },
                Padding: Vec4::splat(10.0),
                ..default()
            },
            Container { ..default() },
            VList {
                spacing: SMALL_SPACE,
                ..default()
            },
            BackgroundColor(color),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Control {
                        expand_width: true,
                        expand_height: true,
                        //FixedWidth: 285.0,
                        //fixed_height: 285.0,
                        BorderRadius: Vec4::splat(5.0),
                        ..default()
                    },
                    ImageRect {
                        image: image.to_string(),
                        ..default()
                    },
                ))
                .id();
        })
    }

    fn on_click_event<E: Message + std::clone::Clone>(&mut self, event: E) -> &mut Self {
        self.on_click(move |In(entity), mut commands: Commands| {
            //move |command| {
            let event = event.clone();
            commands.queue(move |world: &mut World| {
                log("Sending click event!");
                world.write_message(event);
            });
            Ok(())
        })
    }

    fn by_empathic_title(&mut self, brightness: f32, size: f32) -> &mut Self {
        self.expand_width()
            .h_list()
            .padding(Vec4::splat(HALF_SMALL_SPACE * size))
            .with_children(|parent| {
                //parent.child().label("by".to_string(), DEFAULT_FONT_SIZE*size, Color::srgb(brightness, brightness, brightness), Anchor::MiddleLeft, true);
                //parent.child().fixed_width(7.5*size);
                parent
                    .child()
                    .insert((ImageRect {
                        image: "assets/icons/Empathic Title.webp".to_string(),
                        brightness: brightness,
                        ..default()
                    },))
                    .fixed_width(120.0 * size)
                    .fixed_height(DEFAULT_FONT_SIZE * size); //.expand_height();
            })
    }
    /*
    fn update_on<M, C, T, R>(&mut self, triggers: T, reactor: R) -> &mut Self
    where
        C: IntoSystem<(), (), M> + Send + Sync + 'static,
        T: ReactionTriggerBundle,
        R: FnOnce(Entity) -> C {
        self.get_commands().update_on(triggers, reactor);
        self
    } */

    fn on_click<S, SM>(&mut self, on_click: S) -> &mut Self
    where
        S: EntitySys<SM>,
    {
        let id = self.id();
        let callback = EntityFunc::new(&mut self.get_commands().commands(), on_click);

        self.on_click_with_func(callback)
    }

    fn on_click_with<S, SM>(&mut self, on_click: S) -> &mut Self
    where
        S: EntitySys<SM>,
    {
        let id = self.id();
        let callback = EntityFunc::new(&mut self.get_commands().commands(), on_click);

        self.on_click_with_func(callback)
    }

    /*
    fn on_click_with<T, S, SM, Marker>(
        &mut self,
        source: impl IntoComponentBindingPath<Value = T>,
        system: S,
    ) -> &mut Self
    where
        T: Reflect + FromReflect + Clone + PartialEq + Send + Sync + 'static,
        S: ValueSys<T, SM> + IntoSystem<In<T>, Result<()>, Marker> + Send + Sync + 'static,
        //S::System: ReadOnlySystem,
    {
        let owner = self.id();
        let source = source.into_component_binding_path();

        self.get_commands()
            .commands()
            .queue(move |world: &mut World| -> bevy::prelude::Result {
                install_change_binding(
                    world,
                    owner,
                    source?.at(owner),
                    system,
                )?;

                Ok(())
            });

        self
    }
    */

    fn on_click_with_func(&mut self, func: EntityFunc) -> &mut Self {
        self.upsert(|comp: &mut Button| {}).insert(OnClick { func })
    }

    fn on_submit(&mut self, on_submit: SubmitFunc) -> &mut Self {
        self.insert(OnSubmit { func: on_submit })
    }

    fn bind<T: Default + Reflect + Component>(&mut self) -> &mut Self {
        self.insert(T::default())
        //AutoBindable {
        //    value: Box::<T>::new(Default::default())
        //}
        //)
    }

    fn bindable<T: Default + Reflect>(&mut self, value: T) -> &mut Self {
        self.insert((AutoBindable {
            value: Box::<T>::new(value),
        },))
    }

    fn reactive_view<T: PartialReflect>(&mut self, value: T) -> &mut Self {
        self.insert((ReactiveView {
            value: Dynamic::new(&value),
        },))
    }

    fn bind_property_with_func(
        &mut self,
        entity: Option<Entity>,
        property_name: &str,
        entity_func: SetPropertyFunc,
    ) -> &mut Self {
        self.insert(AutoBindableProperty {
            entity: entity,
            component_name: "*".to_string(),
            property_path: Some(property_name.to_string()),
            entity_func: Some(entity_func),
        })
    }

    fn panel_dark_image_button(&mut self, image: String) -> &mut Self {
        self.panel().h_list().with_children(|parent| {
            parent.child().dark_image_button(image);
        })
    }

    fn panel(&mut self) -> &mut Self {
        self.insert((
            Control {
                Padding: Vec4::splat(SMALL_SPACE),
                BorderRadius: Vec4::splat(SMALL_SPACE),
                is_visible: true,
                ..default()
            },
            Shadow {},
            BackgroundColor(Color::WHITE),
        ))
    }

    fn queue_builder_binding(&mut self, source: Result<BindingPath>, target: Result<BindingPath>) {
        queue_builder_binding(&mut self.get_commands().commands(), source, target);
    }

    /*
    fn bind_self_property(&mut self, source_component_name: &str, source_property_path: &str, target_component_name: &str, target_property_path: &str) -> &mut Self {
        let id = self.id().clone();
        self.bind_component_property(id, source_component_name, source_property_path, target_component_name, target_property_path)
    }

    fn bind_component_property(&mut self, entity: Entity, source_component_name: &str, source_property_path: &str, target_component_name: &str, target_property_path: &str) -> &mut Self {
        let source = BindingPath::new(entity, source_component_name, Some(source_property_path));
        let target = BindingPath::new(self.id(), target_component_name, Some(target_property_path));
        self.queue_builder_binding(source, target);
        self
    }*/

    /// Bind a path or lazy expression to a property on this entity.
    /// Both use BindingGraphPlugin: paths deliver changes, expressions maintain results.
    fn bind_from(
        &mut self,
        source: impl IntoBindingExpr,
        target: impl IntoComponentBindingPath,
    ) -> &mut Self {
        if let Err(error) = self.try_bind_from(source, target) {
            self.get_commands()
                .commands()
                .queue(move |_: &mut World| -> bevy::prelude::Result { Err(error.into()) });
        }
        self
    }

    /// Return construction errors immediately. Installation and evaluation errors
    /// still use Bevy's command handler and graph diagnostics respectively.
    fn try_bind_from(
        &mut self,
        source: impl IntoBindingExpr,
        target: impl IntoComponentBindingPath,
    ) -> BindingResult<&mut Self> {
        let owner = self.id();
        let graph = source
            .into_binding_expr()
            .prepare(target.into_component_binding_path()?.at(owner))?;
        self.get_commands().commands().bind_graph(owner, graph);
        Ok(self)
    }

    /// Bind a computed node using BindingGraphPlugin's explicit runtime.
    /// Like expression-based bind_from, this refreshes every graph evaluation.
    fn bind_node(
        &mut self,
        mut graph: BindingGraph,
        node: BindingNode,
        target: impl IntoComponentBindingPath,
    ) -> BindingResult<&mut Self> {
        let owner = self.id();
        graph.bind(node, target.into_component_binding_path()?.at(owner))?;
        self.get_commands().commands().bind_graph(owner, graph);
        Ok(self)
    }

    /// Checked list source with the existing row construction and list renderer.
    fn bind_list_from<S, SM>(
        &mut self,
        source: impl IntoBindingExpr,
        create_entity_system: S,
    ) -> &mut Self
    where
        S: EntitySys<SM>,
    {
        if let Err(error) = self.try_bind_list_from(source, create_entity_system) {
            self.get_commands()
                .commands()
                .queue(move |_: &mut World| -> bevy::prelude::Result { Err(error.into()) });
        }
        self
    }

    /// Like `bind_list_from`, for items that change. `key` says which item is
    /// which: its row stays, and `ReactiveView.value` gets the new value, so
    /// bind what the row shows to that.
    fn bind_keyed_list_from<T, K, S, SM>(
        &mut self,
        source: impl IntoBindingExpr<Value = Vec<T>>,
        key: impl Fn(&T) -> K + Send + Sync + 'static,
        create_entity_system: S,
    ) -> &mut Self
    where
        T: FromReflect,
        K: std::hash::Hash,
        S: EntitySys<SM>,
    {
        let key: ListKey = std::sync::Arc::new(move |item| {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::hash::DefaultHasher::new();
            key(&T::from_reflect(item)?).hash(&mut hasher);
            Some(hasher.finish())
        });
        self.bind_list_from(source, create_entity_system);
        self.get_commands().queue(move |mut list: EntityWorldMut| {
            if let Some(mut list) = list.get_mut::<ReactiveListView>() { list.key = Some(key); }
        });
        self
    }

    /// A row for each item of a list, drawn once: what it binds of the item
    /// stays up to date, and it moves with the item.
    ///
    /// ```ignore
    /// parent.child().v_list().rows(path!(page, ChatList.chats), |row, chat| {
    ///     row.label(..).bind_from(chat.title, component_path!(TextLabel.text));
    /// });
    /// ```
    fn rows<T>(
        &mut self,
        source: impl IntoBindingExpr<Value = Vec<T>>,
        draw: impl Fn(&mut EntityBuilder, T::Live) + Send + Sync + 'static,
    ) -> &mut Self
    where
        T: Keyed + FromReflect,
    {
        self.bind_keyed_list_from(source, T::key, move |In(row): In<Entity>, items: Query<&ReactiveView>, mut commands: Commands| -> Result<()> {
            let item = T::from_reflect(items.get(row)?.value.as_ref()).ok_or_else(|| anyhow::anyhow!("The item of a row isn't what the list says"))?;
            let live = item.live(&FieldsAt::row(row))?;
            draw(commands.entity(row).builder().insert(Control::default()), live);
            Ok(())
        })
    }

    /// Keep what a screen shows on this entity, and draw it from there. Its
    /// fields can be bound by name; to change what is shown, change the
    /// component.
    ///
    /// ```ignore
    /// parent.child().v_list().shows(ChatList::of(&state), |parent, list| {
    ///     parent.child().v_list().while_any(&list.chats).rows(&list.chats, |row, chat| { .. });
    /// });
    /// ```
    fn shows<T: Component + Reflect + bevy::reflect::TypePath + Reactive + Fields>(&mut self, shown: T, draw: impl FnOnce(&mut ChildSpawnerCommands<'_>, T::Live)) -> &mut Self {
        match shown.live(&FieldsAt::component::<T>(self.id())) {
            Ok(live) => self.insert(shown).with_children(|parent| draw(parent, live)),
            Err(error) => {
                self.get_commands().commands().queue(move |_: &mut World| -> bevy::prelude::Result { Err(error.into()) });
                self
            }
        }
    }

    /// Shown while a list, or words, have something in them.
    fn while_any<T: HasAny + FromReflect>(&mut self, of: impl IntoBindingExpr<Value = T>) -> &mut Self {
        self.shown_while(process((of,), |of: T| Ok(of.has_any())))
    }

    /// Shown while a list, or words, have nothing in them.
    fn while_none<T: HasAny + FromReflect>(&mut self, of: impl IntoBindingExpr<Value = T>) -> &mut Self {
        self.shown_while(process((of,), |of: T| Ok(!of.has_any())))
    }

    /// Shown while something is so.
    fn shown_while(&mut self, is_so: impl IntoBindingExpr<Value = bool>) -> &mut Self {
        self.is_visible(false).bind_from(is_so, component_path!(Control.is_visible))
    }

    fn on_change<T, S, SM, Marker>(
        &mut self,
        source: impl IntoComponentBindingPath<Value = T>,
        system: S,
    ) -> &mut Self
    where
        T: Reflect + FromReflect + Clone + PartialEq + Send + Sync + 'static,
        S: ValueSys<T, SM> + IntoSystem<In<T>, Result<()>, Marker> + Send + Sync + 'static,
        //S::System: ReadOnlySystem,
    {
        let owner = self.id();
        let source = source.into_component_binding_path();

        self.get_commands()
            .commands()
            .queue(move |world: &mut World| -> bevy::prelude::Result {
                install_change_binding(world, owner, source?.at(owner), system)?;

                Ok(())
            });

        self
    }

    /// Fallible list attachment. Invalid expressions do not insert a list or
    /// register its row callback.
    fn try_bind_list_from<S, SM>(
        &mut self,
        source: impl IntoBindingExpr,
        create_entity_system: S,
    ) -> BindingResult<&mut Self>
    where
        S: EntitySys<SM>,
    {
        use bevy::reflect::list::List;
        let owner = self.id();
        let graph = source
            .into_binding_expr()
            .prepare(path!(owner, ReactiveListView.value)?)?;
        let create_entity_func =
            EntityFunc::new(&mut self.get_commands().commands(), create_entity_system);
        self.insert(ReactiveListView {
            value: Vec::<()>::new().to_dynamic_list().expect(REFLECT_CLONE_FAILED),
            create_entity_func: Some(create_entity_func),
            key: None,
        });
        self.get_commands().commands().bind_graph(owner, graph);
        Ok(self)
    }

    /// Bind a map snapshot. Each callback receives a row with `ReactiveMapKey`
    /// and `ReactiveView`, populated before the callback runs.
    fn bind_map_from<S, SM>(
        &mut self,
        source: impl IntoBindingExpr,
        create_entity_system: S,
    ) -> &mut Self
    where
        S: EntitySys<SM>,
    {
        if let Err(error) = self.try_bind_map_from(source, create_entity_system) {
            self.get_commands()
                .commands()
                .queue(move |_: &mut World| -> bevy::prelude::Result { Err(error.into()) });
        }
        self
    }

    /// Invalid expressions do not insert a map or register its callback.
    fn try_bind_map_from<S, SM>(
        &mut self,
        source: impl IntoBindingExpr,
        create_entity_system: S,
    ) -> BindingResult<&mut Self>
    where
        S: EntitySys<SM>,
    {
        let owner = self.id();
        let graph = source
            .into_binding_expr()
            .prepare(path!(owner, ReactiveMapView.value)?)?;
        let create_entity_func =
            EntityFunc::new(&mut self.get_commands().commands(), create_entity_system);
        self.insert(ReactiveMapView {
            value: bevy::reflect::map::DynamicMap::default(),
            create_entity_func: Some(create_entity_func),
        });
        self.get_commands().commands().bind_graph(owner, graph);
        Ok(self)
    }

    /// Bind an explicit computed map node.
    fn bind_map_node<S, SM>(
        &mut self,
        mut graph: BindingGraph,
        node: BindingNode,
        create_entity_system: S,
    ) -> BindingResult<&mut Self>
    where
        S: EntitySys<SM>,
    {
        let owner = self.id();
        graph.bind(node, path!(owner, ReactiveMapView.value)?)?;
        let create_entity_func =
            EntityFunc::new(&mut self.get_commands().commands(), create_entity_system);
        self.insert(ReactiveMapView {
            value: bevy::reflect::map::DynamicMap::default(),
            create_entity_func: Some(create_entity_func),
        });
        self.get_commands().commands().bind_graph(owner, graph);
        Ok(self)
    }

    /// String-path counterpart to `bind_map_from`, matching `bind_list`.
    fn bind_map<S, SM>(
        &mut self,
        entity: Entity,
        component_name: &str,
        property_name: &str,
        create_entity_system: S,
    ) -> &mut Self
    where
        S: EntitySys<SM>,
    {
        self.bind_map_from(
            BindingPath::new(entity, component_name, Some(property_name)),
            create_entity_system,
        )
    }

    /// Collection editing with explicit identity and write policy. Requires EditBindingPlugin.
    /// The renderer receives EditSession<A::Item> and EditStatus on each row.
    fn bind_editable_list_from<A, S, SM>(
        &mut self,
        source: impl IntoBindingPath,
        adapter: A,
        policy: EditPolicy,
        render: S,
    ) -> &mut Self
    where
        A: EditCollection,
        S: EntitySys<SM>,
    {
        self.bind_validated_editable_list_from(source, adapter, policy, |_| true, render)
    }

    /// Like bind_editable_list_from, with a pure validator checked before committing.
    fn bind_validated_editable_list_from<A, S, SM>(
        &mut self,
        source: impl IntoBindingPath,
        adapter: A,
        policy: EditPolicy,
        validate: impl Fn(&A::Item) -> bool + Send + Sync + 'static,
        render: S,
    ) -> &mut Self
    where
        A: EditCollection,
        S: EntitySys<SM>,
    {
        let owner = self.id();
        let source = source.into_binding_path();
        let render = EditRenderer::new(render);
        self.get_commands()
            .commands()
            .queue(move |world: &mut World| -> bevy::prelude::Result {
                install_edit_binding(world, owner, source?, adapter, policy, render, validate)?;
                Ok(())
            });
        self
    }

    /// Read-only text presentation with browser input enforcement.
    fn bind_read_only_input_from(&mut self, source: impl IntoBindingPath) -> &mut Self {
        self.get_commands()
            .entry::<InputField>()
            .and_modify(|mut input| input.read_only = true);
        self.bind_from(source, component_path!(InputField.text))
    }

    /// Edit one scalar or form through the same lifecycle as collection rows.
    fn bind_edit_from<T, S, SM>(
        &mut self,
        source: impl IntoBindingPath,
        policy: EditPolicy,
        render: S,
    ) -> &mut Self
    where
        T: Reflect + FromReflect + Clone + PartialEq,
        S: EntitySys<SM>,
    {
        self.bind_editable_list_from(source, EditValue::<T>::default(), policy, render)
    }

    /// Connect this InputField to a field of an edit session; manual editors require begin().
    fn bind_edit_input<T: Clone + Send + Sync + 'static>(
        &mut self,
        session: Entity,
        get: impl Fn(&T) -> String + Send + Sync + 'static,
        set: impl Fn(&mut T, String) + Send + Sync + 'static,
    ) -> &mut Self {
        let input = self.id();
        self.get_commands()
            .commands()
            .queue(move |world: &mut World| -> bevy::prelude::Result {
                install_edit_input(world, input, session, get, set)?;
                Ok(())
            });
        self
    }

    /// Fallible text conversion preserves invalid input and blocks the session's Save.
    fn bind_edit_input_try<T: Clone + Send + Sync + 'static>(
        &mut self,
        session: Entity,
        get: impl Fn(&T) -> String + Send + Sync + 'static,
        set: impl Fn(&mut T, String) -> std::result::Result<(), EditError> + Send + Sync + 'static,
    ) -> &mut Self {
        let input = self.id();
        self.get_commands()
            .commands()
            .queue(move |world: &mut World| -> bevy::prelude::Result {
                install_edit_input_try(world, input, session, get, set)?;
                Ok(())
            });
        self
    }

    /// Computed list source; row callbacks and ReactiveListView remain unchanged.
    fn bind_list_node<S, SM>(
        &mut self,
        mut graph: BindingGraph,
        node: BindingNode,
        create_entity_system: S,
    ) -> BindingResult<&mut Self>
    where
        S: EntitySys<SM>,
    {
        use bevy::reflect::list::List;
        let owner = self.id();
        graph.bind(node, path!(owner, ReactiveListView.value)?)?;
        let create_entity_func =
            EntityFunc::new(&mut self.get_commands().commands(), create_entity_system);
        self.insert(ReactiveListView {
            value: Vec::<()>::new().to_dynamic_list().expect(REFLECT_CLONE_FAILED),
            create_entity_func: Some(create_entity_func),
            key: None,
        });
        self.get_commands().commands().bind_graph(owner, graph);
        Ok(self)
    }

    // TODO: Remove and replace with code to automatically apply bind_from based on source type and this entity's components, or just remove
    fn bind_property(&mut self, entity: Option<Entity>, property_name: &str) -> &mut Self {
        self.insert(AutoBindableProperty {
            entity: entity,
            component_name: "*".to_string(),
            property_path: Some(property_name.to_string()),
            entity_func: None,
        })
    }

    fn bind_path(&mut self, path: Vec<&str>, entity_func: SetPropertyFunc) -> &mut Self {
        self.insert(PropertyBinder {
            property_path_parts: path.iter().map(|x| x.to_string()).collect(),
            property_entities: vec![],
            entity_func: Some(entity_func),
        })
    }

    fn bind_list<S, SM>(
        &mut self,
        source: impl IntoBindingExpr,
        create_entity_system: S,
    ) -> &mut Self
    where
        S: EntitySys<SM>,
    {
        use bevy::reflect::list::List;

        let create_entity_func =
            EntityFunc::new(&mut self.get_commands().commands(), create_entity_system);

        self.insert(ReactiveListView {
            value: Vec::<()>::new().to_dynamic_list().expect(REFLECT_CLONE_FAILED),
            create_entity_func: Some(create_entity_func),
            key: None,
        });

        self.bind_from(source, component_path!(ReactiveListView.value))
        /*
        self.insert(
            AutoBindableList {
                entity: source_entity,
                property_name: property_name.to_string(),
                create_entity: Some(create_entity_func)
            }
        )*/
    }
    /*
        pub fn with_children_builder<F>(mut self, f: F) -> Self
        where
            F: FnOnce(&'a mut EntityChildSpawnerCommands<'w, 's, '_>),
        {
            self.entity_commands.with_children(|parent: &'a mut ChildSpawnerCommands<'w, 's, '_>| {
                let mut child_builder: EntityChildSpawnerCommands<'w, 's, '_> = EntityChildSpawnerCommands::new(parent);
                f(&mut child_builder);
            });

            self
        }
    */

    fn router(&mut self) -> &mut Self {
        self.insert(Router { ..default() })
    }

    fn large_space(&mut self, image: String) -> &mut Self {
        self.insert((
            Control {
                fixed_width: MEDIUM_LARGE,
                fixed_height: MEDIUM_LARGE,
                BorderRadius: Vec4::splat(10.0),
                ..default()
            },
            ImageRect { image, ..default() },
            Button { ..default() },
            InteractState { ..default() }, //Shadow {}
        ))
        .rounded()
        .scale_on_hover()
        .on_click(
            |In(entity), mut commands: Commands| Ok(()), //CommandFunc::new(move |commands: &mut Commands| {
                                                         //bevy_web::set_route("lobby".to_string());
                                                         //})
        )
    }

    fn scale_on_hover(&mut self) -> &mut Self {
        let entity = self.id();
        self.upsert(|comp: &mut Button| {})
            .upsert(|comp: &mut InteractState| {})
            .bind_property_with_func(
                Some(entity),
                "is_hovering",
                SetPropertyFunc::new(move |commands, _entity, reflect| {
                    if let Ok(value) = reflect.downcast::<bool>() {
                        commands
                            .entity(entity)
                            .builder()
                            .upsert(move |comp: &mut Transform| {
                                comp.scale = Vec3::ONE * if *value { 1.005 } else { 0.995 }
                            });
                    }
                }),
            )
    }

    // TODO: Rework to select multiple objects in a list and run actions on them
    // CSS: outline: darkorange, ouline-width: 4px, outline-style: solid

    fn selectable(&mut self) -> &mut Self {
        let entity = self.id();
        self.upsert(|comp: &mut Button| {})
            .upsert(|comp: &mut InteractState| {})
            .bind_property_with_func(
                Some(entity),
                "is_clicking",
                SetPropertyFunc::new(move |commands, _entity, reflect| {
                    if let Ok(value) = reflect.downcast::<bool>() {
                        commands
                            .entity(entity)
                            .builder()
                            .upsert(move |comp: &mut Transform| {
                                comp.scale = Vec3::ONE * if *value { 1.005 } else { 0.995 };
                            });
                    }
                }),
            )
    }

    fn mini_group(&mut self) -> &mut Self {
        self.insert((
            Control {
                fixed_width: MEDIUM_LARGE,
                fixed_height: MEDIUM_LARGE,
                BorderRadius: Vec4::splat(10.0),
                ..default()
            },
            Container {},
            HList {
                wrapped: true,
                ..default()
            },
            Shadow {},
            Button { ..default() },
        ))
        .with_children(|parent| {
            parent.child().mini_group_avatar_image(
                "assets/avatars/Taby/Default.png".to_string(),
                Vec4::new(0.0, 10.0, 0.0, 0.0),
            );
            parent.child().mini_group_avatar_image(
                "assets/avatars/Taby/Chef.png".to_string(),
                Vec4::new(0.0, 0.0, 10.0, 0.0),
            );
            parent.child().mini_group_avatar_image(
                "assets/avatars/Taby/Chef.png".to_string(),
                Vec4::new(10.0, 0.0, 0.0, 0.0),
            );
            parent.child().mini_group_avatar_image(
                "assets/avatars/Taby/Wizard.png".to_string(),
                Vec4::new(0.0, 0.0, 0.0, 10.0),
            );
        })
    }

    fn mini_group_avatar_image(&mut self, image: String, border_radius: Vec4) -> &mut Self {
        self.insert((
            Control {
                fixed_width: MEDIUM_LARGE / 2.0,
                fixed_height: MEDIUM_LARGE / 2.0,
                BorderRadius: border_radius,
                ..default()
            },
            ImageRect { image, ..default() },
        ))
    }

    fn mini_image(&mut self, image: String) -> &mut Self {
        self.image(image).fixed_size(MEDIUM_LARGE / 2.0)
    }

    fn medium_image(&mut self, image: String) -> &mut Self {
        self.image(image).fixed_size(MEDIUM_LARGE / 1.5)
    }

    fn large_image(&mut self, image: String) -> &mut Self {
        self.image(image).fixed_size(MEDIUM_LARGE)
    }

    fn image(&mut self, image: String) -> &mut Self {
        self.insert((ImageRect { image, ..default() },))
    }

    /// An icon from the project's set ([`crate::icons`]), `size` px square,
    /// tinted to `color` (legacy PNG overrides keep their own colours).
    fn icon_image(&mut self, icon: crate::icons::Icon, style: crate::icons::IconStyle, size: f32, color: Color) -> &mut Self {
        let tint = icon.tintable().then_some(color);
        self.insert((ImageRect { image: icon.path(style), tint, ..default() },)).fixed_size(size)
    }

    /// Build children once, when this control and all its ancestors are visible.
    /// Keep visibility bindings and root state outside this closure.
    fn lazy_children<F>(&mut self, f: F) -> &mut Self
    where
        F: FnOnce(&mut ChildSpawnerCommands<'_>) + Send + Sync + 'static,
    {
        self.lazy_entity_children(move |_, parent| f(parent))
    }

    /// Like `lazy_children`, with the stable root entity available to bindings.
    fn lazy_entity_children<F>(&mut self, f: F) -> &mut Self
    where
        F: FnOnce(Entity, &mut ChildSpawnerCommands<'_>) + Send + Sync + 'static,
    {
        self.upsert(move |pending: &mut LazyView| pending.append(LazyView::new(f)))
    }

    fn entity_with_children<F>(&mut self, f: F) -> &mut Self
    where
        F: FnOnce(Entity, &mut ChildSpawnerCommands<'_>),
    {
        let entity = self.get_commands().id();
        self.get_commands()
            .with_children(|parent: &mut ChildSpawnerCommands<'_>| {
                f(entity, parent);
            });
        self
    }

    fn with_children<F>(&mut self, f: F) -> &mut Self
    where
        F: FnOnce(&mut ChildSpawnerCommands<'_>),
    {
        self.get_commands().with_children(f);
        self
    }

    fn stone_slice(&mut self) -> &mut Self {
        self.insert(ImageRect {
            // StoneButton or GoldButton
            image: "assets/icons/GoldButton.png".to_string(),
            is_nine_slice: true,
            border_image_slice: Vec4::splat(60.0),
            border_image_width: Vec4::splat(15.0),
            ..default()
        })
    }

    fn gem_slice(&mut self) -> &mut Self {
        self.insert(ImageRect {
            image: "assets/icons/GemButton2.png".to_string(),
            is_nine_slice: true,
            border_image_slice: Vec4::splat(150.0),
            border_image_width: Vec4::splat(20.0),
            ..default()
        })
    }

    fn colored_button(&mut self, label: String, color: Color) -> &mut Self {
        self.insert((
            Control {
                BorderRadius: Vec4::splat(10.0),
                expand_width: true,
                Padding: Vec4::splat(15.0),
                ..default()
            },
            Button { ..default() },
            Container {},
            VList { ..default() },
            Shadow {},
            BackgroundColor(color),
        ))
        .with_children(|parent| {
            parent.spawn((
                Control {
                    expand_width: true,
                    ..default()
                },
                TextLabel {
                    alignment: Anchor::MiddleCenter,
                    text: label,
                    is_single_line: true,
                    color: Color::WHITE,
                    ..default()
                },
            ));
        })
        .scale_on_hover()
    }

    fn name(&mut self, name: String) -> &mut Self {
        self.insert(Name::new(name))
    }

    fn h_list(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Container| {})
            .upsert(move |comp: &mut HList| {})
    }

    fn font_size(&mut self, size: f32) -> &mut Self {
        self.upsert(move |label: &mut TextLabel| {
            label.font_size = size;
        })
    }

    fn is_single_line(&mut self) -> &mut Self {
        self.upsert(move |label: &mut TextLabel| {
            label.is_single_line = true;
        })
    }

    fn stretch_for_list(&mut self, stretch: bool) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.stretch = stretch;
        })
    }

    fn h_wrapped(&mut self, wrapped: bool) -> &mut Self {
        self.upsert(move |comp: &mut HList| {
            comp.wrapped = wrapped;
        })
    }

    fn h_anchor(&mut self, anchor: Anchor) -> &mut Self {
        self.upsert(move |comp: &mut HList| {
            comp.anchor = anchor;
        })
    }

    fn v_anchor(&mut self, anchor: Anchor) -> &mut Self {
        self.upsert(move |comp: &mut VList| {
            comp.anchor = anchor;
        })
    }

    fn v_list(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Container| {})
            .upsert(move |comp: &mut VList| {})
    }

    fn background_color(&mut self, c: Color) -> &mut Self {
        self.upsert(move |comp: &mut BackgroundColor| comp.0 = c)
    }

    fn small_padding(&mut self) -> &mut Self {
        self.padding(Vec4::splat(SMALL_SPACE))
    }

    fn padding(&mut self, padding: Vec4) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.Padding = padding;
        })
    }

    fn scale(&mut self, scale: Vec3) -> &mut Self {
        self.upsert(move |comp: &mut Transform| {
            comp.scale = scale;
        })
    }

    fn form(&mut self) -> &mut Self {
        self.insert(Form { ..default() })
    }

    fn input_field(&mut self, placeholder: String, input_type: InputType) -> &mut Self {
        self.insert((
            Control {
                expand_width: true,
                BorderRadius: Vec4::splat(10.0),
                is_visible: true,
                Padding: Vec4::splat(SMALL_SPACE),
                ..default()
            },
            Container { ..default() },
            HList { ..default() },
            Shadow {},
            InputField {
                placeholder: placeholder.to_string(),
                input_type: input_type,
                ..default()
            },
            BackgroundColor(Color::WHITE),
        ))
    }

    fn input_area(&mut self, placeholder: String, input_type: InputType) -> &mut Self {
        self.insert((
            Control {
                expand_width: true,
                BorderRadius: Vec4::splat(10.0),
                is_visible: true,
                Padding: Vec4::splat(SMALL_SPACE),
                ..default()
            },
            Container { ..default() },
            HList { ..default() },
            Shadow {},
            InputField {
                placeholder: placeholder.to_string(),
                input_type: input_type,
                alignment: Anchor::UpperLeft,
                multiline: true,
                ..default()
            },
            BackgroundColor(Color::WHITE),
        ))
    }

    fn insert(&mut self, bundle: impl Bundle) -> &mut Self {
        self.get_commands().insert(bundle);
        self
    }

    fn labeled_line(&mut self, text: String) -> &mut Self {
        self.insert((
            Control {
                expand_width: true,
                ..default()
            },
            Container { ..default() },
            HList {
                spacing: SMALL_SPACE,
                anchor: Anchor::MiddleCenter,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.child().flexible_h_line();
            parent.child().label(
                text,
                13.0,
                Srgba::gray(0.5).into(),
                Anchor::MiddleCenter,
                true,
            );
            parent.child().flexible_h_line();
        })
    }

    fn label(
        &mut self,
        text: String,
        font_size: f32,
        font_color: Color,
        alignment: Anchor,
        is_single_line: bool,
    ) -> &mut Self {
        self.upsert(move |comp: &mut TextLabel| {
            comp.alignment = alignment;
            comp.text = text;
            comp.is_single_line = is_single_line;
            comp.color = font_color;
            comp.font_size = font_size;
        })
    }

    fn flexible_h_line(&mut self) -> &mut Self {
        self.insert((
            Control {
                expand_width: true,
                fixed_height: 1.0,
                BorderRadius: Vec4::splat(1.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.8, 0.8, 0.8)),
        ))
    }

    fn flexible_v_line(&mut self) -> &mut Self {
        self.insert((
            Control {
                expand_height: true,
                fixed_width: 1.0,
                BorderRadius: Vec4::splat(1.0),
                ..default()
            },
            BackgroundColor(Color::srgb(0.8, 0.8, 0.8)),
        ))
    }

    fn show_width_less_than(&mut self, width: f32) -> &mut Self {
        self.insert(WidthLessThan {
            is_visible: true,
            width: width,
        })
    }

    fn hide_width_less_than(&mut self, width: f32) -> &mut Self {
        self.insert(WidthLessThan {
            is_visible: false,
            width: width,
        })
    }

    fn upsert<T, F>(&mut self, f: F) -> &mut Self
    where
        F: FnOnce(&mut T) + Send + 'static,
        T: Default + Component<Mutability = Mutable>,
    {
        self.get_commands()
            .queue(move |mut entity_world: EntityWorldMut| {
                let mut comp = entity_world.get_mut::<T>();
                if comp.is_none() {
                    comp = None;
                    let x: T = std::default::Default::default();
                    entity_world.insert(x);
                    comp = entity_world.get_mut::<T>();
                }

                if let Some(mut comp) = comp {
                    f(comp.as_mut());
                    //comp.FixedWidth = fixed_width;
                }
            });
        self
    }

    fn h_small_spacing(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut HList| {
            comp.spacing = SMALL_SPACE;
        })
    }

    fn h_spacing(&mut self, spacing: f32) -> &mut Self {
        self.upsert(move |comp: &mut HList| {
            comp.spacing = spacing;
        })
    }

    fn v_small_spacing(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut VList| {
            comp.spacing = SMALL_SPACE;
        })
    }

    fn v_spacing(&mut self, spacing: f32) -> &mut Self {
        self.upsert(move |comp: &mut VList| {
            comp.spacing = spacing;
        })
    }

    fn stretch(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.stretch();
        })
    }

    fn rounded(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.BorderRadius = Vec4::splat(SMALL_SPACE);
        })
    }

    fn pill(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.BorderRadius = Vec4::splat(SMALL_SPACE * 100.0);
        })
    }

    fn on_show<S, SM>(&mut self, on_show: S) -> &mut Self
    where
        S: EntitySys<SM>,
    {
        let id = self.id();
        let func = EntityFunc::new(&mut self.get_commands().commands(), on_show);

        self.upsert(|comp: &mut Control| {}).insert(OnShow {
            func: Some(func),
            was_visible: false,
        })
    }

    fn shadow(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Shadow| {})
    }

    fn fixed_width(&mut self, fixed_width: f32) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.fixed_width = fixed_width;
        })
    }

    fn overflow(&mut self, is_overflow: bool) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.is_overflow = is_overflow;
        })
    }

    fn fixed_size(&mut self, size: f32) -> &mut Self {
        self.fixed_height(size).fixed_width(size)
    }

    fn fixed_height(&mut self, fixed_height: f32) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.fixed_height = fixed_height;
        })
    }

    fn expand(&mut self) -> &mut Self {
        self.expand_height().expand_width()
    }

    fn expand_width(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.expand_width = true;
        })
    }

    fn ignore_layout(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.ignore_layout = true;
        })
    }

    fn use_blur(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.use_blur = true;
        })
    }

    fn z_index(&mut self, z_index: u32) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.z_index = Some(z_index);
        })
    }

    fn modify<F>(&mut self, func: F) -> &mut Self
    where
        F: FnOnce(&mut Self) -> &mut Self + Send + 'static,
    {
        func(self)
    }

    fn expand_height(&mut self) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.expand_height = true;
        })
    }

    fn is_visible(&mut self, is_visible: bool) -> &mut Self {
        self.upsert(move |comp: &mut Control| {
            comp.is_visible = is_visible;
        })
    }

    fn align_text(&mut self, alignment: Anchor) -> &mut Self {
        self.upsert(move |comp: &mut TextLabel| {
            comp.alignment = alignment;
        })
    }

    fn search(&mut self) -> &mut Self {
        self.insert((
            Control {
                expand_width: true,
                Padding: Vec4::splat(SMALL_SPACE),
                BorderRadius: Vec4::splat(10.0),
                ..default()
            },
            Container { ..default() },
            HList {
                spacing: SMALL_SPACE,
                ..default()
            },
            Shadow {},
            BackgroundColor(Color::WHITE),
        ))
        .with_children(|parent| {
            //parent.spawn((Control { Width: 5, ..default() }));
            //Some(DarkImageButton(parent, if (is_minimize) {"assets/icons/Minimize.png".to_string() } else { "assets/icons/Tasks.png".to_string() }, Some(|| { write_event(TASKS, "".to_string()); })));
            //parent.spawn((Control { Width: 15, ..default() }));

            parent
                .child()
                .dark_image_button(crate::icons::Icon::Search.path(crate::icons::IconStyle::Filled));
            let entity = parent
                .child()
                .insert((
                    Control {
                        expand_width: true,
                        ..default()
                    },
                    InputField {
                        placeholder: "Search".to_string(),
                        input_type: InputType::Default,
                        ..default()
                    },
                    SearchInput { ..default() },
                ))
                .id();
            parent.child().v_list().bind_list(
                path!(entity, SearchInput.results),
                |In(entity), mut commands: Commands| {
                    commands.entity(entity).builder().label(
                        "".to_string(),
                        DEFAULT_FONT_SIZE,
                        Color::BLACK,
                        Anchor::MiddleLeft,
                        true,
                    );
                    Ok(())
                },
            );

            //let entity = child.id();
            //child.bind_property_with_func(entity, "Text", SetPropertyFunc::new(move|commands, _entity, reflect| {
            //}));
        })
    }

    fn chat_typing(&mut self, is_self: bool) -> &mut Self {
        // Main input field
        self.insert((
            Control {
                expand_width: true,
                Padding: Vec4::splat(HALF_SMALL_SPACE),
                ..default()
            },
            Container { ..default() },
            HList {
                spacing: 0.0,
                anchor: if is_self {
                    Anchor::MiddleRight
                } else {
                    Anchor::MiddleLeft
                },
                ..default()
            },
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Control {
                        //UseBackground: true,
                        fixed_height: 45.0,
                        Padding: Vec4::splat(SMALL_SPACE),
                        BorderRadius: if is_self {
                            Vec4::new(15.0, 15.0, 15.0, 5.0)
                        } else {
                            Vec4::new(5.0, 15.0, 15.0, 15.0)
                        },
                        ..default()
                    },
                    ImageRect {
                        image: "assets/icons/Typing.gif".to_string(),
                        brightness: 0.2,
                        ..default()
                    },
                    //BackgroundColor(if (is_self) { Srgba::hex("1C70FB").unwrap() } else { Color::WHITE }),
                    Shadow {},
                ))
                .id();
        })
    }

    fn plus_button(&mut self) -> &mut Self {
        self.fixed_size(MEDIUM_LARGE)
            .h_list()
            .small_padding()
            .background_color(*GREEN)
            .shadow()
            .pill()
            .with_children(|parent| {
                parent
                    .child()
                    .image(crate::icons::Icon::New.path(crate::icons::IconStyle::Filled))
                    .expand();
            })
    }

    fn medium_plus_button(&mut self) -> &mut Self {
        self.fixed_height(MEDIUM)
            .fixed_width(MEDIUM)
            .h_list()
            .with_children(|parent| {
                parent
                    .child()
                    .pill()
                    .fixed_height(MEDIUM - SMALL_SPACE)
                    .fixed_width(MEDIUM - SMALL_SPACE)
                    .insert((Shadow {}, BackgroundColor(*GREEN)))
                    .with_children(|parent| {
                        parent.spawn((
                            Control {
                                fixed_width: 17.0,
                                fixed_height: 17.0,
                                ..default()
                            },
                            ImageRect {
                                image: crate::icons::Icon::New.path(crate::icons::IconStyle::Filled),
                                ..default()
                            },
                        ));
                    });
            })
    }

    fn dark_image_button(&mut self, image: String) -> &mut Self {
        let _image = image;
        self.insert(
            (Control {
                BorderRadius: Vec4::splat((SMALL as f32) / 2.0),
                fixed_width: SMALL,
                fixed_height: SMALL,
                ..default()
            }),
        )
        .with_children(|parent| {
            parent.spawn((
                Control {
                    fixed_width: SMALL,
                    fixed_height: SMALL,
                    ..default()
                },
                ImageRect {
                    image: _image,
                    brightness: 0.2,
                    ..default()
                },
            ));
        })
        .scale_on_hover()
    }

    fn medium_dark_image_button(&mut self, image: String) -> &mut Self {
        self.insert((
            Control {
                BorderRadius: Vec4::splat((SMALL as f32) / 2.0),
                fixed_width: MEDIUM,
                fixed_height: MEDIUM,
                ..default()
            },
            Button { ..default() },
            ImageRect {
                image: image,
                brightness: 0.2,
                ..default()
            },
        ))
        .padding(Vec4::splat(HALF_SMALL_SPACE * 1.5))
        .scale_on_hover()
    }

    fn image_button(&mut self, image: String) -> &mut Self {
        self.insert((
            Control {
                BorderRadius: Vec4::splat((SMALL as f32) / 2.0),
                fixed_width: SMALL,
                fixed_height: SMALL,
                ..default()
            },
            Button { ..default() },
            ImageRect {
                image: image,
                brightness: 1.0,
                ..default()
            },
            Shadow {},
        ))
        .scale_on_hover()
    }

    fn slider(&mut self, percent: f64) -> &mut Self {
        let mut fill_entity: Option<Entity> = None;
        self.insert((
            Control {
                expand_width: true,
                fixed_height: SMALL_SPACE,
                BorderRadius: Vec4::splat(SMALL_SPACE / 2.0),
                Padding: Vec4::new(0.0, 0.0, 0.0, 0.0),
                ..default()
            },
            Container { ..default() },
            HList {
                spacing: 0.0,
                anchor: Anchor::MiddleLeft,
                ..default()
            },
            BackgroundColor(Srgba::hex("b1acff").unwrap().into()),
        ))
        .with_children(|parent| {
            fill_entity = Some(
                parent
                    .spawn((
                        Control {
                            fixed_width: 270.0 * 0.5,
                            expand_height: true,
                            BorderRadius: Vec4::splat(SMALL_SPACE / 2.0),
                            ..default()
                        },
                        BackgroundColor(Srgba::hex("625AFAFF").unwrap().into()),
                        Shadow {},
                    ))
                    .id(),
            );
        })
        .insert(Slider {
            fill_entity: fill_entity,
            percent: 0.0,
        })
    }

    fn stylized_title(&mut self, text: String) -> &mut Self {
        self.insert((
            Control {
                Padding: Vec4::new(0.0, 0.0, 0.0, 0.0),
                expand_width: true,
                ..default()
            },
            TextLabel {
                alignment: Anchor::MiddleCenter,
                text,
                //IsSingleLine: true,
                is_italic: true,
                font: "Mogra".to_string(),
                font_size: 25.0,
                color: Color::BLACK,
                ..default()
            },
        ))
        .fixed_height(25.0)
        /*
        self.entity_commands.insert((
            Control {
                ExpandWidth: true,
                Padding: Vec4::splat(5.0),
                ..default()
            },
            Container {},
            HList {  Spacing: SMALL_SPACE, Anchor: Anchor::MiddleCenter, ..default() }
        ))
        .with_children(|parent| {

        });
         */
        //self
    }

    fn text_button(&mut self, label: String, background_color: Color) -> &mut Self {
        self.insert((
            Control {
                BorderRadius: Vec4::splat(10.0),
                ..default()
            },
            Button { ..default() },
            Container {},
            VList { ..default() },
            Shadow {},
            BackgroundColor(background_color),
            TextButton { label },
        ))
        .entity_with_children(|entity, parent| {
            parent
                .child()
                .insert((
                    Control {
                        Padding: Vec4::splat(15.0),
                        //ExpandWidth: true,
                        ..default()
                    },
                    TextLabel {
                        alignment: Anchor::MiddleCenter,
                        is_single_line: true,
                        color: if background_color == Color::WHITE {
                            Color::BLACK
                        } else {
                            Color::WHITE
                        },
                        ..default()
                    },
                ))
                .bind_from(
                    path!(entity, TextButton.label),
                    component_path!(TextLabel.text),
                );
        })
        .scale_on_hover()
    }

    fn image_text_button(
        &mut self,
        image: String,
        label: String,
        color: Color,
        font_size: f32,
    ) -> &mut Self {
        self.insert((
            Control {
                Padding: Vec4::splat(15.0),
                BorderRadius: Vec4::splat(10.0),
                //ExpandWidth: f,
                ..default()
            },
            Button { ..default() },
            Container {},
            HList {
                spacing: SMALL_SPACE,
                ..default()
            },
            Shadow {},
            BackgroundColor(color),
            ImageTextButton { image, label },
        ))
        .entity_with_children(|entity, parent| {
            parent
                .child()
                .insert((
                    Control {
                        fixed_width: SMALL,
                        fixed_height: SMALL,
                        ..default()
                    },
                    ImageRect {
                        brightness: get_secondary_brightness(color),
                        ..default()
                    },
                ))
                .bind_from(
                    path!(entity, ImageTextButton.image),
                    component_path!(ImageRect.image),
                );
            parent
                .child()
                .insert((
                    Control {
                        //ExpandWidth: true,
                        ..default()
                    },
                    TextLabel {
                        alignment: Anchor::MiddleCenter,
                        font_size,
                        is_single_line: true,
                        color: get_secondary_color(color),
                        ..default()
                    },
                ))
                .bind_from(
                    path!(entity, ImageTextButton.label),
                    component_path!(TextLabel.text),
                );
        }) //.scale_on_hover()
    }

    #[cfg(all(target_arch = "wasm32"))]
    fn link_image_button(
        &mut self,
        label: String,
        image: String,
        color: Color,
        url: String,
    ) -> &mut Self {
        let url = url.clone();

        self.insert((
            Control {
                BorderRadius: Vec4::splat(10.0),
                expand_width: true,
                Padding: Vec4::splat(15.0),
                ..default()
            },
            BButton { ..default() },
            Container {},
            HList {
                spacing: SMALL_SPACE,
                anchor: Anchor::MiddleCenter,
                ..default()
            },
            Shadow {},
            BackgroundColor(color),
        ))
        .on_click(move |In(entity)| {
            let url = url.clone();
            spawn(async move {
                go_to_url(url);
            });
        })
        .with_children(|parent| {
            parent.spawn((
                Control {
                    fixed_width: 20.0,
                    fixed_height: 20.0,
                    ..default()
                },
                ImageRect {
                    image: image,
                    brightness: 1.0,
                    ..default()
                },
            ));
            parent.spawn((
                Control {
                    //ExpandWidth: true,
                    ..default()
                },
                TextLabel {
                    alignment: Anchor::MiddleCenter,
                    text: label.to_string(),
                    //IsSingleLine: true,
                    color: get_secondary_color(color),
                    ..default()
                },
            ));
        })
    }

    /*
    // Method to add a custom step
    fn add_custom_step<F>(mut self, step: F) -> Self
    where
        F: Fn(&mut EntityCommands) + 'a,
    {
        //self.custom_steps.push(Box::new(step));
        self
    }
    */
    // Method to build the entity and apply custom steps
    fn id(&mut self) -> Entity {
        //let mut entity_commands = self.parent.spawn((
        // ... initialize components
        //));

        // Apply custom steps
        //for step in self.custom_steps {
        //    step(&mut entity_commands);
        //}

        self.get_commands().id()
    }
}

impl<'a> BaseBuilder<'a> for EntityBuilder<'a> {}
