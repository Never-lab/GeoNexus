use std::f32::consts::PI;

use bevy::prelude::*;

use crate::{
    countries::{GlobeSurface, Nation},
    economy::{player_iso, NationEconomy},
    game::PlayPhase,
    globe::GLOBE_RADIUS,
};

/// Base skim height above the ocean, and extra lift at mid-arc.
/// Total mid-arc quota is GLOBE_RADIUS + 0.04: a ship, not an aircraft.
const SHIP_ALTITUDE: f32 = 0.02;
const SHIP_LIFT: f32 = 0.02;

/// Fallback root scale when no camera is reachable (historical value).
const FALLBACK_SCALE: f32 = 0.4;

/// Root scale vs camera distance from the world centre: keeps the hull
/// icon-sized at regional zoom without vanishing at world zoom.
/// At 2.6 (MIN_DISTANCE) -> ~0.21, 3.65 (regional focus) -> ~0.30,
/// 7.0 (MAX_DISTANCE) -> 0.5 (cap).
pub(crate) fn zoom_scale(distance: f32) -> f32 {
    (distance * 0.082).clamp(0.18, 0.5)
}

pub struct ShipsPlugin;

impl Plugin for ShipsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShipRoutes>()
            .add_systems(Update, (sync_trade_ships, move_ships).chain());
    }
}

#[derive(Resource, Default)]
pub(crate) struct ShipRoutes {
    key: String,
}

#[derive(Component)]
pub(crate) struct TradeShip {
    from: Vec3,
    to: Vec3,
    phase: f32,
    speed: f32,
}

// Bevy system: the 8 parameters are ECS-injected, not a callable API.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_trade_ships(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    mut routes: ResMut<ShipRoutes>,
    nations: Query<(&Nation, &NationEconomy)>,
    ships: Query<Entity, With<TradeShip>>,
    camera: Query<&Transform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if *phase != PlayPhase::Running {
        if !routes.key.is_empty() {
            for entity in &ships {
                // EntityCommands::despawn recurses into Children (Bevy 0.20).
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
    for entity in &ships {
        commands.entity(entity).despawn();
    }
    routes.key = key;

    let spawn_scale = camera
        .iter()
        .next()
        .map_or(FALLBACK_SCALE, |t| zoom_scale(t.translation.length()));

    let from = lat_lon_dir(player.lat as f32, player.lon as f32);

    // Created once per route rebuild and cloned into every ship (and child).
    // Local axes: -Z is forward (Transform::look_to), +Y is the radial up.
    let hull_mesh = meshes.add(Cuboid::new(0.07, 0.032, 0.12));
    let bow_mesh = meshes.add(Cuboid::new(0.045, 0.03, 0.06));
    let tower_mesh = meshes.add(Cuboid::new(0.035, 0.045, 0.035));
    let container_mesh = meshes.add(Cuboid::new(0.052, 0.026, 0.026));
    let hull_mat = materials.add(unlit(Color::srgb(0.267, 0.345, 0.416))); // #44586a steel
    let tower_mat = materials.add(unlit(Color::srgb(0.9, 0.91, 0.92)));
    let container_mats: [Handle<StandardMaterial>; 3] = [
        Color::srgb(0.478, 0.627, 0.722), // trade #7aa0b8
        Color::srgb(0.58, 0.32, 0.22),    // rust
        Color::srgb(0.62, 0.49, 0.28),    // brass
    ]
    .map(|color| materials.add(unlit(color)));

    for (index, partner_iso) in player.partner_isos().iter().enumerate() {
        let Some((_, partner)) = nations
            .iter()
            .find(|(nation, _)| nation.iso_num == *partner_iso)
        else {
            continue;
        };
        let to = lat_lon_dir(partner.lat as f32, partner.lon as f32);
        let phase = (index as f32 * 0.17) % 1.0;
        let speed = 0.035 + (index % 3) as f32 * 0.008;
        // Outbound plus return on the same route, phase-shifted by half a
        // cycle so the traffic is two-way at all times.
        for (leg_from, leg_to, leg_phase, label) in [
            (from, to, phase, ""),
            (to, from, (phase + 0.5) % 1.0, " return"),
        ] {
            let (pos, ahead, up) = ship_pose(leg_from, leg_to, leg_phase);
            let mut transform = Transform::from_translation(pos);
            if ahead.length_squared() > 1e-8 {
                transform.look_to(ahead, up);
            }
            // Root scale zooms with the camera (see zoom_scale) so ships
            // stay icon-sized at regional zoom.
            transform.scale = Vec3::splat(spawn_scale);
            commands
                .spawn((
                    Name::new(format!("Trade {partner_iso}{label}")),
                    TradeShip {
                        from: leg_from,
                        to: leg_to,
                        phase: leg_phase,
                        speed,
                    },
                    GlobeSurface,
                    transform,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Name::new("Hull"),
                        Mesh3d(hull_mesh.clone()),
                        MeshMaterial3d(hull_mat.clone()),
                        Transform::from_translation(Vec3::new(0.0, 0.0, 0.02)),
                    ));
                    parent.spawn((
                        Name::new("Bow"),
                        Mesh3d(bow_mesh.clone()),
                        MeshMaterial3d(hull_mat.clone()),
                        Transform::from_translation(Vec3::new(0.0, 0.0, -0.055))
                            .with_rotation(Quat::from_rotation_y(PI / 4.0)),
                    ));
                    for (i, mat) in container_mats.iter().enumerate() {
                        parent.spawn((
                            Name::new(format!("Container {i}")),
                            Mesh3d(container_mesh.clone()),
                            MeshMaterial3d(mat.clone()),
                            Transform::from_translation(Vec3::new(
                                0.0,
                                0.029,
                                -0.028 + i as f32 * 0.03,
                            )),
                        ));
                    }
                    parent.spawn((
                        Name::new("Tower"),
                        Mesh3d(tower_mesh.clone()),
                        MeshMaterial3d(tower_mat.clone()),
                        Transform::from_translation(Vec3::new(0.0, 0.038, 0.062)),
                    ));
                });
        }
    }
}

fn move_ships(
    time: Res<Time>,
    camera: Query<&Transform, (With<Camera3d>, Without<TradeShip>)>,
    mut ships: Query<(&TradeShip, &mut Transform)>,
) {
    let scale = camera
        .iter()
        .next()
        .map_or(FALLBACK_SCALE, |t| zoom_scale(t.translation.length()));
    for (ship, mut transform) in &mut ships {
        let t = (time.elapsed_secs() * ship.speed + ship.phase).fract();
        let (pos, ahead, up) = ship_pose(ship.from, ship.to, t);
        transform.translation = pos;
        if ahead.length_squared() > 1e-8 {
            transform.look_to(ahead, up);
        }
        // look_to preserves scale; assign explicitly anyway.
        transform.scale = Vec3::splat(scale);
    }
}

/// Pure pose for a ship travelling the great circle `from` -> `to`.
/// Returns (position, ahead, up): `up` is the radial normal and `ahead` the
/// unit tangent in the direction of travel, so the bow stays flat on the
/// surface. Equivalent to slerp at (almost) constant radius: the arc never
/// cuts through the globe, whatever the route length.
pub(crate) fn ship_pose(from: Vec3, to: Vec3, t: f32) -> (Vec3, Vec3, Vec3) {
    let t = t.clamp(0.0, 1.0);
    let start = from.normalize_or_zero();
    let end = to.normalize_or_zero();
    if start.length_squared() < 1e-8 || end.length_squared() < 1e-8 {
        return (Vec3::Y * (GLOBE_RADIUS + SHIP_ALTITUDE), Vec3::X, Vec3::Y);
    }
    let dot = start.dot(end).clamp(-1.0, 1.0);
    let tangent = end - start * dot;
    let tangent = if tangent.length_squared() > 1e-8 {
        tangent.normalize()
    } else {
        start.any_orthonormal_vector()
    };
    let angle = t * dot.acos();
    let (sin, cos) = angle.sin_cos();
    let radial = start * cos + tangent * sin;
    let ahead = tangent * cos - start * sin;
    let height = GLOBE_RADIUS + SHIP_ALTITUDE + (t * PI).sin() * SHIP_LIFT;
    (radial * height, ahead, radial)
}

fn unlit(base_color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color,
        perceptual_roughness: 0.9,
        unlit: true,
        ..default()
    }
}

fn lat_lon_dir(lat: f32, lon: f32) -> Vec3 {
    crate::countries::lat_lon_to_vec3(lat, lon, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn trade_arc_stays_above_the_ocean() {
        let from = lat_lon_dir(41.9, 12.5);
        let to = lat_lon_dir(52.5, 13.4);
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let (pos, _, _) = ship_pose(from, to, t);
            assert!(pos.length() > GLOBE_RADIUS, "t={t} under the ocean");
            assert!(
                pos.length() <= GLOBE_RADIUS + 0.06,
                "t={t} quota aerea: {}",
                pos.length()
            );
        }
        let (mid, _, _) = ship_pose(from, to, 0.5);
        assert!(mid.length() <= GLOBE_RADIUS + 0.06);
    }

    #[test]
    fn ship_pose_endpoints_skim_the_globe() {
        let from = lat_lon_dir(41.9, 12.5);
        let to = lat_lon_dir(52.5, 13.4);
        let skim = GLOBE_RADIUS + SHIP_ALTITUDE;
        let (pos0, _, _) = ship_pose(from, to, 0.0);
        let (pos1, _, _) = ship_pose(from, to, 1.0);
        assert!((pos0 - from * skim).length() < 1e-3, "t=0: {pos0}");
        assert!((pos1 - to * skim).length() < 1e-3, "t=1: {pos1}");
        assert!((pos0.length() - skim).abs() < 1e-4);
        assert!((pos1.length() - skim).abs() < 1e-4);
    }

    #[test]
    fn ship_bow_is_tangent_to_the_surface() {
        let from = lat_lon_dir(41.9, 12.5);
        let to = lat_lon_dir(-33.9, 18.4);
        for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let (_, ahead, up) = ship_pose(from, to, t);
            assert!(ahead.dot(up).abs() < 1e-4, "t={t} dot={}", ahead.dot(up));
            assert!((ahead.length() - 1.0).abs() < 1e-4, "t={t}");
        }
    }
}
