use std::hash::{DefaultHasher, Hash, Hasher};

#[cfg(test)]
use bevy::mesh::VertexAttributeValues;
use bevy::{
    asset::RenderAssetUsages,
    gltf::GltfAssetLabel,
    mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{Material, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, Extent3d, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
};
use geo::Coord;

use crate::{
    countries::{
        lat_lon_to_vec3, load_countries, ribbon_mesh_from_segments, CountryShape, GlobeSurface,
        MapSurface,
    },
    economy::{NationEconomy, PlantInfo, PlantKind},
    game::{GameSet, GlobePresentation, MapView, PlayPhase},
    map::{fbm_wrap, hash2i, ridged_wrap, BIOME_PATCHES, MOUNTAIN_BELTS},
    picking::{HoveredPlantMarker, Ocean},
};

pub const GLOBE_RADIUS: f32 = 2.0;
// Wider than the old flat 1.025 shell: the Fresnel falloff needs annulus
// width outside the ocean limb to read as a halo instead of a 1px rim.
pub const ATMOSPHERE_RADIUS: f32 = GLOBE_RADIUS * 1.065;
// Thin warm inner rim (war-room brass) just outside the ocean limb.
pub const ATMOSPHERE_INNER_RADIUS: f32 = GLOBE_RADIUS * 1.028;
pub const GRATICULE_RADIUS: f32 = GLOBE_RADIUS + 0.004;
pub const GRATICULE_MERIDIANS: usize = 24;
pub const GRATICULE_PARALLELS: [f32; 11] = [
    -75.0, -60.0, -45.0, -30.0, -15.0, 0.0, 15.0, 30.0, 45.0, 60.0, 75.0,
];
pub const GRATICULE_STEPS_PER_CIRCLE: usize = 72;
// Half-width of the triangulated graticule ribbon (same construction as the
// country borders): total width ~0.0032 on R=2, vs. the old 1px LineList.
pub const GRATICULE_HALF_WIDTH: f32 = 0.0016;
// Equirectangular globe textures (ocean cartography + neutral land relief).
pub const GLOBE_TEXTURE_W: u32 = 1024;
pub const GLOBE_TEXTURE_H: u32 = 512;
// Ocean latitude gradient (sRGB anchors): lighter at the equator,
// oceanDeep #182430 at mid-latitudes, darker at the poles.
const OCEAN_EQUATOR: (u8, u8, u8) = (29, 47, 63); // #1d2f3f
const OCEAN_BASE: (u8, u8, u8) = (24, 36, 48); // #182430
const OCEAN_POLE: (u8, u8, u8) = (18, 28, 38); // #121c26
pub const STAR_COUNT: usize = 600;
pub const STAR_RADIUS: f32 = 40.0;
pub const STAR_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
pub(crate) const BLUE_MARBLE_URI: &str =
    "embedded://geonexus_native/assets/earth/blue_marble_5400x2700_bc7.ktx2";
pub(crate) const GLOBE_OCEAN_URI: &str =
    "embedded://geonexus_native/assets/earth/globe_ocean_artcraft.png";

// Plant markers (#69): compact, well-proportioned miniature pins seated flush
// on the globe shell (tagged GlobeSurface so they never leak onto the 2D map),
// placed at explicit player-chosen coordinates or verified interior land sites
// (never in concentric circles over water).
pub const PLANT_MARKER_RADIUS: f32 = GLOBE_RADIUS + 0.022;
const PLANTS_PER_RING: usize = 8;
const PLANT_MARKER_BASE_RADIUS_DEG: f32 = 0.65;
const PLANT_MARKER_RING_STEP_DEG: f32 = 0.55;
const PLANT_MARKER_MAX_LAT: f32 = 80.0;

pub struct GlobePlugin;

/// Decorative globe surfaces toggled by the graphics quality profile
/// (hidden in `Prestazioni Max`, composed with view visibility in `view.rs`).
#[derive(Component)]
pub(crate) struct AtmosphereSurface;

#[derive(Component)]
pub(crate) struct StarsSurface;

/// Shared equirectangular textures loaded once at startup. `relief` is baked
/// procedurally and multiplied over political fills; `ocean` is the smooth
/// ArtCraft latitude gradient used by the custom water shader.
#[derive(Resource)]
pub(crate) struct GlobeTextures {
    pub(crate) ocean: Handle<Image>,
    pub(crate) relief: Handle<Image>,
}

/// Mesh/material pairs swapped on the ocean entity by
/// `sync_globe_presentation` when the dock toggles Politica/Geografica.
#[derive(Resource)]
pub(crate) struct GlobePresentationAssets {
    pub(crate) political_mesh: Handle<Mesh>,
    pub(crate) political_material: Handle<crate::water::OceanWaterMaterial>,
    pub(crate) geographic_mesh: Handle<Mesh>,
    pub(crate) geographic_material: Handle<crate::water::OceanWaterMaterial>,
}

/// Atmosphere rim alphas (#53): far framing (whole disc, camera ~6-7) uses
/// the tuned values; close framing (regional zoom ~3.2) fades both rims so
/// the halo does not overwhelm the surface being inspected.
pub(crate) const ATMOSPHERE_FAR_DISTANCE: f32 = 6.0;
pub(crate) const ATMOSPHERE_CLOSE_DISTANCE: f32 = 3.2;
pub(crate) const ATMOSPHERE_COLD_ALPHA_FAR: f32 = 0.14;
pub(crate) const ATMOSPHERE_COLD_ALPHA_CLOSE: f32 = 0.09;
pub(crate) const ATMOSPHERE_BRASS_ALPHA_FAR: f32 = 0.03;
pub(crate) const ATMOSPHERE_BRASS_ALPHA_CLOSE: f32 = 0.015;

/// `(cold, brass)` peak limb alphas at a camera->origin distance, linearly
/// interpolated between the close and far anchors and clamped outside them.
pub(crate) fn atmosphere_alphas_at_distance(distance: f32) -> (f32, f32) {
    if !distance.is_finite() || distance >= ATMOSPHERE_FAR_DISTANCE {
        return (ATMOSPHERE_COLD_ALPHA_FAR, ATMOSPHERE_BRASS_ALPHA_FAR);
    }
    if distance <= ATMOSPHERE_CLOSE_DISTANCE {
        return (ATMOSPHERE_COLD_ALPHA_CLOSE, ATMOSPHERE_BRASS_ALPHA_CLOSE);
    }
    let t = (distance - ATMOSPHERE_CLOSE_DISTANCE)
        / (ATMOSPHERE_FAR_DISTANCE - ATMOSPHERE_CLOSE_DISTANCE);
    let lerp = |close: f32, far: f32| close + (far - close) * t;
    (
        lerp(ATMOSPHERE_COLD_ALPHA_CLOSE, ATMOSPHERE_COLD_ALPHA_FAR),
        lerp(ATMOSPHERE_BRASS_ALPHA_CLOSE, ATMOSPHERE_BRASS_ALPHA_FAR),
    )
}

/// Applies `atmosphere_alphas_at_distance` to the two atmosphere shells each
/// frame the camera moves; materials are per-entity so writes are isolated.
fn sync_atmosphere_alphas(
    cameras: Query<&GlobalTransform, With<Camera>>,
    atmospheres: Query<(&Name, &MeshMaterial3d<AtmosphereMaterial>)>,
    mut materials: ResMut<Assets<AtmosphereMaterial>>,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let (cold, brass) = atmosphere_alphas_at_distance(camera.translation().length());
    for (name, material) in &atmospheres {
        let alpha = if name.as_str() == "AtmosphereBrass" {
            brass
        } else {
            cold
        };
        if let Some(mut material) = materials.get_mut(&material.0) {
            if (material.color.alpha - alpha).abs() > 0.001 {
                material.color.alpha = alpha;
            }
        }
    }
}

impl Plugin for GlobePlugin {
    fn build(&self, app: &mut App) {
        // Embed the WGSL source in the binary: no assets folder needed at runtime.
        bevy::asset::embedded_asset!(app, "shaders/atmosphere.wgsl");
        bevy::asset::embedded_asset!(app, "assets/earth/blue_marble_5400x2700_bc7.ktx2");
        bevy::asset::embedded_asset!(app, "assets/earth/globe_ocean_artcraft.png");
        app.add_plugins(MaterialPlugin::<AtmosphereMaterial>::default());
        app.init_resource::<GlobePresentation>();
        app.init_resource::<PlantMarkerLayer>();
        app.add_systems(
            Startup,
            (setup_globe_textures, spawn_globe, setup_plant_marker_assets).chain(),
        )
        .add_systems(
            Update,
            (
                sync_plant_markers
                    .in_set(GameSet::SyncWorld)
                    .after(sync_player_plants),
                sync_globe_presentation,
                sync_atmosphere_alphas,
                emphasize_hovered_plant_marker,
            ),
        );
    }
}

/// Custom Fresnel atmosphere material (see `assets/shaders/atmosphere.wgsl`).
/// `color.a` is the peak limb alpha; the rim falloff (`pow(..., 3.0)`) is
/// hardcoded in the shader — no extra uniform plumbing for one constant.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AtmosphereMaterial {
    #[uniform(0)]
    pub(crate) color: LinearRgba,
}

impl Material for AtmosphereMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://geonexus_native/shaders/atmosphere.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // BackSide-only halo (far inner shell), no depth writes: the opaque
        // ocean occludes the shell over the disc, leaving the limb annulus.
        descriptor.primitive.cull_mode = Some(Face::Front);
        if let Some(depth_stencil) = descriptor.depth_stencil.as_mut() {
            depth_stencil.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

/// NASA Blue Marble shared by the satellite globe and map: BC7 with a full mip
/// chain (#110), trilinear and anisotropic, kept only in video memory.
pub(crate) fn load_blue_marble(asset_server: &AssetServer) -> Handle<Image> {
    asset_server
        .load_builder()
        .with_settings::<bevy::image::ImageLoaderSettings>(|settings| {
            settings.asset_usage = RenderAssetUsages::RENDER_WORLD;
            settings.sampler =
                bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
                    address_mode_u: bevy::image::ImageAddressMode::Repeat,
                    mag_filter: bevy::image::ImageFilterMode::Linear,
                    min_filter: bevy::image::ImageFilterMode::Linear,
                    mipmap_filter: bevy::image::ImageFilterMode::Linear,
                    anisotropy_clamp: 8,
                    ..default()
                });
        })
        .load(BLUE_MARBLE_URI)
}

/// Loads the ArtCraft ocean and bakes the equirectangular relief before the
/// globe/country startup systems consume the handles.
pub(crate) fn setup_globe_textures(world: &mut World) {
    let countries = load_countries().unwrap_or_else(|err| {
        error!("Failed to load globe countries: {err}");
        Vec::new()
    });
    let ocean = world
        .resource::<AssetServer>()
        .load_builder()
        .with_settings::<bevy::image::ImageLoaderSettings>(|settings| {
            settings.is_srgb = true;
            settings.sampler =
                bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
                    address_mode_u: bevy::image::ImageAddressMode::Repeat,
                    ..default()
                });
        })
        .load(GLOBE_OCEAN_URI);
    let (_, relief) = generate_globe_textures(
        &countries,
        GLOBE_TEXTURE_W as usize,
        GLOBE_TEXTURE_H as usize,
    );
    let relief = world.resource_mut::<Assets<Image>>().add(relief);
    world.insert_resource(GlobeTextures { ocean, relief });
}

#[allow(clippy::too_many_arguments)]
fn spawn_globe(
    mut commands: Commands,
    textures: Res<GlobeTextures>,
    water_shared: Res<crate::water::WaterSharedTextures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut water_materials: ResMut<Assets<crate::water::OceanWaterMaterial>>,
    mut atmosphere_materials: ResMut<Assets<AtmosphereMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let globe_mesh = asset_server.load(
        GltfAssetLabel::Primitive {
            mesh: 0,
            primitive: 0,
        }
        .from_asset(
            crate::world3d::models::model_asset_uri(crate::world3d::models::ModelSlot::Globe)
                .expect("the authored globe GLB must be embedded"),
        ),
    );
    let political_mesh = globe_mesh.clone();
    let political_material = water_materials.add(crate::water::make_ocean_material(
        textures.ocean.clone(),
        water_shared.globe_coast_mask.clone(),
        water_shared.globe_wave_normal.clone(),
        true,
        false,
    ));
    let geographic_mesh = globe_mesh;
    let blue_marble_tex = load_blue_marble(&asset_server);
    let geographic_material = water_materials.add(crate::water::make_ocean_material(
        blue_marble_tex,
        water_shared.globe_coast_mask.clone(),
        water_shared.globe_wave_normal.clone(),
        true,
        true,
    ));
    commands.insert_resource(GlobePresentationAssets {
        political_mesh: political_mesh.clone(),
        political_material: political_material.clone(),
        geographic_mesh,
        geographic_material,
    });

    commands.spawn((
        Name::new("Ocean"),
        Ocean,
        GlobeSurface,
        Mesh3d(political_mesh),
        MeshMaterial3d(political_material),
    ));

    // Fresnel rim halo (BackSide shell, flipped normals in the shader):
    // alpha peaks on the limb annulus and fades inward; the opaque ocean
    // occludes the shell over the disc. Same rgb as the old flat shell;
    // alpha 0.65 is the peak scale the shader multiplies the rim by.
    commands.spawn((
        Name::new("Atmosphere"),
        AtmosphereSurface,
        GlobeSurface,
        Pickable::IGNORE,
        Mesh3d(meshes.add(Sphere::new(ATMOSPHERE_RADIUS).mesh().uv(128, 64))),
        MeshMaterial3d(
            atmosphere_materials.add(AtmosphereMaterial {
                color: Color::srgba(
                    125.0 / 255.0,
                    156.0 / 255.0,
                    181.0 / 255.0,
                    ATMOSPHERE_COLD_ALPHA_FAR,
                )
                .to_linear(),
            }),
        ),
    ));

    // Thin warm limb glow matching the brass accent of the war-room shell.
    commands.spawn((
        Name::new("AtmosphereBrass"),
        AtmosphereSurface,
        GlobeSurface,
        Pickable::IGNORE,
        Mesh3d(meshes.add(Sphere::new(ATMOSPHERE_INNER_RADIUS).mesh().uv(128, 64))),
        MeshMaterial3d(
            atmosphere_materials.add(AtmosphereMaterial {
                color: Color::srgba(
                    200.0 / 255.0,
                    174.0 / 255.0,
                    116.0 / 255.0,
                    ATMOSPHERE_BRASS_ALPHA_FAR,
                )
                .to_linear(),
            }),
        ),
    ));

    commands.spawn((
        Name::new("Graticule"),
        GlobeSurface,
        Pickable::IGNORE,
        Mesh3d(meshes.add(ribbon_mesh_from_segments(
            &graticule_segments(),
            GRATICULE_RADIUS,
            GRATICULE_HALF_WIDTH,
        ))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(170.0 / 255.0, 190.0 / 255.0, 206.0 / 255.0, 0.10),
            metallic: 0.0,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
    ));

    commands.spawn((
        Name::new("Stars"),
        StarsSurface,
        Pickable::IGNORE,
        Mesh3d(meshes.add(points_mesh(&star_points()))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.85, 0.90, 1.0),
            metallic: 0.0,
            unlit: true,
            fog_enabled: false,
            ..default()
        })),
    ));

    commands.spawn((
        Name::new("Sun"),
        crate::hdri::SceneSun,
        DirectionalLight {
            illuminance: crate::hdri::GLOBE_SUN_LUX,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(4.0, 6.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[allow(clippy::type_complexity)]
fn sync_globe_presentation(
    presentation: Res<GlobePresentation>,
    assets: Res<GlobePresentationAssets>,
    mut ocean: Query<
        (
            &mut Mesh3d,
            &mut MeshMaterial3d<crate::water::OceanWaterMaterial>,
        ),
        (With<Ocean>, With<GlobeSurface>, Without<MapSurface>),
    >,
) {
    if !presentation.is_changed() {
        return;
    }

    let (mesh, material) = match *presentation {
        GlobePresentation::Political => (&assets.political_mesh, &assets.political_material),
        GlobePresentation::Geographic => (&assets.geographic_mesh, &assets.geographic_material),
    };
    for (mut current_mesh, mut current_material) in &mut ocean {
        current_mesh.0 = mesh.clone();
        current_material.0 = material.clone();
    }
}

fn ring_segments(points: &[Vec3]) -> Vec<(Vec3, Vec3)> {
    let mut segments: Vec<(Vec3, Vec3)> = points.windows(2).map(|w| (w[0], w[1])).collect();
    if let (Some(first), Some(last)) = (points.first(), points.last()) {
        segments.push((*last, *first));
    }
    segments
}

fn meridian_segments() -> Vec<(Vec3, Vec3)> {
    let half = GRATICULE_STEPS_PER_CIRCLE / 2;
    let mut segments = Vec::with_capacity(GRATICULE_MERIDIANS * GRATICULE_STEPS_PER_CIRCLE);
    for meridian in 0..GRATICULE_MERIDIANS {
        let lon = -180.0 + 360.0 * meridian as f32 / GRATICULE_MERIDIANS as f32;
        let mut points = Vec::with_capacity(GRATICULE_STEPS_PER_CIRCLE);
        for step in 0..=half {
            let lat = -90.0 + 180.0 * step as f32 / half as f32;
            points.push(lat_lon_to_vec3(lat, lon, GRATICULE_RADIUS));
        }
        for step in (1..half).rev() {
            let lat = -90.0 + 180.0 * step as f32 / half as f32;
            points.push(lat_lon_to_vec3(lat, lon + 180.0, GRATICULE_RADIUS));
        }
        segments.extend(ring_segments(&points));
    }
    segments
}

fn parallel_segments() -> Vec<(Vec3, Vec3)> {
    let mut segments = Vec::with_capacity(GRATICULE_PARALLELS.len() * GRATICULE_STEPS_PER_CIRCLE);
    for lat in GRATICULE_PARALLELS {
        let points: Vec<Vec3> = (0..GRATICULE_STEPS_PER_CIRCLE)
            .map(|step| {
                let lon = -180.0 + 360.0 * step as f32 / GRATICULE_STEPS_PER_CIRCLE as f32;
                lat_lon_to_vec3(lat, lon, GRATICULE_RADIUS)
            })
            .collect();
        segments.extend(ring_segments(&points));
    }
    segments
}

/// sRGB ocean gradient at `abs_lat_deg` (0 = equator, 45 = oceanDeep
/// anchor, 90 = pole).
fn ocean_srgb_at_abs_latitude(abs_lat_deg: f32) -> [f32; 3] {
    let lat = abs_lat_deg.clamp(0.0, 90.0);
    let (from, to, t) = if lat <= 45.0 {
        (OCEAN_EQUATOR, OCEAN_BASE, lat / 45.0)
    } else {
        (OCEAN_BASE, OCEAN_POLE, (lat - 45.0) / 45.0)
    };
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) / 255.0;
    [
        channel(from.0, to.0),
        channel(from.1, to.1),
        channel(from.2, to.2),
    ]
}

/// Linear RGBA for the ocean gradient at `abs_lat_deg`: consumed by the
/// political ocean mesh vertex colours (and asserted by the gradient test);
/// the baked texture consumes the sRGB helper above instead.
#[cfg(test)]
fn ocean_color_at_abs_latitude(abs_lat_deg: f32) -> [f32; 4] {
    let c = ocean_srgb_at_abs_latitude(abs_lat_deg);
    let linear = Color::srgb(c[0], c[1], c[2]).to_linear();
    [linear.red, linear.green, linear.blue, 1.0]
}

/// Custom UV sphere aligned with `lat_lon_to_vec3` and the equirectangular
/// textures: u = (lon + 180) / 360, v = (90 - lat) / 180, seam at the
/// antimeridian (duplicate columns). Faces outward.
#[cfg(test)]
fn uv_sphere_mesh(radius: f32, lon_segments: u32, lat_segments: u32) -> Mesh {
    let lon_segments = lon_segments.max(3);
    let lat_segments = lat_segments.max(2);
    let cols = lon_segments as usize + 1;
    let rows = lat_segments as usize + 1;
    let mut positions = Vec::with_capacity(cols * rows);
    let mut normals = Vec::with_capacity(cols * rows);
    let mut uvs = Vec::with_capacity(cols * rows);
    for row in 0..rows {
        let v = row as f32 / lat_segments as f32;
        let lat = 90.0 - 180.0 * v;
        for col in 0..cols {
            let u = col as f32 / lon_segments as f32;
            let lon = -180.0 + 360.0 * u;
            let point = lat_lon_to_vec3(lat, lon, radius);
            positions.push(point.to_array());
            normals.push(point.normalize_or_zero().to_array());
            uvs.push([u, v]);
        }
    }
    let mut indices: Vec<u32> =
        Vec::with_capacity(lon_segments as usize * lat_segments as usize * 6);
    for row in 0..lat_segments as usize {
        for col in 0..lon_segments as usize {
            let k1 = (row * cols + col) as u32;
            let k2 = ((row + 1) * cols + col) as u32;
            if row != 0 {
                indices.extend([k1, k2, k1 + 1]);
            }
            if row + 1 != lat_segments as usize {
                indices.extend([k1 + 1, k2, k2 + 1]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(bevy::mesh::Indices::U32(indices))
}

#[cfg(test)]
fn ocean_mesh() -> Mesh {
    uv_sphere_mesh(GLOBE_RADIUS, 128, 64)
}

/// Political-mode ocean mesh: same UV sphere plus per-vertex latitude
/// gradient colours. The political material is textureless white and relies
/// on vertex COLOR (see `spawn_globe`); without this attribute the swapped
/// ocean renders white once `sync_globe_presentation` is active.
#[cfg(test)]
fn political_ocean_mesh() -> Mesh {
    let mut mesh = ocean_mesh();
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION).cloned()
    else {
        unreachable!("uv_sphere_mesh must provide Float32x3 positions");
    };
    let colors: Vec<[f32; 4]> = positions
        .iter()
        .map(|position| {
            let sin_lat = (position[1] / GLOBE_RADIUS).clamp(-1.0, 1.0);
            ocean_color_at_abs_latitude(sin_lat.asin().to_degrees().abs())
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

/// Remap the UV sphere onto the game's +Y/equirectangular convention:
/// U=0/1 at ±180°, U=0.5 at Greenwich, and V=0 at the north pole.
#[cfg(test)]
fn geographic_globe_mesh() -> Mesh {
    let mut mesh = Sphere::new(GLOBE_RADIUS).mesh().uv(128, 64);
    let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0) else {
        unreachable!("Bevy's UV sphere must provide Float32x2 UV coordinates");
    };

    let positions: Vec<[f32; 3]> = uvs
        .iter()
        .map(|uv| {
            let latitude = 90.0 - 180.0 * uv[1];
            let longitude = 360.0 * uv[0] - 180.0;
            lat_lon_to_vec3(latitude, longitude, GLOBE_RADIUS).to_array()
        })
        .collect();
    let normals: Vec<[f32; 3]> = positions
        .iter()
        .map(|position| Vec3::from_array(*position).normalize_or_zero().to_array())
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh
}

pub fn graticule_segments() -> Vec<(Vec3, Vec3)> {
    let mut segments = meridian_segments();
    segments.extend(parallel_segments());
    segments
}

// ============================================================================
// PROCEDURAL GLOBE TEXTURES — equirectangular companion to `map.rs` terrain:
// same mountain belts / biome patches / noise, baked into two 1024x512 maps:
// - ocean: latitude gradient + bathymetry shelves + subtle sea noise;
// - relief: neutral grayscale hillshade multiplied over nation political fills
//   so shading/relief reads without washing out political hues.
// ============================================================================

/// Scanline even-odd land mask at equirectangular resolution, from all
/// country rings (exteriors + holes). Row 0 = north, column 0 = lon -180.
pub(crate) fn rasterize_land_equirect_pub(
    countries: &[CountryShape],
    tw: usize,
    th: usize,
) -> Vec<bool> {
    rasterize_land_equirect(countries, tw, th)
}

fn rasterize_land_equirect(countries: &[CountryShape], tw: usize, th: usize) -> Vec<bool> {
    let row_of_lat = |lat: f64| (((90.0 - lat) / 180.0) * th as f64 - 0.5).round() as i64;
    let mut row_edges: Vec<Vec<(f64, f64, f64, f64)>> = vec![Vec::new(); th];
    let mut push_ring = |ring: &[Coord<f64>]| {
        if ring.len() < 3 {
            return;
        }
        let mut pairs: Vec<(Coord<f64>, Coord<f64>)> =
            ring.windows(2).map(|w| (w[0], w[1])).collect();
        if let (Some(first), Some(last)) = (ring.first(), ring.last()) {
            if first != last {
                pairs.push((*last, *first));
            }
        }
        for (a, b) in pairs {
            if (b.y - a.y).abs() < 1e-12 {
                continue;
            }
            let (r1, r2) = (row_of_lat(a.y), row_of_lat(b.y));
            let lo = r1.min(r2).max(0);
            let hi = r2.max(r1).min(th as i64 - 1);
            for row in lo..=hi {
                row_edges[row as usize].push((a.x, a.y, b.x, b.y));
            }
        }
    };
    for country in countries {
        for polygon in &country.polygons {
            push_ring(&polygon.exterior().0);
            for interior in polygon.interiors() {
                push_ring(&interior.0);
            }
        }
    }

    let mut land = vec![false; tw * th];
    for (py, edges) in row_edges.iter().enumerate() {
        if edges.is_empty() {
            continue;
        }
        let lat = 90.0 - (py as f64 + 0.5) / th as f64 * 180.0;
        let mut xs: Vec<f64> = Vec::with_capacity(edges.len());
        for &(x1, lat1, x2, lat2) in edges {
            if (lat2 - lat1).abs() < 1e-12 {
                continue;
            }
            let t = (lat - lat1) / (lat2 - lat1);
            if (0.0..=1.0).contains(&t) {
                xs.push(x1 + t * (x2 - x1));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        for span in xs.as_chunks::<2>().0 {
            for shift in [-360.0, 0.0, 360.0] {
                let a = (span[0] + shift).max(-180.0);
                let b = (span[1] + shift).min(180.0);
                if b <= a {
                    continue;
                }
                let px0 = (((a + 180.0) / 360.0 * tw as f64) - 0.5).ceil().max(0.0) as i64;
                let px1 = (((b + 180.0) / 360.0 * tw as f64) - 0.5)
                    .floor()
                    .min((tw - 1) as f64) as i64;
                for px in px0..=px1 {
                    land[py * tw + px as usize] = true;
                }
            }
        }
    }
    land
}

fn image_from_rgba(data: Vec<u8>, width: u32, height: u32, format: TextureFormat) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    // Longitudes are wrapped in the texture: repeat in U keeps antimeridian
    // country triangles (unwrapped lon > 180 or < -180) seamless.
    image.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        address_mode_u: bevy::image::ImageAddressMode::Repeat,
        ..default()
    });
    image
}

/// Per-pixel sea grain with horizontal period `tw` (#53): the hash input is
/// taken modulo `3 * tw`, so column `px + tw` hashes exactly like column
/// `px` and the grain is continuous across the antimeridian seam instead of
/// breaking at the texture edge.
pub(crate) fn sea_grain(px: usize, py: usize, tw: usize) -> f64 {
    let period = (3 * tw.max(1)) as i32;
    hash2i(
        ((px * 3 + 7) as i32).rem_euclid(period),
        (py * 3 + 13) as i32,
    ) - 0.5
}

/// Generates the ocean and relief equirectangular textures. `tw`/`th` are
/// parameters so tests can bake a smaller map with the same code path.
pub(crate) fn generate_globe_textures(
    countries: &[CountryShape],
    tw: usize,
    th: usize,
) -> (Image, Image) {
    let tw = tw.max(4);
    let th = th.max(2);
    let land = rasterize_land_equirect(countries, tw, th);

    // Distance-to-land for ocean bathymetry shelves, capped at 4 passes.
    let mut dist = vec![0u8; tw * th];
    let mut frontier: Vec<usize> = land
        .iter()
        .enumerate()
        .filter_map(|(i, &is_land)| is_land.then_some(i))
        .collect();
    for d in 1..=4u8 {
        let mut next = Vec::new();
        for &i in &frontier {
            let (x, y) = (i % tw, i / tw);
            for (nx, ny) in [
                (x.wrapping_add(1) % tw, y),
                ((x + tw - 1) % tw, y),
                (x, y.saturating_sub(1)),
                (x, (y + 1).min(th - 1)),
            ] {
                let j = ny * tw + nx;
                if dist[j] == 0 && !land[j] {
                    dist[j] = d;
                    next.push(j);
                }
            }
        }
        frontier = next;
        if frontier.is_empty() {
            break;
        }
    }

    let belts: Vec<(f64, f64, f64, f64, f64, f64, f64)> = MOUNTAIN_BELTS
        .iter()
        .map(|&(lat, lon, r_lat, r_lon, angle, height)| {
            let rad = angle.to_radians();
            (lat, lon, r_lat, r_lon, rad.cos(), rad.sin(), height)
        })
        .collect();

    let mut elev = vec![0f64; tw * th];
    let mut biome_delta = vec![0f32; tw * th];
    let mut ocean_data = vec![0u8; tw * th * 4];
    let mut relief_data = vec![255u8; tw * th * 4];

    for py in 0..th {
        let v = (py as f64 + 0.5) / th as f64;
        let lat = 90.0 - v * 180.0;
        let abs_lat = lat.abs();
        for px in 0..tw {
            let u = (px as f64 + 0.5) / tw as f64;
            let lon = -180.0 + u * 360.0;
            let idx = py * tw + px;
            let p4 = idx * 4;

            let macro_n = fbm_wrap(u, v, 10, 5, 4);
            let ridge = ridged_wrap(u, v, 26, 13);
            let grain = sea_grain(px, py, tw);

            let mut mtn = 0f64;
            for &(blat, blon, r_lat, r_lon, cos_a, sin_a, height) in &belts {
                let mut dlon = lon - blon;
                if dlon > 180.0 {
                    dlon -= 360.0;
                }
                if dlon < -180.0 {
                    dlon += 360.0;
                }
                let dlat = lat - blat;
                if dlat.abs() > r_lat * 2.6 || dlon.abs() > r_lon * 2.6 {
                    continue;
                }
                let rx = dlon * cos_a + dlat * sin_a;
                let ry = -dlon * sin_a + dlat * cos_a;
                let dist2 = rx * rx / (r_lon * r_lon) + ry * ry / (r_lat * r_lat);
                if dist2 < 4.5 {
                    let g = (-dist2 * 1.15).exp() * height;
                    if g > mtn {
                        mtn = g;
                    }
                }
            }
            let e = macro_n * 0.32 + mtn * (0.48 + 0.65 * ridge) + ridge * 0.14;
            elev[idx] = e;

            if land[idx] {
                // Ocean texture under land: shallow shelf tone so coastal
                // bilinear samples never pull a dark fringe.
                ocean_data[p4] = 72;
                ocean_data[p4 + 1] = 105;
                ocean_data[p4 + 2] = 124;
                ocean_data[p4 + 3] = 255;

                let (mut desert_w, mut forest_w) = (0f64, 0f64);
                let mut tundra_w = ((abs_lat - 57.0) / 17.0).clamp(0.0, 1.0) * 0.72;
                for &(plat, plon, r_lat, r_lon, kind, strength) in &BIOME_PATCHES {
                    let mut dlon = lon - plon;
                    if dlon > 180.0 {
                        dlon -= 360.0;
                    }
                    if dlon < -180.0 {
                        dlon += 360.0;
                    }
                    let dlat = lat - plat;
                    if dlat.abs() > r_lat * 2.2 || dlon.abs() > r_lon * 2.2 {
                        continue;
                    }
                    let d2 = dlon * dlon / (r_lon * r_lon) + dlat * dlat / (r_lat * r_lat);
                    if d2 < 3.5 {
                        let w = (-d2 * 0.95).exp() * strength;
                        match kind {
                            0 => desert_w = desert_w.max(w),
                            1 => forest_w = forest_w.max(w),
                            _ => tundra_w = tundra_w.max(w),
                        }
                    }
                }
                biome_delta[idx] = (desert_w.min(0.88) * 0.025 - forest_w.min(0.85) * 0.030
                    + tundra_w.min(0.85) * 0.010) as f32;
            } else {
                let base = ocean_srgb_at_abs_latitude(abs_lat as f32);
                let sea_noise = fbm_wrap(u + 0.37, v + 0.21, 14, 7, 3);
                let wave = (sea_noise - 0.5) * 15.0 + grain * 5.0;
                let mut r = (base[0] as f64 * 255.0 + wave * 0.65).clamp(12.0, 70.0);
                let mut g = (base[1] as f64 * 255.0 + wave * 0.85).clamp(20.0, 84.0);
                let mut b = (base[2] as f64 * 255.0 + wave).clamp(28.0, 100.0);
                let shelf: Option<((f64, f64, f64), f64)> = match dist[idx] {
                    1 => Some(((86.0, 124.0, 144.0), 0.50)),
                    2 => Some(((64.0, 98.0, 120.0), 0.38)),
                    3 => Some(((48.0, 76.0, 96.0), 0.26)),
                    4 => Some(((48.0, 76.0, 96.0), 0.16)),
                    _ => None,
                };
                if let Some(((sr, sg, sb), a)) = shelf {
                    r += (sr - r) * a;
                    g += (sg - g) * a;
                    b += (sb - b) * a;
                }
                ocean_data[p4] = r.round().clamp(0.0, 255.0) as u8;
                ocean_data[p4 + 1] = g.round().clamp(0.0, 255.0) as u8;
                ocean_data[p4 + 2] = b.round().clamp(0.0, 255.0) as u8;
                ocean_data[p4 + 3] = 255;
            }
        }
    }

    // Relief pass: neutral grayscale hillshade (NW light, same direction as
    // the flat map terrain) around a bright mean so political colors keep
    // their hue and readability while mountain belts/coasts gain depth.
    let (lx, ly, lz) = (-0.64f64, -0.60f64, 0.48f64);
    let slope_scale = 5.2 * (tw as f64 / 1024.0);
    for py in 0..th {
        let py_up = py.saturating_sub(1);
        let py_dn = (py + 1).min(th - 1);
        for px in 0..tw {
            let idx = py * tw + px;
            let p4 = idx * 4;
            if !land[idx] {
                relief_data[p4] = 255;
                relief_data[p4 + 1] = 255;
                relief_data[p4 + 2] = 255;
                relief_data[p4 + 3] = 255;
                continue;
            }
            let px_l = (px + tw - 1) % tw;
            let px_r = (px + 1) % tw;
            let dzdx = (elev[py * tw + px_r] - elev[py * tw + px_l]) * slope_scale;
            let dzdy = (elev[py_dn * tw + px] - elev[py_up * tw + px]) * slope_scale;
            let inv_len = 1.0 / (dzdx * dzdx + dzdy * dzdy + 1.0).sqrt();
            let dot = (-dzdx * inv_len) * lx + (-dzdy * inv_len) * ly + inv_len * lz;
            let shade = (128.0 + (dot - 0.48) * 195.0).clamp(24.0, 238.0) / 255.0;
            let centered = (shade - 0.5) * 2.0;
            let mut lum = 0.94 + centered * 0.095 + biome_delta[idx] as f64;
            let e = elev[idx];
            if e > 0.98 {
                lum += ((e - 0.98) * 0.16).min(0.03);
            }
            let v = (lum.clamp(0.78, 1.0) * 255.0).round().clamp(0.0, 255.0) as u8;
            relief_data[p4] = v;
            relief_data[p4 + 1] = v;
            relief_data[p4 + 2] = v;
            relief_data[p4 + 3] = 255;
        }
    }

    (
        // Ocean is a color map (sRGB); relief is a linear multiplicative mask
        // so 1.0 leaves the political base color untouched.
        image_from_rgba(
            ocean_data,
            tw as u32,
            th as u32,
            TextureFormat::Rgba8UnormSrgb,
        ),
        image_from_rgba(relief_data, tw as u32, th as u32, TextureFormat::Rgba8Unorm),
    )
}

struct XorShift64Star(u64);

impl XorShift64Star {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let value = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
        ((value >> 11) as f64 / (1u64 << 53) as f64) as f32
    }
}

pub fn star_points() -> Vec<Vec3> {
    let mut rng = XorShift64Star(STAR_SEED);
    (0..STAR_COUNT)
        .map(|_| {
            let y = 2.0 * rng.next_f32() - 1.0;
            let theta = std::f32::consts::TAU * rng.next_f32();
            let ring = (1.0 - y * y).max(0.0).sqrt();
            Vec3::new(ring * theta.cos(), y, ring * theta.sin()) * STAR_RADIUS
        })
        .collect()
}

fn points_mesh(points: &[Vec3]) -> Mesh {
    let positions: Vec<[f32; 3]> = points.iter().map(|p| p.to_array()).collect();
    let normals: Vec<[f32; 3]> = points
        .iter()
        .map(|p| p.normalize_or_zero().to_array())
        .collect();
    Mesh::new(
        PrimitiveTopology::PointList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

// ============================================================================
// PLANT MARKERS — shared meshes/materials created once at startup; marker
// entities are rebuilt only when the player/selected plant list changes.
// ============================================================================

/// Toggle for the globe plant marker layer (dock chip in `ui.rs`).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PlantMarkerLayer {
    pub(crate) visible: bool,
}

impl Default for PlantMarkerLayer {
    fn default() -> Self {
        Self { visible: true }
    }
}

#[derive(Resource)]
pub(crate) struct PlantMarkerAssets {
    meshes: [Handle<Mesh>; 6],
    materials: [Handle<StandardMaterial>; 6],
}

#[derive(Component, Clone, Debug)]
pub(crate) struct PlantMarker {
    pub(crate) info: PlantMarkerInfo,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PlantMarkerInfo {
    pub(crate) iso_num: String,
    pub(crate) nation_name: String,
    pub(crate) population_m: f64,
    pub(crate) kind: PlantKind,
    pub(crate) capacity_gw: f64,
    pub(crate) build_days_left: u32,
}

impl PlantMarkerInfo {
    pub(crate) fn from_plant(
        iso_num: &str,
        nation_name: &str,
        population_m: f64,
        plant: PlantInfo,
    ) -> Self {
        Self {
            iso_num: iso_num.to_string(),
            nation_name: nation_name.to_string(),
            population_m,
            kind: plant.kind,
            capacity_gw: plant.capacity_gw,
            build_days_left: plant.build_days_left,
        }
    }
}

/// Tooltip text: plant type and GW, owning-nation population (millions), plus
/// construction state when relevant.
pub(crate) fn plant_marker_tooltip(info: &PlantMarkerInfo) -> String {
    let mut text = format!(
        "{} · {:.1} GW · {:.1} mln abitanti",
        info.kind.label_it(),
        info.capacity_gw,
        info.population_m
    );
    if info.build_days_left > 0 {
        text.push_str(&format!(" · in costruzione ({} gg)", info.build_days_left));
    }
    text
}

/// Hover emphasis for plant markers (#53): the hovered marker scales up so
/// the tooltip target is visually confirmed; all others stay at rest scale.
pub(crate) fn plant_marker_scale(hovered: bool) -> f32 {
    if hovered {
        1.35
    } else {
        1.0
    }
}

fn emphasize_hovered_plant_marker(
    hovered: Res<HoveredPlantMarker>,
    mut markers: Query<(Entity, &mut Transform), With<PlantMarker>>,
) {
    for (entity, mut transform) in &mut markers {
        let scale = plant_marker_scale(hovered.entity == Some(entity));
        if (transform.scale.x - scale).abs() > 0.001 {
            transform.scale = Vec3::splat(scale);
        }
    }
}

/// Deterministic marker offset around a nation's capital (no per-plant
/// coordinates exist in the data): rings of 8 slots, rotated per ring.
pub(crate) fn plant_marker_lat_lon(capital_lat: f32, capital_lon: f32, index: usize) -> (f32, f32) {
    let ring = index / PLANTS_PER_RING;
    let slot = index % PLANTS_PER_RING;
    let angle = std::f32::consts::TAU * slot as f32 / PLANTS_PER_RING as f32 + ring as f32 * 0.42;
    let radius = PLANT_MARKER_BASE_RADIUS_DEG + ring as f32 * PLANT_MARKER_RING_STEP_DEG;
    let lat =
        (capital_lat + radius * angle.cos()).clamp(-PLANT_MARKER_MAX_LAT, PLANT_MARKER_MAX_LAT);
    let cos_lat = capital_lat.to_radians().cos().abs().max(0.3);
    let lon = capital_lon + radius * angle.sin() / cos_lat;
    let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
    (lat, lon)
}

/// World transform for a marker on the shell: +Y aligned with the outward
/// radial direction, base hovering above borders/graticule.
pub(crate) fn plant_marker_transform(lat: f32, lon: f32) -> Transform {
    let radial = lat_lon_to_vec3(lat, lon, 1.0).normalize_or_zero();
    let rotation = Quat::from_rotation_arc(Vec3::Y, radial);
    Transform::from_translation(lat_lon_to_vec3(lat, lon, PLANT_MARKER_RADIUS))
        .with_rotation(rotation)
}

pub(crate) fn setup_plant_marker_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Compact, cleanly scaled miniature beacons (#69: replaces the oversized
    // cylinders/blocks that previously dominated the map).
    let meshes = PlantKind::ALL.map(|kind| {
        let mesh: Mesh = match kind {
            // Piccoli dischi piatti (quasi punti) per non invadere la scena 3D;
            // il dettaglio visivo è affidato ai badge 2D di `ui/plants.rs`.
            PlantKind::Gas => Cuboid::new(0.002, 0.001, 0.002).into(),
            PlantKind::Coal => Cuboid::new(0.004, 0.001, 0.004).into(),
            PlantKind::Solar => Cuboid::new(0.004, 0.001, 0.004).into(),
            PlantKind::Wind => Cuboid::new(0.002, 0.001, 0.002).into(),
            PlantKind::Hydro => Cuboid::new(0.004, 0.001, 0.004).into(),
            PlantKind::Nuclear => Cuboid::new(0.002, 0.001, 0.002).into(),
        };
        meshes.add(mesh)
    });
    let materials = PlantKind::ALL.map(|kind| {
        materials.add(StandardMaterial {
            base_color: kind.marker_color(),
            metallic: 0.0,
            unlit: true,
            ..default()
        })
    });
    commands.insert_resource(PlantMarkerAssets { meshes, materials });
}

/// Resolve geographic `(lat, lon)` coordinates for every plant of a nation:
/// explicit player-chosen coordinates win; remaining plants are distributed
/// strictly over interior land polygons via `CountryLandIndex` (never water).
pub(crate) fn resolve_nation_plant_coords(
    iso_num: &str,
    economy: &NationEconomy,
    land_index: Option<&crate::countries::CountryLandIndex>,
) -> Vec<(PlantInfo, f32, f32)> {
    let infos = economy.plant_infos();
    let auto_needed = infos
        .iter()
        .filter(|p| p.lat.is_none() || p.lon.is_none())
        .count();
    let auto_sites = if let Some(index) = land_index {
        index.sample_land_sites(iso_num, economy.lat as f32, economy.lon as f32, auto_needed)
    } else {
        (0..auto_needed)
            .map(|i| plant_marker_lat_lon(economy.lat as f32, economy.lon as f32, i))
            .collect()
    };
    let mut auto_iter = auto_sites.into_iter();
    infos
        .into_iter()
        .enumerate()
        .map(|(index, plant)| {
            let (lat, lon) = match (plant.lat, plant.lon) {
                (Some(la), Some(lo)) => (la, lo),
                _ => auto_iter.next().unwrap_or_else(|| {
                    plant_marker_lat_lon(economy.lat as f32, economy.lon as f32, index)
                }),
            };
            // A dam without a chosen site is drawn on a river, if there is one.
            let (lat, lon) = if plant.lat.is_none() && plant.kind == PlantKind::Hydro {
                const AROUND_KM: f32 = 600.0;
                crate::rivers::nearest_river(lat, lon, AROUND_KM, |la, lo| {
                    land_index.is_none_or(|land| {
                        land.contains_point(iso_num, f64::from(lo), f64::from(la))
                    })
                })
                .unwrap_or((lat, lon))
            } else {
                (lat, lon)
            };
            (plant, lat, lon)
        })
        .collect()
}

/// Filters a nation's resolved plants down to a clean, uncluttered set of
/// representative map sites (max 1 visible miniature per ~1.65° spatial region
/// cell, max 10 total across the country) prioritizing the sites chosen by the
/// player, then highest-capacity plants and active construction sites — so
/// building hundreds of solar/wind sites
/// never floods the map while the simulation tracks every real GW.
pub(crate) fn select_representative_plants(
    mut plants: Vec<(PlantInfo, f32, f32)>,
) -> Vec<(PlantInfo, f32, f32)> {
    const MAX_VISIBLE_PLANTS: usize = 10;
    const CELL_DEG: f32 = 1.65;
    plants.sort_by(|a, b| {
        b.0.lat
            .is_some()
            .cmp(&a.0.lat.is_some())
            .then_with(|| b.0.capacity_gw.total_cmp(&a.0.capacity_gw))
            .then_with(|| b.0.build_days_left.cmp(&a.0.build_days_left))
    });
    let mut seen_cells: std::collections::HashSet<(i32, i32)> = std::collections::HashSet::new();
    let mut kept = Vec::new();
    for item in plants {
        let cell = (
            (item.1 / CELL_DEG).floor() as i32,
            (item.2 / CELL_DEG).floor() as i32,
        );
        if seen_cells.insert(cell) {
            kept.push(item);
            if kept.len() >= MAX_VISIBLE_PLANTS {
                break;
            }
        }
    }
    kept
}

/// One of the player's plants shown on the map and on the globe.
pub(crate) struct PlayerPlant {
    pub(crate) plant: PlantInfo,
    pub(crate) lat: f32,
    pub(crate) lon: f32,
    /// Badge anchor on the flat map, clear of cities and other plants.
    pub(crate) on_map: Vec3,
    /// Badge anchor on the globe.
    pub(crate) on_globe: Vec3,
}

impl PlayerPlant {
    /// Position, and whether it is a dam: see `separate_sites`.
    pub(crate) fn site(&self) -> (f32, f32, bool) {
        (self.lat, self.lon, self.plant.kind == PlantKind::Hydro)
    }
}

/// The player's representative plants, shared by globe markers, badges and 3D
/// models. Rebuilt only when the plants of the player change (#151).
#[derive(Resource, Default)]
pub(crate) struct PlayerPlants {
    key: Option<u64>,
    pub(crate) shown: Vec<PlayerPlant>,
}

pub(crate) fn sync_player_plants(
    player: Res<crate::economy::PlayerNation>,
    cities: Option<Res<crate::cities::WorldCities>>,
    land_index: Option<Res<crate::countries::CountryLandIndex>>,
    economies: Query<(&crate::countries::Nation, &NationEconomy)>,
    mut plants: ResMut<PlayerPlants>,
) {
    let player = economies
        .iter()
        .find(|(nation, _)| nation.iso_num == player.iso());
    let key = player.map(|(nation, economy)| {
        let mut hasher = DefaultHasher::new();
        (&nation.iso_num, cities.is_some(), land_index.is_some()).hash(&mut hasher);
        (economy.lat.to_bits(), economy.lon.to_bits()).hash(&mut hasher);
        economy.hash_plants(&mut hasher);
        hasher.finish()
    });
    if key == plants.key {
        return;
    }
    plants.key = key;
    plants.shown.clear();
    let Some((nation, economy)) = player else {
        return;
    };
    let shown = select_representative_plants(resolve_nation_plant_coords(
        &nation.iso_num,
        economy,
        land_index.as_deref(),
    ));
    let map_sites = crate::world3d::infra::separate_sites(
        &nation.iso_num,
        shown
            .iter()
            .map(|&(plant, lat, lon)| (lat, lon, plant.kind == PlantKind::Hydro)),
        cities.as_deref(),
        land_index.as_deref(),
    );
    plants.shown.extend(shown.into_iter().zip(map_sites).map(
        |((plant, lat, lon), (map_lat, map_lon))| {
            let p = crate::map::flat_project(f64::from(map_lon), f64::from(map_lat));
            let ground = crate::terrain::flat_footprint_max_z_xy(p.x, p.y, 0.28);
            PlayerPlant {
                plant,
                lat,
                lon,
                on_map: Vec3::new(p.x, p.y, ground + 0.04),
                on_globe: lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + 0.028),
            }
        },
    ));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_plant_markers(
    mut commands: Commands,
    phase: Res<State<PlayPhase>>,
    view: Res<State<MapView>>,
    layer: Res<PlantMarkerLayer>,
    assets: Option<Res<PlantMarkerAssets>>,
    player_plants: Res<PlayerPlants>,
    economies: Query<(&crate::countries::Nation, &NationEconomy)>,
    markers: Query<Entity, With<PlantMarker>>,
    mut hovered: ResMut<HoveredPlantMarker>,
    mut last_signature: Local<Option<u64>>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player_iso = player.iso();
    let active = *phase == PlayPhase::Running && *view == MapView::Globe && layer.visible;
    if !active {
        if last_signature.take().is_some() || !markers.is_empty() {
            for entity in &markers {
                commands.entity(entity).despawn();
            }
        }
        if hovered.entity.is_some() {
            hovered.clear();
        }
        return;
    }
    let Some(assets) = assets else {
        return;
    };

    let mut hasher = DefaultHasher::new();
    player_iso.hash(&mut hasher);
    for p in &player_plants.shown {
        (p.plant.kind.index(), p.plant.build_days_left).hash(&mut hasher);
        ((p.plant.capacity_gw * 100.0).round() as i64).hash(&mut hasher);
        (p.lat.to_bits(), p.lon.to_bits()).hash(&mut hasher);
    }
    let signature = hasher.finish();
    if *last_signature == Some(signature) {
        return;
    }
    for entity in &markers {
        commands.entity(entity).despawn();
    }
    if hovered.entity.is_some() {
        hovered.clear();
    }
    // Only the player's own energy infrastructure (never foreign nations').
    let player = economies
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso);
    for p in &player_plants.shown {
        let Some((nation, economy)) = player else {
            break;
        };
        let info = PlantMarkerInfo::from_plant(
            &nation.iso_num,
            &nation.name,
            economy.population_m,
            p.plant,
        );
        let index = info.kind.index();
        commands.spawn((
            Name::new(format!("PlantMarker {}", p.plant.kind.key())),
            GlobeSurface,
            PlantMarker { info },
            Mesh3d(assets.meshes[index].clone()),
            MeshMaterial3d(assets.materials[index].clone()),
            plant_marker_transform(p.lat, p.lon),
        ));
    }
    *last_signature = Some(signature);
}

#[cfg(test)]
mod tests {
    use bevy::mesh::Indices;

    use super::*;

    #[test]
    fn graticule_counts_meridians_and_parallels() {
        assert_eq!(GRATICULE_MERIDIANS, 24);
        assert_eq!(GRATICULE_PARALLELS.len(), 11);
        assert_eq!(
            meridian_segments().len(),
            GRATICULE_MERIDIANS * GRATICULE_STEPS_PER_CIRCLE
        );
        assert_eq!(
            parallel_segments().len(),
            GRATICULE_PARALLELS.len() * GRATICULE_STEPS_PER_CIRCLE
        );
        assert_eq!(
            graticule_segments().len(),
            (GRATICULE_MERIDIANS + GRATICULE_PARALLELS.len()) * GRATICULE_STEPS_PER_CIRCLE
        );
    }

    #[test]
    fn graticule_points_are_on_the_expected_radius() {
        for (a, b) in graticule_segments() {
            for point in [a, b] {
                assert!(
                    (point.length() - GRATICULE_RADIUS).abs() <= 0.01,
                    "point {point} off radius {}",
                    GRATICULE_RADIUS
                );
            }
        }
    }

    #[test]
    fn graticule_ribbon_counts_and_radius() {
        let segments = graticule_segments();
        let mesh = ribbon_mesh_from_segments(&segments, GRATICULE_RADIUS, GRATICULE_HALF_WIDTH);
        assert_eq!(mesh.count_vertices(), segments.len() * 4);
        let indices = match mesh.indices().expect("indices") {
            Indices::U32(indices) => indices,
            Indices::U16(_) => panic!("expected U32 indices"),
        };
        assert_eq!(indices.len(), segments.len() * 6);
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions")
            .as_float3()
            .expect("float3");
        for point in positions {
            let len = Vec3::from_array(*point).length();
            assert!(
                (len - GRATICULE_RADIUS).abs() < 1e-4,
                "point {point:?} off radius {GRATICULE_RADIUS}: {len}"
            );
        }
    }

    #[test]
    fn ocean_gradient_anchors_and_darkens_toward_poles() {
        let anchor = |rgb: (u8, u8, u8)| {
            let c = Color::srgb(
                rgb.0 as f32 / 255.0,
                rgb.1 as f32 / 255.0,
                rgb.2 as f32 / 255.0,
            )
            .to_linear();
            [c.red, c.green, c.blue, 1.0]
        };
        assert_eq!(ocean_color_at_abs_latitude(0.0), anchor(OCEAN_EQUATOR));
        assert_eq!(ocean_color_at_abs_latitude(45.0), anchor(OCEAN_BASE));
        assert_eq!(ocean_color_at_abs_latitude(90.0), anchor(OCEAN_POLE));
        assert_eq!(ocean_color_at_abs_latitude(120.0), anchor(OCEAN_POLE));
        let greens: Vec<f32> = [0.0, 30.0, 45.0, 60.0, 90.0]
            .iter()
            .map(|lat| ocean_color_at_abs_latitude(*lat)[1])
            .collect();
        assert!(greens.windows(2).all(|w| w[0] > w[1]), "{greens:?}");
    }

    #[test]
    fn geographic_globe_uvs_match_game_coordinates_and_close_antimeridian_seam() {
        let mesh = geographic_globe_mesh();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("geographic sphere positions must be Float32x3");
        };
        let Some(VertexAttributeValues::Float32x2(uvs)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("geographic sphere UVs must be Float32x2");
        };

        for (position, uv) in positions.iter().zip(uvs) {
            let expected =
                lat_lon_to_vec3(90.0 - 180.0 * uv[1], 360.0 * uv[0] - 180.0, GLOBE_RADIUS);
            assert!(
                Vec3::from_array(*position).distance(expected) < 1e-5,
                "UV {uv:?} maps to {:?}, expected {expected:?}",
                Vec3::from_array(*position)
            );
        }

        let position_at_uv = |target_u: f32, target_v: f32| {
            let index = uvs
                .iter()
                .position(|uv| (uv[0] - target_u).abs() < 1e-6 && (uv[1] - target_v).abs() < 1e-6)
                .expect("sphere contains expected UV");
            Vec3::from_array(positions[index])
        };
        assert!(position_at_uv(0.5, 0.0).distance(Vec3::Y * GLOBE_RADIUS) < 1e-5);
        assert!(position_at_uv(0.5, 0.5).distance(Vec3::X * GLOBE_RADIUS) < 1e-5);
        assert!(
            position_at_uv(0.0, 0.5).distance(position_at_uv(1.0, 0.5)) < 1e-5,
            "U=0 and U=1 must meet at the same antimeridian position"
        );
        assert!(mesh.attribute(Mesh::ATTRIBUTE_COLOR).is_none());
    }

    #[test]
    fn blue_marble_is_embedded_under_the_expected_asset_path() {
        assert_eq!(
            bevy::asset::embedded_path!("assets/earth/blue_marble_5400x2700_bc7.ktx2"),
            std::path::Path::new("geonexus_native/assets/earth/blue_marble_5400x2700_bc7.ktx2")
        );
    }

    #[test]
    fn blue_marble_has_a_full_compressed_mip_chain() {
        use bevy::image::{CompressedImageFormats, ImageFormat, ImageSampler, ImageType};
        let image = Image::from_buffer(
            include_bytes!("assets/earth/blue_marble_5400x2700_bc7.ktx2"),
            ImageType::Format(ImageFormat::Ktx2),
            CompressedImageFormats::BC,
            true,
            ImageSampler::Default,
            RenderAssetUsages::RENDER_WORLD,
        )
        .expect("Blue Marble KTX2");
        let descriptor = &image.texture_descriptor;
        assert_eq!(
            (descriptor.size.width, descriptor.size.height),
            (5400, 2700)
        );
        assert_eq!(descriptor.format, TextureFormat::Bc7RgbaUnormSrgb);
        // 5400 -> 1 pixel: floor(log2(5400)) + 1 levels.
        assert_eq!(descriptor.mip_level_count, 13);
        let expected: usize = (0..13)
            .map(|level| {
                let blocks = |size: usize| (size >> level).max(1).div_ceil(4);
                blocks(5400) * blocks(2700) * 16
            })
            .sum();
        assert_eq!(image.data.expect("texture bytes").len(), expected);
    }

    #[test]
    fn authored_globe_glb_keeps_facets_uvs_and_embedded_assets() {
        let bytes = include_bytes!("assets/models/globe.glb");
        assert_eq!(&bytes[..4], b"glTF");
        let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let doc: serde_json::Value = serde_json::from_slice(&bytes[20..20 + json_len]).unwrap();
        let floats = |accessor: u64, width: usize| -> Vec<Vec<f32>> {
            let accessor = &doc["accessors"][accessor as usize];
            let view = &doc["bufferViews"][accessor["bufferView"].as_u64().unwrap() as usize];
            let start = 28
                + json_len
                + view["byteOffset"].as_u64().unwrap_or(0) as usize
                + accessor["byteOffset"].as_u64().unwrap_or(0) as usize;
            let count = accessor["count"].as_u64().unwrap() as usize;
            bytes[start..start + count * width * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f32::from_le_bytes(*b))
                .collect::<Vec<_>>()
                .chunks_exact(width)
                .map(<[f32]>::to_vec)
                .collect()
        };
        let mut triangles = 0;
        let mut vertices = 0;
        for mesh in doc["meshes"].as_array().unwrap() {
            for primitive in mesh["primitives"].as_array().unwrap() {
                let attributes = &primitive["attributes"];
                let count = |name: &str| {
                    let index = attributes[name].as_u64().unwrap() as usize;
                    doc["accessors"][index]["count"].as_u64().unwrap()
                };
                let position_count = count("POSITION");
                assert_eq!(count("NORMAL"), position_count);
                assert_eq!(count("TEXCOORD_0"), position_count);
                // The coast mask and the ocean are equirectangular: a squeezed U
                // paints ghost continents over the sea.
                let positions = floats(attributes["POSITION"].as_u64().unwrap(), 3);
                let uvs = floats(attributes["TEXCOORD_0"].as_u64().unwrap(), 2);
                for (p, uv) in positions.iter().zip(&uvs) {
                    let (lat, lon) = (90.0 - uv[1] * 180.0, uv[0] * 360.0 - 180.0);
                    let expected = lat_lon_to_vec3(lat, lon, GLOBE_RADIUS);
                    assert!(expected.distance(Vec3::new(p[0], p[1], p[2])) < 0.01);
                }
                vertices += position_count as usize;
                let indices = primitive["indices"].as_u64().unwrap() as usize;
                triangles += doc["accessors"][indices]["count"].as_u64().unwrap() as usize / 3;
            }
        }
        assert_eq!(triangles, 1280);
        assert_eq!(vertices, 3840);
        for key in ["buffers", "images"] {
            for item in doc[key].as_array().into_iter().flatten() {
                assert!(item.get("uri").is_none(), "external authored globe {key}");
            }
        }
    }

    #[test]
    fn stars_are_deterministic_and_on_the_expected_radius() {
        let first = star_points();
        let second = star_points();
        assert_eq!(first.len(), STAR_COUNT);
        assert_eq!(first[0], second[0]);
        assert_eq!(first, second);
        for point in &first {
            assert!(
                (point.length() - STAR_RADIUS).abs() <= 0.01,
                "star {point} off radius {STAR_RADIUS}"
            );
        }
    }

    #[test]
    fn ocean_sphere_uv_matches_lat_lon_and_faces_outward() {
        let mesh = uv_sphere_mesh(GLOBE_RADIUS, 16, 8);
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions")
            .as_float3()
            .expect("float3");
        let uvs = match mesh.attribute(Mesh::ATTRIBUTE_UV_0).expect("uvs") {
            bevy::mesh::VertexAttributeValues::Float32x2(uvs) => uvs.clone(),
            _ => panic!("expected Float32x2 UVs"),
        };
        assert!(positions.iter().all(|p| {
            let len = Vec3::from_array(*p).length();
            (len - GLOBE_RADIUS).abs() < 1e-4
        }));
        assert!(uvs
            .iter()
            .all(|[u, v]| (0.0..=1.0).contains(u) && (0.0..=1.0).contains(v)));
        // Row 0 = north pole, last row = south pole; column 0/u=0 = -180.
        assert!(positions[0][1] > GLOBE_RADIUS - 1e-4);
        let last = positions.len() - 1;
        assert!(positions[last][1] < -GLOBE_RADIUS + 1e-4);
        assert!(uvs[0][0].abs() < 1e-6 && uvs[last][0] - 1.0 < 1e-6);
        let indices = match mesh.indices().expect("indices") {
            Indices::U32(indices) => indices,
            Indices::U16(_) => panic!("expected U32 indices"),
        };
        for tri in indices.as_chunks::<3>().0 {
            let a = Vec3::from_array(positions[tri[0] as usize]);
            let b = Vec3::from_array(positions[tri[1] as usize]);
            let c = Vec3::from_array(positions[tri[2] as usize]);
            let normal = (b - a).cross(c - a);
            let centroid = (a + b + c) / 3.0;
            assert!(
                normal.dot(centroid) > 0.0,
                "triangle {tri:?} faces inward (normal {normal:?})"
            );
        }
    }

    #[test]
    fn globe_textures_are_equirect_and_preserve_political_hue() {
        let countries = load_countries().expect("world geojson");
        let (tw, th) = (180usize, 90usize);
        let (ocean, relief) = generate_globe_textures(&countries, tw, th);
        assert_eq!(ocean.texture_descriptor.size.width, tw as u32);
        assert_eq!(ocean.texture_descriptor.size.height, th as u32);
        assert_eq!(relief.texture_descriptor.size.width, tw as u32);
        assert_eq!(relief.texture_descriptor.size.height, th as u32);
        let ocean = ocean.data.expect("ocean rgba");
        let relief = relief.data.expect("relief rgba");
        assert_eq!(ocean.len(), tw * th * 4);
        assert_eq!(relief.len(), tw * th * 4);
        assert!(ocean.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        assert!(relief.as_chunks::<4>().0.iter().all(|p| p[3] == 255));

        let pixel = |lon: f64, lat: f64| {
            let px = (((lon + 180.0) / 360.0) * tw as f64) as usize;
            let py = (((90.0 - lat) / 180.0) * th as f64) as usize;
            py.min(th - 1) * tw + px.min(tw - 1)
        };
        // Italy: neutral bright relief (equal RGB channels) so the
        // political base color only gets modulated, never hue-shifted.
        let i = pixel(12.5, 42.0) * 4;
        let (r, g, b) = (relief[i], relief[i + 1], relief[i + 2]);
        assert_eq!((r, g, b), (r, r, r));
        assert!(r >= 190, "relief too dark over Italy: {r}");
        // Mid-Atlantic: dark blue ocean with bathymetry shelves.
        let i = pixel(-30.0, 30.0) * 4;
        let (r, g, b) = (ocean[i], ocean[i + 1], ocean[i + 2]);
        assert!(b > g && g > r, "ocean should stay blue: {r},{g},{b}");
        assert!(r < 80, "ocean too bright: {r},{g},{b}");
        // Coastal shelf near Italy is brighter than deep mid-Atlantic.
        let i = pixel(9.0, 42.0) * 4;
        let shelf = ocean[i] as i32 + ocean[i + 1] as i32 + ocean[i + 2] as i32;
        let i = pixel(-30.0, 30.0) * 4;
        let deep = ocean[i] as i32 + ocean[i + 1] as i32 + ocean[i + 2] as i32;
        assert!(
            shelf > deep,
            "coastal shelf {shelf} not brighter than {deep}"
        );
        // Political color modulation stays subtle (mean relief is high).
        let land_pixels: Vec<u8> = relief
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] != 255 || p[1] != 255 || p[2] != 255)
            .map(|p| p[0])
            .collect();
        assert!(!land_pixels.is_empty());
        let mean = land_pixels.iter().map(|&v| v as f64).sum::<f64>() / land_pixels.len() as f64;
        assert!(mean > 215.0, "relief mean {mean} too dark");
    }

    #[test]
    fn plant_marker_offsets_are_deterministic_and_around_capital() {
        let (lat0, lon0) = (41.9, 12.5);
        for index in 0..12 {
            assert_eq!(
                plant_marker_lat_lon(lat0, lon0, index),
                plant_marker_lat_lon(lat0, lon0, index)
            );
        }
        let mut positions = Vec::new();
        for index in 0..12 {
            let (lat, lon) = plant_marker_lat_lon(lat0, lon0, index);
            assert!((-80.0..=80.0).contains(&lat));
            assert!((-180.0..=180.0).contains(&lon));
            assert!((lat - lat0).abs() < 6.0, "lat offset {lat}");
            assert!((lon - lon0).abs() < 10.0, "lon offset {lon}");
            assert!(
                !positions.contains(&(lat.to_bits(), lon.to_bits())),
                "duplicate marker position at {index}"
            );
            positions.push((lat.to_bits(), lon.to_bits()));
        }
        // Polar capitals stay clamped inside the globe's label/visible band.
        let (polar_lat, _) = plant_marker_lat_lon(80.0, 10.0, 3);
        assert!(polar_lat <= 80.0);
    }

    #[test]
    fn plant_marker_transform_sits_on_outer_shell_and_faces_outward() {
        for (lat, lon) in [(41.9, 12.5), (0.0, -60.0), (-33.9, 151.2), (64.1, -21.9)] {
            let transform = plant_marker_transform(lat, lon);
            let radial = transform.translation.normalize();
            assert!(
                (transform.translation.length() - PLANT_MARKER_RADIUS).abs() < 1e-4,
                "marker off shell"
            );
            let up = transform.rotation * Vec3::Y;
            assert!(up.dot(radial) > 0.999, "marker not oriented outward");
            assert!(transform.translation.length() > GLOBE_RADIUS);
        }
    }

    #[test]
    fn plant_marker_colors_and_tooltips_are_recognizable() {
        let mut colors = Vec::new();
        for kind in PlantKind::ALL {
            let c = kind.marker_color().to_srgba();
            assert!(c.red + c.green + c.blue > 0.3, "{kind:?} too dark");
            assert!(kind.key().chars().all(|c| c.is_ascii_lowercase()));
            assert!(kind.label_it().len() >= 3);
            colors.push((c.red, c.green, c.blue));
        }
        for i in 0..colors.len() {
            for j in (i + 1)..colors.len() {
                assert_ne!(colors[i], colors[j], "duplicate marker colors");
            }
        }
        let info = PlantMarkerInfo {
            iso_num: "380".into(),
            nation_name: "Italia".into(),
            population_m: 58.9,
            kind: PlantKind::Nuclear,
            capacity_gw: 3.2,
            build_days_left: 0,
        };
        let tooltip = plant_marker_tooltip(&info);
        assert!(tooltip.contains("Nucleare"), "{tooltip}");
        assert!(tooltip.contains("3.2 GW"), "{tooltip}");
        assert!(tooltip.contains("58.9 mln abitanti"), "{tooltip}");
        let building = PlantMarkerInfo {
            build_days_left: 120,
            ..info
        };
        let tooltip = plant_marker_tooltip(&building);
        assert!(tooltip.contains("in costruzione"), "{tooltip}");
        assert!(tooltip.contains("120 gg"), "{tooltip}");
    }

    #[test]
    fn atmosphere_alphas_fade_from_far_to_close_and_clamp() {
        assert_eq!(
            atmosphere_alphas_at_distance(7.0),
            (ATMOSPHERE_COLD_ALPHA_FAR, ATMOSPHERE_BRASS_ALPHA_FAR)
        );
        assert_eq!(
            atmosphere_alphas_at_distance(100.0),
            (ATMOSPHERE_COLD_ALPHA_FAR, ATMOSPHERE_BRASS_ALPHA_FAR)
        );
        assert_eq!(
            atmosphere_alphas_at_distance(ATMOSPHERE_CLOSE_DISTANCE),
            (ATMOSPHERE_COLD_ALPHA_CLOSE, ATMOSPHERE_BRASS_ALPHA_CLOSE)
        );
        assert_eq!(
            atmosphere_alphas_at_distance(0.5),
            (ATMOSPHERE_COLD_ALPHA_CLOSE, ATMOSPHERE_BRASS_ALPHA_CLOSE)
        );
        let mid = atmosphere_alphas_at_distance(4.6);
        assert!(mid.0 > ATMOSPHERE_COLD_ALPHA_CLOSE && mid.0 < ATMOSPHERE_COLD_ALPHA_FAR);
        assert!(mid.1 > ATMOSPHERE_BRASS_ALPHA_CLOSE && mid.1 < ATMOSPHERE_BRASS_ALPHA_FAR);
        let samples: Vec<(f32, f32)> = [3.2, 4.0, 4.6, 5.2, 6.0]
            .into_iter()
            .map(atmosphere_alphas_at_distance)
            .collect();
        assert!(samples
            .windows(2)
            .all(|pair| pair[1].0 >= pair[0].0 && pair[1].1 >= pair[0].1));
        assert_eq!(
            atmosphere_alphas_at_distance(f32::NAN),
            (ATMOSPHERE_COLD_ALPHA_FAR, ATMOSPHERE_BRASS_ALPHA_FAR)
        );
    }

    #[test]
    fn sea_grain_is_periodic_across_the_antimeridian() {
        for (tw, py) in [(1024usize, 7usize), (64, 3), (4, 0)] {
            for px in [0usize, 1, 17, tw - 1] {
                assert_eq!(sea_grain(px, py, tw), sea_grain(px + tw, py, tw));
                let grain = sea_grain(px, py, tw);
                assert!((-0.5..=0.5).contains(&grain), "grain {grain} out of range");
            }
        }
    }

    #[test]
    fn political_ocean_mesh_carries_latitude_gradient_vertex_colors() {
        let mesh = political_ocean_mesh();
        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions missing");
        };
        let Some(VertexAttributeValues::Float32x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR)
        else {
            panic!("political ocean mesh must carry vertex colors or it renders white");
        };
        assert_eq!(colors.len(), positions.len());
        let equator = ocean_color_at_abs_latitude(0.0);
        let pole = ocean_color_at_abs_latitude(90.0);
        assert!(
            equator[2] > pole[2],
            "equator ocean should be lighter than pole"
        );
        assert!(colors.iter().all(|c| c[3] == 1.0));
        assert!(colors.contains(&equator));
        assert!(colors.contains(&pole));
    }

    #[test]
    fn hovered_plant_marker_scales_up_only_when_hovered() {
        assert_eq!(plant_marker_scale(true), 1.35);
        assert_eq!(plant_marker_scale(false), 1.0);
    }
}
