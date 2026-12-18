use bevy::prelude::*;
pub mod gui;
pub mod engine;

fn main() {
    App::new()
    .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "RPlox".to_string(),
                ..default()
            }),
            ..default()
        }))
    .insert_resource(engine::GameData::default())
    .add_plugins(gui::GUIPlugin)
    .add_plugins(engine::RunPlugin)
    .run();
}
