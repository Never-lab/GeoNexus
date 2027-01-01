//! Repeatable measurement scenes (`--bench <scene>`, see docs/BUILD.md): fixed
//! seed, camera path and duration, then one JSON report on stdout and exit.
//!
//! Frame times and entity counts come from Bevy's own diagnostics. Saved
//! settings are neither read nor written.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use bevy::diagnostic::{
    Diagnostic, DiagnosticPath, DiagnosticsStore, EntityCountDiagnosticsPlugin,
    FrameTimeDiagnosticsPlugin,
};
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::{Monitor, PrimaryMonitor, PrimaryWindow};
use bevy::winit::{UpdateMode, WinitSettings};
use serde_json::{json, Value};

use crate::{
    camera::{orbit_camera, sync_camera_mode, MapCamera, OrbitCamera},
    countries::Nation,
    economy::NationEconomy,
    game::{ClockSpeed, GameClock, GameSpeed, GlobePresentation, MapView, PlayPhase},
    news::NewsLog,
    picking::NationFocus,
    settings::{DisplayMode, GameSettings},
    ui,
};

/// Russia: many power plants and a war under way from day zero.
const PLAYER: &str = "643";
const SEED: u64 = 2026;
/// Assets load and pipelines compile here; nothing is recorded.
const WARM_UP: Duration = Duration::from_secs(10);
/// Long enough for a month end at 8x (31 days take 26 seconds).
const MEASURE: Duration = Duration::from_secs(30);
/// Longer than any run, so that no frame is dropped from the history.
const HISTORY: usize = 200_000;

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchScene {
    GlobePolitical,
    GlobeSatellite,
    MapWar,
    Map8x,
    MapFront,
    GlobeFront,
}

impl BenchScene {
    const ALL: [Self; 6] = [
        Self::GlobePolitical,
        Self::GlobeSatellite,
        Self::MapWar,
        Self::Map8x,
        Self::MapFront,
        Self::GlobeFront,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::GlobePolitical => "globe-political",
            Self::GlobeSatellite => "globe-satellite",
            Self::MapWar => "map-war",
            Self::Map8x => "map-8x",
            Self::MapFront => "map-front",
            Self::GlobeFront => "globe-front",
        }
    }

    fn view(self) -> MapView {
        match self {
            Self::GlobePolitical | Self::GlobeSatellite | Self::GlobeFront => MapView::Globe,
            Self::MapWar | Self::Map8x | Self::MapFront => MapView::Map,
        }
    }

    fn speed(self) -> GameSpeed {
        match self {
            Self::Map8x => GameSpeed::X8,
            _ => GameSpeed::X1,
        }
    }
}

/// `None` without `--bench`; an error lists the scenes.
pub fn scene_from_args(
    args: impl IntoIterator<Item = String>,
) -> Result<Option<BenchScene>, String> {
    let mut args = args.into_iter().skip_while(|arg| arg != "--bench");
    if args.next().is_none() {
        return Ok(None);
    }
    let wanted = args.next().unwrap_or_default();
    BenchScene::ALL
        .into_iter()
        .find(|scene| scene.name() == wanted)
        .map(Some)
        .ok_or_else(|| {
            let names = BenchScene::ALL.map(BenchScene::name).join(", ");
            format!("--bench: unknown scene \"{wanted}\". Scenes: {names}")
        })
}

/// Default quality in a 1600x900 window, silent, no briefing that stops time.
pub fn settings() -> GameSettings {
    let mut settings = GameSettings::default();
    settings.graphics.display_mode = DisplayMode::Windowed;
    settings.audio.muted = true;
    settings.show_quarterly_briefing = false;
    settings
}

pub struct BenchPlugin(pub BenchScene);

impl Plugin for BenchPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.0)
            // The window has no focus: without this Bevy slows it to 60 Hz.
            .insert_resource(WinitSettings {
                focused_mode: UpdateMode::Continuous,
                unfocused_mode: UpdateMode::Continuous,
            })
            .add_plugins((
                FrameTimeDiagnosticsPlugin::new(HISTORY),
                EntityCountDiagnosticsPlugin::new(HISTORY),
            ))
            .init_resource::<TickTimes>()
            .add_systems(
                Update,
                (
                    (
                        use_second_monitor,
                        start_scene.run_if(run_once),
                        keep_clock_running,
                        push_front,
                        before_tick,
                    )
                        .chain()
                        .before(ui::advance_continuous_time),
                    after_tick.after(ui::advance_continuous_time),
                ),
            )
            .add_systems(
                Update,
                follow_path.after(sync_camera_mode).before(orbit_camera),
            )
            .add_systems(Last, report);
    }
}

/// Leaves the primary screen free for whoever is using the PC.
fn use_second_monitor(
    monitors: Query<Entity, (With<Monitor>, Without<PrimaryMonitor>)>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut moved: Local<bool>,
) {
    if let (false, Some(monitor)) = (*moved, monitors.iter().next()) {
        window.position = WindowPosition::Centered(MonitorSelection::Entity(monitor));
        *moved = true;
    }
}

type UiStates<'w> = (
    ResMut<'w, ui::PoliticsUiState>,
    ResMut<'w, ui::EconomyUiState>,
    ResMut<'w, ui::WorldUiState>,
    ResMut<'w, ui::UiTab>,
    ResMut<'w, ui::InspectorTab>,
);

/// Same path as "Inizia Simulazione 2026", then the scene's view and speed.
#[allow(clippy::too_many_arguments)]
fn start_scene(
    scene: Res<BenchScene>,
    mut focus: ResMut<NationFocus>,
    mut phase: ResMut<NextState<PlayPhase>>,
    mut view: ResMut<NextState<MapView>>,
    mut presentation: ResMut<GlobePresentation>,
    mut world: ui::WorldResources,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut news: ResMut<NewsLog>,
    mut states: UiStates,
    mut clock: ResMut<GameClock>,
    mut time_speed: ResMut<ClockSpeed>,
) {
    ui::begin_run(
        PLAYER,
        true,
        crate::nexus::ScenarioId::Sandbox2026,
        &ui::CustomLeaderDraft::default(),
        &mut focus,
        &mut phase,
        &mut view,
        &mut world,
        &mut economies,
        &mut news,
        &mut states.0,
        &mut states.1,
        &mut states.2,
        &mut states.3,
        &mut states.4,
        &mut clock,
        &mut time_speed,
    );
    *world.rng = crate::rng::SimRng::from_state(SEED);
    view.set_if_different(scene.view());
    if *scene == BenchScene::GlobeSatellite {
        *presentation = GlobePresentation::Geographic;
    }
    time_speed.set_speed(scene.speed());
}

/// Nobody is there to answer: drop everything that would stop the clock.
fn keep_clock_running(overlay: Res<crate::overlay::UiOverlayState>, mut world: ui::WorldResources) {
    if ui::time_blocked(&overlay, &world) {
        world.events.pending = None;
        world.mandate.outcome = None;
        world.mandate.pending_quarterly_report = None;
        world.mandate.council.open = false;
        world.mandate.council.finales.clear();
        world.nexus.pending_call = None;
        world.wars.aftermath.recap = None;
        for war in &mut world.wars.fronts {
            war.log.prompt = false;
        }
    }
}

/// Ukraine advances into Russia by two points a second, the case of #207: every
/// step repaints the front in the largest country.
fn push_front(
    time: Res<Time<Real>>,
    scene: Res<BenchScene>,
    mut wars: ResMut<crate::war::ActiveWars>,
) {
    if !matches!(*scene, BenchScene::MapFront | BenchScene::GlobeFront) {
        return;
    }
    let advance = (f64::from(time.elapsed_secs()) * 2.0).min(90.0);
    for war in &mut wars.fronts {
        if war.attacker == PLAYER {
            war.attacker_progress = -advance;
        }
    }
}

/// Camera target `(lat, lon, zoom)` at `turn` (0..1, closed path). Zoom is the
/// orbit distance on the globe and the visible height in degrees on the map.
fn camera_path(scene: BenchScene, turn: f32) -> (f32, f32, f32) {
    let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
    match scene {
        BenchScene::GlobePolitical | BenchScene::GlobeSatellite => {
            (25.0 + 20.0 * sin, turn * 360.0 - 180.0, 4.2 + 1.2 * cos)
        }
        BenchScene::GlobeFront => (52.0 + 2.0 * sin, 40.0 + 4.0 * cos, 3.2 + 0.3 * sin),
        BenchScene::MapWar | BenchScene::MapFront => {
            (48.0 + 2.0 * sin, 36.0 + 4.0 * cos, 17.0 + 6.0 * sin)
        }
        BenchScene::Map8x => (45.0 + 6.0 * sin, 20.0 + 25.0 * cos, 65.0 + 25.0 * sin),
    }
}

fn follow_path(
    time: Res<Time<Real>>,
    scene: Res<BenchScene>,
    mut camera: Single<(&mut OrbitCamera, &mut MapCamera)>,
) {
    let turn = (time.elapsed_secs() / MEASURE.as_secs_f32()).fract();
    let (lat, lon, zoom) = camera_path(*scene, turn);
    let (orbit, map) = &mut *camera;
    match scene.view() {
        MapView::Globe => orbit.look_at(lat, lon, zoom),
        MapView::Map => {
            map.center = crate::map::flat_project(f64::from(lon), f64::from(lat));
            map.height = zoom;
        }
    }
}

/// Wall time of each simulated day, with the moment it ended.
#[derive(Resource, Default)]
struct TickTimes {
    started: Option<(Instant, u32)>,
    days: Vec<(Instant, f64)>,
}

fn before_tick(mut ticks: ResMut<TickTimes>, clock: Res<GameClock>) {
    ticks.started = Some((Instant::now(), clock.day));
}

fn after_tick(mut ticks: ResMut<TickTimes>, clock: Res<GameClock>) {
    let now = Instant::now();
    if let Some((start, day)) = ticks.started.take() {
        let days = clock.day.saturating_sub(day);
        if days > 0 {
            let millis = (now - start).as_secs_f64() * 1000.0 / f64::from(days);
            ticks.days.push((now, millis));
        }
    }
}

/// Nearest-rank percentile of an ascending slice.
fn percentile(sorted: &[f64], percent: f64) -> f64 {
    let rank = (percent / 100.0 * sorted.len() as f64).ceil() as usize;
    sorted[rank.clamp(1, sorted.len()) - 1]
}

fn summary(mut values: Vec<f64>) -> Value {
    if values.is_empty() {
        return Value::Null;
    }
    values.sort_by(f64::total_cmp);
    let round = |value: f64| (value * 1000.0).round() / 1000.0;
    json!({
        "count": values.len(),
        "median": round(percentile(&values, 50.0)),
        "p95": round(percentile(&values, 95.0)),
        "p99": round(percentile(&values, 99.0)),
        "min": round(values[0]),
        "max": round(values[values.len() - 1]),
    })
}

static REPORTED: AtomicBool = AtomicBool::new(false);

/// False when the window was closed before the measurement ended.
pub(crate) fn reported() -> bool {
    REPORTED.load(Ordering::Relaxed)
}

#[allow(clippy::too_many_arguments)]
fn report(
    time: Res<Time<Real>>,
    scene: Res<BenchScene>,
    diagnostics: Res<DiagnosticsStore>,
    ticks: Res<TickTimes>,
    adapter: Res<RenderAdapterInfo>,
    window: Single<&Window, With<PrimaryWindow>>,
    clock: Res<GameClock>,
    mut exit: MessageWriter<AppExit>,
    mut done: Local<bool>,
) {
    if *done || time.elapsed() < WARM_UP + MEASURE {
        return;
    }
    *done = true;
    let from = time.startup() + WARM_UP;
    let recorded = |path: &DiagnosticPath| {
        let values = diagnostics.get(path).into_iter();
        let values = values.flat_map(Diagnostic::measurements);
        summary(
            values
                .filter(|m| m.time >= from)
                .map(|m| m.value)
                .collect::<Vec<_>>(),
        )
    };
    let tick_ms = summary(
        ticks
            .days
            .iter()
            .filter(|(end, _)| *end >= from)
            .map(|(_, millis)| *millis)
            .collect(),
    );
    let report = json!({
        "scene": scene.name(),
        "version": env!("CARGO_PKG_VERSION"),
        "profile": if cfg!(debug_assertions) { "debug" } else { "release" },
        "adapter": adapter.name,
        "backend": format!("{:?}", adapter.backend),
        "driver": adapter.driver_info,
        "resolution": [window.physical_width(), window.physical_height()],
        "seed": SEED,
        "player": PLAYER,
        "warm_up_s": WARM_UP.as_secs(),
        "measured_s": MEASURE.as_secs(),
        "last_day": clock.day,
        "frame_ms": recorded(&FrameTimeDiagnosticsPlugin::FRAME_TIME),
        "entities": recorded(&EntityCountDiagnosticsPlugin::ENTITY_COUNT),
        "tick_ms": tick_ms,
    });
    println!("{report:#}");
    REPORTED.store(true, Ordering::Relaxed);
    exit.write(AppExit::Success);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Option<BenchScene>, String> {
        scene_from_args(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn every_scene_is_reachable_by_name_and_typos_are_reported() {
        assert_eq!(parse(&["game.exe"]), Ok(None));
        for scene in BenchScene::ALL {
            assert_eq!(
                parse(&["game.exe", "--bench", scene.name()]),
                Ok(Some(scene))
            );
        }
        assert!(parse(&["game.exe", "--bench", "moon"])
            .unwrap_err()
            .contains("map-war"));
        assert!(parse(&["game.exe", "--bench"]).is_err());
    }

    #[test]
    fn percentiles_use_the_nearest_rank() {
        let values: Vec<f64> = (1..=200).map(f64::from).collect();
        assert_eq!(percentile(&values, 50.0), 100.0);
        assert_eq!(percentile(&values, 95.0), 190.0);
        assert_eq!(percentile(&values, 99.0), 198.0);
        assert_eq!(percentile(&[7.0], 99.0), 7.0);
        assert_eq!(summary(Vec::new()), Value::Null);
    }

    /// The path is walked more than once: a jump would end up in the numbers.
    #[test]
    fn camera_paths_close_without_a_jump() {
        for scene in BenchScene::ALL {
            let (lat, lon, zoom) = camera_path(scene, 0.0);
            let (end_lat, end_lon, end_zoom) = camera_path(scene, 1.0);
            assert!((lat - end_lat).abs() < 1e-3, "{scene:?}");
            assert!(
                (end_lon - lon)
                    .rem_euclid(360.0)
                    .min((lon - end_lon).rem_euclid(360.0))
                    < 1e-3,
                "{scene:?}"
            );
            assert!((zoom - end_zoom).abs() < 1e-3, "{scene:?}");
        }
    }
}
