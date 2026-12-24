use std::f32::consts::PI;

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

use crate::{
    countries::{lat_lon_to_vec3, GlobeSurface, Nation},
    economy::{player_iso, NationEconomy},
    game::PlayPhase,
    globe::GLOBE_RADIUS,
    war::ActiveWars,
};

pub struct RoutesPlugin;

impl Plugin for RoutesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RouteSync>()
            .add_systems(Update, (sync_routes, move_route_markers).chain());
    }
}

/// Route colours from `HOI4_MAP_COLORS` (`src/data/hoi4Palette.ts:192-194`).
const TRADE_ROUTE_HEX: u32 = 0x7aa0b8;
const ENERGY_ROUTE_HEX: u32 = 0xc49b56;
const WAR_ROUTE_HEX: u32 = 0xb84b4b;

/// Arc endpoints sit at this radius, just under the trade ships
/// (`ships.rs` sails at `GLOBE_RADIUS + 0.035` and up).
const ROUTE_SURFACE_RADIUS: f32 = GLOBE_RADIUS + 0.015;
const LINE_ALPHA: f32 = 0.55;
/// Web samples each curve with `getPoints(36)` (`Globe3D.tsx:1656`).
const ARC_SEGMENTS: usize = 36;
const MARKER_RADIUS: f32 = 0.012;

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

    /// Altitude bonus over the chord lift, as on the web:
    /// trade `0` (`Globe3D.tsx:1655`), energy `0.06` (`:1685`), war `0.1` (`:1736`).
    fn altitude_bonus(self) -> f32 {
        match self {
            Self::Trade => 0.0,
            Self::Energy => 0.06,
            Self::War => 0.1,
        }
    }

    /// Travelling-dot speeds in laps per second, as on the web
    /// (`Globe3D.tsx:1665`, `:1695`, `:1746`); `u = (time * speed + offset) % 1`
    /// (`:1428`).
    fn speed(self, index: usize) -> f32 {
        match self {
            Self::Trade => 0.18 + (index % 3) as f32 * 0.03,
            Self::Energy => 0.28 + (index % 3) as f32 * 0.05,
            Self::War => 0.42,
        }
    }

    fn phase(self, index: usize) -> f32 {
        match self {
            Self::Trade => (index as f32 * 0.27) % 1.0,
            Self::Energy => (index as f32 * 0.31 + 0.5) % 1.0,
            Self::War => (index as f32 * 0.37) % 1.0,
        }
    }
}

/// Point on the great-circle arc from `from` to `to` at `t` in `0..=1`.
///
/// `from`/`to` are directions (any non-zero scale is normalised away), so
/// `arc_point(from, .., 0.0)` is `from` normalised times `surface_radius`
/// and likewise at `t = 1.0` with `to`.
///
/// Mirrors the web `buildArcCurve` (`src/components/Globe3D.tsx:696-717`):
/// the chord between the endpoints placed at `surface_radius` sets the apex
/// lift `min(1.15, 0.14 + chord * 0.26) + altitude_bonus` (`:706`, `:713`),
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
    let lift = (0.14 + chord * 0.26).min(1.15) + altitude_bonus;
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

/// Sync key plus shared assets: the six per-kind materials and the marker
/// mesh are created once and reused by every route, never per frame.
#[derive(Resource, Default)]
pub(crate) struct RouteSync {
    key: String,
    line_materials: [Option<Handle<StandardMaterial>>; 3],
    marker_materials: [Option<Handle<StandardMaterial>>; 3],
    marker_mesh: Option<Handle<Mesh>>,
}

/// On both the arc-line entity and its travelling marker, so a key change
/// (or leaving `Running`) despawns the whole route with one query.
#[derive(Component)]
pub(crate) struct RouteVisual;

#[derive(Component)]
pub(crate) struct RouteArc;

#[derive(Component)]
pub(crate) struct RouteMarker {
    from: Vec3,
    to: Vec3,
    surface_radius: f32,
    altitude_bonus: f32,
    phase: f32,
    speed: f32,
}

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

fn marker_material(
    kind: RouteKind,
    sync: &mut RouteSync,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let slot = &mut sync.marker_materials[kind.index()];
    if slot.is_none() {
        *slot = Some(materials.add(StandardMaterial {
            base_color: hex_color(kind.hex()),
            unlit: true,
            ..default()
        }));
    }
    slot.clone().expect("marker material just inserted")
}

/// Sampled arc as a `LineStrip` ribbon of points in world space (identity
/// transform on the entity). `PrimitiveTopology::LineStrip` exists in
/// Bevy 0.20.1 (`bevy_mesh`), so no triangle strip is needed.
fn arc_line_mesh(from: Vec3, to: Vec3, surface_radius: f32, altitude_bonus: f32) -> Mesh {
    let mut positions = Vec::with_capacity(ARC_SEGMENTS + 1);
    let mut normals = Vec::with_capacity(ARC_SEGMENTS + 1);
    for step in 0..=ARC_SEGMENTS {
        let t = step as f32 / ARC_SEGMENTS as f32;
        let point = arc_point(from, to, t, surface_radius, altitude_bonus);
        positions.push(point.to_array());
        normals.push(point.normalize_or_zero().to_array());
    }
    Mesh::new(PrimitiveTopology::LineStrip, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

// Bevy system: the 8 parameters are ECS-injected, not a callable API.
#[allow(clippy::too_many_arguments)]
fn sync_routes(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    wars: Res<ActiveWars>,
    mut sync: ResMut<RouteSync>,
    nations: Query<(&Nation, &NationEconomy)>,
    visuals: Query<Entity, With<RouteVisual>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if *phase != PlayPhase::Running {
        if !sync.key.is_empty() {
            for entity in &visuals {
                commands.entity(entity).despawn();
            }
            sync.key.clear();
        }
        return;
    }

    let player_iso = player_iso();
    let Some(player) = nations
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso)
        .map(|(_, economy)| economy)
    else {
        return;
    };
    let from_player = lat_lon_dir(player.lat as f32, player.lon as f32);
    let trade_partners = player.partner_isos().to_vec();
    let energy_partners = player.energy_partner_isos().to_vec();

    let war_key = wars
        .fronts
        .iter()
        .map(|front| format!("{}>{}", front.attacker, front.defender))
        .collect::<Vec<_>>()
        .join(",");
    let key = format!(
        "T:{}|E:{}|W:{}",
        trade_partners.join(","),
        energy_partners.join(","),
        war_key
    );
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

    let marker_mesh = {
        let slot = &mut sync.marker_mesh;
        if slot.is_none() {
            *slot = Some(meshes.add(Sphere::new(MARKER_RADIUS).mesh().uv(8, 8)));
        }
        slot.clone().expect("marker mesh just inserted")
    };
    let mut shared: Vec<(
        RouteKind,
        Handle<StandardMaterial>,
        Handle<StandardMaterial>,
    )> = Vec::with_capacity(RouteKind::ALL.len());
    for kind in RouteKind::ALL {
        let line = line_material(kind, &mut sync, &mut materials);
        let marker = marker_material(kind, &mut sync, &mut materials);
        shared.push((kind, line, marker));
    }

    for (kind, from, to, index) in routes {
        let bonus = kind.altitude_bonus();
        let (line_paint, marker_paint) = shared
            .iter()
            .find(|(shared_kind, _, _)| *shared_kind == kind)
            .map(|(_, line, marker)| (line.clone(), marker.clone()))
            .expect("shared materials for every kind");
        commands.spawn((
            Name::new(format!("Route {} {}", kind.label(), index)),
            RouteVisual,
            RouteArc,
            GlobeSurface,
            Mesh3d(meshes.add(arc_line_mesh(from, to, ROUTE_SURFACE_RADIUS, bonus))),
            MeshMaterial3d(line_paint),
            Transform::default(),
        ));
        let marker = RouteMarker {
            from,
            to,
            surface_radius: ROUTE_SURFACE_RADIUS,
            altitude_bonus: bonus,
            phase: kind.phase(index),
            speed: kind.speed(index),
        };
        let start = arc_point(from, to, marker.phase, ROUTE_SURFACE_RADIUS, bonus);
        commands.spawn((
            Name::new(format!("RouteMarker {} {}", kind.label(), index)),
            RouteVisual,
            marker,
            GlobeSurface,
            Mesh3d(marker_mesh.clone()),
            MeshMaterial3d(marker_paint),
            Transform::from_translation(start),
        ));
    }
}

fn move_route_markers(time: Res<Time>, mut markers: Query<(&RouteMarker, &mut Transform)>) {
    for (marker, mut transform) in &mut markers {
        let t = (time.elapsed_secs() * marker.speed + marker.phase).fract();
        transform.translation = arc_point(
            marker.from,
            marker.to,
            t,
            marker.surface_radius,
            marker.altitude_bonus,
        );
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
    fn arc_point_lift_grows_with_distance() {
        let short_mid = arc_point(Vec3::X, dir(0.0, 9.0), 0.5, GLOBE_RADIUS, 0.0);
        let long_mid = arc_point(Vec3::X, dir(0.0, 90.0), 0.5, GLOBE_RADIUS, 0.0);
        assert!(long_mid.length() > short_mid.length());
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
