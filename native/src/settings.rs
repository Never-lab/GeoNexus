//! Port of `src/engine/settings.ts`: persistent audio & graphics settings.
//!
//! Defaults, ranges and per-field sanitization match the web schema; the
//! storage key `geonexus2026_settings_v1` maps to
//! `native/_userdata/settings.json` (JSON, camelCase).

use std::path::{Path, PathBuf};

use bevy::anti_alias::fxaa::Fxaa;
use bevy::pbr::{ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel};
use bevy::prelude::*;
use bevy::window::{
    Monitor, MonitorSelection, PrimaryMonitor, PrimaryWindow, WindowMode, WindowPosition,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DEFAULT_MASTER_VOLUME: f32 = 0.7;
pub const DEFAULT_MUSIC_VOLUME: f32 = 0.45;
pub const DEFAULT_SFX_VOLUME: f32 = 0.75;

pub fn settings_path() -> PathBuf {
    crate::save::runtime_base_dir().join("_userdata/settings.json")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DisplayMode {
    #[default]
    Fullscreen,
    Borderless,
    Windowed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GraphicsQuality {
    #[default]
    High,
    Balanced,
    Performance,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AudioSettings {
    pub muted: bool,
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            muted: false,
            master_volume: DEFAULT_MASTER_VOLUME,
            music_volume: DEFAULT_MUSIC_VOLUME,
            sfx_volume: DEFAULT_SFX_VOLUME,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GraphicsSettings {
    pub display_mode: DisplayMode,
    pub quality: GraphicsQuality,
    pub cap_dpr: bool,
    pub reduced_animations: bool,
    pub show_fps: bool,
}

impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::Fullscreen,
            quality: GraphicsQuality::High,
            cap_dpr: false,
            reduced_animations: false,
            show_fps: false,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct GameSettings {
    pub audio: AudioSettings,
    pub graphics: GraphicsSettings,
    #[serde(default = "default_true")]
    pub show_quarterly_briefing: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            audio: AudioSettings::default(),
            graphics: GraphicsSettings::default(),
            show_quarterly_briefing: true,
        }
    }
}

fn clamp01_f32(value: f32, fallback: f32) -> f32 {
    if !value.is_finite() {
        fallback
    } else {
        value.clamp(0.0, 1.0)
    }
}

fn clamp01_json(value: Option<&Value>, fallback: f32) -> f32 {
    match value.and_then(Value::as_f64) {
        Some(number) if number.is_finite() => (number as f32).clamp(0.0, 1.0),
        _ => fallback,
    }
}

fn parse_bool(value: Option<&Value>, fallback: bool) -> bool {
    value.and_then(Value::as_bool).unwrap_or(fallback)
}

fn parse_display_mode(value: Option<&Value>) -> DisplayMode {
    match value.and_then(Value::as_str) {
        Some("fullscreen") => DisplayMode::Fullscreen,
        Some("borderless") => DisplayMode::Borderless,
        Some("windowed") => DisplayMode::Windowed,
        _ => DisplayMode::Fullscreen,
    }
}

fn parse_quality(value: Option<&Value>) -> GraphicsQuality {
    match value.and_then(Value::as_str) {
        Some("high") => GraphicsQuality::High,
        Some("balanced") => GraphicsQuality::Balanced,
        Some("performance") => GraphicsQuality::Performance,
        _ => GraphicsQuality::High,
    }
}

/// Per-field sanitized parse of the JSON document (web `loadGameSettings`).
pub fn parse_settings_value(value: &Value) -> GameSettings {
    let defaults = GameSettings::default();
    let audio = value.get("audio");
    let graphics = value.get("graphics");
    GameSettings {
        audio: AudioSettings {
            muted: parse_bool(audio.and_then(|a| a.get("muted")), defaults.audio.muted),
            master_volume: clamp01_json(
                audio.and_then(|a| a.get("masterVolume")),
                defaults.audio.master_volume,
            ),
            music_volume: clamp01_json(
                audio.and_then(|a| a.get("musicVolume")),
                defaults.audio.music_volume,
            ),
            sfx_volume: clamp01_json(
                audio.and_then(|a| a.get("sfxVolume")),
                defaults.audio.sfx_volume,
            ),
        },
        graphics: GraphicsSettings {
            display_mode: parse_display_mode(graphics.and_then(|g| g.get("displayMode"))),
            quality: parse_quality(graphics.and_then(|g| g.get("quality"))),
            cap_dpr: parse_bool(
                graphics.and_then(|g| g.get("capDpr")),
                defaults.graphics.cap_dpr,
            ),
            reduced_animations: parse_bool(
                graphics.and_then(|g| g.get("reducedAnimations")),
                defaults.graphics.reduced_animations,
            ),
            show_fps: parse_bool(
                graphics.and_then(|g| g.get("showFps")),
                defaults.graphics.show_fps,
            ),
        },
        show_quarterly_briefing: parse_bool(
            value.get("showQuarterlyBriefing"),
            defaults.show_quarterly_briefing,
        ),
    }
}

/// Sanitize like web `saveGameSettings`: volumes clamped to 0..1 with
/// fallback on non-finite values, everything else already strongly typed.
pub fn sanitize_settings(settings: &GameSettings) -> GameSettings {
    let defaults = GameSettings::default();
    GameSettings {
        audio: AudioSettings {
            muted: settings.audio.muted,
            master_volume: clamp01_f32(settings.audio.master_volume, defaults.audio.master_volume),
            music_volume: clamp01_f32(settings.audio.music_volume, defaults.audio.music_volume),
            sfx_volume: clamp01_f32(settings.audio.sfx_volume, defaults.audio.sfx_volume),
        },
        graphics: settings.graphics.clone(),
        show_quarterly_briefing: settings.show_quarterly_briefing,
    }
}

pub fn load_settings_from(path: &Path) -> GameSettings {
    let Ok(text) = std::fs::read_to_string(path) else {
        return GameSettings::default();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return GameSettings::default();
    };
    parse_settings_value(&value)
}

pub fn load_settings() -> GameSettings {
    load_settings_from(&settings_path())
}

pub fn save_settings_to(path: &Path, settings: &GameSettings) -> Result<(), String> {
    let sanitized = sanitize_settings(settings);
    let text = serde_json::to_string(&sanitized).map_err(|err| err.to_string())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text.as_bytes()).map_err(|err| err.to_string())?;
    if let Err(err) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(err.to_string());
    }
    Ok(())
}

/// Pure mapping `DisplayMode` -> Bevy `WindowMode`.
///
/// "Schermo Intero" uses exclusive fullscreen where it is stable; on Windows
/// exclusive fullscreen `WindowMode::Fullscreen(Primary, Current)` loses the
/// wgpu surface/device at startup on the tested AMD driver (Bevy 0.20/wgpu 30),
/// so it falls back to borderless fullscreen (`DisplayMode::Borderless` stays
/// borderless fullscreen, `Windowed` stays windowed).
pub fn window_mode_for(mode: DisplayMode) -> WindowMode {
    match mode {
        DisplayMode::Fullscreen => {
            #[cfg(target_os = "windows")]
            {
                WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
            }
            #[cfg(not(target_os = "windows"))]
            {
                WindowMode::Fullscreen(
                    MonitorSelection::Primary,
                    bevy::window::VideoModeSelection::Current,
                )
            }
        }
        DisplayMode::Borderless => WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
        DisplayMode::Windowed => WindowMode::Windowed,
    }
}

/// Electron `getWindowedBounds` formula on the monitor logical size (Bevy
/// exposes the full monitor size, not the OS work area: documented deviation).
pub fn windowed_size(monitor_width: f32, monitor_height: f32) -> (f32, f32) {
    let width = (monitor_width - 40.0).clamp(1120.0, 1480.0);
    let height = (monitor_height - 40.0).clamp(700.0, 920.0);
    (width, height)
}

/// Native graphics profile derived from quality + DPR cap.
///
/// `cap_dpr` has no true backbuffer pixel cap without an offscreen render
/// target; it folds the anti-aliasing tier to 1x (Fxaa off, MSAA off) while
/// keeping the scene effects tied to `quality`, and it is persisted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphicsProfile {
    pub fxaa: bool,
    pub msaa: Msaa,
    pub ssao: Option<ScreenSpaceAmbientOcclusionQualityLevel>,
    pub atmosphere: bool,
    pub stars: bool,
}

pub fn graphics_profile(settings: &GraphicsSettings) -> GraphicsProfile {
    // Bevy 0.20 Screen Space Ambient Occlusion (VBAO/XeGTAO) requires `Msaa::Off`
    // and pairs with FXAA for smooth anti-aliased edges + real-time contact AO.
    let (fxaa, msaa, ssao, scene) = match settings.quality {
        GraphicsQuality::High => (
            true,
            Msaa::Off,
            Some(ScreenSpaceAmbientOcclusionQualityLevel::High),
            true,
        ),
        GraphicsQuality::Balanced => (
            true,
            Msaa::Off,
            Some(ScreenSpaceAmbientOcclusionQualityLevel::Medium),
            true,
        ),
        GraphicsQuality::Performance => (false, Msaa::Off, None, false),
    };
    if settings.cap_dpr {
        GraphicsProfile {
            fxaa: false,
            msaa: Msaa::Off,
            ssao: None,
            atmosphere: scene,
            stars: scene,
        }
    } else {
        GraphicsProfile {
            fxaa,
            msaa,
            ssao,
            atmosphere: scene,
            stars: scene,
        }
    }
}

/// Web `computeMapDpr` parity (documented, used only for the tests/notes):
/// `capDpr || performance -> 1`, `balanced -> min(dpr, 1.25)`,
/// `high -> min(dpr, 2)`.
#[allow(dead_code)] // documented web computeMapDpr parity, covered by tests
pub fn map_dpr(settings: &GraphicsSettings, native_dpr: f32) -> f32 {
    if settings.cap_dpr || settings.quality == GraphicsQuality::Performance {
        1.0
    } else if settings.quality == GraphicsQuality::Balanced {
        native_dpr.min(1.25)
    } else {
        native_dpr.min(2.0)
    }
}

#[derive(Resource, Default)]
pub struct AppliedDisplayMode(pub Option<DisplayMode>);

#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct FpsMeter {
    pub frames: u32,
    pub elapsed: f32,
    pub value: Option<u32>,
}

impl FpsMeter {
    pub fn reset(&mut self) {
        self.frames = 0;
        self.elapsed = 0.0;
        self.value = None;
    }

    pub fn tick(&mut self, delta_secs: f32) {
        if !delta_secs.is_finite() || delta_secs < 0.0 {
            return;
        }
        self.frames += 1;
        self.elapsed += delta_secs;
        if self.elapsed >= 0.5 {
            self.value = Some((self.frames as f32 / self.elapsed).round() as u32);
            self.frames = 0;
            self.elapsed = 0.0;
        }
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        // `main.rs` already creates the primary window with the saved display
        // mode. Mark it as applied so the first Update does not reassign the
        // same fullscreen mode (which reconfigures the swapchain mid-first
        // frame and can lose the surface/device on some Windows drivers).
        let initial_mode = app
            .world()
            .get_resource::<GameSettings>()
            .map(|settings| settings.graphics.display_mode);
        app.init_resource::<GameSettings>()
            .insert_resource(AppliedDisplayMode(initial_mode))
            .init_resource::<FpsMeter>()
            .add_systems(
                Update,
                (
                    apply_display_mode,
                    apply_graphics_profile,
                    persist_settings_changes,
                    update_fps_meter,
                )
                    .chain(),
            );
    }
}

fn apply_display_mode(
    settings: Res<GameSettings>,
    mut applied: ResMut<AppliedDisplayMode>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    monitors: Query<&Monitor, With<PrimaryMonitor>>,
) {
    let mode = settings.graphics.display_mode;
    if applied.0 == Some(mode) {
        return;
    }
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    applied.0 = Some(mode);
    window.mode = window_mode_for(mode);
    match mode {
        DisplayMode::Fullscreen | DisplayMode::Borderless => {
            window.resizable = false;
            window.decorations = false;
        }
        DisplayMode::Windowed => {
            window.resizable = true;
            window.decorations = true;
            let (monitor_w, monitor_h) = monitors
                .iter()
                .next()
                .map(|monitor| {
                    let scale = if monitor.scale_factor > 0.0 {
                        monitor.scale_factor as f32
                    } else {
                        1.0
                    };
                    (
                        monitor.physical_width as f32 / scale,
                        monitor.physical_height as f32 / scale,
                    )
                })
                .unwrap_or((1920.0, 1080.0));
            let (width, height) = windowed_size(monitor_w, monitor_h);
            window.resolution.set(width, height);
            window.position = WindowPosition::Centered(MonitorSelection::Primary);
        }
    }
}

fn apply_graphics_profile(
    mut commands: Commands,
    settings: Res<GameSettings>,
    mut applied: Local<Option<(GraphicsQuality, bool)>>,
    cameras: Query<Entity, With<Camera3d>>,
) {
    let key = (settings.graphics.quality, settings.graphics.cap_dpr);
    if *applied == Some(key) {
        return;
    }
    *applied = Some(key);
    let profile = graphics_profile(&settings.graphics);
    for entity in &cameras {
        if profile.fxaa {
            commands.entity(entity).insert(Fxaa::default());
        } else {
            commands.entity(entity).remove::<Fxaa>();
        }
        commands.entity(entity).insert(profile.msaa);
        if let Some(quality_level) = profile.ssao {
            commands.entity(entity).insert(ScreenSpaceAmbientOcclusion {
                quality_level,
                radius: 0.35,
                constant_object_thickness: 0.22,
            });
        } else {
            commands
                .entity(entity)
                .remove::<ScreenSpaceAmbientOcclusion>();
        }
    }
}

fn persist_settings_changes(settings: Res<GameSettings>, mut last: Local<Option<GameSettings>>) {
    match last.as_ref() {
        None => *last = Some(settings.clone()),
        Some(previous) if previous != &*settings => {
            if let Err(err) = save_settings_to(&settings_path(), &settings) {
                warn!("Failed to save settings: {err}");
            }
            *last = Some(settings.clone());
        }
        _ => {}
    }
}

fn update_fps_meter(
    time: Res<Time>,
    settings: Res<GameSettings>,
    mut meter: ResMut<FpsMeter>,
    mut last_show: Local<bool>,
) {
    if *last_show != settings.graphics.show_fps {
        *last_show = settings.graphics.show_fps;
        meter.reset();
    }
    meter.tick(time.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_settings_path(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("geonexus-settings-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir.join("settings.json")
    }

    #[test]
    fn defaults_match_web_settings_ts() {
        let settings = GameSettings::default();
        assert!(!settings.audio.muted);
        assert_eq!(settings.audio.master_volume, 0.7);
        assert_eq!(settings.audio.music_volume, 0.45);
        assert_eq!(settings.audio.sfx_volume, 0.75);
        assert_eq!(settings.graphics.display_mode, DisplayMode::Fullscreen);
        assert_eq!(settings.graphics.quality, GraphicsQuality::High);
        assert!(!settings.graphics.cap_dpr);
        assert!(!settings.graphics.reduced_animations);
        assert!(!settings.graphics.show_fps);
        assert!(settings.show_quarterly_briefing);
    }

    #[test]
    fn serialized_keys_are_camel_case() {
        let text = serde_json::to_string(&GameSettings::default()).expect("encode");
        let value: Value = serde_json::from_str(&text).expect("decode");
        assert_eq!(value["audio"]["masterVolume"], 0.7);
        assert_eq!(value["audio"]["musicVolume"], 0.45);
        assert_eq!(value["audio"]["sfxVolume"], 0.75);
        assert_eq!(value["graphics"]["displayMode"], "fullscreen");
        assert_eq!(value["graphics"]["quality"], "high");
        assert_eq!(value["graphics"]["capDpr"], false);
        assert_eq!(value["graphics"]["reducedAnimations"], false);
        assert_eq!(value["graphics"]["showFps"], false);
        assert_eq!(value["showQuarterlyBriefing"], true);
        let decoded: GameSettings = serde_json::from_str(&text).expect("roundtrip");
        assert_eq!(decoded, GameSettings::default());
    }

    #[test]
    fn load_sanitizes_partial_bad_ranges_enums_and_types() {
        let value = serde_json::json!({
            "audio": {
                "muted": "yes",
                "masterVolume": 2.5,
                "musicVolume": -1.0,
                "sfxVolume": "loud"
            },
            "graphics": {
                "displayMode": "retina",
                "quality": "ultra",
                "capDpr": 1,
                "reducedAnimations": true,
                "showFps": "no"
            }
        });
        let parsed = parse_settings_value(&value);
        assert!(!parsed.audio.muted);
        assert_eq!(parsed.audio.master_volume, 1.0);
        assert_eq!(parsed.audio.music_volume, 0.0);
        assert_eq!(parsed.audio.sfx_volume, 0.75);
        assert_eq!(parsed.graphics.display_mode, DisplayMode::Fullscreen);
        assert_eq!(parsed.graphics.quality, GraphicsQuality::High);
        assert!(!parsed.graphics.cap_dpr);
        assert!(parsed.graphics.reduced_animations);
        assert!(!parsed.graphics.show_fps);

        let partial = parse_settings_value(&serde_json::json!({
            "graphics": { "displayMode": "borderless", "quality": "performance" }
        }));
        assert_eq!(partial.graphics.display_mode, DisplayMode::Borderless);
        assert_eq!(partial.graphics.quality, GraphicsQuality::Performance);
        assert_eq!(partial.audio, AudioSettings::default());
    }

    #[test]
    fn broken_json_loads_defaults() {
        let path = temp_settings_path("broken");
        std::fs::write(&path, "{not json").expect("write");
        assert_eq!(load_settings_from(&path), GameSettings::default());
        assert_eq!(
            load_settings_from(&path.with_file_name("missing.json")),
            GameSettings::default()
        );
    }

    #[test]
    fn save_roundtrip_clamps_and_persists() {
        let path = temp_settings_path("roundtrip");
        let mut settings = GameSettings::default();
        settings.audio.muted = true;
        settings.audio.master_volume = 4.0;
        settings.audio.music_volume = f32::NAN;
        settings.audio.sfx_volume = -0.5;
        settings.graphics.display_mode = DisplayMode::Windowed;
        settings.graphics.quality = GraphicsQuality::Balanced;
        settings.graphics.cap_dpr = true;
        settings.graphics.reduced_animations = true;
        settings.graphics.show_fps = true;
        save_settings_to(&path, &settings).expect("save");
        let loaded = load_settings_from(&path);
        assert!(loaded.audio.muted);
        assert_eq!(loaded.audio.master_volume, 1.0);
        assert_eq!(loaded.audio.music_volume, 0.45);
        assert_eq!(loaded.audio.sfx_volume, 0.0);
        assert_eq!(loaded.graphics.display_mode, DisplayMode::Windowed);
        assert_eq!(loaded.graphics.quality, GraphicsQuality::Balanced);
        assert!(loaded.graphics.cap_dpr);
        assert!(loaded.graphics.reduced_animations);
        assert!(loaded.graphics.show_fps);
        let _ = std::fs::remove_dir_all(path.parent().expect("parent"));
    }

    #[test]
    fn display_mode_mapping_uses_distinct_window_modes() {
        #[cfg(target_os = "windows")]
        assert_eq!(
            window_mode_for(DisplayMode::Fullscreen),
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        );
        #[cfg(not(target_os = "windows"))]
        assert_eq!(
            window_mode_for(DisplayMode::Fullscreen),
            WindowMode::Fullscreen(
                MonitorSelection::Primary,
                bevy::window::VideoModeSelection::Current
            )
        );
        assert_eq!(
            window_mode_for(DisplayMode::Borderless),
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        );
        assert_eq!(window_mode_for(DisplayMode::Windowed), WindowMode::Windowed);
    }

    #[test]
    fn windowed_size_matches_electron_bounds_formula() {
        assert_eq!(windowed_size(1920.0, 1080.0), (1480.0, 920.0));
        assert_eq!(windowed_size(1280.0, 800.0), (1240.0, 760.0));
        assert_eq!(windowed_size(1024.0, 600.0), (1120.0, 700.0));
        assert_eq!(windowed_size(3840.0, 2160.0), (1480.0, 920.0));
    }

    #[test]
    fn graphics_profile_matches_quality_and_cap_dpr() {
        let mut graphics = GraphicsSettings::default();
        let high = graphics_profile(&graphics);
        assert!(high.fxaa);
        assert_eq!(high.msaa, Msaa::Off);
        assert_eq!(
            high.ssao,
            Some(ScreenSpaceAmbientOcclusionQualityLevel::High)
        );
        assert!(high.atmosphere && high.stars);

        graphics.quality = GraphicsQuality::Balanced;
        let balanced = graphics_profile(&graphics);
        assert!(balanced.fxaa);
        assert_eq!(balanced.msaa, Msaa::Off);
        assert_eq!(
            balanced.ssao,
            Some(ScreenSpaceAmbientOcclusionQualityLevel::Medium)
        );
        assert!(balanced.atmosphere && balanced.stars);

        graphics.quality = GraphicsQuality::Performance;
        let performance = graphics_profile(&graphics);
        assert!(!performance.fxaa);
        assert_eq!(performance.msaa, Msaa::Off);
        assert_eq!(performance.ssao, None);
        assert!(!performance.atmosphere && !performance.stars);

        graphics.quality = GraphicsQuality::High;
        graphics.cap_dpr = true;
        let capped = graphics_profile(&graphics);
        assert!(!capped.fxaa);
        assert_eq!(capped.msaa, Msaa::Off);
        assert_eq!(capped.ssao, None);
        assert!(capped.atmosphere && capped.stars);

        graphics.quality = GraphicsQuality::Performance;
        let capped_perf = graphics_profile(&graphics);
        assert!(!capped_perf.atmosphere && !capped_perf.stars);
    }

    #[test]
    fn map_dpr_matches_web_compute_map_dpr() {
        let mut graphics = GraphicsSettings::default();
        assert_eq!(map_dpr(&graphics, 2.0), 2.0);
        assert_eq!(map_dpr(&graphics, 3.0), 2.0);
        graphics.quality = GraphicsQuality::Balanced;
        assert_eq!(map_dpr(&graphics, 2.0), 1.25);
        assert_eq!(map_dpr(&graphics, 1.0), 1.0);
        graphics.quality = GraphicsQuality::Performance;
        assert_eq!(map_dpr(&graphics, 2.0), 1.0);
        graphics.quality = GraphicsQuality::High;
        graphics.cap_dpr = true;
        assert_eq!(map_dpr(&graphics, 2.0), 1.0);
    }

    #[test]
    fn fps_meter_samples_half_second_windows() {
        let mut meter = FpsMeter::default();
        for _ in 0..30 {
            meter.tick(1.0 / 60.0);
        }
        assert_eq!(meter.value, Some(60));
        assert_eq!(meter.frames, 0);
        meter.reset();
        assert_eq!(meter.value, None);
    }
}
