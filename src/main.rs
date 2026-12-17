use bevy::prelude::*;
pub mod gui;

fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .add_plugins(gui::GUIPlugin)
    .run();
}
