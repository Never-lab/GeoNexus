use std::{f32::consts::PI, sync::Arc};

use bevy::prelude::*;

use crate::{
    countries::{GlobeSurface, Nation},
    economy::NationEconomy,
    game::{
        despawn_all, reset_resource, sim_days, ClockSpeed, GameClock, GameSet, IconTempo, PlayPhase,
    },
    globe::GLOBE_RADIUS,
    icon_mesh::prism_mesh,
    sea::{sea_path, SeaPath},
    world3d::fingerprint,
};

/// Constant skim height above the ocean along the whole sea path: a ship
/// sails flat on the surface, it does not climb on an arc.
const SHIP_ALTITUDE: f32 = 0.02;

/// Fallback root scale when no camera is reachable.
const FALLBACK_SCALE: f32 = 0.15;

/// Root scale vs camera distance from the world centre. Sized against the
/// map, not the screen: the hull local length is 0.175 world units, so at
/// regional focus (3.65) scale 0.146 gives a 0.026-unit hull — about 1/8
/// of Italy's length on the globe instead of the old 1/4 (the previous
/// 0.082 factor, shared with planes, made ships dwarf coastal states).
/// At 2.6 (MIN_DISTANCE) -> 0.104, 3.65 (regional) -> 0.146,
/// 7.0 (MAX_DISTANCE) -> 0.22 (cap, still legible on the whole globe).
pub(crate) fn zoom_scale(distance: f32) -> f32 {
    (distance * 0.04).clamp(0.08, 0.22)
}

pub struct ShipsPlugin;

impl Plugin for ShipsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShipRoutes>()
            .add_systems(
                Update,
                (
                    sync_trade_ships
                        .in_set(GameSet::SyncWorld)
                        .run_if(in_state(PlayPhase::Running)),
                    move_ships.in_set(GameSet::Animate),
                ),
            )
            .add_systems(
                OnExit(PlayPhase::Running),
                (despawn_all::<With<TradeShip>>, reset_resource::<ShipRoutes>),
            );
    }
}

#[derive(Resource, Default)]
pub(crate) struct ShipRoutes {
    key: Option<u64>,
}

#[derive(Component)]
pub(crate) struct TradeShip {
    /// Ocean waypoints (unit dirs) from player to partner, shared with the
    /// return leg which just traverses it backwards.
    path: Arc<SeaPath>,
    reversed: bool,
    phase: f32,
    /// Laps per *vehicle day* over this path: a base angular pace per
    /// day normalised by path length, recomputed per route at spawn.
    /// Driven by `IconTempo` (game.rs): simulation flow, but capped so
    /// 8x does not turn ships into race cars.
    speed: f32,
}

/// Pose on a sea path at travelled distance `dist` (radians from the
/// path start, in the direction of travel): (position, ahead, up).
fn pose_on_path(path: &SeaPath, reversed: bool, dist: f32) -> (Vec3, Vec3, Vec3) {
    let total = path.total_angle();
    let (dir, ahead, up) = if reversed {
        let (dir, ahead, up) = path.point_at(total - dist);
        (dir, -ahead, up)
    } else {
        path.point_at(dist)
    };
    (dir * (GLOBE_RADIUS + SHIP_ALTITUDE), ahead, up)
}

// Bevy system: the parameters are ECS-injected, not a callable API.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_trade_ships(
    mut commands: Commands,
    mut routes: ResMut<ShipRoutes>,
    nations: Query<(&Nation, &NationEconomy)>,
    ships: Query<Entity, With<TradeShip>>,
    camera: Query<&Transform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player_iso = player.iso();
    let Some((_, player)) = nations
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso)
    else {
        return;
    };
    // Keyed by player too: loading another nation's save must reroute.
    let key = Some(fingerprint(&(player_iso, player.partner_isos())));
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
    // Hull silhouette: pointed bow, parallel mid-body, squared stern —
    // a prism extruded from the plan outline, not a box with a rotated
    // box stuck on the front.
    let hull_mesh = meshes.add(prism_mesh(
        &[
            (0.0, -0.09),
            (0.03, -0.045),
            (0.038, 0.0),
            (0.038, 0.055),
            (0.028, 0.085),
            (-0.028, 0.085),
            (-0.038, 0.055),
            (-0.038, 0.0),
            (-0.03, -0.045),
        ],
        -0.01,
        0.02,
    ));
    let tower_mesh = meshes.add(Cuboid::new(0.035, 0.045, 0.035));
    let container_mesh = meshes.add(Cuboid::new(0.052, 0.026, 0.026));
    // Realistic dark steel + corrugated cargo hull.
    let hull_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.24, 0.30),
        perceptual_roughness: 0.48,
        metallic: 0.56,
        ..default()
    });
    let tower_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.86, 0.89),
        perceptual_roughness: 0.38,
        metallic: 0.35,
        ..default()
    });
    let container_mats: [Handle<StandardMaterial>; 3] = [
        Color::srgb(0.28, 0.39, 0.48), // maritime slate blue
        Color::srgb(0.46, 0.23, 0.19), // freight oxide red
        Color::srgb(0.26, 0.36, 0.29), // shipping container olive
    ]
    .map(|color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.62,
            metallic: 0.34,
            ..default()
        })
    });

    let mut used_bearings: Vec<f32> = Vec::new();
    for (index, partner_iso) in player.partner_isos().iter().enumerate() {
        let Some((_, partner)) = nations
            .iter()
            .find(|(nation, _)| nation.iso_num == *partner_iso)
        else {
            continue;
        };
        let bearing = ((partner.lat - player.lat).atan2(partner.lon - player.lon)) as f32;
        if used_bearings.iter().any(|&b| {
            let diff = (bearing - b + PI).rem_euclid(std::f32::consts::TAU) - PI;
            diff.abs() < 0.42
        }) {
            continue;
        }
        let to = lat_lon_dir(partner.lat as f32, partner.lon as f32);
        // Sea route only: the path follows ocean cells (see sea.rs), so a
        // ship Italy -> Germany sails round Gibraltar and up the Atlantic
        // instead of cutting across France. Landlocked partners (or
        // sealed basins) get no ship; long-haul trade still gets a plane.
        let Some(path) = sea_path(from, to) else {
            continue;
        };
        used_bearings.push(bearing);
        let phase = (index as f32 * 0.23) % 1.0;
        // ~0.07 rad/day ≈ 450 km/day: slow enough to read at 1x, and the
        // IconTempo cap keeps 8x from turning it into a race car.
        let pace = 0.07 + (index % 3) as f32 * 0.015; // rad per vehicle-day along the path
        let speed = pace / path.total_angle().max(0.01);
        // One sleek vessel per deduplicated coastal corridor (no conga-line beaching).
        {
            let (reversed, leg_phase, label) = (index % 2 == 1, phase, "");
            let offshore_t = 0.07 + leg_phase * 0.86;
            let dist = offshore_t * path.total_angle();
            let (pos, ahead, up) = pose_on_path(&path, reversed, dist);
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
                        path: path.clone(),
                        reversed,
                        phase: leg_phase,
                        speed,
                    },
                    GlobeSurface,
                    Visibility::Inherited,
                    transform,
                ))
                .with_children(|parent| {
                    let mut hull = parent.spawn((
                        Name::new("Cargo ship realistic hull"),
                        Transform::default(),
                        Visibility::Inherited,
                    ));
                    hull.with_children(|hull| {
                        hull.spawn((
                            Name::new("Hull"),
                            Mesh3d(hull_mesh.clone()),
                            MeshMaterial3d(hull_mat.clone()),
                            Pickable::IGNORE,
                            Transform::default(),
                        ));
                        for (i, mat) in container_mats.iter().enumerate() {
                            hull.spawn((
                                Name::new(format!("Container {i}")),
                                Mesh3d(container_mesh.clone()),
                                MeshMaterial3d(mat.clone()),
                                Pickable::IGNORE,
                                Transform::from_translation(Vec3::new(
                                    0.0,
                                    0.033,
                                    -0.028 + i as f32 * 0.03,
                                )),
                            ));
                        }
                        hull.spawn((
                            Name::new("Tower"),
                            Mesh3d(tower_mesh.clone()),
                            MeshMaterial3d(tower_mat.clone()),
                            Pickable::IGNORE,
                            Transform::from_translation(Vec3::new(0.0, 0.042, 0.062)),
                        ));
                    });
                });
        }
    }
}

fn move_ships(
    clock: Res<GameClock>,
    time_speed: Res<ClockSpeed>,
    settings: Option<Res<crate::settings::GameSettings>>,
    mut tempo: Local<IconTempo>,
    camera: Query<&Transform, (With<Camera3d>, Without<TradeShip>)>,
    mut ships: Query<(&TradeShip, &mut Transform)>,
) {
    // Simulation-driven icon time (frozen in pause/gates, capped at 8x):
    // paused world = still ships, see `vehicle_days_delta` in game.rs.
    let now_sim = sim_days(&clock, &time_speed);
    let reduced = settings
        .as_deref()
        .is_some_and(|settings| settings.graphics.reduced_animations);
    let now = if reduced {
        tempo.freeze(now_sim)
    } else {
        tempo.advance(now_sim, time_speed.speed)
    } as f32;
    let scale = camera
        .iter()
        .next()
        .map_or(FALLBACK_SCALE, |t| zoom_scale(t.translation.length()));
    for (ship, mut transform) in &mut ships {
        let raw_t = (now * ship.speed + ship.phase).fract();
        // Keep ships strictly offshore in open sea (never beaching onto coastal capitals).
        let t = 0.07 + raw_t * 0.86;
        let (pos, ahead, up) = pose_on_path(&ship.path, ship.reversed, t * ship.path.total_angle());
        transform.translation = pos;
        if ahead.length_squared() > 1e-8 {
            transform.look_to(ahead, up);
        }
        // look_to preserves scale; assign explicitly anyway.
        transform.scale = Vec3::splat(scale);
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
            (zoom_scale(2.6) - 0.104).abs() < 1e-4,
            "min: {}",
            zoom_scale(2.6)
        );
        assert!(
            (zoom_scale(3.65) - 0.146).abs() < 1e-4,
            "mid: {}",
            zoom_scale(3.65)
        );
        assert_eq!(zoom_scale(7.0), 0.22);
        assert_eq!(zoom_scale(0.0), 0.08);
        assert_eq!(zoom_scale(100.0), 0.22);
        assert!(zoom_scale(3.65) > zoom_scale(2.6));
        assert!(zoom_scale(7.0) > zoom_scale(3.65));
        // Hull (local length 0.175) at regional focus stays small against
        // the map: ~0.026 world units, not the old ~0.052.
        let hull = 0.175 * zoom_scale(3.65);
        assert!(hull > 0.02 && hull < 0.035, "regional hull: {hull}");
    }

    #[test]
    fn ship_pose_skim_the_globe_flat_along_the_sea_path() {
        let path = sea_path(lat_lon_dir(41.9, 12.5), lat_lon_dir(52.5, 13.4)).unwrap();
        let skim = GLOBE_RADIUS + SHIP_ALTITUDE;
        for frac in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let (pos, _, _) = pose_on_path(&path, false, frac * path.total_angle());
            assert!(
                (pos.length() - skim).abs() < 1e-4,
                "frac={frac}: {}",
                pos.length()
            );
            assert!(
                !crate::sea::is_land_dir(pos),
                "frac={frac} over land at {pos}"
            );
        }
    }

    #[test]
    fn ship_bow_is_tangent_and_return_leg_is_reversed() {
        let path = sea_path(lat_lon_dir(41.9, 12.5), lat_lon_dir(-33.9, 18.4)).unwrap();
        for frac in [0.1, 0.5, 0.9] {
            let dist = frac * path.total_angle();
            let (_, ahead, up) = pose_on_path(&path, false, dist);
            assert!(
                ahead.dot(up).abs() < 1e-4,
                "frac={frac} dot={}",
                ahead.dot(up)
            );
            assert!((ahead.length() - 1.0).abs() < 1e-4, "frac={frac}");
            // Same travelled distance on the return leg: same point on the
            // path mirrored, opposite heading.
            let (fwd_pos, fwd_ahead, _) = pose_on_path(&path, false, dist);
            let (ret_pos, ret_ahead, _) = pose_on_path(&path, true, path.total_angle() - dist);
            assert!((fwd_pos - ret_pos).length() < 1e-4);
            assert!((fwd_ahead + ret_ahead).length() < 1e-3);
        }
    }
}
