//! Block 2: Physical 3D Chokepoint Naval Task Forces, War Front Armored
//! Divisions & Fighter Sorties, Crisis Smoke/Grid Rings, and live Tactical VFX
//! (Cyber-Attack Arcs, Drone Strike Formations, Naval Escorts, AI Site Pulses).

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::camera::MapCamera;
use crate::countries::{lat_lon_to_vec3, GlobeSurface, MapSurface, Nation};
use crate::economy::{player_iso, NationEconomy};
use crate::game::{GlobePresentation, MapView, PlayPhase};
use crate::globe::GLOBE_RADIUS;
use crate::map::{flat_project, MapLandBorders};
use crate::nexus::{ChokepointId, ChokepointStatus, NexusState, TacticalVfxEvent};
use crate::settings::GameSettings;
use crate::war::{ActiveWars, WarPhase};
use crate::world3d::infra::MapInfraRoot;
use crate::world3d::models::{
    spawn_fighter_children, spawn_tank_children, spawn_warship_children, BlenderModelOverrides,
    BuiltinGlbCatalog, PulseGlow, RisingPuff, World3dPalette,
};
use crate::world3d::{
    globe_surface_transform, map_ground_transform, map_sea_transform, map_unit_scale,
};

#[derive(Resource, Default)]
pub(crate) struct Military3dSync {
    chokepoint_key: String,
    war_key: String,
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
pub(crate) struct WarCombatSortie {
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    bomb_lat: f32,
    bomb_lon: f32,
    phase: f32,
    speed: f32,
    wake_timer: f32,
    dropped_front_bomb: bool,
    dropped_rear_bomb: bool,
    on_globe: bool,
}

/// Active frontline MBT tank platoon unit that periodically exchanges live
/// glowing shell fire, muzzle flashes, explosions, and smoke with opposing tanks!
#[derive(Component)]
pub(crate) struct BattleTankUnit {
    lat: f32,
    lon: f32,
    target_lat: f32,
    target_lon: f32,
    fire_timer: f32,
    fire_period: f32,
    on_globe: bool,
}

/// Live glowing tank shell or air-dropped tactical bomb streaking to impact.
#[derive(Component)]
pub(crate) struct BattleShellTracer {
    from_lat: f32,
    from_lon: f32,
    to_lat: f32,
    to_lon: f32,
    start_alt: f32,
    arc_height: f32,
    elapsed: f32,
    duration: f32,
    is_bomb: bool,
    on_globe: bool,
}

/// Fiery HDR explosion burst (expanding core + shock flash) at shell/bomb impact.
#[derive(Component)]
pub(crate) struct BattleExplosion {
    elapsed: f32,
    duration: f32,
    start_scale: f32,
    peak_scale: f32,
}

/// Rising volumetric battle smoke puff drifting gently above an impact site.
#[derive(Component)]
pub(crate) struct BattleSmokePuff {
    elapsed: f32,
    duration: f32,
    start_scale: f32,
    peak_scale: f32,
    rise_speed: f32,
    drift: Vec2,
    on_globe: bool,
}

/// Computed real-time geographic battlefront between two warring countries:
/// anchors right on their true shared border (when neighbors) and marches
/// smoothly forward/backward as `attacker_progress` moves in `-100..=+100`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FrontlineGeometry {
    /// Current active contact line center `(lat, lon)`.
    pub contact: (f32, f32),
    /// Unit vector in `(lon, lat)` space pointing from attacker -> defender.
    pub attack_dir: Vec2,
    /// Unit tangent along the frontline (perpendicular to `attack_dir`).
    pub tangent: Vec2,
    /// Attacker tactical bomber staging point (behind the active front).
    pub att_air_origin: (f32, f32),
    /// Attacker bomber strike run endpoint (enemy rear / target city zone).
    pub att_air_target: (f32, f32),
    /// Defender counter-strike fighter staging point.
    pub def_air_origin: (f32, f32),
    /// Defender counter-strike endpoint over the advancing front.
    pub def_air_target: (f32, f32),
}

/// Resolves the live frontline anchor, orientation, and tactical bombing
/// corridor for ANY active war (Ukraine, Austria, Slovenia, or global).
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

    let (border_lat, border_lon) = if !shared.is_empty() {
        let mut sum_lat = 0.0f32;
        let mut sum_lon = 0.0f32;
        for &(la, lo) in &shared {
            sum_lat += la;
            sum_lon += lo;
        }
        let n = shared.len() as f32;
        (sum_lat / n, sum_lon / n)
    } else {
        ((att_cap.0 + def_cap.0) * 0.5, (att_cap.1 + def_cap.1) * 0.5)
    };

    // March smoothly from the true geographic border into the defender when
    // attacker advances (`p_norm > 0`), or back into the attacker on counter-attack!
    let (contact_lat, contact_lon) = if p_norm >= 0.0 {
        let k = p_norm * 0.80;
        (
            border_lat + (def_cap.0 - border_lat) * k,
            border_lon + (def_cap.1 - border_lon) * k,
        )
    } else {
        let k = (-p_norm) * 0.80;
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

    // Tactical bomber corridor: flies from a forward staging area behind the
    // front (NOT across half a continent from Moscow/Siberia!) directly over
    // the frontline & into the enemy capital/rear belt!
    let rear_dist =
        (Vec2::new(def_cap.1 - contact_lon, def_cap.0 - contact_lat).length()).clamp(1.6, 5.5);
    let att_air_origin = (
        (contact_lat - attack_dir.y * (rear_dist * 0.72)).clamp(-80.0, 80.0),
        contact_lon - attack_dir.x * (rear_dist * 0.72),
    );
    // Bombing corridor spans from the active frontline right across toward the
    // defender's capital / rear defenses (e.g. Frontline <-> Kiev or Frontline <-> Vienna).
    let att_air_target = (
        contact_lat + (def_cap.0 - contact_lat).clamp(-4.2, 4.2),
        contact_lon + (def_cap.1 - contact_lon).clamp(-5.5, 5.5),
    );
    let def_air_origin = att_air_target;
    let def_air_target = (
        (contact_lat - attack_dir.y * (rear_dist * 0.45)).clamp(-80.0, 80.0),
        contact_lon - attack_dir.x * (rear_dist * 0.45),
    );

    FrontlineGeometry {
        contact: (contact_lat, contact_lon),
        attack_dir,
        tangent,
        att_air_origin,
        att_air_target,
        def_air_origin,
        def_air_target,
    }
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
            let base_map_scale = if carrier_here { 0.48 } else { 0.36 };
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

/// Spawns 3D Armored Tank Platoons (actively exchanging live shell fire,
/// explosions & smoke) and Slower Tactical Strike Bombers for EVERY active war
/// (Ukraine + any war declared against Austria, Slovenia, etc.), plus physical
/// Protest Smoke Plumes and Grid-Stress Rings on the player's territory.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_war_front_units(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    wars: Res<ActiveWars>,
    borders: Option<Res<MapLandBorders>>,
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
    // Only ring the capital during a real grid crisis (< 94%), not Day-0 98% tightness.
    let player_grid_stress = player_eco.is_some_and(|e| e.energy_reserve_ratio < 0.94);

    let mut key = format!(
        "U:{}G:{}|",
        u8::from(player_unrest),
        u8::from(player_grid_stress)
    );
    for f in &wars.fronts {
        if f.phase == WarPhase::Fighting {
            // Re-anchor smoothly every 2% advance so tanks march across the map in real time!
            let bucket = (f.attacker_progress / 2.0).round() as i32;
            key.push_str(&format!("{}>{}:{};", f.attacker, f.defender, bucket));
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
    // Bigger, unmistakable armored platoons on every active battlefront!
    let tank_base_scale = 0.50;
    let tank_map_scale = map_unit_scale(map_h, tank_base_scale);

    // 1. Active War Fronts: Opposing MBT Armored Platoons (live tank-vs-tank
    //    fire, explosions & smoke — ZERO useless red circles!) + Tactical Strike Bombers.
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
        let geo = compute_war_frontline(
            &front.attacker,
            &front.defender,
            (att.lat as f32, att.lon as f32),
            (def.lat as f32, def.lon as f32),
            front.attacker_progress,
            borders.as_deref(),
        );
        let (mid_lat, mid_lon) = geo.contact;
        let dir = geo.attack_dir;
        let tan = geo.tangent;

        let p_att_ref = flat_project(
            f64::from(mid_lon - dir.x * 0.5),
            f64::from(mid_lat - dir.y * 0.5),
        );
        let p_def_ref = flat_project(
            f64::from(mid_lon + dir.x * 0.5),
            f64::from(mid_lat + dir.y * 0.5),
        );
        let heading = (p_def_ref.y - p_att_ref.y).atan2(p_def_ref.x - p_att_ref.x) - FRAC_PI_2;
        let att_friendly = front.attacker == p_iso;
        // Visually distinguish opposing armies even on AI-vs-AI wars (e.g. Russia vs Ukraine)
        let def_friendly = front.defender == p_iso || !att_friendly;

        // Spawn a 3-tank opposing armored line along the real contact front!
        let platoon_offsets = [-0.66f32, 0.0f32, 0.66f32];
        for (slot, &lat_off) in platoon_offsets.iter().enumerate() {
            let a_pos = (
                (mid_lat - dir.y * 0.72 + tan.y * lat_off).clamp(-82.0, 82.0),
                mid_lon - dir.x * 0.72 + tan.x * lat_off,
            );
            let d_pos = (
                (mid_lat + dir.y * 0.72 + tan.y * lat_off).clamp(-82.0, 82.0),
                mid_lon + dir.x * 0.72 + tan.x * lat_off,
            );
            let period_a = 0.88 + (slot as f32) * 0.24;
            let period_d = 0.96 + ((2 - slot) as f32) * 0.22;

            // Flat-map attacker tank (fires live tracers & shells across the line!)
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
                        fire_timer: (slot as f32) * 0.38 + (idx as f32) * 0.21,
                        fire_period: period_a,
                        on_globe: false,
                    },
                    m_vis,
                    map_ground_transform(a_pos.0, a_pos.1, 0.022, tank_map_scale, heading),
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_tank_children(parent, &palette, &builtins, &overrides, att_friendly);
                });

            // Flat-map defender tank (returns live fire!)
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
                        fire_timer: 0.55 + (slot as f32) * 0.41 + (idx as f32) * 0.17,
                        fire_period: period_d,
                        on_globe: false,
                    },
                    m_vis,
                    map_ground_transform(d_pos.0, d_pos.1, 0.022, tank_map_scale, heading + PI),
                    Pickable::IGNORE,
                ))
                .with_children(|parent| {
                    spawn_tank_children(parent, &palette, &builtins, &overrides, def_friendly);
                });

            // 3D Globe tanks (central pair + flank tank)
            if slot != 2 {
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
                            fire_timer: (slot as f32) * 0.45,
                            fire_period: period_a,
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
                            fire_timer: 0.65 + (slot as f32) * 0.45,
                            fire_period: period_d,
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

        // Slower, realistic tactical strike fighters bombing between the frontline
        // and target rear/city (one-way attack passes, zero fast ping-pong bouncing!).
        let sorties_cfg = [
            // Attacker lead bomber -> bombs frontline & defender rear/capital zone
            (
                geo.att_air_origin,
                geo.att_air_target,
                geo.contact,
                att_friendly,
                0.088f32,
                (idx as f32 * 0.27) % 1.0,
            ),
            // Attacker wingman slightly offset along the front
            (
                (
                    (geo.att_air_origin.0 + tan.y * 0.55).clamp(-80.0, 80.0),
                    geo.att_air_origin.1 + tan.x * 0.55,
                ),
                (
                    (geo.att_air_target.0 + tan.y * 0.45).clamp(-80.0, 80.0),
                    geo.att_air_target.1 + tan.x * 0.45,
                ),
                (
                    (geo.contact.0 + tan.y * 0.45).clamp(-80.0, 80.0),
                    geo.contact.1 + tan.x * 0.45,
                ),
                att_friendly,
                0.084f32,
                (idx as f32 * 0.27 + 0.48) % 1.0,
            ),
            // Defender tactical interceptor/counter-strike over the contact line
            (
                geo.def_air_origin,
                geo.def_air_target,
                geo.contact,
                def_friendly,
                0.094f32,
                (idx as f32 * 0.27 + 0.24) % 1.0,
            ),
        ];

        for (s_idx, (origin, target, bomb_pt, friendly, speed, start_phase)) in
            sorties_cfg.into_iter().enumerate()
        {
            for on_globe in [false, true] {
                // On globe keep 2 clean sorties per front to avoid clutter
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
                        to_lat: target.0,
                        to_lon: target.1,
                        bomb_lat: bomb_pt.0,
                        bomb_lon: bomb_pt.1,
                        phase: start_phase,
                        speed,
                        wake_timer: 0.0,
                        dropped_front_bomb: false,
                        dropped_rear_bomb: false,
                        on_globe,
                    },
                    Transform::from_scale(Vec3::splat(if on_globe {
                        0.026
                    } else {
                        map_unit_scale(map_h, 0.64)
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

    // 2. Player domestic unrest -> rising protest smoke + crimson beacon over capital.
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
                    map_ground_transform(p_lat, p_lon, 0.03, tank_map_scale, 0.0),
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
                    for p in 0..2 {
                        parent.spawn((
                            Mesh3d(palette.unit_sphere.clone()),
                            MeshMaterial3d(palette.smoke_dark.clone()),
                            Transform::from_xyz(p as f32 * 0.14 - 0.07, 0.35, 0.0)
                                .with_scale(Vec3::splat(0.28)),
                            RisingPuff {
                                base_y: 0.25,
                                rise: 0.95,
                                speed: 0.55,
                                phase: p as f32 * 0.5,
                            },
                            Pickable::IGNORE,
                        ));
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
                map_ground_transform(p_lat, p_lon, 0.026, tank_map_scale * 1.4, 0.0),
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
/// Drone Strike formations, Naval Escort waves, and AI Construction bursts!
#[allow(clippy::too_many_arguments)]
pub(crate) fn drain_tactical_vfx(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    mut nexus: ResMut<NexusState>,
) {
    if *phase != PlayPhase::Running || nexus.pending_vfx.is_empty() {
        return;
    }
    let m_vis = flat_vis(*phase, *view);
    let g_vis = globe_vis(*phase, *view);

    for event in nexus.pending_vfx.drain(..) {
        match event {
            TacticalVfxEvent::CyberArc {
                from_lat,
                from_lon,
                to_lat,
                to_lon,
            } => {
                // Launch a 4-packet electric-cyan cyber volley on both Map and Globe!
                for wave in 0..4 {
                    for on_globe in [false, true] {
                        let e = commands
                            .spawn((
                                Name::new(format!("CyberArcPacket {wave}")),
                                if on_globe { g_vis } else { m_vis },
                                Mesh3d(palette.unit_sphere.clone()),
                                MeshMaterial3d(if wave % 2 == 0 {
                                    palette.neon_cyan.clone()
                                } else {
                                    palette.neon_crimson.clone()
                                }),
                                Transform::from_scale(Vec3::splat(if on_globe {
                                    0.042
                                } else {
                                    0.85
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
                // Launch a 3-drone V-formation strike sortie on both Map and Globe!
                for d in 0..3 {
                    let spread = (d as f32 - 1.0) * 0.7;
                    for on_globe in [false, true] {
                        let mut entity = commands.spawn((
                            Name::new(format!("StrikeDroneVfx {d}")),
                            if on_globe { g_vis } else { m_vis },
                            Transform::from_scale(Vec3::splat(if on_globe { 0.024 } else { 0.46 })),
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
                            spawn_fighter_children(parent, &palette, &builtins, &overrides, true);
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
                        Transform::from_scale(Vec3::splat(if on_globe { 0.028 } else { 0.52 })),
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
                    map_ground_transform(lat, lon, 0.04, 0.6, 0.0),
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

/// Animates chokepoint naval patrols, war combat sorties, live tactical VFX
/// trajectories, and expanding impact shockwaves.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn animate_military_and_vfx(
    mut commands: Commands,
    time: Res<Time>,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    presentation: Res<GlobePresentation>,
    palette: Res<World3dPalette>,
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
        // Smooth deceleration near channel turnaround buoys while staying 100% in water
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

    // 2. Slower one-way tactical bombing sorties (zero frantic ping-pong!)
    //    dropping live air-strike bombs over the frontline & enemy rear zone!
    for (mut sortie, mut tf) in &mut sorties {
        let prev_phase = sortie.phase;
        sortie.phase = (sortie.phase + sortie.speed * dt).rem_euclid(1.0);
        if sortie.phase < prev_phase {
            sortie.dropped_front_bomb = false;
            sortie.dropped_rear_bomb = false;
        }
        let u = sortie.phase;
        // Smooth entry/exit scale fade at edges of the sortie so jets never
        // snap-pop or bounce backwards!
        let edge_fade = (u / 0.12).min(1.0) * ((1.0 - u) / 0.12).min(1.0);
        let cur_lat = sortie.from_lat + (sortie.to_lat - sortie.from_lat) * u;
        let cur_lon = sortie.from_lon + (sortie.to_lon - sortie.from_lon) * u;

        if sortie.on_globe {
            let a = lat_lon_to_vec3(sortie.from_lat, sortie.from_lon, 1.0).normalize_or(Vec3::Y);
            let b = lat_lon_to_vec3(sortie.to_lat, sortie.to_lon, 1.0).normalize_or(Vec3::X);
            let dir = a.lerp(b, u).normalize_or(Vec3::Y);
            let next_dir = a.lerp(b, (u + 0.025).min(1.0)).normalize_or(Vec3::Y);
            let lift = 0.045 + (u * PI).sin() * 0.11;
            let pos = dir * (GLOBE_RADIUS + lift);
            let fwd = (next_dir - dir).normalize_or(Vec3::X);
            tf.translation = pos;
            tf.look_to(fwd, dir);
            tf.scale = Vec3::splat((0.024 * edge_fade).max(1e-4));

            if dt > 0.0 && *view == MapView::Globe {
                if !sortie.dropped_front_bomb && u >= 0.48 {
                    sortie.dropped_front_bomb = true;
                    spawn_battle_tracer(
                        &mut commands,
                        &palette,
                        true,
                        g_vis,
                        (cur_lat, cur_lon),
                        (sortie.bomb_lat, sortie.bomb_lon),
                        lift,
                        0.02,
                        0.55,
                        true,
                    );
                }
                sortie.wake_timer += dt;
                if sortie.wake_timer >= 0.11 && edge_fade > 0.4 {
                    sortie.wake_timer = 0.0;
                    let tail = pos - fwd * 0.015;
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
            let a = flat_project(f64::from(sortie.from_lon), f64::from(sortie.from_lat));
            let b = flat_project(f64::from(sortie.to_lon), f64::from(sortie.to_lat));
            let pos = a.lerp(b, u);
            let ground_z = crate::terrain::flat_surface_z(cur_lat, cur_lon);
            let flight_alt = 0.95 + (u * PI).sin() * 1.45;
            let z = ground_z + flight_alt;
            let dir = (b - a).normalize_or(Vec2::X);
            let s = (map_unit_scale(map_h, 0.64) * edge_fade).max(1e-4);
            let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
            tf.translation = Vec3::new(pos.x, pos.y, z);
            tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
            tf.scale = Vec3::splat(s);

            if dt > 0.0 && *view == MapView::Map {
                // Drop air-strike bomb over the frontline (`u >= 0.46`) and over
                // the rear target / city approach (`u >= 0.72`)!
                if !sortie.dropped_front_bomb && u >= 0.46 {
                    sortie.dropped_front_bomb = true;
                    spawn_battle_tracer(
                        &mut commands,
                        &palette,
                        false,
                        m_vis,
                        (cur_lat, cur_lon),
                        (sortie.bomb_lat, sortie.bomb_lon),
                        flight_alt,
                        0.08,
                        0.62,
                        true,
                    );
                }
                if !sortie.dropped_rear_bomb && u >= 0.72 {
                    sortie.dropped_rear_bomb = true;
                    let rear_t = (
                        sortie.bomb_lat + (sortie.to_lat - sortie.bomb_lat) * 0.65,
                        sortie.bomb_lon + (sortie.to_lon - sortie.bomb_lon) * 0.65,
                    );
                    spawn_battle_tracer(
                        &mut commands,
                        &palette,
                        false,
                        m_vis,
                        (cur_lat, cur_lon),
                        rear_t,
                        flight_alt,
                        0.08,
                        0.66,
                        true,
                    );
                }
                sortie.wake_timer += dt;
                if sortie.wake_timer >= 0.10 && edge_fade > 0.4 {
                    sortie.wake_timer = 0.0;
                    let tail = pos - dir * (s * 0.52);
                    commands.spawn((
                        Name::new("MapFighterContrail"),
                        MapSurface,
                        m_vis,
                        Mesh3d(palette.contact_shadow_quad.clone()),
                        MeshMaterial3d(palette.contrail_mat.clone()),
                        Transform::from_xyz(tail.x, tail.y, z - 0.02)
                            .with_rotation(y_up_to_z_up)
                            .with_scale(Vec3::splat(s * 0.18)),
                        TrailParticle {
                            elapsed: 0.0,
                            duration: 1.25,
                            start_scale: s * 0.16,
                            peak_scale: s * 0.52,
                        },
                        Pickable::IGNORE,
                    ));
                }
            }
        }
    }

    // 3. Tactical VFX projectiles (Cyber Arcs, Drone Raids, Naval Escorts)
    for (entity, mut proj, mut tf) in &mut projectiles {
        proj.elapsed += time.delta_secs();
        if proj.elapsed < proj.delay {
            continue;
        }
        let active_t = proj.elapsed - proj.delay;
        let u = (active_t / proj.duration).clamp(0.0, 1.0);
        let peak_lift = match proj.kind {
            TacticalProjectileKind::CyberPulse => 7.5,
            TacticalProjectileKind::StrikeDrone => 5.0,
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
            let z = 0.05 + (u * PI).sin() * peak_lift;
            let dir = (b - a).normalize_or(Vec2::X);
            let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
            tf.translation = Vec3::new(pos.x, pos.y, z);
            tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
        }

        if u >= 1.0 {
            if !proj.spawned_impact {
                proj.spawned_impact = true;
                let mat = match proj.kind {
                    TacticalProjectileKind::CyberPulse => palette.neon_cyan.clone(),
                    TacticalProjectileKind::StrikeDrone => palette.neon_amber.clone(),
                    TacticalProjectileKind::EscortWave => palette.neon_cyan.clone(),
                };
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
                        map_ground_transform(proj.to_lat, proj.to_lon, 0.04, 0.8, 0.0),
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

/// Spawns a live glowing tank tracer shell or air-dropped tactical bomb.
#[allow(clippy::too_many_arguments)]
fn spawn_battle_tracer(
    commands: &mut Commands,
    palette: &World3dPalette,
    on_globe: bool,
    vis: Visibility,
    from: (f32, f32),
    to: (f32, f32),
    start_alt: f32,
    arc_height: f32,
    duration: f32,
    is_bomb: bool,
) {
    let mut e = commands.spawn((
        Name::new(if is_bomb {
            "AirStrikeBomb"
        } else {
            "TankTracerShell"
        }),
        vis,
        Mesh3d(palette.unit_sphere.clone()),
        MeshMaterial3d(if is_bomb {
            palette.explosion_fire.clone()
        } else {
            palette.tracer_shell.clone()
        }),
        Transform::from_scale(Vec3::splat(if on_globe { 0.008 } else { 0.11 })),
        BattleShellTracer {
            from_lat: from.0,
            from_lon: from.1,
            to_lat: to.0,
            to_lon: to.1,
            start_alt,
            arc_height,
            elapsed: 0.0,
            duration,
            is_bomb,
            on_globe,
        },
        Pickable::IGNORE,
    ));
    if on_globe {
        e.insert(GlobeSurface);
    } else {
        e.insert(MapSurface);
    }
}

/// Spawns a fiery HDR explosion burst + rising dark battle smoke puffs at impact!
#[allow(clippy::too_many_arguments)]
fn spawn_battle_explosion(
    commands: &mut Commands,
    palette: &World3dPalette,
    on_globe: bool,
    vis: Visibility,
    lat: f32,
    lon: f32,
    map_h: f32,
    is_bomb: bool,
) {
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    if on_globe {
        let base_s = if is_bomb { 0.036 } else { 0.022 };
        commands.spawn((
            Name::new("GlobeBattleExplosion"),
            GlobeSurface,
            vis,
            Mesh3d(palette.unit_sphere.clone()),
            MeshMaterial3d(palette.explosion_fire.clone()),
            globe_surface_transform(lat, lon, 0.022, base_s * 0.4, 0.0),
            BattleExplosion {
                elapsed: 0.0,
                duration: if is_bomb { 0.55 } else { 0.36 },
                start_scale: base_s * 0.35,
                peak_scale: base_s,
            },
            Pickable::IGNORE,
        ));
    } else {
        let scale_ref = map_unit_scale(map_h, if is_bomb { 1.45 } else { 0.88 });
        let p = flat_project(f64::from(lon), f64::from(lat));
        let gz = crate::terrain::flat_surface_z(lat, lon);
        // Outer orange-amber fireball (bloom-lit!)
        commands.spawn((
            Name::new("MapBattleExplosionFire"),
            MapSurface,
            vis,
            Mesh3d(palette.unit_sphere.clone()),
            MeshMaterial3d(palette.explosion_fire.clone()),
            Transform::from_xyz(p.x, p.y, gz + 0.14).with_scale(Vec3::splat(scale_ref * 0.38)),
            BattleExplosion {
                elapsed: 0.0,
                duration: if is_bomb { 0.92 } else { 0.60 },
                start_scale: scale_ref * 0.38,
                peak_scale: scale_ref,
            },
            Pickable::IGNORE,
        ));
        // Bright white-gold core flash
        commands.spawn((
            Name::new("MapBattleExplosionCore"),
            MapSurface,
            vis,
            Mesh3d(palette.unit_sphere.clone()),
            MeshMaterial3d(palette.explosion_core.clone()),
            Transform::from_xyz(p.x, p.y, gz + 0.18).with_scale(Vec3::splat(scale_ref * 0.28)),
            BattleExplosion {
                elapsed: 0.0,
                duration: if is_bomb { 0.48 } else { 0.32 },
                start_scale: scale_ref * 0.30,
                peak_scale: scale_ref * 0.66,
            },
            Pickable::IGNORE,
        ));
        // Volumetric 3D rising dark battle smoke plumes drifting upward above the blast!
        let puff_count = if is_bomb { 3 } else { 2 };
        for i in 0..puff_count {
            let off_x = ((i as f32) - 0.8) * scale_ref * 0.26;
            let off_y = ((i as f32) * 0.7 - 0.4) * scale_ref * 0.20;
            commands.spawn((
                Name::new("MapBattleSmoke"),
                MapSurface,
                vis,
                Mesh3d(palette.unit_sphere.clone()),
                MeshMaterial3d(palette.battle_smoke.clone()),
                Transform::from_xyz(p.x + off_x, p.y + off_y, gz + 0.18 + (i as f32) * 0.08)
                    .with_rotation(y_up_to_z_up)
                    .with_scale(Vec3::splat(scale_ref * 0.42)),
                BattleSmokePuff {
                    elapsed: 0.0,
                    duration: if is_bomb { 3.1 } else { 2.3 } + (i as f32) * 0.35,
                    start_scale: scale_ref * 0.42,
                    peak_scale: scale_ref * if is_bomb { 1.42 } else { 1.05 },
                    rise_speed: 0.38 + (i as f32) * 0.09,
                    drift: Vec2::new(0.10 + (i as f32) * 0.03, 0.05 - (i as f32) * 0.02),
                    on_globe: false,
                },
                Pickable::IGNORE,
            ));
        }
    }
}

/// Animates live tank-vs-tank shellfire, air-strike bomb arcs, fiery HDR
/// explosions, and rising battle smoke plumes on EVERY active war front!
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(crate) fn animate_battle_combat(
    mut commands: Commands,
    time: Res<Time>,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<&MapCamera>,
    mut tanks: Query<&mut BattleTankUnit>,
    mut tracers: Query<
        (Entity, &mut BattleShellTracer, &mut Transform),
        (Without<BattleExplosion>, Without<BattleSmokePuff>),
    >,
    mut explosions: Query<
        (Entity, &mut BattleExplosion, &mut Transform),
        (Without<BattleShellTracer>, Without<BattleSmokePuff>),
    >,
    mut smokes: Query<
        (Entity, &mut BattleSmokePuff, &mut Transform),
        (Without<BattleShellTracer>, Without<BattleExplosion>),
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
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);

    // 1. Tanks periodically fire glowing tracer rounds + brief muzzle flash!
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
                let vis = if tank.on_globe { g_vis } else { m_vis };
                // Brief bright muzzle flash right at the firing tank
                if !tank.on_globe {
                    let p = flat_project(f64::from(tank.lon), f64::from(tank.lat));
                    let gz = crate::terrain::flat_surface_z(tank.lat, tank.lon);
                    let flash_s = map_unit_scale(map_h, 0.46);
                    commands.spawn((
                        Name::new("TankMuzzleFlash"),
                        MapSurface,
                        m_vis,
                        Mesh3d(palette.unit_sphere.clone()),
                        MeshMaterial3d(palette.explosion_core.clone()),
                        Transform::from_xyz(p.x, p.y, gz + 0.18).with_scale(Vec3::splat(flash_s)),
                        BattleExplosion {
                            elapsed: 0.0,
                            duration: 0.20,
                            start_scale: flash_s * 0.72,
                            peak_scale: flash_s * 1.35,
                        },
                        Pickable::IGNORE,
                    ));
                }
                // Slightly vary impact offset around opposing tank platoon for organic fire
                let jitter = ((tank.fire_period * 17.3).sin()) * 0.16;
                spawn_battle_tracer(
                    &mut commands,
                    &palette,
                    tank.on_globe,
                    vis,
                    (tank.lat, tank.lon),
                    (tank.target_lat + jitter, tank.target_lon - jitter),
                    if tank.on_globe { 0.020 } else { 0.18 },
                    if tank.on_globe { 0.016 } else { 0.40 },
                    0.52,
                    false,
                );
            }
        }
    }

    // 2. Move glowing tank tracers & falling air-strike bombs to impact!
    for (entity, mut tr, mut tf) in &mut tracers {
        if *phase != PlayPhase::Running {
            commands.entity(entity).despawn();
            continue;
        }
        tr.elapsed += time.delta_secs();
        let u = (tr.elapsed / tr.duration).clamp(0.0, 1.0);
        if tr.on_globe {
            let a = lat_lon_to_vec3(tr.from_lat, tr.from_lon, 1.0).normalize_or(Vec3::Y);
            let b = lat_lon_to_vec3(tr.to_lat, tr.to_lon, 1.0).normalize_or(Vec3::X);
            let dir = a.lerp(b, u).normalize_or(Vec3::Y);
            let lift = if tr.is_bomb {
                tr.start_alt * (1.0 - u * u) + 0.018
            } else {
                0.020 + (u * PI).sin() * tr.arc_height
            };
            tf.translation = dir * (GLOBE_RADIUS + lift);
            tf.scale = Vec3::splat(if tr.is_bomb { 0.010 } else { 0.007 });
        } else {
            let a = flat_project(f64::from(tr.from_lon), f64::from(tr.from_lat));
            let b = flat_project(f64::from(tr.to_lon), f64::from(tr.to_lat));
            let pos = a.lerp(b, u);
            let cur_lat = tr.from_lat + (tr.to_lat - tr.from_lat) * u;
            let cur_lon = tr.from_lon + (tr.to_lon - tr.from_lon) * u;
            let gz = crate::terrain::flat_surface_z(cur_lat, cur_lon);
            let z = if tr.is_bomb {
                gz + tr.start_alt * (1.0 - u * u) + 0.05
            } else {
                gz + tr.start_alt * (1.0 - u) + (u * PI).sin() * tr.arc_height + 0.06
            };
            let dir = (b - a).normalize_or(Vec2::X);
            let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
            let bolt = map_unit_scale(map_h, if tr.is_bomb { 0.34 } else { 0.24 });
            tf.translation = Vec3::new(pos.x, pos.y, z);
            tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
            // Vivid elongated glowing tracer streak along flight vector!
            tf.scale = Vec3::new(
                bolt * 0.65,
                bolt * 0.65,
                bolt * if tr.is_bomb { 2.2 } else { 3.8 },
            );
        }

        if u >= 1.0 {
            let vis = if tr.on_globe { g_vis } else { m_vis };
            spawn_battle_explosion(
                &mut commands,
                &palette,
                tr.on_globe,
                vis,
                tr.to_lat,
                tr.to_lon,
                map_h,
                tr.is_bomb,
            );
            commands.entity(entity).despawn();
        }
    }

    // 3. Expand & collapse fiery explosion flashes
    for (entity, mut ex, mut tf) in &mut explosions {
        if *phase != PlayPhase::Running {
            commands.entity(entity).despawn();
            continue;
        }
        ex.elapsed += time.delta_secs();
        let u = (ex.elapsed / ex.duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let s = if u < 0.30 {
            let k = u / 0.30;
            ex.start_scale + (ex.peak_scale - ex.start_scale) * k
        } else {
            let k = (u - 0.30) / 0.70;
            ex.peak_scale * (1.0 - k * k)
        };
        tf.scale = Vec3::splat(s.max(1e-4));
    }

    // 4. Rise, drift & dissolve dark battle smoke plumes
    for (entity, mut sm, mut tf) in &mut smokes {
        if *phase != PlayPhase::Running {
            commands.entity(entity).despawn();
            continue;
        }
        let step_dt = time.delta_secs();
        sm.elapsed += step_dt;
        let u = (sm.elapsed / sm.duration).clamp(0.0, 1.0);
        if u >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        if !sm.on_globe {
            tf.translation.x += sm.drift.x * step_dt;
            tf.translation.y += sm.drift.y * step_dt;
            tf.translation.z += sm.rise_speed * step_dt;
        }
        let s = if u < 0.35 {
            let k = u / 0.35;
            sm.start_scale + (sm.peak_scale - sm.start_scale) * k
        } else {
            let k = (u - 0.35) / 0.65;
            sm.peak_scale * (1.0 - k * k)
        };
        tf.scale = Vec3::splat(s.max(1e-4));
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
        // Smooth swell from start_scale -> peak_scale, then graceful dissolve to 0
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
