use super::*;
use crate::prelude::*;
use bevy::prelude::*;

#[derive(Component, Reflect, Clone, Default)]
pub struct Painted { on: bool, color: Color, tint: Option<Color>, words: String }
impl Reactive for Painted {}

/// Something that is there already isn't written again: what it is on would
/// be drawn anew in every frame.
#[test]
fn a_calculated_value_is_written_once() {
    let mut app = app();
    app.register_component_as::<dyn Reactive, Painted>();
    let source = app.world_mut().spawn(Painted { on: true, ..default() }).id();
    let color = |on: bool| if on { Color::srgb(0.91, 0.20, 0.38) } else { Color::WHITE };
    let targets: Vec<Entity> = (0..3).map(|which| {
        let target = app.world_mut().spawn(Painted::default()).id();
        let mut commands = app.world_mut().commands();
        let mut target_commands = commands.entity(target);
        let mut target = target_commands.builder();
        match which {
            0 => { target.bind_from(process((path!(source, Painted.on),), move |on: bool| Ok(color(on))), component_path!(Painted.color)); }
            1 => { target.bind_from(process((path!(source, Painted.on),), move |on: bool| Ok(Some(color(on)))), component_path!(Painted.tint)); }
            _ => { target.bind_from(process((path!(source, Painted.on),), |on: bool| Ok(on.to_string())), component_path!(Painted.words)); }
        }
        target.id()
    }).collect();
    app.world_mut().flush();
    for _ in 0..4 { app.update(); }
    let when = |app: &App| -> Vec<u32> { targets.iter().map(|&target| app.world().entity(target).get_ref::<Painted>().unwrap().last_changed().get()).collect() };
    let before = when(&app);
    app.update();
    assert_eq!(before, when(&app), "color, optional color, words");
    assert_eq!(app.world().get::<Painted>(targets[1]).unwrap().tint, Some(color(true)));
}
