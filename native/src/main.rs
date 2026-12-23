mod camera;
mod countries;
mod economy;
mod game;
mod globe;
mod picking;
mod save;
mod ui;

use bevy::prelude::*;
use camera::OrbitCameraPlugin;
use countries::CountriesPlugin;
use economy::EconomyPlugin;
use globe::GlobePlugin;
use picking::PickingPlugin;
use save::SavePlugin;
use ui::NationUiPlugin;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "GeoNexus".into(),
                    ..default()
                }),
                ..default()
            }),
            MeshPickingPlugin,
        ))
        .insert_resource(ClearColor(Color::srgb(0.02, 0.04, 0.08)))
        .add_plugins((
            GlobePlugin,
            CountriesPlugin,
            EconomyPlugin,
            OrbitCameraPlugin,
            PickingPlugin,
            SavePlugin,
            NationUiPlugin,
        ))
        .run();
}
