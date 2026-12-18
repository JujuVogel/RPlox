use bevy::{prelude::*};
pub struct GUIPlugin;

impl Plugin for GUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, gui_call);
    }
}

// creates a window with a singular plox sprite displayed.
fn gui_call(mut commands: Commands,
    asset_server: Res<AssetServer>,
    ) {
    commands.spawn(Camera2d);
    commands.spawn(Sprite {
        image: asset_server.load("plox.png"),
        color : Color::srgb(1., 0., 0.),
        ..Default::default()
    });
}
