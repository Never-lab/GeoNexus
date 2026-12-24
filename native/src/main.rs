mod blocs;
mod cabinet;
mod camera;
mod campaign;
mod countries;
mod diplomacy;
mod economy;
mod events;
mod foreign;
mod game;
mod globe;
mod intel;
mod laws;
mod mandate;
mod picking;
mod politics;
mod save;
mod ui;
mod war;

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
