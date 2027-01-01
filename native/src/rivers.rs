//! Rivers and lakes (#244): the embedded Natural Earth lines, the search for the
//! nearest river used to site hydro plants, and the water drawn on map and globe.
//!
//! Meshes are built once at startup, split by importance and by area: zooming
//! only shows or hides them and the camera skips what is out of view.

use std::collections::{BTreeMap, HashMap};
use std::sync::OnceLock;

use bevy::{asset::RenderAssetUsages, mesh::Indices, mesh::PrimitiveTopology, prelude::*};
use geo::{Coord, LineString, Polygon};

use crate::{
    camera::{globe_visible_height, MapCamera, OrbitCamera},
    countries::lat_lon_to_vec3,
    game::{GameSet, MapView, PlayPhase},
    globe::GLOBE_RADIUS,
    map::{flat_project, MapTerrainPbrAssets},
    terrain::{flat_terrain_z_xy, InlandMask},
    ui::PlantPlacementState,
};

/// Written by `tools/build_rivers.py`, which documents the format.
static DATA: &[u8] = include_bytes!("../assets/rivers_lakes.bin");

/// A hydro plant must stand this close to a river; it is moved onto it.
pub(crate) const HYDRO_RANGE_KM: f32 = 25.0;
/// How far the automatic choice looks for a river, from the capital.
pub(crate) const HYDRO_SEARCH_KM: f32 = 3000.0;
const KM_PER_DEG: f32 = 111.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    River,
    /// Drawn like a river, but no dam: river mouths, lakes, seasonal rivers.
    NoDam,
    Lake,
    /// Hole of the lake before it.
    Island,
}

struct Line {
    kind: Kind,
    /// Natural Earth importance: 0 is the greatest.
    rank: u8,
    /// Longitude and latitude.
    points: Vec<Vec2>,
}

struct Waters {
    lines: Vec<Line>,
    /// Stretches where a dam can stand, and the 1 degree cells they cross.
    reaches: Vec<[Vec2; 2]>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

fn waters() -> &'static Waters {
    static WATERS: OnceLock<Waters> = OnceLock::new();
    WATERS.get_or_init(|| {
        let lines = parse(DATA).expect("assets/rivers_lakes.bin");
        let reaches: Vec<[Vec2; 2]> = lines
            .iter()
            .filter(|line| line.kind == Kind::River)
            .flat_map(|line| line.points.array_windows::<2>().copied())
            .collect();
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (index, [a, b]) in reaches.iter().enumerate() {
            let (low, high) = (cell(a.min(*b)), cell(a.max(*b)));
            for x in low.0..=high.0 {
                for y in low.1..=high.1 {
                    cells.entry((x, y)).or_default().push(index as u32);
                }
            }
        }
        Waters {
            lines,
            reaches,
            cells,
        }
    })
}

fn cell(point: Vec2) -> (i32, i32) {
    (point.x.floor() as i32, point.y.floor() as i32)
}

/// `None` when the file is damaged or written by another version of the tool.
fn parse(data: &[u8]) -> Option<Vec<Line>> {
    let mut rest = data.strip_prefix(b"GNRL\x01\x00")?;
    let mut take = |n: usize| {
        let (head, tail) = rest.split_at_checked(n)?;
        rest = tail;
        Some(head)
    };
    let count = u32::from_le_bytes(take(4)?.try_into().ok()?);
    let mut lines = Vec::new();
    for _ in 0..count {
        let head = take(4)?;
        let kind = match head[0] {
            0 => Kind::River,
            1 => Kind::NoDam,
            2 => Kind::Lake,
            3 => Kind::Island,
            _ => return None,
        };
        let len = usize::from(u16::from_le_bytes([head[2], head[3]]));
        let points = take(len * 4)?
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| {
                Vec2::new(
                    f32::from(i16::from_le_bytes([p[0], p[1]])) / 182.0,
                    f32::from(i16::from_le_bytes([p[2], p[3]])) / 364.0,
                )
            })
            .collect();
        lines.push(Line {
            kind,
            rank: head[1],
            points,
        });
    }
    rest.is_empty().then_some(lines)
}

/// Nearest point of a river to `(lat, lon)` that `accept` agrees with, within
/// `max_km`. River mouths are left out, so it is never at sea.
pub(crate) fn nearest_river(
    lat: f32,
    lon: f32,
    max_km: f32,
    mut accept: impl FnMut(f32, f32) -> bool,
) -> Option<(f32, f32)> {
    let waters = waters();
    let from = Vec2::new(lon, lat);
    let shrink = lat.to_radians().cos().max(0.1);
    let reach = Vec2::new(max_km / KM_PER_DEG / shrink, max_km / KM_PER_DEG);
    let (low, high) = (cell(from - reach), cell(from + reach));
    let mut near: Vec<u32> = Vec::new();
    for x in low.0..=high.0.min(low.0 + 359) {
        let x = (x + 180).rem_euclid(360) - 180;
        for y in low.1.max(-90)..=high.1.min(90) {
            near.extend(waters.cells.get(&(x, y)).into_iter().flatten());
        }
    }
    near.sort_unstable();
    near.dedup();

    // Flat distance around the starting point, across the antimeridian too.
    let offset = |point: Vec2| {
        let dx = (point.x - lon + 180.0).rem_euclid(360.0) - 180.0;
        Vec2::new(dx * shrink, point.y - lat)
    };
    let mut found: Vec<(f32, Vec2)> = Vec::new();
    for index in near {
        let [a, b] = waters.reaches[index as usize];
        let (oa, ob) = (offset(a), offset(b));
        let along = ob - oa;
        let t = (-oa.dot(along) / along.length_squared().max(1e-12)).clamp(0.0, 1.0);
        // The ends too: the closest point may belong to a neighbour country.
        for t in [t, 0.0, 1.0] {
            let km = oa.lerp(ob, t).length() * KM_PER_DEG;
            if km <= max_km {
                found.push((km, a.lerp(b, t)));
            }
        }
    }
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
        .into_iter()
        .find(|(_, p)| accept(p.y, p.x))
        .map(|(_, p)| (p.y, p.x))
}

/// Where a road (longitude, latitude) crosses a river, and the direction of the
/// road on the map.
pub(crate) fn crossings(road: &[Vec2]) -> Vec<(Vec2, Vec2)> {
    let waters = waters();
    let mut found = Vec::new();
    for [a, b] in road.array_windows::<2>() {
        let (low, high) = (cell(a.min(*b)), cell(a.max(*b)));
        let mut near: Vec<u32> = (low.0..=high.0)
            .flat_map(|x| (low.1..=high.1).map(move |y| (x, y)))
            .filter_map(|cell| waters.cells.get(&cell))
            .flatten()
            .copied()
            .collect();
        near.sort_unstable();
        near.dedup();
        let along = *b - *a;
        for index in near {
            let [c, d] = waters.reaches[index as usize];
            let river = d - c;
            let turn = along.perp_dot(river);
            if turn.abs() < 1e-9 {
                continue;
            }
            let (t, u) = (
                (c - a).perp_dot(river) / turn,
                (c - a).perp_dot(along) / turn,
            );
            if (0.0..1.0).contains(&t) && (0.0..1.0).contains(&u) {
                let on_map = |p: &Vec2| flat_project(f64::from(p.x), f64::from(p.y));
                let direction = (on_map(b) - on_map(a)).normalize_or(Vec2::X);
                found.push((a.lerp(*b, t), direction));
            }
        }
    }
    found
}

pub struct RiversPlugin;

impl Plugin for RiversPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_waterways.after(crate::map::spawn_map))
            .add_systems(Update, sync_waterways.in_set(GameSet::SyncWorld));
    }
}

/// Water of one importance level in one area of one view.
#[derive(Component)]
struct Waterway {
    on_map: bool,
    tier: u8,
}

#[derive(Resource)]
struct WaterwayMaterial(Handle<StandardMaterial>);

const TIERS: u8 = 3;
const WATER: Color = Color::srgb(0.45, 0.70, 0.86);
/// Multiplies the water at the banks: the dark rim keeps a river readable on
/// blue countries too.
const BANK_SHADE: f32 = 0.12;
/// Where the rim starts and ends, in half widths of the river; `BANK_EXTRA`
/// (degrees) keeps it visible along the thin rivers.
const BANK: [f32; 2] = [0.75, 1.5];
const BANK_EXTRA: f32 = 0.008;
/// While the player looks for a place for a dam.
const WATER_WANTED: Color = Color::srgb(0.80, 0.97, 1.0);

fn tier_of(rank: u8) -> u8 {
    match rank {
        0..=3 => 0,
        4..=6 => 1,
        _ => 2,
    }
}

/// Levels drawn when `height` degrees fit in the window (`MapCamera::height`).
fn tiers_at(height: f32) -> u8 {
    if height <= 30.0 {
        3
    } else if height <= 66.0 {
        2
    } else if height <= 140.0 {
        1
    } else {
        0
    }
}

/// Half width of a river in degrees: the greater, the wider.
fn half_width(rank: u8) -> f32 {
    (0.050 - 0.0045 * f32::from(rank)).max(0.012)
}

/// Just under the region borders, which are draped at +0.0345.
const MAP_LIFT: f32 = 0.030;
/// Between the countries (+0.009) and their coasts (+0.0124).
const GLOBE_LIFT: f32 = 0.0116;

#[derive(Default)]
pub(crate) struct Ribbons {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Ribbons {
    /// Adds a band along `(point, up)`, bent at the joints without gaps, with
    /// darker banks. `settle` puts every vertex on the ground.
    pub(crate) fn push(
        &mut self,
        path: &[(Vec3, Vec3)],
        half_width: f32,
        extra: f32,
        settle: impl Fn(Vec3) -> Vec3,
    ) {
        const SHADE: [f32; 4] = [BANK_SHADE, 1.0, 1.0, BANK_SHADE];
        let (water, bank) = (half_width * BANK[0], half_width * BANK[1] + extra);
        let across = [-bank, -water, water, bank];
        let first = self.positions.len() as u32;
        for (i, &(point, up)) in path.iter().enumerate() {
            let before = path[i.saturating_sub(1)].0;
            let after = path[(i + 1).min(path.len() - 1)].0;
            let side = up.cross(after - before).normalize_or_zero();
            for (offset, shade) in across.into_iter().zip(SHADE) {
                self.positions
                    .push(settle(point + side * offset).to_array());
                self.normals.push(up.to_array());
                self.colors.push([shade, shade, shade, 1.0]);
            }
        }
        for i in 0..path.len().saturating_sub(1) as u32 {
            for strip in 0..3 {
                let r0 = first + i * 4 + strip;
                let [l0, r1, l1] = [r0 + 1, r0 + 4, r0 + 5];
                self.indices.extend([r0, r1, l1, r0, l1, l0]);
            }
        }
    }

    /// The same band on the globe; widths are in degrees.
    pub(crate) fn push_on_globe(&mut self, points: &[Vec2], half_width: f32, extra: f32) {
        // Over the rivers.
        const OVER: f32 = 1.0004;
        let degrees = |width: f32| width.to_radians() * GLOBE_RADIUS;
        self.push(
            &globe_path(points),
            degrees(half_width),
            degrees(extra),
            |p| p * OVER,
        );
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.positions.is_empty()
    }

    pub(crate) fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// Height of a river on the flat map. The mountains are drawn with triangles
/// that can pass above the exact relief, so there the highest ground around wins.
pub(crate) fn settle_on_map(p: Vec3, inland: &InlandMask) -> Vec3 {
    const AROUND: f32 = 0.08;
    let ground = |x: f32, y: f32| flat_terrain_z_xy(x, y, inland);
    let mut z = ground(p.x, p.y);
    if inland.has_mountain_xy(p.x, p.y) {
        for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
            z = z.max(ground(p.x + dx * AROUND, p.y + dy * AROUND));
        }
    }
    p.with_z(z + MAP_LIFT)
}

/// River on the flat map, with points close enough to follow the relief.
pub(crate) fn map_path(points: &[Vec2], inland: &InlandMask) -> Vec<(Vec3, Vec3)> {
    let place = |p: Vec2| (p.extend(0.0), Vec3::Z);
    let project = |p: Vec2| flat_project(f64::from(p.x), f64::from(p.y));
    let mut path = vec![place(project(points[0]))];
    for [a, b] in points.array_windows::<2>() {
        let (a, b) = (project(*a), project(*b));
        let mountain = [a, b, a.midpoint(b)]
            .iter()
            .any(|p| inland.has_mountain_xy(p.x, p.y));
        let step = if mountain { 0.1 } else { 0.2 };
        let steps = (a.distance(b) / step).ceil().max(1.0) as usize;
        path.extend((1..=steps).map(|i| place(a.lerp(b, i as f32 / steps as f32))));
    }
    path
}

fn globe_path(points: &[Vec2]) -> Vec<(Vec3, Vec3)> {
    points
        .iter()
        .map(|p| {
            let up = lat_lon_to_vec3(p.y, p.x, 1.0);
            (up * (GLOBE_RADIUS + GLOBE_LIFT), up)
        })
        .collect()
}

fn polygon_ring(line: &Line) -> LineString<f64> {
    line.points
        .iter()
        .map(|p| Coord {
            x: f64::from(p.x),
            y: f64::from(p.y),
        })
        .collect()
}

#[derive(Default)]
struct Area {
    map_rivers: Ribbons,
    globe_rivers: Ribbons,
    lakes: Vec<Polygon<f64>>,
}

/// Same vertex layout as the ribbons, so that one mesh holds both.
fn with_lakes(rivers: Ribbons, lakes: Option<Mesh>) -> Mesh {
    let mut mesh = rivers.mesh();
    if let Some(mut lakes) = lakes {
        lakes.remove_attribute(Mesh::ATTRIBUTE_UV_0);
        lakes.remove_attribute(Mesh::ATTRIBUTE_TANGENT);
        let plain = vec![[1.0f32; 4]; lakes.count_vertices()];
        lakes.insert_attribute(Mesh::ATTRIBUTE_COLOR, plain);
        mesh.merge(&lakes).expect("same vertex layout");
    }
    // The CPU copy is not needed: nothing picks or edits the water.
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh
}

fn spawn_waterways(
    mut commands: Commands,
    terrain: Res<MapTerrainPbrAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let started = std::time::Instant::now();
    let inland = terrain.inland.as_ref();
    let mut areas: BTreeMap<(u8, i32, i32), Area> = BTreeMap::new();
    let mut lake_area = None;
    for line in &waters().lines {
        let start = line.points[0];
        let key = (
            tier_of(line.rank),
            (start.x / 45.0).floor() as i32,
            (start.y / 45.0).floor() as i32,
        );
        match line.kind {
            Kind::River | Kind::NoDam => {
                let area = areas.entry(key).or_default();
                let width = half_width(line.rank);
                area.map_rivers
                    .push(&map_path(&line.points, inland), width, BANK_EXTRA, |p| {
                        settle_on_map(p, inland)
                    });
                area.globe_rivers.push(
                    &globe_path(&line.points),
                    width.to_radians() * GLOBE_RADIUS,
                    BANK_EXTRA.to_radians() * GLOBE_RADIUS,
                    |p| p,
                );
            }
            Kind::Lake => {
                let lake = Polygon::new(polygon_ring(line), Vec::new());
                areas.entry(key).or_default().lakes.push(lake);
                lake_area = Some(key);
            }
            Kind::Island => {
                if let Some(lake) = lake_area
                    .and_then(|key| areas.get_mut(&key))
                    .and_then(|area| area.lakes.last_mut())
                {
                    lake.interiors_push(polygon_ring(line));
                }
            }
        }
    }

    let material = materials.add(StandardMaterial {
        base_color: WATER,
        metallic: 0.0,
        unlit: true,
        ..default()
    });
    for ((tier, ..), area) in areas {
        let map_lakes = crate::map::flat_mesh_with_relief(&area.lakes, Some(inland))
            .map(|mesh| mesh.translated_by(Vec3::Z * MAP_LIFT));
        let globe_lakes = crate::countries::country_mesh(&area.lakes).map(|mesh| {
            let radius = (GLOBE_RADIUS + GLOBE_LIFT) / crate::countries::COUNTRY_RADIUS;
            mesh.scaled_by(Vec3::splat(radius))
        });
        for (on_map, mesh) in [
            (true, with_lakes(area.map_rivers, map_lakes)),
            (false, with_lakes(area.globe_rivers, globe_lakes)),
        ] {
            commands.spawn((
                Name::new("Waterway"),
                Waterway { on_map, tier },
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                Pickable::IGNORE,
                Visibility::Hidden,
            ));
        }
    }
    commands.insert_resource(WaterwayMaterial(material));
    info!("Rivers and lakes built in {:?}", started.elapsed());
}

/// Shows the levels that suit the zoom of the current view, and all of them,
/// brighter, while the player places a hydro plant.
#[allow(clippy::too_many_arguments)]
fn sync_waterways(
    phase: Res<State<PlayPhase>>,
    view: Res<State<MapView>>,
    placement: Option<Res<PlantPlacementState>>,
    cameras: Query<(&MapCamera, &OrbitCamera)>,
    material: Option<Res<WaterwayMaterial>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut waterways: Query<(&Waterway, &mut Visibility)>,
    mut last: Local<Option<(bool, u8, bool)>>,
) {
    let (Ok((map, orbit)), Some(material)) = (cameras.single(), material) else {
        return;
    };
    let on_map = *phase == PlayPhase::Running && *view == MapView::Map;
    let placing = placement.is_some_and(|p| p.pending_kind == Some("hydro"));
    let tiers = if placing {
        TIERS
    } else if on_map {
        tiers_at(map.height)
    } else {
        tiers_at(globe_visible_height(orbit.distance))
    };
    let now = Some((on_map, tiers, placing));
    if *last == now {
        return;
    }
    if last.is_none_or(|(.., was_placing)| was_placing != placing) {
        if let Some(mut material) = materials.get_mut(&material.0) {
            material.base_color = if placing { WATER_WANTED } else { WATER };
        }
    }
    *last = now;
    for (waterway, mut visibility) in &mut waterways {
        visibility.set_if_neq(if waterway.on_map == on_map && waterway.tier < tiers {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::countries::{load_countries, CountryLandIndex};

    fn anywhere(_: f32, _: f32) -> bool {
        true
    }

    #[test]
    fn the_embedded_file_is_whole_and_inside_the_world() {
        let lines = &waters().lines;
        assert!(lines.len() > 3000, "{} lines", lines.len());
        for kind in [Kind::River, Kind::NoDam, Kind::Lake, Kind::Island] {
            assert!(lines.iter().any(|line| line.kind == kind), "no {kind:?}");
        }
        for line in lines {
            assert!(line.points.len() >= 2);
            assert!(line
                .points
                .iter()
                .all(|p| p.x.abs() <= 180.01 && p.y.abs() <= 90.0));
        }
        assert!(parse(&DATA[..DATA.len() - 1]).is_none(), "cut file");
        assert!(parse(b"GNRL\x02\x00").is_none(), "other version");
    }

    #[test]
    fn known_rivers_are_where_they_should_be() {
        for (name, lat, lon) in [
            ("Po at Cremona", 45.13, 10.02),
            ("Tiber at Rome", 41.90, 12.48),
            ("Nile at Luxor", 25.69, 32.64),
            ("Danube at Vienna", 48.23, 16.41),
        ] {
            let site = nearest_river(lat, lon, HYDRO_RANGE_KM, anywhere);
            let (la, lo) = site.unwrap_or_else(|| panic!("{name}"));
            assert!((la - lat).hypot(lo - lon) < 0.15, "{name}: {la}, {lo}");
        }
        for (name, lat, lon) in [
            ("open Atlantic", 30.0, -40.0),
            ("Tyrrhenian Sea", 40.0, 11.8),
            ("Sahara", 24.0, 8.0),
        ] {
            assert_eq!(
                nearest_river(lat, lon, HYDRO_RANGE_KM, anywhere),
                None,
                "{name}"
            );
        }
    }

    #[test]
    fn every_dam_site_is_on_land() {
        let land = CountryLandIndex::from_shapes(&load_countries().expect("countries"));
        let reaches = &waters().reaches;
        // One in 40 is enough to notice a shifted or badly cut file.
        let (mut wet, mut seen) = (0, 0);
        for [a, _] in reaches.iter().step_by(40) {
            seen += 1;
            wet += usize::from(!land.is_any_land(f64::from(a.x), f64::from(a.y)));
        }
        assert!(seen > 900, "{seen} stretches checked");
        assert_eq!(wet, 0, "of {seen}");
    }

    #[test]
    fn the_nearest_river_obeys_the_filter_and_the_distance() {
        // A site already taken moves the next one along the river.
        let first = nearest_river(45.13, 10.02, HYDRO_RANGE_KM, anywhere).expect("Po");
        let second = nearest_river(45.13, 10.02, HYDRO_RANGE_KM, |lat, lon| {
            (lat - first.0).hypot(lon - first.1) > 0.01
        })
        .expect("Po again");
        assert_ne!(first, second);
        // Asking again from the river itself does not move the site.
        let again = nearest_river(first.0, first.1, HYDRO_RANGE_KM, anywhere).expect("same");
        assert!((again.0 - first.0).hypot(again.1 - first.1) < 1e-3);
    }

    #[test]
    fn closer_zoom_never_hides_a_river() {
        let shown: Vec<u8> = [200.0, 120.0, 60.0, 24.0, 4.2].map(tiers_at).to_vec();
        assert_eq!(shown, [0, 1, 2, 3, 3]);
        assert!((0..12).all(|rank| half_width(rank) >= half_width(rank + 1)));
        assert!((0..12).all(|rank| tier_of(rank) < TIERS));
    }

    #[test]
    fn a_road_over_the_po_needs_a_bridge() {
        let road = [Vec2::new(10.02, 45.6), Vec2::new(10.02, 44.7)];
        let bridges = crossings(&road);
        assert!(bridges.iter().any(|(at, _)| (at.y - 45.1).abs() < 0.15));
        assert!(crossings(&[Vec2::new(8.0, 24.0), Vec2::new(9.0, 24.0)]).is_empty());
    }

    #[test]
    fn rivers_stand_out_on_every_country() {
        let luminance = |color: LinearRgba, shade: f32| {
            (0.2126 * color.red + 0.7152 * color.green + 0.0722 * color.blue) * shade
        };
        let ratio = |a: f32, b: f32| (a.max(b) + 0.05) / (a.min(b) + 0.05);
        for iso in crate::economy::world_isos() {
            let country = luminance(crate::countries::nation_color(iso).to_linear(), 1.0);
            for water in [WATER, WATER_WANTED] {
                let best = [1.0, BANK_SHADE]
                    .map(|shade| ratio(luminance(water.to_linear(), shade), country))
                    .into_iter()
                    .fold(0.0, f32::max);
                assert!(best >= 2.0, "{iso}: contrast {best:.2}");
            }
        }
    }

    #[test]
    fn ribbons_face_up_and_share_their_joints() {
        let mut ribbons = Ribbons::default();
        let path = [Vec2::ZERO, Vec2::X, Vec2::ONE].map(|p| (p.extend(0.0), Vec3::Z));
        ribbons.push(&path, 0.1, 0.0, |p| p);
        assert_eq!((ribbons.positions.len(), ribbons.indices.len()), (12, 36));
        for tri in ribbons.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| Vec3::from_array(ribbons.positions[i as usize]));
            assert!((b - a).cross(c - a).z > 0.0, "facing down: {tri:?}");
        }
    }
}
