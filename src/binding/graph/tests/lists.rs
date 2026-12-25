use super::*;
use crate::prelude::*;
use bevy::ecs::system::RunSystemOnce;

use super::cost::{Line, Lines, Shown, line, lists};

fn draw(In(row): In<Entity>, mut commands: Commands) {
    commands.entity(row).insert(Shown::default());
    commands.entity(row).builder()
        .bind_from(path!(row, ReactiveView.value as Line.words), component_path!(Shown.words));
}

fn set(app: &mut App, source: Entity, all: Vec<Line>) {
    app.world_mut().get_mut::<Lines>(source).unwrap().all = all;
    for _ in 0..3 { app.update(); }
    assert_ok(app);
}

fn shown(app: &App, list: Entity) -> Vec<(Entity, String)> {
    let Some(children) = app.world().get::<Children>(list) else { return vec![] };
    children.iter().map(|row| (row, app.world().get::<Shown>(row).unwrap().words.clone())).collect()
}

#[test]
fn rows_stay_with_their_items_and_follow_the_order() {
    let mut app = lists();
    let source = app.world_mut().spawn(Lines { all: vec![] }).id();
    let [plain, keyed] = std::array::from_fn(|_| app.world_mut().spawn_empty().id());
    app.world_mut().run_system_once(move |mut commands: Commands| {
        commands.entity(plain).builder().bind_list_from(path!(source, Lines.all), draw);
        commands.entity(keyed).builder().bind_keyed_list_from(path!(source, Lines.all), |line: &Line| line.id, draw);
    }).unwrap();
    set(&mut app, source, vec![line(1, "a"), line(2, "b"), line(3, "c")]);
    let words = |rows: &[(Entity, String)]| rows.iter().map(|row| row.1.as_str()).collect::<String>();
    let (was_plain, was_keyed) = (shown(&app, plain), shown(&app, keyed));
    assert_eq!((words(&was_plain), words(&was_keyed)), ("abc".into(), "abc".into()));

    // A changed line jumps to the top, one goes, and one is new.
    set(&mut app, source, vec![line(3, "C"), line(1, "a"), line(4, "d")]);
    let (now_plain, now_keyed) = (shown(&app, plain), shown(&app, keyed));
    assert_eq!((words(&now_plain), words(&now_keyed)), ("Cad".into(), "Cad".into()));
    assert_eq!(now_plain[1].0, was_plain[0].0, "an unchanged row stays");
    assert_ne!(now_plain[0].0, was_plain[2].0, "a changed one is drawn again without a key");
    assert_eq!((now_keyed[0].0, now_keyed[1].0), (was_keyed[2].0, was_keyed[0].0), "with a key it stays");
    assert!(app.world().get_entity(was_keyed[1].0).is_err());

    // Two of the same are two rows.
    set(&mut app, source, vec![line(1, "a"), line(1, "a")]);
    for list in [plain, keyed] { let rows = shown(&app, list); assert_eq!((words(&rows), rows[0].0 == rows[1].0), ("aa".into(), false)); }
    set(&mut app, source, vec![]);
    assert!(shown(&app, plain).is_empty() && shown(&app, keyed).is_empty());
}

#[test]
fn a_calculation_rests_until_something_it_uses_changes() {
    use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
    let mut app = app();
    let (source, target) = (model(&mut app, 2, vec![]), model(&mut app, 0, vec![]));
    let runs = Arc::new(AtomicUsize::new(0));
    let mut graph = BindingGraph::new();
    let input = graph.source(at(source, "number")).unwrap();
    let count = runs.clone();
    let double = graph.process(input, move |number: i32| { count.fetch_add(1, Ordering::Relaxed); Ok(number * 2) }).unwrap();
    graph.bind(double, at(target, "number")).unwrap();
    graph.install(app.world_mut(), target).unwrap();
    let number = |app: &App| app.world().get::<Model>(target).unwrap().number;
    // Once to calculate, and once more to see that what it wrote stands.
    for _ in 0..2 { app.update(); }
    let first = runs.load(Ordering::Relaxed);
    assert!(first <= 2);
    for _ in 0..10 { app.update(); }
    assert_eq!((number(&app), runs.load(Ordering::Relaxed)), (4, first));
    app.world_mut().get_mut::<Model>(source).unwrap().number = 5;
    app.update();
    assert_eq!(number(&app), 10);
    // It still keeps its destination as calculated.
    app.world_mut().get_mut::<Model>(target).unwrap().number = 1;
    app.update();
    assert_eq!(number(&app), 10);
    assert_ok(&app);
}

#[derive(Reflect, Clone, PartialEq, Debug, Default, Fields)]
struct Chat { #[key] id: i32, title: String, note: String }
#[derive(Component, Reflect, Clone, Fields)]
struct Chats { all: Vec<Chat>, title: String }
impl Reactive for Chats {}

#[test]
fn rows_say_what_they_show_by_field() {
    let mut app = lists();
    app.register_component_as::<dyn Reactive, Chats>();
    app.add_reactive::<TextLabel>().add_reactive::<Control>();
    let chat = |id, title: &str| Chat { id, title: title.into(), note: "hi".into() };
    let page = app.world_mut().spawn(Chats { all: vec![], title: String::new() }).id();
    let list = app.world_mut().spawn(Control::default()).id();
    app.world_mut().run_system_once(move |mut commands: Commands| {
        commands.entity(list).builder().while_any(path!(page, Chats.all)).rows(path!(page, Chats.all), |row, chat| {
            assert!(chat.id > 0 && !chat.title.now.is_empty());
            row.insert(TextLabel::default());
            chat.title.show(row);
        });
    }).unwrap();
    let set = |app: &mut App, all: Vec<Chat>| { app.world_mut().get_mut::<Chats>(page).unwrap().all = all; for _ in 0..4 { app.update(); } };
    let shown = |app: &App| -> Vec<(Entity, String)> {
        app.world().get::<Children>(list).into_iter().flatten().map(|row| (*row, app.world().get::<TextLabel>(*row).unwrap().text.clone())).collect()
    };
    let is_visible = |app: &App| app.world().get::<Control>(list).unwrap().is_visible;
    for _ in 0..3 { app.update(); }
    assert!(!is_visible(&app));
    set(&mut app, vec![chat(1, "Ana"), chat(2, "Ben")]);
    let was = shown(&app);
    assert_eq!((was[0].1.as_str(), was[1].1.as_str(), is_visible(&app)), ("Ana", "Ben", true));
    set(&mut app, vec![chat(2, "Benno"), chat(1, "Ana")]);
    assert_eq!(shown(&app), vec![(was[1].0, "Benno".to_string()), was[0].clone()]);
    assert_ok(&app);
}

#[test]
fn a_screen_is_drawn_from_the_fields_of_its_component() {
    let mut app = lists();
    app.register_component_as::<dyn Reactive, Chats>();
    app.add_reactive::<TextLabel>().add_reactive::<Control>();
    let page = app.world_mut().spawn(Control::default()).id();
    app.world_mut().run_system_once(move |mut commands: Commands| {
        commands.entity(page).builder().shows(Chats { all: vec![], title: "Chats".into() }, |parent, chats| {
            (&chats.title).show(parent.child().insert((Control::default(), TextLabel::default())).while_any(&chats.title));
            parent.child().insert(Control::default()).while_none(&chats.all);
        });
    }).unwrap();
    for _ in 0..4 { app.update(); }
    let parts: Vec<Entity> = app.world().get::<Children>(page).unwrap().iter().collect();
    let shown = |app: &App| (app.world().get::<TextLabel>(parts[0]).unwrap().text.clone(), app.world().get::<Control>(parts[0]).unwrap().is_visible, app.world().get::<Control>(parts[1]).unwrap().is_visible);
    assert_eq!(shown(&app), ("Chats".into(), true, true));
    *app.world_mut().get_mut::<Chats>(page).unwrap() = Chats { all: vec![Chat::default()], title: String::new() };
    for _ in 0..4 { app.update(); }
    assert_eq!(shown(&app), (String::new(), false, false));
    assert_ok(&app);
}
