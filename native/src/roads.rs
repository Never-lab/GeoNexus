//! Roads among the cities of the player's nation, with bridges over the rivers,
//! on map and globe (#242, #244).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::{
    camera::{globe_visible_height, MapCamera, OrbitCamera},
    cities::WorldCities,
    countries::CountryLandIndex,
    economy::PlayerNation,
    game::{despawn_all, GameSet, MapView, PlayPhase},
    globe::PlayerPlants,
    map::{flat_project, MapTerrainPbrAssets},
    nexus::NexusState,
    rivers::{self, Ribbons},
    terrain::flat_surface_z_xy,
    world3d::{
        fingerprint,
        infra::{map_land, separate_sites},
        map_building_transform,
        models::{try_attach_blender_override, BlenderModelOverrides, ModelSlot},
    },
};

/// Longest road drawn between two cities, in degrees.
const MAX_ROAD_DEG: f32 = 14.0;
/// Cells the search may open before it gives up: two islands never meet.
const MAX_OPEN: usize = 5000;
/// Extra cost of a mountain cell: roads go around, unless it is far longer.
const MOUNTAIN_COST: f32 = 4.0;
/// Two bridges are never closer than this, in degrees.
const BRIDGE_SPACING_DEG: f32 = 0.9;
const MAX_BRIDGES: usize = 14;
/// Heights of the view, in degrees, from which main and local roads show.
const MAIN_ROADS_FROM: f32 = 45.0;
const LOCAL_ROADS_FROM: f32 = 24.0;

/// Path between two points (longitude, latitude) that stays where `cost` is
/// some, on a grid whose step follows the distance. Smoothed at the corners.
pub(crate) fn road_path(
    from: Vec2,
    to: Vec2,
    cost: impl Fn(Vec2) -> Option<f32>,
) -> Option<Vec<Vec2>> {
    let length = from.distance(to);
    if length > MAX_ROAD_DEG {
        return None;
    }
    let step = (length / 30.0).clamp(0.08, 0.35);
    let place = |(x, y): (i32, i32)| from + Vec2::new(x as f32, y as f32) * step;
    let offset = ((to - from) / step).round();
    let goal = (offset.x as i32, offset.y as i32);
    let guess = |(x, y): (i32, i32)| ((goal.0 - x) as f32).hypot((goal.1 - y) as f32);
    // Costs in thousandths: whole numbers have an order.
    let key = |value: f32| (value * 1000.0) as u32;
    let mut costs: HashMap<(i32, i32), Option<f32>> = HashMap::new();
    let mut best: HashMap<(i32, i32), (f32, (i32, i32))> = HashMap::new();
    let mut queue = BinaryHeap::from([Reverse((key(guess((0, 0))), (0, 0)))]);
    best.insert((0, 0), (0.0, (0, 0)));
    let mut opened = 0;
    while let Some(Reverse((rank, cell))) = queue.pop() {
        let so_far = best[&cell].0;
        if rank > key(so_far + guess(cell)) {
            continue;
        }
        if cell == goal {
            let mut cells = vec![cell];
            while let Some(&(_, before)) = cells.last().and_then(|cell| best.get(cell)) {
                if Some(&before) == cells.last() {
                    break;
                }
                cells.push(before);
            }
            cells.reverse();
            let mut path: Vec<Vec2> = cells.into_iter().map(place).collect();
            *path.last_mut()? = to;
            return Some(smooth(path));
        }
        opened += 1;
        if opened > MAX_OPEN {
            return None;
        }
        for (dx, dy) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let next = (cell.0 + dx, cell.1 + dy);
            // The cities themselves can stand on the last metres of the coast.
            let price = if next == goal {
                Some(1.0)
            } else {
                *costs.entry(next).or_insert_with(|| cost(place(next)))
            };
            let Some(price) = price else { continue };
            let total = so_far + price * (dx as f32).hypot(dy as f32);
            if best.get(&next).is_none_or(|(known, _)| total < *known) {
                // A strait can be narrower than one step.
                let bare = next == goal || cell == (0, 0);
                let (here, there) = (place(cell), place(next));
                if !bare
                    && [0.25, 0.5, 0.75]
                        .iter()
                        .any(|t| cost(here.lerp(there, *t)).is_none())
                {
                    continue;
                }
                best.insert(next, (total, cell));
                queue.push(Reverse((key(total + guess(next)), next)));
            }
        }
    }
    None
}

/// Two passes of corner cutting: the ends stay where they are.
fn smooth(mut path: Vec<Vec2>) -> Vec<Vec2> {
    for _ in 0..2 {
        if path.len() < 3 {
            break;
        }
        let mut soft = vec![path[0]];
        for [a, b] in path.array_windows::<2>() {
            soft.push(a.lerp(*b, 0.25));
            soft.push(a.lerp(*b, 0.75));
        }
        soft.push(path[path.len() - 1]);
        path = soft;
    }
    path
}

/// Shortest pairs first, each joining two groups of cities not yet connected.
/// `link` builds the road: where there is none the pair is skipped.
pub(crate) fn connect<R>(
    places: &[Vec2],
    mut link: impl FnMut(usize, usize) -> Option<R>,
) -> Vec<(usize, usize, R)> {
    let mut pairs: Vec<(usize, usize)> = (0..places.len())
        .flat_map(|a| (a + 1..places.len()).map(move |b| (a, b)))
        .collect();
    pairs.sort_by(|x, y| {
        let length = |p: &(usize, usize)| places[p.0].distance_squared(places[p.1]);
        length(x).total_cmp(&length(y))
    });
    let mut group: Vec<usize> = (0..places.len()).collect();
    let mut roads = Vec::new();
    for (a, b) in pairs {
        let (from, to) = (group[a], group[b]);
        if from == to {
            continue;
        }
        if let Some(road) = link(a, b) {
            roads.push((a, b, road));
            for g in &mut group {
                if *g == to {
                    *g = from;
                }
            }
        }
    }
    roads
}

/// Something of the network that shows when `from` degrees or fewer fit in the
/// window.
#[derive(Component)]
pub(crate) struct NetworkPart {
    on_map: bool,
    from: f32,
}

/// Courses of the roads on the plane of the map.
#[derive(Resource, Default)]
pub(crate) struct RoadPaths(pub(crate) Vec<Vec<Vec2>>);

/// Roads and their bridges; the power lines are rebuilt on their own.
#[derive(Component)]
struct RoadPart;

#[derive(Component)]
struct PowerPart;

pub struct RoadsPlugin;

impl Plugin for RoadsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RoadPaths>()
            .add_systems(
                Update,
                (sync_roads, sync_power_lines, show_network)
                    .chain()
                    .in_set(GameSet::SyncWorld)
                    .run_if(in_state(PlayPhase::Running)),
            )
            .add_systems(OnExit(PlayPhase::Running), despawn_all::<With<NetworkPart>>);
    }
}

const ROAD: Color = Color::srgb(0.96, 0.88, 0.70);
/// Half widths of main and local roads, in degrees.
const MAIN_HALF: f32 = 0.008;
const LOCAL_HALF: f32 = 0.006;
const ROAD_RIM: f32 = 0.003;
/// Roads pass over rivers and region borders.
const ROAD_LIFT: f32 = 0.010;
const BRIDGE_SCALE: f32 = 0.085;

type RoadKey = [u32; 4];

/// Cities of a nation, the main ones first, and how many those are.
fn road_places(cities: &WorldCities, iso: &str) -> (Vec<Vec2>, usize) {
    let mut places: Vec<Vec2> = cities
        .cities
        .iter()
        .filter(|city| city.iso_num == iso)
        .map(|city| Vec2::new(city.lon, city.lat))
        .collect();
    let main = places.len();
    places.extend(
        cities
            .grown
            .iter()
            .map(|town| Vec2::new(town.lon, town.lat)),
    );
    (places, main)
}

#[allow(clippy::too_many_arguments)]
fn sync_roads(
    mut commands: Commands,
    player: Res<PlayerNation>,
    cities: Option<Res<WorldCities>>,
    land: Option<Res<CountryLandIndex>>,
    terrain: Option<Res<MapTerrainPbrAssets>>,
    overrides: Res<BlenderModelOverrides>,
    existing: Query<Entity, With<RoadPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut paths: ResMut<RoadPaths>,
    mut known: Local<HashMap<RoadKey, Option<Vec<Vec2>>>>,
    mut last: Local<Option<u64>>,
) {
    let (Some(cities), Some(land), Some(terrain)) = (cities, land, terrain) else {
        return;
    };
    if last.is_some() && !player.is_changed() && !cities.is_changed() && !existing.is_empty() {
        return;
    }
    let iso = player.iso();
    let towns = cities.grown.iter().fold(0u64, |sum, town| {
        sum.wrapping_add(fingerprint(&(town.lat.to_bits(), town.lon.to_bits())))
    });
    let key = Some(fingerprint(&(iso, towns)));
    // A new game starts from an empty map.
    if *last == key && !existing.is_empty() {
        return;
    }
    *last = key;
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let started = std::time::Instant::now();
    let inland = terrain.inland.as_ref();
    let cost = |p: Vec2| {
        if !land.contains_point(iso, f64::from(p.x), f64::from(p.y)) {
            return None;
        }
        let at = flat_project(f64::from(p.x), f64::from(p.y));
        Some(if inland.has_mountain_xy(at.x, at.y) {
            MOUNTAIN_COST
        } else {
            1.0
        })
    };
    let (places, main) = road_places(&cities, iso);
    let mut path = |from: Vec2, to: Vec2| {
        let key = [from.x, from.y, to.x, to.y].map(f32::to_bits);
        known
            .entry(key)
            .or_insert_with(|| road_path(from, to, cost))
            .clone()
    };
    let roads = connect(&places, |a, b| path(places[a], places[b]));

    paths.0 = roads
        .iter()
        .map(|(_, _, path)| {
            let on_map = rivers::map_path(path, inland);
            on_map.iter().map(|(point, _)| point.truncate()).collect()
        })
        .collect();

    let material = materials.add(StandardMaterial {
        base_color: ROAD,
        unlit: true,
        ..default()
    });
    let mut bridges: Vec<Vec2> = Vec::new();
    for (local, half, from) in [
        (false, MAIN_HALF, MAIN_ROADS_FROM),
        (true, LOCAL_HALF, LOCAL_ROADS_FROM),
    ] {
        let (mut on_map, mut on_globe) = (Ribbons::default(), Ribbons::default());
        let level = roads
            .iter()
            .filter(|(a, b, _)| (*a >= main || *b >= main) == local);
        for (_, _, path) in level {
            on_map.push(&rivers::map_path(path, inland), half, ROAD_RIM, |p| {
                rivers::settle_on_map(p, inland) + Vec3::Z * ROAD_LIFT
            });
            on_globe.push_on_globe(path, half, ROAD_RIM);
            for (at, direction) in rivers::crossings(path) {
                let near = |b: &Vec2| b.distance(at) < BRIDGE_SPACING_DEG;
                if bridges.len() >= MAX_BRIDGES || bridges.iter().any(near) {
                    continue;
                }
                bridges.push(at);
                commands
                    .spawn((
                        Name::new("Bridge"),
                        RoadPart,
                        NetworkPart {
                            on_map: true,
                            from: LOCAL_ROADS_FROM,
                        },
                        map_building_transform(
                            at.y,
                            at.x,
                            0.05,
                            0.035,
                            BRIDGE_SCALE,
                            direction.to_angle(),
                        ),
                        Visibility::Hidden,
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        try_attach_blender_override(parent, &overrides, ModelSlot::Bridge);
                    });
            }
        }
        for (flat, ribbons) in [(true, on_map), (false, on_globe)] {
            let empty = ribbons.is_empty();
            let mut part = commands.spawn((
                Name::new("Roads"),
                RoadPart,
                NetworkPart { on_map: flat, from },
                Pickable::IGNORE,
                Visibility::Hidden,
                Transform::default(),
            ));
            if !empty {
                part.insert((
                    Mesh3d(meshes.add(ribbons.mesh())),
                    MeshMaterial3d(material.clone()),
                ));
            }
        }
    }
    info!(
        "{} roads and {} bridges built in {:?}",
        roads.len(),
        bridges.len(),
        started.elapsed()
    );
}

/// Pylons keep one size at every zoom, so that the cables stay hooked.
const PYLON_SCALE: f32 = 0.09;
const PYLON_SPACING: f32 = 0.30;
const MAX_PYLONS: usize = 6;
const POWER_FROM: f32 = 24.0;
/// Hooks of the cables (x, y) in the model: `tools/asset_pylon.py hooks`.
const HOOKS: [(f32, f32); 7] = [
    (-0.250, 0.470),
    (0.250, 0.470),
    (-0.330, 0.620),
    (0.330, 0.620),
    (-0.220, 0.770),
    (0.220, 0.770),
    (0.0, 0.995),
];

/// Pylons between a plant and its node on the plane of the map. The line bows
/// to the side that keeps it clear of the roads.
fn pylon_places(plant: Vec2, node: Vec2, roads: &[Vec<Vec2>]) -> Vec<Vec2> {
    const BOW: f32 = 0.16;
    let length = plant.distance(node);
    let count = ((length / PYLON_SPACING) as usize).clamp(1, MAX_PYLONS);
    let side = (node - plant).normalize_or(Vec2::X).perp() * BOW * length.min(1.0);
    let line = |bow: f32| -> Vec<Vec2> {
        (1..=count)
            .map(|i| {
                let t = i as f32 / (count + 1) as f32;
                plant.lerp(node, t) + side * (bow * 4.0 * t * (1.0 - t))
            })
            .collect()
    };
    let clearance = |line: &[Vec2]| {
        line.iter()
            .flat_map(|pylon| roads.iter().flatten().map(|p| p.distance(*pylon)))
            .fold(BOW, f32::min)
    };
    // The straight line wins when it is as clear as the others.
    let mut best = line(0.0);
    for bow in [1.0, -1.0] {
        let other = line(bow);
        if clearance(&other) > clearance(&best) {
            best = other;
        }
    }
    best
}

/// Where a power line leaves the land: an island sends its energy on from the
/// shore with a cable under the sea. Narrow waters are passed over.
fn overland_end(plant: Vec2, node: Vec2, is_land: impl Fn(Vec2) -> bool) -> Vec2 {
    const STEP: f32 = 0.05;
    const OPEN_SEA: usize = 8;
    let steps = (plant.distance(node) / STEP) as usize;
    let at = |i: usize| plant.lerp(node, i as f32 / steps as f32);
    let mut wet = 0;
    for i in 1..steps {
        wet = if is_land(at(i)) { 0 } else { wet + 1 };
        if wet == OPEN_SEA {
            return at(i - OPEN_SEA);
        }
    }
    node
}

/// Every working plant is tied to the nearest city by pylons and cables.
#[allow(clippy::too_many_arguments)]
fn sync_power_lines(
    mut commands: Commands,
    player: Res<PlayerNation>,
    plants: Res<PlayerPlants>,
    nexus: Res<NexusState>,
    paths: Res<RoadPaths>,
    cities: Option<Res<WorldCities>>,
    land: Option<Res<CountryLandIndex>>,
    overrides: Res<BlenderModelOverrides>,
    existing: Query<Entity, With<PowerPart>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last: Local<Option<u64>>,
) {
    let Some(cities) = cities else {
        return;
    };
    let touched = player.is_changed()
        || plants.is_changed()
        || nexus.is_changed()
        || cities.is_changed()
        || paths.is_changed();
    if last.is_some() && !touched && !existing.is_empty() {
        return;
    }
    let iso = player.iso();
    let raw = plants.shown.iter().map(|plant| plant.site()).chain(
        nexus
            .ai_datacenters
            .iter()
            .map(|dc| (dc.lat, dc.lon, false)),
    );
    let sites = raw.clone().fold(0u64, |sum, (lat, lon, _)| {
        sum.wrapping_add(fingerprint(&(lat.to_bits(), lon.to_bits())))
    });
    let built = plants
        .shown
        .iter()
        .filter(|p| p.plant.build_days_left == 0)
        .count();
    let towns = cities.grown.iter().fold(0u64, |sum, town| {
        sum.wrapping_add(fingerprint(&(town.lat.to_bits(), town.lon.to_bits())))
    });
    let key = Some(fingerprint(&(iso, sites, built, towns)));
    if *last == key && !paths.is_changed() && (built == 0 || !existing.is_empty()) {
        return;
    }
    *last = key;
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    let nodes: Vec<Vec2> = cities
        .cities
        .iter()
        .filter(|city| city.iso_num == iso)
        .chain(&cities.grown)
        .map(|city| flat_project(f64::from(city.lon), f64::from(city.lat)))
        .collect();
    let placed = separate_sites(iso, raw, Some(&cities), land.as_deref());
    let part = || {
        (
            PowerPart,
            NetworkPart {
                on_map: true,
                from: POWER_FROM,
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        )
    };
    let mut cables: Vec<[f32; 3]> = Vec::new();
    for (plant, &(lat, lon)) in plants.shown.iter().zip(&placed) {
        if plant.plant.build_days_left > 0 {
            continue;
        }
        let from = flat_project(f64::from(lon), f64::from(lat));
        let nearest = nodes
            .iter()
            .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
        let Some(&node) = nearest else { continue };
        let node = match land.as_deref() {
            Some(land) => overland_end(from, node, |p| map_land(land, p)),
            None => node,
        };
        // The line runs along local Z of the model, the arms along X.
        let along = (node - from).normalize_or(Vec2::X);
        let turn =
            Quat::from_rotation_z(along.to_angle() - FRAC_PI_2) * Quat::from_rotation_x(FRAC_PI_2);
        let pylons: Vec<Transform> = pylon_places(from, node, &paths.0)
            .into_iter()
            .map(|p| {
                Transform::from_translation(p.extend(flat_surface_z_xy(p.x, p.y) + 0.02))
                    .with_rotation(turn)
                    .with_scale(Vec3::splat(PYLON_SCALE))
            })
            .collect();
        let ends = |p: Vec2| p.extend(flat_surface_z_xy(p.x, p.y) + 0.04);
        for (x, y) in HOOKS {
            let hook = |pylon: &Transform| pylon.transform_point(Vec3::new(x, y, 0.0));
            let mut line = vec![ends(from)];
            line.extend(pylons.iter().map(hook));
            line.push(ends(node));
            for [a, b] in line.array_windows::<2>() {
                hang(*a, *b, &mut cables);
            }
        }
        for pylon in pylons {
            commands
                .spawn((Name::new("Pylon"), part(), pylon))
                .with_children(|parent| {
                    try_attach_blender_override(parent, &overrides, ModelSlot::Pylon);
                });
        }
    }
    if cables.is_empty() {
        return;
    }
    let mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::LineList,
        bevy::asset::RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, cables);
    commands.spawn((
        Name::new("Power cables"),
        part(),
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.11, 0.13),
            unlit: true,
            ..default()
        })),
    ));
}

/// Cable between two hooks: a shallow curve, as pairs of points.
fn hang(a: Vec3, b: Vec3, out: &mut Vec<[f32; 3]>) {
    const PIECES: usize = 6;
    let sag = a.distance(b) * 0.05;
    let at = |i: usize| {
        let t = i as f32 / PIECES as f32;
        a.lerp(b, t) - Vec3::Z * (sag * 4.0 * t * (1.0 - t))
    };
    for i in 0..PIECES {
        out.push(at(i).to_array());
        out.push(at(i + 1).to_array());
    }
}

/// Goes through the parts only when the view or the zoom step changes, or when
/// some were just built.
fn show_network(
    view: Res<State<MapView>>,
    cameras: Query<(&MapCamera, &OrbitCamera)>,
    built: Query<(), Added<NetworkPart>>,
    mut parts: Query<(&NetworkPart, &mut Visibility)>,
    mut last: Local<Option<(bool, usize)>>,
) {
    const STEPS: [f32; 3] = [POWER_FROM, LOCAL_ROADS_FROM, MAIN_ROADS_FROM];
    let Ok((map, orbit)) = cameras.single() else {
        return;
    };
    let on_map = **view == MapView::Map;
    let height = if on_map {
        map.height
    } else {
        globe_visible_height(orbit.distance)
    };
    let now = Some((on_map, STEPS.iter().filter(|from| height <= **from).count()));
    if *last == now && built.is_empty() {
        return;
    }
    *last = now;
    for (part, mut visibility) in &mut parts {
        visibility.set_if_neq(if part.on_map == on_map && height <= part.from {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::countries::load_countries;
    use crate::economy::{economy_for, world_isos};

    #[test]
    fn a_road_goes_around_the_water_and_keeps_its_ends() {
        // A gulf between the two cities, open to the south.
        let land = |p: Vec2| (!(p.x > 0.8 && p.x < 1.4 && p.y < 1.0)).then_some(1.0);
        let (from, to) = (Vec2::ZERO, Vec2::new(2.2, 0.0));
        let path = road_path(from, to, land).expect("a way around");
        assert_eq!((path[0], path[path.len() - 1]), (from, to));
        assert!(path.iter().any(|p| p.y > 0.9), "crosses the gulf");
        let island = |p: Vec2| (p.x < 1.0 || p.x > 1.5).then_some(1.0);
        assert!(road_path(from, to, island).is_none());
    }

    #[test]
    fn cities_are_joined_once_and_islands_are_left_out() {
        let places = [0.0, 1.0, 2.0, 9.0].map(|x| Vec2::new(x, 0.0));
        let roads = connect(&places, |a, b| (a != 3 && b != 3).then_some(()));
        let pairs: Vec<_> = roads.iter().map(|(a, b, ())| (*a, *b)).collect();
        assert_eq!(pairs, [(0, 1), (1, 2)]);
    }

    #[test]
    fn italian_roads_join_the_peninsula_and_cross_rivers() {
        let provinces = crate::map::load_provinces().expect("admin1");
        let land = CountryLandIndex::from_shapes(&load_countries().expect("countries"));
        let cities = WorldCities::build(&provinces);
        let (places, main) = road_places(&cities, "380");
        assert_eq!(places.len(), main);
        let cost = |p: Vec2| {
            land.contains_point("380", f64::from(p.x), f64::from(p.y))
                .then_some(1.0)
        };
        let roads = connect(&places, |a, b| road_path(places[a], places[b], cost));
        // Rome, Milan, Turin and Naples; Palermo is on an island.
        assert_eq!(roads.len(), 3);
        let bridges: usize = roads
            .iter()
            .map(|(_, _, path)| rivers::crossings(path).len())
            .sum();
        assert!(bridges > 0);
    }

    /// Prints the slowest country: run with `--ignored --nocapture`.
    #[test]
    #[ignore = "a measure, not a check"]
    fn time_the_roads_of_every_country() {
        let provinces = crate::map::load_provinces().expect("admin1");
        let land = CountryLandIndex::from_shapes(&load_countries().expect("countries"));
        let mut cities = WorldCities::build(&provinces);
        let mut times: Vec<(u128, &str, usize)> = world_isos()
            .map(|iso| {
                let mut nation = economy_for(iso).expect(iso);
                nation.sector_boost = [0.6; 3];
                let towns = cities.grown_towns(&nation, Some(&land));
                let towns = towns.into_iter().map(|(town, _)| town.clone()).collect();
                cities.grown = towns;
                let (places, _) = road_places(&cities, iso);
                let started = std::time::Instant::now();
                let roads = connect(&places, |a, b| {
                    road_path(places[a], places[b], |p| {
                        land.contains_point(iso, f64::from(p.x), f64::from(p.y))
                            .then_some(1.0)
                    })
                });
                (started.elapsed().as_millis(), iso, roads.len())
            })
            .collect();
        times.sort_by(|a, b| b.cmp(a));
        println!("{:?}", &times[..8]);
    }

    #[test]
    fn power_lines_stop_at_the_open_sea() {
        let (plant, node) = (Vec2::ZERO, Vec2::X * 4.0);
        let strait = |p: Vec2| !(1.0..1.2).contains(&p.x);
        assert_eq!(overland_end(plant, node, strait), node);
        let island = |p: Vec2| !(1.0..3.0).contains(&p.x);
        let end = overland_end(plant, node, island);
        assert!(end.x > 0.85 && end.x < 1.0, "{end}");
    }

    #[test]
    fn short_lines_have_few_pylons_and_keep_off_the_road() {
        for (distance, count) in [(0.4, 1), (0.95, 3), (20.0, MAX_PYLONS)] {
            let node = Vec2::X * distance;
            let free = pylon_places(Vec2::ZERO, node, &[]);
            assert_eq!(free.len(), count);
            assert!(free.iter().all(|p| p.y == 0.0), "no reason to bow");
            let road = vec![(0..=400).map(|i| node * (i as f32 / 400.0)).collect()];
            let beside = pylon_places(Vec2::ZERO, node, &road);
            assert!(beside.iter().all(|p| p.y.abs() > 0.03), "{beside:?}");
        }
    }
}
