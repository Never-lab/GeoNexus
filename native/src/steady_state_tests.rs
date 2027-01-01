//! Per-frame cost of the systems that keep map and globe entities in step with
//! the simulation (#151, #152, #153): with nothing changed they must not
//! allocate, and a change in their source data must still rebuild the entities.

use std::alloc::{GlobalAlloc, Layout, System as SystemAllocator};
use std::cell::Cell;
use std::sync::Arc;
use std::time::Duration;

use bevy::prelude::*;

use crate::countries::{load_countries, CountryLandIndex, Nation};
use crate::economy::{economy_for, world_isos, HubKind, IsoCode, NationEconomy, PlayerNation};
use crate::game::{GlobePresentation, MapView, PlayPhase};
use crate::nexus::{ChokepointStatus, NexusState};
use crate::terrain::InlandMask;
use crate::war::ActiveWars;
use crate::world3d::{front, infra, military, models, particles};
use crate::{globe, planes, routes, ships};

thread_local! {
    static ALLOCATIONS: Cell<u64> = const { Cell::new(0) };
}

/// Counts the allocations of the current thread, then does the default thing.
struct CountingAllocator;

// SAFETY: every call is forwarded unchanged to the system allocator.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        unsafe { SystemAllocator.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { SystemAllocator.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        unsafe { SystemAllocator.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

const PLAYER: &str = "643";

/// What changes, and how.
type Change = (&'static str, fn(&mut World));

fn game_world(view: MapView) -> World {
    let mut world = World::new();
    world.init_resource::<Assets<Mesh>>();
    world.init_resource::<Assets<StandardMaterial>>();
    world.init_resource::<Assets<Image>>();
    world.insert_resource(State::new(PlayPhase::Running));
    world.insert_resource(State::new(view));
    world.insert_resource(PlayerNation(IsoCode::known(PLAYER).expect("player")));
    let shapes = load_countries().expect("countries");
    let provinces = crate::map::load_provinces().expect("provinces");
    world.insert_resource(CountryLandIndex::from_shapes(&shapes));
    world.insert_resource(crate::map::MapTerrainPbrAssets {
        land_relief_tex: Handle::default(),
        land_normal_tex: Handle::default(),
        land_orm_tex: Handle::default(),
        inland: Arc::new(InlandMask::from_land_mask(&[true; 64 * 32], 64, 32)),
        country_polygons: shapes
            .into_iter()
            .map(|shape| (shape.iso_num, shape.polygons))
            .collect(),
    });
    world.insert_resource(crate::cities::WorldCities::build(&provinces));
    world.init_resource::<GlobePresentation>();
    world.init_resource::<globe::PlantMarkerLayer>();
    world.init_resource::<globe::PlayerPlants>();
    world.init_resource::<crate::picking::HoveredPlantMarker>();
    world.init_resource::<ships::ShipRoutes>();
    world.init_resource::<planes::PlaneRoutes>();
    world.init_resource::<routes::RouteSync>();
    world.init_resource::<NexusState>();
    world.init_resource::<ActiveWars>();
    world.init_resource::<models::BlenderModelOverrides>();
    world.init_resource::<infra::MapInfraSync>();
    world.init_resource::<infra::MapTrafficSync>();
    world.init_resource::<infra::GlobalOceanSync>();
    world.init_resource::<infra::CitySkylineSync>();
    world.init_resource::<military::Military3dSync>();
    world.init_resource::<front::WarFronts>();
    world.init_resource::<particles::ParticlePools>();
    for iso in world_isos() {
        let economy = economy_for(iso).expect("economy");
        let name = iso.to_string();
        let iso_num = iso.to_string();
        world.spawn((Nation { iso_num, name }, economy));
    }
    run(&mut world, models::init_world3d_palette);
    run(&mut world, globe::setup_plant_marker_assets);
    world
}

fn run<M>(world: &mut World, system: impl IntoSystem<(), (), M>) {
    let mut system = IntoSystem::into_system(system);
    system.initialize(world);
    system.run((), world).expect("system");
}

fn edit_nation(world: &mut World, iso: &str, edit: impl Fn(&mut NationEconomy)) {
    let mut nations = world.query::<(&Nation, &mut NationEconomy)>();
    for (nation, mut economy) in nations.iter_mut(world) {
        if nation.iso_num == iso {
            edit(&mut economy);
        }
    }
}

fn open_hub(kind: HubKind, nation: &NationEconomy) -> crate::economy::Hub {
    crate::economy::Hub {
        kind,
        lat: nation.lat as f32,
        lon: nation.lon as f32,
        build_days_left: 0,
        partner_iso: nation.partner_isos().first().cloned(),
    }
}

/// Runs the system until it settles, expects no allocation, then expects a
/// rebuild after each change.
fn check<M>(view: MapView, name: &str, system: impl IntoSystem<(), (), M>, changes: &[Change]) {
    let mut world = game_world(view);
    if name != "plants" {
        run(&mut world, globe::sync_player_plants);
    }
    let mut system = IntoSystem::into_system(system);
    system.initialize(&mut world);
    let mut allocations = |world: &mut World| {
        let before = ALLOCATIONS.get();
        system.run((), world).expect("system");
        ALLOCATIONS.get() - before
    };
    // Units stand on the front line: bring that up to date first.
    let follow_front = |world: &mut World| {
        if name == "fronts" {
            settle_fronts(world);
        }
    };
    follow_front(&mut world);
    assert!(allocations(&mut world) > 0, "{name}: nothing was built");
    settle_fronts(&mut world);
    allocations(&mut world);
    assert_eq!(allocations(&mut world), 0, "{name}: allocates when idle");
    for (what, change) in changes {
        change(&mut world);
        follow_front(&mut world);
        assert!(allocations(&mut world) > 0, "{name}: ignored {what}");
        settle_fronts(&mut world);
        allocations(&mut world);
        assert_eq!(allocations(&mut world), 0, "{name}: not idle after {what}");
    }
}

/// Waits for the background work and paints until the front is complete.
fn settle_fronts(world: &mut World) {
    let view = **world.resource::<State<MapView>>();
    for _ in 0..4000 {
        run(world, front::sync_war_occupation_overlays);
        if world.resource::<front::WarFronts>().settled(view) {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the front never settled");
}

/// The hidden view costs nothing, and a step adds one band and moves the line (#207).
#[test]
fn a_front_step_adds_one_band_to_the_view_on_screen() {
    use crate::countries::{GlobeSurface, MapSurface};
    use front::WarOccupationEntity;

    fn count<F: bevy::ecs::query::QueryFilter>(world: &mut World) -> usize {
        let mut query = world.query_filtered::<(), (With<WarOccupationEntity>, F)>();
        query.iter(world).count()
    }
    let mut world = game_world(MapView::Globe);
    let advance = |world: &mut World, progress: f64| {
        for war in &mut world.resource_mut::<ActiveWars>().fronts {
            war.attacker_progress = progress;
        }
    };
    advance(&mut world, 40.0);
    settle_fronts(&mut world);
    assert_eq!(count::<With<MapSurface>>(&mut world), 0);
    assert_eq!(count::<With<GlobeSurface>>(&mut world), 20 + 1);

    let meshes = world.resource::<Assets<Mesh>>().len();
    advance(&mut world, 42.0);
    settle_fronts(&mut world);
    assert_eq!(count::<With<GlobeSurface>>(&mut world), 21 + 1);
    assert_eq!(world.resource::<Assets<Mesh>>().len(), meshes + 2);

    // Back on the map the front is the same, built only now.
    world.insert_resource(State::new(MapView::Map));
    settle_fronts(&mut world);
    assert_eq!(count::<With<MapSurface>>(&mut world), 21 + 1);
    advance(&mut world, 30.0);
    settle_fronts(&mut world);
    assert_eq!(count::<With<MapSurface>>(&mut world), 15 + 1);
}

fn blackout_abroad(world: &mut World) {
    edit_nation(world, "250", |economy| economy.energy_reserve_ratio = 0.5);
}

fn satellite(world: &mut World) {
    world.insert_resource(GlobePresentation::Geographic);
}

fn front_moves(world: &mut World) {
    for front in &mut world.resource_mut::<ActiveWars>().fronts {
        front.attacker_progress += 6.0;
    }
}

fn war_ends(world: &mut World) {
    world.resource_mut::<ActiveWars>().fronts.clear();
}

fn blockade(world: &mut World) {
    world.resource_mut::<NexusState>().chokepoints[0].status = ChokepointStatus::Blockaded;
}

fn plants_lost(world: &mut World) {
    edit_nation(world, PLAYER, |economy| {
        *economy = economy_for("380").expect("economy");
    });
    run(world, globe::sync_player_plants);
}

/// Same nation entity with the plants and partners of another country.
fn other_nation(world: &mut World) {
    edit_nation(world, PLAYER, |economy| {
        *economy = economy_for("840").expect("economy");
    });
}

#[test]
fn plant_systems_are_idle_until_the_plants_change() {
    check(
        MapView::Globe,
        "plants",
        globe::sync_player_plants,
        &[("plants", other_nation)],
    );
    let lost: &[Change] = &[("plants", plants_lost)];
    check(MapView::Globe, "markers", globe::sync_plant_markers, lost);
    check(
        MapView::Map,
        "infrastructure",
        infra::sync_map_infrastructure,
        lost,
    );
}

#[test]
fn map_systems_are_idle_until_their_data_change() {
    check(
        MapView::Map,
        "skylines",
        infra::sync_city_skylines,
        &[
            ("a town growing", |world| {
                edit_nation(world, PLAYER, |n| n.sector_boost[1] += 0.09)
            }),
            ("an airport opening", |world| {
                edit_nation(world, PLAYER, |n| {
                    n.hubs.push(open_hub(HubKind::Airport, n))
                })
            }),
            ("a blackout abroad", blackout_abroad),
        ],
    );
    check(
        MapView::Map,
        "traffic",
        infra::sync_map_traffic,
        &[
            ("a port opening", |world| {
                edit_nation(world, PLAYER, |n| n.hubs.push(open_hub(HubKind::Port, n)))
            }),
            ("partners", other_nation),
            ("presentation", satellite),
        ],
    );
    check(
        MapView::Map,
        "ocean ships",
        infra::sync_global_ocean_ships,
        &[("presentation", satellite)],
    );
}

#[test]
fn route_systems_are_idle_until_the_partners_change() {
    let partners: &[Change] = &[
        ("partners", other_nation),
        ("an airport opening", |world| {
            edit_nation(world, PLAYER, |n| {
                n.hubs.push(open_hub(HubKind::Airport, n))
            })
        }),
    ];
    check(MapView::Globe, "ships", ships::sync_trade_ships, partners);
    check(
        MapView::Globe,
        "planes",
        planes::sync_trade_planes,
        partners,
    );
    check(
        MapView::Globe,
        "routes",
        routes::sync_routes,
        &[("partners", other_nation), ("the end of a war", war_ends)],
    );
}

#[test]
fn war_systems_are_idle_until_the_war_changes() {
    check(
        MapView::Map,
        "fleets",
        military::sync_chokepoint_fleets,
        &[("a blockade", blockade)],
    );
    check(
        MapView::Map,
        "occupation",
        front::sync_war_occupation_overlays,
        &[("the front", front_moves)],
    );
    check(
        MapView::Map,
        "fronts",
        military::sync_war_front_units,
        &[("the front", front_moves)],
    );
}

#[test]
fn trails_are_reused_and_follow_the_view() {
    use military::{TrailKind, TrailParticle};

    let mut world = game_world(MapView::Map);
    world.init_resource::<Time>();
    let frame = |world: &mut World| {
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(100));
        run(
            world,
            |mut commands: Commands, palette: Res<models::World3dPalette>| {
                for kind in [TrailKind::Wake, TrailKind::Contrail] {
                    commands.queue(particles::emit_trail(
                        &palette,
                        Transform::IDENTITY,
                        TrailParticle {
                            kind,
                            view: MapView::Map,
                            elapsed: 0.0,
                            duration: 1.0,
                            start_scale: 0.1,
                            peak_scale: 1.0,
                        },
                    ));
                }
            },
        );
        run(world, military::animate_trail_particles);
        let mut trails = world.query_filtered::<(Entity, &Visibility), With<TrailParticle>>();
        let mut all: Vec<(Entity, Visibility)> = trails.iter(world).map(|(e, v)| (e, *v)).collect();
        all.sort_unstable_by_key(|(entity, _)| *entity);
        all
    };
    for _ in 0..12 {
        frame(&mut world);
    }
    let settled = frame(&mut world);
    assert!(settled.iter().any(|(_, v)| *v == Visibility::Visible));
    for _ in 0..50 {
        let now = frame(&mut world);
        assert!(now.iter().map(|t| t.0).eq(settled.iter().map(|t| t.0)));
    }
    world.insert_resource(State::new(MapView::Globe));
    let on_globe = frame(&mut world);
    assert!(on_globe.iter().all(|(_, v)| *v == Visibility::Hidden));
}

#[test]
fn live_trails_are_capped() {
    use military::{TrailKind, TrailParticle};

    let mut world = game_world(MapView::Map);
    run(
        &mut world,
        |mut commands: Commands, palette: Res<models::World3dPalette>| {
            for _ in 0..5_000 {
                commands.queue(particles::emit_trail(
                    &palette,
                    Transform::IDENTITY,
                    TrailParticle {
                        kind: TrailKind::Wake,
                        view: MapView::Map,
                        elapsed: 0.0,
                        duration: 1.0,
                        start_scale: 0.1,
                        peak_scale: 1.0,
                    },
                ));
            }
        },
    );
    let mut trails = world.query::<&TrailParticle>();
    assert_eq!(trails.iter(&world).count(), particles::MAX_TRAILS);
}

/// Worst call while Ukraine takes Russia, every ten points (#207). Run it with
/// `cargo test --release front_update_cost -- --ignored --nocapture`.
#[test]
#[ignore = "measurement, not a check"]
fn front_update_cost() {
    for view in [MapView::Map, MapView::Globe] {
        let mut world = game_world(view);
        let mut occupation = IntoSystem::into_system(front::sync_war_occupation_overlays);
        let mut units = IntoSystem::into_system(military::sync_war_front_units);
        occupation.initialize(&mut world);
        units.initialize(&mut world);
        let mut worst = [0.0f64; 2];
        for step in 0..=50u32 {
            for war in &mut world.resource_mut::<ActiveWars>().fronts {
                war.attacker_progress = -2.0 * f64::from(step);
            }
            worst = if step % 5 == 1 { [0.0; 2] } else { worst };
            // Until the background work is in and every band is painted.
            loop {
                let start = std::time::Instant::now();
                occupation.run((), &mut world).expect("occupation");
                worst[0] = worst[0].max(start.elapsed().as_secs_f64() * 1e3);
                let start = std::time::Instant::now();
                units.run((), &mut world).expect("units");
                worst[1] = worst[1].max(start.elapsed().as_secs_f64() * 1e3);
                if world.resource::<front::WarFronts>().settled(view) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            if step % 5 == 0 {
                println!(
                    "{view:?} {:>3}%: occupation {:.2} ms, units {:.2} ms",
                    step * 2,
                    worst[0],
                    worst[1]
                );
            }
        }
    }
}
