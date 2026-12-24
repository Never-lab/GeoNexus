use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::anti_alias::fxaa::Fxaa;
use bevy::camera::ScalingMode;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
};
use bevy_egui::input::EguiWantsInput;

use crate::{
    countries::lat_lon_to_vec3,
    economy::NationEconomy,
    game::{MapView, PlayPhase},
    globe::GLOBE_RADIUS,
    picking::{shell_blocks_pointer, NationFocus, ShellPointerBlock},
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
const MAP_MAX_HEIGHT: f32 = 340.0;
// shortcut: framing assumes the 1600x900 window and the 390px command panel
const MAP_PANEL_SHIFT: f32 = 195.0 * MAP_HEIGHT / 900.0;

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
struct MapCamera {
    center: Vec2,
    height: f32,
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
            center: Vec2::new(-MAP_PANEL_SHIFT, 0.0),
            height: MAP_HEIGHT,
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

#[allow(clippy::too_many_arguments)]
fn orbit_camera(
    time: Res<Time>,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    egui: Res<EguiWantsInput>,
    block: Res<ShellPointerBlock>,
    focus: Res<CameraFocus>,
    selected: Option<Res<NationFocus>>,
    economies: Query<&NationEconomy>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut camera: Single<(
        &mut Transform,
        &mut Projection,
        &mut OrbitCamera,
        &mut MapCamera,
    )>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
) {
    if shell_blocks_pointer(&egui, &block, windows.iter().next()) {
        return;
    }
    let (transform, projection, orbit, map) = &mut *camera;
    if showing_map(*phase, *view) {
        if mouse_buttons.pressed(MouseButton::Left) {
            map.center.x -= mouse_motion.delta.x * map.height * 0.002;
            map.center.y += mouse_motion.delta.y * map.height * 0.002;
        }
        if mouse_scroll.delta.y != 0.0 {
            map.height = (map.height * (1.0 - mouse_scroll.delta.y * ZOOM_SPEED))
                .clamp(40.0, MAP_MAX_HEIGHT);
            if let Projection::Orthographic(ortho) = &mut **projection {
                ortho.scaling_mode = ScalingMode::FixedVertical {
                    viewport_height: map.height,
                };
            }
        }
        let aspect = match &**projection {
            Projection::Orthographic(ortho) if ortho.area.height() > 0.0 => {
                Some(ortho.area.width() / ortho.area.height())
            }
            _ => None,
        };
        map.center = clamp_map_center(map.center, map.height, aspect);
        **transform = map_transform(map);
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
        start_focus(orbit, focus.lat, focus.lon, distance);
    }
    let selected_iso = selected
        .as_deref()
        .and_then(|focus| focus.selected.as_deref());
    if selected_iso != orbit.selected_iso.as_deref() {
        orbit.selected_iso = selected_iso.map(str::to_string);
        if let Some(iso) = selected_iso {
            if let Some(economy) = economies.iter().find(|e| e.iso_num == iso) {
                let distance = focus_distance(orbit.distance);
                start_focus(orbit, economy.lat as f32, economy.lon as f32, distance);
            }
        }
    }

    // User input cancels the glide immediately (web controls 'start' parity).
    if dragging || scrolling {
        orbit.tween = None;
    }
    step_focus(orbit, time.delta_secs());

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

fn start_focus(orbit: &mut OrbitCamera, lat: f32, lon: f32, distance: f32) {
    let (end_yaw, end_pitch) = yaw_pitch_for_lat_lon(lat, lon);
    orbit.tween = Some(FocusTween {
        start_yaw: orbit.yaw,
        start_pitch: orbit.pitch,
        start_distance: orbit.distance,
        end_yaw,
        end_pitch,
        end_distance: clamp_distance(distance),
        elapsed: 0.0,
    });
}

fn step_focus(orbit: &mut OrbitCamera, dt: f32) {
    let Some(mut tween) = orbit.tween else {
        return;
    };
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
