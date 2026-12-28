//! Embedded CC0 1.0 sculpted `.glb` catalog + custom-sculpted bespoke 2026
//! heroes (hyperbolic nuclear cooling towers, Nimitz-class angled carrier,
//! curved arch hydro dam) + soft contact shadows + user Blender `.glb` override.
//!
//! Priority for each slot:
//! 1. User Blender override in `<runtime_base_dir>/models/<slot>.glb`
//! 2. Embedded CC0 1.0 `.glb` in `native/src/assets/models/`
//! 3. Bespoke smooth-shaded sculpted mesh (`world3d/sculpt.rs`)

use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI};
use std::path::PathBuf;

use bevy::{prelude::*, world_serialization::WorldInstanceReady};

use crate::economy::PlantKind;
use crate::save::runtime_base_dir;
use crate::world3d::sculpt;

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
}

impl ModelSlot {
    pub const ALL: [Self; 13] = [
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
        }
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
}

impl BlenderModelOverrides {
    pub fn get(&self, slot: ModelSlot) -> Option<&WorldAssetRoot> {
        self.scenes.get(&slot)
    }

    #[allow(dead_code)]
    pub fn loaded_count(&self) -> usize {
        self.scenes.len()
    }
}

/// Embedded CC0 1.0 `.glb` scenes preloaded once at startup (self-contained in
/// the release binary — zero external files required).
#[derive(Resource, Default)]
pub(crate) struct BuiltinGlbCatalog {
    scenes: HashMap<ModelSlot, WorldAssetRoot>,
}

impl BuiltinGlbCatalog {
    pub fn get(&self, slot: ModelSlot) -> Option<&WorldAssetRoot> {
        self.scenes.get(&slot)
    }
}

pub(crate) fn load_builtin_glb_models(
    asset_server: Res<AssetServer>,
    mut catalog: ResMut<BuiltinGlbCatalog>,
) {
    let entries: [(ModelSlot, &str); 9] = [
        (
            ModelSlot::Wind,
            "embedded://geonexus_native/assets/models/wind.glb",
        ),
        (
            ModelSlot::Solar,
            "embedded://geonexus_native/assets/models/solar.glb",
        ),
        (
            ModelSlot::AiDatacenter,
            "embedded://geonexus_native/assets/models/ai_datacenter.glb",
        ),
        (
            ModelSlot::Gas,
            "embedded://geonexus_native/assets/models/gas.glb",
        ),
        (
            ModelSlot::Coal,
            "embedded://geonexus_native/assets/models/coal.glb",
        ),
        (
            ModelSlot::CitySkyline,
            "embedded://geonexus_native/assets/models/city_skyline.glb",
        ),
        (
            ModelSlot::Tank,
            "embedded://geonexus_native/assets/models/tank.glb",
        ),
        (
            ModelSlot::Fighter,
            "embedded://geonexus_native/assets/models/fighter.glb",
        ),
        (
            ModelSlot::Frigate,
            "embedded://geonexus_native/assets/models/frigate.glb",
        ),
    ];
    for (slot, uri) in entries {
        let handle = asset_server.load(GltfAssetLabel::Scene(0).from_asset(uri));
        catalog.scenes.insert(slot, WorldAssetRoot(handle));
    }
}

/// Scans `<runtime_base_dir>/models/` at startup and preloads any present
/// `<slot>.glb` using the registered `"blender"` Bevy asset source.
pub(crate) fn scan_blender_glb_overrides(
    asset_server: Res<AssetServer>,
    mut overrides: ResMut<BlenderModelOverrides>,
) {
    let dir = blender_models_dir();
    if !dir.is_dir() {
        return;
    }
    for slot in ModelSlot::ALL {
        let filename = slot.filename();
        if dir.join(filename).is_file() {
            let uri = format!("{BLENDER_ASSET_SOURCE}://{filename}");
            let handle = asset_server.load(GltfAssetLabel::Scene(0).from_asset(uri));
            overrides.scenes.insert(slot, WorldAssetRoot(handle));
            info!("World3d: loaded Blender override models/{filename}");
        }
    }
}

/// Animation components shared across models, ships, and tactical VFX.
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

/// Marker attached to a wind-turbine GLB wrapper so `WorldInstanceReady` wires
/// live blade rotation onto KayKit's `windturbine_tall_fan` node automatically.
#[derive(Component)]
struct WindGlbRotorSpeed(f32);

/// Shared meshes & PBR materials allocated ONCE at Startup so hundreds of
/// physical 3D miniatures render with near-zero CPU/memory overhead.
#[derive(Resource)]
pub(crate) struct World3dPalette {
    // Sculpted custom meshes
    pub cooling_tower: Handle<Mesh>,
    pub reactor_dome: Handle<Mesh>,
    pub carrier_hull: Handle<Mesh>,
    pub frigate_hull: Handle<Mesh>,
    pub fighter_jet: Handle<Mesh>,
    pub airliner: Handle<Mesh>,
    pub arch_dam: Handle<Mesh>,
    pub contact_shadow_quad: Handle<Mesh>,

    // Primitive detail meshes
    pub unit_cube: Handle<Mesh>,
    pub unit_cyl: Handle<Mesh>,
    pub unit_cone: Handle<Mesh>,
    pub unit_sphere: Handle<Mesh>,
    pub ring_torus: Handle<Mesh>,
    pub thin_torus: Handle<Mesh>,

    // Materials
    pub contact_shadow_mat: Handle<StandardMaterial>,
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
    pub water_cyan: Handle<StandardMaterial>,
    pub steam_white: Handle<StandardMaterial>,
    pub smoke_dark: Handle<StandardMaterial>,
    pub city_window_gold: Handle<StandardMaterial>,
    pub city_window_blackout: Handle<StandardMaterial>,
    pub deck_gray: Handle<StandardMaterial>,
    pub gantry_amber: Handle<StandardMaterial>,
}

pub(crate) fn init_world3d_palette(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let shadow_tex = images.add(sculpt::contact_shadow_image());
    let palette = World3dPalette {
        cooling_tower: meshes.add(sculpt::hyperbolic_cooling_tower_mesh()),
        reactor_dome: meshes.add(sculpt::reactor_dome_mesh()),
        carrier_hull: meshes.add(sculpt::carrier_hull_mesh()),
        frigate_hull: meshes.add(sculpt::frigate_hull_mesh()),
        fighter_jet: meshes.add(sculpt::fighter_jet_mesh()),
        airliner: meshes.add(sculpt::airliner_mesh()),
        arch_dam: meshes.add(sculpt::arch_hydro_dam_mesh()),
        contact_shadow_quad: meshes.add(sculpt::contact_shadow_quad_mesh()),

        unit_cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        unit_cyl: meshes.add(Cylinder::new(0.5, 1.0)),
        unit_cone: meshes.add(Cone::new(0.5, 1.0)),
        unit_sphere: meshes.add(Sphere::new(0.5)),
        // Bevy Torus::new(inner_radius, outer_radius): crisp thin tactical halo rings
        // (NOT solid filled discs!).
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
        concrete: materials.add(StandardMaterial {
            base_color: Color::srgb(0.80, 0.82, 0.84),
            perceptual_roughness: 0.72,
            metallic: 0.08,
            ..default()
        }),
        concrete_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.40, 0.43, 0.48),
            perceptual_roughness: 0.82,
            metallic: 0.14,
            ..default()
        }),
        steel_light: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.91, 0.95),
            perceptual_roughness: 0.32,
            metallic: 0.58,
            ..default()
        }),
        steel_navy: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.41, 0.50),
            perceptual_roughness: 0.40,
            metallic: 0.62,
            ..default()
        }),
        obsidian_ai: materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.11, 0.18),
            perceptual_roughness: 0.25,
            metallic: 0.75,
            ..default()
        }),
        neon_violet: materials.add(StandardMaterial {
            base_color: Color::srgb(0.68, 0.42, 1.0),
            emissive: LinearRgba::rgb(1.45, 0.65, 2.8),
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
            emissive: LinearRgba::rgb(0.35, 1.9, 2.4),
            unlit: true,
            ..default()
        }),
        neon_amber: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.74, 0.22),
            emissive: LinearRgba::rgb(2.2, 1.35, 0.18),
            unlit: true,
            ..default()
        }),
        neon_crimson: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.24, 0.26),
            emissive: LinearRgba::rgb(2.5, 0.25, 0.25),
            unlit: true,
            ..default()
        }),
        water_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.72, 0.88),
            emissive: LinearRgba::rgb(0.10, 0.55, 0.72),
            perceptual_roughness: 0.15,
            metallic: 0.3,
            ..default()
        }),
        steam_white: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.96, 1.0, 0.52),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        smoke_dark: materials.add(StandardMaterial {
            base_color: Color::srgba(0.20, 0.21, 0.25, 0.58),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        city_window_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.84, 0.46),
            emissive: LinearRgba::rgb(1.45, 1.05, 0.34),
            unlit: true,
            ..default()
        }),
        city_window_blackout: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.14, 0.12),
            emissive: LinearRgba::rgb(0.55, 0.12, 0.08),
            unlit: true,
            ..default()
        }),
        deck_gray: materials.add(StandardMaterial {
            base_color: Color::srgb(0.26, 0.30, 0.35),
            perceptual_roughness: 0.62,
            metallic: 0.35,
            ..default()
        }),
        gantry_amber: materials.add(StandardMaterial {
            base_color: Color::srgba(0.98, 0.72, 0.20, 0.82),
            emissive: LinearRgba::rgb(1.5, 0.9, 0.12),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    };
    commands.insert_resource(palette);
}

/// Ensures any `.glb` scene loaded from embedded assets or user Blender files
/// never intercepts map/country clicks, and attaches live blade rotation when
/// loading KayKit's `windturbine_tall.glb`.
fn on_glb_instance_ready(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    meshes: Query<(), With<Mesh3d>>,
    names: Query<&Name>,
    wind_speeds: Query<&WindGlbRotorSpeed>,
    mut commands: Commands,
) {
    let wind_speed = wind_speeds.get(ready.entity).ok().map(|w| w.0);
    for descendant in children.iter_descendants(ready.entity) {
        if meshes.get(descendant).is_ok() {
            commands.entity(descendant).insert(Pickable::IGNORE);
        }
        if let Some(speed) = wind_speed {
            if let Ok(name) = names.get(descendant) {
                if name.as_str().contains("fan") {
                    commands.entity(descendant).insert(SpinningRotor { speed });
                }
            }
        }
    }
}

/// Soft grounded radial contact shadow disc so every 3D miniature sits firmly
/// anchored on the 2.5D terrain instead of looking like it floats.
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
    let Some(scene) = overrides.get(slot) else {
        return false;
    };
    parent
        .spawn((scene.clone(), Pickable::IGNORE))
        .observe(on_glb_instance_ready);
    true
}

/// Spawns a real embedded CC0 `.glb` or bespoke sculpted 3D power plant
/// (respecting any user Blender `.glb` override first).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_plant_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    builtins: &BuiltinGlbCatalog,
    overrides: &BlenderModelOverrides,
    kind: PlantKind,
    under_construction: bool,
    seed: f32,
) {
    spawn_contact_shadow(parent, palette, 1.35);

    if under_construction {
        parent.spawn((
            Mesh3d(palette.ring_torus.clone()),
            MeshMaterial3d(palette.gantry_amber.clone()),
            Transform::from_xyz(0.0, 0.12, 0.0).with_scale(Vec3::new(0.95, 0.55, 0.95)),
            RadarSweep { speed: 1.4 },
            Pickable::IGNORE,
        ));
    }

    let slot = ModelSlot::from_plant_kind(kind);
    if try_attach_blender_override(parent, overrides, slot) {
        return;
    }

    match kind {
        PlantKind::Nuclear => {
            // Bespoke smooth-shaded twin hyperbolic cooling towers + reactor dome + steam.
            parent.spawn((
                Mesh3d(palette.unit_cyl.clone()),
                MeshMaterial3d(palette.concrete_dark.clone()),
                Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::new(1.18, 0.06, 1.18)),
                Pickable::IGNORE,
            ));
            for (x, z, h) in [(-0.27, -0.10, 0.90), (0.27, -0.10, 0.78)] {
                parent.spawn((
                    Mesh3d(palette.cooling_tower.clone()),
                    MeshMaterial3d(palette.concrete.clone()),
                    Transform::from_xyz(x, 0.05, z).with_scale(Vec3::new(0.76, h, 0.76)),
                    Pickable::IGNORE,
                ));
                if !under_construction {
                    parent.spawn((
                        Mesh3d(palette.unit_sphere.clone()),
                        MeshMaterial3d(palette.steam_white.clone()),
                        Transform::from_xyz(x, h + 0.14, z).with_scale(Vec3::splat(0.22)),
                        RisingPuff {
                            base_y: h + 0.10,
                            rise: 0.52,
                            speed: 0.62,
                            phase: seed + x * 2.1,
                        },
                        Pickable::IGNORE,
                    ));
                }
            }
            // Smooth hemispherical containment dome
            parent.spawn((
                Mesh3d(palette.reactor_dome.clone()),
                MeshMaterial3d(palette.steel_light.clone()),
                Transform::from_xyz(0.0, 0.05, 0.28).with_scale(Vec3::splat(0.56)),
                Pickable::IGNORE,
            ));
            // Cherenkov cyan energy ring
            parent.spawn((
                Mesh3d(palette.thin_torus.clone()),
                MeshMaterial3d(palette.neon_cyan.clone()),
                Transform::from_xyz(0.0, 0.14, 0.28).with_scale(Vec3::splat(0.32)),
                PulseGlow {
                    min_scale: 0.29,
                    max_scale: 0.36,
                    speed: 2.2,
                    phase: seed,
                },
                Pickable::IGNORE,
            ));
        }
        PlantKind::Wind => {
            if let Some(scene) = builtins.get(ModelSlot::Wind) {
                let speed = if under_construction { 0.0 } else { 2.7 };
                for (x, z, sc, mult) in [(-0.24, -0.06, 0.54, 1.0), (0.24, 0.14, 0.44, 1.25)] {
                    parent
                        .spawn((
                            scene.clone(),
                            Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(sc)),
                            WindGlbRotorSpeed(speed * mult),
                            Pickable::IGNORE,
                        ))
                        .observe(on_glb_instance_ready);
                }
            }
        }
        PlantKind::Solar => {
            if let Some(scene) = builtins.get(ModelSlot::Solar) {
                for (x, z) in [(-0.26, -0.18), (0.26, -0.18), (-0.26, 0.22), (0.26, 0.22)] {
                    parent
                        .spawn((
                            scene.clone(),
                            Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(0.58)),
                            Pickable::IGNORE,
                        ))
                        .observe(on_glb_instance_ready);
                }
            }
        }
        PlantKind::Gas => {
            if let Some(scene) = builtins.get(ModelSlot::Gas) {
                parent
                    .spawn((
                        scene.clone(),
                        Transform::from_scale(Vec3::splat(0.58)),
                        Pickable::IGNORE,
                    ))
                    .observe(on_glb_instance_ready);
            }
            parent.spawn((
                Mesh3d(palette.unit_sphere.clone()),
                MeshMaterial3d(palette.neon_amber.clone()),
                Transform::from_xyz(0.18, 0.96, -0.10).with_scale(Vec3::splat(0.10)),
                Pickable::IGNORE,
            ));
        }
        PlantKind::Hydro => {
            // Bespoke smooth curved concrete arch dam + shimmering spillway.
            parent.spawn((
                Mesh3d(palette.arch_dam.clone()),
                MeshMaterial3d(palette.concrete.clone()),
                Transform::from_scale(Vec3::splat(1.12)),
                Pickable::IGNORE,
            ));
            parent.spawn((
                Mesh3d(palette.unit_cube.clone()),
                MeshMaterial3d(palette.water_cyan.clone()),
                Transform::from_xyz(0.0, 0.24, 0.06)
                    .with_rotation(Quat::from_rotation_x(0.42))
                    .with_scale(Vec3::new(0.62, 0.48, 0.07)),
                Pickable::IGNORE,
            ));
        }
        PlantKind::Coal => {
            if let Some(scene) = builtins.get(ModelSlot::Coal) {
                parent
                    .spawn((
                        scene.clone(),
                        Transform::from_scale(Vec3::splat(0.62)),
                        Pickable::IGNORE,
                    ))
                    .observe(on_glb_instance_ready);
            }
            if !under_construction {
                parent.spawn((
                    Mesh3d(palette.unit_sphere.clone()),
                    MeshMaterial3d(palette.smoke_dark.clone()),
                    Transform::from_xyz(0.0, 1.12, 0.0).with_scale(Vec3::splat(0.22)),
                    RisingPuff {
                        base_y: 1.08,
                        rise: 0.48,
                        speed: 0.55,
                        phase: seed,
                    },
                    Pickable::IGNORE,
                ));
            }
        }
    }
}

/// Spawns a futuristic Sovereign AI Super-Data Center using KayKit's sculpted
/// sci-fi `basemodule_a.glb` crowned with pulsing violet/cyan neural rings
/// (dims cleanly when placed in Standby!).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_ai_datacenter_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    builtins: &BuiltinGlbCatalog,
    overrides: &BlenderModelOverrides,
    active: bool,
    under_construction: bool,
    seed: f32,
) {
    spawn_contact_shadow(parent, palette, 1.75);

    if under_construction {
        parent.spawn((
            Mesh3d(palette.ring_torus.clone()),
            MeshMaterial3d(palette.gantry_amber.clone()),
            Transform::from_xyz(0.0, 0.16, 0.0).with_scale(Vec3::new(1.05, 0.55, 1.05)),
            RadarSweep { speed: 1.5 },
            Pickable::IGNORE,
        ));
    }

    if try_attach_blender_override(parent, overrides, ModelSlot::AiDatacenter) {
        return;
    }

    if let Some(scene) = builtins.get(ModelSlot::AiDatacenter) {
        parent
            .spawn((
                scene.clone(),
                Transform::from_scale(Vec3::splat(0.52)),
                Pickable::IGNORE,
            ))
            .observe(on_glb_instance_ready);
    } else {
        parent.spawn((
            Mesh3d(palette.unit_cyl.clone()),
            MeshMaterial3d(palette.obsidian_ai.clone()),
            Transform::from_xyz(0.0, 0.20, 0.0).with_scale(Vec3::new(1.10, 0.40, 1.10)),
            Pickable::IGNORE,
        ));
    }

    // Neural spire + pulsing holographic ring (goes dark in Standby!)
    let spire_mat = if active && !under_construction {
        palette.neon_cyan.clone()
    } else {
        palette.neon_violet_dim.clone()
    };
    parent.spawn((
        Mesh3d(palette.unit_cyl.clone()),
        MeshMaterial3d(spire_mat),
        Transform::from_xyz(0.0, 0.68, 0.0).with_scale(Vec3::new(0.14, 0.56, 0.14)),
        Pickable::IGNORE,
    ));
    if active && !under_construction {
        parent.spawn((
            Mesh3d(palette.thin_torus.clone()),
            MeshMaterial3d(palette.neon_violet.clone()),
            Transform::from_xyz(0.0, 0.72, 0.0).with_scale(Vec3::splat(0.62)),
            PulseGlow {
                min_scale: 0.54,
                max_scale: 0.74,
                speed: 2.6,
                phase: seed,
            },
            Pickable::IGNORE,
        ));
    }
}

/// Spawns an illuminated 3D City Skyline using Kenney's sculpted commercial
/// `building_skyscraper_b.glb`, scaling height with GDP and flipping the crown
/// beacon to blackout crimson-amber during grid deficits.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_city_skyline_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    builtins: &BuiltinGlbCatalog,
    overrides: &BlenderModelOverrides,
    height_mult: f32,
    blackout: bool,
) {
    spawn_contact_shadow(parent, palette, 1.25);

    if try_attach_blender_override(parent, overrides, ModelSlot::CitySkyline) {
        return;
    }

    let beacon_mat = if blackout {
        palette.city_window_blackout.clone()
    } else {
        palette.city_window_gold.clone()
    };

    if let Some(scene) = builtins.get(ModelSlot::CitySkyline) {
        let h_main = (0.28 * height_mult).clamp(0.20, 0.38);
        let h_side = h_main * 0.72;
        let h_third = h_main * 0.56;
        parent
            .spawn((
                scene.clone(),
                Transform::from_xyz(0.0, 0.0, 0.0).with_scale(Vec3::new(0.30, h_main, 0.30)),
                Pickable::IGNORE,
            ))
            .observe(on_glb_instance_ready);
        parent
            .spawn((
                scene.clone(),
                Transform::from_xyz(-0.26, 0.0, 0.12)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2))
                    .with_scale(Vec3::new(0.24, h_side, 0.24)),
                Pickable::IGNORE,
            ))
            .observe(on_glb_instance_ready);
        parent
            .spawn((
                scene.clone(),
                Transform::from_xyz(0.24, 0.0, -0.10)
                    .with_rotation(Quat::from_rotation_y(PI))
                    .with_scale(Vec3::new(0.20, h_third, 0.20)),
                Pickable::IGNORE,
            ))
            .observe(on_glb_instance_ready);
        // Subtle illuminated rooftop aviation beacon (gold normally, dark red on blackout)
        parent.spawn((
            Mesh3d(palette.unit_sphere.clone()),
            MeshMaterial3d(beacon_mat),
            Transform::from_xyz(0.0, h_main * 4.55, 0.0).with_scale(Vec3::splat(0.08)),
            Pickable::IGNORE,
        ));
    }
}

/// Spawns a bespoke sculpted Nimitz-class Aircraft Carrier (with angled flight
/// deck, island bridge, spinning radar, and parked jets) or Kenney's sculpted
/// modern Patrol Frigate `.glb`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_warship_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    _builtins: &BuiltinGlbCatalog,
    overrides: &BlenderModelOverrides,
    is_carrier: bool,
    alert_color: Option<Handle<StandardMaterial>>,
) {
    spawn_contact_shadow(parent, palette, if is_carrier { 1.85 } else { 1.35 });

    let slot = if is_carrier {
        ModelSlot::Carrier
    } else {
        ModelSlot::Frigate
    };
    if let Some(ring_mat) = alert_color {
        parent.spawn((
            Mesh3d(palette.thin_torus.clone()),
            MeshMaterial3d(ring_mat),
            Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::splat(1.18)),
            PulseGlow {
                min_scale: 0.96,
                max_scale: 1.40,
                speed: 2.8,
                phase: 0.0,
            },
            Pickable::IGNORE,
        ));
    }

    if try_attach_blender_override(parent, overrides, slot) {
        return;
    }

    if is_carrier {
        // Bespoke sculpted Nimitz-class flared hull + angled flight deck
        parent.spawn((
            Mesh3d(palette.carrier_hull.clone()),
            MeshMaterial3d(palette.steel_navy.clone()),
            Transform::from_scale(Vec3::splat(1.12)),
            Pickable::IGNORE,
        ));
        // Dark asphalt flight deck overlay
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.deck_gray.clone()),
            Transform::from_xyz(-0.02, 0.255, -0.02).with_scale(Vec3::new(0.44, 0.025, 1.32)),
            Pickable::IGNORE,
        ));
        // Angled runway catapult stripe
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.neon_amber.clone()),
            Transform::from_xyz(-0.06, 0.272, -0.04)
                .with_rotation(Quat::from_rotation_y(0.11))
                .with_scale(Vec3::new(0.035, 0.012, 1.12)),
            Pickable::IGNORE,
        ));
        // Starboard island superstructure + rotating radar dish
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.steel_light.clone()),
            Transform::from_xyz(0.18, 0.40, 0.10).with_scale(Vec3::new(0.11, 0.28, 0.30)),
            Pickable::IGNORE,
        ));
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.neon_cyan.clone()),
            Transform::from_xyz(0.18, 0.58, 0.10).with_scale(Vec3::new(0.18, 0.04, 0.05)),
            RadarSweep { speed: 2.4 },
            Pickable::IGNORE,
        ));
        // Two parked carrier jets ready on the flight deck
        for z in [-0.30, 0.28] {
            parent.spawn((
                Mesh3d(palette.unit_cone.clone()),
                MeshMaterial3d(palette.steel_light.clone()),
                Transform::from_xyz(-0.10, 0.29, z)
                    .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
                    .with_scale(Vec3::new(0.12, 0.22, 0.06)),
                Pickable::IGNORE,
            ));
        }
    } else {
        // Bespoke sculpted modern stealth Guided-Missile Frigate (replaces cruise liner).
        parent.spawn((
            Mesh3d(palette.frigate_hull.clone()),
            MeshMaterial3d(palette.steel_navy.clone()),
            Transform::from_scale(Vec3::splat(1.05)),
            Pickable::IGNORE,
        ));
        // Stealth bridge superstructure + rotating mast radar
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.steel_light.clone()),
            Transform::from_xyz(0.0, 0.24, -0.02).with_scale(Vec3::new(0.14, 0.16, 0.30)),
            Pickable::IGNORE,
        ));
        parent.spawn((
            Mesh3d(palette.unit_cube.clone()),
            MeshMaterial3d(palette.neon_cyan.clone()),
            Transform::from_xyz(0.0, 0.37, -0.04).with_scale(Vec3::new(0.14, 0.03, 0.04)),
            RadarSweep { speed: 2.8 },
            Pickable::IGNORE,
        ));
    }
}

/// Spawns a bespoke sculpted 5th-gen Stealth Fighter Jet (nose along `-Z`) with
/// subtle afterburner glow (respects any user Blender `fighter.glb` override).
pub(crate) fn spawn_fighter_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    _builtins: &BuiltinGlbCatalog,
    overrides: &BlenderModelOverrides,
    friendly: bool,
) {
    if try_attach_blender_override(parent, overrides, ModelSlot::Fighter) {
        return;
    }

    let glow_mat = if friendly {
        palette.neon_cyan.clone()
    } else {
        palette.neon_amber.clone()
    };

    parent.spawn((
        Mesh3d(palette.fighter_jet.clone()),
        MeshMaterial3d(palette.steel_navy.clone()),
        Transform::from_scale(Vec3::splat(1.05)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_sphere.clone()),
        MeshMaterial3d(glow_mat),
        Transform::from_xyz(0.0, 0.05, 0.47).with_scale(Vec3::new(0.07, 0.07, 0.16)),
        Pickable::IGNORE,
    ));
}

/// Spawns a sleek sculpted commercial jet Airliner (nose along `-Z`) for civil
/// trade airways (never reuses a sci-fi space racer or military fighter).
pub(crate) fn spawn_airliner_children(parent: &mut ChildSpawnerCommands, palette: &World3dPalette) {
    parent.spawn((
        Mesh3d(palette.airliner.clone()),
        MeshMaterial3d(palette.steel_light.clone()),
        Transform::from_scale(Vec3::splat(0.95)),
        Pickable::IGNORE,
    ));
    parent.spawn((
        Mesh3d(palette.unit_sphere.clone()),
        MeshMaterial3d(palette.neon_cyan.clone()),
        Transform::from_xyz(0.0, 0.06, -0.10).with_scale(Vec3::splat(0.05)),
        Pickable::IGNORE,
    ));
}

/// Spawns a well-proportioned 3D armored tank division with subtle tactical ring.
pub(crate) fn spawn_tank_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    builtins: &BuiltinGlbCatalog,
    overrides: &BlenderModelOverrides,
    friendly: bool,
) {
    spawn_contact_shadow(parent, palette, 1.05);

    if try_attach_blender_override(parent, overrides, ModelSlot::Tank) {
        return;
    }

    let badge = if friendly {
        palette.neon_cyan.clone()
    } else {
        palette.neon_crimson.clone()
    };

    if let Some(scene) = builtins.get(ModelSlot::Tank) {
        // Refined tactical miniature scale (~0.82u instead of Godzilla-sized 1.40u).
        parent.spawn((
            Mesh3d(palette.thin_torus.clone()),
            MeshMaterial3d(badge),
            Transform::from_xyz(0.0, 0.03, 0.0).with_scale(Vec3::splat(0.66)),
            Pickable::IGNORE,
        ));
        parent
            .spawn((
                scene.clone(),
                Transform::from_xyz(0.0, 0.03, 0.0)
                    .with_rotation(Quat::from_rotation_y(FRAC_PI_2))
                    .with_scale(Vec3::splat(0.048)),
                Pickable::IGNORE,
            ))
            .observe(on_glb_instance_ready);
    }
}

/// Cargo ship on the 2.5D flat map (uses embedded Kenney `ship_cargo_a.glb`,
/// or user Blender `cargo_ship.glb` override) with soft water contact shadow.
pub(crate) fn spawn_flat_cargo_children(
    parent: &mut ChildSpawnerCommands,
    palette: &World3dPalette,
    overrides: &BlenderModelOverrides,
    kenney_scene: Option<&WorldAssetRoot>,
) {
    spawn_contact_shadow(parent, palette, 1.40);

    if try_attach_blender_override(parent, overrides, ModelSlot::CargoShip) {
        return;
    }
    if let Some(scene) = kenney_scene {
        parent
            .spawn((
                scene.clone(),
                Transform::from_rotation(Quat::from_rotation_y(PI)).with_scale(Vec3::splat(0.070)),
                Pickable::IGNORE,
            ))
            .observe(on_glb_instance_ready);
        return;
    }
    parent.spawn((
        Mesh3d(palette.unit_cube.clone()),
        MeshMaterial3d(palette.steel_navy.clone()),
        Transform::from_xyz(0.0, 0.10, 0.0).with_scale(Vec3::new(0.28, 0.16, 0.92)),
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

    #[test]
    fn sculpted_hero_meshes_have_valid_geometry_and_normals() {
        for mesh in [
            sculpt::hyperbolic_cooling_tower_mesh(),
            sculpt::reactor_dome_mesh(),
            sculpt::carrier_hull_mesh(),
            sculpt::frigate_hull_mesh(),
            sculpt::fighter_jet_mesh(),
            sculpt::airliner_mesh(),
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
