use std::f32::consts::PI;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

use crate::{
    countries::{lat_lon_to_vec3, GlobeSurface, Nation},
    economy::{Hub, HubKind, NationEconomy},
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

/// Airlines between world cities, flown whatever country is played.
pub(crate) const AIR_CORRIDORS: [((f32, f32), (f32, f32)); 30] = [
    ((51.5, -0.1), (40.7, -74.0)),    // London - New York
    ((48.9, 2.3), (25.2, 55.3)),      // Paris - Dubai
    ((50.1, 8.7), (1.3, 103.8)),      // Frankfurt - Singapore
    ((41.9, 12.5), (35.7, 139.7)),    // Rome - Tokyo
    ((40.4, -3.7), (-23.5, -46.6)),   // Madrid - Sao Paulo
    ((40.7, -74.0), (34.0, -118.2)),  // New York - Los Angeles
    ((34.0, -118.2), (19.4, -99.1)),  // Los Angeles - Mexico City
    ((25.2, 55.3), (19.1, 72.9)),     // Dubai - Mumbai
    ((19.1, 72.9), (1.3, 103.8)),     // Mumbai - Singapore
    ((1.3, 103.8), (-33.9, 151.2)),   // Singapore - Sydney
    ((35.7, 139.7), (31.2, 121.5)),   // Tokyo - Shanghai
    ((41.0, 29.0), (-26.2, 28.0)),    // Istanbul - Johannesburg
    ((48.9, 2.3), (30.0, 31.2)),      // Paris - Cairo
    ((41.9, 12.5), (40.7, -74.0)),    // Rome - New York
    ((52.5, 13.4), (59.3, 18.1)),     // Berlin - Stockholm
    ((-34.6, -58.4), (-12.0, -77.0)), // Buenos Aires - Lima
    ((45.5, 9.2), (51.5, -0.1)),      // Milan - London
    ((41.9, 12.5), (40.4, -3.7)),     // Rome - Madrid
    ((48.2, 16.4), (37.9, 23.7)),     // Vienna - Athens
    ((52.4, 4.9), (41.0, 29.0)),      // Amsterdam - Istanbul
    ((43.7, -79.4), (48.9, 2.3)),     // Toronto - Paris
    ((25.8, -80.2), (-23.5, -46.6)),  // Miami - Sao Paulo
    ((41.9, -87.6), (50.1, 8.7)),     // Chicago - Frankfurt
    ((37.6, 127.0), (13.7, 100.5)),   // Seoul - Bangkok
    ((22.3, 114.2), (-33.9, 151.2)),  // Hong Kong - Sydney
    ((24.7, 46.7), (51.5, -0.1)),     // Riyadh - London
    ((6.5, 3.4), (48.9, 2.3)),        // Lagos - Paris
    ((-1.3, 36.8), (25.2, 55.3)),     // Nairobi - Dubai
    ((38.7, -9.1), (-22.9, -43.2)),   // Lisbon - Rio de Janeiro
    ((55.7, 12.6), (41.9, 12.5)),     // Copenhagen - Rome
];

/// Partners with a route of their own from the capital.
const MAX_PARTNER_ROUTES: usize = 12;
/// Shortest flights, in degrees: from the capital and from a built airport.
const SHORTEST_FLIGHT: f32 = 8.0;
const SHORTEST_HUB_FLIGHT: f32 = 2.0;

/// One route of the player. Map and globe draw this same list (#246).
pub(crate) struct TradeRoute<'a> {
    pub partner_iso: &'a str,
    /// The port or airport it leaves from, or the capital.
    pub hub: Option<&'a Hub>,
    /// Unit directions of both ends.
    pub from: Vec3,
    pub to: Vec3,
    /// Lane of the cargo ship.
    pub sea: Option<Arc<SeaPath>>,
    pub flies: bool,
}

/// Changes with the answer of [`trade_routes`].
pub(crate) fn trade_key(player_iso: &str, player: &NationEconomy) -> u64 {
    crate::world3d::fingerprint(&(player_iso, player.partner_isos(), player.hubs_key()))
}

/// Routes of the player: the capital trades with its partners, each open port
/// or airport adds one.
pub(crate) fn trade_routes<'a>(
    player: &'a NationEconomy,
    position: impl Fn(&str) -> Option<(f64, f64)>,
) -> Vec<TradeRoute<'a>> {
    let capital = lat_lon_dir(player.lat as f32, player.lon as f32);
    let hubs = player.hubs.iter().filter(|hub| player.hub_is_open(hub));
    let ends = player
        .partner_isos()
        .iter()
        .take(MAX_PARTNER_ROUTES)
        .map(|iso| (iso, None))
        .chain(hubs.filter_map(|hub| Some((hub.partner_iso.as_ref()?, Some(hub)))));
    let mut used_bearings: Vec<f32> = Vec::new();
    let mut routes = Vec::new();
    for (iso, hub) in ends {
        let Some((lat, lon)) = position(iso) else {
            continue;
        };
        let from = hub.map_or(capital, |hub| lat_lon_dir(hub.lat, hub.lon));
        let to = lat_lon_dir(lat as f32, lon as f32);
        let (sails, shortest) = match hub.map(|hub| hub.kind) {
            None => (true, Some(SHORTEST_FLIGHT)),
            Some(HubKind::Port) => (true, None),
            Some(HubKind::Airport) => (false, Some(SHORTEST_HUB_FLIGHT)),
        };
        // One ship from the capital per ~22° of exit, or they would queue
        // bumper to bumper on the same lane.
        let bearing = ((lat - player.lat).atan2(lon - player.lon)) as f32;
        let crowded = hub.is_none()
            && used_bearings.iter().any(|b| {
                let diff = (bearing - b + PI).rem_euclid(std::f32::consts::TAU) - PI;
                diff.abs() < 0.38
            });
        let sea = (sails && !crowded)
            .then(|| sea_path(from, to))
            .flatten()
            .filter(|path| path.points().len() > 1);
        if sea.is_some() && hub.is_none() {
            used_bearings.push(bearing);
        }
        routes.push(TradeRoute {
            partner_iso: iso,
            hub,
            from,
            to,
            sea,
            flies: shortest.is_some_and(|least| from.angle_between(to).to_degrees() > least),
        });
    }
    routes
}

/// Ground track of a flight: the great circle the globe shows.
pub(crate) fn air_track(from: Vec3, to: Vec3) -> Vec<Vec3> {
    const STEP: f32 = 0.05;
    let steps = (from.angle_between(to) / STEP).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|i| crate::planes::plane_pose(from, to, i as f32 / steps as f32, 1.0).normalize())
        .collect()
}

/// A track on the map plane. Past the date line `x` keeps growing, so that
/// distances stay right: [`wrap_seam`] brings each point back on the map.
pub(crate) fn flat_track(track: &[Vec3]) -> Vec<Vec2> {
    let mut points: Vec<Vec2> = Vec::with_capacity(track.len());
    for &dir in track {
        let Some((lat, lon)) = crate::sea::dir_to_latlon(dir) else {
            continue;
        };
        let mut point = crate::map::flat_project(f64::from(lon), f64::from(lat));
        if let Some(last) = points.last() {
            point.x += 360.0 * ((last.x - point.x) / 360.0).round();
        }
        points.push(point);
    }
    points
}

pub(crate) fn wrap_seam(point: Vec2) -> Vec2 {
    Vec2::new((point.x + 180.0).rem_euclid(360.0) - 180.0, point.y)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RouteKind {
    Trade,
    Energy,
    War,
}

/// Kind, ends, number among its kind and, for the ships, the lane.
type RouteLine = (RouteKind, Vec3, Vec3, usize, Option<Arc<SeaPath>>);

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

/// Sea line: the ocean waypoints resampled along their great-circle segments so
/// that the line hugs the sphere. It starts and ends at sea, like the lane on
/// the map and the ships that sail it.
fn sea_line_points(path: &SeaPath, surface_radius: f32) -> Vec<Vec3> {
    const STEP: f32 = 0.02; // radians along-track between samples
    let mut points = vec![path.point_at(0.0).0 * surface_radius];
    let pts = path.points();
    for pair in pts.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let steps = ((a.angle_between(b) / STEP).ceil() as usize).max(1);
        for i in 1..=steps {
            let dir = a.slerp(b, i as f32 / steps as f32).normalize_or_zero();
            points.push(dir * surface_radius);
        }
    }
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
        Some(path) => sea_line_points(path, surface_radius),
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
    let energy_partners = player.energy_partner_isos();

    let mut hasher = DefaultHasher::new();
    (trade_key(player_iso, player), energy_partners).hash(&mut hasher);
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

    let position = |iso: &str| {
        nations
            .iter()
            .find(|(nation, _)| nation.iso_num == iso)
            .map(|(_, economy)| (economy.lat, economy.lon))
    };
    // Trade has a line only where ships sail, as on the map.
    let mut routes: Vec<RouteLine> = Vec::new();
    for (index, route) in trade_routes(player, position).into_iter().enumerate() {
        if route.sea.is_some() {
            routes.push((RouteKind::Trade, route.from, route.to, index, route.sea));
        }
    }
    for (index, partner_iso) in energy_partners.iter().enumerate() {
        if partner_iso.as_str() != player_iso {
            if let Some(to) = dir_of(partner_iso) {
                routes.push((RouteKind::Energy, from_player, to, index, None));
            }
        }
    }
    for (index, front) in wars.fronts.iter().enumerate() {
        if front.attacker == front.defender {
            continue;
        }
        if let (Some(from), Some(to)) = (dir_of(&front.attacker), dir_of(&front.defender)) {
            routes.push((RouteKind::War, from, to, index, None));
        }
    }

    let mut shared: Vec<(RouteKind, Handle<StandardMaterial>)> =
        Vec::with_capacity(RouteKind::ALL.len());
    for kind in RouteKind::ALL {
        let line = line_material(kind, &mut sync, &mut materials);
        shared.push((kind, line));
    }

    for (kind, from, to, index, sea) in routes {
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
    fn sea_line_never_touches_land() {
        // Italy -> Germany: the old great-circle arc cut across France.
        let from = dir(41.9, 12.5);
        let to = dir(52.5, 13.4);
        let path = sea_path(from, to).expect("sea path");
        let points = sea_line_points(&path, GLOBE_RADIUS);
        assert!(points.len() > 10);
        for (i, point) in points.iter().enumerate() {
            assert!(
                !crate::sea::is_land_dir(*point),
                "sea line over land at idx={} {:?} latlon={:?}",
                i,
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

    fn position(iso: &str) -> Option<(f64, f64)> {
        crate::economy::economy_for(iso).map(|nation| (nation.lat, nation.lon))
    }

    #[test]
    fn map_and_globe_share_the_ends_of_every_route() {
        for iso in ["380", "840", "392", "756"] {
            let player = crate::economy::economy_for(iso).expect(iso);
            let routes = trade_routes(&player, position);
            assert!(!routes.is_empty(), "{iso}");
            for route in &routes {
                let track = match &route.sea {
                    Some(path) => path.points().to_vec(),
                    None => air_track(route.from, route.to),
                };
                let flat = flat_track(&track);
                assert_eq!(flat.len(), track.len());
                for (dir, point) in track.iter().zip(&flat) {
                    let point = wrap_seam(*point);
                    let lat = crate::map::inverse_miller_y(f64::from(point.y)) as f32;
                    let back = lat_lon_dir(lat, point.x);
                    assert!(
                        back.distance(*dir) < 2e-3,
                        "{iso} {} {dir} {back} {point}",
                        route.partner_iso
                    );
                }
                assert!(
                    flat.windows(2).all(|w| (w[1].x - w[0].x).abs() < 180.0),
                    "{iso} jumps over the map to {}",
                    route.partner_iso
                );
            }
        }
    }

    #[test]
    fn hubs_add_their_own_route_from_their_site() {
        let mut italy = crate::economy::economy_for("380").expect("Italy");
        let before = trade_routes(&italy, position).len();
        let partner = italy.partner_isos()[0].clone();
        for (kind, lat, lon) in [
            (HubKind::Port, 41.05, 16.85),
            (HubKind::Airport, 44.6, 11.2),
        ] {
            italy.hubs.push(Hub {
                kind,
                lat,
                lon,
                build_days_left: 0,
                partner_iso: Some(partner.clone()),
            });
        }
        let routes = trade_routes(&italy, position);
        assert_eq!(routes.len(), before + 2);
        let (port, airport) = (&routes[before], &routes[before + 1]);
        assert!(port.from.distance(dir(41.05, 16.85)) < 1e-4);
        assert!(!port.flies && airport.sea.is_none());
    }
}
