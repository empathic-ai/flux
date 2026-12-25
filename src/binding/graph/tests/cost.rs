use super::*;
use crate::prelude::*;
use bevy::ecs::system::RunSystemOnce;
use std::time::Instant;

#[derive(Reflect, Clone, PartialEq, Debug, Default)]
pub struct Line {
    pub id: i32,
    pub words: String,
}
#[derive(Component, Reflect, Clone)]
pub struct Lines {
    pub all: Vec<Line>,
}
impl Reactive for Lines {}
#[derive(Component, Reflect, Clone, Default)]
pub struct Shown {
    pub words: String,
}
impl Reactive for Shown {}
pub fn line(id: i32, words: &str) -> Line {
    Line { id, words: words.into() }
}

pub fn lists() -> App {
    let mut app = app();
    app.register_component_as::<dyn Reactive, Lines>();
    app.register_component_as::<dyn Reactive, Shown>();
    app.add_reactive::<ReactiveView>().add_reactive::<ReactiveListView>();
    app.add_systems(Update, process_reactive_lists);
    app
}

/// What the bindings of a long list cost. `cargo test binding_cost -- --ignored --nocapture`
#[test]
#[ignore = "a measurement"]
fn binding_cost() {
    for (rows, computed) in [(50, false), (500, false), (50, true), (500, true)] {
        let mut app = lists();
        let source = app.world_mut().spawn(Lines { all: vec![] }).id();
        let list = app.world_mut().spawn_empty().id();
        app.world_mut().run_system_once(move |mut commands: Commands| {
            commands.entity(list).builder().bind_list_from(path!(source, Lines.all), move |In(row): In<Entity>, mut commands: Commands| {
                for _ in 0..4 {
                    let part = commands.spawn((Shown::default(), ChildOf(row))).id();
                    let mut part = commands.entity(part).builder();
                    if computed { part.bind_from(process(path!(row, ReactiveView.value as Line.words), |words: String| Ok(words.to_uppercase())), component_path!(Shown.words)); }
                    else { part.bind_from(path!(row, ReactiveView.value as Line.words), component_path!(Shown.words)); }
                }
            });
        }).unwrap();
        let mut time = |app: &mut App, what: &str, frames: u32| {
            let start = Instant::now();
            for _ in 0..frames { app.update(); }
            println!("{rows} rows, 4 {} each, {what}: {:?} a frame", if computed { "calculations" } else { "paths" }, start.elapsed() / frames);
        };
        let mut all: Vec<Line> = (0..rows).map(|id| line(id, "hello")).collect();
        app.world_mut().get_mut::<Lines>(source).unwrap().all = all.clone();
        time(&mut app, "first drawing", 4);
        time(&mut app, "nothing new", 60);
        all.insert(0, line(rows, "new"));
        app.world_mut().get_mut::<Lines>(source).unwrap().all = all;
        time(&mut app, "one more on top", 4);
    }
}
