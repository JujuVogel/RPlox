use bevy::prelude::*;
pub struct GUIPlugin;

impl Plugin for GUIPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, gui_call);
    }
}

// creates a window with a singular plox sprite displayed.
pub fn gui_call(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn(Camera2d);

    commands.spawn(Sprite::from_image(
        asset_server.load("red_plox.png"),
    ));
}
