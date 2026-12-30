//! Block 2: Physical 3D Chokepoint Naval Task Forces, Cross-Border War Front
//! Armored Divisions (direct-fire APFSDS tank duels seated flush on mountain
//! slopes), Tight Frontline Fighter Sorties firing sculpted 3D Tactical
//! Missiles, Real-Time 3D Draped Territorial Conquest Overlays, and Real
//! Volumetric WGSL Smoke & Fireball VFX (zero spheres, zero red circles!).

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::prelude::*;

use crate::camera::MapCamera;
use crate::countries::{lat_lon_to_vec3, CountryLandIndex, GlobeSurface, MapSurface, Nation};
use crate::economy::{player_iso, NationEconomy};
use crate::game::{GlobePresentation, MapView, PlayPhase};
use crate::globe::GLOBE_RADIUS;
use crate::map::{flat_project, MapLandBorders, MapTerrainPbrAssets};
use crate::nexus::{ChokepointId, ChokepointStatus, NexusState, TacticalVfxEvent};
use crate::settings::GameSettings;
use crate::vfx_smoke::{BillboardVfx, VolumetricSmokeMaterial, VolumetricVfxAssets};
use crate::war::{ActiveWars, WarPhase};
use crate::world3d::infra::MapInfraRoot;
use crate::world3d::models::{
    spawn_drone_children, spawn_fighter_children, spawn_missile_children, spawn_soldier_children,
    spawn_tank_children, spawn_warship_children, BlenderModelOverrides, BuiltinGlbCatalog,
    PulseGlow, RisingPuff, World3dPalette,
};
use crate::world3d::{
    globe_surface_transform, map_ground_transform, map_sea_transform, map_size, map_tank_transform,
    map_unit_scale,
};

#[derive(Resource, Default)]
pub(crate) struct Military3dSync {
    chokepoint_key: String,
    occupation_key: String,
    war_key: String,
}

/// Caches the live curved frontline points computed for each active war's 3D
/// territorial occupation overlay so tank platoons and frontline fighters stay
/// locked to the exact advancing edge of the conqueror's color!
#[derive(Resource, Default)]
pub(crate) struct WarFrontlineCache {
    pub frontline_points: HashMap<(String, String), Vec<(f32, f32)>>,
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

#[derive(Component)]
pub(crate) struct WarOccupationEntity;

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

/// Opposing tank platoon pair anchored cleanly across the real frontier.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrontlineTankPair {
    pub att_pos: (f32, f32),
    pub def_pos: (f32, f32),
}

/// Computed real-time geographic battlefront between two warring countries:
/// anchors right on their true shared border (or curved advancing conquest
/// line) with compact frontline close-air-support flight corridors!
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrontlineGeometry {
    /// Current active contact line center `(lat, lon)`.
    pub contact: (f32, f32),
    /// Unit vector in `(lon, lat)` space pointing from attacker -> defender.
    pub attack_dir: Vec2,
    /// Unit tangent along the frontline (perpendicular to `attack_dir`).
    pub tangent: Vec2,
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
        (from_side.0 - dir.y * 1.15 + tan.y * 0.45 * curve_sign).clamp(-80.0, 80.0),
        from_side.1 - dir.x * 1.35 + tan.x * 0.55 * curve_sign,
    );
    let exit = (
        (target.0 + dir.y * 1.05 - tan.y * 0.40 * curve_sign).clamp(-80.0, 80.0),
        target.1 + dir.x * 1.25 - tan.x * 0.48 * curve_sign,
    );
    (origin, exit, tan * (0.42 * curve_sign))
}

/// Picks up to `max_slots` evenly spaced points along a geographic polyline
/// (sorted along its principal variance axis so concave borders like Russia–
/// Ukraine are traversed cleanly from north to south instead of averaging into
/// the interior of Ukraine!).
fn sample_ordered_chain_points(points: &[(f32, f32)], max_slots: usize) -> Vec<(f32, f32)> {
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

/// Resolves the live frontline anchor, orientation, and compact close-air-
/// support flight corridor for ANY active war (Ukraine, Austria, France,
/// Switzerland, Germany, Slovenia, or global).
pub(crate) fn compute_war_frontline(
    att_iso: &str,
    def_iso: &str,
    att_cap: (f32, f32),
    def_cap: (f32, f32),
    attacker_progress: f64,
    borders: Option<&MapLandBorders>,
) -> FrontlineGeometry {
    let p_norm = (attacker_progress / 100.0).clamp(-1.0, 1.0) as f32;
    let shared = borders
        .map(|b| b.shared_border_points(att_iso, def_iso))
        .unwrap_or_default();

    // Pick the median point RIGHT ON the true shared border chain (not the raw
    // centroid, which falls deep inside concave countries like Ukraine!).
    let (border_lat, border_lon) = if !shared.is_empty() {
        let mids = sample_ordered_chain_points(&shared, 1);
        mids[0]
    } else {
        ((att_cap.0 + def_cap.0) * 0.5, (att_cap.1 + def_cap.1) * 0.5)
    };

    // March smoothly from the true geographic border into the defender when
    // attacker advances (`p_norm > 0`), or back into the attacker on counter-attack!
    let (contact_lat, contact_lon) = if p_norm >= 0.0 {
        let k = p_norm * 0.78;
        (
            border_lat + (def_cap.0 - border_lat) * k,
            border_lon + (def_cap.1 - border_lon) * k,
        )
    } else {
        let k = (-p_norm) * 0.78;
        (
            border_lat + (att_cap.0 - border_lat) * k,
            border_lon + (att_cap.1 - border_lon) * k,
        )
    };

    // Attack direction in `(lon, lat)` space (points toward defender's heartland)
    let raw_dir = Vec2::new(def_cap.1 - border_lon, def_cap.0 - border_lat);
    let fallback_dir = Vec2::new(def_cap.1 - att_cap.1, def_cap.0 - att_cap.0);
    let attack_dir = if raw_dir.length_squared() > 0.04 {
        raw_dir.normalize()
    } else {
        fallback_dir.normalize_or(Vec2::X)
    };
    let tangent = Vec2::new(-attack_dir.y, attack_dir.x);

    FrontlineGeometry {
        contact: (contact_lat, contact_lon),
        attack_dir,
        tangent,
    }
}

/// Probes around a border point `(b_lat, b_lon)` using `CountryLandIndex` to
/// find exact cross-border positions so attacker tanks start STRICTLY on
/// `att_iso`'s side (e.g. Russia / Italy) and defender tanks STRICTLY on
/// `def_iso`'s side (e.g. Ukraine / Austria / France / Switzerland)!
fn probe_cross_border_pair(
    b_lat: f32,
    b_lon: f32,
    pref_dir: Vec2,
    att_iso: &str,
    def_iso: &str,
    land_index: Option<&CountryLandIndex>,
) -> Option<FrontlineTankPair> {
    let Some(land) = land_index else {
        let a = (
            (b_lat - pref_dir.y * 0.56).clamp(-82.0, 82.0),
            b_lon - pref_dir.x * 0.68,
        );
        let d = (
            (b_lat + pref_dir.y * 0.56).clamp(-82.0, 82.0),
            b_lon + pref_dir.x * 0.68,
        );
        return Some(FrontlineTankPair {
            att_pos: a,
            def_pos: d,
        });
    };

    let cos_lat = b_lat.to_radians().cos().abs().max(0.32);
    // Try comfortable combat gaps first (larger gap = clear direct-fire visual),
    // falling back to tighter gap for compact Alpine nations (Switzerland/Slovenia).
    for &radius_lat in &[0.58f32, 0.44, 0.34] {
        let radius_lon = radius_lat / cos_lat;
        let mut best: Option<(f32, FrontlineTankPair)> = None;
        for step in 0..24 {
            let theta = (step as f32 / 24.0) * TAU;
            let dir = Vec2::new(theta.cos(), theta.sin());
            let d_lat = (b_lat + dir.y * radius_lat).clamp(-82.0, 82.0);
            let d_lon = b_lon + dir.x * radius_lon;
            let a_lat = (b_lat - dir.y * radius_lat).clamp(-82.0, 82.0);
            let a_lon = b_lon - dir.x * radius_lon;

            let a_ok = land.contains_point(att_iso, f64::from(a_lon), f64::from(a_lat));
            let d_ok = land.contains_point(def_iso, f64::from(d_lon), f64::from(d_lat));
            if a_ok && d_ok {
                let score = dir.dot(pref_dir);
                if best.is_none_or(|(s, _)| score > s) {
                    best = Some((
                        score,
                        FrontlineTankPair {
                            att_pos: (a_lat, a_lon),
                            def_pos: (d_lat, d_lon),
                        },
                    ));
                }
            }
        }
        if let Some((_, pair)) = best {
            return Some(pair);
        }
    }
    None
}

/// Resolves up to 3 well-spaced, strictly non-overlapping opposing tank pairs
/// along the REAL border or live curved conquest frontline:
/// - Opening/border stage (`|progress| < 18%`, including Russia-Ukraine Day-0
///   at `12%` and newly declared Italy-France/Austria/Switzerland/Germany wars):
///   attacker tanks sit strictly on the attacker's home border side (e.g. Russia
///   or Italy) firing straight across into the defender's side (e.g. Ukraine or
///   France/Austria/Switzerland), NEVER both crammed inside the same country!
/// - Deep advance stage (`|progress| >= 18%`): tanks ride right along the live
///   3D-colored conquest frontier edge — advancing tanks inside the newly
///   captured colored zone, defending tanks inside the remaining territory!
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_frontline_tank_pairs(
    att_iso: &str,
    def_iso: &str,
    att_cap: (f32, f32),
    def_cap: (f32, f32),
    attacker_progress: f64,
    borders: Option<&MapLandBorders>,
    land_index: Option<&CountryLandIndex>,
    occupation_front_pts: &[(f32, f32)],
) -> Vec<FrontlineTankPair> {
    let geo = compute_war_frontline(
        att_iso,
        def_iso,
        att_cap,
        def_cap,
        attacker_progress,
        borders,
    );
    let shared = borders
        .map(|b| b.shared_border_points(att_iso, def_iso))
        .unwrap_or_default();

    let mut pairs: Vec<FrontlineTankPair> = Vec::new();
    let push_pair = |pairs: &mut Vec<FrontlineTankPair>, cand: FrontlineTankPair| {
        const MIN_SAME_SIDE_DIST: f32 = 0.92;
        const MIN_OPPOSING_DIST: f32 = 0.62;
        let a_xy = flat_project(f64::from(cand.att_pos.1), f64::from(cand.att_pos.0));
        let d_xy = flat_project(f64::from(cand.def_pos.1), f64::from(cand.def_pos.0));
        if a_xy.distance(d_xy) < MIN_OPPOSING_DIST {
            return;
        }
        let overlaps_existing = pairs.iter().any(|p| {
            let pa = flat_project(f64::from(p.att_pos.1), f64::from(p.att_pos.0));
            let pd = flat_project(f64::from(p.def_pos.1), f64::from(p.def_pos.0));
            a_xy.distance(pa) < MIN_SAME_SIDE_DIST
                || d_xy.distance(pd) < MIN_SAME_SIDE_DIST
                || a_xy.distance(pd) < MIN_OPPOSING_DIST
                || d_xy.distance(pa) < MIN_OPPOSING_DIST
        });
        if !overlaps_existing {
            pairs.push(cand);
        }
    };

    // Case 1: Deep advance (> 18% penetration) with live curved 3D conquest edge!
    // Tanks fight directly across the advancing color boundary.
    if attacker_progress.abs() >= 18.0 && !occupation_front_pts.is_empty() {
        let advancing_attacker = attacker_progress > 0.0;
        let losing_iso = if advancing_attacker { def_iso } else { att_iso };
        let anchors = sample_ordered_chain_points(occupation_front_pts, 3);
        let shared_flat: Vec<Vec2> = shared
            .iter()
            .map(|&(la, lo)| flat_project(f64::from(lo), f64::from(la)))
            .collect();
        let fallback_back = if advancing_attacker { att_cap } else { def_cap };
        let fallback_back_xy = flat_project(f64::from(fallback_back.1), f64::from(fallback_back.0));

        for (b_lat, b_lon) in anchors {
            let p_xy = flat_project(f64::from(b_lon), f64::from(b_lat));
            let nearest_border_xy = shared_flat
                .iter()
                .copied()
                .min_by(|a, b| a.distance(p_xy).total_cmp(&b.distance(p_xy)))
                .unwrap_or(fallback_back_xy);
            // Direction pointing FROM conquered border INTO remaining defender heartland
            let push_xy = (p_xy - nearest_border_xy).normalize_or(Vec2::new(
                if advancing_attacker {
                    geo.attack_dir.x
                } else {
                    -geo.attack_dir.x
                },
                if advancing_attacker {
                    geo.attack_dir.y
                } else {
                    -geo.attack_dir.y
                },
            ));
            let cos_lat = b_lat.to_radians().cos().abs().max(0.32);
            let step_lat = 0.48f32;
            let step_lon = step_lat / cos_lat;
            let adv_pos = (
                (b_lat - push_xy.y * step_lat).clamp(-82.0, 82.0),
                b_lon - push_xy.x * step_lon,
            );
            let lose_pos = (
                (b_lat + push_xy.y * step_lat).clamp(-82.0, 82.0),
                b_lon + push_xy.x * step_lon,
            );
            // Ensure defender side stays on land of the losing nation when possible
            let lose_ok = land_index.is_none_or(|idx| {
                idx.contains_point(losing_iso, f64::from(lose_pos.1), f64::from(lose_pos.0))
            });
            if lose_ok {
                let pair = if advancing_attacker {
                    FrontlineTankPair {
                        att_pos: adv_pos,
                        def_pos: lose_pos,
                    }
                } else {
                    FrontlineTankPair {
                        att_pos: lose_pos,
                        def_pos: adv_pos,
                    }
                };
                push_pair(&mut pairs, pair);
            }
        }
    }

    // Case 2: Opening / cross-border war (including Russia-Ukraine Day-0 at 12%
    // and Italy attacking Austria/France/Switzerland/Germany at 0%..18%)!
    // Attacker tanks strictly inside attacker territory (e.g. Russia / Italy),
    // Defender tanks strictly inside defender territory (e.g. Ukraine / France / Alps)!
    if pairs.is_empty() && !shared.is_empty() {
        let anchors = sample_ordered_chain_points(&shared, 3);
        for (b_lat, b_lon) in anchors {
            if let Some(pair) =
                probe_cross_border_pair(b_lat, b_lon, geo.attack_dir, att_iso, def_iso, land_index)
            {
                push_pair(&mut pairs, pair);
            }
        }
        // Fallback: if border sampling yielded fewer than 1 pair (e.g. tiny exclave),
        // scan more border points to guarantee at least 1 clean cross-border duel.
        if pairs.is_empty() {
            let step = (shared.len() / 12).max(1);
            for &(b_lat, b_lon) in shared.iter().step_by(step) {
                if let Some(pair) = probe_cross_border_pair(
                    b_lat,
                    b_lon,
                    geo.attack_dir,
                    att_iso,
                    def_iso,
                    land_index,
                ) {
                    push_pair(&mut pairs, pair);
                    if pairs.len() >= 2 {
                        break;
                    }
                }
            }
        }
    }

    // Case 3: Non-neighboring / overseas theater fallback
    if pairs.is_empty() {
        let (mid_lat, mid_lon) = geo.contact;
        let dir = geo.attack_dir;
        let tan = geo.tangent;
        for &lat_off in &[-0.85f32, 0.0, 0.85] {
            let a_pos = (
                (mid_lat - dir.y * 0.65 + tan.y * lat_off).clamp(-82.0, 82.0),
                mid_lon - dir.x * 0.78 + tan.x * lat_off,
            );
            let d_pos = (
                (mid_lat + dir.y * 0.65 + tan.y * lat_off).clamp(-82.0, 82.0),
                mid_lon + dir.x * 0.78 + tan.x * lat_off,
            );
            push_pair(
                &mut pairs,
                FrontlineTankPair {
                    att_pos: a_pos,
                    def_pos: d_pos,
                },
            );
        }
    }

    pairs
}

/// Short-lived expanding & dissolving particle for ship sea-foam wakes and
/// fighter/airliner high-altitude contrails.
#[derive(Component)]
pub(crate) struct TrailParticle {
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

fn flat_vis(phase: PlayPhase, view: MapView) -> Visibility {
    if phase == PlayPhase::Running && view == MapView::Map {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

fn globe_vis(phase: PlayPhase, view: MapView) -> Visibility {
    if phase == PlayPhase::Running && view == MapView::Globe {
        Visibility::Visible
    } else {
        Visibility::Hidden
    }
}

/// Builds and synchronizes real-time 3D terrain-draped territorial conquest
/// overlays (`MapWarOccupationFill` + `MapWarFrontlineRibbon`) so as Russia
/// advances in Ukraine (or Italy advances in France/Switzerland/Austria/Germany),
/// the captured terrain smoothly turns the conqueror's exact political color
/// right over the 3D hills and mountains!
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_war_occupation_overlays(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    presentation: Res<GlobePresentation>,
    wars: Res<ActiveWars>,
    terrain_assets: Option<Res<MapTerrainPbrAssets>>,
    borders: Option<Res<MapLandBorders>>,
    nations: Query<(&Nation, &NationEconomy)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    existing: Query<Entity, With<WarOccupationEntity>>,
    mut cache: ResMut<WarFrontlineCache>,
    mut sync: ResMut<Military3dSync>,
) {
    if *phase != PlayPhase::Running {
        if !sync.occupation_key.is_empty() {
            for e in &existing {
                commands.entity(e).despawn();
            }
            sync.occupation_key.clear();
            cache.frontline_points.clear();
        }
        return;
    }

    let Some(terrain_assets) = terrain_assets else {
        return;
    };

    let mut key = String::with_capacity(96);
    for f in &wars.fronts {
        if f.phase == WarPhase::Fighting {
            let bucket = (f.attacker_progress / 2.0).round() as i32;
            key.push_str(&format!("{}>{}:{};", f.attacker, f.defender, bucket));
        }
    }
    if key == sync.occupation_key {
        return;
    }
    sync.occupation_key = key;
    cache.frontline_points.clear();

    for e in &existing {
        commands.entity(e).despawn();
    }

    let vis = if *phase == PlayPhase::Running
        && *view == MapView::Map
        && *presentation == GlobePresentation::Political
    {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    for front in wars.fronts.iter().filter(|w| w.phase == WarPhase::Fighting) {
        let p_norm = (front.attacker_progress / 100.0).clamp(-1.0, 1.0) as f32;
        if p_norm.abs() < 0.015 {
            continue;
        }
        let Some((_, att)) = nations.iter().find(|(n, _)| n.iso_num == front.attacker) else {
            continue;
        };
        let Some((_, def)) = nations.iter().find(|(n, _)| n.iso_num == front.defender) else {
            continue;
        };

        let (adv_iso, lose_iso, adv_anchor, fraction) = if p_norm > 0.0 {
            (
                front.attacker.as_str(),
                front.defender.as_str(),
                (att.lat as f32, att.lon as f32),
                p_norm,
            )
        } else {
            (
                front.defender.as_str(),
                front.attacker.as_str(),
                (def.lat as f32, def.lon as f32),
                -p_norm,
            )
        };

        let Some(polygons) = terrain_assets.country_polygons.get(lose_iso) else {
            continue;
        };
        let shared = borders
            .as_deref()
            .map(|b| b.shared_border_points(adv_iso, lose_iso))
            .unwrap_or_default();

        let Some(bundle) = crate::map::build_war_occupation_meshes(
            polygons,
            Some(terrain_assets.inland.as_ref()),
            &shared,
            adv_anchor,
            fraction,
        ) else {
            continue;
        };

        cache.frontline_points.insert(
            (front.attacker.clone(), front.defender.clone()),
            bundle.frontline_points,
        );

        let adv_color = crate::countries::with_paint_alpha(
            crate::countries::nation_color(adv_iso),
            crate::game::MapMode::Politica,
            true,
        );
        commands.spawn((
            Name::new(format!("MapWarOccupationFill {adv_iso}_in_{lose_iso}")),
            MapSurface,
            crate::terrain::PoliticalReliefSurface,
            WarOccupationEntity,
            Pickable::IGNORE,
            Mesh3d(meshes.add(bundle.fill_mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: adv_color,
                base_color_texture: Some(terrain_assets.land_relief_tex.clone()),
                normal_map_texture: Some(terrain_assets.land_normal_tex.clone()),
                flip_normal_map_y: true,
                occlusion_texture: Some(terrain_assets.land_orm_tex.clone()),
                metallic_roughness_texture: Some(terrain_assets.land_orm_tex.clone()),
                alpha_mode: AlphaMode::Opaque,
                perceptual_roughness: 1.0,
                metallic: 1.0,
                ..default()
            })),
            vis,
        ));

        if let Some(front_mesh) = bundle.frontline_mesh {
            commands.spawn((
                Name::new(format!("MapWarFrontlineRibbon {adv_iso}_in_{lose_iso}")),
                MapSurface,
                crate::terrain::PoliticalReliefSurface,
                WarOccupationEntity,
                Pickable::IGNORE,
                Mesh3d(meshes.add(front_mesh)),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::srgba(0.92, 0.24, 0.18, 0.90),
                    emissive: LinearRgba::rgb(0.45, 0.08, 0.04),
                    unlit: true,
                    alpha_mode: AlphaMode::Blend,
                    ..default()
                })),
                vis,
            ));
        }
    }
}

/// Spawns orbiting 3D Naval Task Forces (Frigate when Open; Aircraft Carrier +
/// Escorts + Pulsing Radar Ring when Tension/Blockaded) at all 6 global
/// strategic chokepoints on BOTH the 2.5D flat map and the 3D globe.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_chokepoint_fleets(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    nexus: Res<NexusState>,
    cameras: Query<&MapCamera>,
    existing: Query<Entity, With<ChokepointFleet>>,
    mut sync: ResMut<Military3dSync>,
) {
    if *phase != PlayPhase::Running {
        if !sync.chokepoint_key.is_empty() {
            for e in &existing {
                commands.entity(e).despawn();
            }
            sync.chokepoint_key.clear();
        }
        return;
    }

    let mut key = String::with_capacity(96);
    for cp in &nexus.chokepoints {
        key.push_str(cp.id.short_label());
        key.push(':');
        key.push_str(cp.status.label_it());
        key.push(';');
    }
    if key == sync.chokepoint_key {
        return;
    }
    sync.chokepoint_key = key;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let map_h = cameras.iter().next().map_or(48.0, |c| c.height);
    let m_vis = flat_vis(*phase, *view);
    let g_vis = globe_vis(*phase, *view);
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
                        &builtins,
                        &overrides,
                        carrier_here,
                        ring.clone(),
                    );
                });

            // 3D Globe warship
            let g_scale = if carrier_here { 0.022 } else { 0.017 };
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
                    spawn_warship_children(
                        parent,
                        &palette,
                        &builtins,
                        &overrides,
                        carrier_here,
                        ring,
                    );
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
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    wars: Res<ActiveWars>,
    borders: Option<Res<MapLandBorders>>,
    land_index: Option<Res<CountryLandIndex>>,
    front_cache: Res<WarFrontlineCache>,
    nations: Query<(&Nation, &NationEconomy)>,
    cameras: Query<&MapCamera>,
    existing: Query<Entity, With<WarFrontEntity>>,
    mut sync: ResMut<Military3dSync>,
) {
    if *phase != PlayPhase::Running {
        if !sync.war_key.is_empty() {
            for e in &existing {
                commands.entity(e).despawn();
            }
            sync.war_key.clear();
        }
        return;
    }

    let p_iso = player_iso();
    let player_eco = nations
        .iter()
        .find(|(n, _)| n.iso_num == p_iso)
        .map(|(_, e)| e);
    let player_unrest = player_eco.is_some_and(|e| e.stability_pct < 48.0 || e.approval_pct < 36.0);
    let player_grid_stress = player_eco.is_some_and(|e| e.energy_reserve_ratio < 0.94);

    // The player is part of the key: loading another nation's save flips the
    // friend/foe liveries and moves the domestic unrest markers.
    let mut key = format!(
        "P:{p_iso}U:{}G:{}|",
        u8::from(player_unrest),
        u8::from(player_grid_stress)
    );
    for f in &wars.fronts {
        if f.phase == WarPhase::Fighting {
            let bucket = (f.attacker_progress / 2.0).round() as i32;
            let cache_len = front_cache
                .frontline_points
                .get(&(f.attacker.clone(), f.defender.clone()))
                .map_or(0, Vec::len);
            key.push_str(&format!(
                "{}>{}:{}:{};",
                f.attacker, f.defender, bucket, cache_len
            ));
        }
    }
    if key == sync.war_key {
        return;
    }
    sync.war_key = key;

    for e in &existing {
        commands.entity(e).despawn();
    }

    let map_h = cameras.iter().next().map_or(24.0, |c| c.height);
    let m_vis = flat_vis(*phase, *view);
    let g_vis = globe_vis(*phase, *view);
    let tank_base_scale = map_size::TANK;
    let tank_map_scale = map_unit_scale(map_h, tank_base_scale);
    let tank_footprint = (tank_map_scale * 0.55).clamp(0.18, 0.42);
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
        let Some((_, att)) = nations.iter().find(|(n, _)| n.iso_num == front.attacker) else {
            continue;
        };
        let Some((_, def)) = nations.iter().find(|(n, _)| n.iso_num == front.defender) else {
            continue;
        };
        let cached_pts = front_cache
            .frontline_points
            .get(&(front.attacker.clone(), front.defender.clone()))
            .map(Vec::as_slice)
            .unwrap_or(&[]);

        let tank_pairs = resolve_frontline_tank_pairs(
            &front.attacker,
            &front.defender,
            (att.lat as f32, att.lon as f32),
            (def.lat as f32, def.lon as f32),
            front.attacker_progress,
            borders.as_deref(),
            land_index.as_deref(),
            cached_pts,
        );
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
                    spawn_tank_children(parent, &palette, &builtins, &overrides, att_friendly);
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
                    spawn_tank_children(parent, &palette, &builtins, &overrides, def_friendly);
                });

            // Flanking 2-soldier tactical infantry fireteams alongside each
            // tank platoon on the 2.5D strategic map (loads `models/soldier.glb`!).
            let front_dir = Vec2::new(d_pos.1 - a_pos.1, d_pos.0 - a_pos.0).normalize_or(Vec2::X);
            let flank_tan = Vec2::new(-front_dir.y, front_dir.x);
            for (f_idx, &side_sign) in [-1.0f32, 1.0].iter().enumerate() {
                let lat_off = flank_tan.y * 0.24 * side_sign - front_dir.y * 0.08;
                let lon_off = flank_tan.x * 0.28 * side_sign - front_dir.x * 0.08;
                let s_att = (a_pos.0 + lat_off, a_pos.1 + lon_off);
                let s_def = (d_pos.0 - lat_off, d_pos.1 - lon_off);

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
                            base_scale: 0.022,
                            fire_timer: (slot as f32) * 0.48,
                            fire_period: period_a,
                            shot_count: slot as u32,
                            on_globe: true,
                        },
                        g_vis,
                        globe_surface_transform(a_pos.0, a_pos.1, 0.018, 0.022, 0.0),
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        spawn_tank_children(parent, &palette, &builtins, &overrides, att_friendly);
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
                            base_scale: 0.022,
                            fire_timer: 0.72 + (slot as f32) * 0.48,
                            fire_period: period_d,
                            shot_count: (slot + 5) as u32,
                            on_globe: true,
                        },
                        g_vis,
                        globe_surface_transform(d_pos.0, d_pos.1, 0.018, 0.022, PI),
                        Pickable::IGNORE,
                    ))
                    .with_children(|parent| {
                        spawn_tank_children(parent, &palette, &builtins, &overrides, def_friendly);
                    });
            }
        }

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
                            0.036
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
                        spawn_fighter_children(parent, &palette, &builtins, &overrides, friendly);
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
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    builtins: Res<BuiltinGlbCatalog>,
    cameras: Query<&MapCamera>,
    overrides: Res<BlenderModelOverrides>,
    mut nexus: ResMut<NexusState>,
) {
    if *phase != PlayPhase::Running || nexus.pending_vfx.is_empty() {
        return;
    }
    let m_vis = flat_vis(*phase, *view);
    let g_vis = globe_vis(*phase, *view);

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
                            &builtins,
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
        map_unit_scale(map_h, 0.44)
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
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    overrides: Res<BlenderModelOverrides>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<&MapCamera>,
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
    if *phase != PlayPhase::Running {
        // One-shot effects must not freeze over the menu globe or leak into
        // the next game.
        for entity in projectiles
            .iter()
            .map(|(entity, ..)| entity)
            .chain(shockwaves.iter().map(|(entity, ..)| entity))
        {
            commands.entity(entity).despawn();
        }
        return;
    }
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced { 0.0 } else { time.delta_secs() };
    let map_h = cameras.iter().next().map_or(48.0, |c| c.height);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    let m_vis = flat_vis(*phase, *view);
    let g_vis = globe_vis(*phase, *view);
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
                    commands.spawn((
                        Name::new("GlobeWarshipWake"),
                        GlobeSurface,
                        g_vis,
                        Mesh3d(palette.contact_shadow_quad.clone()),
                        MeshMaterial3d(palette.wake_foam_mat.clone()),
                        Transform::from_translation(stern_pos)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Y, up))
                            .with_scale(Vec3::splat(fleet.base_scale * 0.35)),
                        TrailParticle {
                            elapsed: 0.0,
                            duration: 1.4,
                            start_scale: fleet.base_scale * 0.32,
                            peak_scale: fleet.base_scale * 0.85,
                        },
                        Pickable::IGNORE,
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
                    commands.spawn((
                        Name::new("MapWarshipWake"),
                        MapSurface,
                        m_vis,
                        Mesh3d(palette.contact_shadow_quad.clone()),
                        MeshMaterial3d(palette.wake_foam_mat.clone()),
                        Transform::from_xyz(stern.x, stern.y, sea_z + 0.013)
                            .with_rotation(y_up_to_z_up)
                            .with_scale(Vec3::splat(s * 0.30)),
                        TrailParticle {
                            elapsed: 0.0,
                            duration: 1.55,
                            start_scale: s * 0.28,
                            peak_scale: s * 0.82,
                        },
                        Pickable::IGNORE,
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
            let a = lat_lon_to_vec3(sortie.from_lat, sortie.from_lon, 1.0).normalize_or(Vec3::Y);
            let b = lat_lon_to_vec3(sortie.to_lat, sortie.to_lon, 1.0).normalize_or(Vec3::X);
            let dir = a.lerp(b, u).normalize_or(Vec3::Y);
            let next_dir = a.lerp(b, (u + 0.025).min(1.0)).normalize_or(Vec3::Y);
            let lift = 0.048 + (u * PI).sin() * 0.075;
            let pos = dir * (GLOBE_RADIUS + lift);
            let fwd = (next_dir - dir).normalize_or(Vec3::X);
            tf.translation = pos;
            tf.look_to(fwd, dir);
            tf.scale = Vec3::splat((0.036 * edge_fade).max(1e-4));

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
                    let tail = pos - fwd * 0.018;
                    let up = tail.normalize_or(Vec3::Y);
                    commands.spawn((
                        Name::new("GlobeFighterContrail"),
                        GlobeSurface,
                        g_vis,
                        Mesh3d(palette.contact_shadow_quad.clone()),
                        MeshMaterial3d(palette.contrail_mat.clone()),
                        Transform::from_translation(tail)
                            .with_rotation(Quat::from_rotation_arc(Vec3::Y, up))
                            .with_scale(Vec3::splat(0.008)),
                        TrailParticle {
                            elapsed: 0.0,
                            duration: 1.05,
                            start_scale: 0.007,
                            peak_scale: 0.020,
                        },
                        Pickable::IGNORE,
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
                        commands.spawn((
                            Name::new("MapFighterVolumetricContrail"),
                            MapSurface,
                            m_vis,
                            Mesh3d(vfx.billboard_quad.clone()),
                            MeshMaterial3d(vfx.steam_for_age(0.18)),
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
                            Pickable::IGNORE,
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
                        if proj.on_globe { g_vis } else { m_vis },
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
        0.011
    } else if is_bullet {
        map_unit_scale(map_h, 0.24)
    } else {
        map_unit_scale(map_h, 0.42)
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
    vis: Visibility,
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
        let base_s = if is_missile { 0.075 } else { 0.048 };
        commands.spawn((
            Name::new("GlobeVolumetricFireball"),
            GlobeSurface,
            vis,
            Mesh3d(vfx.billboard_quad.clone()),
            MeshMaterial3d(vfx.fireball_for_age(0.05)),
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
            Pickable::IGNORE,
        ));
        return;
    }

    let scale_ref = map_unit_scale(map_h, if is_missile { 1.75 } else { 1.05 });
    let p = flat_project(f64::from(lon), f64::from(lat));
    let gz = crate::terrain::flat_surface_z_xy(p.x, p.y);

    // 1. Turbulent blackbody HDR fireball billboard (bloom-lit ragged flame cloud!)
    commands.spawn((
        Name::new("MapVolumetricFireball"),
        MapSurface,
        vis,
        Mesh3d(vfx.billboard_quad.clone()),
        MeshMaterial3d(vfx.fireball_for_age(0.04)),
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
        Pickable::IGNORE,
    ));

    // 2. Layered rising & curling dark volumetric war smoke billows!
    let puff_count = if is_missile { 3 } else { 2 };
    for i in 0..puff_count {
        let fi = i as f32;
        let off_x = (fi - 0.8) * scale_ref * 0.18;
        let off_y = (fi * 0.6 - 0.35) * scale_ref * 0.14;
        commands.spawn((
            Name::new("MapVolumetricBattleSmoke"),
            MapSurface,
            vis,
            Mesh3d(vfx.billboard_quad.clone()),
            MeshMaterial3d(vfx.battle_smoke_for_age(0.04)),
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
            Pickable::IGNORE,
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
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<&MapCamera>,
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
        ),
        (Without<BattleShellTracer>, Without<BattleMissile>),
    >,
) {
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced || *phase != PlayPhase::Running {
        0.0
    } else {
        time.delta_secs()
    };
    let map_h = cameras.iter().next().map_or(28.0, |c| c.height);
    let m_vis = flat_vis(*phase, *view);
    let g_vis = globe_vis(*phase, *view);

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
                    let foot_r = (tank_s * 0.55).clamp(0.18, 0.42);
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
                        let flash_s = map_unit_scale(map_h, 0.52);
                        commands.spawn((
                            Name::new("TankMuzzleVolumetricFlash"),
                            MapSurface,
                            m_vis,
                            Mesh3d(vfx.billboard_quad.clone()),
                            MeshMaterial3d(vfx.fireball_for_age(0.06)),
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
                            Pickable::IGNORE,
                        ));
                        commands.spawn((
                            Name::new("TankMuzzleGunsmoke"),
                            MapSurface,
                            m_vis,
                            Mesh3d(vfx.billboard_quad.clone()),
                            MeshMaterial3d(vfx.steam_for_age(0.12)),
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
                            Pickable::IGNORE,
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
                            let flash_s = map_unit_scale(map_h, 0.28);
                            commands.spawn((
                                Name::new("SoldierMuzzleFlash"),
                                MapSurface,
                                m_vis,
                                Mesh3d(vfx.billboard_quad.clone()),
                                MeshMaterial3d(vfx.fireball_for_age(0.05)),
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
                                Pickable::IGNORE,
                            ));
                            if soldier.burst_left == 0 {
                                commands.spawn((
                                    Name::new("SoldierGunsmoke"),
                                    MapSurface,
                                    m_vis,
                                    Mesh3d(vfx.billboard_quad.clone()),
                                    MeshMaterial3d(vfx.steam_for_age(0.18)),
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
                                    Pickable::IGNORE,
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
        if *phase != PlayPhase::Running {
            commands.entity(entity).despawn();
            continue;
        }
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
            tf.scale = Vec3::new(0.005, 0.005, 0.024);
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
            let bolt = map_unit_scale(map_h, if tr.is_bullet { 0.24 } else { 0.42 });
            tf.translation = pos;
            tf.look_to(vel, Vec3::Z);
            tf.scale = if tr.is_bullet {
                Vec3::new(bolt * 0.22, bolt * 0.22, bolt * 1.55)
            } else {
                Vec3::new(bolt * 0.46, bolt * 0.46, bolt * 2.15)
            };
        }

        if u >= 1.0 {
            let vis = if tr.on_globe { g_vis } else { m_vis };
            if tr.is_bullet {
                // Crisp small-arms spark + dust/smoke puff at bullet impact!
                if let Some(vfx) = volumetric.as_deref() {
                    let s = map_unit_scale(map_h, 0.34);
                    commands.spawn((
                        Name::new("BulletImpactSpark"),
                        MapSurface,
                        vis,
                        Mesh3d(vfx.billboard_quad.clone()),
                        MeshMaterial3d(vfx.fireball_for_age(0.08)),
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
                        Pickable::IGNORE,
                    ));
                    commands.spawn((
                        Name::new("BulletImpactDust"),
                        MapSurface,
                        vis,
                        Mesh3d(vfx.billboard_quad.clone()),
                        MeshMaterial3d(vfx.battle_smoke_for_age(0.20)),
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
                        Pickable::IGNORE,
                    ));
                }
            } else {
                spawn_volumetric_explosion(
                    &mut commands,
                    &palette,
                    volumetric.as_deref(),
                    tr.on_globe,
                    vis,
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
        if *phase != PlayPhase::Running {
            commands.entity(entity).despawn();
            continue;
        }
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
            tf.scale = Vec3::splat(0.016);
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
            let m_scale = map_unit_scale(map_h, 0.44);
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
                        commands.spawn((
                            Name::new("MissileRocketExhaust"),
                            MapSurface,
                            m_vis,
                            Mesh3d(vfx.billboard_quad.clone()),
                            MeshMaterial3d(vfx.steam_for_age(0.08)),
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
                            Pickable::IGNORE,
                        ));
                    }
                }
            }
        }

        if u >= 1.0 {
            let vis = if msl.on_globe { g_vis } else { m_vis };
            spawn_volumetric_explosion(
                &mut commands,
                &palette,
                volumetric.as_deref(),
                msl.on_globe,
                vis,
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
    for (entity, mut p, mut tf, mut mat_h) in &mut vol_particles {
        if *phase != PlayPhase::Running {
            commands.entity(entity).despawn();
            continue;
        }
        let step_dt = time.delta_secs();
        p.elapsed += step_dt;
        let u = (p.elapsed / p.duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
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
    mut commands: Commands,
    time: Res<Time>,
    phase: Res<PlayPhase>,
    mut trails: Query<(Entity, &mut TrailParticle, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (entity, mut p, mut tf) in &mut trails {
        if *phase != PlayPhase::Running {
            commands.entity(entity).despawn();
            continue;
        }
        p.elapsed += dt;
        let u = (p.elapsed / p.duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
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
    fn war_frontline_anchors_on_shared_border_and_advances_smoothly() {
        let shapes = crate::countries::load_countries().expect("countries");
        let borders = crate::map::build_map_land_borders_for_test(&shapes);
        // Italy (380) vs Austria (040) share the Brenner/Alps frontier (~46.5°N, 11-13°E)
        let f0 = compute_war_frontline(
            "380",
            "040",
            (41.9, 12.5),
            (48.2, 16.4),
            0.0,
            Some(&borders),
        );
        let f50 = compute_war_frontline(
            "380",
            "040",
            (41.9, 12.5),
            (48.2, 16.4),
            50.0,
            Some(&borders),
        );
        let fm50 = compute_war_frontline(
            "380",
            "040",
            (41.9, 12.5),
            (48.2, 16.4),
            -50.0,
            Some(&borders),
        );
        assert!(
            (45.8..=47.4).contains(&f0.contact.0),
            "Italy-Austria contact at progress=0 should sit on the Alps border, got {:?}",
            f0.contact
        );
        assert!(
            f50.contact.0 > f0.contact.0 && fm50.contact.0 < f0.contact.0,
            "Advancing moves north into Austria ({:?}) while counter-attack moves south into Italy ({:?})",
            f50.contact,
            fm50.contact
        );
        // Fighters must stay compact around the active front (never flying to Moscow/Kyiv!)
        let (cas_o, cas_e, _) = compute_cas_corridor((46.0, 12.2), (47.0, 12.8), 1.0);
        let air_span = ((cas_e.0 - cas_o.0).powi(2) + (cas_e.1 - cas_o.1).powi(2)).sqrt();
        assert!(
            air_span < 4.5,
            "Fighter CAS corridor must stay tight around the frontline, got {air_span:.2}°"
        );
    }

    #[test]
    fn russia_ukraine_and_italy_neighbors_place_tanks_on_both_sides_without_overlap() {
        let shapes = crate::countries::load_countries().expect("countries");
        let borders = crate::map::build_map_land_borders_for_test(&shapes);
        let land = CountryLandIndex::from_shapes(&shapes);

        // 1. Russia (643) vs Ukraine (804) at Day-0 (12% progress):
        //    Russian tanks MUST sit inside Russia and Ukrainian tanks MUST sit inside Ukraine!
        let ru_ua = resolve_frontline_tank_pairs(
            "643",
            "804",
            (55.75, 37.62),
            (50.45, 30.52),
            12.0,
            Some(&borders),
            Some(&land),
            &[],
        );
        assert!(
            !ru_ua.is_empty(),
            "Russia-Ukraine front must produce opposing tank pairs"
        );
        for (i, pair) in ru_ua.iter().enumerate() {
            assert!(
                land.contains_point("643", f64::from(pair.att_pos.1), f64::from(pair.att_pos.0)),
                "Russian tank #{i} {:?} must be inside Russia, not inside Ukraine!",
                pair.att_pos
            );
            assert!(
                land.contains_point("804", f64::from(pair.def_pos.1), f64::from(pair.def_pos.0)),
                "Ukrainian tank #{i} {:?} must be inside Ukraine!",
                pair.def_pos
            );
        }

        // 2. Italy (380) attacking France (250), Switzerland (756), Austria (040):
        //    every pair places Italian tanks inside Italy & defenders inside enemy land,
        //    and all tanks stay cleanly separated without overlapping!
        for (def_iso, def_cap) in [
            ("250", (48.85, 2.35)),
            ("756", (46.95, 7.45)),
            ("040", (48.20, 16.37)),
        ] {
            let pairs = resolve_frontline_tank_pairs(
                "380",
                def_iso,
                (41.9, 12.5),
                def_cap,
                0.0,
                Some(&borders),
                Some(&land),
                &[],
            );
            assert!(
                !pairs.is_empty(),
                "Italy vs {def_iso} must spawn opposing tank pairs"
            );
            let mut all_xy = Vec::new();
            for p in &pairs {
                assert!(
                    land.contains_point("380", f64::from(p.att_pos.1), f64::from(p.att_pos.0)),
                    "Italy vs {def_iso}: attacker tank {:?} must sit inside Italy",
                    p.att_pos
                );
                assert!(
                    land.contains_point(def_iso, f64::from(p.def_pos.1), f64::from(p.def_pos.0)),
                    "Italy vs {def_iso}: defender tank {:?} must sit inside {def_iso}",
                    p.def_pos
                );
                all_xy.push(flat_project(f64::from(p.att_pos.1), f64::from(p.att_pos.0)));
                all_xy.push(flat_project(f64::from(p.def_pos.1), f64::from(p.def_pos.0)));
            }
            for i in 0..all_xy.len() {
                for j in (i + 1)..all_xy.len() {
                    assert!(
                        all_xy[i].distance(all_xy[j]) >= 0.60,
                        "Italy vs {def_iso}: tanks {i} and {j} overlap!"
                    );
                }
            }
        }
    }

    #[test]
    fn war_occupation_mesh_grows_monotonically_in_ukraine_with_progress() {
        let shapes = crate::countries::load_countries().expect("countries");
        let borders = crate::map::build_map_land_borders_for_test(&shapes);
        let ukraine = shapes
            .iter()
            .find(|c| c.iso_num == "804")
            .expect("Ukraine polygon");
        let shared = borders.shared_border_points("643", "804");
        let b12 = crate::map::build_war_occupation_meshes(
            &ukraine.polygons,
            None,
            &shared,
            (55.75, 37.62),
            0.12,
        )
        .expect("12% Russian occupation mesh in Ukraine");
        let b50 = crate::map::build_war_occupation_meshes(
            &ukraine.polygons,
            None,
            &shared,
            (55.75, 37.62),
            0.50,
        )
        .expect("50% Russian occupation mesh in Ukraine");
        assert!(b12.fill_mesh.count_vertices() > 30);
        assert!(b12.frontline_mesh.is_some());
        assert!(
            b50.fill_mesh.count_vertices() > b12.fill_mesh.count_vertices(),
            "Conquered 3D territory must expand smoothly as Russia advances: 12%={} vs 50%={}",
            b12.fill_mesh.count_vertices(),
            b50.fill_mesh.count_vertices()
        );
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
