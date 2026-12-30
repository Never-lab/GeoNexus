//! Physical 3D world entities, embedded CC0 `.glb` + user Blender `.glb`
//! drop-in asset pipeline, sculpted bespoke hero meshes, live 2.5D flat-map
//! traffic, naval chokepoint task forces, war front miniatures, and tactical VFX.

pub mod infra;
pub mod military;
pub mod models;
pub mod sculpt;
pub mod textures;
pub mod weather;

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::countries::lat_lon_to_vec3;
use crate::game::{despawn_all, reset_resource, GameSet, PlayPhase};
use crate::globe::GLOBE_RADIUS;
use crate::map::flat_project;

/// Every 3D entity that belongs to the running game and goes away with it.
type GameEntity = Or<(
    Or<(
        With<infra::MapInfraRoot>,
        With<infra::GlobeInfraRoot>,
        With<infra::CitySkylineRoot>,
        With<infra::FlatTradeShip>,
        With<infra::FlatTradePlane>,
        With<infra::MapTradeRibbon>,
        With<infra::WorldOceanShip>,
        With<weather::ColdWeatherCloud>,
    )>,
    Or<(
        With<military::WarOccupationEntity>,
        With<military::ChokepointFleet>,
        With<military::WarFrontEntity>,
        With<military::TacticalArcProjectile>,
        With<military::ExpandingShockwave>,
        With<military::BattleShellTracer>,
        With<military::BattleMissile>,
        With<military::VolumetricBattleParticle>,
        With<military::TrailParticle>,
    )>,
)>;

pub struct World3dPlugin;

impl Plugin for World3dPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<models::BlenderModelOverrides>()
            .init_resource::<infra::MapInfraSync>()
            .init_resource::<infra::MapTrafficSync>()
            .init_resource::<infra::GlobalOceanSync>()
            .init_resource::<infra::CitySkylineSync>()
            .init_resource::<military::Military3dSync>()
            .init_resource::<military::WarFrontlineCache>()
            .init_resource::<weather::WeatherCloudSync>()
            .add_systems(
                Startup,
                (
                    models::init_world3d_palette,
                    models::scan_blender_glb_overrides,
                ),
            )
            .add_systems(
                Update,
                (
                    (
                        infra::sync_map_infrastructure,
                        infra::sync_city_skylines,
                        infra::sync_map_traffic,
                        infra::sync_global_ocean_ships,
                        weather::sync_cold_weather_clouds,
                        military::sync_chokepoint_fleets,
                        military::sync_war_occupation_overlays
                            .before(military::sync_war_front_units),
                        military::sync_war_front_units,
                        military::drain_tactical_vfx,
                    )
                        .in_set(GameSet::SyncWorld),
                    (
                        infra::animate_map_traffic,
                        infra::animate_global_ocean_ships,
                        infra::animate_world3d_parts,
                        weather::animate_cold_weather_clouds,
                        military::animate_military_and_vfx,
                        military::animate_battle_combat,
                        military::animate_trail_particles,
                    )
                        .in_set(GameSet::Animate),
                )
                    .run_if(in_state(PlayPhase::Running)),
            )
            .add_systems(
                OnExit(PlayPhase::Running),
                (
                    despawn_all::<GameEntity>,
                    reset_resource::<infra::MapInfraSync>,
                    reset_resource::<infra::MapTrafficSync>,
                    reset_resource::<infra::GlobalOceanSync>,
                    reset_resource::<infra::CitySkylineSync>,
                    reset_resource::<military::Military3dSync>,
                    reset_resource::<military::WarFrontlineCache>,
                    reset_resource::<weather::WeatherCloudSync>,
                ),
            );
    }
}

/// Transform that seats a Y-up 3D land miniature flush on the 2.5D raised
/// landmass + exact 3D terrain elevation (`z = flat_surface_z(lat, lon) + altitude`).
pub(crate) fn map_ground_transform(
    lat: f32,
    lon: f32,
    altitude: f32,
    scale: f32,
    heading_rad: f32,
) -> Transform {
    let p = flat_project(f64::from(lon), f64::from(lat));
    let ground_z = crate::terrain::flat_surface_z(lat, lon);
    let yaw = Quat::from_rotation_z(heading_rad);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    Transform {
        translation: Vec3::new(p.x, p.y, ground_z + altitude),
        rotation: yaw * y_up_to_z_up,
        scale: Vec3::splat(scale),
    }
}

/// Ground level of a building: half cut, half fill between the centre and the
/// highest point of its footprint. Seated on the peak it would hang downhill.
pub(crate) fn building_ground_z(x: f32, y: f32, footprint_radius: f32) -> f32 {
    let peak = crate::terrain::flat_footprint_max_z_xy(x, y, footprint_radius);
    crate::terrain::flat_surface_z_xy(x, y).midpoint(peak)
}

/// Transform that keeps an upright 3D building (power plant, AI data center,
/// city skyline) level on sloped ground, on the earthwork that
/// `spawn_mountain_plinth` puts under it.
pub(crate) fn map_building_transform(
    lat: f32,
    lon: f32,
    footprint_radius: f32,
    altitude: f32,
    scale: f32,
    heading_rad: f32,
) -> Transform {
    let p = flat_project(f64::from(lon), f64::from(lat));
    let ground_z = building_ground_z(p.x, p.y, footprint_radius);
    let yaw = Quat::from_rotation_z(heading_rad);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    Transform {
        translation: Vec3::new(p.x, p.y, ground_z + altitude),
        rotation: yaw * y_up_to_z_up,
        scale: Vec3::splat(scale),
    }
}

/// Transform that seats an armored tank flush ON TOP of mountain slopes:
/// aligns local up with the real 3D alpine terrain normal (clamped smoothly to
/// realistic climbing grades) and guarantees tracks ride strictly above the
/// mountain surface without ever clipping into ridges or peaks!
pub(crate) fn map_tank_transform(
    lat: f32,
    lon: f32,
    footprint_radius: f32,
    scale: f32,
    heading_rad: f32,
) -> Transform {
    let p = flat_project(f64::from(lon), f64::from(lat));
    let center_z = crate::terrain::flat_surface_z_xy(p.x, p.y);
    let foot_peak_z = crate::terrain::flat_footprint_max_z_xy(p.x, p.y, footprint_radius * 0.72);
    let ground_z = center_z.max(foot_peak_z - 0.02) + 0.045;
    let raw_n = crate::terrain::flat_surface_normal_xy(p.x, p.y);
    // Smoothly clamp extreme sheer cliff angles (~28° max pitch/roll) so tanks
    // hug mountain slopes authentically while remaining crisp and readable.
    let slope_n =
        Vec3::new(raw_n.x * 0.55, raw_n.y * 0.55, raw_n.z.max(0.72)).normalize_or(Vec3::Z);
    let align_slope = Quat::from_rotation_arc(Vec3::Z, slope_n);
    let yaw = Quat::from_rotation_z(heading_rad);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    Transform {
        translation: Vec3::new(p.x, p.y, ground_z),
        rotation: align_slope * yaw * y_up_to_z_up,
        scale: Vec3::splat(scale),
    }
}

/// Transform that seats a Y-up 3D maritime vessel flush on the lowered 2.5D
/// ocean water surface (`z = sea_z + altitude`).
pub(crate) fn map_sea_transform(
    lat: f32,
    lon: f32,
    sea_z: f32,
    altitude: f32,
    scale: f32,
    heading_rad: f32,
) -> Transform {
    let p = flat_project(f64::from(lon), f64::from(lat));
    let yaw = Quat::from_rotation_z(heading_rad);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    Transform {
        translation: Vec3::new(p.x, p.y, sea_z + altitude),
        rotation: yaw * y_up_to_z_up,
        scale: Vec3::splat(scale),
    }
}

/// Transform that seats a Y-up 3D miniature flush on the 3D globe shell at
/// `GLOBE_RADIUS + altitude`, with local `+Y` aligned to the outward surface
/// normal and optional heading tangent rotation.
pub(crate) fn globe_surface_transform(
    lat: f32,
    lon: f32,
    altitude: f32,
    scale: f32,
    heading_rad: f32,
) -> Transform {
    let dir = lat_lon_to_vec3(lat, lon, 1.0).normalize_or(Vec3::Y);
    let align_up = Quat::from_rotation_arc(Vec3::Y, dir);
    let spin = Quat::from_rotation_y(heading_rad);
    Transform {
        translation: dir * (GLOBE_RADIUS + altitude),
        rotation: align_up * spin,
        scale: Vec3::splat(scale),
    }
}

/// Standard size of every miniature on the 2.5D map, before the zoom factor of
/// [`map_unit_scale`]. All models are about 1 unit long, so these numbers
/// compare directly: change a size here and nowhere else.
pub(crate) mod map_size {
    pub const PLANT: f32 = 1.2;
    pub const CAPITAL: f32 = 1.45;
    pub const CITY: f32 = 1.0;
    pub const CARRIER: f32 = 1.0;
    pub const WARSHIP: f32 = 0.90;
    pub const TANKER: f32 = 1.04;
    pub const CRUISE_SHIP: f32 = 1.02;
    pub const CARGO_SHIP: f32 = 0.90;
    pub const TRADE_SHIP: f32 = 0.86;
    pub const YACHT: f32 = 0.70;
    pub const FIGHTER: f32 = 0.98;
    pub const DRONE: f32 = 1.2;
    pub const AIRLINER: f32 = 0.66;
    pub const TANK: f32 = 0.50;
    pub const SOLDIER: f32 = 0.30;
}

/// Refined War Room miniature scale on the 2.5D flat map:
/// keeps buildings, turbines, tanks, and fleets crisp and well-proportioned
/// across every zoom level (never oversized or dominating whole countries).
pub(crate) fn map_unit_scale(map_height: f32, base: f32) -> f32 {
    let factor = if !map_height.is_finite() {
        0.55
    } else if map_height <= 18.0 {
        (0.28 + (map_height - 4.2).max(0.0) * 0.015).clamp(0.28, 0.50)
    } else if map_height <= 56.0 {
        (0.50 + (map_height - 18.0) * 0.0085).clamp(0.50, 0.82)
    } else {
        (0.82 + (map_height - 56.0) * 0.0045).clamp(0.82, 1.15)
    };
    base * factor
}
