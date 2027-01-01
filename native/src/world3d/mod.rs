//! Physical 3D world entities, embedded CC0 `.glb` + user Blender `.glb`
//! drop-in asset pipeline, sculpted bespoke hero meshes, live 2.5D flat-map
//! traffic, naval chokepoint task forces, war front miniatures, and tactical VFX.

mod fit;
pub(crate) mod front;
pub mod infra;
pub mod military;
pub mod models;
pub mod particles;
pub mod sculpt;
mod settlements;
pub mod textures;
pub mod weather;

use std::f32::consts::FRAC_PI_2;
use std::hash::{DefaultHasher, Hash, Hasher};

use bevy::prelude::*;

use crate::countries::lat_lon_to_vec3;
use crate::game::{despawn_all, reset_resource, GameSet, PlayPhase};
use crate::globe::{sync_player_plants, PlayerPlants, GLOBE_RADIUS};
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
        With<front::WarOccupationEntity>,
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
            .init_resource::<front::WarFronts>()
            .init_resource::<particles::ParticlePools>()
            .init_resource::<PlayerPlants>()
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
                        sync_player_plants,
                        infra::sync_map_infrastructure.after(sync_player_plants),
                        infra::sync_city_skylines,
                        infra::sync_map_traffic,
                        infra::sync_global_ocean_ships,
                        weather::sync_cold_weather_clouds,
                        military::sync_chokepoint_fleets,
                        front::sync_war_occupation_overlays.before(military::sync_war_front_units),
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
                        military::scale_globe_tanks,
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
                    reset_resource::<front::WarFronts>,
                    reset_resource::<particles::ParticlePools>,
                    reset_resource::<weather::WeatherCloudSync>,
                ),
            );
    }
}

/// Compact change key of the data behind some entities, checked every frame
/// without allocating.
pub(crate) fn fingerprint(data: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    data.hash(&mut hasher);
    hasher.finish()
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

/// Size on the map of every kind of model, in degrees before the zoom factor of
/// [`map_unit_scale`]. The game decides it: each file is measured and brought to
/// 1 unit when it loads (`fit.rs`), so a new model or texture never changes it.
/// Sizes are lengths on the ground, heights for soldiers and pylons. Change a
/// size here and nowhere else.
pub(crate) mod map_size {
    // Sites, from the largest.
    pub const CAPITAL: f32 = 1.48;
    pub const CITY: f32 = 1.16;
    pub const PLANT: f32 = 1.0;
    pub const AIRPORT: f32 = 0.9;
    pub const NEW_CITY: f32 = 0.84;
    pub const TOWN: f32 = 0.68;
    pub const VILLAGE: f32 = 0.56;

    // Civil traffic: one size for the ships, one for the planes.
    pub const CIVIL_SHIP: f32 = 0.96;
    pub const FISHING_BOAT: f32 = 0.52;
    pub const AIRLINER: f32 = 0.6;

    // Military units, the same for friend and foe.
    pub const CARRIER: f32 = 2.1;
    pub const WARSHIP: f32 = 1.35;
    pub const FIGHTER: f32 = 1.47;
    pub const DRONE: f32 = 1.8;
    pub const MISSILE: f32 = 0.72;
    pub const TANK: f32 = 1.08;
    pub const SOLDIER: f32 = 0.345;

    // Tied to the coast, to a river or to cables: no zoom factor.
    pub const PORT: f32 = 0.55;
    pub const PYLON: f32 = 0.11;
    pub const BRIDGE: f32 = 0.17;
}

/// Scale of the kinds that would be specks from afar: gone above `above`.
pub(crate) fn near_scale(map_height: f32, base: f32, above: f32) -> f32 {
    if map_height > above {
        1e-4
    } else {
        map_unit_scale(map_height, base)
    }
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

/// Map size in degrees turned into globe units: at the same zoom a model covers
/// the same ground on both views (#182, #246).
pub(crate) fn globe_unit_scale(visible_height: f32, base: f32) -> f32 {
    map_unit_scale(visible_height, base).to_radians() * GLOBE_RADIUS
}

/// [`globe_unit_scale`] at the distance of the camera.
pub(crate) fn globe_scale<F: bevy::ecs::query::QueryFilter>(
    camera: &Query<&Transform, F>,
    base: f32,
) -> f32 {
    let height = camera.iter().next().map_or(56.0, |t| {
        crate::camera::globe_visible_height(t.translation.length())
    });
    globe_unit_scale(height, base)
}

/// True when the globe hides a point from a camera at `eye`: both look over the
/// horizon from their own height.
pub(crate) fn behind_globe(point: Vec3, eye: Vec3) -> bool {
    let reach = |at: Vec3| (GLOBE_RADIUS / at.length().max(GLOBE_RADIUS)).acos();
    point.angle_between(eye) > reach(point) + reach(eye)
}

pub(crate) use infra::globe_view_visible;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_globe_hides_only_what_is_over_the_horizon() {
        let eye = Vec3::Z * 5.0;
        let at = |degrees: f32, radius: f32| {
            Quat::from_rotation_y(degrees.to_radians()) * Vec3::Z * radius
        };
        // The horizon on the ground is at acos(2 / 5), 66.4 degrees.
        assert!(!behind_globe(at(65.0, GLOBE_RADIUS), eye));
        assert!(behind_globe(at(68.0, GLOBE_RADIUS), eye));
        // A plane is seen a little further, never from the other side.
        assert!(!behind_globe(at(80.0, GLOBE_RADIUS + 0.1), eye));
        assert!(behind_globe(at(90.0, GLOBE_RADIUS + 0.1), eye));
        assert!(behind_globe(at(180.0, GLOBE_RADIUS + 0.1), eye));
    }
    use crate::countries::Nation;
    use crate::game::MapView;
    use crate::nexus::{NexusState, TacticalVfxEvent};

    /// The game world without window and renderer: real plugins and nations.
    fn headless_game() -> App {
        let shapes = crate::countries::load_countries().expect("countries");
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::state::app::StatesPlugin,
            crate::game::GameStatePlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<StandardMaterial>()
        .init_asset::<WorldAsset>()
        .init_asset::<crate::vfx_smoke::VolumetricSmokeMaterial>()
        .init_resource::<crate::economy::PlayerNation>()
        .init_resource::<crate::game::GameClock>()
        .init_resource::<crate::game::ClockSpeed>()
        .init_resource::<crate::game::GlobePresentation>()
        .init_resource::<crate::war::ActiveWars>()
        .init_resource::<NexusState>()
        .insert_resource(crate::map::build_map_land_borders_for_test(&shapes))
        .insert_resource(crate::countries::CountryLandIndex::from_shapes(&shapes))
        .insert_resource(crate::map::MapTerrainPbrAssets {
            land_relief_tex: Handle::default(),
            land_normal_tex: Handle::default(),
            land_orm_tex: Handle::default(),
            inland: std::sync::Arc::new(crate::terrain::InlandMask::from_land_mask(
                &[true; 64 * 32],
                64,
                32,
            )),
            country_polygons: shapes
                .into_iter()
                .map(|shape| (shape.iso_num, shape.polygons))
                .collect(),
        })
        .add_plugins((
            crate::ships::ShipsPlugin,
            crate::planes::PlanesPlugin,
            crate::routes::RoutesPlugin,
            World3dPlugin,
        ))
        .add_systems(PreStartup, crate::vfx_smoke::init_volumetric_vfx_assets);
        for economy in crate::economy::opening_snapshot("380", true).nations {
            app.world_mut().spawn((
                Nation {
                    iso_num: economy.iso_num.clone(),
                    name: economy.name.clone(),
                },
                economy,
            ));
        }
        app.update();
        app
    }

    fn enter(app: &mut App, phase: PlayPhase) {
        app.world_mut()
            .resource_mut::<NextState<PlayPhase>>()
            .set_if_different(phase);
        app.update();
    }

    fn count<F: bevy::ecs::query::QueryFilter>(app: &mut App) -> usize {
        app.world_mut()
            .query_filtered::<Entity, F>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn menu_game_menu_game_leaves_no_entity_behind() {
        let mut app = headless_game();
        let menu = count::<With<Transform>>(&mut app);
        let mut games = Vec::new();
        for view in [MapView::Map, MapView::Globe, MapView::Map] {
            app.world_mut()
                .resource_mut::<NextState<MapView>>()
                .set_if_different(view);
            enter(&mut app, PlayPhase::Running);
            // The front is measured in the background and painted band by band.
            for _ in 0..2000 {
                if app.world().resource::<front::WarFronts>().settled(view) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
                app.update();
            }
            games.push([
                count::<With<crate::ships::TradeShip>>(&mut app),
                count::<With<crate::planes::TradePlane>>(&mut app),
                count::<With<crate::routes::RouteVisual>>(&mut app),
                count::<With<infra::MapInfraRoot>>(&mut app),
                count::<With<infra::FlatTradeShip>>(&mut app),
                count::<With<infra::WorldOceanShip>>(&mut app),
                count::<With<weather::ColdWeatherCloud>>(&mut app),
                count::<With<military::ChokepointFleet>>(&mut app),
                count::<With<front::WarOccupationEntity>>(&mut app),
                count::<With<military::WarFrontEntity>>(&mut app),
            ]);
            // Leave in the middle of the action, with effects still in flight.
            app.world_mut().resource_mut::<NexusState>().pending_vfx =
                vec![TacticalVfxEvent::DroneRaid {
                    from_lat: 41.9,
                    from_lon: 12.5,
                    to_lat: 48.8,
                    to_lon: 2.3,
                }];
            for _ in 0..5 {
                std::thread::sleep(std::time::Duration::from_millis(20));
                app.update();
            }
            assert!(count::<With<military::TacticalArcProjectile>>(&mut app) > 0);
            enter(&mut app, PlayPhase::Menu);
            assert_eq!(count::<With<Transform>>(&mut app), menu);
        }
        assert!(games[0].iter().all(|spawned| *spawned > 0), "{games:?}");
        assert!(games.iter().all(|game| *game == games[0]), "{games:?}");
    }
}
