use std::f32::consts::PI;

use bevy::prelude::*;

use crate::{
    countries::{GlobeSurface, Nation},
    economy::{player_iso, NationEconomy},
    game::PlayPhase,
    globe::GLOBE_RADIUS,
};

/// Minimum great-circle angle for a trade route to get an aeroplane
/// instead of (well, in addition to) the low grazing ship arc.
const LONG_ROUTE_MIN_ANGLE: f32 = 35.0 * PI / 180.0;

/// Fallback root scale when no camera is reachable (historical value).
const FALLBACK_SCALE: f32 = 0.35;

/// Root scale vs camera distance from the world centre: keeps the wing
/// span icon-sized at regional zoom without vanishing at world zoom.
/// At 2.6 (MIN_DISTANCE) -> ~0.21, 3.65 (regional focus) -> ~0.30,
/// 7.0 (MAX_DISTANCE) -> 0.5 (cap).
pub(crate) fn zoom_scale(distance: f32) -> f32 {
    (distance * 0.082).clamp(0.18, 0.5)
}

pub struct PlanesPlugin;

impl Plugin for PlanesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlaneRoutes>()
            .add_systems(Update, (sync_trade_planes, move_planes).chain());
    }
}

#[derive(Resource, Default)]
pub(crate) struct PlaneRoutes {
    key: String,
}

#[derive(Component)]
pub(crate) struct TradePlane {
    /// Unit directions (see `lat_lon_dir`), not surface points.
    from: Vec3,
    to: Vec3,
    phase: f32,
    speed: f32,
}

// Bevy system: the 8 parameters are ECS-injected, not a callable API.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_trade_planes(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    mut routes: ResMut<PlaneRoutes>,
    nations: Query<(&Nation, &NationEconomy)>,
    planes: Query<Entity, With<TradePlane>>,
    camera: Query<&Transform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if *phase != PlayPhase::Running {
        if !routes.key.is_empty() {
            for entity in &planes {
                commands.entity(entity).despawn();
            }
            routes.key.clear();
        }
        return;
    }

    let Some((_, player)) = nations
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso())
    else {
        return;
    };
    let key = player.partner_isos().join(",");
    if key == routes.key {
        return;
    }
    for entity in &planes {
        commands.entity(entity).despawn();
    }
    routes.key = key;

    let spawn_scale = camera
        .iter()
        .next()
        .map_or(FALLBACK_SCALE, |t| zoom_scale(t.translation.length()));

    let from = lat_lon_dir(player.lat as f32, player.lon as f32);
    // Fuselage length 0.18 (same axis as the ship hull, forward = -Z);
    // the 0.36 wing span is what makes the plane read at altitude.
    let fuselage = meshes.add(Cuboid::new(0.05, 0.05, 0.18));
    let wing = meshes.add(Cuboid::new(0.36, 0.012, 0.07));
    let tailplane = meshes.add(Cuboid::new(0.14, 0.01, 0.045));
    let paint = materials.add(StandardMaterial {
        base_color: Color::srgb_u8(216, 211, 195),
        perceptual_roughness: 0.45,
        unlit: true,
        ..default()
    });
    for (index, partner_iso) in player.partner_isos().iter().enumerate() {
        let Some((_, partner)) = nations
            .iter()
            .find(|(nation, _)| nation.iso_num == *partner_iso)
        else {
            continue;
        };
        let to = lat_lon_dir(partner.lat as f32, partner.lon as f32);
        if !is_long_route(from, to) {
            continue;
        }
        let phase = (index as f32 * 0.19) % 1.0;
        let fuselage_mesh = fuselage.clone();
        let wing_mesh = wing.clone();
        let tail_mesh = tailplane.clone();
        let paint_child = paint.clone();
        commands
            .spawn((
                Name::new(format!("Trade plane {partner_iso}")),
                TradePlane {
                    from,
                    to,
                    phase,
                    speed: 0.055 + (index % 3) as f32 * 0.01,
                },
                GlobeSurface,
                // Root scale zooms with the camera (see zoom_scale) so the
                // 0.36 wing span stays icon-sized at regional zoom.
                Transform::from_translation(plane_pose(from, to, phase, GLOBE_RADIUS))
                    .with_scale(Vec3::splat(spawn_scale)),
            ))
            .with_children(move |parent| {
                parent.spawn((
                    Name::new("Fuselage"),
                    Mesh3d(fuselage_mesh),
                    MeshMaterial3d(paint_child.clone()),
                    Transform::default(),
                ));
                parent.spawn((
                    Name::new("Wing"),
                    Mesh3d(wing_mesh),
                    MeshMaterial3d(paint_child.clone()),
                    Transform::from_xyz(0.0, 0.02, -0.01),
                ));
                parent.spawn((
                    Name::new("Tailplane"),
                    Mesh3d(tail_mesh),
                    MeshMaterial3d(paint_child),
                    Transform::from_xyz(0.0, 0.02, 0.085),
                ));
            });
    }
}

fn move_planes(
    time: Res<Time>,
    camera: Query<&Transform, (With<Camera3d>, Without<TradePlane>)>,
    mut planes: Query<(&TradePlane, &mut Transform)>,
) {
    let scale = camera
        .iter()
        .next()
        .map_or(FALLBACK_SCALE, |t| zoom_scale(t.translation.length()));
    for (plane, mut transform) in &mut planes {
        let t = (time.elapsed_secs() * plane.speed + plane.phase).fract();
        let pos = plane_pose(plane.from, plane.to, t, GLOBE_RADIUS);
        transform.translation = pos;
        let radial = pos.normalize_or_zero();
        if radial == Vec3::ZERO {
            continue;
        }
        let next_t = (t + 0.01).min(1.0);
        let ahead = plane_pose(plane.from, plane.to, next_t, GLOBE_RADIUS) - pos;
        if ahead.length_squared() > 1e-8 {
            // Up = radial outward normal: nose along the tangent sample,
            // wings level with the horizon, i. e. zero roll.
            transform.look_to(ahead, radial);
        }
        // look_to preserves scale; assign explicitly anyway.
        transform.scale = Vec3::splat(scale);
    }
}

/// Pure pose on the long arc: slerp direction plus a `sin(pi t)` lift whose
/// peak magnitude is the web `buildArcCurve` apex bonus,
/// `min(1.15, 0.14 + chord * 0.26)` (no extra altitude bonus), so the
/// mid-arc height is `radius + lift` and grows with the chord.
/// `from`/`to` are unit directions; `t` in `0..=1` is clamped.
pub(crate) fn plane_pose(from: Vec3, to: Vec3, t: f32, radius: f32) -> Vec3 {
    let t = t.clamp(0.0, 1.0);
    let from_dir = from.normalize_or_zero();
    let to_dir = to.normalize_or_zero();
    if from_dir == Vec3::ZERO || to_dir == Vec3::ZERO {
        return Vec3::Y * radius;
    }
    let chord = from_dir.distance(to_dir) * radius;
    let lift = (0.14 + chord * 0.26).min(1.15);
    arc_dir(from_dir, to_dir, t) * (radius + lift * (PI * t).sin())
}

fn arc_dir(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    if (from + to).length_squared() < 1e-4 {
        // Antipodal fallback (web buildArcCurve): route over the pole.
        let via = if from.dot(Vec3::Y).abs() > 0.999 {
            Vec3::X
        } else {
            Vec3::Y
        };
        let dir = if t < 0.5 {
            from.slerp(via, t * 2.0)
        } else {
            via.slerp(to, t * 2.0 - 1.0)
        };
        dir.normalize_or_zero()
    } else {
        from.slerp(to, t).normalize_or_zero()
    }
}

pub(crate) fn is_long_route(from: Vec3, to: Vec3) -> bool {
    let from_dir = from.normalize_or_zero();
    let to_dir = to.normalize_or_zero();
    if from_dir == Vec3::ZERO || to_dir == Vec3::ZERO {
        return false;
    }
    from_dir.angle_between(to_dir) > LONG_ROUTE_MIN_ANGLE
}

fn lat_lon_dir(lat: f32, lon: f32) -> Vec3 {
    crate::countries::lat_lon_to_vec3(lat, lon, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_endpoints_sit_on_the_surface_at_radius() {
        let from = lat_lon_dir(41.9, 12.5);
        let to = lat_lon_dir(52.5, 13.4);
        let start = plane_pose(from, to, 0.0, GLOBE_RADIUS);
        let end = plane_pose(from, to, 1.0, GLOBE_RADIUS);
        assert!(start.distance(from * GLOBE_RADIUS) < 1e-4);
        assert!(end.distance(to * GLOBE_RADIUS) < 1e-4);
    }

    #[test]
    fn mid_arc_height_grows_with_the_chord() {
        let short_from = lat_lon_dir(0.0, 0.0);
        let short_to = lat_lon_dir(0.0, 10.0);
        let long_to = lat_lon_dir(0.0, 90.0);
        let short_mid = plane_pose(short_from, short_to, 0.5, GLOBE_RADIUS).length();
        let long_mid = plane_pose(short_from, long_to, 0.5, GLOBE_RADIUS).length();
        assert!(short_mid > GLOBE_RADIUS);
        assert!(long_mid > short_mid);
    }

    #[test]
    fn antipodal_pose_is_finite_and_nonzero() {
        let from = lat_lon_dir(0.0, 0.0);
        let to = lat_lon_dir(0.0, 180.0);
        for t in [0.25, 0.5, 0.75] {
            let pose = plane_pose(from, to, t, GLOBE_RADIUS);
            assert!(pose.is_finite());
            assert!(pose.length_squared() > 0.0);
        }
        // Routed over the North Pole: mid-arc sits high on +Y.
        let mid = plane_pose(from, to, 0.5, GLOBE_RADIUS);
        assert!(mid.y > GLOBE_RADIUS);
    }

    #[test]
    fn zoom_scale_hits_min_mid_max_and_clamps() {
        assert!(
            (zoom_scale(2.6) - 0.2132).abs() < 1e-4,
            "min: {}",
            zoom_scale(2.6)
        );
        assert!(
            (zoom_scale(3.65) - 0.2993).abs() < 1e-4,
            "mid: {}",
            zoom_scale(3.65)
        );
        assert_eq!(zoom_scale(7.0), 0.5);
        assert_eq!(zoom_scale(0.0), 0.18);
        assert_eq!(zoom_scale(100.0), 0.5);
        assert!(zoom_scale(3.65) > zoom_scale(2.6));
        assert!(zoom_scale(7.0) > zoom_scale(3.65));
    }

    #[test]
    fn long_route_threshold_is_35_degrees() {
        let from = lat_lon_dir(0.0, 0.0);
        assert!(!is_long_route(from, lat_lon_dir(0.0, 10.0)));
        assert!(is_long_route(from, lat_lon_dir(0.0, 90.0)));
    }
}
