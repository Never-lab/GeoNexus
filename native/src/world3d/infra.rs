//! Block 1: Physical 3D infrastructure (power plants, AI Super-Data Centers),
//! illuminated 3D capital/hub skylines (with live blackout response), and live
//! 3D maritime & air traffic on the 2.5D flat map.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, PoisonError};

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

use crate::camera::MapCamera;
use crate::cities::WorldCities;
use crate::countries::{lat_lon_to_vec3, CountryLandIndex, GlobeSurface, MapSurface, Nation};
use crate::economy::{Hub, HubKind, NationEconomy};
use crate::game::{
    sim_days, ClockSpeed, GameClock, GameSpeed, GlobePresentation, IconTempo, MapView,
};
use crate::globe::{PlayerPlant, PlayerPlants};
use crate::map::flat_project;
use crate::nexus::NexusState;
use crate::sea::sea_path;
use crate::settings::GameSettings;
use crate::ui::vec3_to_lat_lon;
use crate::vfx_smoke::{BillboardVfx, VolumetricVfxAssets};
use crate::world3d::military::{TrailKind, TrailParticle, WarFrontEntity};
use crate::world3d::models::{
    spawn_ai_datacenter_children, spawn_airliner_children, spawn_city_skyline_children,
    spawn_cruise_ship_children, spawn_flat_cargo_children, spawn_plant_children,
    spawn_tanker_children, spawn_yacht_children, try_attach_blender_override,
    BlenderModelOverrides, ModelSlot, PulseGlow, RadarSweep, RisingPuff, SpinningRotor,
    World3dPalette,
};
use crate::world3d::particles::emit_trail;
use crate::world3d::settlements::{settlements, spawn_settlements};
use crate::world3d::{
    building_ground_z, fingerprint, globe_surface_transform, map_building_transform, map_size,
    map_unit_scale, near_scale,
};

#[derive(Resource, Default)]
pub(crate) struct MapInfraSync {
    key: Option<u64>,
    last_height: f32,
}

#[derive(Resource, Default)]
pub(crate) struct CitySkylineSync {
    key: Option<u64>,
}

#[derive(Resource, Default)]
pub(crate) struct MapTrafficSync {
    key: Option<u64>,
}

#[derive(Resource, Default)]
pub(crate) struct GlobalOceanSync {
    key: Option<GlobePresentation>,
}

/// Distinct real-world civilian maritime vessel classes populating all global
/// oceans (Mediterranean, Atlantic, Caribbean, Indian, Pacific, Fjords).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OceanVesselKind {
    CruiseLiner,
    SuperTanker,
    CargoShip,
    Yacht,
}

#[derive(Component)]
pub(crate) struct WorldOceanShip {
    waypoints_latlon: Vec<(f32, f32)>,
    waypoints_flat: Vec<Vec2>,
    cumulative_flat: Vec<f32>,
    total_len_flat: f32,
    phase: f32,
    speed: f32,
    wake_timer: f32,
    base_scale: f32,
    on_globe: bool,
}

/// Tag for 3D infrastructure miniatures on the 2.5D flat map that scale cleanly
/// with `MapCamera.height`.
#[derive(Component)]
pub(crate) struct MapInfraRoot {
    pub base_scale: f32,
}

/// Small kinds, not drawn when more than these degrees fit in the window.
#[derive(Component)]
pub(crate) struct HiddenAbove(pub f32);

/// Tag for 3D infrastructure miniatures on the 3D globe (e.g. AI Data Centers).
#[derive(Component)]
pub(crate) struct GlobeInfraRoot;

#[derive(Component)]
pub(crate) struct CitySkylineRoot;

#[derive(Component)]
pub(crate) struct MapTradeRibbon;

#[derive(Component)]
pub(crate) struct FlatTradeShip {
    waypoints: Vec<Vec2>,
    cumulative: Vec<f32>,
    total_len: f32,
    phase: f32,
    speed: f32,
    wake_timer: f32,
    /// One of `map_size`.
    size: f32,
}

#[derive(Component)]
pub(crate) struct FlatTradePlane {
    from: Vec2,
    to: Vec2,
    phase: f32,
    speed: f32,
    peak_z: f32,
    wake_timer: f32,
}

fn flat_view_visible(view: MapView) -> Visibility {
    if view == MapView::Map {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

fn globe_view_visible(view: MapView) -> Visibility {
    if view == MapView::Globe {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

/// Final map position of every site of a nation, in order: each one keeps clear
/// of the cities and of the sites before it. Markers and 3D models must pass the
/// same list (plants first, then data centers) to stay aligned.
///
/// The overlays ask every frame and the search costs milliseconds on a large
/// country, so the last answers are kept until the list of sites changes.
///
/// The flag marks the dams: they choose first and only move along their river.
pub(crate) fn separate_sites(
    iso_num: &str,
    raw: impl IntoIterator<Item = (f32, f32, bool)>,
    cities: Option<&WorldCities>,
    land_index: Option<&crate::countries::CountryLandIndex>,
) -> Vec<(f32, f32)> {
    type Key = (String, bool, bool, Vec<(u32, u32, bool)>);
    type Answers = Vec<(Key, Vec<(f32, f32)>)>;
    static LAST: Mutex<Answers> = Mutex::new(Vec::new());
    const KEPT: usize = 4;

    let raw: Vec<(f32, f32, bool)> = raw.into_iter().collect();
    let key: Key = (
        iso_num.to_owned(),
        cities.is_some(),
        land_index.is_some(),
        raw.iter()
            .map(|(lat, lon, dam)| (lat.to_bits(), lon.to_bits(), *dam))
            .collect(),
    );
    let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, sites)) = last.iter().find(|(k, _)| *k == key) {
        return sites.clone();
    }
    let mut taken = Vec::new();
    let dams: Vec<Option<(f32, f32)>> = raw
        .iter()
        .map(|&(lat, lon, dam)| {
            let site = dam.then(|| dam_site(iso_num, lat, lon, cities, land_index, &taken))?;
            taken.extend(site);
            site
        })
        .collect();
    let mut placed = Vec::new();
    for (&(lat, lon, _), dam) in raw.iter().zip(dams) {
        placed.push(dam.unwrap_or_else(|| {
            let site = separate_plant_from_cities(iso_num, lat, lon, cities, land_index, &taken);
            taken.push(site);
            site
        }));
    }
    if last.len() >= KEPT {
        last.remove(0);
    }
    last.push((key, placed.clone()));
    placed
}

/// Where the model of a dam stands: on its river, moved along the water only as
/// much as needed not to sink into a city or another site. `None` for the dams
/// of older saves that are not on a river: they follow the common rule.
fn dam_site(
    iso_num: &str,
    lat: f32,
    lon: f32,
    cities: Option<&WorldCities>,
    land_index: Option<&crate::countries::CountryLandIndex>,
    taken: &[(f32, f32)],
) -> Option<(f32, f32)> {
    const ON_RIVER_KM: f32 = 3.0;
    const ALONG_KM: f32 = 120.0;
    const CLEAR_DEG: f32 = 0.35;
    let on_river = crate::rivers::nearest_river(lat, lon, ON_RIVER_KM, |_, _| true)?;
    let clear = |la: f32, lo: f32| {
        let far = |lat: f32, lon: f32| (lat - la).hypot(lon - lo) >= CLEAR_DEG;
        taken.iter().all(|&(lat, lon)| far(lat, lon))
            && cities.is_none_or(|cities| {
                cities
                    .cities
                    .iter()
                    .all(|c| c.iso_num != iso_num || far(c.lat, c.lon))
            })
    };
    if clear(lat, lon) {
        return Some((lat, lon));
    }
    let moved = crate::rivers::nearest_river(lat, lon, ALONG_KM, |la, lo| {
        clear(la, lo)
            && land_index
                .is_none_or(|land| land.contains_point(iso_num, f64::from(lo), f64::from(la)))
    });
    Some(moved.unwrap_or(on_river))
}

/// Keeps a 3D power plant cleanly separated from any nearby city skyline center
/// (e.g. so Rome's gas plant never spawns inside Rome's skyscrapers) and from the
/// `taken` sites, while staying strictly on valid national land.
pub(crate) fn separate_plant_from_cities(
    iso_num: &str,
    lat: f32,
    lon: f32,
    cities: Option<&WorldCities>,
    land_index: Option<&crate::countries::CountryLandIndex>,
    taken: &[(f32, f32)],
) -> (f32, f32) {
    let Some(cities) = cities else {
        return (lat, lon);
    };
    const MIN_SEP_DEG: f32 = 0.50;
    let too_close = |la: f32, lo: f32| {
        let near = |lat: f32, lon: f32| (lat - la).hypot(lon - lo) < MIN_SEP_DEG;
        cities
            .cities
            .iter()
            .any(|c| c.iso_num == iso_num && near(c.lat, c.lon))
            || taken.iter().any(|&(lat, lon)| near(lat, lon))
    };
    // Models are rigid 1x1 pads: on a slope the mountain would bury half of
    // them, on the coast they would hang over the sea.
    let ground_step = |la: f32, lo: f32| {
        const HALF_PAD_DEG: f32 = 0.20;
        let center = crate::terrain::flat_surface_z(la, lo);
        let p = flat_project(f64::from(lo), f64::from(la));
        let peak = crate::terrain::flat_footprint_max_z_xy(p.x, p.y, HALF_PAD_DEG);
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .iter()
            .map(|(dy, dx)| {
                let (la, lo) = (la + dy * HALF_PAD_DEG, lo + dx * HALF_PAD_DEG);
                let on_land = land_index
                    .is_none_or(|idx| idx.contains_point(iso_num, f64::from(lo), f64::from(la)));
                if on_land {
                    (crate::terrain::flat_surface_z(la, lo) - center).abs()
                } else {
                    OVER_SEA
                }
            })
            // A knoll between the corners would lift the whole pad.
            .fold(peak - center, f32::max)
    };
    const MAX_STEP: f32 = 0.06;
    /// Steeper than any mountain: a slope is still better than the open sea.
    const OVER_SEA: f32 = 10.0;
    // (step, site): the flattest one seen so far.
    let mut best = (!too_close(lat, lon)).then(|| (ground_step(lat, lon), (lat, lon)));
    for radius in [0.55_f32, 0.85, 1.15, 1.50, 2.0] {
        for step in 0..16 {
            if let Some((flatness, site)) = best {
                if flatness <= MAX_STEP {
                    return site;
                }
            }
            let a = (step as f32 / 16.0) * TAU + 0.35;
            let cand_lat = (lat + a.sin() * radius).clamp(-82.0, 82.0);
            let cand_lon = lon + a.cos() * radius * 1.18;
            let on_land = land_index.is_none_or(|idx| {
                idx.contains_point(iso_num, f64::from(cand_lon), f64::from(cand_lat))
            });
            if !on_land || too_close(cand_lat, cand_lon) {
                continue;
            }
            let flatness = ground_step(cand_lat, cand_lon);
            if best.is_none_or(|(least, _)| flatness < least) {
                best = Some((flatness, (cand_lat, cand_lon)));
            }
        }
    }
    best.map_or((lat, lon), |(_, site)| site)
}

/// Keeps physical 3D power plants (2.5D map) and Sovereign AI Super-Data
/// Centers (2.5D map + 3D globe) synchronized with simulation state.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn sync_map_infrastructure(
    mut commands: Commands,
    view: Res<State<MapView>>,
    palette: Res<World3dPalette>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    overrides: Res<BlenderModelOverrides>,
    nexus: Res<NexusState>,
    cities: Option<Res<WorldCities>>,
    land_index: Option<Res<crate::countries::CountryLandIndex>>,
    player_plants: Res<PlayerPlants>,
    cameras: Query<&MapCamera>,
    // Front-line tanks share `MapInfraRoot` for zoom scaling but belong to
    // `sync_war_front_units`: despawning them here would empty the fronts.
    existing_map: Query<
        Entity,
        (
            With<MapInfraRoot>,
            Without<CitySkylineRoot>,
            Without<WarFrontEntity>,
        ),
    >,
    existing_globe: Query<Entity, With<GlobeInfraRoot>>,
    mut sync: ResMut<MapInfraSync>,
    player: Res<crate::economy::PlayerNation>,
) {
    let p_iso = player.iso();
    // Show ONLY the player's own energy plants (never foreign nations' plants).

    // Compact deterministic fingerprint so entities are rebuilt only on actual changes.
    let plants = &player_plants.shown;
    let mut hasher = DefaultHasher::new();
    (p_iso, plants.len()).hash(&mut hasher);
    for p in plants {
        let under_construction = p.plant.build_days_left > 0;
        (p.plant.kind.index(), under_construction).hash(&mut hasher);
        (p.lat.to_bits(), p.lon.to_bits()).hash(&mut hasher);
    }
    for dc in &nexus.ai_datacenters {
        (&dc.region, dc.active, dc.build_days_left > 0).hash(&mut hasher);
        (dc.lat.to_bits(), dc.lon.to_bits()).hash(&mut hasher);
    }
    let key = Some(hasher.finish());
    if key == sync.key {
        return;
    }
    sync.key = key;

    for e in &existing_map {
        commands.entity(e).despawn();
    }
    for e in &existing_globe {
        commands.entity(e).despawn();
    }

    let map_h = cameras.iter().next().map_or(48.0, |c| c.height);
    let map_vis = flat_view_visible(**view);
    let globe_vis = globe_view_visible(**view);

    // 1. Spawn subtle, compact 3D power plants ONLY for the player's own nation,
    // capped to at most 1 representative miniature per regional cell (max 10 total).
    let raw_sites = plants.iter().map(PlayerPlant::site);
    let sites = separate_sites(
        p_iso,
        raw_sites.chain(
            nexus
                .ai_datacenters
                .iter()
                .map(|dc| (dc.lat, dc.lon, false)),
        ),
        cities.as_deref(),
        land_index.as_deref(),
    );
    let (plant_sites, ai_sites) = sites.split_at(plants.len());
    let base_scale = map_size::PLANT;
    let s = map_unit_scale(map_h, base_scale);
    for (idx, PlayerPlant { plant, .. }) in plants.iter().enumerate() {
        let (lat, lon) = plant_sites[idx];
        // Fronts face the camera (south) with a slight variation: a full
        // spin showed wind rotors edge-on and dams from behind.
        let heading = (idx % 3) as f32 * 0.3 - 0.3;
        let foot_r = (s * 0.56).clamp(0.08, 0.70);
        commands
            .spawn((
                Name::new(format!("MapPlant3D {}", plant.kind.key())),
                MapSurface,
                MapInfraRoot { base_scale },
                map_vis,
                map_building_transform(lat, lon, foot_r, 0.025, s, heading),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_plant_children(
                    parent,
                    &palette,
                    volumetric.as_deref(),
                    &overrides,
                    plant.kind,
                    plant.build_days_left > 0,
                    idx as f32 * 1.13,
                );
            });
    }

    // 2. Spawn physical 3D Sovereign AI Super-Data Centers on BOTH 2.5D map and 3D globe!
    let ai_map_base = map_size::PLANT;
    let ai_map_scale = map_unit_scale(map_h, ai_map_base);
    let ai_foot_r = (ai_map_scale * 0.54).clamp(0.08, 0.70);
    for (idx, dc) in nexus.ai_datacenters.iter().enumerate() {
        let (dc_lat, dc_lon) = ai_sites[idx];
        let under = dc.build_days_left > 0;
        let seed = idx as f32 * 1.37;
        commands
            .spawn((
                Name::new(format!("MapAiDataCenter3D {}", dc.region)),
                MapSurface,
                MapInfraRoot {
                    base_scale: ai_map_base,
                },
                map_vis,
                map_building_transform(dc_lat, dc_lon, ai_foot_r, 0.028, ai_map_scale, 0.25),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_ai_datacenter_children(parent, &palette, &overrides, dc.active, under, seed);
            });

        commands
            .spawn((
                Name::new(format!("GlobeAiDataCenter3D {}", dc.region)),
                GlobeSurface,
                GlobeInfraRoot,
                globe_vis,
                globe_surface_transform(dc.lat, dc.lon, 0.016, 0.026, 0.25),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_ai_datacenter_children(parent, &palette, &overrides, dc.active, under, seed);
            });
    }
}

/// Spawns illuminated 3D City Skylines for major world capitals + player hubs
/// on the 2.5D map, switching window glow to blackout red-amber during grid deficits.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_city_skylines(
    mut commands: Commands,
    view: Res<State<MapView>>,
    palette: Res<World3dPalette>,
    overrides: Res<BlenderModelOverrides>,
    cities: Option<ResMut<WorldCities>>,
    nations: Query<(&Nation, &NationEconomy)>,
    cameras: Query<&MapCamera>,
    existing: Query<Entity, With<CitySkylineRoot>>,
    land_index: Option<Res<CountryLandIndex>>,
    player_plants: Res<PlayerPlants>,
    nexus: Res<NexusState>,
    mut sync: ResMut<CitySkylineSync>,
    player: Res<crate::economy::PlayerNation>,
) {
    let p_iso = player.iso();
    let Some(mut cities) = cities else {
        return;
    };
    let Some((_, player)) = nations.iter().find(|(n, _)| n.iso_num == p_iso) else {
        return;
    };
    let blackout = player.energy_reserve_ratio < 0.96;
    let gdp_tier = ((player.gdp_b / 400.0).floor() as i32).clamp(1, 20);
    // Foreign capitals go dark too: their blackout must trigger a refresh.
    // A sum, so the order of the query does not matter.
    let dark = nations
        .iter()
        .filter(|(_, eco)| eco.energy_reserve_ratio < 0.96)
        .fold(0u64, |sum, (nation, _)| {
            sum.wrapping_add(fingerprint(&nation.iso_num))
        });
    let urban = fingerprint(&(player.urban_steps(), player.hubs_key()));
    // Towns make room for the plants.
    let raw_sites = player_plants.shown.iter().map(PlayerPlant::site).chain(
        nexus
            .ai_datacenters
            .iter()
            .map(|dc| (dc.lat, dc.lon, false)),
    );
    let plants = raw_sites.clone().fold(0u64, |sum, (lat, lon, _)| {
        sum.wrapping_add(fingerprint(&(lat.to_bits(), lon.to_bits())))
    });
    let key = Some(fingerprint(&(
        p_iso,
        blackout,
        gdp_tier,
        cities.cities.len(),
        dark,
        urban,
        plants,
    )));
    if key == sync.key {
        return;
    }
    sync.key = key;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let map_h = cameras.iter().next().map_or(48.0, |c| c.height);
    let vis = flat_view_visible(**view);

    for city in &cities.cities {
        let is_player = city.iso_num == p_iso;
        if !(is_player || (city.is_capital && city.tier == 1)) {
            continue;
        }
        let nation_eco = nations
            .iter()
            .find(|(n, _)| n.iso_num == city.iso_num)
            .map(|(_, e)| e);
        let gdp_b = nation_eco.map_or(500.0, |e| e.gdp_b);
        let nation_blackout = nation_eco.is_some_and(|e| e.energy_reserve_ratio < 0.96);
        let height_mult = (0.65 + (gdp_b.log10() as f32 - 2.0).max(0.0) * 0.35).clamp(0.65, 1.45)
            * if city.is_capital { 1.12 } else { 0.85 };
        let base_scale = if city.is_capital {
            map_size::CAPITAL
        } else {
            map_size::CITY
        };
        let s = map_unit_scale(map_h, base_scale);
        let city_foot_r = (s * 0.52).clamp(0.08, 0.70);
        commands
            .spawn((
                Name::new(format!("CitySkyline3D {}", city.name)),
                MapSurface,
                MapInfraRoot { base_scale },
                CitySkylineRoot,
                vis,
                map_building_transform(city.lat, city.lon, city_foot_r, 0.022, s, 0.0),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_city_skyline_children(
                    parent,
                    &palette,
                    &overrides,
                    height_mult,
                    nation_blackout,
                );
            });
    }

    let list = settlements(player, &cities, land_index.as_deref());
    if list.is_empty() {
        cities.grown.clear();
        return;
    }
    let taken = separate_sites(p_iso, raw_sites, Some(&cities), land_index.as_deref());
    let grown = spawn_settlements(
        &mut commands,
        p_iso,
        &list,
        &cities,
        land_index.as_deref(),
        taken,
        &palette,
        &overrides,
        map_h,
        vis,
        blackout,
    );
    cities.grown = grown;
}

/// Fishing boats are specks from higher up.
const FISHING_BOATS_BELOW: f32 = 24.0;

/// Side of a port, in degrees on the flat map.
const PORT_SCALE: f32 = 0.55;

/// Land under a point of the flat map.
pub(crate) fn map_land(land: &CountryLandIndex, point: Vec2) -> bool {
    let lat = crate::map::inverse_miller_y(f64::from(point.y));
    land.is_any_land(f64::from(point.x), lat)
}

/// Berth of a port near `anchor` as (site, heading), both on the plane of the
/// map, which stretches the latitudes: the closest stretch of coast where the
/// back of the pad touches the land and the quay
/// (+Z of the model) looks at the open water.
fn port_site(anchor: Vec2, land: impl Fn(Vec2) -> bool) -> Option<(Vec2, f32)> {
    const BEARINGS: usize = 24;
    const STEP_DEG: f32 = 0.08;
    const RINGS: usize = 40;
    const HALF: f32 = PORT_SCALE * 0.5;
    /// How much of the pad goes under the coast, so that no water shows between.
    const OVERLAP: f32 = 0.055;
    let bearings = || (0..BEARINGS).map(|i| Vec2::from_angle(i as f32 / BEARINGS as f32 * TAU));
    let berth = |water: Vec2| {
        if land(water) {
            return None;
        }
        // Away from the land around: the direction of the open water.
        let away: Vec2 = bearings()
            .filter(|dir| land(water + *dir * HALF))
            .map(|dir| -dir)
            .sum();
        let seaward = away.try_normalize()?;
        // Step back until the coast, then let the pad lean on it.
        let shore = (0..=30)
            .map(|i| water - seaward * (i as f32 * 0.02))
            .find(|p| land(*p))?;
        let center = shore + seaward * (HALF - OVERLAP);
        let side = seaward.perp();
        let quay_floats = [-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().all(|x| {
            [0.0, 1.0]
                .into_iter()
                .all(|out| !land(center + (side * x + seaward * out) * HALF))
        });
        // Model +Z lies along map -Y.
        quay_floats.then(|| (center, seaward.to_angle() + FRAC_PI_2))
    };
    (0..RINGS)
        .find_map(|ring| bearings().find_map(|dir| berth(anchor + dir * (ring as f32 * STEP_DEG))))
}

/// Courses of the two fishing boats of a port, from the quay out to the open
/// water: none where the coast closes in front of it.
fn boat_courses(site: Vec2, heading: f32, land: impl Fn(Vec2) -> bool) -> Vec<Vec<Vec2>> {
    const STEP: f32 = 0.1;
    const SHORTEST: usize = 5;
    const LONGEST: usize = 14;
    let seaward = Vec2::from_angle(heading - FRAC_PI_2);
    [-0.9_f32, 0.9]
        .into_iter()
        .filter_map(|turn| {
            let dir = Vec2::from_angle(turn).rotate(seaward);
            let start = site + (seaward + dir) * (PORT_SCALE * 0.5);
            let at = |i: usize| start + dir * (i as f32 * STEP);
            let clear = (0..=LONGEST).take_while(|i| !land(at(*i))).count();
            (clear > SHORTEST).then(|| vec![start, at(clear - 1)])
        })
        .collect()
}

/// Builds a polyline mesh in the `z = 0.012` plane for subtle 2.5D trade/energy
/// sea lanes, splitting cleanly at any antimeridian wrap jump (> 180°).
fn flat_ribbon_mesh(points: &[Vec2], z: f32) -> Option<Mesh> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    for pair in points.windows(2) {
        if (pair[1].x - pair[0].x).abs() > 140.0 {
            continue;
        }
        positions.push([pair[0].x, pair[0].y, z]);
        positions.push([pair[1].x, pair[1].y, z]);
    }
    if positions.is_empty() {
        return None;
    }
    let mut mesh = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    Some(mesh)
}

/// Spawns live 3D cargo ships, 3D airliners, and
/// subtle 3D maritime/energy route lines on the 2.5D Flat Map.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_map_traffic(
    mut commands: Commands,
    view: Res<State<MapView>>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    land_index: Option<Res<CountryLandIndex>>,
    overrides: Res<BlenderModelOverrides>,
    nations: Query<(&Nation, &NationEconomy)>,
    cameras: Query<&MapCamera>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing_ships: Query<Entity, With<FlatTradeShip>>,
    existing_planes: Query<Entity, With<FlatTradePlane>>,
    existing_ribbons: Query<Entity, With<MapTradeRibbon>>,
    mut sync: ResMut<MapTrafficSync>,
    player: Res<crate::economy::PlayerNation>,
) {
    let p_iso = player.iso();
    let Some((_, player)) = nations.iter().find(|(n, _)| n.iso_num == p_iso) else {
        return;
    };
    let partners = player.partner_isos();
    let sea_z = crate::terrain::map_sea_z(*presentation);
    let key = Some(fingerprint(&(
        p_iso,
        *presentation as u8,
        partners,
        player.hubs_key(),
    )));
    if key == sync.key {
        return;
    }
    sync.key = key;

    for e in existing_ships
        .iter()
        .chain(existing_planes.iter())
        .chain(existing_ribbons.iter())
    {
        commands.entity(e).despawn();
    }

    let vis = flat_view_visible(**view);
    let map_h = cameras.iter().next().map_or(24.0, |c| c.height);
    let ship_scale = map_unit_scale(map_h, map_size::TRADE_SHIP);
    let plane_scale = map_unit_scale(map_h, map_size::AIRLINER);
    let capital = (player.lat as f32, player.lon as f32);
    let lane_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.46, 0.72, 0.88, 0.30),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    let mut port_built = false;
    let mut used_bearings: Vec<f32> = Vec::new();
    let hubs: Vec<&Hub> = player
        .hubs
        .iter()
        .filter(|hub| player.hub_is_open(hub))
        .collect();
    // The capital trades with every partner; each hub adds a route of its own.
    let routes = partners.iter().take(12).map(|iso| (iso, None)).chain(
        hubs.iter()
            .filter_map(|hub| Some((hub.partner_iso.as_ref()?, Some(*hub)))),
    );
    for (index, (partner_iso, hub)) in routes.enumerate() {
        let (sails, flies) = match hub.map(|hub| hub.kind) {
            None => (true, true),
            Some(kind) => (kind == HubKind::Port, kind == HubKind::Airport),
        };
        let origin = hub.map_or(capital, |hub| (hub.lat, hub.lon));
        let from_flat = flat_project(f64::from(origin.1), f64::from(origin.0));
        let Some((_, partner)) = nations.iter().find(|(n, _)| n.iso_num == *partner_iso) else {
            continue;
        };
        let to_flat = flat_project(partner.lon, partner.lat);
        let bearing = (to_flat.y - from_flat.y).atan2(to_flat.x - from_flat.x);
        // Prevent 5 cargo ships stacking bumper-to-bumper on the exact same sea lane:
        // allow at most one flat-map cargo vessel per ~22° coastal exit corridor.
        let crowded_corridor = hub.is_none()
            && used_bearings.iter().any(|&b| {
                let diff = (bearing - b + PI).rem_euclid(TAU) - PI;
                diff.abs() < 0.38
            });
        let from_dir = lat_lon_to_vec3(origin.0, origin.1, 1.0);
        let to_dir = lat_lon_to_vec3(partner.lat as f32, partner.lon as f32, 1.0);
        if sails && !crowded_corridor {
            if let Some(path) = sea_path(from_dir, to_dir) {
                if let (false, Some(land)) = (port_built && hub.is_none(), land_index.as_deref()) {
                    // An inland capital has its port where its lane starts.
                    let anchor = match hub {
                        Some(_) => Some(from_flat),
                        None => vec3_to_lat_lon(path.point_at(0.0).0)
                            .map(|(lat, lon)| flat_project(f64::from(lon), f64::from(lat))),
                    };
                    let berth = anchor.and_then(|at| port_site(at, |p| map_land(land, p)));
                    if let Some((site, heading)) = berth {
                        port_built |= hub.is_none();
                        // The camera looks from the south: a port behind the
                        // coast rises towards it, or the cliff would hide it.
                        let seaward = Vec2::from_angle(heading - FRAC_PI_2);
                        let shore = site - seaward * (PORT_SCALE * 0.5);
                        let cliff = crate::terrain::flat_surface_z_xy(shore.x, shore.y) - sea_z;
                        let port_z = sea_z + cliff.max(0.0) * seaward.y.max(0.0);
                        commands
                            .spawn((
                                Name::new("MapPort3D"),
                                MapSurface,
                                MapTradeRibbon,
                                vis,
                                Transform {
                                    translation: site.extend(port_z),
                                    rotation: Quat::from_rotation_z(heading)
                                        * Quat::from_rotation_x(FRAC_PI_2),
                                    scale: Vec3::splat(PORT_SCALE),
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|parent| {
                                try_attach_blender_override(parent, &overrides, ModelSlot::Port);
                            });
                        let courses = boat_courses(site, heading, |p| map_land(land, p));
                        for (number, waypoints) in courses.into_iter().enumerate() {
                            let total_len = waypoints[0].distance(waypoints[1]);
                            commands
                                .spawn((
                                    Name::new("MapFishingBoat3D"),
                                    MapSurface,
                                    vis,
                                    Transform::from_translation(waypoints[0].extend(sea_z + 0.020)),
                                    FlatTradeShip {
                                        cumulative: vec![0.0, total_len],
                                        waypoints,
                                        total_len,
                                        phase: number as f32 * 0.7,
                                        speed: 0.25 / total_len,
                                        wake_timer: number as f32 * 0.1,
                                        size: map_size::FISHING_BOAT,
                                    },
                                    Pickable::IGNORE,
                                ))
                                .with_children(|parent| {
                                    let slot = ModelSlot::FishingBoat;
                                    try_attach_blender_override(parent, &overrides, slot);
                                });
                        }
                    }
                }
                let mut pts: Vec<Vec2> = path
                    .points()
                    .iter()
                    .filter_map(|&dir| vec3_to_lat_lon(dir))
                    .map(|(lat, lon)| flat_project(f64::from(lon), f64::from(lat)))
                    .collect();
                // Avoid paths that leap across the ±180° antimeridian on the flat map.
                let wraps_seam = pts.windows(2).any(|w| (w[1].x - w[0].x).abs() > 140.0);
                if pts.len() >= 2 && !wraps_seam {
                    if hub.is_none() {
                        used_bearings.push(bearing);
                    }
                    if let Some(ribbon) = flat_ribbon_mesh(&pts, sea_z + 0.012) {
                        commands.spawn((
                            Name::new(format!("MapSeaLane {partner_iso}")),
                            MapSurface,
                            MapTradeRibbon,
                            vis,
                            Mesh3d(meshes.add(ribbon)),
                            MeshMaterial3d(lane_mat.clone()),
                            Pickable::IGNORE,
                        ));
                    }
                    let mut cumulative = Vec::with_capacity(pts.len());
                    cumulative.push(0.0);
                    let mut total = 0.0f32;
                    for w in pts.windows(2) {
                        total += w[0].distance(w[1]);
                        cumulative.push(total);
                    }
                    if total > 1.5 {
                        let speed = 0.018 + (index % 3) as f32 * 0.004;
                        let phase_init = (0.18 + index as f32 * 0.31) % 0.92;
                        let start = pts[0];
                        commands
                            .spawn((
                                Name::new(format!("MapCargoShip3D {partner_iso}")),
                                MapSurface,
                                vis,
                                Transform::from_xyz(start.x, start.y, sea_z + 0.020)
                                    .with_scale(Vec3::splat(ship_scale)),
                                FlatTradeShip {
                                    waypoints: std::mem::take(&mut pts),
                                    cumulative,
                                    total_len: total,
                                    phase: phase_init,
                                    speed,
                                    wake_timer: (index as f32) * 0.05,
                                    size: map_size::TRADE_SHIP,
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|parent| {
                                spawn_flat_cargo_children(parent, &palette, &overrides);
                            });
                    }
                }
            }
        }

        // Partner air route? Spawn a clearly visible 3D airliner flying a graceful arc!
        let flat_dist = from_flat.distance(to_flat);
        if flies
            && flat_dist > if hub.is_some() { 2.0 } else { 8.0 }
            && (to_flat.x - from_flat.x).abs() < 155.0
        {
            let phase_init = ((index as f32) * 0.37 + 0.15) % 1.0;
            commands
                .spawn((
                    Name::new(format!("MapAirliner3D {partner_iso}")),
                    MapSurface,
                    vis,
                    Transform::from_xyz(from_flat.x, from_flat.y, 0.45)
                        .with_scale(Vec3::splat(plane_scale)),
                    FlatTradePlane {
                        from: from_flat,
                        to: to_flat,
                        phase: phase_init,
                        speed: 0.045 + (index % 3) as f32 * 0.008,
                        peak_z: (flat_dist * 0.05).clamp(1.0, 3.6),
                        wake_timer: (index as f32) * 0.04,
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_airliner_children(parent, &palette, &overrides);
                });
        }
    }

    // Global commercial airliner corridors across all continents so world skies
    // feel richly populated with clearly visible civilian air traffic!
    const GLOBAL_AIR_CORRIDORS: [((f64, f64), (f64, f64)); 30] = [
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
    for (g_idx, &((lat_a, lon_a), (lat_b, lon_b))) in GLOBAL_AIR_CORRIDORS.iter().enumerate() {
        let a = flat_project(lon_a, lat_a);
        let b = flat_project(lon_b, lat_b);
        let dist = a.distance(b);
        // 2 staggered jets on long intercontinental corridors, 1 on regional routes
        let plane_count = if dist > 42.0 { 2usize } else { 1usize };
        for p_idx in 0..plane_count {
            let phase_init = ((g_idx as f32) * 0.29 + (p_idx as f32) * 1.0 + 0.11) % 2.0;
            commands
                .spawn((
                    Name::new(format!("GlobalAirliner3D {g_idx}_{p_idx}")),
                    MapSurface,
                    vis,
                    Transform::from_xyz(a.x, a.y, 0.55).with_scale(Vec3::splat(plane_scale)),
                    FlatTradePlane {
                        from: a,
                        to: b,
                        phase: phase_init,
                        speed: (0.036 * (38.0 / dist.max(14.0))).clamp(0.016, 0.055),
                        peak_z: (dist * 0.045).clamp(1.1, 3.8),
                        wake_timer: ((g_idx + p_idx) as f32) * 0.03,
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_airliner_children(parent, &palette, &overrides);
                });
        }
    }
}

fn sample_polyline(pts: &[Vec2], cum: &[f32], total: f32, u: f32) -> (Vec2, Vec2) {
    let target = u.clamp(0.0, 1.0) * total;
    for i in 1..cum.len() {
        if cum[i] >= target || i + 1 == cum.len() {
            let seg_len = (cum[i] - cum[i - 1]).max(1e-5);
            let frac = ((target - cum[i - 1]) / seg_len).clamp(0.0, 1.0);
            let pos = pts[i - 1].lerp(pts[i], frac);
            let dir = (pts[i] - pts[i - 1]).normalize_or(Vec2::X);
            return (pos, dir);
        }
    }
    (pts[0], Vec2::X)
}

/// Advances 3D cargo ships and airliners across the 2.5D flat map, spawning
/// live trailing sea-foam wakes behind vessels and soft contrails behind jets.
#[allow(clippy::too_many_arguments)]
pub(crate) fn animate_map_traffic(
    mut commands: Commands,
    time: Res<Time>,
    view: Res<State<MapView>>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    clock: Res<GameClock>,
    time_speed: Res<ClockSpeed>,
    mut tempo: Local<IconTempo>,
    mut last_tempo: Local<Option<f32>>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<&MapCamera>,
    mut ships: Query<(&mut FlatTradeShip, &mut Transform), Without<FlatTradePlane>>,
    mut planes: Query<(&mut FlatTradePlane, &mut Transform), Without<FlatTradeShip>>,
) {
    if *view != MapView::Map {
        return;
    }
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let map_h = cameras.iter().next().map_or(24.0, |c| c.height);
    let plane_scale = map_unit_scale(map_h, map_size::AIRLINER);
    let now_sim = sim_days(&clock, &time_speed);
    let cur_tempo = if reduced {
        tempo.freeze(now_sim)
    } else {
        tempo.advance(now_sim, time_speed.speed)
    } as f32;
    let delta_days = match *last_tempo {
        Some(prev) => (cur_tempo - prev).clamp(0.0, 2.0),
        None => 0.0,
    };
    *last_tempo = Some(cur_tempo);

    let dt = time.delta_secs();
    let speed_factor = if reduced {
        0.0
    } else if time_speed.speed == GameSpeed::Paused {
        // Gentle ambient motion while paused so the War Room still feels alive.
        0.18 * dt
    } else {
        (delta_days * 0.85).max(0.18 * dt)
    };

    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    let sea_z = crate::terrain::map_sea_z(*presentation);

    for (mut ship, mut tf) in &mut ships {
        let above = if ship.size < map_size::AIRLINER {
            FISHING_BOATS_BELOW
        } else {
            f32::INFINITY
        };
        let ship_scale = near_scale(map_h, ship.size, above);
        ship.phase = (ship.phase + speed_factor * ship.speed).rem_euclid(2.0);
        let raw_u = if ship.phase <= 1.0 {
            ship.phase
        } else {
            2.0 - ship.phase
        };
        let reverse = ship.phase > 1.0;
        // Keep vessels strictly offshore in open sea (never beaching onto coastal capitals).
        let u = 0.06 + raw_u * 0.88;
        let (pos, mut dir) = sample_polyline(&ship.waypoints, &ship.cumulative, ship.total_len, u);
        if reverse {
            dir = -dir;
        }
        // Local -Z is ship bow after y_up_to_z_up: align -Z with (dir.x, dir.y)
        let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
        tf.translation = Vec3::new(pos.x, pos.y, sea_z + 0.020);
        tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
        tf.scale = Vec3::splat(ship_scale);

        if speed_factor > 0.0 {
            ship.wake_timer += dt;
            if ship.wake_timer >= 0.22 {
                ship.wake_timer = 0.0;
                let stern = pos - dir * (ship_scale * 0.48);
                commands.queue(emit_trail(
                    &palette,
                    Transform::from_xyz(stern.x, stern.y, sea_z + 0.013)
                        .with_rotation(y_up_to_z_up)
                        .with_scale(Vec3::splat(ship_scale * 0.28)),
                    TrailParticle {
                        kind: TrailKind::Wake,
                        view: MapView::Map,
                        elapsed: 0.0,
                        duration: 1.5,
                        start_scale: ship_scale * 0.26,
                        peak_scale: ship_scale * 0.72,
                    },
                ));
            }
        }
    }

    for (mut plane, mut tf) in &mut planes {
        plane.phase = (plane.phase + speed_factor * plane.speed).rem_euclid(2.0);
        let (u, reverse) = if plane.phase <= 1.0 {
            (plane.phase, false)
        } else {
            (2.0 - plane.phase, true)
        };
        let pos = plane.from.lerp(plane.to, u);
        let z = 0.72 + (u * PI).sin() * plane.peak_z;
        let mut dir = (plane.to - plane.from).normalize_or(Vec2::X);
        if reverse {
            dir = -dir;
        }
        let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
        tf.translation = Vec3::new(pos.x, pos.y, z);
        tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
        tf.scale = Vec3::splat(plane_scale);

        if speed_factor > 0.0 {
            plane.wake_timer += dt;
            if plane.wake_timer >= 0.16 {
                plane.wake_timer = 0.0;
                let tail = pos - dir * (plane_scale * 0.44);
                commands.queue(emit_trail(
                    &palette,
                    Transform::from_xyz(tail.x, tail.y, z - 0.02)
                        .with_rotation(y_up_to_z_up)
                        .with_scale(Vec3::splat(plane_scale * 0.16)),
                    TrailParticle {
                        kind: TrailKind::Contrail,
                        view: MapView::Map,
                        elapsed: 0.0,
                        duration: 1.15,
                        start_scale: plane_scale * 0.14,
                        peak_scale: plane_scale * 0.44,
                    },
                ));
            }
        }
    }
}

/// Animates wind turbine blades, rising steam/smoke puffs, pulsing AI/radar
/// rings, rotating construction gantries, and responsive 2.5D miniature scale.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn animate_world3d_parts(
    time: Res<Time>,
    view: Res<State<MapView>>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<&MapCamera>,
    mut sync: ResMut<MapInfraSync>,
    mut rotors: Query<
        (&SpinningRotor, &mut Transform),
        (
            Without<RisingPuff>,
            Without<PulseGlow>,
            Without<RadarSweep>,
            Without<MapInfraRoot>,
        ),
    >,
    mut puffs: Query<
        (&RisingPuff, &mut Transform, Option<&BillboardVfx>),
        (
            Without<SpinningRotor>,
            Without<PulseGlow>,
            Without<RadarSweep>,
            Without<MapInfraRoot>,
        ),
    >,
    mut pulses: Query<
        (&PulseGlow, &mut Transform),
        (
            Without<SpinningRotor>,
            Without<RisingPuff>,
            Without<RadarSweep>,
            Without<MapInfraRoot>,
        ),
    >,
    mut sweeps: Query<
        (&RadarSweep, &mut Transform),
        (
            Without<SpinningRotor>,
            Without<RisingPuff>,
            Without<PulseGlow>,
            Without<MapInfraRoot>,
        ),
    >,
    mut map_roots: Query<
        (&MapInfraRoot, Option<&HiddenAbove>, &mut Transform),
        (
            Without<SpinningRotor>,
            Without<RisingPuff>,
            Without<PulseGlow>,
            Without<RadarSweep>,
        ),
    >,
) {
    // Re-scale 2.5D map buildings/tanks when MapCamera zoom changes AND keep
    // their altitude level with the ground under the scaled footprint!
    if *view == MapView::Map {
        if let Some(cam) = cameras.iter().next() {
            if (cam.height - sync.last_height).abs() > 0.15 {
                sync.last_height = cam.height;
                for (root, limit, mut tf) in &mut map_roots {
                    let above = limit.map_or(f32::INFINITY, |limit| limit.0);
                    let s = near_scale(cam.height, root.base_scale, above);
                    tf.scale = Vec3::splat(s);
                    let foot_r = (s * 0.54).clamp(0.08, 0.70);
                    let ground_z = building_ground_z(tf.translation.x, tf.translation.y, foot_r);
                    tf.translation.z = ground_z + 0.028;
                }
            }
        }
    }

    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    if reduced {
        return;
    }

    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    for (rotor, mut tf) in &mut rotors {
        if rotor.speed != 0.0 {
            tf.rotate_local_z(-rotor.speed * dt);
        }
    }

    for (puff, mut tf, billboard) in &mut puffs {
        let cycle = (t * puff.speed + puff.phase).fract();
        tf.translation.y = puff.base_y + cycle * puff.rise;
        let swell = (0.65 + cycle * 0.9) * (1.0 - (cycle - 0.72).max(0.0) * 3.0).max(0.05);
        let base_sz = if billboard.is_some() { 0.64 } else { 0.24 };
        tf.scale = Vec3::splat(base_sz * swell);
    }

    for (pulse, mut tf) in &mut pulses {
        let wave = 0.5 + 0.5 * (t * pulse.speed + pulse.phase).sin();
        let s = pulse.min_scale + (pulse.max_scale - pulse.min_scale) * wave;
        tf.scale = Vec3::splat(s);
    }

    for (sweep, mut tf) in &mut sweeps {
        tf.rotate_y(sweep.speed * dt);
    }
}

pub(crate) type OceanLaneDef = (&'static str, OceanVesselKind, &'static [(f32, f32)]);

/// Curated global open-water maritime shipping, cruise liner, super-tanker &
/// leisure yacht corridors spanning every major sea and ocean on Earth!
/// Every single waypoint and interpolated segment is verified strictly in open
/// water by `global_ocean_lanes_never_cross_land`.
pub(crate) fn global_ocean_lanes() -> &'static [OceanLaneDef] {
    &[
        // --- Mediterranean Cruises, Yachts & Ferries ---
        (
            "WestMedCruise",
            OceanVesselKind::CruiseLiner,
            &[
                (42.4, 5.2),
                (40.3, 4.6),
                (38.3, 6.4),
                (38.2, 9.6),
                (39.7, 11.4),
                (39.2, 13.8),
            ],
        ),
        (
            "TyrrhenianYacht",
            OceanVesselKind::Yacht,
            &[(41.8, 10.5), (40.5, 11.6), (39.2, 12.8), (39.6, 14.4)],
        ),
        (
            "AdriaticIonianCruise",
            OceanVesselKind::CruiseLiner,
            &[
                (44.2, 13.6),
                (42.5, 15.6),
                (40.4, 18.8),
                (37.2, 19.6),
                (34.4, 23.2),
            ],
        ),
        (
            "EastMedCruise",
            OceanVesselKind::CruiseLiner,
            &[(34.2, 23.0), (34.0, 27.2), (34.2, 31.4), (33.0, 34.0)],
        ),
        (
            "MedTrunkTanker",
            OceanVesselKind::SuperTanker,
            &[
                (36.2, -3.2),
                (37.2, 2.2),
                (37.8, 9.2),
                (37.3, 11.6),
                (36.1, 13.9),
                (35.3, 17.0),
                (33.6, 25.0),
                (32.4, 30.8),
            ],
        ),
        // --- Northern Europe, North Sea, Baltic & Norwegian Fjords ---
        (
            "NorwayFjordsCruise",
            OceanVesselKind::CruiseLiner,
            &[(57.4, 3.2), (61.2, 2.4), (65.2, 7.2), (69.6, 13.5)],
        ),
        (
            "NorthSeaCargo",
            OceanVesselKind::CargoShip,
            &[(52.8, 3.2), (55.5, 3.8), (58.0, 5.2), (57.2, 1.0)],
        ),
        (
            "BalticCruise",
            OceanVesselKind::CruiseLiner,
            &[(55.2, 16.2), (56.4, 19.2), (58.2, 20.2), (59.2, 21.2)],
        ),
        // --- North & South Atlantic Ocean Arteries ---
        (
            "TransatlanticLinerNorth",
            OceanVesselKind::CruiseLiner,
            &[
                (49.5, -8.5),
                (49.0, -24.0),
                (45.0, -42.0),
                (40.2, -62.0),
                (39.6, -71.5),
            ],
        ),
        (
            "TransatlanticCargoMid",
            OceanVesselKind::CargoShip,
            &[
                (38.2, -11.5),
                (35.5, -26.0),
                (33.0, -46.0),
                (34.8, -68.0),
                (36.8, -74.0),
            ],
        ),
        (
            "EastAtlanticTanker",
            OceanVesselKind::SuperTanker,
            &[
                (35.4, -9.0),
                (29.5, -19.5),
                (16.5, -26.5),
                (8.0, -19.5),
                (2.0, -8.0),
            ],
        ),
        (
            "SouthAtlanticCargo",
            OceanVesselKind::CargoShip,
            &[(-24.2, -40.5), (-27.0, -22.0), (-31.0, -4.0), (-34.6, 14.5)],
        ),
        (
            "SouthAmericaCruise",
            OceanVesselKind::CruiseLiner,
            &[
                (-24.5, -41.5),
                (-32.5, -49.0),
                (-39.5, -56.0),
                (-47.5, -62.5),
            ],
        ),
        // --- Caribbean, Gulf of Mexico & Americas ---
        (
            "CaribbeanGrandCruise",
            OceanVesselKind::CruiseLiner,
            &[
                (19.0, -83.5),
                (16.5, -78.5),
                (15.5, -72.5),
                (14.8, -65.5),
                (16.5, -63.2),
            ],
        ),
        (
            "CaribbeanYacht",
            OceanVesselKind::Yacht,
            &[(17.4, -64.5), (15.5, -64.2), (13.5, -66.5), (15.2, -73.0)],
        ),
        (
            "GulfOfMexicoTanker",
            OceanVesselKind::SuperTanker,
            &[(27.2, -92.5), (25.4, -88.2), (24.0, -84.2), (22.6, -86.2)],
        ),
        (
            "EastPacificCargo",
            OceanVesselKind::CargoShip,
            &[
                (31.5, -120.0),
                (20.0, -112.0),
                (9.5, -96.0),
                (5.5, -83.0),
                (-12.5, -80.5),
                (-32.0, -75.0),
            ],
        ),
        // --- Indian Ocean, Arabian Sea & Energy Lifelines ---
        (
            "ArabianSeaSuperTanker",
            OceanVesselKind::SuperTanker,
            &[
                (24.2, 59.5),
                (19.5, 64.5),
                (13.5, 70.5),
                (6.5, 76.5),
                (4.5, 83.0),
            ],
        ),
        (
            "BayOfBengalCargo",
            OceanVesselKind::CargoShip,
            &[
                (5.8, 84.0),
                (11.5, 86.5),
                (16.5, 89.5),
                (14.5, 92.0),
                (7.2, 91.5),
            ],
        ),
        (
            "IndianOceanDeepTanker",
            OceanVesselKind::SuperTanker,
            &[
                (-36.5, 20.0),
                (-32.0, 38.0),
                (-26.5, 58.0),
                (-24.5, 82.0),
                (-29.0, 108.0),
            ],
        ),
        (
            "EastAfricaTanker",
            OceanVesselKind::SuperTanker,
            &[
                (-29.0, 36.0),
                (-18.5, 41.2),
                (-8.5, 43.0),
                (4.0, 51.5),
                (14.5, 56.5),
            ],
        ),
        // --- East Asia & Pacific Ocean ---
        (
            "SouthChinaSeaTanker",
            OceanVesselKind::SuperTanker,
            &[(4.5, 106.5), (10.5, 111.5), (16.5, 115.0), (20.5, 118.2)],
        ),
        (
            "EastAsiaCargo",
            OceanVesselKind::CargoShip,
            &[(22.5, 125.0), (27.5, 132.0), (33.5, 141.5)],
        ),
        (
            "NorthPacificCargo",
            OceanVesselKind::CargoShip,
            &[(36.0, 146.0), (42.5, 166.0), (44.0, 178.0)],
        ),
        (
            "HawaiiPacificCruise",
            OceanVesselKind::CruiseLiner,
            &[
                (32.0, -121.5),
                (26.0, -138.0),
                (17.8, -155.0),
                (18.5, -168.0),
            ],
        ),
        (
            "TasmanCoralCruise",
            OceanVesselKind::CruiseLiner,
            &[
                (-34.5, 154.5),
                (-35.5, 164.0),
                (-33.0, 170.5),
                (-25.5, 164.5),
                (-24.0, 156.5),
            ],
        ),
        // --- Extra high-density global shipping & leisure lanes ---
        (
            "CentralMedYacht",
            OceanVesselKind::Yacht,
            &[(36.5, 15.6), (37.8, 17.6), (39.2, 18.6), (36.8, 20.4)],
        ),
        (
            "BiscayAtlanticCruise",
            OceanVesselKind::CruiseLiner,
            &[(46.5, -5.5), (45.2, -9.8), (40.5, -10.8), (36.5, -9.5)],
        ),
        (
            "MidAtlanticSuperTanker",
            OceanVesselKind::SuperTanker,
            &[(26.0, -24.0), (22.0, -40.0), (19.5, -56.0), (22.5, -67.0)],
        ),
        (
            "SouthPacificCruise",
            OceanVesselKind::CruiseLiner,
            &[
                (-16.0, -148.0),
                (-22.0, -135.0),
                (-26.0, -118.0),
                (-22.0, -98.0),
            ],
        ),
        (
            "WestAfricaCargo",
            OceanVesselKind::CargoShip,
            &[(12.0, -19.0), (2.0, -12.0), (-8.0, 5.0), (-22.0, 10.0)],
        ),
        (
            "PhilippineSeaCargo",
            OceanVesselKind::CargoShip,
            &[(16.0, 128.0), (22.0, 134.0), (28.0, 138.0), (20.0, 142.0)],
        ),
    ]
}

fn sample_latlon_polyline(pts: &[(f32, f32)], u: f32) -> (f32, f32) {
    if pts.len() < 2 {
        return pts.first().copied().unwrap_or((0.0, 0.0));
    }
    let segs = (pts.len() - 1) as f32;
    let scaled = u.clamp(0.0, 1.0) * segs;
    let idx = (scaled.floor() as usize).min(pts.len() - 2);
    let frac = (scaled - idx as f32).clamp(0.0, 1.0);
    let (a_lat, a_lon) = pts[idx];
    let (b_lat, b_lon) = pts[idx + 1];
    (
        a_lat + (b_lat - a_lat) * frac,
        a_lon + (b_lon - a_lon) * frac,
    )
}

/// Spawns global open-ocean civilian vessels (luxury cruise liners, LNG/oil
/// super-tankers, container freighters, and coastal leisure yachts) sailing
/// peacefully across every ocean on BOTH the 2.5D Flat Map and the 3D Globe!
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_global_ocean_ships(
    mut commands: Commands,
    view: Res<State<MapView>>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    overrides: Res<BlenderModelOverrides>,
    cameras: Query<&MapCamera>,
    existing: Query<Entity, With<WorldOceanShip>>,
    mut sync: ResMut<GlobalOceanSync>,
) {
    let key = Some(*presentation);
    if key == sync.key {
        return;
    }
    sync.key = key;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let m_vis = flat_view_visible(**view);
    let g_vis = globe_view_visible(**view);
    let map_h = cameras.iter().next().map_or(28.0, |c| c.height);
    let sea_z = crate::terrain::map_sea_z(*presentation);

    for (lane_idx, &(name, kind, pts_ll)) in global_ocean_lanes().iter().enumerate() {
        let pts_flat: Vec<Vec2> = pts_ll
            .iter()
            .map(|&(la, lo)| flat_project(f64::from(lo), f64::from(la)))
            .collect();
        let mut cum = Vec::with_capacity(pts_flat.len());
        cum.push(0.0);
        let mut total = 0.0f32;
        for w in pts_flat.windows(2) {
            total += w[0].distance(w[1]);
            cum.push(total);
        }
        if total < 0.5 {
            continue;
        }

        // Spawn 4 staggered vessels on long trans-ocean lanes, 3 on medium
        // regional corridors, and 2 on shorter coastal loops so every ocean
        // and sea feels richly populated and ships stand out clearly!
        let vessel_count = if total > 32.0 {
            4usize
        } else if total > 14.0 {
            3usize
        } else {
            2usize
        };
        let (base_map_scale, globe_scale, base_speed) = match kind {
            OceanVesselKind::CruiseLiner => (map_size::CRUISE_SHIP, 0.032, 0.020),
            OceanVesselKind::SuperTanker => (map_size::TANKER, 0.032, 0.016),
            OceanVesselKind::CargoShip => (map_size::CARGO_SHIP, 0.028, 0.018),
            OceanVesselKind::Yacht => (map_size::YACHT, 0.024, 0.028),
        };
        let lane_speed = (base_speed * (24.0 / total.max(12.0))).clamp(0.008, 0.045);

        for v_idx in 0..vessel_count {
            let phase_init = ((lane_idx as f32) * 0.23
                + (v_idx as f32) * (2.0 / vessel_count as f32))
                .rem_euclid(2.0);
            let m_scale = map_unit_scale(map_h, base_map_scale);
            let start_flat = pts_flat[0];

            // 1. 2.5D Flat Map ocean ship
            commands
                .spawn((
                    Name::new(format!("MapOceanShip {name}_{v_idx}")),
                    MapSurface,
                    m_vis,
                    Transform::from_xyz(start_flat.x, start_flat.y, sea_z + 0.022)
                        .with_scale(Vec3::splat(m_scale)),
                    WorldOceanShip {
                        waypoints_latlon: pts_ll.to_vec(),
                        waypoints_flat: pts_flat.clone(),
                        cumulative_flat: cum.clone(),
                        total_len_flat: total,
                        phase: phase_init,
                        speed: lane_speed,
                        wake_timer: (lane_idx as f32 * 0.04) % 0.24,
                        base_scale: base_map_scale,
                        on_globe: false,
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|parent| match kind {
                    OceanVesselKind::CruiseLiner => {
                        spawn_cruise_ship_children(parent, &palette, &overrides);
                    }
                    OceanVesselKind::SuperTanker => {
                        spawn_tanker_children(parent, &palette, &overrides);
                    }
                    OceanVesselKind::CargoShip => {
                        spawn_flat_cargo_children(parent, &palette, &overrides);
                    }
                    OceanVesselKind::Yacht => {
                        spawn_yacht_children(parent, &palette);
                    }
                });

            // 2. 3D Globe ocean ship (keep 1 per lane on globe for crisp silhouettes)
            if v_idx == 0 {
                commands
                    .spawn((
                        Name::new(format!("GlobeOceanShip {name}")),
                        GlobeSurface,
                        g_vis,
                        globe_surface_transform(pts_ll[0].0, pts_ll[0].1, 0.018, globe_scale, 0.0),
                        WorldOceanShip {
                            waypoints_latlon: pts_ll.to_vec(),
                            waypoints_flat: pts_flat.clone(),
                            cumulative_flat: cum.clone(),
                            total_len_flat: total,
                            phase: phase_init,
                            speed: lane_speed,
                            wake_timer: (lane_idx as f32 * 0.05) % 0.26,
                            base_scale: globe_scale,
                            on_globe: true,
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| match kind {
                        OceanVesselKind::CruiseLiner => {
                            spawn_cruise_ship_children(parent, &palette, &overrides);
                        }
                        OceanVesselKind::SuperTanker => {
                            spawn_tanker_children(parent, &palette, &overrides);
                        }
                        OceanVesselKind::CargoShip => {
                            spawn_flat_cargo_children(parent, &palette, &overrides);
                        }
                        OceanVesselKind::Yacht => {
                            spawn_yacht_children(parent, &palette);
                        }
                    });
            }
        }
    }
}

/// Smoothly cruises all global ocean liners, super-tankers, cargo vessels, and
/// leisure yachts across the world's oceans with gentle sea-foam wakes!
#[allow(clippy::too_many_arguments)]
pub(crate) fn animate_global_ocean_ships(
    mut commands: Commands,
    time: Res<Time>,
    view: Res<State<MapView>>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<&MapCamera>,
    mut ships: Query<(&mut WorldOceanShip, &mut Transform)>,
) {
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced { 0.0 } else { time.delta_secs() };
    let map_h = cameras.iter().next().map_or(28.0, |c| c.height);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    let sea_z = crate::terrain::map_sea_z(*presentation);

    for (mut ship, mut tf) in &mut ships {
        ship.phase = (ship.phase + ship.speed * dt).rem_euclid(2.0);
        let (u, rev) = if ship.phase <= 1.0 {
            (ship.phase, false)
        } else {
            (2.0 - ship.phase, true)
        };

        if ship.on_globe {
            if *view != MapView::Globe {
                continue;
            }
            let (lat, lon) = sample_latlon_polyline(&ship.waypoints_latlon, u);
            let next_u = if rev {
                (u - 0.02).max(0.0)
            } else {
                (u + 0.02).min(1.0)
            };
            let (n_lat, n_lon) = sample_latlon_polyline(&ship.waypoints_latlon, next_u);
            let dir = lat_lon_to_vec3(lat, lon, 1.0).normalize_or(Vec3::Y);
            let n_dir = lat_lon_to_vec3(n_lat, n_lon, 1.0).normalize_or(Vec3::Y);
            let fwd = (n_dir - dir).normalize_or(Vec3::X);
            tf.translation = dir * (crate::globe::GLOBE_RADIUS + 0.018);
            tf.look_to(fwd, dir);
            tf.scale = Vec3::splat(ship.base_scale);
        } else {
            if *view != MapView::Map {
                continue;
            }
            let (pos, mut dir) = sample_polyline(
                &ship.waypoints_flat,
                &ship.cumulative_flat,
                ship.total_len_flat,
                u,
            );
            if rev {
                dir = -dir;
            }
            let s = map_unit_scale(map_h, ship.base_scale);
            let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
            tf.translation = Vec3::new(pos.x, pos.y, sea_z + 0.022);
            tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
            tf.scale = Vec3::splat(s);

            if dt > 0.0 {
                ship.wake_timer += dt;
                if ship.wake_timer >= 0.28 {
                    ship.wake_timer = 0.0;
                    let stern = pos - dir * (s * 0.56);
                    commands.queue(emit_trail(
                        &palette,
                        Transform::from_xyz(stern.x, stern.y, sea_z + 0.013)
                            .with_rotation(y_up_to_z_up)
                            .with_scale(Vec3::splat(s * 0.28)),
                        TrailParticle {
                            kind: TrailKind::Wake,
                            view: MapView::Map,
                            elapsed: 0.0,
                            duration: 1.5,
                            start_scale: s * 0.26,
                            peak_scale: s * 0.72,
                        },
                    ));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ports_lean_on_the_coast_and_look_at_the_sea() {
        let shapes = crate::countries::load_countries().expect("countries");
        let index = CountryLandIndex::from_shapes(&shapes);
        let land = |p: Vec2| map_land(&index, p);
        let half = PORT_SCALE * 0.5;
        for (name, lat, lon) in [
            ("Rome", 41.8, 12.2),
            ("Bari", 41.05, 16.85),
            ("Genoa", 44.4, 8.9),
            ("Le Havre", 49.5, 0.1),
            ("Hamburg", 53.9, 9.0),
            ("Tokyo", 35.6, 139.8),
            ("New York", 40.7, -74.0),
            ("Oslo", 59.9, 10.7),
            ("Sydney", -33.9, 151.2),
        ] {
            let anchor = flat_project(lon, lat);
            let (site, heading) = port_site(anchor, land).expect(name);
            let seaward = Vec2::from_angle(heading - FRAC_PI_2);
            let side = seaward.perp();
            assert!(!land(site), "{name}: on land");
            for x in [-1.0, 0.0, 1.0] {
                let quay = site + (side * x + seaward) * half;
                assert!(!land(quay), "{name}: quay on land");
            }
            assert!(land(site - seaward * half), "{name}: adrift at {site}");
            assert!(site.distance(anchor) < 2.0, "{name}: far away at {site}");
            for course in boat_courses(site, heading, land) {
                let ashore = (0..=40).any(|i| land(course[0].lerp(course[1], i as f32 / 40.0)));
                assert!(!ashore, "{name}: a boat runs ashore");
            }
        }
    }

    #[test]
    fn global_ocean_lanes_never_cross_land() {
        let shapes = crate::countries::load_countries().expect("countries");
        let land = crate::countries::CountryLandIndex::from_shapes(&shapes);
        let mut clips = Vec::new();
        for &(name, _kind, pts) in global_ocean_lanes() {
            assert!(pts.len() >= 2, "lane {name} needs >= 2 waypoints");
            for (seg_idx, w) in pts.windows(2).enumerate() {
                for step in 0..=20 {
                    let t = step as f32 / 20.0;
                    let lat = w[0].0 + (w[1].0 - w[0].0) * t;
                    let lon = w[0].1 + (w[1].1 - w[0].1) * t;
                    if land.is_any_land(f64::from(lon), f64::from(lat)) {
                        clips.push(format!(
                            "{name} seg={seg_idx} step={step} ({lat:.2}, {lon:.2})"
                        ));
                        break;
                    }
                }
            }
        }
        assert!(
            clips.is_empty(),
            "Global ocean lanes clipped land:\n{}",
            clips.join("\n")
        );
    }
}
