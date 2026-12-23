use std::f32::consts::FRAC_PI_2;

use bevy::{
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    prelude::*,
};

use crate::globe::GLOBE_RADIUS;

const MIN_DISTANCE: f32 = GLOBE_RADIUS + 0.6;
const MAX_DISTANCE: f32 = 12.0;
const START_DISTANCE: f32 = 6.0;
const YAW_SPEED: f32 = 0.005;
const PITCH_SPEED: f32 = 0.005;
const ZOOM_SPEED: f32 = 0.12;
const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.05;

pub struct OrbitCameraPlugin;

impl Plugin for OrbitCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera)
            .add_systems(Update, orbit_camera);
    }
}

#[derive(Component)]
struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

fn spawn_camera(mut commands: Commands) {
    let orbit = OrbitCamera {
        yaw: 0.4,
        pitch: 0.25,
        distance: START_DISTANCE,
    };
    commands.spawn((
        Name::new("OrbitCamera"),
        Camera3d::default(),
        orbit_transform(&orbit),
        orbit,
    ));
}

fn orbit_camera(
    mut camera: Single<(&mut Transform, &mut OrbitCamera)>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
) {
    let (transform, orbit) = &mut *camera;

    if mouse_buttons.pressed(MouseButton::Left) {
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

    if mouse_scroll.delta.y != 0.0 {
        orbit.distance = apply_zoom(orbit.distance, mouse_scroll.delta.y);
    }

    **transform = orbit_transform(orbit);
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
    (distance * (1.0 - scroll_y * ZOOM_SPEED)).clamp(MIN_DISTANCE, MAX_DISTANCE)
}

fn orbit_transform(orbit: &OrbitCamera) -> Transform {
    let rotation = Quat::from_euler(EulerRot::YXZ, orbit.yaw, orbit.pitch, 0.0);
    let translation = rotation * Vec3::new(0.0, 0.0, orbit.distance);
    Transform::from_translation(translation).looking_at(Vec3::ZERO, Vec3::Y)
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
}
