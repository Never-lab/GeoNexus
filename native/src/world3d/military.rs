//! Block 2: Physical 3D Chokepoint Naval Task Forces, Cross-Border War Front
//! Armored Divisions (direct-fire APFSDS tank duels seated flush on mountain
//! slopes), Tight Frontline Fighter Sorties firing sculpted 3D Tactical
//! Missiles, Real-Time 3D Draped Territorial Conquest Overlays, and Real
//! Volumetric WGSL Smoke & Fireball VFX (zero spheres, zero red circles!).

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::hash::{DefaultHasher, Hash, Hasher};

use bevy::prelude::*;

use crate::camera::MapCamera;
use crate::countries::{lat_lon_to_vec3, CountryLandIndex, GlobeSurface, MapSurface, Nation};
use crate::economy::NationEconomy;
use crate::game::{GlobePresentation, MapView};
use crate::globe::GLOBE_RADIUS;
use crate::map::{flat_project, MapLandBorders};
use crate::nexus::{ChokepointId, ChokepointStatus, NexusState, TacticalVfxEvent};
use crate::settings::GameSettings;
use crate::vfx_smoke::{BillboardVfx, VolumetricSmokeMaterial, VolumetricVfxAssets};
use crate::war::{ActiveWars, WarPhase};
use crate::world3d::front::{to_flat, LatLon, LiveFront, WarFronts};
use crate::world3d::infra::MapInfraRoot;
use crate::world3d::models::{
    spawn_drone_children, spawn_fighter_children, spawn_missile_children, spawn_soldier_children,
    spawn_tank_children, spawn_warship_children, BlenderModelOverrides, PulseGlow, RisingPuff,
    World3dPalette,
};
use crate::world3d::particles::{emit_puff, emit_trail, show_particle, ParticlePools};
use crate::world3d::{
    globe_surface_transform, map_ground_transform, map_sea_transform, map_size, map_tank_transform,
    map_unit_scale,
};

#[derive(Resource, Default)]
pub(crate) struct Military3dSync {
    chokepoint_key: Option<u64>,
    war_key: Option<u64>,
}

/// Strictly over-water sea-channel patrol corridors for the 6 strategic
/// chokepoints (replaces old circular orbits that clipped Taiwan, China,
/// Cairo/Sinai, and Baltic coasts).
pub(crate) fn chokepoint_patrol_corridor(id: ChokepointId) -> ((f32, f32), (f32, f32)) {
    match id {
        ChokepointId::BalticSpine => ((55.25, 16.40), (56.60, 19.60)),
        ChokepointId::Suez => ((26.80, 35.00), (22.60, 37.50)),
        ChokepointId::TaiwanStrait => ((22.90, 118.60), (25.45, 120.55)),
        ChokepointId::Hormuz => ((26.05, 56.95), (24.60, 59.10)),
        ChokepointId::Malacca => ((3.40, 100.65), (5.45, 98.95)),
        ChokepointId::Panama => ((8.15, -79.45), (6.40, -80.10)),
    }
}

#[derive(Component)]
pub(crate) struct ChokepointFleet {
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    speed: f32,
    phase: f32,
    wake_timer: f32,
    on_globe: bool,
    base_scale: f32,
}

#[derive(Component)]
pub(crate) struct WarFrontEntity;

/// Tight close-air-support fighter sortie orbiting right around the active
/// battlefront (never flying cross-continent from Moscow to Kyiv) and firing
/// real sculpted 3D tactical missiles onto opposing armor!
#[derive(Component)]
pub(crate) struct WarCombatSortie {
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    target_lat: f32,
    target_lon: f32,
    curve_offset: Vec2,
    phase: f32,
    speed: f32,
    wake_timer: f32,
    fired_missile: bool,
    on_globe: bool,
}

/// Active frontline MBT tank unit positioned strictly on its side of the
/// border/frontline, riding flush on top of 3D mountains, and firing straight
/// direct-fire APFSDS shells at its opposing tank!
#[derive(Component)]
pub(crate) struct BattleTankUnit {
    lat: f32,
    lon: f32,
    target_lat: f32,
    target_lon: f32,
    base_scale: f32,
    fire_timer: f32,
    fire_period: f32,
    shot_count: u32,
    on_globe: bool,
}

/// Active frontline infantry soldier firing 3-round assault-rifle tracer bursts
/// with real muzzle flashes, gunsmoke puffs, and impact sparks across the front!
#[derive(Component)]
pub(crate) struct BattleSoldierUnit {
    lat: f32,
    lon: f32,
    target_lat: f32,
    target_lon: f32,
    base_scale: f32,
    fire_timer: f32,
    fire_period: f32,
    burst_left: u8,
    burst_timer: f32,
    shot_count: u32,
}

/// Fast straight direct-fire APFSDS tank shell (or thin infantry rifle tracer)
/// streaking from barrel muzzle straight into the opposing unit!
#[derive(Component)]
pub(crate) struct BattleShellTracer {
    from_3d: Vec3,
    to_3d: Vec3,
    to_lat: f32,
    to_lon: f32,
    ridge_clearance: f32,
    elapsed: f32,
    duration: f32,
    on_globe: bool,
    is_bullet: bool,
    from_lat: f32,
    from_lon: f32,
}

/// Real sculpted 3D Air-to-Ground Tactical Missile diving from a frontline
/// fighter's pylon onto opposing armor with continuous volumetric exhaust smoke!
#[derive(Component)]
pub(crate) struct BattleMissile {
    from_3d: Vec3,
    to_3d: Vec3,
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    start_alt_globe: f32,
    elapsed: f32,
    duration: f32,
    exhaust_timer: f32,
    on_globe: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum VolumetricParticleKind {
    BattleSmoke,
    Fireball,
    MissileExhaust,
}

/// Real GPU-shader volumetric smoke, fireball, or missile-exhaust billboard
/// puff swapping cleanly across pre-baked lifecycle material stages!
#[derive(Component)]
pub(crate) struct VolumetricBattleParticle {
    pub kind: VolumetricParticleKind,
    pub elapsed: f32,
    pub duration: f32,
    pub start_scale: f32,
    pub peak_scale: f32,
    pub rise_speed: f32,
    pub drift: Vec2,
    pub on_globe: bool,
    pub last_stage: usize,
}

/// Two opposing units (tanks on land, warships at sea) facing each other.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrontlineTankPair {
    pub att_pos: LatLon,
    pub def_pos: LatLon,
}

/// Computes a compact Close-Air-Support (CAS) fighter corridor tightly centered
/// around a frontline tank duel `(from_side -> target)` so jets NEVER fly
/// cross-continent (e.g. Moscow -> Kyiv or Kharkiv -> Kyiv).
pub(crate) fn compute_cas_corridor(
    from_side: (f32, f32),
    target: (f32, f32),
    curve_sign: f32,
) -> ((f32, f32), (f32, f32), Vec2) {
    let dir = Vec2::new(target.1 - from_side.1, target.0 - from_side.0).normalize_or(Vec2::X);
    let tan = Vec2::new(-dir.y, dir.x);
    let origin = (
        (from_side.0 - dir.y * 0.60 + tan.y * 0.30 * curve_sign).clamp(-80.0, 80.0),
        from_side.1 - dir.x * 0.70 + tan.x * 0.36 * curve_sign,
    );
    let exit = (
        (target.0 + dir.y * 0.55 - tan.y * 0.27 * curve_sign).clamp(-80.0, 80.0),
        target.1 + dir.x * 0.65 - tan.x * 0.32 * curve_sign,
    );
    (origin, exit, tan * (0.28 * curve_sign))
}

/// Picks up to `max_slots` evenly spaced points along a geographic polyline
/// (sorted along its principal variance axis so concave borders like Russia–
/// Ukraine are traversed cleanly from north to south instead of averaging into
/// the interior of Ukraine!).
pub(crate) fn sample_ordered_chain_points(
    points: &[(f32, f32)],
    max_slots: usize,
) -> Vec<(f32, f32)> {
    if points.is_empty() || max_slots == 0 {
        return Vec::new();
    }
    let n = points.len() as f32;
    let mean_lat = points.iter().map(|p| p.0).sum::<f32>() / n;
    let mean_lon = points.iter().map(|p| p.1).sum::<f32>() / n;

    // Principal axis of the border chain (2×2 covariance eigenvector)
    let mut s_xx = 0.0f32;
    let mut s_yy = 0.0f32;
    let mut s_xy = 0.0f32;
    for &(la, lo) in points {
        let dx = lo - mean_lon;
        let dy = la - mean_lat;
        s_xx += dx * dx;
        s_yy += dy * dy;
        s_xy += dx * dy;
    }
    let theta = 0.5 * (2.0 * s_xy).atan2(s_xx - s_yy);
    let axis = Vec2::new(theta.cos(), theta.sin());

    let mut sorted: Vec<(f32, (f32, f32))> = points
        .iter()
        .map(|&(la, lo)| {
            let proj = (lo - mean_lon) * axis.x + (la - mean_lat) * axis.y;
            (proj, (la, lo))
        })
        .collect();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));

    let fracs: &[f32] = match max_slots {
        1 => &[0.50],
        2 => &[0.30, 0.70],
        _ => &[0.20, 0.50, 0.80],
    };
    let last_idx = sorted.len() - 1;
    let mut chosen: Vec<(f32, f32)> = Vec::with_capacity(fracs.len());
    for &f in fracs {
        let idx = ((last_idx as f32) * f).round() as usize;
        chosen.push(sorted[idx.min(last_idx)].1);
    }
    chosen
}

/// Distance between units and the raised border ribbons of the map (half width
/// 0.056): half a tank at the usual zoom, less only where the country is tiny.
const BORDER_CLEARANCE: [f32; 2] = [0.34, 0.20];

/// Looks around `anchor` for two opposing positions that both `stand` (the flag is
/// true for the side the pair advances from), as close as possible to `towards`.
fn face_off(
    anchor: LatLon,
    towards: Vec2,
    stands: impl Fn(bool, LatLon) -> bool,
) -> Option<(LatLon, LatLon)> {
    let cos_lat = anchor.0.to_radians().cos().abs().max(0.32);
    for radius in [0.58f32, 0.44, 0.34] {
        // 0, then 15 degrees to either side, and so on up to the opposite direction.
        for turn in 0..24i32 {
            let side = if turn % 2 == 0 { 1.0 } else { -1.0 };
            let angle = side * ((turn + 1) / 2) as f32 * TAU / 24.0;
            let dir = Vec2::from_angle(angle).rotate(towards);
            let (lat, lon) = (dir.y * radius, dir.x * radius / cos_lat);
            let from = ((anchor.0 - lat).clamp(-82.0, 82.0), anchor.1 - lon);
            let to = ((anchor.0 + lat).clamp(-82.0, 82.0), anchor.1 + lon);
            if stands(true, from) && stands(false, to) {
                return Some((from, to));
            }
        }
    }
    None
}

/// Adds a pair unless it would overlap the ones already placed.
fn push_pair(pairs: &mut Vec<FrontlineTankPair>, new: FrontlineTankPair) {
    const MIN_SAME_SIDE_DIST: f32 = 0.92;
    const MIN_OPPOSING_DIST: f32 = 0.62;
    let far = |a: LatLon, b: LatLon, gap: f32| to_flat(a).distance(to_flat(b)) >= gap;
    if far(new.att_pos, new.def_pos, MIN_OPPOSING_DIST)
        && pairs.iter().all(|p| {
            far(new.att_pos, p.att_pos, MIN_SAME_SIDE_DIST)
                && far(new.def_pos, p.def_pos, MIN_SAME_SIDE_DIST)
                && far(new.att_pos, p.def_pos, MIN_OPPOSING_DIST)
                && far(new.def_pos, p.att_pos, MIN_OPPOSING_DIST)
        })
    {
        pairs.push(new);
    }
}

/// Raised borders close enough to `anchor` to matter for the units around it.
fn borders_near(anchor: LatLon, borders: Option<&MapLandBorders>) -> Vec<(Vec2, Vec2)> {
    let at = to_flat(anchor);
    borders
        .iter()
        .flat_map(|b| &b.raw)
        .filter(|edge| segment_distance(at, edge.a, edge.b) < 1.8)
        .map(|edge| (edge.a, edge.b))
        .collect()
}

fn segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

/// Whether `at` is ground of the winning (or losing) side of the front.
fn holds_ground(front: &LiveFront, land: &CountryLandIndex, winning: bool, at: LatLon) -> bool {
    let (winner, loser) = front.sides();
    let inside = |iso| land.contains_point(iso, f64::from(at.1), f64::from(at.0));
    if inside(loser) {
        front.occupied(at) == winning
    } else {
        winning && inside(winner)
    }
}

/// Up to three pairs of tanks along the real front line: whoever advances stands on
/// its own or conquered ground, the other on what it still holds. Nobody stands at
/// sea or on a raised border (#181, #246).
pub(crate) fn resolve_frontline_tank_pairs(
    front: &LiveFront,
    borders: Option<&MapLandBorders>,
    land: &CountryLandIndex,
) -> Vec<FrontlineTankPair> {
    let mut pairs = Vec::new();
    if front.battle.is_some() || front.overrun() {
        return pairs;
    }
    let attacker_wins = front.sides().0 == front.attacker;
    let place = |pairs: &mut Vec<FrontlineTankPair>, anchor: LatLon| {
        let near = borders_near(anchor, borders);
        let towards = front.push_direction(anchor).unwrap_or(Vec2::X);
        let pair = BORDER_CLEARANCE.iter().find_map(|&clearance| {
            face_off(anchor, towards, |winning, at| {
                let p = to_flat(at);
                near.iter()
                    .all(|&(a, b)| segment_distance(p, a, b) >= clearance)
                    && holds_ground(front, land, winning, at)
            })
        });
        if let Some((from, to)) = pair {
            let (att_pos, def_pos) = if attacker_wins {
                (from, to)
            } else {
                (to, from)
            };
            push_pair(pairs, FrontlineTankPair { att_pos, def_pos });
        }
    };
    for anchor in sample_ordered_chain_points(&front.line, 3) {
        place(&mut pairs, anchor);
    }
    // A corner of the front may have no room: look along the rest of it.
    if pairs.is_empty() {
        let every = (front.line.len() / 12).max(1);
        for &anchor in front.line.iter().step_by(every) {
            place(&mut pairs, anchor);
            if pairs.len() >= 2 {
                break;
            }
        }
    }
    pairs
}

/// Up to two pairs of warships around the point where the fleets meet.
pub(crate) fn resolve_naval_pairs(
    front: &LiveFront,
    land: &CountryLandIndex,
) -> Vec<FrontlineTankPair> {
    let mut pairs = Vec::new();
    let Some(battle) = front.battle else {
        return pairs;
    };
    let towards = front.sea_direction();
    let at_sea = |_: bool, at: LatLon| {
        [
            (0.0, 0.0),
            (0.18, 0.0),
            (-0.18, 0.0),
            (0.0, 0.18),
            (0.0, -0.18),
        ]
        .iter()
        .all(|(lat, lon)| !land.is_any_land(f64::from(at.1 + lon), f64::from(at.0 + lat)))
    };
    let flank = towards.perp() * 0.95;
    for shift in [Vec2::ZERO, flank, -flank] {
        let anchor = (battle.0 + shift.y, battle.1 + shift.x);
        if let Some((att_pos, def_pos)) = face_off(anchor, towards, at_sea) {
            push_pair(&mut pairs, FrontlineTankPair { att_pos, def_pos });
        }
        if pairs.len() == 2 {
            break;
        }
    }
    pairs
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TrailKind {
    Wake,
    Contrail,
}

/// Expanding & dissolving particle for ship sea-foam wakes and
/// fighter/airliner high-altitude contrails, reused through `ParticlePools`.
#[derive(Component)]
pub(crate) struct TrailParticle {
    pub kind: TrailKind,
    pub view: MapView,
    pub elapsed: f32,
    pub duration: f32,
    pub start_scale: f32,
    pub peak_scale: f32,
}

#[derive(Clone, Copy)]
enum TacticalProjectileKind {
    CyberPulse,
    StrikeDrone,
    EscortWave,
}

#[derive(Component)]
pub(crate) struct TacticalArcProjectile {
    kind: TacticalProjectileKind,
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    elapsed: f32,
    delay: f32,
    duration: f32,
    on_globe: bool,
    spawned_impact: bool,
}

#[derive(Component)]
pub(crate) struct ExpandingShockwave {
    elapsed: f32,
    duration: f32,
    start_scale: f32,
    end_scale: f32,
}

/// Degrees of ground from top to bottom of the given view.
fn zoom_height(view: MapView, cameras: &Query<(&MapCamera, &GlobalTransform)>) -> Option<f32> {
    let (map, transform) = cameras.iter().next()?;
    Some(match view {
        MapView::Map => map.height,
        MapView::Globe => crate::camera::globe_visible_height(transform.translation().length()),
    })
}

/// Map size of a unit, in degrees, turned into globe units: at the same zoom it
/// covers the same ground on both views (#182).
fn globe_unit_scale(visible_height: f32, base: f32) -> f32 {
    map_unit_scale(visible_height, base).to_radians() * GLOBE_RADIUS
}

/// Seats a unit on the globe with its nose towards `target`.
fn globe_unit_transform(at: LatLon, target: LatLon, scale: f32) -> Transform {
    let up = lat_lon_to_vec3(at.0, at.1, 1.0);
    let ahead = lat_lon_to_vec3(target.0, target.1, 1.0) - up;
    Transform::from_translation(up * (GLOBE_RADIUS + 0.0145))
        .looking_to(ahead.normalize_or(Vec3::X), up)
        .with_scale(Vec3::splat(scale))
}

/// Keeps the tanks on the globe in proportion while the player zooms.
pub(crate) fn scale_globe_tanks(
    view: Res<State<MapView>>,
    cameras: Query<(&MapCamera, &GlobalTransform)>,
    mut tanks: Query<(&BattleTankUnit, &mut Transform)>,
) {
    if *view != MapView::Globe {
        return;
    }
    let Some(height) = zoom_height(MapView::Globe, &cameras) else {
        return;
    };
    for (tank, mut transform) in &mut tanks {
        let scale = Vec3::splat(globe_unit_scale(height, tank.base_scale));
        if tank.on_globe && transform.scale != scale {
            transform.scale = scale;
        }
    }
}

/// One warship of a naval battle on both views, cruising a short way across the
/// line of fire. The larger ship leads; a red ring marks the enemy.
#[allow(clippy::too_many_arguments)]
fn spawn_battle_ship(
    commands: &mut Commands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    (m_vis, g_vis): (Visibility, Visibility),
    (map_h, sea_z): (f32, f32),
    at: LatLon,
    target: LatLon,
    leader: bool,
    friendly: bool,
) {
    let across = Vec2::new(target.1 - at.1, target.0 - at.0)
        .normalize_or(Vec2::X)
        .perp()
        * 0.12;
    let ring = (!friendly).then(|| palette.neon_crimson.clone());
    for on_globe in [false, true] {
        let base_scale = match (on_globe, leader) {
            (false, true) => map_size::CARRIER,
            (false, false) => map_size::WARSHIP,
            (true, true) => 0.022,
            (true, false) => 0.017,
        };
        let mut ship = commands.spawn((
            Name::new("NavalBattleShip"),
            WarFrontEntity,
            ChokepointFleet {
                from_lat: at.0 - across.y,
                from_lon: at.1 - across.x,
                to_lat: at.0 + across.y,
                to_lon: at.1 + across.x,
                speed: 0.12,
                phase: if friendly { 0.3 } else { 1.1 },
                wake_timer: 0.0,
                on_globe,
                base_scale,
            },
            Pickable::IGNORE,
        ));
        if on_globe {
            ship.insert((
                GlobeSurface,
                g_vis,
                globe_surface_transform(at.0, at.1, 0.018, base_scale, 0.0),
            ));
        } else {
            let scale = map_unit_scale(map_h, base_scale);
            ship.insert((
                MapSurface,
                m_vis,
                map_sea_transform(at.0, at.1, sea_z, 0.022, scale, 0.0),
            ));
        }
        ship.with_children(|parent| {
            spawn_warship_children(parent, palette, overrides, leader, ring.clone());
        });
    }
}

fn flat_vis(view: MapView) -> Visibility {
    if view == MapView::Map {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

fn globe_vis(view: MapView) -> Visibility {
    if view == MapView::Globe {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

/// Spawns orbiting 3D Naval Task Forces (Frigate when Open; Aircraft Carrier +
/// Escorts + Pulsing Radar Ring when Tension/Blockaded) at all 6 global
/// strategic chokepoints on BOTH the 2.5D flat map and the 3D globe.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_chokepoint_fleets(
    mut commands: Commands,
    view: Res<State<MapView>>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    overrides: Res<BlenderModelOverrides>,
    nexus: Res<NexusState>,
    cameras: Query<&MapCamera>,
    existing: Query<Entity, (With<ChokepointFleet>, Without<WarFrontEntity>)>,
    mut sync: ResMut<Military3dSync>,
) {
    let mut hasher = DefaultHasher::new();
    for cp in &nexus.chokepoints {
        (cp.id, cp.status as u8).hash(&mut hasher);
    }
    let key = Some(hasher.finish());
    if key == sync.chokepoint_key {
        return;
    }
    sync.chokepoint_key = key;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let map_h = cameras.iter().next().map_or(48.0, |c| c.height);
    let m_vis = flat_vis(**view);
    let g_vis = globe_vis(**view);
    let sea_z = crate::terrain::map_sea_z(*presentation);

    for (idx, cp) in nexus.chokepoints.iter().enumerate() {
        let ((from_lat, from_lon), (to_lat, to_lon)) = chokepoint_patrol_corridor(cp.id);
        let (is_carrier, ring_mat, ship_count) = match cp.status {
            ChokepointStatus::Open => (false, None, 1usize),
            ChokepointStatus::Tension => (true, Some(palette.neon_amber.clone()), 2usize),
            ChokepointStatus::Blockaded => (true, Some(palette.neon_crimson.clone()), 2usize),
        };

        for s_idx in 0..ship_count {
            let carrier_here = is_carrier && s_idx == 0;
            let phase_init = ((idx as f32) * 0.29 + (s_idx as f32) * 0.34).rem_euclid(2.0);
            let base_map_scale = if carrier_here {
                map_size::CARRIER
            } else {
                map_size::WARSHIP
            };
            let m_scale = map_unit_scale(map_h, base_map_scale);
            let ring = if s_idx == 0 { ring_mat.clone() } else { None };
            let patrol_speed = if carrier_here { 0.14 } else { 0.19 };

            // 2.5D Flat Map warship sailing strictly inside open-water sea channel
            commands
                .spawn((
                    Name::new(format!("MapChokepointFleet {}", cp.id.short_label())),
                    MapSurface,
                    m_vis,
                    map_sea_transform(from_lat, from_lon, sea_z, 0.022, m_scale, 0.0),
                    ChokepointFleet {
                        from_lat,
                        from_lon,
                        to_lat,
                        to_lon,
                        speed: patrol_speed,
                        phase: phase_init,
                        wake_timer: (s_idx as f32) * 0.07,
                        on_globe: false,
                        base_scale: base_map_scale,
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_warship_children(
                        parent,
                        &palette,
                        &overrides,
                        carrier_here,
                        ring.clone(),
                    );
                });

            // 3D Globe warship
            let g_scale = if carrier_here { 0.031 } else { 0.017 };
            commands
                .spawn((
                    Name::new(format!("GlobeChokepointFleet {}", cp.id.short_label())),
                    GlobeSurface,
                    g_vis,
                    globe_surface_transform(from_lat, from_lon, 0.018, g_scale, 0.0),
                    ChokepointFleet {
                        from_lat,
                        from_lon,
                        to_lat,
                        to_lon,
                        speed: patrol_speed,
                        phase: phase_init,
                        wake_timer: (s_idx as f32) * 0.07,
                        on_globe: true,
                        base_scale: g_scale,
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_warship_children(parent, &palette, &overrides, carrier_here, ring);
                });
        }
    }
}

/// Spawns Cross-Border 3D Armored Tank Platoons (seated strictly on top of
/// 3D mountains, facing each other across the border/conquest line and firing
/// straight direct-fire APFSDS rounds) + Tight Frontline Close-Air-Support
/// Fighters firing real sculpted 3D Tactical Missiles!
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_war_front_units(
    mut commands: Commands,
    view: Res<State<MapView>>,
    palette: Res<World3dPalette>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    overrides: Res<BlenderModelOverrides>,
    wars: Res<ActiveWars>,
    borders: Option<Res<MapLandBorders>>,
    land_index: Option<Res<CountryLandIndex>>,
    fronts: Res<WarFronts>,
    nations: Query<(&Nation, &NationEconomy)>,
    cameras: Query<(&MapCamera, &GlobalTransform)>,
    presentation: Res<GlobePresentation>,
    existing: Query<Entity, With<WarFrontEntity>>,
    mut sync: ResMut<Military3dSync>,
    player: Res<crate::economy::PlayerNation>,
) {
    let p_iso = player.iso();
    let player_eco = nations
        .iter()
        .find(|(n, _)| n.iso_num == p_iso)
        .map(|(_, e)| e);
    let player_unrest = player_eco.is_some_and(|e| e.stability_pct < 48.0 || e.approval_pct < 36.0);
    let player_grid_stress = player_eco.is_some_and(|e| e.energy_reserve_ratio < 0.94);

    // The player is part of the key: loading another nation's save flips the
    // friend/foe liveries and moves the domestic unrest markers.
    let mut hasher = DefaultHasher::new();
    (p_iso, player_unrest, player_grid_stress).hash(&mut hasher);
    fronts.revision.hash(&mut hasher);
    let key = Some(hasher.finish());
    if key == sync.war_key {
        return;
    }
    sync.war_key = key;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let map_h = cameras.iter().next().map_or(24.0, |(c, _)| c.height);
    let globe_h = zoom_height(MapView::Globe, &cameras).unwrap_or(60.0);
    let sea_z = crate::terrain::map_sea_z(*presentation);
    let m_vis = flat_vis(**view);
    let g_vis = globe_vis(**view);
    let tank_base_scale = map_size::TANK;
    let tank_map_scale = map_unit_scale(map_h, tank_base_scale);
    let tank_footprint = (tank_map_scale * 0.55).clamp(0.09, 0.42);
    let soldier_base_scale = map_size::SOLDIER;
    let soldier_map_scale = map_unit_scale(map_h, soldier_base_scale);

    // 1. Active War Fronts: True Cross-Border Armored Platoons + Tight Frontline
    //    Close-Air-Support Fighters firing real 3D missiles!
    for (idx, front) in wars
        .fronts
        .iter()
        .filter(|w| w.phase == WarPhase::Fighting)
        .enumerate()
    {
        let (Some(live), Some(land)) = (
            fronts.get(&front.attacker, &front.defender),
            land_index.as_deref(),
        ) else {
            continue;
        };
        let tank_pairs = resolve_frontline_tank_pairs(live, borders.as_deref(), land);
        let naval_pairs = resolve_naval_pairs(live, land);
        let attacker_wins = live.sides().0 == front.attacker;
        let att_friendly = front.attacker == p_iso;
        let def_friendly = front.defender == p_iso || !att_friendly;

        for (slot, pair) in tank_pairs.iter().enumerate() {
            let a_pos = pair.att_pos;
            let d_pos = pair.def_pos;

            // Compute EXACT flat-map heading directly from each tank to its
            // paired opposing tank so cannons aim dead-straight at each other!
            let p_a = flat_project(f64::from(a_pos.1), f64::from(a_pos.0));
            let p_d = flat_project(f64::from(d_pos.1), f64::from(d_pos.0));
            let att_heading = (p_d.y - p_a.y).atan2(p_d.x - p_a.x) - FRAC_PI_2;
            let def_heading = (p_a.y - p_d.y).atan2(p_a.x - p_d.x) - FRAC_PI_2;

            let period_a = 1.10 + (slot as f32) * 0.28;
            let period_d = 1.18 + ((2usize.saturating_sub(slot)) as f32) * 0.26;

            // Flat-map attacker tank seated flush ON TOP of mountains!
            commands
                .spawn((
                    Name::new(format!("WarTankAtt {}_{slot}", front.attacker)),
                    MapSurface,
                    MapInfraRoot {
                        base_scale: tank_base_scale,
                    },
                    WarFrontEntity,
                    BattleTankUnit {
                        lat: a_pos.0,
                        lon: a_pos.1,
                        target_lat: d_pos.0,
                        target_lon: d_pos.1,
                        base_scale: tank_base_scale,
                        fire_timer: (slot as f32) * 0.42 + (idx as f32) * 0.21,
                        fire_period: period_a,
                        shot_count: slot as u32,
                        on_globe: false,
                    },
                    m_vis,
                    map_tank_transform(
                        a_pos.0,
                        a_pos.1,
                        tank_footprint,
                        tank_map_scale,
                        att_heading,
                    ),
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_tank_children(parent, &palette, &overrides, att_friendly);
                });

            // Flat-map defender tank seated flush ON TOP of mountains!
            commands
                .spawn((
                    Name::new(format!("WarTankDef {}_{slot}", front.defender)),
                    MapSurface,
                    MapInfraRoot {
                        base_scale: tank_base_scale,
                    },
                    WarFrontEntity,
                    BattleTankUnit {
                        lat: d_pos.0,
                        lon: d_pos.1,
                        target_lat: a_pos.0,
                        target_lon: a_pos.1,
                        base_scale: tank_base_scale,
                        fire_timer: 0.62 + (slot as f32) * 0.44 + (idx as f32) * 0.17,
                        fire_period: period_d,
                        shot_count: (slot + 5) as u32,
                        on_globe: false,
                    },
                    m_vis,
                    map_tank_transform(
                        d_pos.0,
                        d_pos.1,
                        tank_footprint,
                        tank_map_scale,
                        def_heading,
                    ),
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_tank_children(parent, &palette, &overrides, def_friendly);
                });

            // Flanking 2-soldier tactical infantry fireteams alongside each
            // tank platoon on the 2.5D strategic map (loads `models/soldier.glb`!).
            let front_dir = Vec2::new(d_pos.1 - a_pos.1, d_pos.0 - a_pos.0).normalize_or(Vec2::X);
            let flank_tan = Vec2::new(-front_dir.y, front_dir.x);
            let near = borders_near(a_pos, borders.as_deref());
            for (f_idx, &side_sign) in [-1.0f32, 1.0].iter().enumerate() {
                let lat_off = flank_tan.y * 0.24 * side_sign - front_dir.y * 0.08;
                let lon_off = flank_tan.x * 0.28 * side_sign - front_dir.x * 0.08;
                let s_att = (a_pos.0 + lat_off, a_pos.1 + lon_off);
                let s_def = (d_pos.0 - lat_off, d_pos.1 - lon_off);
                let clear = |at: LatLon| {
                    let p = to_flat(at);
                    near.iter().all(|&(a, b)| segment_distance(p, a, b) >= 0.10)
                };
                if !(clear(s_att)
                    && clear(s_def)
                    && holds_ground(live, land, attacker_wins, s_att)
                    && holds_ground(live, land, !attacker_wins, s_def))
                {
                    continue;
                }

                let s_att_heading = (flat_project(f64::from(s_def.1), f64::from(s_def.0)).y
                    - flat_project(f64::from(s_att.1), f64::from(s_att.0)).y)
                    .atan2(
                        flat_project(f64::from(s_def.1), f64::from(s_def.0)).x
                            - flat_project(f64::from(s_att.1), f64::from(s_att.0)).x,
                    )
                    - FRAC_PI_2;
                let s_def_heading = (flat_project(f64::from(s_att.1), f64::from(s_att.0)).y
                    - flat_project(f64::from(s_def.1), f64::from(s_def.0)).y)
                    .atan2(
                        flat_project(f64::from(s_att.1), f64::from(s_att.0)).x
                            - flat_project(f64::from(s_def.1), f64::from(s_def.0)).x,
                    )
                    - FRAC_PI_2;

                commands
                    .spawn((
                        Name::new(format!("WarSoldierAtt {}_{slot}_{f_idx}", front.attacker)),
                        MapSurface,
                        MapInfraRoot {
                            base_scale: soldier_base_scale,
                        },
                        WarFrontEntity,
                        BattleSoldierUnit {
                            lat: s_att.0,
                            lon: s_att.1,
                            target_lat: s_def.0,
                            target_lon: s_def.1,
                            base_scale: soldier_base_scale,
                            fire_timer: 0.25 + (slot as f32) * 0.37 + (f_idx as f32) * 0.43,
                            fire_period: 1.45 + (f_idx as f32) * 0.32,
                            burst_left: 0,
                            burst_timer: 0.0,
                            shot_count: (slot * 3 + f_idx) as u32,
                        },
                        m_vis,
                        map_ground_transform(
                            s_att.0,
                            s_att.1,
                            0.02,
                            soldier_map_scale,
                            s_att_heading,
                        ),
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        spawn_soldier_children(parent, &palette, &overrides, att_friendly);
                    });

                commands
                    .spawn((
                        Name::new(format!("WarSoldierDef {}_{slot}_{f_idx}", front.defender)),
                        MapSurface,
                        MapInfraRoot {
                            base_scale: soldier_base_scale,
                        },
                        WarFrontEntity,
                        BattleSoldierUnit {
                            lat: s_def.0,
                            lon: s_def.1,
                            target_lat: s_att.0,
                            target_lon: s_att.1,
                            base_scale: soldier_base_scale,
                            fire_timer: 0.85 + (slot as f32) * 0.33 + (f_idx as f32) * 0.41,
                            fire_period: 1.52 + (f_idx as f32) * 0.29,
                            burst_left: 0,
                            burst_timer: 0.0,
                            shot_count: (slot * 5 + f_idx + 11) as u32,
                        },
                        m_vis,
                        map_ground_transform(
                            s_def.0,
                            s_def.1,
                            0.02,
                            soldier_map_scale,
                            s_def_heading,
                        ),
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        spawn_soldier_children(parent, &palette, &overrides, def_friendly);
                    });
            }

            // 3D Globe tanks (keep 2 crisp pairs per front)
            if slot < 2 {
                commands
                    .spawn((
                        Name::new(format!("GlobeWarTankAtt {}_{slot}", front.attacker)),
                        GlobeSurface,
                        WarFrontEntity,
                        BattleTankUnit {
                            lat: a_pos.0,
                            lon: a_pos.1,
                            target_lat: d_pos.0,
                            target_lon: d_pos.1,
                            base_scale: tank_base_scale,
                            fire_timer: (slot as f32) * 0.48,
                            fire_period: period_a,
                            shot_count: slot as u32,
                            on_globe: true,
                        },
                        g_vis,
                        globe_unit_transform(
                            a_pos,
                            d_pos,
                            globe_unit_scale(globe_h, tank_base_scale),
                        ),
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        spawn_tank_children(parent, &palette, &overrides, att_friendly);
                    });
                commands
                    .spawn((
                        Name::new(format!("GlobeWarTankDef {}_{slot}", front.defender)),
                        GlobeSurface,
                        WarFrontEntity,
                        BattleTankUnit {
                            lat: d_pos.0,
                            lon: d_pos.1,
                            target_lat: a_pos.0,
                            target_lon: a_pos.1,
                            base_scale: tank_base_scale,
                            fire_timer: 0.72 + (slot as f32) * 0.48,
                            fire_period: period_d,
                            shot_count: (slot + 5) as u32,
                            on_globe: true,
                        },
                        g_vis,
                        globe_unit_transform(
                            d_pos,
                            a_pos,
                            globe_unit_scale(globe_h, tank_base_scale),
                        ),
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        spawn_tank_children(parent, &palette, &overrides, def_friendly);
                    });
            }
        }

        // Before a landing the war is fought between fleets (#246).
        for (slot, pair) in naval_pairs.iter().enumerate() {
            for (from, to, friendly) in [
                (pair.att_pos, pair.def_pos, att_friendly),
                (pair.def_pos, pair.att_pos, def_friendly),
            ] {
                spawn_battle_ship(
                    &mut commands,
                    &palette,
                    &overrides,
                    (m_vis, g_vis),
                    (map_h, sea_z),
                    from,
                    to,
                    slot == 0,
                    friendly,
                );
            }
        }
        let tank_pairs = if naval_pairs.is_empty() {
            tank_pairs
        } else {
            naval_pairs
        };

        // Slightly larger Close-Air-Support fighters flying COMPACT tactical
        // runs RIGHT AROUND the active tank battlefront (never Moscow->Kyiv or
        // Kharkiv->Kyiv!) and firing real sculpted 3D missiles onto opposing tanks!
        if let Some(primary) = tank_pairs.get(tank_pairs.len() / 2).or(tank_pairs.first()) {
            let flank = tank_pairs.first().copied().unwrap_or(*primary);
            let south = tank_pairs.last().copied().unwrap_or(*primary);

            let (a0_o, a0_e, a0_c) = compute_cas_corridor(primary.att_pos, primary.def_pos, 1.0);
            let (a1_o, a1_e, a1_c) = compute_cas_corridor(flank.att_pos, flank.def_pos, -1.0);
            let (d0_o, d0_e, d0_c) = compute_cas_corridor(south.def_pos, south.att_pos, 1.0);

            let sorties_cfg = [
                (
                    a0_o,
                    a0_e,
                    primary.def_pos,
                    a0_c,
                    att_friendly,
                    0.115f32,
                    (idx as f32 * 0.27) % 1.0,
                ),
                (
                    a1_o,
                    a1_e,
                    flank.def_pos,
                    a1_c,
                    att_friendly,
                    0.108f32,
                    (idx as f32 * 0.27 + 0.50) % 1.0,
                ),
                (
                    d0_o,
                    d0_e,
                    south.att_pos,
                    d0_c,
                    def_friendly,
                    0.118f32,
                    (idx as f32 * 0.27 + 0.25) % 1.0,
                ),
            ];

            for (s_idx, (origin, exit, target, curve_offset, friendly, speed, start_phase)) in
                sorties_cfg.into_iter().enumerate()
            {
                for on_globe in [false, true] {
                    if on_globe && s_idx == 1 {
                        continue;
                    }
                    let mut entity = commands.spawn((
                        Name::new(format!(
                            "WarSortieFighter {idx}_{s_idx}_{}",
                            u8::from(on_globe)
                        )),
                        if on_globe { g_vis } else { m_vis },
                        WarFrontEntity,
                        WarCombatSortie {
                            from_lat: origin.0,
                            from_lon: origin.1,
                            to_lat: exit.0,
                            to_lon: exit.1,
                            target_lat: target.0,
                            target_lon: target.1,
                            curve_offset,
                            phase: start_phase,
                            speed,
                            wake_timer: 0.0,
                            fired_missile: false,
                            on_globe,
                        },
                        // Slightly larger, unmistakable 5th-gen fighter silhouette!
                        Transform::from_scale(Vec3::splat(if on_globe {
                            globe_unit_scale(globe_h, map_size::FIGHTER)
                        } else {
                            map_unit_scale(map_h, map_size::FIGHTER)
                        })),
                        Pickable::IGNORE,
                    ));
                    if on_globe {
                        entity.insert(GlobeSurface);
                    } else {
                        entity.insert(MapSurface);
                    }
                    entity.with_children(|parent| {
                        spawn_fighter_children(parent, &palette, &overrides, friendly);
                    });
                }
            }
        }
    }

    // 2. Player domestic unrest -> real rising volumetric protest smoke over capital.
    if let Some(player) = player_eco {
        let p_lat = player.lat as f32;
        let p_lon = player.lon as f32;
        if player_unrest {
            commands
                .spawn((
                    Name::new("MapProtestPlume"),
                    MapSurface,
                    WarFrontEntity,
                    m_vis,
                    map_ground_transform(p_lat, p_lon, 0.04, tank_map_scale, 0.0),
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Mesh3d(palette.thin_torus.clone()),
                        MeshMaterial3d(palette.neon_crimson.clone()),
                        Transform::from_xyz(0.0, 0.08, 0.0),
                        PulseGlow {
                            min_scale: 0.85,
                            max_scale: 1.55,
                            speed: 3.0,
                            phase: 0.0,
                        },
                        Pickable::IGNORE,
                    ));
                    if let Some(vfx) = volumetric.as_deref() {
                        for p in 0..2 {
                            parent.spawn((
                                Mesh3d(vfx.billboard_quad.clone()),
                                MeshMaterial3d(vfx.battle_smoke_for_age(0.28 + p as f32 * 0.34)),
                                Transform::from_xyz(p as f32 * 0.14 - 0.07, 0.45, 0.0)
                                    .with_scale(Vec3::splat(0.75 + p as f32 * 0.22)),
                                BillboardVfx {
                                    roll: p as f32 * 2.1,
                                    roll_speed: 0.35 - p as f32 * 0.60,
                                    cloud_layer: false,
                                },
                                RisingPuff {
                                    base_y: 0.32,
                                    rise: 1.05,
                                    speed: 0.48,
                                    phase: p as f32 * 0.5,
                                },
                                Pickable::IGNORE,
                            ));
                        }
                    }
                });
        }
        if player_grid_stress {
            commands.spawn((
                Name::new("MapGridStressRing"),
                MapSurface,
                WarFrontEntity,
                m_vis,
                Mesh3d(palette.ring_torus.clone()),
                MeshMaterial3d(palette.neon_amber.clone()),
                map_ground_transform(p_lat, p_lon, 0.032, tank_map_scale * 1.4, 0.0),
                PulseGlow {
                    min_scale: tank_map_scale * 1.15,
                    max_scale: tank_map_scale * 1.95,
                    speed: 2.5,
                    phase: 1.2,
                },
                Pickable::IGNORE,
            ));
        }
    }
}

/// Drains `nexus.pending_vfx` and launches live animated 3D Cyber Arcs,
/// Tactical Missile/Drone Raids, Naval Escort waves, and AI Construction pulses!
#[allow(clippy::too_many_arguments)]
pub(crate) fn drain_tactical_vfx(
    mut commands: Commands,
    view: Res<State<MapView>>,
    palette: Res<World3dPalette>,
    cameras: Query<&MapCamera>,
    overrides: Res<BlenderModelOverrides>,
    mut nexus: ResMut<NexusState>,
) {
    if nexus.pending_vfx.is_empty() {
        return;
    }
    let m_vis = flat_vis(**view);
    let g_vis = globe_vis(**view);

    let map_h = cameras.iter().next().map_or(24.0, |c| c.height);
    for event in nexus.pending_vfx.drain(..) {
        match event {
            TacticalVfxEvent::CyberArc {
                from_lat,
                from_lon,
                to_lat,
                to_lon,
            } => {
                for wave in 0..4 {
                    for on_globe in [false, true] {
                        let e = commands
                            .spawn((
                                Name::new(format!("CyberArcPacket {wave}")),
                                if on_globe { g_vis } else { m_vis },
                                Mesh3d(palette.tank_shell.clone()),
                                MeshMaterial3d(if wave % 2 == 0 {
                                    palette.neon_cyan.clone()
                                } else {
                                    palette.neon_violet.clone()
                                }),
                                Transform::from_scale(Vec3::splat(if on_globe {
                                    0.048
                                } else {
                                    0.95
                                })),
                                TacticalArcProjectile {
                                    kind: TacticalProjectileKind::CyberPulse,
                                    from_lat,
                                    from_lon,
                                    to_lat,
                                    to_lon,
                                    elapsed: 0.0,
                                    delay: wave as f32 * 0.28,
                                    duration: 2.6,
                                    on_globe,
                                    spawned_impact: false,
                                },
                                Pickable::IGNORE,
                            ))
                            .id();
                        if on_globe {
                            commands.entity(e).insert(GlobeSurface);
                        } else {
                            commands.entity(e).insert(MapSurface);
                        }
                    }
                }
            }
            TacticalVfxEvent::DroneRaid {
                from_lat,
                from_lon,
                to_lat,
                to_lon,
            } => {
                for d in 0..3 {
                    let spread = (d as f32 - 1.0) * 0.7;
                    for on_globe in [false, true] {
                        let mut entity = commands.spawn((
                            Name::new(format!("StrikeMissileVfx {d}")),
                            if on_globe { g_vis } else { m_vis },
                            Transform::from_scale(Vec3::splat(if on_globe {
                                0.028
                            } else {
                                map_unit_scale(map_h, map_size::DRONE)
                            })),
                            TacticalArcProjectile {
                                kind: TacticalProjectileKind::StrikeDrone,
                                from_lat: from_lat + spread * 0.3,
                                from_lon: from_lon + spread * 0.4,
                                to_lat,
                                to_lon,
                                elapsed: 0.0,
                                delay: d as f32 * 0.22,
                                duration: 3.1,
                                on_globe,
                                spawned_impact: false,
                            },
                            Pickable::IGNORE,
                        ));
                        if on_globe {
                            entity.insert(GlobeSurface);
                        } else {
                            entity.insert(MapSurface);
                        }
                        entity.with_children(|parent| {
                            spawn_drone_children(parent, &palette, &overrides);
                        });
                    }
                }
            }
            TacticalVfxEvent::NavalEscort {
                from_lat,
                from_lon,
                to_lat,
                to_lon,
            } => {
                for on_globe in [false, true] {
                    let mut entity = commands.spawn((
                        Name::new("NavalEscortStrikeGroup"),
                        if on_globe { g_vis } else { m_vis },
                        Transform::from_scale(Vec3::splat(if on_globe {
                            0.028
                        } else {
                            map_unit_scale(map_h, map_size::CARRIER)
                        })),
                        TacticalArcProjectile {
                            kind: TacticalProjectileKind::EscortWave,
                            from_lat,
                            from_lon,
                            to_lat,
                            to_lon,
                            elapsed: 0.0,
                            delay: 0.0,
                            duration: 3.6,
                            on_globe,
                            spawned_impact: false,
                        },
                        Pickable::IGNORE,
                    ));
                    if on_globe {
                        entity.insert(GlobeSurface);
                    } else {
                        entity.insert(MapSurface);
                    }
                    entity.with_children(|parent| {
                        spawn_warship_children(
                            parent,
                            &palette,
                            &overrides,
                            true,
                            Some(palette.neon_cyan.clone()),
                        );
                    });
                }
            }
            TacticalVfxEvent::SitePulse { lat, lon, is_ai } => {
                let mat = if is_ai {
                    palette.neon_violet.clone()
                } else {
                    palette.neon_cyan.clone()
                };
                commands.spawn((
                    Name::new("MapSitePulseRing"),
                    MapSurface,
                    m_vis,
                    Mesh3d(palette.ring_torus.clone()),
                    MeshMaterial3d(mat.clone()),
                    map_ground_transform(lat, lon, 0.05, 0.6, 0.0),
                    ExpandingShockwave {
                        elapsed: 0.0,
                        duration: 1.8,
                        start_scale: 0.6,
                        end_scale: 4.2,
                    },
                    Pickable::IGNORE,
                ));
                commands.spawn((
                    Name::new("GlobeSitePulseRing"),
                    GlobeSurface,
                    g_vis,
                    Mesh3d(palette.ring_torus.clone()),
                    MeshMaterial3d(mat),
                    globe_surface_transform(lat, lon, 0.03, 0.03, 0.0),
                    ExpandingShockwave {
                        elapsed: 0.0,
                        duration: 1.8,
                        start_scale: 0.03,
                        end_scale: 0.22,
                    },
                    Pickable::IGNORE,
                ));
            }
        }
    }
}

/// Spawns a sculpted 3D Tactical Missile launched directly from a frontline
/// fighter's wing pylon onto an opposing armor position!
#[allow(clippy::too_many_arguments)]
fn spawn_battle_missile(
    commands: &mut Commands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    on_globe: bool,
    vis: Visibility,
    from_3d: Vec3,
    to_3d: Vec3,
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    start_alt_globe: f32,
    map_h: f32,
) {
    let scale = if on_globe {
        0.016
    } else {
        map_unit_scale(map_h, map_size::MISSILE)
    };
    let fwd = (to_3d - from_3d).normalize_or(Vec3::NEG_Z);
    let up = if on_globe {
        from_3d.normalize_or(Vec3::Y)
    } else {
        Vec3::Z
    };
    let mut tf = Transform::from_translation(from_3d).with_scale(Vec3::splat(scale));
    tf.look_to(fwd, up);

    let mut entity = commands.spawn((
        Name::new("TacticalAirMissile3D"),
        vis,
        tf,
        BattleMissile {
            from_3d,
            to_3d,
            from_lat,
            from_lon,
            to_lat,
            to_lon,
            start_alt_globe,
            elapsed: 0.0,
            duration: if on_globe { 0.72 } else { 0.86 },
            exhaust_timer: 0.0,
            on_globe,
        },
        Pickable::IGNORE,
    ));
    if on_globe {
        entity.insert(GlobeSurface);
    } else {
        entity.insert(MapSurface);
    }
    entity.with_children(|parent| {
        spawn_missile_children(parent, palette, overrides);
    });
}

/// Animates chokepoint naval patrols, tight frontline fighter sorties (firing
/// real sculpted 3D missiles!), live tactical VFX trajectories, and shockwaves.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn animate_military_and_vfx(
    mut commands: Commands,
    time: Res<Time>,
    view: Res<State<MapView>>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    overrides: Res<BlenderModelOverrides>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<(&MapCamera, &GlobalTransform)>,
    mut fleets: Query<
        (&mut ChokepointFleet, &mut Transform),
        (
            Without<WarCombatSortie>,
            Without<TacticalArcProjectile>,
            Without<ExpandingShockwave>,
        ),
    >,
    mut sorties: Query<
        (&mut WarCombatSortie, &mut Transform),
        (
            Without<ChokepointFleet>,
            Without<TacticalArcProjectile>,
            Without<ExpandingShockwave>,
        ),
    >,
    mut projectiles: Query<
        (Entity, &mut TacticalArcProjectile, &mut Transform),
        (
            Without<ChokepointFleet>,
            Without<WarCombatSortie>,
            Without<ExpandingShockwave>,
        ),
    >,
    mut shockwaves: Query<
        (Entity, &mut ExpandingShockwave, &mut Transform),
        (
            Without<ChokepointFleet>,
            Without<WarCombatSortie>,
            Without<TacticalArcProjectile>,
        ),
    >,
) {
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced { 0.0 } else { time.delta_secs() };
    // Zoom of the view on screen: only that one is animated.
    let map_h = zoom_height(**view, &cameras).unwrap_or(48.0);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    let m_vis = flat_vis(**view);
    let g_vis = globe_vis(**view);
    let sea_z = crate::terrain::map_sea_z(*presentation);

    // 1. Over-water sea-channel naval task forces at the 6 strategic chokepoints
    for (mut fleet, mut tf) in &mut fleets {
        fleet.phase = (fleet.phase + fleet.speed * dt).rem_euclid(2.0);
        let (raw_u, rev) = if fleet.phase <= 1.0 {
            (fleet.phase, false)
        } else {
            (2.0 - fleet.phase, true)
        };
        let u = raw_u * raw_u * (3.0 - 2.0 * raw_u);
        let lat = fleet.from_lat + (fleet.to_lat - fleet.from_lat) * u;
        let lon = fleet.from_lon + (fleet.to_lon - fleet.from_lon) * u;
        let mut d_lat = fleet.to_lat - fleet.from_lat;
        let mut d_lon = fleet.to_lon - fleet.from_lon;
        if rev {
            d_lat = -d_lat;
            d_lon = -d_lon;
        }
        if fleet.on_globe {
            let dir = lat_lon_to_vec3(lat, lon, 1.0).normalize_or(Vec3::Y);
            let next_lat = lat + d_lat * 0.02;
            let next_lon = lon + d_lon * 0.02;
            let next_dir = lat_lon_to_vec3(next_lat, next_lon, 1.0).normalize_or(Vec3::Y);
            let fwd = (next_dir - dir).normalize_or(Vec3::X);
            tf.translation = dir * (GLOBE_RADIUS + 0.018);
            tf.look_to(fwd, dir);
            tf.scale = Vec3::splat(fleet.base_scale);

            if dt > 0.0 && *view == MapView::Globe {
                fleet.wake_timer += dt;
                if fleet.wake_timer >= 0.20 {
                    fleet.wake_timer = 0.0;
                    let stern_pos =
                        (dir * (GLOBE_RADIUS + 0.014)) - fwd * (fleet.base_scale * 0.60);
                    let up = stern_pos.normalize_or(Vec3::Y);
                    commands.queue(emit_trail(
                        &palette,
                        Transform::from_translation(stern_pos)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Y, up))
                            .with_scale(Vec3::splat(fleet.base_scale * 0.35)),
                        TrailParticle {
                            kind: TrailKind::Wake,
                            view: MapView::Globe,
                            elapsed: 0.0,
                            duration: 1.4,
                            start_scale: fleet.base_scale * 0.32,
                            peak_scale: fleet.base_scale * 0.85,
                        },
                    ));
                }
            }
        } else {
            let a = flat_project(f64::from(fleet.from_lon), f64::from(fleet.from_lat));
            let b = flat_project(f64::from(fleet.to_lon), f64::from(fleet.to_lat));
            let pos = a.lerp(b, u);
            let mut dir = (b - a).normalize_or(Vec2::X);
            if rev {
                dir = -dir;
            }
            let s = map_unit_scale(map_h, fleet.base_scale);
            let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
            tf.translation = Vec3::new(pos.x, pos.y, sea_z + 0.022);
            tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
            tf.scale = Vec3::splat(s);

            if dt > 0.0 && *view == MapView::Map {
                fleet.wake_timer += dt;
                if fleet.wake_timer >= 0.16 {
                    fleet.wake_timer = 0.0;
                    let stern = pos - dir * (s * 0.56);
                    commands.queue(emit_trail(
                        &palette,
                        Transform::from_xyz(stern.x, stern.y, sea_z + 0.013)
                            .with_rotation(y_up_to_z_up)
                            .with_scale(Vec3::splat(s * 0.30)),
                        TrailParticle {
                            kind: TrailKind::Wake,
                            view: MapView::Map,
                            elapsed: 0.0,
                            duration: 1.55,
                            start_scale: s * 0.28,
                            peak_scale: s * 0.82,
                        },
                    ));
                }
            }
        }
    }

    // 2. Slightly larger Close-Air-Support fighters flying curved tactical runs
    //    strictly around the battlefront and firing REAL 3D missiles!
    for (mut sortie, mut tf) in &mut sorties {
        let prev_phase = sortie.phase;
        sortie.phase = (sortie.phase + sortie.speed * dt).rem_euclid(1.0);
        if sortie.phase < prev_phase {
            sortie.fired_missile = false;
        }
        let u = sortie.phase;
        let edge_fade = (u / 0.12).min(1.0) * ((1.0 - u) / 0.12).min(1.0);
        let curve = (u * PI).sin();
        let cur_lat =
            sortie.from_lat + (sortie.to_lat - sortie.from_lat) * u + sortie.curve_offset.y * curve;
        let cur_lon =
            sortie.from_lon + (sortie.to_lon - sortie.from_lon) * u + sortie.curve_offset.x * curve;

        if sortie.on_globe {
            // Same run as on the map, low over the front instead of in orbit (#182).
            let a = lat_lon_to_vec3(sortie.from_lat, sortie.from_lon, 1.0);
            let b = lat_lon_to_vec3(sortie.to_lat, sortie.to_lon, 1.0);
            let scale = globe_unit_scale(map_h, map_size::FIGHTER);
            let dir = lat_lon_to_vec3(cur_lat, cur_lon, 1.0);
            let next_dir = (dir + (b - a) * 0.025).normalize_or(Vec3::Y);
            let lift = 0.020 + (u * PI).sin() * 0.014;
            let pos = dir * (GLOBE_RADIUS + lift);
            let fwd = (next_dir - dir).normalize_or(Vec3::X);
            tf.translation = pos;
            tf.look_to(fwd, dir);
            tf.scale = Vec3::splat((scale * edge_fade).max(1e-4));

            if dt > 0.0 && *view == MapView::Globe {
                if !sortie.fired_missile && u >= 0.36 {
                    sortie.fired_missile = true;
                    let tgt_pos =
                        lat_lon_to_vec3(sortie.target_lat, sortie.target_lon, GLOBE_RADIUS + 0.020);
                    spawn_battle_missile(
                        &mut commands,
                        &palette,
                        &overrides,
                        true,
                        g_vis,
                        pos,
                        tgt_pos,
                        cur_lat,
                        cur_lon,
                        sortie.target_lat,
                        sortie.target_lon,
                        lift,
                        map_h,
                    );
                }
                sortie.wake_timer += dt;
                if sortie.wake_timer >= 0.11 && edge_fade > 0.4 {
                    sortie.wake_timer = 0.0;
                    let tail = pos - fwd * scale * 0.5;
                    let up = tail.normalize_or(Vec3::Y);
                    commands.queue(emit_trail(
                        &palette,
                        Transform::from_translation(tail)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Y, up))
                            .with_scale(Vec3::splat(scale * 0.22)),
                        TrailParticle {
                            kind: TrailKind::Contrail,
                            view: MapView::Globe,
                            elapsed: 0.0,
                            duration: 1.05,
                            start_scale: scale * 0.20,
                            peak_scale: scale * 0.55,
                        },
                    ));
                }
            }
        } else {
            let pos = flat_project(f64::from(cur_lon), f64::from(cur_lat));
            let u_next = (u + 0.025).min(1.0);
            let next_curve = (u_next * PI).sin();
            let next_lat = sortie.from_lat
                + (sortie.to_lat - sortie.from_lat) * u_next
                + sortie.curve_offset.y * next_curve;
            let next_lon = sortie.from_lon
                + (sortie.to_lon - sortie.from_lon) * u_next
                + sortie.curve_offset.x * next_curve;
            let next_pos = flat_project(f64::from(next_lon), f64::from(next_lat));

            let ground_z = crate::terrain::flat_surface_z_xy(pos.x, pos.y);
            let flight_alt = 1.05 + (u * PI).sin() * 0.95;
            let z = ground_z + flight_alt;
            let dir = (next_pos - pos).normalize_or(Vec2::X);
            let s = (map_unit_scale(map_h, map_size::FIGHTER) * edge_fade).max(1e-4);
            let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
            // Subtle aerodynamic wing bank along curved close-air-support arc!
            let bank = (u - 0.5) * 0.32 * sortie.curve_offset.x.signum();
            tf.translation = Vec3::new(pos.x, pos.y, z);
            tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up * Quat::from_rotation_z(bank);
            tf.scale = Vec3::splat(s);

            if dt > 0.0 && *view == MapView::Map {
                // Launch a REAL 3D sculpted air-to-ground missile from forward
                // under-wing pylon as the fighter bears down on the frontline!
                if !sortie.fired_missile && u >= 0.36 {
                    sortie.fired_missile = true;
                    let t_xy =
                        flat_project(f64::from(sortie.target_lon), f64::from(sortie.target_lat));
                    let t_gz = crate::terrain::flat_surface_z_xy(t_xy.x, t_xy.y);
                    let launch_xy = pos + dir * (s * 0.25);
                    let launch_pos = Vec3::new(launch_xy.x, launch_xy.y, z - 0.08);
                    let target_pos = Vec3::new(t_xy.x, t_xy.y, t_gz + 0.08);
                    spawn_battle_missile(
                        &mut commands,
                        &palette,
                        &overrides,
                        false,
                        m_vis,
                        launch_pos,
                        target_pos,
                        cur_lat,
                        cur_lon,
                        sortie.target_lat,
                        sortie.target_lon,
                        0.0,
                        map_h,
                    );
                }

                sortie.wake_timer += dt;
                if sortie.wake_timer >= 0.085 && edge_fade > 0.4 {
                    sortie.wake_timer = 0.0;
                    let tail = pos - dir * (s * 0.56);
                    if let Some(vfx) = volumetric.as_deref() {
                        commands.queue(emit_puff(
                            vfx,
                            vfx.steam_for_age(0.18),
                            Transform::from_xyz(tail.x, tail.y, z - 0.02)
                                .with_scale(Vec3::splat(s * 0.32)),
                            BillboardVfx {
                                roll: u * 11.3,
                                roll_speed: 0.45,
                                cloud_layer: false,
                            },
                            VolumetricBattleParticle {
                                kind: VolumetricParticleKind::MissileExhaust,
                                elapsed: 0.0,
                                duration: 0.95,
                                start_scale: s * 0.24,
                                peak_scale: s * 0.62,
                                rise_speed: 0.02,
                                drift: Vec2::new(0.03, 0.01),
                                on_globe: false,
                                last_stage: 1,
                            },
                        ));
                    }
                }
            }
        }
    }

    // 3. Tactical VFX projectiles (Cyber Arcs, Missile Strikes, Naval Escorts)
    for (entity, mut proj, mut tf) in &mut projectiles {
        proj.elapsed += time.delta_secs();
        if proj.elapsed < proj.delay {
            continue;
        }
        let active_t = proj.elapsed - proj.delay;
        let u = (active_t / proj.duration).clamp(0.0, 1.0);
        let peak_lift = match proj.kind {
            TacticalProjectileKind::CyberPulse => 7.5,
            TacticalProjectileKind::StrikeDrone => 4.2,
            TacticalProjectileKind::EscortWave => 0.25,
        };
        if proj.on_globe {
            let a = lat_lon_to_vec3(proj.from_lat, proj.from_lon, 1.0).normalize_or(Vec3::Y);
            let b = lat_lon_to_vec3(proj.to_lat, proj.to_lon, 1.0).normalize_or(Vec3::X);
            let dir = a.lerp(b, u).normalize_or(Vec3::Y);
            let globe_lift = match proj.kind {
                TacticalProjectileKind::EscortWave => 0.025,
                _ => 0.05 + (u * PI).sin() * 0.34,
            };
            let pos = dir * (GLOBE_RADIUS + globe_lift);
            let next_dir = a.lerp(b, (u + 0.02).min(1.0)).normalize_or(Vec3::Y);
            let fwd = (next_dir - dir).normalize_or(Vec3::X);
            tf.translation = pos;
            tf.look_to(fwd, dir);
        } else {
            let a = flat_project(f64::from(proj.from_lon), f64::from(proj.from_lat));
            let b = flat_project(f64::from(proj.to_lon), f64::from(proj.to_lat));
            let pos = a.lerp(b, u);
            let gz = crate::terrain::flat_surface_z_xy(pos.x, pos.y);
            let z = gz + 0.08 + (u * PI).sin() * peak_lift;
            let u_n = (u + 0.02).min(1.0);
            let pos_n = a.lerp(b, u_n);
            let z_n = crate::terrain::flat_surface_z_xy(pos_n.x, pos_n.y)
                + 0.08
                + (u_n * PI).sin() * peak_lift;
            let vel = Vec3::new(pos_n.x - pos.x, pos_n.y - pos.y, z_n - z).normalize_or(Vec3::X);
            tf.translation = Vec3::new(pos.x, pos.y, z);
            tf.look_to(vel, Vec3::Z);
        }

        if u >= 1.0 {
            if !proj.spawned_impact {
                proj.spawned_impact = true;
                if matches!(proj.kind, TacticalProjectileKind::StrikeDrone) {
                    spawn_volumetric_explosion(
                        &mut commands,
                        &palette,
                        volumetric.as_deref(),
                        proj.on_globe,
                        proj.to_lat,
                        proj.to_lon,
                        map_h,
                        true,
                        0.4,
                    );
                } else {
                    let mat = palette.neon_cyan.clone();
                    if proj.on_globe {
                        commands.spawn((
                            Name::new("GlobeImpactShockwave"),
                            GlobeSurface,
                            g_vis,
                            Mesh3d(palette.ring_torus.clone()),
                            MeshMaterial3d(mat),
                            globe_surface_transform(proj.to_lat, proj.to_lon, 0.03, 0.03, 0.0),
                            ExpandingShockwave {
                                elapsed: 0.0,
                                duration: 1.5,
                                start_scale: 0.03,
                                end_scale: 0.24,
                            },
                            Pickable::IGNORE,
                        ));
                    } else {
                        commands.spawn((
                            Name::new("MapImpactShockwave"),
                            MapSurface,
                            m_vis,
                            Mesh3d(palette.ring_torus.clone()),
                            MeshMaterial3d(mat),
                            map_ground_transform(proj.to_lat, proj.to_lon, 0.05, 0.8, 0.0),
                            ExpandingShockwave {
                                elapsed: 0.0,
                                duration: 1.5,
                                start_scale: 0.8,
                                end_scale: 5.5,
                            },
                            Pickable::IGNORE,
                        ));
                    }
                }
            }
            commands.entity(entity).despawn();
        }
    }

    // 4. Expanding impact / construction shockwaves
    for (entity, mut wave, mut tf) in &mut shockwaves {
        wave.elapsed += time.delta_secs();
        let u = (wave.elapsed / wave.duration).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - u) * (1.0 - u);
        let s = wave.start_scale + (wave.end_scale - wave.start_scale) * eased;
        tf.scale = Vec3::splat(s);
        if u >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Spawns a straight direct-fire APFSDS armor-piercing tank shell dart
/// (or thin high-velocity infantry assault rifle tracer when `is_bullet` is true)!
#[allow(clippy::too_many_arguments)]
fn spawn_direct_tank_shell(
    commands: &mut Commands,
    palette: &World3dPalette,
    on_globe: bool,
    is_bullet: bool,
    vis: Visibility,
    from_3d: Vec3,
    to_3d: Vec3,
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    ridge_clearance: f32,
    map_h: f32,
) {
    let bolt = if on_globe {
        globe_unit_scale(map_h, 0.21)
    } else if is_bullet {
        map_unit_scale(map_h, 0.12)
    } else {
        map_unit_scale(map_h, 0.21)
    };
    let fwd = (to_3d - from_3d).normalize_or(Vec3::X);
    let up = if on_globe {
        from_3d.normalize_or(Vec3::Y)
    } else {
        Vec3::Z
    };
    let scale = if is_bullet {
        Vec3::new(bolt * 0.24, bolt * 0.24, bolt * 1.45)
    } else {
        Vec3::new(bolt * 0.52, bolt * 0.52, bolt * 1.95)
    };
    let mut tf = Transform::from_translation(from_3d).with_scale(scale);
    tf.look_to(fwd, up);

    let mut e = commands.spawn((
        Name::new(if is_bullet {
            "SoldierRifleTracer"
        } else {
            "TankDirectAPFSDSShell"
        }),
        vis,
        Mesh3d(palette.tank_shell.clone()),
        MeshMaterial3d(if is_bullet {
            palette.afterburner_orange.clone()
        } else {
            palette.tracer_shell.clone()
        }),
        tf,
        BattleShellTracer {
            from_3d,
            to_3d,
            to_lat,
            to_lon,
            ridge_clearance,
            elapsed: 0.0,
            duration: if is_bullet { 0.19 } else { 0.34 },
            on_globe,
            is_bullet,
            from_lat,
            from_lon,
        },
        Pickable::IGNORE,
    ));
    if on_globe {
        e.insert(GlobeSurface);
    } else {
        e.insert(MapSurface);
    }
}

/// Spawns a realistic GPU-shader turbulent volumetric HDR fireball + billowing
/// swirling dark war smoke plumes drifting upward from the impact site (ZERO
/// solid gray spheres or square corners!).
#[allow(clippy::too_many_arguments)]
fn spawn_volumetric_explosion(
    commands: &mut Commands,
    palette: &World3dPalette,
    volumetric: Option<&VolumetricVfxAssets>,
    on_globe: bool,
    lat: f32,
    lon: f32,
    map_h: f32,
    is_missile: bool,
    seed: f32,
) {
    let Some(vfx) = volumetric else {
        let _ = palette;
        return;
    };

    if on_globe {
        let pos = lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + 0.028);
        let base_s = globe_unit_scale(map_h, if is_missile { 0.88 } else { 0.52 });
        commands.queue(emit_puff(
            vfx,
            vfx.fireball_for_age(0.05),
            Transform::from_translation(pos).with_scale(Vec3::splat(base_s * 0.45)),
            BillboardVfx {
                roll: seed * 3.1,
                roll_speed: 0.6,
                cloud_layer: false,
            },
            VolumetricBattleParticle {
                kind: VolumetricParticleKind::Fireball,
                elapsed: 0.0,
                duration: if is_missile { 0.72 } else { 0.48 },
                start_scale: base_s * 0.45,
                peak_scale: base_s,
                rise_speed: 0.0,
                drift: Vec2::ZERO,
                on_globe: true,
                last_stage: 0,
            },
        ));
        return;
    }

    let scale_ref = map_unit_scale(map_h, if is_missile { 0.88 } else { 0.52 });
    let p = flat_project(f64::from(lon), f64::from(lat));
    let gz = crate::terrain::flat_surface_z_xy(p.x, p.y);

    // 1. Turbulent blackbody HDR fireball billboard (bloom-lit ragged flame cloud!)
    commands.queue(emit_puff(
        vfx,
        vfx.fireball_for_age(0.04),
        Transform::from_xyz(p.x, p.y, gz + scale_ref * 0.24)
            .with_scale(Vec3::splat(scale_ref * 0.55)),
        BillboardVfx {
            roll: (seed * 4.7).rem_euclid(TAU),
            roll_speed: 0.65,
            cloud_layer: false,
        },
        VolumetricBattleParticle {
            kind: VolumetricParticleKind::Fireball,
            elapsed: 0.0,
            duration: if is_missile { 0.85 } else { 0.52 },
            start_scale: scale_ref * 0.55,
            peak_scale: scale_ref * 1.38,
            rise_speed: 0.16,
            drift: Vec2::new(0.04, 0.02),
            on_globe: false,
            last_stage: 0,
        },
    ));

    // 2. Layered rising & curling dark volumetric war smoke billows!
    let puff_count = if is_missile { 3 } else { 2 };
    for i in 0..puff_count {
        let fi = i as f32;
        let off_x = (fi - 0.8) * scale_ref * 0.18;
        let off_y = (fi * 0.6 - 0.35) * scale_ref * 0.14;
        commands.queue(emit_puff(
            vfx,
            vfx.battle_smoke_for_age(0.04),
            Transform::from_xyz(p.x + off_x, p.y + off_y, gz + scale_ref * 0.22 + fi * 0.09)
                .with_scale(Vec3::splat(scale_ref * 0.62)),
            BillboardVfx {
                roll: (seed * 2.3 + fi * 2.09).rem_euclid(TAU),
                roll_speed: if i % 2 == 0 { 0.28 } else { -0.24 },
                cloud_layer: false,
            },
            VolumetricBattleParticle {
                kind: VolumetricParticleKind::BattleSmoke,
                elapsed: 0.0,
                duration: if is_missile { 3.8 } else { 2.8 } + fi * 0.45,
                start_scale: scale_ref * 0.62,
                peak_scale: scale_ref * if is_missile { 2.25 } else { 1.55 },
                rise_speed: 0.32 + fi * 0.07,
                drift: Vec2::new(0.11 + fi * 0.03, 0.05 - fi * 0.02),
                on_globe: false,
                last_stage: 0,
            },
        ));
    }
}

/// Animates straight direct-fire tank-vs-tank duels, sculpted 3D tactical
/// missiles with volumetric exhaust contrails, and GPU-shader volumetric
/// fireballs & billowing battle smoke across every active war front!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn animate_battle_combat(
    mut commands: Commands,
    time: Res<Time>,
    view: Res<State<MapView>>,
    palette: Res<World3dPalette>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<(&MapCamera, &GlobalTransform)>,
    mut tanks: Query<&mut BattleTankUnit>,
    mut soldiers: Query<&mut BattleSoldierUnit>,
    mut tracers: Query<
        (Entity, &mut BattleShellTracer, &mut Transform),
        (Without<BattleMissile>, Without<VolumetricBattleParticle>),
    >,
    mut missiles: Query<
        (Entity, &mut BattleMissile, &mut Transform),
        (
            Without<BattleShellTracer>,
            Without<VolumetricBattleParticle>,
        ),
    >,
    mut vol_particles: Query<
        (
            Entity,
            &mut VolumetricBattleParticle,
            &mut Transform,
            &mut MeshMaterial3d<VolumetricSmokeMaterial>,
            &mut Visibility,
        ),
        (Without<BattleShellTracer>, Without<BattleMissile>),
    >,
    mut pools: ResMut<ParticlePools>,
) {
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced { 0.0 } else { time.delta_secs() };
    // Zoom of the view on screen: only that one is animated.
    let map_h = zoom_height(**view, &cameras).unwrap_or(28.0);
    let m_vis = flat_vis(**view);
    let g_vis = globe_vis(**view);

    // 1. Tanks exchange straight, high-velocity direct-fire APFSDS cannon shells
    //    from their 120mm barrel muzzle tips right into the opposing tank!
    if dt > 0.0 {
        for mut tank in &mut tanks {
            let active_view = (tank.on_globe && *view == MapView::Globe)
                || (!tank.on_globe && *view == MapView::Map);
            if !active_view {
                continue;
            }
            tank.fire_timer += dt;
            if tank.fire_timer >= tank.fire_period {
                tank.fire_timer -= tank.fire_period;
                tank.shot_count = tank.shot_count.wrapping_add(1);
                let vis = if tank.on_globe { g_vis } else { m_vis };
                let seed = tank.shot_count as f32 * 1.37 + tank.fire_period;
                // Tight realistic ballistic dispersion right onto the opposing tank!
                let spread_lat = (seed * 5.7).sin() * 0.032;
                let spread_lon = (seed * 7.3).cos() * 0.032;
                let tgt_lat = tank.target_lat + spread_lat;
                let tgt_lon = tank.target_lon + spread_lon;

                if tank.on_globe {
                    let from_3d = lat_lon_to_vec3(tank.lat, tank.lon, GLOBE_RADIUS + 0.022);
                    let to_3d = lat_lon_to_vec3(tgt_lat, tgt_lon, GLOBE_RADIUS + 0.022);
                    spawn_direct_tank_shell(
                        &mut commands,
                        &palette,
                        true,
                        false,
                        vis,
                        from_3d,
                        to_3d,
                        tank.lat,
                        tank.lon,
                        tgt_lat,
                        tgt_lon,
                        0.004,
                        map_h,
                    );
                } else {
                    let tank_s = map_unit_scale(map_h, tank.base_scale);
                    let p_from_xy = flat_project(f64::from(tank.lon), f64::from(tank.lat));
                    let p_to_xy = flat_project(f64::from(tgt_lon), f64::from(tgt_lat));
                    let fwd_xy = (p_to_xy - p_from_xy).normalize_or(Vec2::X);
                    let foot_r = (tank_s * 0.55).clamp(0.09, 0.42);
                    let gz_from = crate::terrain::flat_surface_z_xy(p_from_xy.x, p_from_xy.y).max(
                        crate::terrain::flat_footprint_max_z_xy(
                            p_from_xy.x,
                            p_from_xy.y,
                            foot_r * 0.72,
                        ) - 0.02,
                    ) + 0.045;
                    let gz_to = crate::terrain::flat_surface_z_xy(p_to_xy.x, p_to_xy.y).max(
                        crate::terrain::flat_footprint_max_z_xy(
                            p_to_xy.x,
                            p_to_xy.y,
                            foot_r * 0.72,
                        ) - 0.02,
                    ) + 0.045;

                    // Launch directly from the 120mm gun barrel muzzle tip!
                    let muzzle_xy = p_from_xy + fwd_xy * (tank_s * 0.76);
                    let muzzle_3d = Vec3::new(muzzle_xy.x, muzzle_xy.y, gz_from + tank_s * 0.34);
                    let hit_3d = Vec3::new(p_to_xy.x, p_to_xy.y, gz_to + tank_s * 0.22);

                    // Stay razor-straight unless a tall Alpine peak rises strictly
                    // between the two tanks, in which case skim just above the ridge!
                    let ridge_peak =
                        crate::terrain::max_terrain_z_along_segment_xy(muzzle_xy, p_to_xy, 10);
                    let mid_z = (muzzle_3d.z + hit_3d.z) * 0.5;
                    let ridge_clearance = (ridge_peak + 0.14 - mid_z).max(0.0);

                    // Brief volumetric muzzle blast + curling gunsmoke puff at barrel tip!
                    if let Some(vfx) = volumetric.as_deref() {
                        let flash_s = map_unit_scale(map_h, 0.37);
                        commands.queue(emit_puff(
                            vfx,
                            vfx.fireball_for_age(0.06),
                            Transform::from_translation(muzzle_3d).with_scale(Vec3::splat(flash_s)),
                            BillboardVfx {
                                roll: seed * 2.9,
                                roll_speed: 1.1,
                                cloud_layer: false,
                            },
                            VolumetricBattleParticle {
                                kind: VolumetricParticleKind::Fireball,
                                elapsed: 0.0,
                                duration: 0.16,
                                start_scale: flash_s * 0.75,
                                peak_scale: flash_s * 1.45,
                                rise_speed: 0.04,
                                drift: fwd_xy * 0.18,
                                on_globe: false,
                                last_stage: 0,
                            },
                        ));
                        commands.queue(emit_puff(
                            vfx,
                            vfx.steam_for_age(0.12),
                            Transform::from_translation(muzzle_3d + Vec3::new(0.0, 0.0, 0.04))
                                .with_scale(Vec3::splat(flash_s * 0.72)),
                            BillboardVfx {
                                roll: seed * 4.1,
                                roll_speed: -0.45,
                                cloud_layer: false,
                            },
                            VolumetricBattleParticle {
                                kind: VolumetricParticleKind::MissileExhaust,
                                elapsed: 0.0,
                                duration: 0.95,
                                start_scale: flash_s * 0.65,
                                peak_scale: flash_s * 1.65,
                                rise_speed: 0.18,
                                drift: fwd_xy * 0.14 + Vec2::new(0.05, 0.03),
                                on_globe: false,
                                last_stage: 1,
                            },
                        ));
                    }

                    spawn_direct_tank_shell(
                        &mut commands,
                        &palette,
                        false,
                        false,
                        vis,
                        muzzle_3d,
                        hit_3d,
                        tank.lat,
                        tank.lon,
                        tgt_lat,
                        tgt_lon,
                        ridge_clearance,
                        map_h,
                    );
                }
            }
        }

        // 1b. Frontline infantry soldiers fire crisp 3-round assault-rifle
        //     tracer bursts with muzzle flash, gunsmoke, and impact puffs!
        if *view == MapView::Map {
            for mut soldier in &mut soldiers {
                if soldier.burst_left == 0 {
                    soldier.fire_timer += dt;
                    if soldier.fire_timer >= soldier.fire_period {
                        soldier.fire_timer -= soldier.fire_period;
                        soldier.burst_left = 3;
                        soldier.burst_timer = 0.0;
                    }
                }
                if soldier.burst_left > 0 {
                    soldier.burst_timer -= dt;
                    if soldier.burst_timer <= 0.0 {
                        soldier.burst_left -= 1;
                        soldier.burst_timer = 0.095;
                        soldier.shot_count = soldier.shot_count.wrapping_add(1);
                        let seed = soldier.shot_count as f32 * 2.13 + soldier.fire_period;
                        let spread_lat = (seed * 6.9).sin() * 0.045;
                        let spread_lon = (seed * 8.3).cos() * 0.045;
                        let tgt_lat = soldier.target_lat + spread_lat;
                        let tgt_lon = soldier.target_lon + spread_lon;

                        let s_scale = map_unit_scale(map_h, soldier.base_scale);
                        let p_from_xy =
                            flat_project(f64::from(soldier.lon), f64::from(soldier.lat));
                        let p_to_xy = flat_project(f64::from(tgt_lon), f64::from(tgt_lat));
                        let fwd_xy = (p_to_xy - p_from_xy).normalize_or(Vec2::X);
                        let gz_from = crate::terrain::flat_surface_z_xy(p_from_xy.x, p_from_xy.y);
                        let gz_to = crate::terrain::flat_surface_z_xy(p_to_xy.x, p_to_xy.y);

                        let muzzle_xy = p_from_xy + fwd_xy * (s_scale * 0.52);
                        let muzzle_3d =
                            Vec3::new(muzzle_xy.x, muzzle_xy.y, gz_from + s_scale * 0.62);
                        let hit_3d = Vec3::new(p_to_xy.x, p_to_xy.y, gz_to + s_scale * 0.52);

                        let ridge_peak =
                            crate::terrain::max_terrain_z_along_segment_xy(muzzle_xy, p_to_xy, 8);
                        let mid_z = (muzzle_3d.z + hit_3d.z) * 0.5;
                        let ridge_clearance = (ridge_peak + 0.12 - mid_z).max(0.0);

                        if let Some(vfx) = volumetric.as_deref() {
                            let flash_s = s_scale * 0.93;
                            commands.queue(emit_puff(
                                vfx,
                                vfx.fireball_for_age(0.05),
                                Transform::from_translation(muzzle_3d)
                                    .with_scale(Vec3::splat(flash_s)),
                                BillboardVfx {
                                    roll: seed * 3.7,
                                    roll_speed: 1.4,
                                    cloud_layer: false,
                                },
                                VolumetricBattleParticle {
                                    kind: VolumetricParticleKind::Fireball,
                                    elapsed: 0.0,
                                    duration: 0.09,
                                    start_scale: flash_s * 0.65,
                                    peak_scale: flash_s * 1.25,
                                    rise_speed: 0.02,
                                    drift: fwd_xy * 0.10,
                                    on_globe: false,
                                    last_stage: 0,
                                },
                            ));
                            if soldier.burst_left == 0 {
                                commands.queue(emit_puff(
                                    vfx,
                                    vfx.steam_for_age(0.18),
                                    Transform::from_translation(
                                        muzzle_3d + Vec3::new(0.0, 0.0, 0.03),
                                    )
                                    .with_scale(Vec3::splat(flash_s * 0.65)),
                                    BillboardVfx {
                                        roll: seed * 2.1,
                                        roll_speed: 0.4,
                                        cloud_layer: false,
                                    },
                                    VolumetricBattleParticle {
                                        kind: VolumetricParticleKind::MissileExhaust,
                                        elapsed: 0.0,
                                        duration: 0.65,
                                        start_scale: flash_s * 0.55,
                                        peak_scale: flash_s * 1.35,
                                        rise_speed: 0.12,
                                        drift: fwd_xy * 0.08 + Vec2::new(0.03, 0.02),
                                        on_globe: false,
                                        last_stage: 1,
                                    },
                                ));
                            }
                        }

                        spawn_direct_tank_shell(
                            &mut commands,
                            &palette,
                            false,
                            true,
                            m_vis,
                            muzzle_3d,
                            hit_3d,
                            soldier.lat,
                            soldier.lon,
                            tgt_lat,
                            tgt_lon,
                            ridge_clearance,
                            map_h,
                        );
                    }
                }
            }
        }
    }

    // 2. Advance straight direct-fire APFSDS tank shells to impact!
    for (entity, mut tr, mut tf) in &mut tracers {
        tr.elapsed += time.delta_secs();
        let u = (tr.elapsed / tr.duration).clamp(0.0, 1.0);
        let u_next = (u + 0.05).min(1.0);

        if tr.on_globe {
            let a = lat_lon_to_vec3(tr.from_lat, tr.from_lon, 1.0).normalize_or(Vec3::Y);
            let b = lat_lon_to_vec3(tr.to_lat, tr.to_lon, 1.0).normalize_or(Vec3::X);
            let dir = a.lerp(b, u).normalize_or(Vec3::Y);
            let next_dir = a.lerp(b, u_next).normalize_or(Vec3::Y);
            let pos = dir * (GLOBE_RADIUS + 0.022 + (u * PI).sin() * tr.ridge_clearance);
            let next_pos =
                next_dir * (GLOBE_RADIUS + 0.022 + (u_next * PI).sin() * tr.ridge_clearance);
            tf.translation = pos;
            tf.look_to((next_pos - pos).normalize_or(Vec3::X), dir);
            let bolt = globe_unit_scale(map_h, 0.21);
            tf.scale = Vec3::new(bolt * 0.46, bolt * 0.46, bolt * 2.15);
        } else {
            let eval = |s: f32| {
                let mut p = tr.from_3d.lerp(tr.to_3d, s);
                p.z += (s * PI).sin() * tr.ridge_clearance;
                let gz = crate::terrain::flat_surface_z_xy(p.x, p.y);
                p.z = p.z.max(gz + 0.08);
                p
            };
            let pos = eval(u);
            let next_pos = eval(u_next);
            let vel = (next_pos - pos).normalize_or(Vec3::X);
            let bolt = map_unit_scale(map_h, if tr.is_bullet { 0.12 } else { 0.21 });
            tf.translation = pos;
            tf.look_to(vel, Vec3::Z);
            tf.scale = if tr.is_bullet {
                Vec3::new(bolt * 0.22, bolt * 0.22, bolt * 1.55)
            } else {
                Vec3::new(bolt * 0.46, bolt * 0.46, bolt * 2.15)
            };
        }

        if u >= 1.0 {
            if tr.is_bullet {
                // Crisp small-arms spark + dust/smoke puff at bullet impact!
                if let Some(vfx) = volumetric.as_deref() {
                    let s = map_unit_scale(map_h, 0.24);
                    commands.queue(emit_puff(
                        vfx,
                        vfx.fireball_for_age(0.08),
                        Transform::from_translation(tr.to_3d).with_scale(Vec3::splat(s * 0.65)),
                        BillboardVfx {
                            roll: tr.to_lat * 5.1,
                            roll_speed: 1.5,
                            cloud_layer: false,
                        },
                        VolumetricBattleParticle {
                            kind: VolumetricParticleKind::Fireball,
                            elapsed: 0.0,
                            duration: 0.14,
                            start_scale: s * 0.55,
                            peak_scale: s * 1.05,
                            rise_speed: 0.06,
                            drift: Vec2::ZERO,
                            on_globe: false,
                            last_stage: 0,
                        },
                    ));
                    commands.queue(emit_puff(
                        vfx,
                        vfx.battle_smoke_for_age(0.20),
                        Transform::from_translation(tr.to_3d + Vec3::new(0.0, 0.0, 0.04))
                            .with_scale(Vec3::splat(s * 0.70)),
                        BillboardVfx {
                            roll: tr.to_lon * 3.7,
                            roll_speed: -0.45,
                            cloud_layer: false,
                        },
                        VolumetricBattleParticle {
                            kind: VolumetricParticleKind::BattleSmoke,
                            elapsed: 0.0,
                            duration: 0.85,
                            start_scale: s * 0.65,
                            peak_scale: s * 1.55,
                            rise_speed: 0.16,
                            drift: Vec2::new(0.05, 0.02),
                            on_globe: false,
                            last_stage: 1,
                        },
                    ));
                }
            } else {
                spawn_volumetric_explosion(
                    &mut commands,
                    &palette,
                    volumetric.as_deref(),
                    tr.on_globe,
                    tr.to_lat,
                    tr.to_lon,
                    map_h,
                    false,
                    tr.to_lat * 3.1 + tr.to_lon * 1.7,
                );
            }
            commands.entity(entity).despawn();
        }
    }

    // 3. Advance sculpted 3D Air-to-Ground Tactical Missiles + live volumetric exhaust!
    for (entity, mut msl, mut tf) in &mut missiles {
        let step_dt = time.delta_secs();
        msl.elapsed += step_dt;
        let u = (msl.elapsed / msl.duration).clamp(0.0, 1.0);
        // Accelerating rocket boost curve (authentic guided missile dive!)
        let accel_u = u * (0.68 + 0.32 * u);
        let next_u = ((u + 0.03).min(1.0)) * (0.68 + 0.32 * (u + 0.03).min(1.0));

        if msl.on_globe {
            let a = lat_lon_to_vec3(msl.from_lat, msl.from_lon, 1.0).normalize_or(Vec3::Y);
            let b = lat_lon_to_vec3(msl.to_lat, msl.to_lon, 1.0).normalize_or(Vec3::X);
            let dir = a.lerp(b, accel_u).normalize_or(Vec3::Y);
            let next_dir = a.lerp(b, next_u).normalize_or(Vec3::Y);
            let lift = msl.start_alt_globe * (1.0 - accel_u * accel_u) + 0.018;
            let next_lift = msl.start_alt_globe * (1.0 - next_u * next_u) + 0.018;
            let pos = dir * (GLOBE_RADIUS + lift);
            let next_pos = next_dir * (GLOBE_RADIUS + next_lift);
            tf.translation = pos;
            tf.look_to((next_pos - pos).normalize_or(Vec3::X), dir);
            tf.scale = Vec3::splat(globe_unit_scale(map_h, 0.44));
        } else {
            let eval = |s: f32| {
                let mut p = msl.from_3d.lerp(msl.to_3d, s);
                // Smooth realistic lofted-to-dive guided missile arc
                p.z += (s * PI).sin() * 0.14;
                let gz = crate::terrain::flat_surface_z_xy(p.x, p.y);
                p.z = p.z.max(gz + 0.08);
                p
            };
            let pos = eval(accel_u);
            let next_pos = eval(next_u);
            let vel = (next_pos - pos).normalize_or(Vec3::NEG_Z);
            let m_scale = map_unit_scale(map_h, map_size::MISSILE);
            tf.translation = pos;
            tf.look_to(vel, Vec3::Z);
            tf.scale = Vec3::splat(m_scale);

            // Emit continuous wispy volumetric white-grey rocket motor exhaust trail!
            if dt > 0.0 && *view == MapView::Map {
                msl.exhaust_timer += step_dt;
                if msl.exhaust_timer >= 0.042 {
                    msl.exhaust_timer = 0.0;
                    if let Some(vfx) = volumetric.as_deref() {
                        let nozzle_pos = pos - vel * (m_scale * 0.62);
                        commands.queue(emit_puff(
                            vfx,
                            vfx.steam_for_age(0.08),
                            Transform::from_translation(nozzle_pos)
                                .with_scale(Vec3::splat(m_scale * 0.58)),
                            BillboardVfx {
                                roll: (msl.elapsed * 9.7).rem_euclid(TAU),
                                roll_speed: 0.55,
                                cloud_layer: false,
                            },
                            VolumetricBattleParticle {
                                kind: VolumetricParticleKind::MissileExhaust,
                                elapsed: 0.0,
                                duration: 1.25,
                                start_scale: m_scale * 0.50,
                                peak_scale: m_scale * 1.45,
                                rise_speed: 0.08,
                                drift: Vec2::new(0.04, 0.02),
                                on_globe: false,
                                last_stage: 0,
                            },
                        ));
                    }
                }
            }
        }

        if u >= 1.0 {
            spawn_volumetric_explosion(
                &mut commands,
                &palette,
                volumetric.as_deref(),
                msl.on_globe,
                msl.to_lat,
                msl.to_lon,
                map_h,
                true,
                msl.to_lat * 5.3 + msl.to_lon * 2.9,
            );
            commands.entity(entity).despawn();
        }
    }

    // 4. Advance GPU-shader volumetric smoke, fireballs & missile exhaust plumes!
    let vfx_ref = volumetric.as_deref();
    for (entity, mut p, mut tf, mut mat_h, mut visibility) in &mut vol_particles {
        if p.elapsed >= p.duration {
            continue; // idle in the pool
        }
        let step_dt = time.delta_secs();
        p.elapsed += step_dt;
        let u = (p.elapsed / p.duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            visibility.set_if_neq(Visibility::Hidden);
            pools.release_puff(entity);
            continue;
        }
        let particle_view = if p.on_globe {
            MapView::Globe
        } else {
            MapView::Map
        };
        show_particle(&mut visibility, particle_view, **view);
        if !p.on_globe {
            tf.translation.x += p.drift.x * step_dt;
            tf.translation.y += p.drift.y * step_dt;
            tf.translation.z += p.rise_speed * step_dt;
        }
        // Real smoke swells smoothly and stays broad while the WGSL shader
        // erodes it organically into delicate wispy tendrils!
        let grow = 1.0 - (1.0 - u).powf(2.2);
        let s = p.start_scale + (p.peak_scale - p.start_scale) * grow;
        tf.scale = Vec3::splat(s.max(1e-4));

        if let Some(vfx) = vfx_ref {
            let (stage, next_handle) = match p.kind {
                VolumetricParticleKind::BattleSmoke => {
                    let st = ((u * crate::vfx_smoke::BATTLE_SMOKE_STAGES as f32) as usize)
                        .min(crate::vfx_smoke::BATTLE_SMOKE_STAGES - 1);
                    (st, vfx.battle_smoke_for_age(u))
                }
                VolumetricParticleKind::Fireball => {
                    let st = ((u * crate::vfx_smoke::FIREBALL_STAGES as f32) as usize)
                        .min(crate::vfx_smoke::FIREBALL_STAGES - 1);
                    (st, vfx.fireball_for_age(u))
                }
                VolumetricParticleKind::MissileExhaust => {
                    let st = ((u * crate::vfx_smoke::STEAM_STAGES as f32) as usize)
                        .min(crate::vfx_smoke::STEAM_STAGES - 1);
                    (st, vfx.steam_for_age(u))
                }
            };
            if stage != p.last_stage {
                p.last_stage = stage;
                mat_h.0 = next_handle;
            }
        }
    }
}

/// Smoothly expands and dissolves trailing sea-foam wakes and jet contrails.
pub(crate) fn animate_trail_particles(
    time: Res<Time>,
    view: Res<State<MapView>>,
    mut pools: ResMut<ParticlePools>,
    mut trails: Query<(Entity, &mut TrailParticle, &mut Transform, &mut Visibility)>,
) {
    let dt = time.delta_secs();
    for (entity, mut p, mut tf, mut visibility) in &mut trails {
        if p.elapsed >= p.duration {
            continue; // idle in the pool
        }
        p.elapsed += dt;
        let u = (p.elapsed / p.duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            visibility.set_if_neq(Visibility::Hidden);
            pools.release_trail(p.kind, entity);
            continue;
        }
        show_particle(&mut visibility, p.view, **view);
        let s = if u < 0.35 {
            let k = u / 0.35;
            p.start_scale + (p.peak_scale - p.start_scale) * k
        } else {
            let k = (u - 0.35) / 0.65;
            p.peak_scale * (1.0 - k * k)
        };
        tf.scale = Vec3::splat(s.max(1e-4));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fighters_stay_over_the_front() {
        let (from, to, _) = compute_cas_corridor((46.0, 12.2), (47.0, 12.8), 1.0);
        let span = (to.0 - from.0).hypot(to.1 - from.1);
        assert!(span < 3.0, "sortie {span:.2} degrees long");
    }

    #[test]
    fn a_tank_covers_the_same_ground_on_map_and_globe() {
        for height in [12.0, 40.0, 90.0] {
            let globe_degrees =
                (globe_unit_scale(height, map_size::TANK) / GLOBE_RADIUS).to_degrees();
            let map_degrees = map_unit_scale(height, map_size::TANK);
            assert!((globe_degrees - map_degrees).abs() < 1e-4);
        }
    }

    /// Every pair faces the line from its own ground, apart from the others and off
    /// the raised borders (#181).
    #[test]
    fn tanks_stand_on_their_own_side_clear_of_borders() {
        let theatre = crate::world3d::front::tests::Theatre::load();
        let (borders, land) = (&theatre.borders, &theatre.land);
        for (attacker, defender) in [
            ("643", "804"),
            ("380", "250"),
            ("380", "756"),
            ("380", "040"),
        ] {
            let mut front = theatre.open(attacker, defender);
            for progress in [0.0, 12.0, 30.0, 48.0, -20.0] {
                theatre.at(&mut front, progress);
                let what = format!("{attacker} against {defender} at {progress}");
                let pairs = resolve_frontline_tank_pairs(&front, Some(borders), land);
                assert!(!pairs.is_empty(), "{what}: no tanks");
                let attacker_wins = front.sides().0 == attacker;
                let mut placed: Vec<Vec2> = Vec::new();
                for pair in &pairs {
                    assert!(
                        holds_ground(&front, land, attacker_wins, pair.att_pos),
                        "{what}"
                    );
                    assert!(
                        holds_ground(&front, land, !attacker_wins, pair.def_pos),
                        "{what}"
                    );
                    for at in [pair.att_pos, pair.def_pos] {
                        let p = to_flat(at);
                        let gap = borders_near(at, Some(borders))
                            .iter()
                            .map(|&(a, b)| segment_distance(p, a, b))
                            .fold(f32::INFINITY, f32::min);
                        assert!(gap >= 0.20, "{what}: {gap:.2} from a border");
                        assert!(
                            placed.iter().all(|q| q.distance(p) >= 0.60),
                            "{what}: overlap"
                        );
                        placed.push(p);
                    }
                }
            }
        }
    }

    #[test]
    fn chokepoint_patrol_corridors_stay_strictly_in_open_water() {
        let shapes = crate::countries::load_countries().expect("countries");
        let land = crate::countries::CountryLandIndex::from_shapes(&shapes);
        for id in ChokepointId::ALL {
            let ((lat0, lon0), (lat1, lon1)) = chokepoint_patrol_corridor(id);
            for step in 0..=10 {
                let t = step as f32 / 10.0;
                let lat = lat0 + (lat1 - lat0) * t;
                let lon = lon0 + (lon1 - lon0) * t;
                assert!(
                    !land.is_any_land(f64::from(lon), f64::from(lat)),
                    "{id:?} patrol point step={step} ({lat:.2}, {lon:.2}) clipped land!"
                );
            }
        }
    }
}
