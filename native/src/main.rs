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
mod icon_mesh;
mod intel;
mod laws;
mod mandate;
mod map;
mod news;
mod picking;
mod planes;
mod politician_pools;
mod politicians;
mod politics;
mod routes;
mod save;
mod sea;
mod ships;
mod theme;
mod ui;
mod view;
mod war;

use bevy::prelude::*;
use bevy_egui::EguiContexts;
use camera::OrbitCameraPlugin;
use countries::CountriesPlugin;
use economy::EconomyPlugin;
use globe::GlobePlugin;
use map::MapPlugin;
use picking::PickingPlugin;
use planes::PlanesPlugin;
use routes::RoutesPlugin;
use save::SavePlugin;
use ships::ShipsPlugin;
use theme::apply_theme;
use ui::NationUiPlugin;
use view::ViewPlugin;

fn apply_egui_theme(mut contexts: EguiContexts) {
    if let Ok(ctx) = contexts.ctx_mut() {
        apply_theme(ctx);
    }
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "GeoNexus".into(),
                    resolution: (1600, 900).into(),
                    position: WindowPosition::Centered(MonitorSelection::Primary),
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
            MapPlugin,
            EconomyPlugin,
            OrbitCameraPlugin,
            PickingPlugin,
            SavePlugin,
            ShipsPlugin,
            PlanesPlugin,
            RoutesPlugin,
            ViewPlugin,
            NationUiPlugin,
        ))
        .add_systems(Startup, apply_egui_theme)
        .run();
}
