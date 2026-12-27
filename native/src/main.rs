mod artwork;
mod audio;
mod blocs;
mod cabinet;
mod camera;
mod campaign;
mod cities;
mod countries;
mod diplomacy;
mod economy;
mod events;
mod flags;
mod foreign;
mod game;
mod globe;
mod icon_mesh;
mod icons;
mod intel;
mod laws;
mod mandate;
mod map;
mod modals;
mod news;
mod overlay;
mod picking;
mod planes;
mod politician_pools;
mod politicians;
mod politics;
mod portraits;
mod render_headless;
mod routes;
mod save;
mod sea;
mod settings;
mod ships;
mod theme;
mod ui;
mod view;
mod war;

use audio::WarRoomAudioPlugin;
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
use settings::SettingsPlugin;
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
    let settings = settings::load_settings();
    let window_mode = settings::window_mode_for(settings.graphics.display_mode);
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "GeoNexus".into(),
                    resolution: (1600, 900).into(),
                    position: WindowPosition::Centered(MonitorSelection::Primary),
                    mode: window_mode,
                    ..default()
                }),
                ..default()
            }),
            MeshPickingPlugin,
        ))
        .insert_resource(settings)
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
            SettingsPlugin,
            WarRoomAudioPlugin,
            NationUiPlugin,
        ))
        .add_systems(Startup, apply_egui_theme)
        .run();
}
