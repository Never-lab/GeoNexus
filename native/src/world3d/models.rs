//! Realistic PBR-textured 3D War Room models (modern camouflaged MBT tanks,
//! 5th-gen stealth fighters with tinted canopy & blooming afterburners,
//! naval steel frigates & Nimitz-class carriers with runway deck markings,
//! Panamax corrugated-steel container ships, illuminated glass skyscrapers,
//! and realistic player-only power plants) plus optional user Blender `.glb`
//! drop-in overrides (`<runtime_base_dir>/models/<slot>.glb`).

use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::path::PathBuf;

use bevy::{
    asset::{AssetPath, RenderAssetUsages},
    gltf::{GltfLoaderSettings, GltfMaterialName},
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use crate::economy::PlantKind;
use crate::save::runtime_base_dir;
use crate::vfx_smoke::{BillboardVfx, VolumetricVfxAssets};
use crate::world3d::{fit::ModelFit, sculpt, textures};

/// Asset source name registered in `main.rs` pointing at `<runtime_base_dir>/models`.
pub const BLENDER_ASSET_SOURCE: &str = "blender";

/// Logical 3D miniature slots that can be replaced 1-to-1 with a Blender `.glb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelSlot {
    Nuclear,
    Wind,
    Solar,
    Gas,
    Hydro,
    Coal,
    AiDatacenter,
    CitySkyline,
    Carrier,
    Frigate,
    Fighter,
    Tank,
    CargoShip,
    Missile,
    CruiseShip,
    Tanker,
    Soldier,
    Airliner,
    Drone,
    Construction,
    Port,
    Globe,
    TankEnemy,
    FighterEnemy,
    SoldierEnemy,
    Village,
    Town,
    Airport,
    Bridge,
    Pylon,
    FishingBoat,
}

impl ModelSlot {
    pub const ALL: [Self; 31] = [
        Self::Nuclear,
        Self::Wind,
        Self::Solar,
        Self::Gas,
        Self::Hydro,
        Self::Coal,
        Self::AiDatacenter,
        Self::CitySkyline,
        Self::Carrier,
        Self::Frigate,
        Self::Fighter,
        Self::Tank,
        Self::CargoShip,
        Self::Missile,
        Self::CruiseShip,
        Self::Tanker,
        Self::Soldier,
        Self::Airliner,
        Self::Drone,
        Self::Construction,
        Self::Port,
        Self::Globe,
        Self::TankEnemy,
        Self::FighterEnemy,
        Self::SoldierEnemy,
        Self::Village,
        Self::Town,
        Self::Airport,
        Self::Bridge,
        Self::Pylon,
        Self::FishingBoat,
    ];

    /// Filename inside `models/` (without path prefix), e.g. `nuclear.glb`.
    pub fn filename(self) -> &'static str {
        match self {
            Self::Nuclear => "nuclear.glb",
            Self::Wind => "wind.glb",
            Self::Solar => "solar.glb",
            Self::Gas => "gas.glb",
            Self::Hydro => "hydro.glb",
            Self::Coal => "coal.glb",
            Self::AiDatacenter => "ai_datacenter.glb",
            Self::CitySkyline => "city_skyline.glb",
            Self::Carrier => "carrier.glb",
            Self::Frigate => "frigate.glb",
            Self::Fighter => "fighter.glb",
            Self::Tank => "tank.glb",
            Self::CargoShip => "cargo_ship.glb",
            Self::Missile => "missile.glb",
            Self::CruiseShip => "cruise_ship.glb",
            Self::Tanker => "tanker.glb",
            Self::Soldier => "soldier.glb",
            Self::Airliner => "airliner.glb",
            Self::Drone => "drone.glb",
            Self::Construction => "construction.glb",
            Self::Port => "port.glb",
            Self::Globe => "globe.glb",
            Self::TankEnemy => "tank_enemy.glb",
            Self::FighterEnemy => "fighter_enemy.glb",
            Self::SoldierEnemy => "soldier_enemy.glb",
            Self::Village => "village.glb",
            Self::Town => "town.glb",
            Self::Airport => "airport.glb",
            Self::Bridge => "bridge.glb",
            Self::Pylon => "pylon.glb",
            Self::FishingBoat => "fishing_boat.glb",
        }
    }

    /// Kinds whose size on the map is their height, not their length.
    const fn is_upright(self) -> bool {
        matches!(self, Self::Soldier | Self::SoldierEnemy | Self::Pylon)
    }

    pub fn from_plant_kind(kind: PlantKind) -> Self {
        match kind {
            PlantKind::Nuclear => Self::Nuclear,
            PlantKind::Wind => Self::Wind,
            PlantKind::Solar => Self::Solar,
            PlantKind::Gas => Self::Gas,
            PlantKind::Hydro => Self::Hydro,
            PlantKind::Coal => Self::Coal,
        }
    }
}

/// Directory scanned for user-authored Blender `.glb` overrides.
pub fn blender_models_dir() -> PathBuf {
    runtime_base_dir().join("models")
}

/// Runtime registry of user-supplied `.glb` scenes discovered in `models/`.
#[derive(Resource, Default)]
pub struct BlenderModelOverrides {
    scenes: HashMap<ModelSlot, WorldAssetRoot>,
    /// Slots served by an embedded original instead of a user file.
    originals: HashSet<ModelSlot>,
    /// How each file is brought to 1 unit, measured when it is registered.
    fits: HashMap<ModelSlot, ModelFit>,
}

impl BlenderModelOverrides {
    /// Smoke vents and mast positions are only known for our own models.
    fn is_original(&self, slot: ModelSlot) -> bool {
        self.originals.contains(&slot)
    }

    pub(crate) fn fit(&self, slot: ModelSlot) -> ModelFit {
        self.fits.get(&slot).copied().unwrap_or_default()
    }

    pub fn get(&self, slot: ModelSlot) -> Option<&WorldAssetRoot> {
        self.scenes.get(&slot)
    }
}

/// Original GeoNexus models shipped inside the executable (CAD -> Python ->
/// TextureCraft pipeline, see `assets/authoring/README.md`). A file with the
/// same name in `models/` still wins.
const ORIGINAL_MODELS: [ModelSlot; 30] = [
    ModelSlot::Nuclear,
    ModelSlot::Wind,
    ModelSlot::Hydro,
    ModelSlot::Gas,
    ModelSlot::Coal,
    ModelSlot::Solar,
    ModelSlot::CitySkyline,
    ModelSlot::AiDatacenter,
    ModelSlot::Carrier,
    ModelSlot::Airliner,
    ModelSlot::Drone,
    ModelSlot::Construction,
    ModelSlot::Port,
    ModelSlot::Globe,
    ModelSlot::Tank,
    ModelSlot::Fighter,
    ModelSlot::Frigate,
    ModelSlot::CruiseShip,
    ModelSlot::Soldier,
    ModelSlot::CargoShip,
    ModelSlot::Tanker,
    ModelSlot::TankEnemy,
    ModelSlot::FighterEnemy,
    ModelSlot::SoldierEnemy,
    ModelSlot::Village,
    ModelSlot::Town,
    ModelSlot::Airport,
    ModelSlot::Bridge,
    ModelSlot::Pylon,
    ModelSlot::FishingBoat,
];

/// Mast top of the original carrier (glTF units), where the radar spins.
const CARRIER_MAST: Vec3 = Vec3::new(0.11, 0.275, 0.025);

const NUCLEAR_VENTS: [Vec3; 2] = [
    Vec3::new(-0.22, 0.765, -0.18),
    Vec3::new(0.17, 0.655, -0.20),
];
const COAL_VENTS: [Vec3; 1] = [Vec3::new(-0.27, 0.944, -0.36)];

/// Chimney and cooling tower mouths of the original models; `true` = steam.
fn plume_vents(slot: ModelSlot) -> (&'static [Vec3], bool) {
    match slot {
        ModelSlot::Nuclear => (&NUCLEAR_VENTS, true),
        ModelSlot::Coal => (&COAL_VENTS, false),
        _ => (&[], true),
    }
}

/// Every glTF material whose name starts with `Light` is a lamp or a window
/// that goes out with the power.
fn is_light_material(name: &str) -> bool {
    name.starts_with("Light")
}

/// Walls and glazing of the skyline, darkened during a blackout: its windows
/// alone are too thin to read at map scale.
fn is_facade_material(name: &str) -> bool {
    ["Glass", "Window", "Stone", "Terracotta"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
}

/// On a GLB scene root: materials that replace its lights or its facades once
/// loaded; `id_panel` only lends its colour to the `IdPanel` parts.
#[derive(Component, Clone, Default)]
struct GlbMaterialSwap {
    lights: Option<Handle<StandardMaterial>>,
    facades: Option<Handle<StandardMaterial>>,
    id_panel: Option<Handle<StandardMaterial>>,
}

/// Nodes that spin around their local Z axis: `rotor_*` in original assets,
/// `windturbine_tall_fan` in KayKit-based user overrides.
fn is_rotor_node(name: &str) -> bool {
    name.starts_with("rotor_") || name == "windturbine_tall_fan"
}

/// Resolves a user drop-in first, then the embedded original model.
pub(crate) fn model_asset_uri(slot: ModelSlot) -> Option<String> {
    let filename = slot.filename();
    if blender_models_dir().join(filename).is_file() {
        Some(format!("{BLENDER_ASSET_SOURCE}://{filename}"))
    } else if ORIGINAL_MODELS.contains(&slot) {
        Some(format!(
            "embedded://geonexus_native/assets/models/{filename}"
        ))
    } else {
        None
    }
}

/// Bytes of a user file or of an embedded model.
fn read_asset(assets: &AssetServer, uri: &str) -> Option<Vec<u8>> {
    let path = AssetPath::parse(uri);
    let reader = assets.get_source(path.source()).ok()?.reader();
    bevy::tasks::block_on(async {
        let mut bytes = Vec::new();
        let mut file = reader.read(path.path()).await.ok()?;
        file.read_to_end(&mut bytes).await.ok()?;
        Some(bytes)
    })
}

/// Preloads `<runtime_base_dir>/models/<slot>.glb` when present (registered
/// `"blender"` asset source), otherwise the embedded original model, if any.
pub(crate) fn scan_blender_glb_overrides(
    asset_server: Res<AssetServer>,
    mut overrides: ResMut<BlenderModelOverrides>,
) {
    for slot in ModelSlot::ALL {
        // The globe loads its mesh alone (`globe.rs`).
        if slot == ModelSlot::Globe {
            continue;
        }
        let filename = slot.filename();
        let Some(uri) = model_asset_uri(slot) else {
            continue;
        };
        if uri.starts_with("embedded://") {
            info!("World3d: loaded original model {filename}");
            overrides.originals.insert(slot);
        } else {
            info!("World3d: loaded Blender override models/{filename}");
        }
        match read_asset(&asset_server, &uri)
            .and_then(|glb| ModelFit::measure(&glb, slot.is_upright()))
        {
            Some(fit) => {
                overrides.fits.insert(slot, fit);
            }
            None => warn!("World3d: {filename} cannot be measured, its own size is kept"),
        }
        // Pictures live on the graphics card only: nothing reads them afterwards.
        let handle = asset_server
            .load_builder()
            .with_settings(|settings: &mut GltfLoaderSettings| {
                settings.load_materials = RenderAssetUsages::RENDER_WORLD;
            })
            .load(GltfAssetLabel::Scene(0).from_asset(uri));
        overrides.scenes.insert(slot, WorldAssetRoot(handle));
    }
}

/// Animation components shared across models, ships, aircraft, and VFX.
#[derive(Component)]
pub(crate) struct SpinningRotor {
    pub speed: f32,
}

#[derive(Component)]
pub(crate) struct RisingPuff {
    pub base_y: f32,
    pub rise: f32,
    pub speed: f32,
    pub phase: f32,
}

#[derive(Component)]
pub(crate) struct PulseGlow {
    pub min_scale: f32,
    pub max_scale: f32,
    pub speed: f32,
    pub phase: f32,
}

#[derive(Component)]
pub(crate) struct RadarSweep {
    pub speed: f32,
}

/// Shared sculpted meshes & high-detail procedural PBR materials allocated ONCE
/// at Startup so hundreds of physical 3D entities render cleanly at high FPS.
#[derive(Resource)]
pub(crate) struct World3dPalette {
    // Sculpted realistic meshes with proper UVs
    pub cooling_tower: Handle<Mesh>,
    pub reactor_dome: Handle<Mesh>,
    pub carrier_hull: Handle<Mesh>,
    pub frigate_hull: Handle<Mesh>,
    pub cargo_hull: Handle<Mesh>,
    pub fighter_jet: Handle<Mesh>,
    pub airliner: Handle<Mesh>,
    pub mbt_hull: Handle<Mesh>,
    pub mbt_turret: Handle<Mesh>,
    pub tactical_missile: Handle<Mesh>,
    pub tank_shell: Handle<Mesh>,
    pub cruise_hull: Handle<Mesh>,
    pub tanker_hull: Handle<Mesh>,
    pub yacht_hull: Handle<Mesh>,
    pub arch_dam: Handle<Mesh>,
    pub contact_shadow_quad: Handle<Mesh>,

    // Primitive detail meshes
    pub unit_cube: Handle<Mesh>,
    pub embankment: Handle<Mesh>,
    pub unit_cyl: Handle<Mesh>,
    pub unit_cone: Handle<Mesh>,
    pub unit_sphere: Handle<Mesh>,
    pub ring_torus: Handle<Mesh>,
    pub thin_torus: Handle<Mesh>,

    // High-detail procedural PBR materials
    pub contact_shadow_mat: Handle<StandardMaterial>,
    pub wake_foam_mat: Handle<StandardMaterial>,
    pub contrail_mat: Handle<StandardMaterial>,
    pub tank_camo_friendly: Handle<StandardMaterial>,
    pub tank_camo_hostile: Handle<StandardMaterial>,
    pub tank_tracks: Handle<StandardMaterial>,
    pub fighter_friendly: Handle<StandardMaterial>,
    pub fighter_hostile: Handle<StandardMaterial>,
    pub canopy_glass: Handle<StandardMaterial>,
    pub naval_hull: Handle<StandardMaterial>,
    pub carrier_deck: Handle<StandardMaterial>,
    pub cargo_containers: Handle<StandardMaterial>,
    pub missile_body: Handle<StandardMaterial>,
    pub cruise_hull_mat: Handle<StandardMaterial>,
    pub cruise_funnel_red: Handle<StandardMaterial>,
    pub cruise_pool_aqua: Handle<StandardMaterial>,
    pub tanker_hull_mat: Handle<StandardMaterial>,
    pub lng_dome_silver: Handle<StandardMaterial>,
    pub yacht_white: Handle<StandardMaterial>,
    pub mountain_plinth: Handle<StandardMaterial>,
    pub tank_id_friendly: Handle<StandardMaterial>,
    pub tank_id_hostile: Handle<StandardMaterial>,
    pub skyscraper_lit: Handle<StandardMaterial>,
    pub skyscraper_blackout: Handle<StandardMaterial>,
    pub solar_cells: Handle<StandardMaterial>,
    pub concrete: Handle<StandardMaterial>,
    pub concrete_dark: Handle<StandardMaterial>,
    pub steel_light: Handle<StandardMaterial>,
    pub steel_navy: Handle<StandardMaterial>,
    pub obsidian_ai: Handle<StandardMaterial>,
    pub neon_violet: Handle<StandardMaterial>,
    pub neon_violet_dim: Handle<StandardMaterial>,
    pub neon_cyan: Handle<StandardMaterial>,
    pub neon_amber: Handle<StandardMaterial>,
    pub neon_crimson: Handle<StandardMaterial>,
    pub afterburner_blue: Handle<StandardMaterial>,
    pub afterburner_orange: Handle<StandardMaterial>,
    pub tracer_shell: Handle<StandardMaterial>,
    pub water_cyan: Handle<StandardMaterial>,
    pub steam_white: Handle<StandardMaterial>,
    pub smoke_dark: Handle<StandardMaterial>,
    pub city_window_gold: Handle<StandardMaterial>,
    pub city_window_blackout: Handle<StandardMaterial>,
    pub facade_unpowered: Handle<StandardMaterial>,
    pub gantry_amber: Handle<StandardMaterial>,
}

pub(crate) fn init_world3d_palette(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let shadow_tex = images.add(sculpt::contact_shadow_image());
    let wake_tex = images.add(textures::wake_puff_image());
    let tank_f_tex = images.add(textures::tank_camo_image(true));
    let tank_h_tex = images.add(textures::tank_camo_image(false));
    let fighter_f_tex = images.add(textures::fighter_livery_image(true));
    let fighter_h_tex = images.add(textures::fighter_livery_image(false));
    let naval_tex = images.add(textures::naval_hull_image());
    let deck_tex = images.add(textures::carrier_deck_image());
    let cargo_tex = images.add(textures::cargo_container_image());
    let missile_tex = images.add(textures::missile_livery_image());
    let cruise_tex = images.add(textures::cruise_ship_image());
    let tanker_tex = images.add(textures::tanker_deck_image());
    let sky_lit_tex = images.add(textures::skyscraper_facade_image(false));
    let sky_dark_tex = images.add(textures::skyscraper_facade_image(true));
    let solar_tex = images.add(textures::solar_cells_image());
    let concrete_tex = images.add(textures::concrete_panel_image());

    let palette = World3dPalette {
        cooling_tower: meshes.add(sculpt::hyperbolic_cooling_tower_mesh()),
        reactor_dome: meshes.add(sculpt::reactor_dome_mesh()),
        carrier_hull: meshes.add(sculpt::carrier_hull_mesh()),
        frigate_hull: meshes.add(sculpt::frigate_hull_mesh()),
        cargo_hull: meshes.add(sculpt::cargo_hull_mesh()),
        fighter_jet: meshes.add(sculpt::fighter_jet_mesh()),
        airliner: meshes.add(sculpt::airliner_mesh()),
        mbt_hull: meshes.add(sculpt::mbt_hull_mesh()),
        mbt_turret: meshes.add(sculpt::mbt_turret_mesh()),
        tactical_missile: meshes.add(sculpt::tactical_missile_mesh()),
        tank_shell: meshes.add(sculpt::tank_shell_mesh()),
        cruise_hull: meshes.add(sculpt::cruise_ship_mesh()),
        tanker_hull: meshes.add(sculpt::tanker_hull_mesh()),
        yacht_hull: meshes.add(sculpt::yacht_hull_mesh()),
        arch_dam: meshes.add(sculpt::arch_hydro_dam_mesh()),
        contact_shadow_quad: meshes.add(sculpt::contact_shadow_quad_mesh()),

        unit_cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        embankment: meshes.add(sculpt::embankment_mesh()),
        unit_cyl: meshes.add(Cylinder::new(0.5, 1.0)),
        unit_cone: meshes.add(Cone::new(0.5, 1.0)),
        unit_sphere: meshes.add(Sphere::new(0.5)),
        ring_torus: meshes.add(Torus::new(0.84, 0.95)),
        thin_torus: meshes.add(Torus::new(0.89, 0.96)),

        contact_shadow_mat: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(shadow_tex),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            depth_bias: -1.0,
            ..default()
        }),
        wake_foam_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.90, 0.96, 1.0, 0.62),
            base_color_texture: Some(wake_tex.clone()),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        contrail_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.96, 1.0, 0.45),
            base_color_texture: Some(wake_tex.clone()),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        tank_camo_friendly: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tank_f_tex),
            perceptual_roughness: 0.68,
            metallic: 0.28,
            ..default()
        }),
        tank_camo_hostile: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tank_h_tex),
            perceptual_roughness: 0.72,
            metallic: 0.26,
            ..default()
        }),
        tank_tracks: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.15, 0.16),
            perceptual_roughness: 0.88,
            metallic: 0.32,
            ..default()
        }),
        fighter_friendly: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(fighter_f_tex),
            perceptual_roughness: 0.34,
            metallic: 0.62,
            clearcoat: 0.48,
            clearcoat_perceptual_roughness: 0.16,
            ..default()
        }),
        fighter_hostile: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(fighter_h_tex),
            perceptual_roughness: 0.38,
            metallic: 0.58,
            clearcoat: 0.42,
            clearcoat_perceptual_roughness: 0.18,
            ..default()
        }),
        canopy_glass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.24, 0.34),
            emissive: LinearRgba::rgb(0.05, 0.12, 0.18),
            perceptual_roughness: 0.08,
            metallic: 0.85,
            clearcoat: 1.0,
            clearcoat_perceptual_roughness: 0.04,
            ..default()
        }),
        naval_hull: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(naval_tex),
            perceptual_roughness: 0.44,
            metallic: 0.54,
            clearcoat: 0.32,
            clearcoat_perceptual_roughness: 0.22,
            ..default()
        }),
        carrier_deck: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(deck_tex),
            perceptual_roughness: 0.76,
            metallic: 0.14,
            ..default()
        }),
        cargo_containers: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(cargo_tex),
            perceptual_roughness: 0.62,
            metallic: 0.34,
            ..default()
        }),
        missile_body: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(missile_tex),
            perceptual_roughness: 0.30,
            metallic: 0.48,
            clearcoat: 0.56,
            clearcoat_perceptual_roughness: 0.14,
            ..default()
        }),
        cruise_hull_mat: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(cruise_tex),
            emissive: LinearRgba::rgb(0.08, 0.07, 0.04),
            perceptual_roughness: 0.24,
            metallic: 0.22,
            clearcoat: 0.78,
            clearcoat_perceptual_roughness: 0.10,
            ..default()
        }),
        cruise_funnel_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.18, 0.16),
            perceptual_roughness: 0.32,
            metallic: 0.26,
            clearcoat: 0.52,
            clearcoat_perceptual_roughness: 0.18,
            ..default()
        }),
        cruise_pool_aqua: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.78, 0.90),
            emissive: LinearRgba::rgb(0.08, 0.34, 0.46),
            perceptual_roughness: 0.12,
            clearcoat: 0.95,
            clearcoat_perceptual_roughness: 0.04,
            ..default()
        }),
        tanker_hull_mat: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(tanker_tex),
            perceptual_roughness: 0.54,
            metallic: 0.42,
            clearcoat: 0.30,
            clearcoat_perceptual_roughness: 0.24,
            ..default()
        }),
        lng_dome_silver: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.88, 0.91),
            perceptual_roughness: 0.26,
            metallic: 0.68,
            clearcoat: 0.64,
            clearcoat_perceptual_roughness: 0.14,
            ..default()
        }),
        yacht_white: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.97, 0.99),
            perceptual_roughness: 0.18,
            metallic: 0.16,
            clearcoat: 0.88,
            clearcoat_perceptual_roughness: 0.06,
            ..default()
        }),
        mountain_plinth: materials.add(StandardMaterial {
            base_color: Color::srgb(0.34, 0.31, 0.25),
            perceptual_roughness: 0.96,
            metallic: 0.0,
            ..default()
        }),
        tank_id_friendly: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.54, 0.82),
            perceptual_roughness: 0.45,
            metallic: 0.22,
            ..default()
        }),
        tank_id_hostile: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.24, 0.20),
            perceptual_roughness: 0.45,
            metallic: 0.22,
            ..default()
        }),
        skyscraper_lit: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(sky_lit_tex),
            emissive: LinearRgba::rgb(0.24, 0.20, 0.12),
            perceptual_roughness: 0.26,
            metallic: 0.55,
            clearcoat: 0.82,
            clearcoat_perceptual_roughness: 0.10,
            ..default()
        }),
        skyscraper_blackout: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(sky_dark_tex),
            perceptual_roughness: 0.42,
            metallic: 0.40,
            ..default()
        }),
        solar_cells: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(solar_tex),
            perceptual_roughness: 0.16,
            metallic: 0.68,
            clearcoat: 0.92,
            clearcoat_perceptual_roughness: 0.06,
            ..default()
        }),
        concrete: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(concrete_tex),
            perceptual_roughness: 0.78,
            metallic: 0.06,
            ..default()
        }),
        concrete_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.35, 0.40),
            perceptual_roughness: 0.84,
            metallic: 0.14,
            ..default()
        }),
        steel_light: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.89, 0.94),
            perceptual_roughness: 0.30,
            metallic: 0.64,
            ..default()
        }),
        steel_navy: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.39, 0.47),
            perceptual_roughness: 0.40,
            metallic: 0.60,
            ..default()
        }),
        obsidian_ai: materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.12, 0.19),
            perceptual_roughness: 0.22,
            metallic: 0.78,
            ..default()
        }),
        neon_violet: materials.add(StandardMaterial {
            base_color: Color::srgb(0.68, 0.42, 1.0),
            emissive: LinearRgba::rgb(1.85, 0.85, 3.4),
            unlit: true,
            ..default()
        }),
        neon_violet_dim: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.22, 0.34),
            perceptual_roughness: 0.7,
            ..default()
        }),
        neon_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.88, 0.98),
            emissive: LinearRgba::rgb(0.45, 2.2, 2.9),
            unlit: true,
            ..default()
        }),
        neon_amber: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.74, 0.22),
            emissive: LinearRgba::rgb(2.6, 1.55, 0.22),
            unlit: true,
            ..default()
        }),
        neon_crimson: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.24, 0.26),
            emissive: LinearRgba::rgb(2.8, 0.30, 0.30),
            unlit: true,
            ..default()
        }),
        afterburner_blue: materials.add(StandardMaterial {
            base_color: Color::srgb(0.50, 0.88, 1.0),
            emissive: LinearRgba::rgb(1.2, 2.8, 4.4),
            unlit: true,
            ..default()
        }),
        afterburner_orange: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.68, 0.24),
            emissive: LinearRgba::rgb(4.2, 2.1, 0.42),
            unlit: true,
            ..default()
        }),
        tracer_shell: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.42),
            emissive: LinearRgba::rgb(10.5, 5.4, 1.2),
            unlit: true,
            ..default()
        }),
        water_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.72, 0.88),
            emissive: LinearRgba::rgb(0.10, 0.55, 0.72),
            perceptual_roughness: 0.15,
            metallic: 0.3,
            clearcoat: 0.95,
            clearcoat_perceptual_roughness: 0.05,
            ..default()
        }),
        steam_white: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.96, 1.0, 0.48),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        smoke_dark: materials.add(StandardMaterial {
            base_color: Color::srgba(0.20, 0.21, 0.25, 0.55),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        city_window_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.84, 0.46),
            emissive: LinearRgba::rgb(2.0, 1.45, 0.45),
            unlit: true,
            ..default()
        }),
        facade_unpowered: materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.11, 0.14),
            perceptual_roughness: 0.85,
            ..default()
        }),
        city_window_blackout: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.14, 0.12),
            emissive: LinearRgba::rgb(0.75, 0.16, 0.10),
            unlit: true,
            ..default()
        }),
        gantry_amber: materials.add(StandardMaterial {
            base_color: Color::srgba(0.98, 0.72, 0.20, 0.82),
            emissive: LinearRgba::rgb(1.8, 1.1, 0.15),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    };
    commands.insert_resource(palette);
}

/// Worn panel of a model (`own`) repainted in the colour of a side (`paint`).
/// Models without a picture take the whole paint, as before.
fn faction_panel(own: &StandardMaterial, paint: &StandardMaterial) -> StandardMaterial {
    if own.base_color_texture.is_none() {
        return paint.clone();
    }
    StandardMaterial {
        base_color: paint.base_color,
        ..own.clone()
    }
}

/// Repainted panels, one for each (panel of a model, side): every unit of the
/// same kind and side shares its material.
type FactionPanels =
    HashMap<(AssetId<StandardMaterial>, AssetId<StandardMaterial>), Handle<StandardMaterial>>;

#[allow(clippy::too_many_arguments)]
fn on_glb_instance_ready(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
    names: Query<&Name>,
    swaps: Query<&GlbMaterialSwap>,
    materials: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut assets: ResMut<Assets<StandardMaterial>>,
    mut panels: Local<FactionPanels>,
    mut commands: Commands,
) {
    let swap = swaps.get(ready.entity).ok();
    for descendant in children.iter_descendants(ready.entity) {
        if meshes.get(descendant).is_ok() {
            commands.entity(descendant).insert(Pickable::IGNORE);
        }
        if names
            .get(descendant)
            .is_ok_and(|name| is_rotor_node(name.as_str()))
        {
            commands
                .entity(descendant)
                .insert(SpinningRotor { speed: 2.6 });
        }
        if let (Some(swap), Ok((material, own))) = (swap, materials.get(descendant)) {
            let replacement = if is_light_material(&material.0) {
                swap.lights.clone()
            } else if is_facade_material(&material.0) {
                swap.facades.clone()
            } else if material.0 == "IdPanel" {
                swap.id_panel.as_ref().map(|paint| {
                    panels
                        .entry((own.id(), paint.id()))
                        .or_insert_with(|| {
                            let worn = assets
                                .get(own.id())
                                .zip(assets.get(paint.id()))
                                .map(|(own, paint)| faction_panel(own, paint));
                            worn.map_or_else(|| paint.clone(), |worn| assets.add(worn))
                        })
                        .clone()
                })
            } else {
                None
            };
            if let Some(replacement) = replacement {
                commands
                    .entity(descendant)
                    .insert(MeshMaterial3d(replacement));
            }
        }
    }
}

/// Soft grounded radial contact shadow disc beneath every 3D miniature.
pub(crate) fn spawn_contact_shadow(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    diameter: f32,
) {
    parent.spawn((
        Mesh3d(palette.contact_shadow_quad.clone()),
        MeshMaterial3d(palette.contact_shadow_mat.clone()),
        Transform::from_xyz(0.0, 0.008, 0.0).with_scale(Vec3::new(diameter, 1.0, diameter)),
        Pickable::IGNORE,
    ));
}

/// Attach a user-supplied Blender `.glb` override if present for `slot`.
pub(crate) fn try_attach_blender_override(
    parent: &mut ChildSpawnerCommands,
    overrides: &BlenderModelOverrides,
    slot: ModelSlot,
) -> bool {
    attach_model(parent, overrides, slot, Vec3::ONE, None)
}

/// Attaches a military model with its panels in the colour of its side.
fn attach_faction_model(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    slot: ModelSlot,
    friendly: bool,
) -> bool {
    let id_panel = if friendly {
        palette.tank_id_friendly.clone()
    } else {
        palette.tank_id_hostile.clone()
    };
    let swap = GlbMaterialSwap {
        id_panel: Some(id_panel),
        ..default()
    };
    attach_model(parent, overrides, slot, Vec3::ONE, Some(swap))
}

/// Attach the GLB of `slot`, brought to 1 unit and stretched by `stretch`, and, when given, the
/// `swap` materials in place of its own.
fn attach_model(
    parent: &mut ChildSpawnerCommands,
    overrides: &BlenderModelOverrides,
    slot: ModelSlot,
    stretch: Vec3,
    swap: Option<GlbMaterialSwap>,
) -> bool {
    let Some(scene) = overrides.get(slot) else {
        return false;
    };
    // User Blender GLB overrides exported with standard glTF +Z forward
    // (fighter radome, tank cannon, soldier rifle, cruise bridge, frigate bow)
    // must be rotated 180° around Y to match GeoNexus's -Z forward convention
    // so units face each other head-on and fighters fly nose-first!
    let flip_forward = !overrides.is_original(slot)
        && matches!(
            slot,
            ModelSlot::Fighter
                | ModelSlot::FighterEnemy
                | ModelSlot::Tank
                | ModelSlot::TankEnemy
                | ModelSlot::Soldier
                | ModelSlot::SoldierEnemy
                | ModelSlot::CruiseShip
                | ModelSlot::Frigate
        );
    let turn = if flip_forward {
        Quat::from_rotation_y(std::f32::consts::PI)
    } else {
        Quat::IDENTITY
    };
    let tf = overrides.fit(slot).transform(turn, stretch);
    let mut model = parent.spawn((scene.clone(), tf, Pickable::IGNORE));
    if let Some(swap) = swap {
        model.insert(swap);
    }
    model.observe(on_glb_instance_ready);
    true
}

/// Animated steam or smoke above the vents of an original plant model.
fn spawn_plumes(
    parent: &mut ChildSpawnerCommands,
    vfx: &VolumetricVfxAssets,
    overrides: &BlenderModelOverrides,
    slot: ModelSlot,
    seed: f32,
) {
    let (vents, steam) = plume_vents(slot);
    for (i, vent) in vents.iter().enumerate() {
        let vent = overrides.fit(slot).point(*vent);
        for p in 0..2 {
            let p = p as f32;
            let age = 0.30 + p * 0.33;
            parent.spawn((
                Mesh3d(vfx.billboard_quad.clone()),
                MeshMaterial3d(if steam {
                    vfx.steam_for_age(age)
                } else {
                    vfx.battle_smoke_for_age(age)
                }),
                Transform::from_translation(vent + Vec3::Y * 0.04)
                    .with_scale(Vec3::splat(0.30 + p * 0.12)),
                BillboardVfx {
                    roll: seed + p * 2.0,
                    roll_speed: 0.28 - p * 0.48,
                    cloud_layer: false,
                },
                RisingPuff {
                    base_y: vent.y,
                    rise: 0.45,
                    speed: 0.45,
                    phase: seed + i as f32 * 0.7 + p * 0.5,
                },
                Pickable::IGNORE,
            ));
        }
    }
}

/// Subtle cast-stone/concrete terraced foundation skirt extending downward
/// below `y = 0` so upright structures (power plants, AI data centers, city
/// skylines) sitting strictly ON TOP of sloped Alpine/Apennine mountains anchor
/// solidly into the rock with zero downhill floating and zero uphill clipping!
pub(crate) fn spawn_mountain_plinth(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    width: f32,
    depth: f32,
) {
    parent.spawn((
        Mesh3d(palette.embankment.clone()),
        MeshMaterial3d(palette.mountain_plinth.clone()),
        Transform::from_xyz(0.0, -0.22, 0.0).with_scale(Vec3::new(width, 0.46, depth)),
        Pickable::IGNORE,
    ));
}

/// Spawns a sleek, realistic PBR-textured power plant (player-only, seated
/// strictly on top of mountains with volumetric steam/smoke billboards).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_plant_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    volumetric: Option<&VolumetricVfxAssets>,
    overrides: &BlenderModelOverrides,
    kind: PlantKind,
    under_construction: bool,
    seed: f32,
) {
    spawn_mountain_plinth(parent, palette, 0.94, 0.94);
    spawn_contact_shadow(parent, palette, 1.15);

    if under_construction && try_attach_blender_override(parent, overrides, ModelSlot::Construction)
    {
        return;
    }

    if under_construction {
        parent.spawn((
            Mesh3d(palette.ring_torus.clone()),
            MeshMaterial3d(palette.gantry_amber.clone()),
            Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::new(0.85, 0.50, 0.85)),
            RadarSweep { speed: 1.4 },
            Pickable::IGNORE,
        ));
    }

    let slot = ModelSlot::from_plant_kind(kind);
    if try_attach_blender_override(parent, overrides, slot) {
        if let (Some(vfx), true) = (volumetric, overrides.is_original(slot)) {
            if !under_construction {
                spawn_plumes(parent, vfx, overrides, slot, seed);
            }
        }
        return;
    }

    match kind {
        PlantKind::Nuclear => {
            for (x, z, h) in [(-0.26, -0.08, 0.86), (0.26, -0.08, 0.74)] {
                parent.spawn((
                    Mesh3d(palette.cooling_tower.clone()),
                    MeshMaterial3d(palette.concrete.clone()),
                    Transform::from_xyz(x, 0.02, z).with_scale(Vec3::new(0.70, h, 0.70)),
                    Pickable::IGNORE,
                ));
                if !under_construction {
                    if let Some(vfx) = volumetric {
                        for p in 0..2 {
                            parent.spawn((
                                Mesh3d(vfx.billboard_quad.clone()),
                                MeshMaterial3d(vfx.steam_for_age(0.28 + p as f32 * 0.34)),
                                Transform::from_xyz(x, h + 0.16, z)
                                    .with_scale(Vec3::splat(0.56 + p as f32 * 0.18)),
                                BillboardVfx {
                                    roll: seed + p as f32 * 1.9,
                                    roll_speed: 0.25 - p as f32 * 0.45,
                                    cloud_layer: false,
                                },
                                RisingPuff {
                                    base_y: h + 0.12,
                                    rise: 0.62,
                                    speed: 0.46,
                                    phase: seed + x * 2.1 + p as f32 * 0.5,
                                },
                                Pickable::IGNORE,
                            ));
                        }
                    } else {
                        parent.spawn((
                            Mesh3d(palette.unit_sphere.clone()),
                            MeshMaterial3d(palette.steam_white.clone()),
                            Transform::from_xyz(x, h + 0.12, z).with_scale(Vec3::splat(0.18)),
                            RisingPuff {
                                base_y: h + 0.08,
                                rise: 0.45,
                                speed: 0.58,
                                phase: seed + x * 2.1,
                            },
                            Pickable::IGNORE,
                        ));
                    }
                }
            }
            parent.spawn((
                Mesh3d(palette.reactor_dome.clone()),
                MeshMaterial3d(palette.steel_light.clone()),
                Transform::from_xyz(0.0, 0.02, 0.26).with_scale(Vec3::splat(0.50)),
                Pickable::IGNORE,
            ));
        }
        PlantKind::Wind => {
            // Sleek realistic offshore/onshore white tubular steel wind turbines
            let speed = if under_construction { 0.0 } else { 2.6 };
            for (x, z, h, mult) in [(-0.22, -0.06, 0.82, 1.0), (0.22, 0.12, 0.68, 1.2)] {
                parent.spawn((
                    Mesh3d(palette.unit_cyl.clone()),
                    MeshMaterial3d(palette.steel_light.clone()),
                    Transform::from_xyz(x, h * 0.5, z).with_scale(Vec3::new(0.06, h, 0.06)),
                    Pickable::IGNORE,
                ));
                parent.spawn((
                    Mesh3d(palette.unit_cube.clone()),
                    MeshMaterial3d(palette.steel_light.clone()),
                    Transform::from_xyz(x, h, z).with_scale(Vec3::new(0.09, 0.09, 0.18)),
                    Pickable::IGNORE,
                ));
                parent
                    .spawn((
                        Transform::from_xyz(x, h, z - 0.10),
                        Visibility::Inherited,
                        SpinningRotor {
                            speed: speed * mult,
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|hub| {
                        for b in 0..3 {
                            let angle = (b as f32 / 3.0) * TAU;
                            hub.spawn((
                                Mesh3d(palette.unit_cube.clone()),
                                MeshMaterial3d(palette.steel_light.clone()),
                                Transform::from_rotation(Quat::from_rotation_z(angle))
                                    * Transform::from_xyz(0.0, 0.22, 0.0)
                                        .with_scale(Vec3::new(0.032, 0.44, 0.012)),
                                Pickable::IGNORE,
                            ));
                        }
                    });
            }
        }
        PlantKind::Solar => {
            // Sleek tilted monocrystalline sapphire-blue photovoltaic arrays
            for (x, z) in [(-0.25, -0.18), (0.25, -0.18), (-0.25, 0.20), (0.25, 0.20)] {
                parent.spawn((
                    Mesh3d(palette.unit_cube.clone()),
                    MeshMaterial3d(palette.concrete_dark.clone()),
                    Transform::from_xyz(x, 0.06, z).with_scale(Vec3::new(0.06, 0.12, 0.06)),
                    Pickable::IGNORE,
                ));
                parent.spawn((
                    Mesh3d(palette.unit_cube.clone()),
                    MeshMaterial3d(palette.solar_cells.clone()),
                    Transform::from_xyz(x, 0.14, z)
                        .with_rotation(Quat::from_rotation_x(0.38))
                        .with_scale(Vec3::new(0.38, 0.025, 0.26)),
                    Pickable::IGNORE,
                ));
            }
        }
        PlantKind::Gas => {
            // Modern combined-cycle gas turbine hall + twin stainless exhaust stacks
            parent.spawn((
                Mesh3d(palette.unit_cube.clone()),
                MeshMaterial3d(palette.steel_navy.clone()),
                Transform::from_xyz(-0.06, 0.18, 0.04).with_scale(Vec3::new(0.56, 0.34, 0.40)),
                Pickable::IGNORE,
            ));
            for (x, z, h) in [(0.26, -0.10, 0.66), (0.26, 0.12, 0.56)] {
                parent.spawn((
                    Mesh3d(palette.unit_cyl.clone()),
                    MeshMaterial3d(palette.steel_light.clone()),
                    Transform::from_xyz(x, h * 0.5, z).with_scale(Vec3::new(0.10, h, 0.10)),
                    Pickable::IGNORE,
                ));
            }
        }
        PlantKind::Hydro => {
            parent.spawn((
                Mesh3d(palette.arch_dam.clone()),
                MeshMaterial3d(palette.concrete.clone()),
                Transform::from_scale(Vec3::splat(1.05)),
                Pickable::IGNORE,
            ));
            parent.spawn((
                Mesh3d(palette.unit_cube.clone()),
                MeshMaterial3d(palette.water_cyan.clone()),
                Transform::from_xyz(0.0, 0.22, 0.06)
                    .with_rotation(Quat::from_rotation_x(0.42))
                    .with_scale(Vec3::new(0.58, 0.44, 0.06)),
                Pickable::IGNORE,
            ));
        }
        PlantKind::Coal => {
            parent.spawn((
                Mesh3d(palette.unit_cube.clone()),
                MeshMaterial3d(palette.concrete_dark.clone()),
                Transform::from_xyz(-0.08, 0.20, 0.0).with_scale(Vec3::new(0.54, 0.38, 0.42)),
                Pickable::IGNORE,
            ));
            parent.spawn((
                Mesh3d(palette.unit_cyl.clone()),
                MeshMaterial3d(palette.concrete.clone()),
                Transform::from_xyz(0.24, 0.44, 0.0).with_scale(Vec3::new(0.13, 0.88, 0.13)),
                Pickable::IGNORE,
            ));
            if !under_construction {
                if let Some(vfx) = volumetric {
                    for p in 0..2 {
                        parent.spawn((
                            Mesh3d(vfx.billboard_quad.clone()),
                            MeshMaterial3d(vfx.battle_smoke_for_age(0.32 + p as f32 * 0.32)),
                            Transform::from_xyz(0.24, 0.96, 0.0)
                                .with_scale(Vec3::splat(0.52 + p as f32 * 0.16)),
                            BillboardVfx {
                                roll: seed + p as f32 * 2.2,
                                roll_speed: 0.30 - p as f32 * 0.52,
                                cloud_layer: false,
                            },
                            RisingPuff {
                                base_y: 0.92,
                                rise: 0.62,
                                speed: 0.44,
                                phase: seed + p as f32 * 0.5,
                            },
                            Pickable::IGNORE,
                        ));
                    }
                } else {
                    parent.spawn((
                        Mesh3d(palette.unit_sphere.clone()),
                        MeshMaterial3d(palette.smoke_dark.clone()),
                        Transform::from_xyz(0.24, 0.94, 0.0).with_scale(Vec3::splat(0.18)),
                        RisingPuff {
                            base_y: 0.90,
                            rise: 0.44,
                            speed: 0.52,
                            phase: seed,
                        },
                        Pickable::IGNORE,
                    ));
                }
            }
        }
    }
}

/// Spawns a sleek obsidian-glass Sovereign AI Super-Data Center with blooming
/// violet/cyan neural core (goes dark cleanly when placed in Standby!).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_ai_datacenter_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    active: bool,
    under_construction: bool,
    seed: f32,
) {
    spawn_mountain_plinth(parent, palette, 0.94, 0.94);
    spawn_contact_shadow(parent, palette, 1.35);

    if under_construction && try_attach_blender_override(parent, overrides, ModelSlot::Construction)
    {
        return;
    }

    if under_construction {
        parent.spawn((
            Mesh3d(palette.ring_torus.clone()),
            MeshMaterial3d(palette.gantry_amber.clone()),
            Transform::from_xyz(0.0, 0.14, 0.0).with_scale(Vec3::new(0.95, 0.50, 0.95)),
            RadarSweep { speed: 1.5 },
            Pickable::IGNORE,
        ));
    }

    if active && !under_construction {
        parent.spawn((
            Mesh3d(palette.thin_torus.clone()),
            MeshMaterial3d(palette.neon_violet.clone()),
            Transform::from_xyz(0.0, 0.58, 0.0).with_scale(Vec3::splat(0.54)),
            PulseGlow {
                min_scale: 0.48,
                max_scale: 0.64,
                speed: 2.6,
                phase: seed,
            },
            Pickable::IGNORE,
        ));
    }

    let standby = (!active || under_construction).then(|| GlbMaterialSwap {
        lights: Some(palette.neon_violet_dim.clone()),
        ..default()
    });
    if attach_model(
        parent,
        overrides,
        ModelSlot::AiDatacenter,
        Vec3::ONE,
        standby,
    ) {
        return;
    }

    // Twin obsidian hyperscale server halls + cooling spine
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.obsidian_ai.clone()),
        Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(0.86, 0.30, 0.62)),
        Pickable::IGNORE,
    ));
    let spire_mat = if active && !under_construction {
        palette.neon_cyan.clone()
    } else {
        palette.neon_violet_dim.clone()
    };
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(spire_mat),
        Transform::from_xyz(0.0, 0.54, 0.0).with_scale(Vec3::new(0.11, 0.48, 0.11)),
        Pickable::IGNORE,
    ));
}

/// Spawns sleek architectural glass-and-steel City Skylines textured with
/// illuminated office windows (switches to dark blackout windows on grid deficit).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_city_skyline_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    height_mult: f32,
    blackout: bool,
) {
    spawn_mountain_plinth(parent, palette, 0.72, 0.68);
    spawn_contact_shadow(parent, palette, 1.05);

    let h_main = (1.10 * height_mult).clamp(0.75, 1.45);
    if attach_model(
        parent,
        overrides,
        ModelSlot::CitySkyline,
        Vec3::new(1.0, h_main, 1.0),
        blackout.then(|| GlbMaterialSwap {
            lights: Some(palette.city_window_blackout.clone()),
            facades: Some(palette.facade_unpowered.clone()),
            ..default()
        }),
    ) {
        return;
    }

    let facade_mat = if blackout {
        palette.skyscraper_blackout.clone()
    } else {
        palette.skyscraper_lit.clone()
    };
    let beacon_mat = if blackout {
        palette.city_window_blackout.clone()
    } else {
        palette.city_window_gold.clone()
    };

    let towers = [
        (0.0, 0.0, 0.24, h_main, 0.24),
        (-0.24, 0.10, 0.19, h_main * 0.72, 0.19),
        (0.22, -0.08, 0.17, h_main * 0.58, 0.17),
        (0.04, 0.22, 0.14, h_main * 0.46, 0.16),
    ];
    for (x, z, sx, sy, sz) in towers {
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(facade_mat.clone()),
            Transform::from_xyz(x, sy * 0.5, z).with_scale(Vec3::new(sx, sy, sz)),
            Pickable::IGNORE,
        ));
    }
    // Spire + subtle blooming rooftop aviation beacon
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(palette.steel_light.clone()),
        Transform::from_xyz(0.0, h_main + 0.14, 0.0).with_scale(Vec3::new(0.025, 0.28, 0.025)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_sphere.clone()),
        MeshMaterial3d(beacon_mat),
        Transform::from_xyz(0.0, h_main + 0.28, 0.0).with_scale(Vec3::splat(0.065)),
        Pickable::IGNORE,
    ));
}

/// Spawns a town, an airport or the building site of a hub. Without power the
/// windows go dark like those of the big cities.
pub(crate) fn spawn_settlement_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    slot: ModelSlot,
    blackout: bool,
) {
    spawn_mountain_plinth(parent, palette, 0.72, 0.68);
    let dark = blackout && slot != ModelSlot::Construction;
    attach_model(
        parent,
        overrides,
        slot,
        Vec3::ONE,
        dark.then(|| GlbMaterialSwap {
            lights: Some(palette.city_window_blackout.clone()),
            facades: Some(palette.facade_unpowered.clone()),
            ..default()
        }),
    );
}

/// Spawns a PBR-textured Nimitz-class Aircraft Carrier (runway deck markings,
/// haze-gray steel hull, island bridge, parked stealth fighters) or a stealth
/// Guided-Missile Destroyer/Frigate (replaces cartoon cruise liner).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_warship_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    is_carrier: bool,
    alert_color: Option<Handle<StandardMaterial>>,
) {
    spawn_contact_shadow(parent, palette, if is_carrier { 1.05 } else { 1.15 });

    let slot = if is_carrier {
        ModelSlot::Carrier
    } else {
        ModelSlot::Frigate
    };
    if let Some(ring_mat) = alert_color {
        parent.spawn((
            Mesh3d(palette.thin_torus.clone()),
            MeshMaterial3d(ring_mat),
            Transform::from_xyz(0.0, 0.04, 0.0).with_scale(Vec3::splat(1.05)),
            PulseGlow {
                min_scale: 0.88,
                max_scale: 1.24,
                speed: 2.6,
                phase: 0.0,
            },
            Pickable::IGNORE,
        ));
    }

    if overrides.is_original(ModelSlot::Carrier) && is_carrier {
        attach_model(parent, overrides, slot, Vec3::ONE, None);
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.neon_cyan.clone()),
            Transform::from_translation(overrides.fit(slot).point(CARRIER_MAST))
                .with_scale(Vec3::new(0.12, 0.022, 0.03)),
            RadarSweep { speed: 2.4 },
            Pickable::IGNORE,
        ));
        return;
    }
    if try_attach_blender_override(parent, overrides, slot) {
        return;
    }

    if is_carrier {
        parent.spawn((
            Mesh3d(palette.carrier_hull.clone()),
            MeshMaterial3d(palette.naval_hull.clone()),
            Transform::from_scale(Vec3::splat(1.08)),
            Pickable::IGNORE,
        ));
        // Textured asphalt runway flight deck with catapult & landing markings
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.carrier_deck.clone()),
            Transform::from_xyz(-0.02, 0.245, -0.02).with_scale(Vec3::new(0.42, 0.022, 1.28)),
            Pickable::IGNORE,
        ));
        // Starboard island superstructure + rotating radar
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.naval_hull.clone()),
            Transform::from_xyz(0.17, 0.38, 0.10).with_scale(Vec3::new(0.10, 0.26, 0.28)),
            Pickable::IGNORE,
        ));
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.neon_cyan.clone()),
            Transform::from_xyz(0.17, 0.55, 0.10).with_scale(Vec3::new(0.16, 0.035, 0.04)),
            RadarSweep { speed: 2.4 },
            Pickable::IGNORE,
        ));
        // Parked carrier stealth jets
        for z in [-0.28, 0.26] {
            parent.spawn((
                Mesh3d(palette.fighter_jet.clone()),
                MeshMaterial3d(palette.fighter_friendly.clone()),
                Transform::from_xyz(-0.08, 0.27, z).with_scale(Vec3::splat(0.22)),
                Pickable::IGNORE,
            ));
        }
    } else {
        parent.spawn((
            Mesh3d(palette.frigate_hull.clone()),
            MeshMaterial3d(palette.naval_hull.clone()),
            Transform::from_scale(Vec3::splat(1.05)),
            Pickable::IGNORE,
        ));
        // Stealth tumblehome bridge + forward naval gun + aft helipad + rotating radar
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.naval_hull.clone()),
            Transform::from_xyz(0.0, 0.22, -0.02).with_scale(Vec3::new(0.14, 0.16, 0.32)),
            Pickable::IGNORE,
        ));
        parent.spawn((
            Mesh3d(palette.unit_cyl.clone()),
            MeshMaterial3d(palette.steel_navy.clone()),
            Transform::from_xyz(0.0, 0.19, -0.40)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                .with_scale(Vec3::new(0.025, 0.16, 0.025)),
            Pickable::IGNORE,
        ));
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.neon_cyan.clone()),
            Transform::from_xyz(0.0, 0.35, -0.04).with_scale(Vec3::new(0.14, 0.028, 0.036)),
            RadarSweep { speed: 2.8 },
            Pickable::IGNORE,
        ));
    }
}

/// Spawns a PBR-textured 5th-gen Stealth Air-Superiority Fighter Jet (nose
/// along `-Z`) with glossy dark canopy glass and blooming twin afterburners.
pub(crate) fn spawn_fighter_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    friendly: bool,
) {
    let slot = if friendly {
        ModelSlot::Fighter
    } else {
        ModelSlot::FighterEnemy
    };
    if attach_faction_model(parent, palette, overrides, slot, friendly) {
        return;
    }

    let livery = if friendly {
        palette.fighter_friendly.clone()
    } else {
        palette.fighter_hostile.clone()
    };
    let burner = if friendly {
        palette.afterburner_blue.clone()
    } else {
        palette.afterburner_orange.clone()
    };

    parent.spawn((
        Mesh3d(palette.fighter_jet.clone()),
        MeshMaterial3d(livery),
        Transform::from_scale(Vec3::splat(1.05)),
        Pickable::IGNORE,
    ));
    // Tinted glass cockpit canopy bubble
    parent.spawn((
        Mesh3d(palette.unit_sphere.clone()),
        MeshMaterial3d(palette.canopy_glass.clone()),
        Transform::from_xyz(0.0, 0.11, -0.22).with_scale(Vec3::new(0.09, 0.065, 0.24)),
        Pickable::IGNORE,
    ));
    // Twin HDR-blooming afterburner exhaust plumes
    for x in [-0.055, 0.055] {
        parent.spawn((
            Mesh3d(palette.unit_cone.clone()),
            MeshMaterial3d(burner.clone()),
            Transform::from_xyz(x, 0.05, 0.50)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
                .with_scale(Vec3::new(0.048, 0.18, 0.048)),
            Pickable::IGNORE,
        ));
    }
}

/// Spawns a sleek metallic commercial jet Airliner (nose along `-Z`).
pub(crate) fn spawn_airliner_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
) {
    if try_attach_blender_override(parent, overrides, ModelSlot::Airliner) {
        return;
    }
    parent.spawn((
        Mesh3d(palette.airliner.clone()),
        MeshMaterial3d(palette.steel_light.clone()),
        Transform::from_scale(Vec3::splat(0.92)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_sphere.clone()),
        MeshMaterial3d(palette.canopy_glass.clone()),
        Transform::from_xyz(0.0, 0.09, -0.34).with_scale(Vec3::new(0.075, 0.045, 0.14)),
        Pickable::IGNORE,
    ));
}

/// Spawns a compact, realistic PBR-camouflaged Modern Main Battle Tank
/// (sloped armor hull, dark tracks, composite wedge turret, commander cupola,
/// subtle faction turret identification strip, long 120mm gun barrel + muzzle
/// brake — ZERO arcade neon circles underneath!).
pub(crate) fn spawn_tank_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    friendly: bool,
) {
    spawn_contact_shadow(parent, palette, 0.94);

    let slot = if friendly {
        ModelSlot::Tank
    } else {
        ModelSlot::TankEnemy
    };
    if attach_faction_model(parent, palette, overrides, slot, friendly) {
        return;
    }

    let camo = if friendly {
        palette.tank_camo_friendly.clone()
    } else {
        palette.tank_camo_hostile.clone()
    };
    let id_panel = if friendly {
        palette.tank_id_friendly.clone()
    } else {
        palette.tank_id_hostile.clone()
    };

    // Left & right armored rubber-steel tracks + armored side-skirts
    for x in [-0.24, 0.24] {
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.tank_tracks.clone()),
            Transform::from_xyz(x, 0.08, 0.0).with_scale(Vec3::new(0.11, 0.14, 0.94)),
            Pickable::IGNORE,
        ));
    }
    // Sloped composite MBT hull
    parent.spawn((
        Mesh3d(palette.mbt_hull.clone()),
        MeshMaterial3d(camo.clone()),
        Transform::from_xyz(0.0, 0.03, 0.0),
        Pickable::IGNORE,
    ));
    // Angular wedge turret + commander cupola + subtle faction ID roof panel
    parent.spawn((
        Mesh3d(palette.mbt_turret.clone()),
        MeshMaterial3d(camo.clone()),
        Transform::from_xyz(0.0, 0.25, -0.02),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(camo.clone()),
        Transform::from_xyz(0.06, 0.42, 0.04).with_scale(Vec3::new(0.09, 0.06, 0.09)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(id_panel),
        Transform::from_xyz(0.0, 0.415, 0.14).with_scale(Vec3::new(0.16, 0.025, 0.08)),
        Pickable::IGNORE,
    ));
    // 120mm smoothbore gun barrel + thermal bore evacuator + muzzle tip
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(palette.tank_tracks.clone()),
        Transform::from_xyz(0.0, 0.32, -0.48)
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::new(0.042, 0.66, 0.042)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(camo),
        Transform::from_xyz(0.0, 0.32, -0.42)
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::new(0.070, 0.15, 0.070)),
        Pickable::IGNORE,
    ));
}

/// Spawns a compact, modern 2026 tactical infantry soldier miniature (uses
/// `models/soldier.glb` when present, with a sleek procedural fallback).
pub(crate) fn spawn_soldier_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    friendly: bool,
) {
    spawn_contact_shadow(parent, palette, 0.48);

    let slot = if friendly {
        ModelSlot::Soldier
    } else {
        ModelSlot::SoldierEnemy
    };
    if attach_faction_model(parent, palette, overrides, slot, friendly) {
        return;
    }

    let camo = if friendly {
        palette.tank_camo_friendly.clone()
    } else {
        palette.tank_camo_hostile.clone()
    };

    // Boots & legs
    for x in [-0.09, 0.09] {
        parent.spawn((
            Mesh3d(palette.unit_cyl.clone()),
            MeshMaterial3d(camo.clone()),
            Transform::from_xyz(x, 0.24, 0.0).with_scale(Vec3::new(0.11, 0.46, 0.11)),
            Pickable::IGNORE,
        ));
    }
    // Armored plate-carrier torso
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(camo.clone()),
        Transform::from_xyz(0.0, 0.62, 0.0).with_scale(Vec3::new(0.24, 0.34, 0.18)),
        Pickable::IGNORE,
    ));
    // Ballistic FAST helmet dome
    parent.spawn((
        Mesh3d(palette.unit_sphere.clone()),
        MeshMaterial3d(camo),
        Transform::from_xyz(0.0, 0.89, 0.0).with_scale(Vec3::splat(0.19)),
        Pickable::IGNORE,
    ));
    // Tactical assault rifle aimed forward (-Z)
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(palette.tank_tracks.clone()),
        Transform::from_xyz(0.06, 0.66, -0.22)
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::new(0.04, 0.42, 0.04)),
        Pickable::IGNORE,
    ));
}

/// Spawns a strike drone (nose along `-Z`), or a missile when no model is loaded.
pub(crate) fn spawn_drone_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
) {
    if !try_attach_blender_override(parent, overrides, ModelSlot::Drone) {
        spawn_missile_children(parent, palette, overrides);
    }
}

/// Spawns a real sculpted 3D Tactical Air-to-Ground / Cruise Missile (nose
/// along `-Z`, 4 cruciform wings & tail fins, PBR warhead warning stripes, and
/// glowing HDR rocket exhaust flame cone at the tail nozzle!).
pub(crate) fn spawn_missile_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
) {
    if try_attach_blender_override(parent, overrides, ModelSlot::Missile) {
        return;
    }
    parent.spawn((
        Mesh3d(palette.tactical_missile.clone()),
        MeshMaterial3d(palette.missile_body.clone()),
        Transform::IDENTITY,
        Pickable::IGNORE,
    ));
    // Rocket engine incandescent exhaust cone (bloom-lit HDR)
    parent.spawn((
        Mesh3d(palette.unit_cone.clone()),
        MeshMaterial3d(palette.afterburner_orange.clone()),
        Transform::from_xyz(0.0, 0.0, 0.68)
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::new(0.11, 0.36, 0.11)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cone.clone()),
        MeshMaterial3d(palette.tracer_shell.clone()),
        Transform::from_xyz(0.0, 0.0, 0.60)
            .with_rotation(Quat::from_rotation_x(FRAC_PI_2))
            .with_scale(Vec3::new(0.065, 0.22, 0.065)),
        Pickable::IGNORE,
    ));
}

/// Spawns a gleaming PBR-textured Luxury Ocean Cruise Liner (white multi-tier
/// illuminated balcony cabin decks, azure lido pool deck, iconic red funnel).
pub(crate) fn spawn_cruise_ship_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
) {
    spawn_contact_shadow(parent, palette, 1.15);

    if try_attach_blender_override(parent, overrides, ModelSlot::CruiseShip) {
        return;
    }
    parent.spawn((
        Mesh3d(palette.cruise_hull.clone()),
        MeshMaterial3d(palette.cruise_hull_mat.clone()),
        Transform::from_scale(Vec3::splat(1.0)),
        Pickable::IGNORE,
    ));
    // Upper panoramic lido & sky lounge superstructure
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.cruise_hull_mat.clone()),
        Transform::from_xyz(0.0, 0.33, -0.02).with_scale(Vec3::new(0.24, 0.11, 0.78)),
        Pickable::IGNORE,
    ));
    // Turquoise rooftop swimming pool on the lido deck
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.cruise_pool_aqua.clone()),
        Transform::from_xyz(0.0, 0.392, 0.08).with_scale(Vec3::new(0.11, 0.015, 0.22)),
        Pickable::IGNORE,
    ));
    // Forward panoramic glass navigation bridge wing
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.canopy_glass.clone()),
        Transform::from_xyz(0.0, 0.35, -0.40).with_scale(Vec3::new(0.32, 0.045, 0.06)),
        Pickable::IGNORE,
    ));
    // Signature twin swept cruise funnel (crimson-red with dark cap)
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.cruise_funnel_red.clone()),
        Transform::from_xyz(0.0, 0.45, 0.24)
            .with_rotation(Quat::from_rotation_x(-0.22))
            .with_scale(Vec3::new(0.10, 0.16, 0.14)),
        Pickable::IGNORE,
    ));
}

/// Spawns a realistic VLCC Oil / LNG Super-Tanker with 4 silver Moss-type
/// spherical LNG containment domes & white aft wheelhouse superstructure.
pub(crate) fn spawn_tanker_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
) {
    spawn_contact_shadow(parent, palette, 1.15);

    if try_attach_blender_override(parent, overrides, ModelSlot::Tanker) {
        return;
    }
    parent.spawn((
        Mesh3d(palette.tanker_hull.clone()),
        MeshMaterial3d(palette.tanker_hull_mat.clone()),
        Transform::from_scale(Vec3::splat(1.0)),
        Pickable::IGNORE,
    ));
    // 4 gleaming spherical LNG containment domes along the center deck
    for z in [-0.36, -0.14, 0.08, 0.28] {
        parent.spawn((
            Mesh3d(palette.unit_sphere.clone()),
            MeshMaterial3d(palette.lng_dome_silver.clone()),
            Transform::from_xyz(0.0, 0.22, z).with_scale(Vec3::new(0.22, 0.18, 0.20)),
            Pickable::IGNORE,
        ));
    }
    // Tall white aft bridge tower & red funnel
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.steel_light.clone()),
        Transform::from_xyz(0.0, 0.28, 0.48).with_scale(Vec3::new(0.26, 0.26, 0.15)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.canopy_glass.clone()),
        Transform::from_xyz(0.0, 0.37, 0.41).with_scale(Vec3::new(0.28, 0.042, 0.03)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.cruise_funnel_red.clone()),
        Transform::from_xyz(0.0, 0.42, 0.54).with_scale(Vec3::new(0.07, 0.12, 0.07)),
        Pickable::IGNORE,
    ));
}

/// Spawns a sleek gleaming white coastal leisure motor-yacht cruising scenic seas.
pub(crate) fn spawn_yacht_children(parent: &mut ChildSpawnerCommands, palette: &World3dPalette) {
    spawn_contact_shadow(parent, palette, 0.80);
    parent.spawn((
        Mesh3d(palette.yacht_hull.clone()),
        MeshMaterial3d(palette.yacht_white.clone()),
        Transform::from_scale(Vec3::splat(1.0)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.yacht_white.clone()),
        Transform::from_xyz(0.0, 0.20, 0.04).with_scale(Vec3::new(0.14, 0.10, 0.36)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.canopy_glass.clone()),
        Transform::from_xyz(0.0, 0.21, -0.10).with_scale(Vec3::new(0.15, 0.045, 0.12)),
        Pickable::IGNORE,
    ));
}

/// Realistic PBR-textured Panamax Merchant Container Ship (dark steel hull with
/// red waterline, corrugated shipping container stacks, realistic white bridge).
pub(crate) fn spawn_flat_cargo_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
) {
    spawn_contact_shadow(parent, palette, 1.15);

    if try_attach_blender_override(parent, overrides, ModelSlot::CargoShip) {
        return;
    }
    parent.spawn((
        Mesh3d(palette.cargo_hull.clone()),
        MeshMaterial3d(palette.naval_hull.clone()),
        Transform::from_scale(Vec3::splat(1.0)),
        Pickable::IGNORE,
    ));
    // Realistic corrugated maritime container stack bays (fore & midship)
    for z in [-0.20, 0.06] {
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.cargo_containers.clone()),
            Transform::from_xyz(0.0, 0.21, z).with_scale(Vec3::new(0.24, 0.14, 0.24)),
            Pickable::IGNORE,
        ));
    }
    // Realistic aft wheelhouse & bridge superstructure + funnel
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.steel_light.clone()),
        Transform::from_xyz(0.0, 0.27, 0.34).with_scale(Vec3::new(0.22, 0.24, 0.14)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.canopy_glass.clone()),
        Transform::from_xyz(0.0, 0.35, 0.28).with_scale(Vec3::new(0.24, 0.045, 0.04)),
        Pickable::IGNORE,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_model_slot_has_unique_glb_filename() {
        let mut names = std::collections::HashSet::new();
        for slot in ModelSlot::ALL {
            let name = slot.filename();
            assert!(name.ends_with(".glb"), "slot {slot:?} must end with .glb");
            assert!(names.insert(name), "duplicate filename {name}");
        }
        assert_eq!(names.len(), ModelSlot::ALL.len());
    }

    /// Reads the shipped file itself: a merged TextureCraft export would keep
    /// compiling and rendering, but the blades would silently stop spinning.
    #[test]
    fn original_models_are_self_contained_and_keep_their_rotors() {
        let models: [(&[u8], usize); 30] = [
            (include_bytes!("../assets/models/nuclear.glb"), 0),
            (include_bytes!("../assets/models/wind.glb"), 3),
            (include_bytes!("../assets/models/hydro.glb"), 0),
            (include_bytes!("../assets/models/gas.glb"), 0),
            (include_bytes!("../assets/models/coal.glb"), 0),
            (include_bytes!("../assets/models/solar.glb"), 0),
            (include_bytes!("../assets/models/city_skyline.glb"), 0),
            (include_bytes!("../assets/models/ai_datacenter.glb"), 0),
            (include_bytes!("../assets/models/carrier.glb"), 0),
            (include_bytes!("../assets/models/airliner.glb"), 0),
            (include_bytes!("../assets/models/drone.glb"), 1),
            (include_bytes!("../assets/models/construction.glb"), 0),
            (include_bytes!("../assets/models/port.glb"), 0),
            (include_bytes!("../assets/models/globe.glb"), 0),
            (include_bytes!("../assets/models/tank.glb"), 0),
            (include_bytes!("../assets/models/fighter.glb"), 0),
            (include_bytes!("../assets/models/frigate.glb"), 0),
            (include_bytes!("../assets/models/cruise_ship.glb"), 0),
            (include_bytes!("../assets/models/soldier.glb"), 0),
            (include_bytes!("../assets/models/cargo_ship.glb"), 0),
            (include_bytes!("../assets/models/tanker.glb"), 0),
            (include_bytes!("../assets/models/tank_enemy.glb"), 0),
            (include_bytes!("../assets/models/fighter_enemy.glb"), 0),
            (include_bytes!("../assets/models/soldier_enemy.glb"), 0),
            (include_bytes!("../assets/models/village.glb"), 0),
            (include_bytes!("../assets/models/town.glb"), 0),
            (include_bytes!("../assets/models/airport.glb"), 0),
            (include_bytes!("../assets/models/bridge.glb"), 0),
            (include_bytes!("../assets/models/pylon.glb"), 0),
            (include_bytes!("../assets/models/fishing_boat.glb"), 0),
        ];
        assert_eq!(models.len(), ORIGINAL_MODELS.len());
        for ((bytes, rotors), slot) in models.into_iter().zip(ORIGINAL_MODELS) {
            assert_eq!(&bytes[..4], b"glTF", "{slot:?}");
            let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            let doc: serde_json::Value = serde_json::from_slice(&bytes[20..20 + json_len]).unwrap();
            let names = doc["nodes"].as_array().unwrap().iter();
            let found = names
                .filter(|n| n["name"].as_str().is_some_and(is_rotor_node))
                .count();
            assert_eq!(found, rotors, "{slot:?} rotor nodes");
            // Blackout and standby act on these materials: none, no effect.
            if matches!(
                slot,
                ModelSlot::CitySkyline
                    | ModelSlot::AiDatacenter
                    | ModelSlot::Village
                    | ModelSlot::Town
                    | ModelSlot::Airport
            ) {
                let materials = doc["materials"].as_array().unwrap();
                assert!(materials
                    .iter()
                    .any(|m| m["name"].as_str().is_some_and(is_light_material)));
            }
            // Friend and foe are told apart by the colour of this material.
            if matches!(
                slot,
                ModelSlot::Tank
                    | ModelSlot::TankEnemy
                    | ModelSlot::Fighter
                    | ModelSlot::FighterEnemy
                    | ModelSlot::Soldier
                    | ModelSlot::SoldierEnemy
            ) {
                let materials = doc["materials"].as_array().unwrap();
                let panel = materials.iter().find(|m| m["name"] == "IdPanel");
                let panel = panel.unwrap_or_else(|| panic!("{slot:?} has no IdPanel"));
                assert!(
                    panel["pbrMetallicRoughness"]["baseColorTexture"].is_object(),
                    "{slot:?} has a flat panel"
                );
            }
            for key in ["buffers", "images"] {
                for item in doc[key].as_array().into_iter().flatten() {
                    assert!(item.get("uri").is_none(), "{slot:?} has an external {key}");
                }
            }
        }
        assert!(!is_rotor_node("wind_untextured"));
    }

    /// Every shipped model fills 1 unit, stands on the ground and is centred; a
    /// copy of it three times larger and out of place ends up the same.
    #[test]
    fn a_model_keeps_its_size_whatever_the_units_of_its_file() {
        use crate::world3d::fit::{tests::fitted_bounds, tests::resized, ModelFit};
        use crate::world3d::map_size;
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets/models");
        for slot in ORIGINAL_MODELS {
            if slot == ModelSlot::Globe {
                continue;
            }
            let glb = std::fs::read(folder.join(slot.filename())).expect("model");
            let larger = resized(&glb, 3.0, [4.0, -2.0, 7.0]);
            let wanted = match slot {
                ModelSlot::CitySkyline => map_size::CAPITAL,
                ModelSlot::Town => map_size::TOWN,
                ModelSlot::Village => map_size::VILLAGE,
                ModelSlot::Airport => map_size::AIRPORT,
                ModelSlot::Port => map_size::PORT,
                ModelSlot::Pylon => map_size::PYLON,
                ModelSlot::Bridge => map_size::BRIDGE,
                ModelSlot::CargoShip | ModelSlot::CruiseShip | ModelSlot::Tanker => {
                    map_size::CIVIL_SHIP
                }
                ModelSlot::FishingBoat => map_size::FISHING_BOAT,
                ModelSlot::Airliner => map_size::AIRLINER,
                ModelSlot::Carrier => map_size::CARRIER,
                ModelSlot::Frigate => map_size::WARSHIP,
                ModelSlot::Fighter | ModelSlot::FighterEnemy => map_size::FIGHTER,
                ModelSlot::Tank | ModelSlot::TankEnemy => map_size::TANK,
                ModelSlot::Soldier | ModelSlot::SoldierEnemy => map_size::SOLDIER,
                ModelSlot::Drone => map_size::DRONE,
                ModelSlot::Missile => map_size::MISSILE,
                ModelSlot::Globe => unreachable!(),
                ModelSlot::Nuclear
                | ModelSlot::Wind
                | ModelSlot::Solar
                | ModelSlot::Gas
                | ModelSlot::Hydro
                | ModelSlot::Coal
                | ModelSlot::AiDatacenter
                | ModelSlot::Construction => map_size::PLANT,
            };
            for file in [glb, larger] {
                let fit = ModelFit::measure(&file, slot.is_upright()).expect("measured");
                let (min, max) = fitted_bounds(&file, fit);
                let (size, middle) = ((max - min) * wanted, min.midpoint(max));
                let side = if slot.is_upright() {
                    size.y
                } else {
                    size.x.max(size.z)
                };
                assert!((side - wanted).abs() < 1e-3, "{slot:?}: {size}");
                assert!(min.y.abs() < 1e-3, "{slot:?} floats at {}", min.y);
                assert!(middle.x.abs() < 1e-3 && middle.z.abs() < 1e-3, "{slot:?}");
            }
        }
    }

    /// Triangles, parts, pictures and KB allowed to each kind, the same table as
    /// `docs/rules/asset-e-motore.md`.
    fn limits(slot: ModelSlot) -> [usize; 4] {
        match slot {
            ModelSlot::Pylon | ModelSlot::Bridge => [1200, 6, 19, 1100],
            ModelSlot::CargoShip
            | ModelSlot::CruiseShip
            | ModelSlot::Tanker
            | ModelSlot::FishingBoat
            | ModelSlot::Carrier
            | ModelSlot::Frigate => [2000, 9, 27, 1100],
            ModelSlot::Airliner
            | ModelSlot::Fighter
            | ModelSlot::FighterEnemy
            | ModelSlot::Drone => [1000, 6, 19, 650],
            ModelSlot::Missile
            | ModelSlot::Tank
            | ModelSlot::TankEnemy
            | ModelSlot::Soldier
            | ModelSlot::SoldierEnemy => [2000, 6, 18, 1000],
            _ => [4000, 16, 44, 2500],
        }
    }

    #[test]
    fn every_model_stays_within_the_limits_of_its_kind() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/assets/models");
        for slot in ORIGINAL_MODELS {
            let glb = std::fs::read(folder.join(slot.filename())).expect("model");
            let json_len = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
            let doc: serde_json::Value = serde_json::from_slice(&glb[20..20 + json_len]).unwrap();
            let list = |key: &str| doc[key].as_array().cloned().unwrap_or_default();
            let (mut triangles, mut parts) = (0, 0);
            for mesh in list("nodes")
                .iter()
                .filter_map(|node| node["mesh"].as_u64())
            {
                for part in doc["meshes"][mesh as usize]["primitives"]
                    .as_array()
                    .unwrap()
                {
                    let corners = part["indices"].as_u64().expect("indexed mesh") as usize;
                    triangles += doc["accessors"][corners]["count"].as_u64().unwrap() as usize / 3;
                    parts += 1;
                }
            }
            let pictures = list("images");
            let found = [triangles, parts, pictures.len(), glb.len() / 1024];
            let allowed = limits(slot);
            assert!(
                found
                    .iter()
                    .zip(allowed)
                    .all(|(found, limit)| *found <= limit),
                "{slot:?}: triangles, parts, pictures, KB are {found:?}, allowed {allowed:?}"
            );
            for picture in pictures {
                let view = &doc["bufferViews"][picture["bufferView"].as_u64().unwrap() as usize];
                let start = 28 + json_len + view["byteOffset"].as_u64().unwrap_or(0) as usize;
                let png = &glb[start..start + 24];
                assert_eq!(&png[1..4], b"PNG", "{slot:?}");
                for side in [&png[16..20], &png[20..24]] {
                    let side = u32::from_be_bytes(side.try_into().unwrap());
                    assert!(side <= 512, "{slot:?} has a picture of {side} px");
                }
            }
        }
    }

    /// The side is told by the colour, the wear by the picture of the model.
    #[test]
    fn faction_panels_keep_their_worn_picture() {
        let paint = |color| StandardMaterial {
            base_color: color,
            metallic: 0.22,
            ..default()
        };
        let (blue, red) = (Color::srgb(0.22, 0.54, 0.82), Color::srgb(0.76, 0.24, 0.20));
        let picture = Handle::<Image>::Uuid(
            bevy::asset::uuid::Uuid::from_u128(7),
            std::marker::PhantomData,
        );
        let worn = StandardMaterial {
            base_color_texture: Some(picture.clone()),
            ..default()
        };
        for color in [blue, red] {
            let panel = faction_panel(&worn, &paint(color));
            assert_eq!(panel.base_color, color);
            assert_eq!(panel.base_color_texture.as_ref(), Some(&picture));
            // A user model without a picture is painted whole, as before.
            let flat = faction_panel(&StandardMaterial::default(), &paint(color));
            assert_eq!((flat.base_color, flat.metallic), (color, 0.22));
        }
    }

    #[test]
    fn sculpted_hero_meshes_have_valid_geometry_and_normals() {
        for mesh in [
            sculpt::hyperbolic_cooling_tower_mesh(),
            sculpt::reactor_dome_mesh(),
            sculpt::carrier_hull_mesh(),
            sculpt::frigate_hull_mesh(),
            sculpt::cargo_hull_mesh(),
            sculpt::fighter_jet_mesh(),
            sculpt::airliner_mesh(),
            sculpt::mbt_hull_mesh(),
            sculpt::mbt_turret_mesh(),
            sculpt::tactical_missile_mesh(),
            sculpt::tank_shell_mesh(),
            sculpt::cruise_ship_mesh(),
            sculpt::tanker_hull_mesh(),
            sculpt::yacht_hull_mesh(),
            sculpt::arch_hydro_dam_mesh(),
            sculpt::contact_shadow_quad_mesh(),
        ] {
            let pos = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .expect("positions present");
            let norm = mesh
                .attribute(Mesh::ATTRIBUTE_NORMAL)
                .expect("normals present");
            assert!(pos.len() >= 4);
            assert_eq!(pos.len(), norm.len());
        }
    }
}
