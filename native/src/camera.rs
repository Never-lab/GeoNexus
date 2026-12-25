use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::ScalingMode;
use bevy::core_pipeline::tonemapping::Tonemapping;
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
    picking::{clear_map_hover, shell_blocks_pointer, NationFocus, ShellPointerBlock, UiRect},
    settings::GameSettings,
};

// Orbit distance range vs GLOBE_RADIUS = 2.0: MIN_DISTANCE (2.6) is close
// enough for nation detail, MAX_DISTANCE (7.0) still frames the whole globe
// at the default 45° FOV. Web Globe3D uses 2.65..7.2.
const MIN_DISTANCE: f32 = GLOBE_RADIUS + 0.6;
const MAX_DISTANCE: f32 = GLOBE_RADIUS * 3.5;
const START_DISTANCE: f32 = 6.0;
// Framing distance after a focus glide when starting far out (web targetDist).
const FOCUS_DISTANCE: f32 = 3.65;
const FOCUS_DURATION: f32 = 0.6;
const YAW_SPEED: f32 = 0.005;
const PITCH_SPEED: f32 = 0.005;
const ZOOM_SPEED: f32 = 0.12;
const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.05;
const MAP_HEIGHT: f32 = 240.0;
const MAP_MAX_HEIGHT: f32 = 820.0;
const MAP_FIT_MARGIN: f32 = 1.1;
const MAP_WORLD_WIDTH: f32 = 360.0;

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
struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
    tween: Option<FocusTween>,
    focus_nonce: u64,
    selected_iso: Option<String>,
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
    initial_frame_set: bool,
}

fn spawn_camera(mut commands: Commands) {
    let orbit = OrbitCamera {
        yaw: 0.4,
        pitch: 0.25,
        distance: START_DISTANCE,
        tween: None,
        focus_nonce: 0,
        selected_iso: None,
    };
    commands.spawn((
        Name::new("OrbitCamera"),
        Camera3d::default(),
        Tonemapping::TonyMcMapface,
        Fxaa::default(),
        orbit_transform(&orbit),
        orbit,
        MapCamera {
            center: Vec2::ZERO,
            height: MAP_HEIGHT,
            initial_frame_set: false,
        },
    ));
}

fn sync_camera_mode(
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    mut camera: Single<(&mut Transform, &mut Projection, &OrbitCamera, &MapCamera)>,
) {
    if !phase.is_changed() && !view.is_changed() {
        return;
    }
    let (transform, projection, orbit, map) = &mut *camera;
    if showing_map(*phase, *view) {
        **projection = Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: map.height,
            },
            ..OrthographicProjection::default_3d()
        });
        **transform = map_transform(map);
    } else {
        **projection = Projection::Perspective(PerspectiveProjection::default());
        **transform = orbit_transform(orbit);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct CameraInput<'w> {
    mouse_buttons: Res<'w, ButtonInput<MouseButton>>,
    mouse_motion: Res<'w, AccumulatedMouseMotion>,
    mouse_scroll: Res<'w, AccumulatedMouseScroll>,
    keys: Res<'w, ButtonInput<KeyCode>>,
}

#[allow(clippy::too_many_arguments)]
fn orbit_camera(
    time: Res<Time>,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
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
        &GlobalTransform,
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
    if showing_map(*phase, *view) {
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
        let frame = windows.iter().next().and_then(|window| {
            initial_map_frame(map, Vec2::new(window.width(), window.height()), &block)
        });
        if apply_initial_map_frame(map, frame, manual_camera_input) {
            if let Projection::Orthographic(ortho) = &mut **projection {
                ortho.scaling_mode = ScalingMode::FixedVertical {
                    viewport_height: map.height,
                };
            }
        }
        // WASD / arrows pan (web WorldMapHOI4 listens on window; here gated
        // by egui keyboard focus and open modals so TextEdit/modal keys stay
        // with egui).
        if keyboard_axes != Vec2::ZERO {
            let viewport_height = windows.iter().next().map_or(900.0, Window::height);
            let speed = keyboard_pan_speed(map.height, viewport_height);
            let delta = keyboard_axes * speed * time.delta_secs();
            map.center.x += delta.x;
            map.center.y += delta.y;
        }
        let viewport = windows
            .iter()
            .next()
            .map_or(Vec2::new(1600.0, 900.0), |window| {
                Vec2::new(window.width(), window.height())
            });
        if !pointer_blocked {
            let cursor = windows.iter().next().and_then(Window::cursor_position);
            // Web dblclick: center on the cursor world point and zoom in 1.75x
            // (capped at zoom 8 -> map height / 1.75 per step).
            if mouse_buttons.just_pressed(MouseButton::Left) {
                if let Some(cursor) = cursor {
                    let now = time.elapsed_secs_f64();
                    let double = last_map_click.is_some_and(|(last_time, last_pos)| {
                        now - last_time <= 0.35 && last_pos.distance(cursor) <= 8.0
                    });
                    if double {
                        if let Ok(world) = map_camera.viewport_to_world_2d(camera_global, cursor) {
                            map.initial_frame_set = true;
                            map.height = zoom_in_height(map.height);
                            map.center = world;
                            if let Projection::Orthographic(ortho) = &mut **projection {
                                ortho.scaling_mode = ScalingMode::FixedVertical {
                                    viewport_height: map.height,
                                };
                            }
                        }
                        *last_map_click = None;
                    } else {
                        *last_map_click = Some((now, cursor));
                    }
                }
            }
            if mouse_buttons.pressed(MouseButton::Left) {
                map.center.x -= mouse_motion.delta.x * map.height * 0.002;
                map.center.y += mouse_motion.delta.y * map.height * 0.002;
            }
            if mouse_scroll.delta.y != 0.0 {
                let old_height = map.height;
                let new_height = wheel_zoom_height(old_height, mouse_scroll.delta.y, viewport);
                // Web wheel zooms on the cursor: keep the world point under
                // the pointer fixed while the visible height changes.
                if let Some(cursor) = cursor {
                    if let Ok(world) = map_camera.viewport_to_world_2d(camera_global, cursor) {
                        map.center = zoom_keep_world(map.center, world, old_height, new_height);
                    }
                }
                map.height = new_height;
                if let Projection::Orthographic(ortho) = &mut **projection {
                    ortho.scaling_mode = ScalingMode::FixedVertical {
                        viewport_height: map.height,
                    };
                }
            }
        }
        map.center = clamp_map_center_for_shell(map.center, map.height, Some(viewport), &block);
        **transform = map_transform(map);
        return;
    }
    if pointer_blocked {
        return;
    }

    let dragging = mouse_buttons.pressed(MouseButton::Left);
    let scrolling = mouse_scroll.delta.y != 0.0;

    // New focus requests start a glide; the explicit nonce channel wins
    // over the nation-selection change detected in the same frame.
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
                let distance = focus_distance(orbit.distance);
                start_focus_with(
                    orbit,
                    economy.lat as f32,
                    economy.lon as f32,
                    distance,
                    reduced,
                );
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

    let safe_rect = safe_map_rect(viewport, shell)?;
    let available = safe_rect.max - safe_rect.min;

    let (y_min, y_max) = crate::map::flat_y_range();
    let map_height = y_max - y_min;
    if !map_height.is_finite() || map_height <= 0.0 {
        return None;
    }
    // shortcut: a valid 1200x720 dual-panel area still crops at 820; raise the cap if it must fit.
    let height = MAP_HEIGHT
        .max(MAP_WORLD_WIDTH * MAP_FIT_MARGIN * viewport.y / available.x)
        .max(map_height * MAP_FIT_MARGIN * viewport.y / available.y)
        .min(MAP_MAX_HEIGHT);
    let center = clamp_map_center_in_safe_area(
        -safe_area_center_offset(height, viewport, safe_rect),
        height,
        viewport,
        safe_rect,
    );
    Some(InitialMapFrame { center, height })
}

fn clamp_map_center_for_shell(
    center: Vec2,
    height: f32,
    viewport: Option<Vec2>,
    shell: &ShellPointerBlock,
) -> Vec2 {
    let Some(viewport) = viewport else {
        return clamp_map_center(center, height, None);
    };
    let Some(safe_rect) = safe_map_rect(viewport, shell) else {
        return clamp_map_center(center, height, logical_viewport_aspect(Some(viewport)));
    };

    clamp_map_center_in_safe_area(center, height, viewport, safe_rect)
}

fn clamp_map_center_in_safe_area(
    center: Vec2,
    height: f32,
    viewport: Vec2,
    safe_rect: UiRect,
) -> Vec2 {
    let safe_size = safe_rect.max - safe_rect.min;
    let safe_visible_height = height * safe_size.y / viewport.y;
    let safe_aspect = safe_size.x / safe_size.y;
    let safe_offset = safe_area_center_offset(height, viewport, safe_rect);
    let safe_center =
        clamp_map_center(center + safe_offset, safe_visible_height, Some(safe_aspect));
    safe_center - safe_offset
}

fn safe_area_center_offset(height: f32, viewport: Vec2, safe_rect: UiRect) -> Vec2 {
    let safe_center = safe_rect.min + (safe_rect.max - safe_rect.min) * 0.5;
    let viewport_center = viewport * 0.5;
    let scale = height / viewport.y;
    Vec2::new(
        (safe_center.x - viewport_center.x) * scale,
        (viewport_center.y - safe_center.y) * scale,
    )
}

fn safe_map_rect(viewport: Vec2, shell: &ShellPointerBlock) -> Option<UiRect> {
    if !viewport.x.is_finite() || !viewport.y.is_finite() || viewport.x <= 0.0 || viewport.y <= 0.0
    {
        return None;
    }

    let hud = shell.hud?;
    let dock = shell.dock?;
    let rail = shell.rail?;
    let ticker = shell.ticker?;
    if [
        Some(hud),
        Some(dock),
        Some(rail),
        Some(ticker),
        shell.panel,
        shell.inspector,
    ]
    .into_iter()
    .flatten()
    .any(|rect| !valid_shell_rect(rect, viewport))
    {
        return None;
    }

    let left = rail
        .max
        .x
        .max(shell.panel.map_or(rail.max.x, |panel| panel.max.x))
        .clamp(0.0, viewport.x);
    let right = shell
        .inspector
        .map_or(viewport.x, |inspector| inspector.min.x)
        .clamp(0.0, viewport.x);
    let top = hud.max.y.clamp(0.0, viewport.y);
    let bottom = dock.min.y.min(ticker.min.y).clamp(0.0, viewport.y);
    let safe_rect = UiRect {
        min: Vec2::new(left, top),
        max: Vec2::new(right, bottom),
    };
    valid_shell_rect(safe_rect, viewport).then_some(safe_rect)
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

fn valid_shell_rect(rect: UiRect, viewport: Vec2) -> bool {
    [rect.min.x, rect.min.y, rect.max.x, rect.max.y]
        .into_iter()
        .all(f32::is_finite)
        && rect.min.x >= 0.0
        && rect.min.y >= 0.0
        && rect.max.x <= viewport.x
        && rect.max.y <= viewport.y
        && rect.max.x > rect.min.x
        && rect.max.y > rect.min.y
}

pub fn apply_orbit(
    yaw: f32,
    pitch: f32,
    delta: Vec2,
    yaw_speed: f32,
    pitch_speed: f32,
) -> (f32, f32) {
    let yaw = yaw - delta.x * yaw_speed;
    let pitch = (pitch + delta.y * pitch_speed).clamp(-PITCH_LIMIT, PITCH_LIMIT);
    (yaw, pitch)
}

pub fn apply_zoom(distance: f32, scroll_y: f32) -> f32 {
    clamp_distance(distance * (1.0 - scroll_y * ZOOM_SPEED))
}

pub fn clamp_distance(distance: f32) -> f32 {
    distance.clamp(MIN_DISTANCE, MAX_DISTANCE)
}

/// Clamp the flat-map center (x=lon [-180,180], y=Miller(lat) in
/// `flat_y_range()` ≈ ±114.68) so the world cannot be panned off screen:
/// keep a quarter of the visible half-extent of margin, i.e.
/// x in [-180+half_w*0.25, 180-half_w*0.25] (same on y with half_h).
/// Without a readable aspect, fall back to [-170,170]x[-100,100].
pub fn clamp_map_center(center: Vec2, height: f32, aspect: Option<f32>) -> Vec2 {
    let (y_min, y_max) = crate::map::flat_y_range();
    let Some(aspect) = aspect.filter(|a| a.is_finite() && *a > 0.0) else {
        return Vec2::new(center.x.clamp(-170.0, 170.0), center.y.clamp(-100.0, 100.0));
    };
    let half_w = height * aspect / 2.0;
    let half_h = height / 2.0;
    let (lo_x, hi_x) = (-180.0 + half_w * 0.25, 180.0 - half_w * 0.25);
    let (lo_y, hi_y) = (y_min + half_h * 0.25, y_max - half_h * 0.25);
    Vec2::new(
        center.x.clamp(lo_x.min(hi_x), lo_x.max(hi_x)),
        center.y.clamp(lo_y.min(hi_y), lo_y.max(hi_y)),
    )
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
    Transform::from_xyz(map.center.x, map.center.y, 40.0)
        .looking_at(Vec3::new(map.center.x, map.center.y, 0.0), Vec3::Y)
}

/// Web flat-map keyboard pan: `920 px/s / effectiveScale`; in world units
/// `920 * map_height / viewport_height` per second.
pub fn keyboard_pan_speed(map_height: f32, viewport_height: f32) -> f32 {
    920.0 * map_height / viewport_height.max(1.0)
}

/// New visible height for a double-click zoom step: web `min(8, zoom * 1.75)`
/// translated to ortho height (`229.36 / zoom`, min height 40 = max zoom).
pub fn zoom_in_height(height: f32) -> f32 {
    (height / 1.75).clamp(40.0, MAP_MAX_HEIGHT)
}

/// Max visible height that keeps the orthographic camera inside the flat-map
/// borders: neither the vertical extent nor the width (`height * aspect`) may
/// exceed the world rectangle. At or below this there is no black border and
/// the camera cannot pan past the edges.
fn map_max_fit_height(viewport: Vec2) -> f32 {
    let aspect = viewport.x / viewport.y;
    let (y_min, y_max) = crate::map::flat_y_range();
    let fit_y = y_max - y_min;
    let fit_x = MAP_WORLD_WIDTH / aspect;
    fit_y.min(fit_x)
}

fn wheel_zoom_height(height: f32, scroll_y: f32, viewport: Vec2) -> f32 {
    let proposed = height * (1.0 - scroll_y * ZOOM_SPEED);
    let cap = map_max_fit_height(viewport).max(40.0);
    proposed.clamp(40.0, cap)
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
    fn map_center_clamped_to_world_with_fallback() {
        // height 240, aspect 16/9: half_w ~= 213.3 (margin ~= 53.3), half_h 120 (margin 30)
        // y bounds are Miller(±84°) ~= ±114.68, so y clamps to -114.68+30 ~= -84.68.
        let (y_min, _) = crate::map::flat_y_range();
        let got = clamp_map_center(Vec2::new(999.0, -999.0), 240.0, Some(16.0 / 9.0));
        assert!((got.x - 126.7).abs() < 0.1, "got {got}");
        assert!((got.y - (y_min + 30.0)).abs() < 0.1, "got {got}");
        assert_eq!(
            clamp_map_center(Vec2::new(999.0, -999.0), 240.0, None),
            Vec2::new(170.0, -100.0)
        );
        assert_eq!(
            clamp_map_center(Vec2::new(0.0, 0.0), 240.0, Some(16.0 / 9.0)),
            Vec2::ZERO
        );
    }

    #[test]
    fn portrait_map_reentry_clamp_uses_logical_viewport_aspect() {
        // The newly recreated orthographic projection may still report 1:1 on this frame.
        let viewport = Vec2::new(600.0, 1200.0);
        let got = clamp_map_center_for_shell(
            Vec2::new(999.0, 0.0),
            240.0,
            Some(viewport),
            &ShellPointerBlock::default(),
        );

        assert!((got.x - 165.0).abs() < 0.1, "got {got}");
        assert_ne!(
            got,
            clamp_map_center(Vec2::new(999.0, 0.0), 240.0, Some(1.0)),
        );
    }

    fn shell_rect(min: Vec2, max: Vec2) -> UiRect {
        UiRect { min, max }
    }

    fn default_shell(viewport: Vec2) -> ShellPointerBlock {
        ShellPointerBlock {
            hud: Some(shell_rect(
                Vec2::new(12.0, 12.0),
                Vec2::new(viewport.x - 12.0, 70.0),
            )),
            dock: Some(shell_rect(
                Vec2::new(viewport.x - 230.0, viewport.y - 250.0),
                Vec2::new(viewport.x - 14.0, viewport.y - 48.0),
            )),
            rail: Some(shell_rect(
                Vec2::new(12.0, 70.0),
                Vec2::new(84.0, viewport.y - 64.0),
            )),
            ticker: Some(shell_rect(Vec2::new(0.0, viewport.y - 36.0), viewport)),
            ..default()
        }
    }

    fn e5_dual_panel_shell(viewport: Vec2) -> ShellPointerBlock {
        // Mirrors the e5 floating drawer/inspector widths and offsets in ui.rs.
        let mut shell = default_shell(viewport);
        let drawer_width = (viewport.x * 0.34).clamp(460.0, 540.0);
        let inspector_width = if viewport.x < 1000.0 { 324.0 } else { 356.0 };
        shell.panel = Some(shell_rect(
            Vec2::new(94.0, 70.0),
            Vec2::new(94.0 + drawer_width, viewport.y - 48.0),
        ));
        shell.inspector = Some(shell_rect(
            Vec2::new(viewport.x - 14.0 - inspector_width, 70.0),
            Vec2::new(viewport.x - 14.0, viewport.y - 148.0),
        ));
        shell
    }

    fn fresh_map_camera() -> MapCamera {
        MapCamera {
            center: Vec2::ZERO,
            height: MAP_HEIGHT,
            initial_frame_set: false,
        }
    }

    #[test]
    fn initial_map_frame_centers_in_safe_area_without_optional_panels() {
        let viewport = Vec2::new(1600.0, 900.0);
        let frame = initial_map_frame(&fresh_map_camera(), viewport, &default_shell(viewport))
            .expect("valid base shell");

        assert!(frame.height > MAP_HEIGHT);
        assert!(frame.center.x < 0.0, "rail shifts the safe area right");
        assert!(frame.center.y < 0.0, "HUD and bottom shell shift it up");
    }

    #[test]
    fn initial_map_frame_accounts_for_rail_and_drawer() {
        let viewport = Vec2::new(1600.0, 900.0);
        let default = default_shell(viewport);
        let base = initial_map_frame(&fresh_map_camera(), viewport, &default).unwrap();
        let mut with_drawer = default;
        with_drawer.panel = Some(shell_rect(
            Vec2::new(94.0, 70.0),
            Vec2::new(634.0, viewport.y - 48.0),
        ));
        let drawer = initial_map_frame(&fresh_map_camera(), viewport, &with_drawer).unwrap();
        let drawer_width_fit = MAP_WORLD_WIDTH * MAP_FIT_MARGIN * viewport.y / (viewport.x - 634.0);

        assert!(drawer.center.x < base.center.x);
        assert!(drawer.height + 0.01 >= drawer_width_fit);
    }

    #[test]
    fn initial_map_frame_accounts_for_foreign_inspector() {
        let viewport = Vec2::new(1600.0, 900.0);
        let mut shell = default_shell(viewport);
        shell.inspector = Some(shell_rect(
            Vec2::new(viewport.x - 370.0, 70.0),
            Vec2::new(viewport.x - 14.0, viewport.y - 148.0),
        ));
        let frame = initial_map_frame(&fresh_map_camera(), viewport, &shell).unwrap();

        assert!(frame.center.x > 0.0, "inspector shifts the safe area left");
    }

    #[test]
    fn initial_map_frame_fits_full_world_with_margin_beside_drawer_and_inspector() {
        let viewport = Vec2::new(1600.0, 900.0);
        let shell = e5_dual_panel_shell(viewport);
        let frame = initial_map_frame(&fresh_map_camera(), viewport, &shell).unwrap();
        let safe_rect = safe_map_rect(viewport, &shell).expect("fixture has a valid safe rect");
        let safe_left = safe_rect.min.x;
        let safe_right = safe_rect.max.x;
        let safe_top = safe_rect.min.y;
        let safe_bottom = safe_rect.max.y;
        let required_width_fit =
            MAP_WORLD_WIDTH * MAP_FIT_MARGIN * viewport.y / (safe_right - safe_left);
        let (world_y_min, world_y_max) = crate::map::flat_y_range();
        let required_height_fit =
            (world_y_max - world_y_min) * MAP_FIT_MARGIN * viewport.y / (safe_bottom - safe_top);
        let scale = frame.height / viewport.y;
        let world_at_safe_left = frame.center.x + (safe_left - viewport.x * 0.5) * scale;
        let world_at_safe_right = frame.center.x + (safe_right - viewport.x * 0.5) * scale;

        assert!((safe_rect.min.x - 634.0).abs() < 0.01);
        assert!((safe_rect.max.x - 1230.0).abs() < 0.01);
        assert!(safe_right - safe_left > 595.0 && safe_right - safe_left < 597.0);
        assert!(required_width_fit > 597.9 && required_width_fit < 598.1);
        assert!(required_width_fit < MAP_MAX_HEIGHT);
        assert!(frame.height + 0.01 >= required_width_fit.max(required_height_fit));
        assert!(frame.height <= MAP_MAX_HEIGHT);
        assert!(
            MAP_MAX_HEIGHT - frame.height >= 200.0,
            "common layout should leave useful manual zoom-out room: {}",
            MAP_MAX_HEIGHT - frame.height
        );
        assert!(
            frame.height * (safe_right - safe_left) / viewport.y
                >= MAP_WORLD_WIDTH * MAP_FIT_MARGIN - 0.01
        );
        assert!(
            world_at_safe_left <= -MAP_WORLD_WIDTH * MAP_FIT_MARGIN * 0.5 + 0.01,
            "west edge needs the fit margin inside the safe rect: {world_at_safe_left}"
        );
        assert!(
            world_at_safe_right >= MAP_WORLD_WIDTH * MAP_FIT_MARGIN * 0.5 - 0.01,
            "east edge needs the fit margin inside the safe rect: {world_at_safe_right}"
        );
    }

    #[test]
    fn initial_map_frame_fits_full_world_with_margin_in_1280x720_dual_panel_layout() {
        let viewport = Vec2::new(1280.0, 720.0);
        let shell = e5_dual_panel_shell(viewport);
        let safe_rect = safe_map_rect(viewport, &shell).expect("fixture has a valid safe rect");
        let safe_size = safe_rect.max - safe_rect.min;
        let required_width_fit = MAP_WORLD_WIDTH * MAP_FIT_MARGIN * viewport.y / safe_size.x;
        let (world_y_min, world_y_max) = crate::map::flat_y_range();
        let required_height_fit =
            (world_y_max - world_y_min) * MAP_FIT_MARGIN * viewport.y / safe_size.y;
        let frame = initial_map_frame(&fresh_map_camera(), viewport, &shell).unwrap();
        let scale = frame.height / viewport.y;
        let world_at_safe_left = frame.center.x + (safe_rect.min.x - viewport.x * 0.5) * scale;
        let world_at_safe_right = frame.center.x + (safe_rect.max.x - viewport.x * 0.5) * scale;

        assert!((safe_size.x - 356.0).abs() < 0.01);
        assert!(required_width_fit > 800.0 && required_width_fit < 802.0);
        assert!(required_width_fit < MAP_MAX_HEIGHT);
        assert!(frame.height + 0.01 >= required_width_fit.max(required_height_fit));
        assert!(frame.height <= MAP_MAX_HEIGHT);
        assert!(
            world_at_safe_left <= -MAP_WORLD_WIDTH * MAP_FIT_MARGIN * 0.5 + 0.01,
            "west edge needs the fit margin inside the safe rect: {world_at_safe_left}"
        );
        assert!(
            world_at_safe_right >= MAP_WORLD_WIDTH * MAP_FIT_MARGIN * 0.5 - 0.01,
            "east edge needs the fit margin inside the safe rect: {world_at_safe_right}"
        );
    }

    #[test]
    fn initial_map_frame_documents_crop_for_smaller_valid_dual_panel_layout() {
        let viewport = Vec2::new(1200.0, 720.0);
        let shell = e5_dual_panel_shell(viewport);
        let safe_rect = safe_map_rect(viewport, &shell).expect("fixture has a valid safe rect");
        let safe_width = safe_rect.max.x - safe_rect.min.x;
        let required_width_fit = MAP_WORLD_WIDTH * MAP_FIT_MARGIN * viewport.y / safe_width;
        let frame = initial_map_frame(&fresh_map_camera(), viewport, &shell).unwrap();

        assert!(safe_width > 0.0);
        assert!(required_width_fit > MAP_MAX_HEIGHT);
        assert_eq!(frame.height, MAP_MAX_HEIGHT);
        assert!(
            frame.height * safe_width / viewport.y < MAP_WORLD_WIDTH * MAP_FIT_MARGIN,
            "the finite cap leaves this smaller valid safe area cropped"
        );
    }

    #[test]
    fn initial_map_frame_waits_for_valid_viewport_and_shell_rects() {
        let viewport = Vec2::new(1600.0, 900.0);
        let map = fresh_map_camera();
        let shell = default_shell(viewport);
        assert!(initial_map_frame(&map, Vec2::ZERO, &shell).is_none());
        assert!(initial_map_frame(&map, Vec2::new(f32::NAN, viewport.y), &shell).is_none());

        let mut invalid_shell = shell;
        invalid_shell.panel = Some(shell_rect(
            Vec2::new(94.0, 70.0),
            Vec2::new(94.0, viewport.y - 48.0),
        ));
        assert!(initial_map_frame(&map, viewport, &invalid_shell).is_none());

        let mut incomplete_shell = shell;
        incomplete_shell.ticker = None;
        assert!(initial_map_frame(&map, viewport, &incomplete_shell).is_none());

        let mut out_of_bounds_shell = shell;
        out_of_bounds_shell.dock = Some(shell_rect(
            Vec2::new(viewport.x - 230.0, viewport.y - 250.0),
            Vec2::new(viewport.x + 1.0, viewport.y - 48.0),
        ));
        assert!(initial_map_frame(&map, viewport, &out_of_bounds_shell).is_none());
        let fallback_center = Vec2::new(-999.0, 999.0);
        assert_eq!(
            clamp_map_center_for_shell(
                fallback_center,
                map.height,
                Some(viewport),
                &out_of_bounds_shell
            ),
            clamp_map_center(
                fallback_center,
                map.height,
                logical_viewport_aspect(Some(viewport))
            )
        );

        let mut modal_shell = shell;
        modal_shell.modal_open = true;
        assert!(initial_map_frame(&map, viewport, &modal_shell).is_none());
    }

    #[test]
    fn initial_map_frame_does_not_overwrite_later_pan_or_zoom() {
        let viewport = Vec2::new(1600.0, 900.0);
        let shell = default_shell(viewport);
        let initial = initial_map_frame(&fresh_map_camera(), viewport, &shell).unwrap();
        let panned = initial.center + Vec2::new(12.0, -8.0);
        let zoomed = zoom_in_height(initial.height);
        let map = MapCamera {
            center: panned,
            height: zoomed,
            initial_frame_set: true,
        };

        assert!(initial_map_frame(&map, viewport, &shell).is_none());
        assert_eq!(map.center, panned);
        assert_eq!(map.height, zoomed);
    }

    #[test]
    fn subsequent_map_clamp_preserves_pan_in_safe_area_after_zoom() {
        let viewport = Vec2::new(1600.0, 900.0);
        let mut shell = default_shell(viewport);
        shell.panel = Some(shell_rect(
            Vec2::new(94.0, 70.0),
            Vec2::new(634.0, viewport.y - 48.0),
        ));
        shell.inspector = Some(shell_rect(
            Vec2::new(viewport.x - 370.0, 70.0),
            Vec2::new(viewport.x - 14.0, viewport.y - 148.0),
        ));
        let initial = initial_map_frame(&fresh_map_camera(), viewport, &shell).unwrap();
        let safe_rect = safe_map_rect(viewport, &shell).unwrap();
        let zoomed_height = zoom_in_height(initial.height);
        let panned_safe_center = Vec2::new(-80.0, 12.0);
        let safe_offset = safe_area_center_offset(zoomed_height, viewport, safe_rect);
        let panned_center = panned_safe_center - safe_offset;
        let clamped =
            clamp_map_center_for_shell(panned_center, zoomed_height, Some(viewport), &shell);
        let clamped_safe_center = clamped + safe_offset;

        assert!((clamped_safe_center - panned_safe_center).length() < 0.01);
        assert_ne!(
            clamped,
            clamp_map_center(
                panned_center,
                zoomed_height,
                logical_viewport_aspect(Some(viewport))
            ),
            "whole-viewport clamping would shift this safe-area pan"
        );
    }

    #[test]
    fn manual_input_before_valid_shell_rects_keeps_the_users_camera() {
        let viewport = Vec2::new(1600.0, 900.0);
        let mut map = fresh_map_camera();
        let mut incomplete_shell = default_shell(viewport);
        incomplete_shell.ticker = None;
        let frame = initial_map_frame(&map, viewport, &incomplete_shell);

        assert!(frame.is_none());
        assert!(!apply_initial_map_frame(&mut map, frame, true));
        assert!(map.initial_frame_set);
        assert_eq!(map.center, Vec2::ZERO);
        assert_eq!(map.height, MAP_HEIGHT);
        assert!(initial_map_frame(&map, viewport, &default_shell(viewport)).is_none());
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
        // Double-click: zoom * 1.75, clamped to the 40..820 height range.
        assert!((zoom_in_height(240.0) - 240.0 / 1.75).abs() < 1e-4);
        assert_eq!(zoom_in_height(40.0), 40.0);
        assert_eq!(zoom_in_height(300.0), 300.0 / 1.75);
        assert_eq!(zoom_in_height(0.0), 40.0);

        let viewport = Vec2::new(1600.0, 900.0);
        let shell = e5_dual_panel_shell(viewport);
        let initial_fit = initial_map_frame(&fresh_map_camera(), viewport, &shell)
            .expect("common dual-panel layout should fit")
            .height;
        let cap = map_max_fit_height(viewport);
        // Start below the cap so a wheel step has room to zoom out toward
        // (but never past) the map-border cap.
        let start = (cap * 0.5).max(40.0);
        let zoomed_out = wheel_zoom_height(start, -1.0, viewport);
        assert!(initial_fit > 340.0);
        assert!(MAP_MAX_HEIGHT - initial_fit >= 200.0);
        assert!(
            zoomed_out > start,
            "one manual wheel step should still zoom out"
        );
        assert!(
            zoomed_out <= cap + 1e-4,
            "zoom out must not exceed map-border cap ({cap})"
        );
        assert!(zoomed_out < MAP_MAX_HEIGHT);
    }

    #[test]
    fn wheel_zoom_stays_finite_at_both_height_limits() {
        let viewport = Vec2::new(1600.0, 900.0);
        let zoomed_out = wheel_zoom_height(MAP_HEIGHT, -f32::MAX, viewport);
        let zoomed_in = wheel_zoom_height(MAP_HEIGHT, f32::MAX, viewport);

        assert!(zoomed_out.is_finite());
        assert_eq!(zoomed_out, map_max_fit_height(viewport));
        assert!(zoomed_in.is_finite());
        assert_eq!(zoomed_in, 40.0);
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
}
