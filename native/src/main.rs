mod camera;
mod globe;

use bevy::prelude::*;
use camera::OrbitCameraPlugin;
use globe::GlobePlugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "GeoNexus".into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.02, 0.04, 0.08)))
        .add_plugins((GlobePlugin, OrbitCameraPlugin))
        .run();
}
