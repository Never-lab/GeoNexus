mod artwork;
mod audio;
mod bench;
mod blocs;
mod cabinet;
mod camera;
mod campaign;
mod choices;
mod cities;
mod council;
mod countries;
mod credits;
mod diplomacy;
mod economy;
mod events;
mod flags;
mod foreign;
mod game;
mod globe;
mod hdri;
mod i18n;
mod icon_mesh;
mod icons;
mod initiative;
mod intel;
mod laws;
mod mandate;
mod map;
mod modals;
mod news;
mod nexus;
mod overlay;
mod peace;
mod picking;
mod planes;
mod politician_pools;
mod politicians;
mod politics;
mod portraits;
mod render_headless;
mod rivers;
mod rng;
mod roads;
mod routes;
mod save;
#[cfg(test)]
mod scaled_amounts_tests;
mod sea;
mod settings;
mod ships;
mod sim;
mod skin;
#[cfg(test)]
mod steady_state_tests;
mod terrain;
mod theme;
mod tutorial;
mod ui;
mod vfx_smoke;
mod view;
mod war;
mod water;
mod world3d;

use audio::WarRoomAudioPlugin;
use bevy::asset::io::{AssetSourceBuilder, AssetSourceId};
use bevy::prelude::*;
use bevy::window::PresentMode;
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
use water::WaterPlugin;
use world3d::World3dPlugin;

fn apply_egui_theme(mut contexts: EguiContexts) {
    if let Ok(ctx) = contexts.ctx_mut() {
        apply_theme(ctx);
    }
}

fn main() {
    let bench = bench::scene_from_args(std::env::args()).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let settings = match bench {
        Some(_) => bench::settings(),
        None => settings::load_settings(),
    };
    let window_mode = settings::window_mode_for(settings.graphics.display_mode);
    let blender_dir = world3d::models::blender_models_dir();
    let mut app = App::new();
    app.register_asset_source(
        AssetSourceId::from(world3d::models::BLENDER_ASSET_SOURCE),
        AssetSourceBuilder::platform_default(blender_dir.to_string_lossy().as_ref(), None),
    );
    app.add_plugins((
        DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "GeoNexus".into(),
                resolution: (1600, 900).into(),
                position: WindowPosition::Centered(MonitorSelection::Primary),
                mode: window_mode,
                // A measurement must not wait for the display nor take the focus.
                present_mode: match bench {
                    Some(_) => PresentMode::AutoNoVsync,
                    None => PresentMode::default(),
                },
                focused: bench.is_none(),
                ..default()
            }),
            ..default()
        }),
        MeshPickingPlugin,
    ));
    bevy::asset::embedded_asset!(app, "assets/models/nuclear.glb");
    bevy::asset::embedded_asset!(app, "assets/models/wind.glb");
    bevy::asset::embedded_asset!(app, "assets/models/hydro.glb");
    bevy::asset::embedded_asset!(app, "assets/models/solar.glb");
    bevy::asset::embedded_asset!(app, "assets/models/ai_datacenter.glb");
    bevy::asset::embedded_asset!(app, "assets/models/gas.glb");
    bevy::asset::embedded_asset!(app, "assets/models/coal.glb");
    bevy::asset::embedded_asset!(app, "assets/models/city_skyline.glb");
    bevy::asset::embedded_asset!(app, "assets/models/tank.glb");
    bevy::asset::embedded_asset!(app, "assets/models/fighter.glb");
    bevy::asset::embedded_asset!(app, "assets/models/frigate.glb");
    bevy::asset::embedded_asset!(app, "assets/models/cruise_ship.glb");
    bevy::asset::embedded_asset!(app, "assets/models/soldier.glb");
    bevy::asset::embedded_asset!(app, "assets/models/cargo_ship.glb");
    bevy::asset::embedded_asset!(app, "assets/models/carrier.glb");
    bevy::asset::embedded_asset!(app, "assets/models/airliner.glb");
    bevy::asset::embedded_asset!(app, "assets/models/drone.glb");
    bevy::asset::embedded_asset!(app, "assets/models/construction.glb");
    bevy::asset::embedded_asset!(app, "assets/models/port.glb");
    bevy::asset::embedded_asset!(app, "assets/models/globe.glb");
    bevy::asset::embedded_asset!(app, "assets/models/tanker.glb");
    bevy::asset::embedded_asset!(app, "assets/models/tank_enemy.glb");
    bevy::asset::embedded_asset!(app, "assets/models/fighter_enemy.glb");
    bevy::asset::embedded_asset!(app, "assets/models/soldier_enemy.glb");
    bevy::asset::embedded_asset!(app, "assets/models/village.glb");
    bevy::asset::embedded_asset!(app, "assets/models/town.glb");
    bevy::asset::embedded_asset!(app, "assets/models/airport.glb");
    bevy::asset::embedded_asset!(app, "assets/models/bridge.glb");
    bevy::asset::embedded_asset!(app, "assets/models/fishing_boat.glb");
    bevy::asset::embedded_asset!(app, "assets/models/pylon.glb");
    app.insert_resource(settings)
        .init_resource::<tutorial::TutorialState>()
        .insert_resource(ClearColor(Color::srgb(0.02, 0.04, 0.08)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.86, 0.91, 0.98),
            brightness: hdri::GLOBE_AMBIENT,
            ..default()
        })
        .add_plugins((
            WaterPlugin,
            hdri::HdriPlugin,
            vfx_smoke::VolumetricVfxPlugin,
        ))
        .add_plugins((
            game::GameStatePlugin,
            rivers::RiversPlugin,
            roads::RoadsPlugin,
        ))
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
            World3dPlugin,
            ViewPlugin,
            SettingsPlugin,
            WarRoomAudioPlugin,
            NationUiPlugin,
        ))
        .add_systems(Startup, apply_egui_theme);
    if let Some(scene) = bench {
        app.add_plugins(bench::BenchPlugin(scene));
    }
    app.run();
    if bench.is_some() && !bench::reported() {
        eprintln!("bench interrupted: the window was closed before the end");
        std::process::exit(1);
    }
}
