//! Block 1: Physical 3D infrastructure (power plants, AI Super-Data Centers),
//! illuminated 3D capital/hub skylines (with live blackout response), and live
//! 3D maritime & air traffic on the 2.5D flat map.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

use crate::camera::MapCamera;
use crate::cities::WorldCities;
use crate::countries::{lat_lon_to_vec3, GlobeSurface, MapSurface, Nation};
use crate::economy::{player_iso, NationEconomy};
use crate::game::{
    sim_days, ClockSpeed, GameClock, GameSpeed, GlobePresentation, IconTempo, MapView, PlayPhase,
};
use crate::globe::{resolve_nation_plant_coords, select_representative_plants};
use crate::map::flat_project;
use crate::nexus::NexusState;
use crate::sea::sea_path;
use crate::settings::GameSettings;
use crate::ships::CargoShipScene;
use crate::ui::vec3_to_lat_lon;
use crate::world3d::military::TrailParticle;
use crate::world3d::models::{
    spawn_ai_datacenter_children, spawn_airliner_children, spawn_city_skyline_children,
    spawn_flat_cargo_children, spawn_plant_children, BlenderModelOverrides, BuiltinGlbCatalog,
    PulseGlow, RadarSweep, RisingPuff, SpinningRotor, World3dPalette,
};
use crate::world3d::{globe_surface_transform, map_ground_transform, map_unit_scale};

#[derive(Resource, Default)]
pub(crate) struct MapInfraSync {
    key: String,
    last_height: f32,
}

#[derive(Resource, Default)]
pub(crate) struct CitySkylineSync {
    key: String,
}

#[derive(Resource, Default)]
pub(crate) struct MapTrafficSync {
    key: String,
}

/// Tag for 3D infrastructure miniatures on the 2.5D flat map that scale cleanly
/// with `MapCamera.height`.
#[derive(Component)]
pub(crate) struct MapInfraRoot {
    pub base_scale: f32,
}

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

fn flat_view_visible(phase: PlayPhase, view: MapView) -> Visibility {
    if phase == PlayPhase::Running && view == MapView::Map {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

fn globe_view_visible(phase: PlayPhase, view: MapView) -> Visibility {
    if phase == PlayPhase::Running && view == MapView::Globe {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

/// Keeps a 3D power plant cleanly separated from any nearby city skyline center
/// (e.g. so Rome's gas plant never spawns inside Rome's skyscrapers) while staying
/// strictly on valid national land.
pub(crate) fn separate_plant_from_cities(
    iso_num: &str,
    lat: f32,
    lon: f32,
    cities: Option<&WorldCities>,
    land_index: Option<&crate::countries::CountryLandIndex>,
) -> (f32, f32) {
    let Some(cities) = cities else {
        return (lat, lon);
    };
    const MIN_CITY_SEP_DEG: f32 = 0.72;
    let too_close = |la: f32, lo: f32| {
        cities.cities.iter().any(|c| {
            c.iso_num == iso_num
                && ((c.lat - la).powi(2) + (c.lon - lo).powi(2)).sqrt() < MIN_CITY_SEP_DEG
        })
    };
    if !too_close(lat, lon) {
        return (lat, lon);
    }
    for radius in [0.85_f32, 1.15, 1.50] {
        for step in 0..16 {
            let a = (step as f32 / 16.0) * TAU + 0.35;
            let cand_lat = (lat + a.sin() * radius).clamp(-82.0, 82.0);
            let cand_lon = lon + a.cos() * radius * 1.18;
            if too_close(cand_lat, cand_lon) {
                continue;
            }
            let on_land = land_index.is_none_or(|idx| {
                idx.contains_point(iso_num, f64::from(cand_lon), f64::from(cand_lat))
            });
            if on_land {
                return (cand_lat, cand_lon);
            }
        }
    }
    (lat, lon)
}

/// Keeps physical 3D power plants (2.5D map) and Sovereign AI Super-Data
/// Centers (2.5D map + 3D globe) synchronized with simulation state.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_map_infrastructure(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    nexus: Res<NexusState>,
    cities: Option<Res<WorldCities>>,
    land_index: Option<Res<crate::countries::CountryLandIndex>>,
    nations: Query<(&Nation, &NationEconomy)>,
    cameras: Query<&MapCamera>,
    existing_map: Query<Entity, (With<MapInfraRoot>, Without<CitySkylineRoot>)>,
    existing_globe: Query<Entity, With<GlobeInfraRoot>>,
    mut sync: ResMut<MapInfraSync>,
) {
    if *phase != PlayPhase::Running {
        if !sync.key.is_empty() {
            for e in &existing_map {
                commands.entity(e).despawn();
            }
            for e in &existing_globe {
                commands.entity(e).despawn();
            }
            sync.key.clear();
        }
        return;
    }

    // Show ONLY the player's own energy plants (never foreign nations' plants).
    let p_iso = player_iso();

    // Compact deterministic fingerprint so entities are rebuilt only on actual changes.
    let mut key = String::with_capacity(256);
    key.push_str(p_iso);
    if let Some((_, eco)) = nations.iter().find(|(n, _)| n.iso_num == p_iso) {
        key.push(';');
        key.push_str(p_iso);
        key.push(':');
        for p in eco.plant_infos() {
            key.push_str(p.kind.key());
            if p.build_days_left > 0 {
                key.push('*');
            }
            if let (Some(la), Some(lo)) = (p.lat, p.lon) {
                key.push_str(&format!("{:.1},{:.1}", la, lo));
            }
            key.push(',');
        }
    }
    key.push_str("#AI:");
    for dc in &nexus.ai_datacenters {
        key.push_str(&format!(
            "{}:{}:{}:{:.1},{:.1};",
            dc.region,
            u8::from(dc.active),
            u8::from(dc.build_days_left > 0),
            dc.lat,
            dc.lon
        ));
    }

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
    let map_vis = flat_view_visible(*phase, *view);
    let globe_vis = globe_view_visible(*phase, *view);

    // 1. Spawn subtle, compact 3D power plants ONLY for the player's own nation,
    // capped to at most 1 representative miniature per regional cell (max 10 total).
    if let Some((nation, eco)) = nations.iter().find(|(n, _)| n.iso_num == p_iso) {
        let plants = select_representative_plants(resolve_nation_plant_coords(
            &nation.iso_num,
            eco,
            land_index.as_deref(),
        ));
        let base_scale = 0.66;
        let s = map_unit_scale(map_h, base_scale);
        for (idx, (plant, raw_lat, raw_lon)) in plants.into_iter().enumerate() {
            let (lat, lon) = separate_plant_from_cities(
                &nation.iso_num,
                raw_lat,
                raw_lon,
                cities.as_deref(),
                land_index.as_deref(),
            );
            let heading = ((idx as f32) * 0.75) % TAU;
            commands
                .spawn((
                    Name::new(format!("MapPlant3D {}", plant.kind.key())),
                    MapSurface,
                    MapInfraRoot { base_scale },
                    map_vis,
                    map_ground_transform(lat, lon, 0.014, s, heading),
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_plant_children(
                        parent,
                        &palette,
                        &builtins,
                        &overrides,
                        plant.kind,
                        plant.build_days_left > 0,
                        idx as f32 * 1.13,
                    );
                });
        }
    }

    // 2. Spawn physical 3D Sovereign AI Super-Data Centers on BOTH 2.5D map and 3D globe!
    let ai_map_base = 0.72;
    let ai_map_scale = map_unit_scale(map_h, ai_map_base);
    for (idx, dc) in nexus.ai_datacenters.iter().enumerate() {
        let (dc_lat, dc_lon) = separate_plant_from_cities(
            p_iso,
            dc.lat,
            dc.lon,
            cities.as_deref(),
            land_index.as_deref(),
        );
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
                map_ground_transform(dc_lat, dc_lon, 0.016, ai_map_scale, 0.25),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_ai_datacenter_children(
                    parent, &palette, &builtins, &overrides, dc.active, under, seed,
                );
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
                spawn_ai_datacenter_children(
                    parent, &palette, &builtins, &overrides, dc.active, under, seed,
                );
            });
    }
}

/// Spawns illuminated 3D City Skylines for major world capitals + player hubs
/// on the 2.5D map, switching window glow to blackout red-amber during grid deficits.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_city_skylines(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    cities: Option<Res<WorldCities>>,
    nations: Query<(&Nation, &NationEconomy)>,
    cameras: Query<&MapCamera>,
    existing: Query<Entity, With<CitySkylineRoot>>,
    mut sync: ResMut<CitySkylineSync>,
) {
    if *phase != PlayPhase::Running {
        if !sync.key.is_empty() {
            for e in &existing {
                commands.entity(e).despawn();
            }
            sync.key.clear();
        }
        return;
    }
    let Some(cities) = cities else {
        return;
    };
    let p_iso = player_iso();
    let Some((_, player)) = nations.iter().find(|(n, _)| n.iso_num == p_iso) else {
        return;
    };
    let blackout = player.energy_reserve_ratio < 0.96;
    let gdp_tier = ((player.gdp_b / 400.0).floor() as i32).clamp(1, 20);
    let key = format!(
        "{p_iso}:{}:{gdp_tier}:{}",
        u8::from(blackout),
        cities.cities.len()
    );
    if key == sync.key {
        return;
    }
    sync.key = key;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let map_h = cameras.iter().next().map_or(48.0, |c| c.height);
    let vis = flat_view_visible(*phase, *view);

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
        let base_scale = if city.is_capital { 0.54 } else { 0.40 };
        let s = map_unit_scale(map_h, base_scale);
        commands
            .spawn((
                Name::new(format!("CitySkyline3D {}", city.name)),
                MapSurface,
                MapInfraRoot { base_scale },
                CitySkylineRoot,
                vis,
                map_ground_transform(city.lat, city.lon, 0.010, s, 0.0),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_city_skyline_children(
                    parent,
                    &palette,
                    &builtins,
                    &overrides,
                    height_mult,
                    nation_blackout,
                );
            });
    }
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

/// Spawns live 3D Cargo Ships (using embedded Kenney `.glb`), 3D Airliners, and
/// subtle 3D maritime/energy route lines on the 2.5D Flat Map.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_map_traffic(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    _builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    kenney_ship: Option<Res<CargoShipScene>>,
    nations: Query<(&Nation, &NationEconomy)>,
    cameras: Query<&MapCamera>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing_ships: Query<Entity, With<FlatTradeShip>>,
    existing_planes: Query<Entity, With<FlatTradePlane>>,
    existing_ribbons: Query<Entity, With<MapTradeRibbon>>,
    mut sync: ResMut<MapTrafficSync>,
) {
    if *phase != PlayPhase::Running {
        if !sync.key.is_empty() {
            for e in existing_ships
                .iter()
                .chain(existing_planes.iter())
                .chain(existing_ribbons.iter())
            {
                commands.entity(e).despawn();
            }
            sync.key.clear();
        }
        return;
    }

    let p_iso = player_iso();
    let Some((_, player)) = nations.iter().find(|(n, _)| n.iso_num == p_iso) else {
        return;
    };
    let partners = player.partner_isos();
    let sea_z = crate::terrain::map_sea_z(*presentation);
    let key = format!("{p_iso}:{:?}:{}", *presentation, partners.join(","));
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

    let vis = flat_view_visible(*phase, *view);
    let map_h = cameras.iter().next().map_or(24.0, |c| c.height);
    let ship_scale = map_unit_scale(map_h, 0.30);
    let plane_scale = map_unit_scale(map_h, 0.28);
    let from_flat = flat_project(player.lon, player.lat);
    let lane_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.46, 0.72, 0.88, 0.30),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    let mut used_bearings: Vec<f32> = Vec::new();
    for (index, partner_iso) in partners.iter().take(7).enumerate() {
        let Some((_, partner)) = nations.iter().find(|(n, _)| n.iso_num == *partner_iso) else {
            continue;
        };
        let to_flat = flat_project(partner.lon, partner.lat);
        let bearing = (to_flat.y - from_flat.y).atan2(to_flat.x - from_flat.x);
        // Prevent 5 cargo ships stacking bumper-to-bumper on the exact same sea lane:
        // allow at most one flat-map cargo vessel per ~22° coastal exit corridor.
        let crowded_corridor = used_bearings.iter().any(|&b| {
            let diff = (bearing - b + PI).rem_euclid(TAU) - PI;
            diff.abs() < 0.38
        });
        let from_dir = lat_lon_to_vec3(player.lat as f32, player.lon as f32, 1.0);
        let to_dir = lat_lon_to_vec3(partner.lat as f32, partner.lon as f32, 1.0);
        if !crowded_corridor {
            if let Some(path) = sea_path(from_dir, to_dir) {
                let mut pts: Vec<Vec2> = path
                    .points()
                    .iter()
                    .filter_map(|&dir| vec3_to_lat_lon(dir))
                    .map(|(lat, lon)| flat_project(f64::from(lon), f64::from(lat)))
                    .collect();
                // Avoid paths that leap across the ±180° antimeridian on the flat map.
                let wraps_seam = pts.windows(2).any(|w| (w[1].x - w[0].x).abs() > 140.0);
                if pts.len() >= 2 && !wraps_seam {
                    used_bearings.push(bearing);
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
                                },
                                Pickable::IGNORE,
                            ))
                            .with_children(|parent| {
                                spawn_flat_cargo_children(
                                    parent,
                                    &palette,
                                    &overrides,
                                    kenney_ship.as_deref().map(|s| &s.0),
                                );
                            });
                    }
                }
            }
        }

        // Long-haul partner? Also spawn a 3D airliner flying a graceful high arc!
        let flat_dist = from_flat.distance(to_flat);
        if flat_dist > 14.0 && (to_flat.x - from_flat.x).abs() < 155.0 {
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
                    spawn_airliner_children(parent, &palette);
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
    phase: Res<PlayPhase>,
    view: Res<MapView>,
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
    if *phase != PlayPhase::Running || *view != MapView::Map {
        return;
    }
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let map_h = cameras.iter().next().map_or(24.0, |c| c.height);
    let ship_scale = map_unit_scale(map_h, 0.30);
    let plane_scale = map_unit_scale(map_h, 0.28);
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
                commands.spawn((
                    Name::new("TradeShipWake"),
                    MapSurface,
                    Visibility::Visible,
                    Mesh3d(palette.contact_shadow_quad.clone()),
                    MeshMaterial3d(palette.wake_foam_mat.clone()),
                    Transform::from_xyz(stern.x, stern.y, sea_z + 0.013)
                        .with_rotation(y_up_to_z_up)
                        .with_scale(Vec3::splat(ship_scale * 0.28)),
                    TrailParticle {
                        elapsed: 0.0,
                        duration: 1.5,
                        start_scale: ship_scale * 0.26,
                        peak_scale: ship_scale * 0.72,
                    },
                    Pickable::IGNORE,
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
                commands.spawn((
                    Name::new("AirlinerContrail"),
                    MapSurface,
                    Visibility::Visible,
                    Mesh3d(palette.contact_shadow_quad.clone()),
                    MeshMaterial3d(palette.contrail_mat.clone()),
                    Transform::from_xyz(tail.x, tail.y, z - 0.02)
                        .with_rotation(y_up_to_z_up)
                        .with_scale(Vec3::splat(plane_scale * 0.16)),
                    TrailParticle {
                        elapsed: 0.0,
                        duration: 1.15,
                        start_scale: plane_scale * 0.14,
                        peak_scale: plane_scale * 0.44,
                    },
                    Pickable::IGNORE,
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
    phase: Res<PlayPhase>,
    view: Res<MapView>,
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
        (&RisingPuff, &mut Transform),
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
        (&MapInfraRoot, &mut Transform),
        (
            Without<SpinningRotor>,
            Without<RisingPuff>,
            Without<PulseGlow>,
            Without<RadarSweep>,
        ),
    >,
) {
    if *phase != PlayPhase::Running {
        return;
    }

    // Re-scale 2.5D map buildings only when MapCamera zoom actually changes.
    if *view == MapView::Map {
        if let Some(cam) = cameras.iter().next() {
            if (cam.height - sync.last_height).abs() > 0.15 {
                sync.last_height = cam.height;
                for (root, mut tf) in &mut map_roots {
                    tf.scale = Vec3::splat(map_unit_scale(cam.height, root.base_scale));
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

    for (puff, mut tf) in &mut puffs {
        let cycle = (t * puff.speed + puff.phase).fract();
        tf.translation.y = puff.base_y + cycle * puff.rise;
        let swell = (0.65 + cycle * 0.9) * (1.0 - (cycle - 0.72).max(0.0) * 3.0).max(0.05);
        tf.scale = Vec3::splat(0.24 * swell);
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
