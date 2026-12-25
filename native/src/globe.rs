use bevy::{
    asset::RenderAssetUsages,
    mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology, VertexAttributeValues},
    pbr::{Material, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

use crate::{
    countries::{lat_lon_to_vec3, ribbon_mesh_from_segments, GlobeSurface, MapSurface},
    game::GlobePresentation,
    picking::Ocean,
};

pub const GLOBE_RADIUS: f32 = 2.0;
// Wider than the old flat 1.025 shell: the Fresnel falloff needs annulus
// width outside the ocean limb to read as a halo instead of a 1px rim.
pub const ATMOSPHERE_RADIUS: f32 = GLOBE_RADIUS * 1.10;
pub const GRATICULE_RADIUS: f32 = GLOBE_RADIUS + 0.004;
pub const GRATICULE_MERIDIANS: usize = 24;
pub const GRATICULE_PARALLELS: [f32; 11] = [
    -75.0, -60.0, -45.0, -30.0, -15.0, 0.0, 15.0, 30.0, 45.0, 60.0, 75.0,
];
pub const GRATICULE_STEPS_PER_CIRCLE: usize = 72;
// Half-width of the triangulated graticule ribbon (same construction as the
// country borders): total width ~0.0032 on R=2, vs. the old 1px LineList.
pub const GRATICULE_HALF_WIDTH: f32 = 0.0016;
// Ocean latitude gradient (sRGB anchors): lighter at the equator, HOI4
// oceanDeep #182430 at mid-latitudes, darker at the poles.
const OCEAN_EQUATOR: (u8, u8, u8) = (29, 47, 63); // #1d2f3f
const OCEAN_BASE: (u8, u8, u8) = (24, 36, 48); // #182430
const OCEAN_POLE: (u8, u8, u8) = (18, 28, 38); // #121c26
pub const STAR_COUNT: usize = 600;
pub const STAR_RADIUS: f32 = 40.0;
pub const STAR_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const BLUE_MARBLE_URI: &str =
    "embedded://geonexus_native/assets/earth/world.topo.bathy.200401.3x5400x2700.png";

pub struct GlobePlugin;

/// Decorative globe surfaces toggled by the graphics quality profile
/// (hidden in `Prestazioni Max`, composed with view visibility in `view.rs`).
#[derive(Component)]
pub(crate) struct AtmosphereSurface;

#[derive(Component)]
pub(crate) struct StarsSurface;

#[derive(Resource)]
struct GlobePresentationAssets {
    political_mesh: Handle<Mesh>,
    political_material: Handle<StandardMaterial>,
    geographic_mesh: Handle<Mesh>,
    geographic_material: Handle<StandardMaterial>,
}

impl Plugin for GlobePlugin {
    fn build(&self, app: &mut App) {
        // Embed the WGSL source in the binary: no assets folder needed at runtime.
        bevy::asset::embedded_asset!(app, "shaders/atmosphere.wgsl");
        bevy::asset::embedded_asset!(app, "assets/earth/world.topo.bathy.200401.3x5400x2700.png");
        app.add_plugins(MaterialPlugin::<AtmosphereMaterial>::default());
        app.init_resource::<GlobePresentation>()
            .add_systems(Startup, spawn_globe)
            .add_systems(Update, sync_globe_presentation);
    }
}

/// Custom Fresnel atmosphere material (see `assets/shaders/atmosphere.wgsl`).
/// `color.a` is the peak limb alpha; the rim falloff (`pow(..., 3.0)`) is
/// hardcoded in the shader — no extra uniform plumbing for one constant.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AtmosphereMaterial {
    #[uniform(0)]
    color: LinearRgba,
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

fn spawn_globe(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut atmosphere_materials: ResMut<Assets<AtmosphereMaterial>>,
    asset_server: Res<AssetServer>,
) {
    let political_mesh = meshes.add(ocean_mesh());
    let political_material = materials.add(StandardMaterial {
        // Bevy 0.20.1 multiplies vertex COLOR by base_color: white preserves
        // the linear gradient in ocean_mesh without double-darkening it.
        base_color: Color::WHITE,
        perceptual_roughness: 0.85,
        metallic: 0.0,
        unlit: true,
        ..default()
    });
    let geographic_mesh = meshes.add(geographic_globe_mesh());
    let geographic_material = materials.add(StandardMaterial {
        // A single shared embedded image handle; no vertex-color multiplication.
        base_color: Color::WHITE,
        base_color_texture: Some(asset_server.load(BLUE_MARBLE_URI)),
        perceptual_roughness: 0.85,
        metallic: 0.0,
        unlit: true,
        ..default()
    });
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
        MeshMaterial3d(atmosphere_materials.add(AtmosphereMaterial {
            color: Color::srgba(125.0 / 255.0, 156.0 / 255.0, 181.0 / 255.0, 0.65).to_linear(),
        })),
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
        DirectionalLight {
            illuminance: 12_000.0,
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
        (&mut Mesh3d, &mut MeshMaterial3d<StandardMaterial>),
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

/// Linear RGBA for the ocean gradient at `abs_lat_deg` (0 = equator,
/// 45 = HOI4 oceanDeep anchor, 90 = pole). Vertices are fed linear values:
/// the PBR shader treats COLOR as linear base_color, so sRGB anchors are
/// converted with `to_linear()` before interpolation reaches the GPU.
fn ocean_color_at_abs_latitude(abs_lat_deg: f32) -> [f32; 4] {
    let lat = abs_lat_deg.clamp(0.0, 90.0);
    let (from, to, t) = if lat <= 45.0 {
        (OCEAN_EQUATOR, OCEAN_BASE, lat / 45.0)
    } else {
        (OCEAN_BASE, OCEAN_POLE, (lat - 45.0) / 45.0)
    };
    let channel = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t) / 255.0;
    let c = Color::srgb(
        channel(from.0, to.0),
        channel(from.1, to.1),
        channel(from.2, to.2),
    )
    .to_linear();
    [c.red, c.green, c.blue, 1.0]
}

fn ocean_mesh() -> Mesh {
    let mut mesh = Sphere::new(GLOBE_RADIUS).mesh().uv(128, 64);
    let positions: Vec<[f32; 3]> = match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
        Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
        _ => Vec::new(),
    };
    let colors: Vec<[f32; 4]> = positions
        .iter()
        .map(|[_, y, _]| {
            let lat = ((y / GLOBE_RADIUS).clamp(-1.0, 1.0).asin())
                .to_degrees()
                .abs();
            ocean_color_at_abs_latitude(lat)
        })
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

/// Remap the UV sphere onto the game's +Y/equirectangular convention:
/// U=0/1 at ±180°, U=0.5 at Greenwich, and V=0 at the north pole.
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
            bevy::asset::embedded_path!("assets/earth/world.topo.bathy.200401.3x5400x2700.png"),
            std::path::Path::new(
                "geonexus_native/assets/earth/world.topo.bathy.200401.3x5400x2700.png"
            )
        );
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
}
