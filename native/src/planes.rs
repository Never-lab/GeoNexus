use std::f32::consts::PI;

use bevy::prelude::*;

use crate::{
    countries::Nation,
    economy::NationEconomy,
    game::{
        despawn_all, reset_resource, sim_days, ClockSpeed, GameClock, GameSet, IconTempo, MapView,
        PlayPhase,
    },
    globe::GLOBE_RADIUS,
    routes::{trade_key, trade_routes, AIR_CORRIDORS},
    world3d::{
        behind_globe, globe_scale, globe_view_visible, map_size,
        models::{spawn_airliner_children, BlenderModelOverrides, World3dPalette},
    },
};

pub struct PlanesPlugin;

impl Plugin for PlanesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlaneRoutes>()
            .add_systems(
                Update,
                (
                    sync_trade_planes
                        .in_set(GameSet::SyncWorld)
                        .run_if(in_state(PlayPhase::Running)),
                    move_planes.in_set(GameSet::Animate),
                ),
            )
            .add_systems(
                OnExit(PlayPhase::Running),
                (
                    despawn_all::<With<TradePlane>>,
                    reset_resource::<PlaneRoutes>,
                ),
            );
    }
}

#[derive(Resource, Default)]
pub(crate) struct PlaneRoutes {
    key: Option<u64>,
}

#[derive(Component)]
pub(crate) struct TradePlane {
    /// Unit directions (see `lat_lon_dir`), not surface points.
    from: Vec3,
    to: Vec3,
    phase: f32,
    /// Laps per vehicle day (see `IconTempo` in game.rs).
    speed: f32,
}

// Bevy system: the parameters are ECS-injected, not a callable API.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_trade_planes(
    mut commands: Commands,
    mut routes: ResMut<PlaneRoutes>,
    nations: Query<(&Nation, &NationEconomy)>,
    planes: Query<Entity, With<TradePlane>>,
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
    for entity in &planes {
        commands.entity(entity).despawn();
    }
    routes.key = key;

    let position = |iso: &str| {
        nations
            .iter()
            .find(|(nation, _)| nation.iso_num == iso)
            .map(|(_, economy)| (economy.lat, economy.lon))
    };
    let partners = trade_routes(player, position)
        .into_iter()
        .filter(|route| route.flies)
        .map(|route| (route.partner_iso.to_owned(), route.from, route.to));
    let airlines = AIR_CORRIDORS.iter().enumerate().map(|(index, (a, b))| {
        let (from, to) = (lat_lon_dir(a.0, a.1), lat_lon_dir(b.0, b.1));
        (format!("airline {index}"), from, to)
    });
    for (index, (name, from, to)) in partners.chain(airlines).enumerate() {
        // ~0.5 rad per vehicle day along the arc, on the same capped icon clock
        // as the ships (see `IconTempo` in game.rs).
        let speed = (0.5 + (index % 3) as f32 * 0.08) / from.angle_between(to).max(0.01);
        commands
            .spawn((
                Name::new(format!("Trade plane {name}")),
                TradePlane {
                    from,
                    to,
                    phase: (index as f32 * 0.19) % 1.0,
                    speed,
                },
                globe_view_visible(**view),
                // Posed and scaled by `move_planes`.
                Transform::from_scale(Vec3::ZERO),
            ))
            .with_children(|parent| spawn_airliner_children(parent, &palette, &overrides));
    }
}

fn move_planes(
    clock: Res<GameClock>,
    time_speed: Res<ClockSpeed>,
    settings: Option<Res<crate::settings::GameSettings>>,
    mut tempo: Local<IconTempo>,
    view: Res<State<MapView>>,
    camera: Query<&Transform, (With<Camera3d>, Without<TradePlane>)>,
    mut planes: Query<(&TradePlane, &mut Transform, &mut Visibility)>,
) {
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
            for (.., mut visibility) in &mut planes {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
        return;
    }
    let scale = globe_scale(&camera, map_size::AIRLINER);
    let eye = camera.iter().next().map(|t| t.translation);
    for (plane, mut transform, mut visibility) in &mut planes {
        let t = (now * plane.speed + plane.phase).fract();
        let pos = plane_pose(plane.from, plane.to, t, GLOBE_RADIUS);
        // Nothing to draw or to turn on the far side.
        if eye.is_some_and(|eye| behind_globe(pos, eye)) {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        }
        visibility.set_if_neq(Visibility::Visible);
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
/// peak is `routes::arc_lift` (no extra altitude bonus), so the mid-arc
/// height is `radius + lift` and grows with the chord.
/// `from`/`to` are unit directions; `t` in `0..=1` is clamped.
pub(crate) fn plane_pose(from: Vec3, to: Vec3, t: f32, radius: f32) -> Vec3 {
    let t = t.clamp(0.0, 1.0);
    let from_dir = from.normalize_or_zero();
    let to_dir = to.normalize_or_zero();
    if from_dir == Vec3::ZERO || to_dir == Vec3::ZERO {
        return Vec3::Y * radius;
    }
    let chord = from_dir.distance(to_dir) * radius;
    let lift = crate::routes::arc_lift(chord);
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
}
