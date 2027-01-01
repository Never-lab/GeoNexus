use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::{Hdr, ScalingMode};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::GeneratedEnvironmentMapLight;
use bevy::pbr::{ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel};
use bevy::post_process::bloom::{Bloom, BloomCompositeMode, BloomPrefilter};
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
    window::PrimaryWindow,
};
use bevy_egui::input::EguiWantsInput;

use crate::{
    countries::lat_lon_to_vec3,
    economy::NationEconomy,
    game::{MapView, PlayPhase},
    globe::GLOBE_RADIUS,
    overlay::UiOverlayState,
    picking::{clear_map_hover, shell_blocks_pointer, NationFocus, ShellPointerBlock},
    settings::GameSettings,
};

// Orbit distance range vs GLOBE_RADIUS = 2.0: MIN_DISTANCE (2.6) is close
// enough for nation detail, MAX_DISTANCE (7.0) still frames the whole globe
// at the default 45° FOV. Web Globe3D uses 2.65..7.2.
const MIN_DISTANCE: f32 = GLOBE_RADIUS + 0.6;
const MAX_DISTANCE: f32 = GLOBE_RADIUS * 3.5;
const START_DISTANCE: f32 = 5.1;
// Initial framing on Europe (slightly west of central Europe so Europe sits
// cleanly in the open viewport beside the left start menu).
const START_EUROPE_LAT: f32 = 47.0;
const START_EUROPE_LON: f32 = 5.0;
// Framing distance after a focus glide when starting far out (web targetDist).
const FOCUS_DISTANCE: f32 = 3.85;
const FOCUS_DURATION: f32 = 0.6;
const YAW_SPEED: f32 = 0.005;
const PITCH_SPEED: f32 = 0.005;
const ZOOM_SPEED: f32 = 0.12;
const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.05;
const MAP_MIN_HEIGHT: f32 = 4.2;
const MAP_HEIGHT: f32 = 200.0;
const MAP_MAX_HEIGHT: f32 = 229.36;
const MAP_WORLD_WIDTH: f32 = 360.0;
/// Distance from the map ground plane (`z = 0`) along the camera viewing ray.
/// Large enough to prevent near-plane clipping of tilted 3D miniatures and arcs.
pub(crate) const MAP_CAMERA_DIST: f32 = 90.0;
/// Above this orthographic height the flat map stays pure top-down (0° tilt)
/// so global framing fits edge-to-edge; below it the camera smoothly tilts into
/// a dramatic 2.5D tabletop War Room angle (up to ~44° at regional diorama zoom)
/// so 3D buildings, ships and military miniatures stand out in full relief.
const MAP_TILT_START_HEIGHT: f32 = 96.0;
const MAP_TILT_MAX_RAD: f32 = 0.77; // ~44° close-up isometric diorama angle
const MAP_TILT_HARD_MAX_RAD: f32 = 0.92; // ~53° with optional RMB tilt
const MAP_TILT_DRAG_SPEED: f32 = 0.0045;
/// Degrees of globe surface seen top to bottom per unit of camera altitude:
/// `2 * tan(45° / 2) / GLOBE_RADIUS`, in degrees (45° is the default FOV).
const GLOBE_DEG_PER_ALTITUDE: f32 = 23.73;
/// Map degrees shown top to bottom when a game opens on the player's nation.
const NATION_FRAME_HEIGHT: f32 = 24.0;

pub struct OrbitCameraPlugin;

impl Plugin for OrbitCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraFocus>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, (sync_camera_mode, orbit_camera).chain());
    }
}

/// Focus request channel, web `focusTarget {lat, lon, nonce}` parity: write a
/// new `nonce` (non-zero) to glide the orbit camera to (lat, lon). A
/// `distance` of 0 means "comfortable framing for the current zoom".
#[derive(Resource, Default, Clone, Copy)]
pub struct CameraFocus {
    pub lat: f32,
    pub lon: f32,
    pub nonce: u64,
    pub distance: f32,
}

#[derive(Component)]
pub(crate) struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    pub(crate) distance: f32,
    tween: Option<FocusTween>,
    focus_nonce: u64,
    selected_iso: Option<String>,
}

impl OrbitCamera {
    /// Frames a point at once, without the glide (benchmark camera path).
    pub(crate) fn look_at(&mut self, lat: f32, lon: f32, distance: f32) {
        start_focus_with(self, lat, lon, distance, true);
    }
}

#[derive(Clone, Copy)]
struct FocusTween {
    start_yaw: f32,
    start_pitch: f32,
    start_distance: f32,
    end_yaw: f32,
    end_pitch: f32,
    end_distance: f32,
    elapsed: f32,
}

#[derive(Component)]
pub(crate) struct MapCamera {
    pub(crate) center: Vec2,
    pub(crate) height: f32,
    /// Optional user adjustment on top of the automatic zoom-coupled 2.5D tilt
    /// (controlled via right-mouse vertical drag on the flat map).
    pub(crate) tilt_offset: f32,
    initial_frame_set: bool,
}

impl MapCamera {
    #[cfg(test)]
    pub(crate) fn at(height: f32) -> Self {
        Self {
            center: Vec2::ZERO,
            height,
            tilt_offset: 0.0,
            initial_frame_set: true,
        }
    }

    pub(crate) fn effective_tilt(&self) -> f32 {
        map_tilt_radians(self.height, self.tilt_offset)
    }
}

/// Smooth 2.5D tabletop War Room pitch angle (radians from vertical +Z).
/// Returns 0 at continental/global zoom (`height >= MAP_TILT_START_HEIGHT`)
/// and eases smoothly up to ~31° at regional zoom so 3D infrastructure and
/// military miniatures stand out in physical relief.
pub fn map_tilt_radians(height: f32, tilt_offset: f32) -> f32 {
    if !height.is_finite() || height >= MAP_TILT_START_HEIGHT {
        return 0.0;
    }
    let span = (MAP_TILT_START_HEIGHT - MAP_MIN_HEIGHT).max(1.0);
    let t = ((MAP_TILT_START_HEIGHT - height) / span).clamp(0.0, 1.0);
    let base = ease_in_out(t) * MAP_TILT_MAX_RAD;
    let offset_fade = ease_in_out((t * 1.6).clamp(0.0, 1.0));
    (base + tilt_offset * offset_fade).clamp(0.0, MAP_TILT_HARD_MAX_RAD)
}

/// Intersect the camera ray through `cursor` (logical viewport pixels) with the
/// flat map ground plane (`z = 0`). Works accurately for both top-down and
/// tilted 2.5D orthographic views.
pub fn map_cursor_to_world(
    camera: &Camera,
    cam_transform: &GlobalTransform,
    cursor: Vec2,
) -> Option<Vec2> {
    let ray = camera.viewport_to_world(cam_transform, cursor).ok()?;
    let dz = ray.direction.z;
    if dz.abs() < 1e-6 {
        return None;
    }
    let t = -ray.origin.z / dz;
    if !t.is_finite() || t <= 0.0 {
        return None;
    }
    let hit = ray.origin + *ray.direction * t;
    if hit.x.is_finite() && hit.y.is_finite() {
        Some(Vec2::new(hit.x, hit.y))
    } else {
        None
    }
}

/// Curated geographic focus target `(lat, lon, preferred_orbit_distance)` so
/// large/sprawling nations (like USA, Russia, Canada, China, Brazil, Australia)
/// frame their continental heartland cleanly rather than an east-coast capital
/// or an overseas territory.
pub fn nation_focus_target(iso: &str, fallback_lat: f32, fallback_lon: f32) -> (f32, f32, f32) {
    match iso {
        "380" => (42.5, 12.6, 3.85),   // Italia
        "840" => (39.5, -98.5, 4.45),  // Stati Uniti (continentali)
        "250" => (46.6, 2.3, 3.90),    // Francia metropolitana
        "724" => (40.2, -3.7, 3.90),   // Spagna
        "276" => (51.1, 10.4, 3.85),   // Germania
        "826" => (54.4, -2.5, 3.90),   // Regno Unito
        "643" => (61.0, 90.0, 4.75),   // Russia
        "156" => (35.8, 104.0, 4.40),  // Cina
        "124" => (56.5, -96.0, 4.55),  // Canada
        "076" => (-14.2, -51.9, 4.35), // Brasile
        "036" => (-25.3, 133.8, 4.30), // Australia
        "356" => (22.5, 79.0, 4.15),   // India
        "392" => (36.5, 138.0, 3.95),  // Giappone
        "804" => (49.0, 31.4, 3.90),   // Ucraina
        "792" => (39.0, 35.2, 3.95),   // Turchia
        "484" => (23.6, -102.5, 4.15), // Messico
        "032" => (-36.5, -64.0, 4.30), // Argentina
        "710" => (-29.0, 24.0, 4.10),  // Sudafrica
        "682" => (24.0, 45.0, 4.10),   // Arabia Saudita
        "360" => (-2.5, 118.0, 4.30),  // Indonesia
        _ => (fallback_lat, fallback_lon, FOCUS_DISTANCE),
    }
}

fn spawn_camera(
    mut commands: Commands,
    hdri: Option<Res<crate::hdri::ProceduralHdri>>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player_iso = player.iso();
    let (start_yaw, start_pitch) = yaw_pitch_for_lat_lon(START_EUROPE_LAT, START_EUROPE_LON);
    let orbit = OrbitCamera {
        yaw: start_yaw,
        pitch: start_pitch,
        distance: START_DISTANCE,
        tween: None,
        focus_nonce: 0,
        // Seed with the default initial selection so opening the main menu
        // stays framed over Europe until the user explicitly picks a nation.
        selected_iso: Some(player_iso.to_string()),
    };
    let europe_flat = crate::map::flat_project(12.0, 44.0);
    let mut cam = commands.spawn((
        Name::new("OrbitCamera"),
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        Tonemapping::TonyMcMapface,
        scene_bloom(),
        ScreenSpaceAmbientOcclusion {
            quality_level: ScreenSpaceAmbientOcclusionQualityLevel::High,
            radius: 0.35,
            constant_object_thickness: 0.22,
        },
        Fxaa::default(),
        orbit_transform(&orbit),
        orbit,
        MapCamera {
            center: europe_flat,
            height: MAP_HEIGHT,
            tilt_offset: 0.0,
            initial_frame_set: false,
        },
    ));
    if let Some(hdri) = hdri {
        cam.insert(GeneratedEnvironmentMapLight {
            environment_map: hdri.sky_cubemap.clone(),
            intensity: crate::hdri::GLOBE_ENV_INTENSITY,
            rotation: Quat::from_rotation_x(-FRAC_PI_2),
            affects_lightmapped_mesh_diffuse: true,
        });
    }
}

/// Exposed linear luminance below which nothing blooms: lit terrain, snow, sea
/// and unlit labels stay under it, explosions, muzzle flashes and beacons do not.
pub(crate) const BLOOM_THRESHOLD: f32 = 2.5;

/// Bloom for emissive HDR sources only (#180). `NATURAL` has threshold 0, which
/// veils every bright pixel; a threshold needs the additive composite.
pub(crate) fn scene_bloom() -> Bloom {
    Bloom {
        intensity: 0.12,
        prefilter: BloomPrefilter {
            threshold: BLOOM_THRESHOLD,
            threshold_softness: 0.3,
        },
        composite_mode: BloomCompositeMode::Additive,
        ..Bloom::NATURAL
    }
}

/// Degrees of globe surface seen top to bottom from `distance`; same unit as
/// `MapCamera::height`, so both views share one zoom scale.
pub(crate) fn globe_visible_height(distance: f32) -> f32 {
    (distance - GLOBE_RADIUS).max(0.0) * GLOBE_DEG_PER_ALTITUDE
}

/// Map `(center, height)` that shows what the globe camera is looking at.
fn map_pose_from_orbit(orbit: &OrbitCamera, tilt_offset: f32, viewport: Vec2) -> (Vec2, f32) {
    // A glide in progress counts as already arrived.
    let (yaw, pitch, distance) = orbit
        .tween
        .map_or((orbit.yaw, orbit.pitch, orbit.distance), |tween| {
            (tween.end_yaw, tween.end_pitch, tween.end_distance)
        });
    let lon = (-yaw.cos()).atan2(yaw.sin()).to_degrees();
    let height = globe_visible_height(distance).clamp(
        MAP_MIN_HEIGHT,
        map_max_fit_height(viewport).max(MAP_MIN_HEIGHT),
    );
    let center = clamp_map_center_tilted(
        crate::map::flat_project(f64::from(lon), f64::from(-pitch.to_degrees())),
        height,
        logical_viewport_aspect(Some(viewport)),
        map_tilt_radians(height, tilt_offset),
    );
    (center, height)
}

/// Globe `(yaw, pitch, distance)` that shows what the map camera is looking at.
fn orbit_pose_from_map(map: &MapCamera) -> (f32, f32, f32) {
    let lat = crate::map::inverse_miller_y(f64::from(map.center.y)) as f32;
    let (yaw, pitch) = yaw_pitch_for_lat_lon(lat, map.center.x);
    let distance = clamp_distance(GLOBE_RADIUS + map.height / GLOBE_DEG_PER_ALTITUDE);
    (yaw, pitch, distance)
}

/// Move the map to what the globe shows. The two zoom ranges differ, so when
/// the globe has not moved since the last switch the map keeps its exact pose
/// instead of a clamped copy of it.
fn carry_orbit_to_map(orbit: &OrbitCamera, map: &mut MapCamera, viewport: Vec2) {
    let (yaw, pitch, distance) = orbit_pose_from_map(map);
    let untouched = map.initial_frame_set
        && orbit.tween.is_none()
        && (lerp_angle(orbit.yaw, yaw, 1.0) - orbit.yaw).abs() < 1e-3
        && (orbit.pitch - pitch).abs() < 1e-3
        && (orbit.distance - distance).abs() < 1e-3;
    if !untouched {
        (map.center, map.height) = map_pose_from_orbit(orbit, map.tilt_offset, viewport);
        map.initial_frame_set = true;
    }
}

/// Mirror of `carry_orbit_to_map`.
fn carry_map_to_orbit(map: &MapCamera, orbit: &mut OrbitCamera, viewport: Vec2) {
    let (center, height) = map_pose_from_orbit(orbit, map.tilt_offset, viewport);
    if center.distance(map.center) > 0.02 || (height - map.height).abs() > 0.02 {
        (orbit.yaw, orbit.pitch, orbit.distance) = orbit_pose_from_map(map);
        orbit.tween = None;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_camera_mode(
    phase: Res<State<PlayPhase>>,
    view: Res<State<MapView>>,
    focus: Option<Res<NationFocus>>,
    economies: Query<&NationEconomy>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut camera: Single<(
        &mut Transform,
        &mut GlobalTransform,
        &mut Projection,
        &mut OrbitCamera,
        &mut MapCamera,
    )>,
    mut last: Local<Option<(PlayPhase, MapView)>>,
) {
    // Compare values: pressing the button of the active view also marks the
    // resource as changed and must not move the camera.
    let current = (**phase, **view);
    let previous = last.replace(current);
    if previous == Some(current) {
        return;
    }
    let switched_view =
        *phase == PlayPhase::Running && previous.is_some_and(|(before, _)| before == **phase);
    let selected = focus.as_deref().and_then(|focus| focus.selected.as_deref());
    let viewport = windows.iter().next().map_or(Vec2::new(1600.0, 900.0), |w| {
        Vec2::new(w.width(), w.height())
    });
    let (transform, camera_global, projection, orbit, map) = &mut *camera;
    if showing_map(**phase, **view) {
        if switched_view {
            carry_orbit_to_map(orbit, map, viewport);
        } else if let Some(economy) =
            selected.and_then(|iso| economies.iter().find(|e| e.iso_num == iso))
        {
            map.center = crate::map::flat_project(economy.lon, economy.lat);
            map.height = NATION_FRAME_HEIGHT;
            map.initial_frame_set = true;
        }
        let max_h = map_max_fit_height(viewport).max(MAP_MIN_HEIGHT);
        map.height = map.height.clamp(MAP_MIN_HEIGHT, max_h);
        map.center = clamp_map_center_tilted(
            map.center,
            map.height,
            logical_viewport_aspect(Some(viewport)),
            map.effective_tilt(),
        );
        **projection = Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: map.height,
            },
            ..OrthographicProjection::default_3d()
        });
        **transform = map_transform(map);
    } else {
        if switched_view {
            carry_map_to_orbit(map, orbit, viewport);
            // A nation picked on the map stays selected without pulling the
            // globe away from the point the player was looking at.
            orbit.selected_iso = selected.map(str::to_string);
        }
        **projection = Projection::Perspective(PerspectiveProjection::default());
        **transform = orbit_transform(orbit);
    }
    // Keep GlobalTransform synchronous with Transform before EguiPrimaryContextPass
    // projects country/city/plant labels on the same frame.
    **camera_global = GlobalTransform::from(**transform);
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct CameraInput<'w> {
    mouse_buttons: Res<'w, ButtonInput<MouseButton>>,
    mouse_motion: Res<'w, AccumulatedMouseMotion>,
    mouse_scroll: Res<'w, AccumulatedMouseScroll>,
    keys: Res<'w, ButtonInput<KeyCode>>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn orbit_camera(
    time: Res<Time>,
    phase: Res<State<PlayPhase>>,
    view: Res<State<MapView>>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    focus: Res<CameraFocus>,
    mut selected: Option<ResMut<NationFocus>>,
    overlay: Option<Res<UiOverlayState>>,
    settings: Option<Res<GameSettings>>,
    economies: Query<&NationEconomy>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut camera: Single<(
        &mut Transform,
        &mut Projection,
        &mut OrbitCamera,
        &mut MapCamera,
        &Camera,
        &mut GlobalTransform,
    )>,
    input: CameraInput,
    mut last_map_click: Local<Option<(f64, Vec2)>>,
) {
    let mouse_buttons = &input.mouse_buttons;
    let mouse_motion = &input.mouse_motion;
    let mouse_scroll = &input.mouse_scroll;
    let key_input = &input.keys;
    let pointer_blocked = shell_blocks_pointer(&egui, &block, windows.iter().next());
    let overlay_open = overlay
        .as_deref()
        .is_some_and(UiOverlayState::any_modal_open);
    let reduced = settings
        .as_deref()
        .is_some_and(|settings| settings.graphics.reduced_animations);
    if !pointer_blocked
        && interaction_clears_hover(
            mouse_buttons.just_pressed(MouseButton::Left),
            mouse_buttons.pressed(MouseButton::Left),
            mouse_motion.delta,
            mouse_scroll.delta.y,
        )
    {
        if let Some(focus) = selected.as_deref_mut() {
            clear_map_hover(focus);
        }
    }
    let (transform, projection, orbit, map, map_camera, camera_global) = &mut *camera;
    if showing_map(**phase, **view) {
        let viewport = windows
            .iter()
            .next()
            .map_or(Vec2::new(1600.0, 900.0), |window| {
                Vec2::new(window.width(), window.height())
            });
        let max_fit_h = map_max_fit_height(viewport).max(MAP_MIN_HEIGHT);
        let keyboard_axes = if !egui.wants_any_keyboard_input() && !overlay_open {
            keyboard_pan_axes(key_input)
        } else {
            Vec2::ZERO
        };
        let manual_camera_input = keyboard_axes != Vec2::ZERO
            || (!pointer_blocked
                && ((mouse_buttons.pressed(MouseButton::Left)
                    && mouse_motion.delta != Vec2::ZERO)
                    || mouse_scroll.delta.y != 0.0));
        let frame = initial_map_frame(map, viewport, &block);
        if apply_initial_map_frame(map, frame, manual_camera_input) {
            if let Projection::Orthographic(ortho) = &mut **projection {
                ortho.scaling_mode = ScalingMode::FixedVertical {
                    viewport_height: map.height,
                };
            }
        }
        // Handle explicit focus requests (e.g. clicking HUD nation chip) in 2D map too.
        if focus.nonce != 0 && focus.nonce != orbit.focus_nonce {
            orbit.focus_nonce = focus.nonce;
            map.initial_frame_set = true;
            map.center = crate::map::flat_project(focus.lon as f64, focus.lat as f64);
        }
        // WASD / arrows pan (the web flat map listens on window; here gated
        // by egui keyboard focus and open modals so TextEdit/modal keys stay
        // with egui).
        if keyboard_axes != Vec2::ZERO {
            let speed = keyboard_pan_speed(map.height, viewport.y);
            let delta = keyboard_axes * speed * time.delta_secs();
            map.center.x += delta.x;
            map.center.y += delta.y;
        }
        if !pointer_blocked {
            let cursor = windows.iter().next().and_then(Window::cursor_position);
            // Web dblclick: center on the cursor world point and zoom in 1.75x.
            if mouse_buttons.just_pressed(MouseButton::Left) {
                if let Some(cursor) = cursor {
                    let now = time.elapsed_secs_f64();
                    let double = last_map_click.is_some_and(|(last_time, last_pos)| {
                        now - last_time <= 0.35 && last_pos.distance(cursor) <= 8.0
                    });
                    if double {
                        if let Some(world) =
                            map_cursor_to_world(map_camera, camera_global.as_ref(), cursor)
                        {
                            map.initial_frame_set = true;
                            map.height = zoom_in_height(map.height).min(max_fit_h);
                            map.center = world;
                        }
                        *last_map_click = None;
                    } else {
                        *last_map_click = Some((now, cursor));
                    }
                }
            }
            if mouse_buttons.pressed(MouseButton::Left) {
                let world_per_px = map.height / viewport.y.max(1.0);
                let cos_tilt = map.effective_tilt().cos().max(0.5);
                map.center.x -= mouse_motion.delta.x * world_per_px;
                map.center.y += mouse_motion.delta.y * world_per_px / cos_tilt;
            }
            // Right-mouse vertical drag lets the player fine-tune the 2.5D tilt.
            if mouse_buttons.pressed(MouseButton::Right) && mouse_motion.delta.y != 0.0 {
                map.tilt_offset = (map.tilt_offset - mouse_motion.delta.y * MAP_TILT_DRAG_SPEED)
                    .clamp(-0.32, 0.22);
            }
            if mouse_scroll.delta.y != 0.0 {
                let old_height = map.height;
                let new_height = wheel_zoom_height(old_height, mouse_scroll.delta.y, viewport);
                // Web wheel zooms on the cursor: keep the world point under
                // the pointer fixed while the visible height changes.
                if let Some(cursor) = cursor {
                    if let Some(world) =
                        map_cursor_to_world(map_camera, camera_global.as_ref(), cursor)
                    {
                        map.center = zoom_keep_world(map.center, world, old_height, new_height);
                    }
                }
                map.height = new_height;
            }
        }
        // Always clamp height and center to fill the entire viewport edge-to-edge
        // without showing empty void outside the map borders.
        map.height = map.height.clamp(MAP_MIN_HEIGHT, max_fit_h);
        if map.height >= MAP_TILT_START_HEIGHT {
            map.tilt_offset = 0.0;
        }
        if let Projection::Orthographic(ortho) = &mut **projection {
            ortho.scaling_mode = ScalingMode::FixedVertical {
                viewport_height: map.height,
            };
        }
        map.center = clamp_map_center_tilted(
            map.center,
            map.height,
            logical_viewport_aspect(Some(viewport)),
            map.effective_tilt(),
        );
        **transform = map_transform(map);
        **camera_global = GlobalTransform::from(**transform);
        return;
    }

    let dragging = !pointer_blocked && mouse_buttons.pressed(MouseButton::Left);
    let scrolling = !pointer_blocked && mouse_scroll.delta.y != 0.0;

    // New focus requests start a glide even when the pointer is over a menu
    // panel (e.g. clicking a nation in the New Game list); the explicit nonce
    // channel wins over the nation-selection change detected in the same frame.
    if focus.nonce != 0 && focus.nonce != orbit.focus_nonce {
        orbit.focus_nonce = focus.nonce;
        let distance = if focus.distance > 0.0 {
            focus.distance
        } else {
            focus_distance(orbit.distance)
        };
        start_focus_with(orbit, focus.lat, focus.lon, distance, reduced);
    }
    let selected_iso = selected
        .as_deref()
        .and_then(|focus| focus.selected.as_deref());
    if selected_iso != orbit.selected_iso.as_deref() {
        orbit.selected_iso = selected_iso.map(str::to_string);
        if let Some(iso) = selected_iso {
            if let Some(economy) = economies.iter().find(|e| e.iso_num == iso) {
                let (lat, lon, preferred_dist) =
                    nation_focus_target(iso, economy.lat as f32, economy.lon as f32);
                let distance = if orbit.distance > preferred_dist {
                    preferred_dist
                } else {
                    focus_distance(orbit.distance)
                };
                start_focus_with(orbit, lat, lon, distance, reduced);
            }
        }
    }

    // User input cancels the glide immediately (web controls 'start' parity).
    if dragging || scrolling {
        orbit.tween = None;
    }
    step_focus_with(orbit, time.delta_secs(), reduced);

    if dragging {
        let (yaw, pitch) = apply_orbit(
            orbit.yaw,
            orbit.pitch,
            mouse_motion.delta,
            YAW_SPEED,
            PITCH_SPEED,
        );
        orbit.yaw = yaw;
        orbit.pitch = pitch;
    }

    if scrolling {
        orbit.distance = apply_zoom(orbit.distance, mouse_scroll.delta.y);
    }

    **transform = orbit_transform(orbit);
    **camera_global = GlobalTransform::from(**transform);
}

fn showing_map(phase: PlayPhase, view: MapView) -> bool {
    phase == PlayPhase::Running && view == MapView::Map
}

/// Pointer input that must clear nation/province hover (web `clearGlobeHover`
/// on pointerdown/wheel and flat-map drag start).
pub fn interaction_clears_hover(
    just_pressed_left: bool,
    dragging: bool,
    motion: Vec2,
    scroll_y: f32,
) -> bool {
    just_pressed_left || (dragging && motion != Vec2::ZERO) || scroll_y != 0.0
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct InitialMapFrame {
    center: Vec2,
    height: f32,
}

fn initial_map_frame(
    map: &MapCamera,
    viewport: Vec2,
    shell: &ShellPointerBlock,
) -> Option<InitialMapFrame> {
    if map.initial_frame_set || shell.modal_open {
        return None;
    }
    if !viewport.x.is_finite() || !viewport.y.is_finite() || viewport.x <= 0.0 || viewport.y <= 0.0
    {
        return None;
    }
    let cap = map_max_fit_height(viewport);
    if !cap.is_finite() || cap <= 0.0 {
        return None;
    }
    // Fill the entire computer screen edge-to-edge on first open (no floating
    // map box surrounded by empty background), framed over Europe.
    let height = cap.max(MAP_MIN_HEIGHT);
    let europe = crate::map::flat_project(12.0, 44.0);
    let center = clamp_map_center(europe, height, logical_viewport_aspect(Some(viewport)));
    Some(InitialMapFrame { center, height })
}

fn apply_initial_map_frame(
    map: &mut MapCamera,
    frame: Option<InitialMapFrame>,
    manual_input: bool,
) -> bool {
    if map.initial_frame_set {
        return false;
    }
    let Some(frame) = frame else {
        if manual_input {
            map.initial_frame_set = true;
        }
        return false;
    };
    map.center = frame.center;
    map.height = frame.height;
    map.initial_frame_set = true;
    true
}

fn logical_viewport_aspect(viewport: Option<Vec2>) -> Option<f32> {
    let viewport = viewport?;
    if !viewport.x.is_finite() || !viewport.y.is_finite() || viewport.x <= 0.0 || viewport.y <= 0.0
    {
        return None;
    }
    let aspect = viewport.x / viewport.y;
    (aspect.is_finite() && aspect > 0.0).then_some(aspect)
}

/// Natural grab-and-drag orbit: dragging mouse right rotates the front of the
/// globe right (camera orbits left, yaw decreases); dragging mouse down pulls
/// the globe down (camera moves north, pitch decreases).
pub fn apply_orbit(
    yaw: f32,
    pitch: f32,
    delta: Vec2,
    yaw_speed: f32,
    pitch_speed: f32,
) -> (f32, f32) {
    let yaw = yaw - delta.x * yaw_speed;
    let pitch = (pitch - delta.y * pitch_speed).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    (yaw, pitch)
}

pub fn apply_zoom(distance: f32, scroll_y: f32) -> f32 {
    clamp_distance(distance * (1.0 - scroll_y * ZOOM_SPEED))
}

pub fn clamp_distance(distance: f32) -> f32 {
    distance.clamp(MIN_DISTANCE, MAX_DISTANCE)
}

/// Clamp the flat-map center (x=lon [-180,180], y=Miller(lat) in
/// `flat_y_range()` ≈ ±114.68) strictly inside the world borders so the map
/// always covers the entire screen with zero background void outside its edges.
pub fn clamp_map_center(center: Vec2, height: f32, aspect: Option<f32>) -> Vec2 {
    clamp_map_center_tilted(center, height, aspect, 0.0)
}

/// Tilt-aware variant of `clamp_map_center`: accounts for the foreshortened
/// vertical footprint (`height / cos(tilt)`) so the 2.5D tabletop camera never
/// exposes empty background void past the north/south poles.
pub fn clamp_map_center_tilted(
    center: Vec2,
    height: f32,
    aspect: Option<f32>,
    tilt_rad: f32,
) -> Vec2 {
    let (y_min, y_max) = crate::map::flat_y_range();
    let Some(aspect) = aspect.filter(|a| a.is_finite() && *a > 0.0) else {
        return Vec2::new(center.x.clamp(-170.0, 170.0), center.y.clamp(-100.0, 100.0));
    };
    let half_w = height * aspect * 0.5;
    let half_h = (height / tilt_rad.cos().max(0.5)) * 0.5;
    let x = if half_w >= 180.0 {
        0.0
    } else {
        center.x.clamp(-180.0 + half_w, 180.0 - half_w)
    };
    let y = if half_h >= (y_max - y_min) * 0.5 {
        (y_min + y_max) * 0.5
    } else {
        center.y.clamp(y_min + half_h, y_max - half_h)
    };
    Vec2::new(x, y)
}

/// Smoothstep easing on [0, 1]; inputs outside the range are clamped.
pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Angle interpolation along the shortest arc, so a focus glide never spins
/// the long way around the yaw seam.
pub fn lerp_angle(from: f32, to: f32, t: f32) -> f32 {
    let delta = (to - from + PI).rem_euclid(TAU) - PI;
    from + delta * t
}

/// Yaw/pitch that place the orbit camera along the (lat, lon) direction,
/// matching `orbit_transform` (YXZ euler, camera on +Z looking at origin).
pub fn yaw_pitch_for_lat_lon(lat: f32, lon: f32) -> (f32, f32) {
    let dir = lat_lon_to_vec3(lat, lon, 1.0);
    let yaw = dir.x.atan2(dir.z);
    let pitch = (-dir.y.clamp(-1.0, 1.0).asin()).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    (yaw, pitch)
}

/// Web `targetDist`: from far out settle at FOCUS_DISTANCE, if already close
/// keep the current zoom within the comfortable band. Always in range.
pub fn focus_distance(current: f32) -> f32 {
    let distance = if current > 4.4 {
        FOCUS_DISTANCE
    } else {
        current.clamp(3.05, 4.15)
    };
    clamp_distance(distance)
}

#[cfg(test)]
fn start_focus(orbit: &mut OrbitCamera, lat: f32, lon: f32, distance: f32) {
    start_focus_with(orbit, lat, lon, distance, false);
}

/// Like web reduced animations: skip the glide and jump straight to target.
fn start_focus_with(orbit: &mut OrbitCamera, lat: f32, lon: f32, distance: f32, reduced: bool) {
    let (end_yaw, end_pitch) = yaw_pitch_for_lat_lon(lat, lon);
    let end_distance = clamp_distance(distance);
    if reduced {
        orbit.yaw = end_yaw;
        orbit.pitch = end_pitch;
        orbit.distance = end_distance;
        orbit.tween = None;
        return;
    }
    orbit.tween = Some(FocusTween {
        start_yaw: orbit.yaw,
        start_pitch: orbit.pitch,
        start_distance: orbit.distance,
        end_yaw,
        end_pitch,
        end_distance,
        elapsed: 0.0,
    });
}

#[cfg(test)]
fn step_focus(orbit: &mut OrbitCamera, dt: f32) {
    step_focus_with(orbit, dt, false);
}

fn step_focus_with(orbit: &mut OrbitCamera, dt: f32, reduced: bool) {
    let Some(mut tween) = orbit.tween else {
        return;
    };
    if reduced {
        orbit.yaw = tween.end_yaw;
        orbit.pitch = tween.end_pitch;
        orbit.distance = tween.end_distance;
        orbit.tween = None;
        return;
    }
    tween.elapsed += dt.max(0.0);
    let t = (tween.elapsed / FOCUS_DURATION).clamp(0.0, 1.0);
    let eased = ease_in_out(t);
    orbit.yaw = lerp_angle(tween.start_yaw, tween.end_yaw, eased);
    orbit.pitch = (tween.start_pitch + (tween.end_pitch - tween.start_pitch) * eased)
        .clamp(-PITCH_LIMIT, PITCH_LIMIT);
    orbit.distance =
        clamp_distance(tween.start_distance + (tween.end_distance - tween.start_distance) * eased);
    orbit.tween = if t >= 1.0 {
        orbit.yaw = tween.end_yaw;
        orbit.pitch = tween.end_pitch;
        orbit.distance = tween.end_distance;
        None
    } else {
        Some(tween)
    };
}

fn orbit_transform(orbit: &OrbitCamera) -> Transform {
    let rotation = Quat::from_euler(EulerRot::YXZ, orbit.yaw, orbit.pitch, 0.0);
    let translation = rotation * Vec3::new(0.0, 0.0, orbit.distance);
    Transform::from_translation(translation).looking_at(Vec3::ZERO, Vec3::Y)
}

fn map_transform(map: &MapCamera) -> Transform {
    let tilt = map.effective_tilt();
    let eye = Vec3::new(
        map.center.x,
        map.center.y - MAP_CAMERA_DIST * tilt.sin(),
        MAP_CAMERA_DIST * tilt.cos(),
    );
    Transform::from_translation(eye).looking_at(Vec3::new(map.center.x, map.center.y, 0.0), Vec3::Y)
}

/// Web flat-map keyboard pan: `920 px/s / effectiveScale`; in world units
/// `920 * map_height / viewport_height` per second.
pub fn keyboard_pan_speed(map_height: f32, viewport_height: f32) -> f32 {
    920.0 * map_height / viewport_height.max(1.0)
}

/// New visible height for a double-click zoom step.
pub fn zoom_in_height(height: f32) -> f32 {
    (height / 1.75).clamp(MAP_MIN_HEIGHT, MAP_MAX_HEIGHT)
}

/// Max visible height that keeps the orthographic camera strictly inside the
/// flat-map borders: neither the vertical extent nor the width (`height * aspect`)
/// may exceed the world rectangle. At or below this there is zero background void
/// outside the map edges and the map fills the full viewport.
fn map_max_fit_height(viewport: Vec2) -> f32 {
    let aspect = (viewport.x / viewport.y.max(1.0)).max(0.1);
    let (y_min, y_max) = crate::map::flat_y_range();
    let fit_y = y_max - y_min;
    let fit_x = MAP_WORLD_WIDTH / aspect;
    fit_y.min(fit_x)
}

fn wheel_zoom_height(height: f32, scroll_y: f32, viewport: Vec2) -> f32 {
    let proposed = height * (1.0 - scroll_y * ZOOM_SPEED);
    let cap = map_max_fit_height(viewport).max(MAP_MIN_HEIGHT);
    proposed.clamp(MAP_MIN_HEIGHT, cap)
}

/// Center that keeps `world_cursor` under the same screen point after the
/// visible height changes from `old_height` to `new_height`.
pub fn zoom_keep_world(center: Vec2, world_cursor: Vec2, old_height: f32, new_height: f32) -> Vec2 {
    if old_height <= 0.0 {
        return center;
    }
    center + (world_cursor - center) * (1.0 - new_height / old_height)
}

/// Per-frame movement axes from WASD/arrows: x right (D/Right +), y north
/// (W/Up +, matching Miller y growing north).
pub fn keyboard_pan_axes(keys: &ButtonInput<KeyCode>) -> Vec2 {
    let mut axes = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        axes.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        axes.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        axes.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        axes.y -= 1.0;
    }
    axes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interaction_clears_hover_on_pointerdown_drag_and_wheel() {
        assert!(interaction_clears_hover(true, false, Vec2::ZERO, 0.0));
        assert!(interaction_clears_hover(
            false,
            true,
            Vec2::new(2.0, 0.0),
            0.0
        ));
        assert!(interaction_clears_hover(false, false, Vec2::ZERO, -1.0));
        assert!(!interaction_clears_hover(false, false, Vec2::ZERO, 0.0));
        assert!(!interaction_clears_hover(false, true, Vec2::ZERO, 0.0));
    }

    #[test]
    fn pitch_stays_inside_limit() {
        let (_, pitch) = apply_orbit(0.0, PITCH_LIMIT - 0.01, Vec2::new(0.0, 40.0), 0.005, 0.005);
        assert!(pitch <= PITCH_LIMIT);
        assert!(pitch >= -PITCH_LIMIT);
    }

    #[test]
    fn zoom_stays_outside_the_globe() {
        assert_eq!(apply_zoom(MIN_DISTANCE, 8.0), MIN_DISTANCE);
        assert_eq!(apply_zoom(MAX_DISTANCE, -8.0), MAX_DISTANCE);
        assert!(apply_zoom(START_DISTANCE, 1.0) < START_DISTANCE);
    }

    #[test]
    fn ease_endpoints_midpoint_and_out_of_range() {
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(1.0), 1.0);
        assert_eq!(ease_in_out(-2.0), 0.0);
        assert_eq!(ease_in_out(3.5), 1.0);
        assert!((ease_in_out(0.5) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn ease_is_monotonic_on_samples() {
        let mut previous = ease_in_out(0.0);
        for step in 1..=20 {
            let value = ease_in_out(step as f32 / 20.0);
            assert!(value >= previous, "not monotonic at step {step}");
            previous = value;
        }
    }

    #[test]
    fn zoom_clamp_respects_min_max_on_samples() {
        for distance in [
            -10.0,
            0.0,
            MIN_DISTANCE,
            START_DISTANCE,
            MAX_DISTANCE,
            999.0,
        ] {
            let clamped = clamp_distance(distance);
            assert!((MIN_DISTANCE..=MAX_DISTANCE).contains(&clamped));
        }
        assert_eq!(apply_zoom(MIN_DISTANCE, 100.0), MIN_DISTANCE);
        assert_eq!(apply_zoom(MAX_DISTANCE, -100.0), MAX_DISTANCE);
        assert!((MIN_DISTANCE..=MAX_DISTANCE).contains(&focus_distance(START_DISTANCE)));
        assert!((MIN_DISTANCE..=MAX_DISTANCE).contains(&focus_distance(0.0)));
    }

    #[test]
    fn focus_yaw_pitch_points_at_lat_lon() {
        for (lat, lon) in [(0.0, 0.0), (41.9, 12.5), (-33.9, 151.2), (70.0, -150.0)] {
            let (yaw, pitch) = yaw_pitch_for_lat_lon(lat, lon);
            let orbit = OrbitCamera {
                yaw,
                pitch,
                distance: 3.0,
                tween: None,
                focus_nonce: 0,
                selected_iso: None,
            };
            let got = orbit_transform(&orbit).translation.normalize();
            let want = lat_lon_to_vec3(lat, lon, 1.0);
            assert!(
                (got - want).length() < 1e-4,
                "lat {lat} lon {lon}: got {got}, want {want}"
            );
        }
    }

    #[test]
    fn start_camera_points_at_europe_and_orbit_drag_is_not_inverted() {
        let (yaw, pitch) = yaw_pitch_for_lat_lon(START_EUROPE_LAT, START_EUROPE_LON);
        let orbit = OrbitCamera {
            yaw,
            pitch,
            distance: START_DISTANCE,
            tween: None,
            focus_nonce: 0,
            selected_iso: None,
        };
        let dir = orbit_transform(&orbit).translation.normalize();
        assert!(
            dir.y > 0.5,
            "start camera must be in northern hemisphere (Europe), got {dir}"
        );
        // Dragging mouse DOWN (delta.y > 0) must move the camera NORTH
        // (decreasing pitch) so the globe surface moves DOWN with the cursor.
        let (_, pitch_after_drag_down) = apply_orbit(0.0, 0.0, Vec2::new(0.0, 20.0), 0.005, 0.005);
        assert!(
            pitch_after_drag_down < 0.0,
            "dragging mouse down must decrease pitch (move camera north)"
        );
        // Dragging mouse UP (delta.y < 0) increases pitch (moves camera south).
        let (_, pitch_after_drag_up) = apply_orbit(0.0, 0.0, Vec2::new(0.0, -20.0), 0.005, 0.005);
        assert!(pitch_after_drag_up > 0.0);
    }

    #[test]
    fn nation_focus_targets_frame_italy_and_continental_usa() {
        let (it_lat, it_lon, it_dist) = nation_focus_target("380", 41.9, 12.5);
        assert!((it_lat - 42.5).abs() < 1.0 && (it_lon - 12.6).abs() < 1.0);
        assert!(it_dist < START_DISTANCE);

        let (us_lat, us_lon, us_dist) = nation_focus_target("840", 38.9, -77.0);
        assert!(
            us_lon < -90.0 && us_lon > -105.0,
            "USA focus should center on continental US, got lon {us_lon}"
        );
        assert!(us_lat > 35.0 && us_lat < 45.0);
        assert!(us_dist > it_dist && us_dist < START_DISTANCE);
    }

    #[test]
    fn map_center_clamped_strictly_inside_world_borders() {
        let (y_min, y_max) = crate::map::flat_y_range();
        let viewport = Vec2::new(1600.0, 900.0);
        let aspect = viewport.x / viewport.y;
        // At height 100, half_w = 88.89, half_h = 50 -> clamped strictly so
        // visible frustum never extends past ±180 or [y_min, y_max].
        let got = clamp_map_center(Vec2::new(999.0, -999.0), 100.0, Some(aspect));
        let half_w = 100.0 * aspect * 0.5;
        assert!((got.x - (180.0 - half_w)).abs() < 0.05, "got {got}");
        assert!((got.y - (y_min + 50.0)).abs() < 0.05, "got {got}");
        // At max fit height for 16:9, horizontal frustum spans [-180, 180] so x clamps to 0.
        let cap = map_max_fit_height(viewport);
        let at_cap = clamp_map_center(Vec2::new(999.0, 999.0), cap, Some(aspect));
        assert!(
            at_cap.x.abs() < 0.05,
            "at full width x must be 0, got {at_cap}"
        );
        assert!(at_cap.y + cap * 0.5 <= y_max + 0.05);
        assert_eq!(
            clamp_map_center(Vec2::new(999.0, -999.0), 100.0, None),
            Vec2::new(170.0, -100.0)
        );
        assert_eq!(
            clamp_map_center(Vec2::new(0.0, 0.0), 100.0, Some(aspect)),
            Vec2::ZERO
        );
    }

    fn fresh_map_camera() -> MapCamera {
        MapCamera {
            center: Vec2::ZERO,
            height: MAP_HEIGHT,
            tilt_offset: 0.0,
            initial_frame_set: false,
        }
    }

    #[test]
    fn initial_map_frame_fills_full_screen_without_void() {
        for (w, h) in [
            (1600.0, 900.0),
            (1920.0, 1080.0),
            (1280.0, 720.0),
            (1200.0, 900.0),
        ] {
            let viewport = Vec2::new(w, h);
            let aspect = w / h;
            let frame =
                initial_map_frame(&fresh_map_camera(), viewport, &ShellPointerBlock::default())
                    .expect("valid viewport");
            let (y_min, y_max) = crate::map::flat_y_range();
            let half_w = frame.height * aspect * 0.5;
            let half_h = frame.height * 0.5;
            assert!(
                frame.center.x - half_w >= -180.0 - 0.05 && frame.center.x + half_w <= 180.0 + 0.05,
                "{w}x{h}: horizontal void detected ({frame:?})"
            );
            assert!(
                frame.center.y - half_h >= y_min - 0.05 && frame.center.y + half_h <= y_max + 0.05,
                "{w}x{h}: vertical void detected ({frame:?})"
            );
        }
    }

    fn orbit_at(lat: f32, lon: f32, distance: f32) -> OrbitCamera {
        let (yaw, pitch) = yaw_pitch_for_lat_lon(lat, lon);
        OrbitCamera {
            yaw,
            pitch,
            distance,
            tween: None,
            focus_nonce: 0,
            selected_iso: None,
        }
    }

    #[test]
    fn globe_and_map_share_one_zoom_scale() {
        let half_fov = std::f32::consts::FRAC_PI_4 * 0.5;
        let expected = (2.0 * half_fov.tan() / GLOBE_RADIUS).to_degrees();
        assert!(
            (GLOBE_DEG_PER_ALTITUDE - expected).abs() < 0.01,
            "{expected}"
        );
        assert_eq!(globe_visible_height(GLOBE_RADIUS), 0.0);
    }

    #[test]
    fn view_switch_keeps_the_place_and_zoom() {
        let viewport = Vec2::new(1600.0, 900.0);
        for (lat, lon) in [(42.5, 12.6), (-25.0, 133.0), (39.5, -98.5), (36.0, 138.0)] {
            let mut orbit = orbit_at(lat, lon, 3.2);
            let mut map = fresh_map_camera();
            carry_orbit_to_map(&orbit, &mut map, viewport);
            let want = crate::map::flat_project(f64::from(lon), f64::from(lat));
            assert!(
                map.center.distance(want) < 0.05,
                "{lat},{lon}: {}",
                map.center
            );
            assert!((map.height - globe_visible_height(3.2)).abs() < 1e-3);
            // The player pans and zooms the map, then goes back to the globe.
            map.center += Vec2::new(3.0, 2.0);
            map.height *= 1.5;
            carry_map_to_orbit(&map, &mut orbit, viewport);
            let (center, height) = map_pose_from_orbit(&orbit, map.tilt_offset, viewport);
            assert!(center.distance(map.center) < 0.05, "{lat},{lon}: {center}");
            assert!((height - map.height).abs() < 1e-2);
        }
    }

    #[test]
    fn switching_back_and_forth_does_not_drift_past_zoom_or_pole_limits() {
        let viewport = Vec2::new(1600.0, 900.0);
        // Map closer than the globe can get.
        let mut map = fresh_map_camera();
        map.center = crate::map::flat_project(12.5, 41.9);
        map.height = MAP_MIN_HEIGHT;
        map.initial_frame_set = true;
        let mut orbit = orbit_at(0.0, 0.0, START_DISTANCE);
        for _ in 0..3 {
            carry_map_to_orbit(&map, &mut orbit, viewport);
            assert_eq!(orbit.distance, MIN_DISTANCE);
            carry_orbit_to_map(&orbit, &mut map, viewport);
            assert_eq!(map.height, MAP_MIN_HEIGHT);
        }
        // Globe over the pole: the map cannot center there.
        let mut orbit = orbit_at(80.0, 20.0, MAX_DISTANCE);
        let pitch = orbit.pitch;
        for _ in 0..3 {
            carry_orbit_to_map(&orbit, &mut map, viewport);
            carry_map_to_orbit(&map, &mut orbit, viewport);
            assert_eq!(orbit.pitch, pitch);
        }
    }

    #[test]
    fn switching_during_a_glide_lands_on_its_target() {
        let mut orbit = orbit_at(0.0, 0.0, START_DISTANCE);
        start_focus(&mut orbit, 42.5, 12.6, 3.85);
        let mut map = fresh_map_camera();
        carry_orbit_to_map(&orbit, &mut map, Vec2::new(1600.0, 900.0));
        assert!(map.center.distance(crate::map::flat_project(12.6, 42.5)) < 0.05);
    }

    #[test]
    fn initial_map_frame_waits_for_valid_viewport_and_no_modal() {
        let viewport = Vec2::new(1600.0, 900.0);
        let map = fresh_map_camera();
        let shell = ShellPointerBlock::default();
        assert!(initial_map_frame(&map, Vec2::ZERO, &shell).is_none());
        assert!(initial_map_frame(&map, Vec2::new(f32::NAN, viewport.y), &shell).is_none());
        let modal_shell = ShellPointerBlock {
            modal_open: true,
            ..default()
        };
        assert!(initial_map_frame(&map, viewport, &modal_shell).is_none());
    }

    #[test]
    fn initial_map_frame_does_not_overwrite_later_pan_or_zoom() {
        let viewport = Vec2::new(1600.0, 900.0);
        let shell = ShellPointerBlock::default();
        let initial = initial_map_frame(&fresh_map_camera(), viewport, &shell).unwrap();
        let panned = initial.center + Vec2::new(12.0, -8.0);
        let zoomed = zoom_in_height(initial.height);
        let map = MapCamera {
            center: panned,
            height: zoomed,
            tilt_offset: 0.0,
            initial_frame_set: true,
        };
        assert!(initial_map_frame(&map, viewport, &shell).is_none());
        assert_eq!(map.center, panned);
        assert_eq!(map.height, zoomed);
    }

    #[test]
    fn manual_input_before_valid_frame_keeps_users_camera() {
        let viewport = Vec2::new(1600.0, 900.0);
        let mut map = fresh_map_camera();
        let frame = initial_map_frame(&map, Vec2::ZERO, &ShellPointerBlock::default());
        assert!(frame.is_none());
        assert!(!apply_initial_map_frame(&mut map, frame, true));
        assert!(map.initial_frame_set);
        assert_eq!(map.center, Vec2::ZERO);
        assert_eq!(map.height, MAP_HEIGHT);
        assert!(initial_map_frame(&map, viewport, &ShellPointerBlock::default()).is_none());
    }

    #[test]
    fn lerp_angle_takes_shortest_arc() {
        let mid = lerp_angle(3.0, -3.0, 0.5);
        assert!(mid.abs() > 3.0, "midpoint {mid} should sit near ±PI, not 0");
    }

    #[test]
    fn tween_glides_to_target_and_settles() {
        let mut orbit = OrbitCamera {
            yaw: 0.0,
            pitch: 0.0,
            distance: START_DISTANCE,
            tween: None,
            focus_nonce: 0,
            selected_iso: None,
        };
        let distance = focus_distance(orbit.distance);
        start_focus(&mut orbit, 41.9, 12.5, distance);
        step_focus(&mut orbit, FOCUS_DURATION * 0.5);
        assert!(orbit.tween.is_some());
        step_focus(&mut orbit, FOCUS_DURATION);
        assert!(orbit.tween.is_none());
        let (want_yaw, want_pitch) = yaw_pitch_for_lat_lon(41.9, 12.5);
        assert!((orbit.yaw - want_yaw).abs() < 1e-4);
        assert!((orbit.pitch - want_pitch).abs() < 1e-4);
        assert!((orbit.distance - FOCUS_DISTANCE).abs() < 1e-4);
    }

    #[test]
    fn reduced_animations_snap_focus_without_tween() {
        let mut orbit = OrbitCamera {
            yaw: 0.0,
            pitch: 0.0,
            distance: START_DISTANCE,
            tween: None,
            focus_nonce: 0,
            selected_iso: None,
        };
        let distance = focus_distance(orbit.distance);
        start_focus_with(&mut orbit, 41.9, 12.5, distance, true);
        assert!(orbit.tween.is_none());
        let (want_yaw, want_pitch) = yaw_pitch_for_lat_lon(41.9, 12.5);
        assert!((orbit.yaw - want_yaw).abs() < 1e-4);
        assert!((orbit.pitch - want_pitch).abs() < 1e-4);
        assert!((orbit.distance - FOCUS_DISTANCE).abs() < 1e-4);

        // Toggling reduced mid-tween finishes the glide on the next step.
        let mut gliding = OrbitCamera {
            yaw: 0.0,
            pitch: 0.0,
            distance: START_DISTANCE,
            tween: None,
            focus_nonce: 0,
            selected_iso: None,
        };
        start_focus_with(&mut gliding, 41.9, 12.5, distance, false);
        assert!(gliding.tween.is_some());
        step_focus_with(&mut gliding, 0.016, true);
        assert!(gliding.tween.is_none());
        assert!((gliding.yaw - want_yaw).abs() < 1e-4);
    }

    #[test]
    fn keyboard_pan_speed_and_axes_match_web_math() {
        // 920 px/s at scale 900px / 240 world units = 245.33 world units/s.
        let speed = keyboard_pan_speed(240.0, 900.0);
        assert!((speed - 920.0 * 240.0 / 900.0).abs() < 1e-3);
        assert_eq!(keyboard_pan_speed(240.0, 0.0), 920.0 * 240.0);
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(keyboard_pan_axes(&keys), Vec2::ZERO);
        keys.press(KeyCode::KeyW);
        keys.press(KeyCode::ArrowRight);
        assert_eq!(keyboard_pan_axes(&keys), Vec2::new(1.0, 1.0));
        keys.release(KeyCode::KeyW);
        keys.press(KeyCode::KeyS);
        keys.press(KeyCode::KeyA);
        keys.release(KeyCode::ArrowRight);
        assert_eq!(keyboard_pan_axes(&keys), Vec2::new(-1.0, -1.0));
    }

    #[test]
    fn wheel_zoom_keeps_cursor_world_point_and_dblclick_zooms_in() {
        let center = Vec2::new(-20.0, 10.0);
        let world_cursor = Vec2::new(12.0, 45.0);
        let old_height = 240.0;
        let new_height = 120.0;
        let new_center = zoom_keep_world(center, world_cursor, old_height, new_height);
        // Same normalized offset from center for the cursor world point.
        let before = (world_cursor - center) / old_height;
        let after = (world_cursor - new_center) / new_height;
        assert!((before - after).length() < 1e-5, "{before} vs {after}");
        // Degenerate height is a no-op.
        assert_eq!(
            zoom_keep_world(center, world_cursor, 0.0, new_height),
            center
        );
        // Double-click: zoom * 1.75, clamped to MAP_MIN_HEIGHT..=MAP_MAX_HEIGHT.
        assert!((zoom_in_height(200.0) - 200.0 / 1.75).abs() < 1e-4);
        assert_eq!(zoom_in_height(MAP_MIN_HEIGHT), MAP_MIN_HEIGHT);
        assert_eq!(zoom_in_height(0.0), MAP_MIN_HEIGHT);

        let viewport = Vec2::new(1600.0, 900.0);
        let cap = map_max_fit_height(viewport);
        let start = (cap * 0.5).max(MAP_MIN_HEIGHT);
        let zoomed_out = wheel_zoom_height(start, -1.0, viewport);
        assert!(
            zoomed_out > start,
            "one manual wheel step should still zoom out"
        );
        assert!(
            zoomed_out <= cap + 1e-4,
            "zoom out must not exceed map-border cap ({cap})"
        );
    }

    #[test]
    fn wheel_zoom_stays_finite_at_both_height_limits() {
        let viewport = Vec2::new(1600.0, 900.0);
        let zoomed_out = wheel_zoom_height(MAP_HEIGHT, -f32::MAX, viewport);
        let zoomed_in = wheel_zoom_height(MAP_HEIGHT, f32::MAX, viewport);

        assert!(zoomed_out.is_finite());
        assert_eq!(zoomed_out, map_max_fit_height(viewport));
        assert!(zoomed_in.is_finite());
        assert_eq!(zoomed_in, MAP_MIN_HEIGHT);
    }

    #[test]
    fn wheel_zoom_out_never_exceeds_map_borders() {
        let (y_min, y_max) = crate::map::flat_y_range();
        let map_height = y_max - y_min;
        for aspect in [16.0 / 9.0, 21.0 / 9.0, 4.0 / 3.0, 1.0] {
            let viewport = Vec2::new(aspect * 900.0, 900.0);
            let zoomed_out = wheel_zoom_height(MAP_MAX_HEIGHT, -f32::MAX, viewport);
            let cap = map_max_fit_height(viewport);
            assert!(
                zoomed_out <= cap + 1e-4,
                "aspect {aspect}: zoomed out to {zoomed_out}, cap {cap}"
            );
            // The cap must never exceed the world rectangle on either axis.
            assert!(
                cap <= map_height + 1e-4,
                "aspect {aspect}: cap {cap} > map height {map_height}"
            );
            assert!(
                cap * aspect <= MAP_WORLD_WIDTH + 1e-4,
                "aspect {aspect}: visible width {} > world width {}",
                cap * aspect,
                MAP_WORLD_WIDTH
            );
        }
    }

    #[test]
    fn map_25d_tilt_is_zero_globally_and_rises_smoothly_on_zoom() {
        assert_eq!(map_tilt_radians(200.0, 0.0), 0.0);
        assert_eq!(map_tilt_radians(MAP_TILT_START_HEIGHT, 0.0), 0.0);
        let mid = map_tilt_radians(48.0, 0.0);
        let close = map_tilt_radians(MAP_MIN_HEIGHT, 0.0);
        assert!(mid > 0.15 && mid < close, "mid={mid}, close={close}");
        assert!((close - MAP_TILT_MAX_RAD).abs() < 1e-4);
        assert!(map_tilt_radians(MAP_MIN_HEIGHT, 10.0) <= MAP_TILT_HARD_MAX_RAD + 1e-5);
        assert!(map_tilt_radians(MAP_MIN_HEIGHT, -10.0) >= 0.0);
    }
}
