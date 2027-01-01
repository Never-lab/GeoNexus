use std::sync::Arc;

use bevy::prelude::*;

use crate::{
    countries::Nation,
    economy::NationEconomy,
    game::{
        despawn_all, reset_resource, sim_days, ClockSpeed, GameClock, GameSet, IconTempo, MapView,
        PlayPhase,
    },
    globe::GLOBE_RADIUS,
    routes::{trade_key, trade_routes},
    sea::SeaPath,
    world3d::{
        behind_globe, globe_scale, globe_view_visible, map_size,
        models::{spawn_flat_cargo_children, BlenderModelOverrides, World3dPalette},
    },
};

/// Constant skim height above the ocean along the whole sea path: a ship
/// sails flat on the surface, it does not climb on an arc.
const SHIP_ALTITUDE: f32 = 0.02;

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
    view: Res<State<MapView>>,
    palette: Res<World3dPalette>,
    overrides: Res<BlenderModelOverrides>,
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
    let key = Some(trade_key(player_iso, player));
    if key == routes.key {
        return;
    }
    for entity in &ships {
        commands.entity(entity).despawn();
    }
    routes.key = key;

    let position = |iso: &str| {
        nations
            .iter()
            .find(|(nation, _)| nation.iso_num == iso)
            .map(|(_, economy)| (economy.lat, economy.lon))
    };
    for (index, route) in trade_routes(player, position).into_iter().enumerate() {
        // Landlocked partners get no ship; long-haul trade still gets a plane.
        let Some(path) = route.sea else {
            continue;
        };
        // ~0.07 rad/day ≈ 450 km/day: slow enough to read at 1x, and the
        // IconTempo cap keeps 8x from turning it into a race car.
        let pace = 0.07 + (index % 3) as f32 * 0.015; // rad per vehicle-day along the path
        commands
            .spawn((
                Name::new(format!("Trade {}", route.partner_iso)),
                TradeShip {
                    speed: pace / path.total_angle().max(0.01),
                    path,
                    reversed: index % 2 == 1,
                    phase: (index as f32 * 0.23) % 1.0,
                },
                globe_view_visible(**view),
                // Posed and scaled by `move_ships`.
                Transform::from_scale(Vec3::ZERO),
            ))
            .with_children(|parent| spawn_flat_cargo_children(parent, &palette, &overrides));
    }
}

fn move_ships(
    clock: Res<GameClock>,
    time_speed: Res<ClockSpeed>,
    settings: Option<Res<crate::settings::GameSettings>>,
    mut tempo: Local<IconTempo>,
    view: Res<State<MapView>>,
    camera: Query<&Transform, (With<Camera3d>, Without<TradeShip>)>,
    mut ships: Query<(&TradeShip, &mut Transform, &mut Visibility)>,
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
    if *view != MapView::Globe {
        if view.is_changed() {
            for (.., mut visibility) in &mut ships {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
        return;
    }
    let scale = globe_scale(&camera, map_size::TRADE_SHIP);
    let eye = camera.iter().next().map(|t| t.translation);
    for (ship, mut transform, mut visibility) in &mut ships {
        let raw_t = (now * ship.speed + ship.phase).fract();
        // Keep ships strictly offshore in open sea (never beaching onto coastal capitals).
        let t = 0.07 + raw_t * 0.86;
        let (pos, ahead, up) = pose_on_path(&ship.path, ship.reversed, t * ship.path.total_angle());
        // Nothing to draw or to turn on the far side.
        if eye.is_some_and(|eye| behind_globe(pos, eye)) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Visible);
        transform.translation = pos;
        if ahead.length_squared() > 1e-8 {
            transform.look_to(ahead, up);
        }
        // look_to preserves scale; assign explicitly anyway.
        transform.scale = Vec3::splat(scale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sea::sea_path;

    fn lat_lon_dir(lat: f32, lon: f32) -> Vec3 {
        crate::countries::lat_lon_to_vec3(lat, lon, 1.0)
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
