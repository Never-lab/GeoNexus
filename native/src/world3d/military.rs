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
use crate::map::flat_project;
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
    phase: f32,
    speed: f32,
    wake_timer: f32,
    on_globe: bool,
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

/// Spawns 3D Armored Tank Divisions, Fighter Combat Sorties, and Frontline
/// Clash Rings for every active war, plus physical Protest Smoke Plumes and
/// Grid-Stress Rings on the player's territory when in domestic crisis.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_war_front_units(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    palette: Res<World3dPalette>,
    builtins: Res<BuiltinGlbCatalog>,
    overrides: Res<BlenderModelOverrides>,
    wars: Res<ActiveWars>,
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
            let bucket = (f.attacker_progress * 10.0).round() as i32;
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
    let tank_base_scale = 0.34;
    let tank_map_scale = map_unit_scale(map_h, tank_base_scale);

    // 1. Active War Fronts: Compact PBR-Camo 3D Armored Tanks + Subtle Clash Ring + Stealth Fighter Sorties.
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
        let a_lat = att.lat as f32;
        let a_lon = att.lon as f32;
        let d_lat = def.lat as f32;
        let d_lon = def.lon as f32;
        let t = (0.35 + (front.attacker_progress as f32) * 0.30).clamp(0.20, 0.80);
        let mid_lat = a_lat + (d_lat - a_lat) * t;
        let mid_lon = a_lon + (d_lon - a_lon) * t;

        let a_flat = flat_project(f64::from(a_lon), f64::from(a_lat));
        let d_flat = flat_project(f64::from(d_lon), f64::from(d_lat));
        let heading = (d_flat.y - a_flat.y).atan2(d_flat.x - a_flat.x) - FRAC_PI_2;
        let att_friendly = front.attacker == p_iso;
        let def_friendly = front.defender == p_iso;

        // Offset attacker and defender armored groups tightly along the contact line.
        let dir = Vec2::new(d_lon - a_lon, d_lat - a_lat).normalize_or(Vec2::X);
        let a_pos = (mid_lat - dir.y * 0.55, mid_lon - dir.x * 0.55);
        let d_pos = (mid_lat + dir.y * 0.55, mid_lon + dir.x * 0.55);

        // Flat-map tanks (zoom-responsive via MapInfraRoot) + subtle clash beacon
        commands
            .spawn((
                Name::new(format!("WarTankAtt {}", front.attacker)),
                MapSurface,
                MapInfraRoot {
                    base_scale: tank_base_scale,
                },
                WarFrontEntity,
                m_vis,
                map_ground_transform(a_pos.0, a_pos.1, 0.018, tank_map_scale, heading),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_tank_children(parent, &palette, &builtins, &overrides, att_friendly);
            });
        commands
            .spawn((
                Name::new(format!("WarTankDef {}", front.defender)),
                MapSurface,
                MapInfraRoot {
                    base_scale: tank_base_scale,
                },
                WarFrontEntity,
                m_vis,
                map_ground_transform(d_pos.0, d_pos.1, 0.018, tank_map_scale, heading + PI),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_tank_children(parent, &palette, &builtins, &overrides, def_friendly);
            });
        commands.spawn((
            Name::new("WarFrontClashRingMap"),
            MapSurface,
            WarFrontEntity,
            m_vis,
            Mesh3d(palette.thin_torus.clone()),
            MeshMaterial3d(palette.neon_crimson.clone()),
            map_ground_transform(mid_lat, mid_lon, 0.024, tank_map_scale * 0.65, 0.0),
            PulseGlow {
                min_scale: tank_map_scale * 0.52,
                max_scale: tank_map_scale * 0.92,
                speed: 3.4,
                phase: idx as f32,
            },
            Pickable::IGNORE,
        ));

        // 3D Globe tanks
        commands
            .spawn((
                Name::new(format!("GlobeWarTankAtt {}", front.attacker)),
                GlobeSurface,
                WarFrontEntity,
                g_vis,
                globe_surface_transform(a_pos.0, a_pos.1, 0.016, 0.017, 0.0),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_tank_children(parent, &palette, &builtins, &overrides, att_friendly);
            });
        commands
            .spawn((
                Name::new(format!("GlobeWarTankDef {}", front.defender)),
                GlobeSurface,
                WarFrontEntity,
                g_vis,
                globe_surface_transform(d_pos.0, d_pos.1, 0.016, 0.017, PI),
                Pickable::IGNORE,
            ))
            .with_children(|parent| {
                spawn_tank_children(parent, &palette, &builtins, &overrides, def_friendly);
            });

        // 5th-Gen Stealth Combat Fighter Sorties flying arcs with contrails!
        for (s_i, on_globe) in [(0, false), (1, true)] {
            let mut entity = commands.spawn((
                Name::new(format!("WarSortieFighter {idx}_{s_i}")),
                if on_globe { g_vis } else { m_vis },
                WarFrontEntity,
                WarCombatSortie {
                    from_lat: a_lat,
                    from_lon: a_lon,
                    to_lat: d_lat,
                    to_lon: d_lon,
                    phase: (idx as f32 * 0.31) % 1.0,
                    speed: 0.24,
                    wake_timer: 0.0,
                    on_globe,
                },
                Transform::from_scale(Vec3::splat(if on_globe {
                    0.024
                } else {
                    map_unit_scale(map_h, 0.42)
                })),
                Pickable::IGNORE,
            ));
            if on_globe {
                entity.insert(GlobeSurface);
            } else {
                entity.insert(MapSurface);
            }
            entity.with_children(|parent| {
                spawn_fighter_children(parent, &palette, &builtins, &overrides, att_friendly);
            });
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

    // 2. Active war 5th-gen stealth combat sorties + trailing high-altitude contrails
    for (mut sortie, mut tf) in &mut sorties {
        sortie.phase = (sortie.phase + sortie.speed * dt).rem_euclid(2.0);
        let (u, rev) = if sortie.phase <= 1.0 {
            (sortie.phase, false)
        } else {
            (2.0 - sortie.phase, true)
        };
        if sortie.on_globe {
            let a = lat_lon_to_vec3(sortie.from_lat, sortie.from_lon, 1.0).normalize_or(Vec3::Y);
            let b = lat_lon_to_vec3(sortie.to_lat, sortie.to_lon, 1.0).normalize_or(Vec3::X);
            let dir = a.lerp(b, u).normalize_or(Vec3::Y);
            let next_u = if rev {
                (u - 0.02).max(0.0)
            } else {
                (u + 0.02).min(1.0)
            };
            let next_dir = a.lerp(b, next_u).normalize_or(Vec3::Y);
            let lift = 0.05 + (u * PI).sin() * 0.16;
            let pos = dir * (GLOBE_RADIUS + lift);
            let fwd = (next_dir - dir).normalize_or(Vec3::X);
            tf.translation = pos;
            tf.look_to(fwd, dir);
            tf.scale = Vec3::splat(0.024);

            if dt > 0.0 && *view == MapView::Globe {
                sortie.wake_timer += dt;
                if sortie.wake_timer >= 0.09 {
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
                            duration: 0.95,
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
            let z = 0.65 + (u * PI).sin() * 2.6;
            let mut dir = (b - a).normalize_or(Vec2::X);
            if rev {
                dir = -dir;
            }
            let s = map_unit_scale(map_h, 0.42);
            let yaw = dir.y.atan2(dir.x) - FRAC_PI_2;
            tf.translation = Vec3::new(pos.x, pos.y, z);
            tf.rotation = Quat::from_rotation_z(yaw) * y_up_to_z_up;
            tf.scale = Vec3::splat(s);

            if dt > 0.0 && *view == MapView::Map {
                sortie.wake_timer += dt;
                if sortie.wake_timer >= 0.08 {
                    sortie.wake_timer = 0.0;
                    let tail = pos - dir * (s * 0.50);
                    commands.spawn((
                        Name::new("MapFighterContrail"),
                        MapSurface,
                        m_vis,
                        Mesh3d(palette.contact_shadow_quad.clone()),
                        MeshMaterial3d(palette.contrail_mat.clone()),
                        Transform::from_xyz(tail.x, tail.y, z - 0.02)
                            .with_rotation(y_up_to_z_up)
                            .with_scale(Vec3::splat(s * 0.16)),
                        TrailParticle {
                            elapsed: 0.0,
                            duration: 1.05,
                            start_scale: s * 0.14,
                            peak_scale: s * 0.48,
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
