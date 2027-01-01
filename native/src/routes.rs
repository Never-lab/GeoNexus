use std::f32::consts::PI;
use std::hash::{DefaultHasher, Hash, Hasher};

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

use crate::{
    countries::{lat_lon_to_vec3, GlobeSurface, Nation},
    economy::NationEconomy,
    game::{despawn_all, GameSet, PlayPhase},
    globe::GLOBE_RADIUS,
    sea::{sea_path, SeaPath},
    war::ActiveWars,
};

pub struct RoutesPlugin;

impl Plugin for RoutesPlugin {
    fn build(&self, app: &mut App) {
        // Lines only: motion on a route is carried by the trade ships and
        // planes themselves (ships.rs/planes.rs, on simulation time).
        // The old travelling sphere markers (blue/gold/red dots) duplicated
        // them and read as unexplained blobs on the map.
        app.init_resource::<RouteSync>()
            .add_systems(
                Update,
                sync_routes
                    .in_set(GameSet::SyncWorld)
                    .run_if(in_state(PlayPhase::Running)),
            )
            .add_systems(
                OnExit(PlayPhase::Running),
                (despawn_all::<With<RouteVisual>>, clear_route_key),
            );
    }
}

/// Route colours from the original web map palette.
const TRADE_ROUTE_HEX: u32 = 0x7aa0b8;
const ENERGY_ROUTE_HEX: u32 = 0xc49b56;
const WAR_ROUTE_HEX: u32 = 0xb84b4b;

/// Arc endpoints sit at this radius, just under the trade ships
/// (`ships.rs` sails at `GLOBE_RADIUS + 0.035` and up).
const ROUTE_SURFACE_RADIUS: f32 = GLOBE_RADIUS + 0.015;
const LINE_ALPHA: f32 = 0.55;
/// Web samples each curve with `getPoints(36)` (`Globe3D.tsx:1656`).
const ARC_SEGMENTS: usize = 36;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RouteKind {
    Trade,
    Energy,
    War,
}

impl RouteKind {
    const ALL: [Self; 3] = [Self::Trade, Self::Energy, Self::War];

    fn index(self) -> usize {
        match self {
            Self::Trade => 0,
            Self::Energy => 1,
            Self::War => 2,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Trade => "Trade",
            Self::Energy => "Energy",
            Self::War => "War",
        }
    }

    fn hex(self) -> u32 {
        match self {
            Self::Trade => TRADE_ROUTE_HEX,
            Self::Energy => ENERGY_ROUTE_HEX,
            Self::War => WAR_ROUTE_HEX,
        }
    }

    /// Altitude bonus over the chord lift: keeps the three kinds apart where they
    /// overlap, and inside the atmosphere (#182).
    fn altitude_bonus(self) -> f32 {
        match self {
            Self::Trade => 0.0,
            Self::Energy => 0.01,
            Self::War => 0.02,
        }
    }
}

/// Height of a route over the ground at mid-way. The web let the longest ones rise
/// by more than half a globe radius, out into space (#182): here even they stay
/// inside the atmosphere, bonus included.
pub(crate) fn arc_lift(chord: f32) -> f32 {
    (0.03 + chord * 0.03).min(0.10)
}

/// Point on the great-circle arc from `from` to `to` at `t` in `0..=1`.
///
/// `from`/`to` are directions (any non-zero scale is normalised away), so
/// `arc_point(from, .., 0.0)` is `from` normalised times `surface_radius`
/// and likewise at `t = 1.0` with `to`.
///
/// Mirrors the web `buildArcCurve` (`src/components/Globe3D.tsx:696-717`):
/// the chord between the endpoints placed at `surface_radius` sets the apex
/// lift, here [`arc_lift`] plus `altitude_bonus` instead of the web formula,
/// and exact antipodes fall back to lifting over `+Y`
/// (`:709-712`). The native evaluation takes the normalised slerp direction
/// and scales the radius by `sin(t * PI) * lift` instead of evaluating the
/// web quadratic Bezier, so the apex reaches `surface_radius + lift`.
pub(crate) fn arc_point(
    from: Vec3,
    to: Vec3,
    t: f32,
    surface_radius: f32,
    altitude_bonus: f32,
) -> Vec3 {
    let t = t.clamp(0.0, 1.0);
    let from_dir = unit_or_y(from);
    let to_dir = unit_or_y(to);
    let chord = (from_dir * surface_radius - to_dir * surface_radius).length();
    let lift = arc_lift(chord) + altitude_bonus;
    let radius = surface_radius + (t * PI).sin() * lift;
    arc_dir(from_dir, to_dir, t) * radius
}

fn unit_or_y(direction: Vec3) -> Vec3 {
    if direction.length_squared() > 1e-8 {
        direction.normalize()
    } else {
        Vec3::Y
    }
}

fn arc_dir(from: Vec3, to: Vec3, t: f32) -> Vec3 {
    if t <= 0.0 {
        return from;
    }
    if t >= 1.0 {
        return to;
    }
    // Antipodal fallback, as the web (`Globe3D.tsx:709-712`): route the arc
    // through +Y. +X stands in only when an endpoint already is a pole.
    if from.dot(to) < -0.9999 {
        let mid = if from.dot(Vec3::Y).abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::X
        };
        let half = if t < 0.5 {
            from.slerp(mid, t * 2.0)
        } else {
            mid.slerp(to, (t - 0.5) * 2.0)
        };
        if half.length_squared() > 1e-8 && half.is_finite() {
            return half.normalize();
        }
        return mid;
    }
    let dir = from.slerp(to, t);
    if dir.length_squared() > 1e-8 && dir.is_finite() {
        dir.normalize()
    } else {
        from.lerp(to, t).normalize_or_zero()
    }
}

fn hex_color(hex: u32) -> Color {
    Color::srgb(
        ((hex >> 16) & 0xff) as f32 / 255.0,
        ((hex >> 8) & 0xff) as f32 / 255.0,
        (hex & 0xff) as f32 / 255.0,
    )
}

fn lat_lon_dir(lat: f32, lon: f32) -> Vec3 {
    lat_lon_to_vec3(lat, lon, 1.0)
}

/// Sync key plus shared assets: the three per-kind line materials are
/// created once and reused by every route, never per frame.
#[derive(Resource, Default)]
pub(crate) struct RouteSync {
    key: Option<u64>,
    line_materials: [Option<Handle<StandardMaterial>>; 3],
}

/// On the arc-line entity, so a key change (or leaving `Running`)
/// despawns the whole route with one query.
#[derive(Component)]
pub(crate) struct RouteVisual;

#[derive(Component)]
pub(crate) struct RouteArc;

fn line_material(
    kind: RouteKind,
    sync: &mut RouteSync,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let slot = &mut sync.line_materials[kind.index()];
    if slot.is_none() {
        *slot = Some(materials.add(StandardMaterial {
            base_color: hex_color(kind.hex()).with_alpha(LINE_ALPHA),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }));
    }
    slot.clone().expect("line material just inserted")
}

/// Sea line: the ocean waypoints resampled along their great-circle
/// segments so the line hugs the sphere, led in from the origin capital
/// and back out to the destination capital (the short overland legs to
/// the coast are the conventional map endpoint, the sailing itself is
/// all ocean — same path the trade ships use).
fn sea_line_points(from: Vec3, to: Vec3, path: &SeaPath, surface_radius: f32) -> Vec<Vec3> {
    const STEP: f32 = 0.02; // radians along-track between samples
    let mut points = vec![from.normalize_or_zero() * surface_radius];
    let pts = path.points();
    for pair in pts.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let steps = ((a.angle_between(b) / STEP).ceil() as usize).max(1);
        for i in 1..=steps {
            let dir = a.slerp(b, i as f32 / steps as f32).normalize_or_zero();
            points.push(dir * surface_radius);
        }
    }
    if pts.len() == 1 {
        points.push(pts[0] * surface_radius);
    }
    points.push(to.normalize_or_zero() * surface_radius);
    points
}

/// Sampled arc as a `LineStrip` ribbon of points in world space (identity
/// transform on the entity). `PrimitiveTopology::LineStrip` exists in
/// Bevy 0.20.1 (`bevy_mesh`), so no triangle strip is needed. With a sea
/// path the samples follow the ocean waypoints at surface radius instead
/// of the lifted great-circle arc.
fn arc_line_mesh(
    from: Vec3,
    to: Vec3,
    surface_radius: f32,
    altitude_bonus: f32,
    sea: Option<&SeaPath>,
) -> Mesh {
    let sampled: Vec<Vec3> = match sea {
        Some(path) => sea_line_points(from, to, path, surface_radius),
        None => (0..=ARC_SEGMENTS)
            .map(|step| {
                let t = step as f32 / ARC_SEGMENTS as f32;
                arc_point(from, to, t, surface_radius, altitude_bonus)
            })
            .collect(),
    };
    let positions: Vec<[f32; 3]> = sampled.iter().map(|p| p.to_array()).collect();
    let normals: Vec<[f32; 3]> = sampled
        .iter()
        .map(|p| p.normalize_or_zero().to_array())
        .collect();
    Mesh::new(PrimitiveTopology::LineStrip, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

/// The line materials are kept: they do not depend on the game.
fn clear_route_key(mut sync: ResMut<RouteSync>) {
    sync.key = None;
}

// Bevy system: the 8 parameters are ECS-injected, not a callable API.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_routes(
    mut commands: Commands,
    wars: Res<ActiveWars>,
    mut sync: ResMut<RouteSync>,
    nations: Query<(&Nation, &NationEconomy)>,
    visuals: Query<Entity, With<RouteVisual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player_iso = player.iso();
    let Some(player) = nations
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso)
        .map(|(_, economy)| economy)
    else {
        return;
    };
    let from_player = lat_lon_dir(player.lat as f32, player.lon as f32);
    let trade_partners = player.partner_isos();
    let energy_partners = player.energy_partner_isos();

    let mut hasher = DefaultHasher::new();
    (player_iso, trade_partners, energy_partners).hash(&mut hasher);
    for front in &wars.fronts {
        (&front.attacker, &front.defender).hash(&mut hasher);
    }
    let key = Some(hasher.finish());
    if key == sync.key {
        return;
    }
    for entity in &visuals {
        commands.entity(entity).despawn();
    }
    sync.key = key;

    let dir_of = |iso: &str| {
        nations
            .iter()
            .find(|(nation, _)| nation.iso_num == iso)
            .map(|(_, economy)| lat_lon_dir(economy.lat as f32, economy.lon as f32))
    };

    let mut routes: Vec<(RouteKind, Vec3, Vec3, usize)> = Vec::new();
    for (index, partner_iso) in trade_partners.iter().enumerate() {
        if partner_iso.as_str() != player_iso {
            if let Some(to) = dir_of(partner_iso) {
                routes.push((RouteKind::Trade, from_player, to, index));
            }
        }
    }
    for (index, partner_iso) in energy_partners.iter().enumerate() {
        if partner_iso.as_str() != player_iso {
            if let Some(to) = dir_of(partner_iso) {
                routes.push((RouteKind::Energy, from_player, to, index));
            }
        }
    }
    for (index, front) in wars.fronts.iter().enumerate() {
        if front.attacker == front.defender {
            continue;
        }
        if let (Some(from), Some(to)) = (dir_of(&front.attacker), dir_of(&front.defender)) {
            routes.push((RouteKind::War, from, to, index));
        }
    }

    let mut shared: Vec<(RouteKind, Handle<StandardMaterial>)> =
        Vec::with_capacity(RouteKind::ALL.len());
    for kind in RouteKind::ALL {
        let line = line_material(kind, &mut sync, &mut materials);
        shared.push((kind, line));
    }

    for (kind, from, to, index) in routes {
        // Trade sails: reuse the ships' ocean path when one exists.
        // Energy/war (and trade to landlocked partners) keep the air arc.
        let sea = (kind == RouteKind::Trade)
            .then(|| sea_path(from, to))
            .flatten();
        let bonus = kind.altitude_bonus();
        let line_paint = shared
            .iter()
            .find(|(shared_kind, _)| *shared_kind == kind)
            .map(|(_, line)| line.clone())
            .expect("shared materials for every kind");
        commands.spawn((
            Name::new(format!("Route {} {}", kind.label(), index)),
            RouteVisual,
            RouteArc,
            GlobeSurface,
            Mesh3d(meshes.add(arc_line_mesh(
                from,
                to,
                ROUTE_SURFACE_RADIUS,
                bonus,
                sea.as_deref(),
            ))),
            MeshMaterial3d(line_paint),
            Transform::default(),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(lat: f32, lon: f32) -> Vec3 {
        lat_lon_dir(lat, lon)
    }

    #[test]
    fn arc_point_endpoints_are_on_the_surface() {
        let from = Vec3::X;
        let to = Vec3::Z;
        let start = arc_point(from, to, 0.0, GLOBE_RADIUS, 0.0);
        let end = arc_point(from, to, 1.0, GLOBE_RADIUS, 0.0);
        assert!((start - from * GLOBE_RADIUS).length() < 1e-5);
        assert!((end - to * GLOBE_RADIUS).length() < 1e-4);
    }

    #[test]
    fn arc_point_midpoint_lifts_above_the_surface() {
        let mid = arc_point(dir(41.9, 12.5), dir(52.5, 13.4), 0.5, GLOBE_RADIUS, 0.0);
        assert!(mid.length() > GLOBE_RADIUS);
    }

    #[test]
    fn routes_and_planes_never_leave_the_atmosphere() {
        let ceiling = crate::globe::ATMOSPHERE_RADIUS;
        for lon in (5..=180).step_by(5) {
            let to = dir(-20.0, lon as f32);
            for step in 0..=20 {
                let t = step as f32 / 20.0;
                for kind in [RouteKind::Trade, RouteKind::Energy, RouteKind::War] {
                    let p = arc_point(Vec3::X, to, t, GLOBE_RADIUS, kind.altitude_bonus());
                    assert!(p.length() < ceiling, "{kind:?} {lon}");
                }
                let plane = crate::planes::plane_pose(Vec3::X, to, t, GLOBE_RADIUS);
                assert!(plane.length() < ceiling, "{lon}");
            }
        }
    }

    #[test]
    fn arc_point_lift_grows_with_distance() {
        let short_mid = arc_point(Vec3::X, dir(0.0, 9.0), 0.5, GLOBE_RADIUS, 0.0);
        let long_mid = arc_point(Vec3::X, dir(0.0, 90.0), 0.5, GLOBE_RADIUS, 0.0);
        assert!(long_mid.length() > short_mid.length());
    }

    #[test]
    fn sea_line_sails_ocean_between_the_capital_legs() {
        // Italy -> Germany: the middle of the line must be ocean (the old
        // great-circle arc cut across France); only the short first/last
        // legs from each capital to its coast may be over land.
        let from = dir(41.9, 12.5);
        let to = dir(52.5, 13.4);
        let path = sea_path(from, to).expect("sea path");
        let points = sea_line_points(from, to, &path, GLOBE_RADIUS);
        assert!(points.len() > 10);
        assert!((points[0] - from * GLOBE_RADIUS).length() < 1e-4);
        assert!((points[points.len() - 1] - to * GLOBE_RADIUS).length() < 1e-4);
        for (i, point) in points[1..points.len() - 1].iter().enumerate() {
            assert!(
                !crate::sea::is_land_dir(*point),
                "sea line over land at idx={} {:?} latlon={:?}",
                i + 1,
                point,
                crate::sea::dir_to_latlon(*point)
            );
        }
        // The great-circle trade arc, by contrast, lifts over land —
        // asserting the contrast is the point of the fix.
        let arc_mid = arc_point(from, to, 0.5, GLOBE_RADIUS, 0.0);
        assert!(
            crate::sea::is_land_dir(arc_mid),
            "arc mid should be over land"
        );
    }

    #[test]
    fn arc_point_antipodes_stay_finite_over_the_north_pole() {
        for t in [0.25, 0.5, 0.75] {
            let point = arc_point(Vec3::X, -Vec3::X, t, GLOBE_RADIUS, 0.0);
            assert!(point.is_finite());
            assert!(point.length() > GLOBE_RADIUS);
        }
        let apex = arc_point(Vec3::X, -Vec3::X, 0.5, GLOBE_RADIUS, 0.0);
        assert!(apex.y > GLOBE_RADIUS);
        assert!(apex.x.abs() < 1e-5 && apex.z.abs() < 1e-5);
    }
}
