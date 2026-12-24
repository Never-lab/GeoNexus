use bevy::{
    asset::RenderAssetUsages,
    mesh::{MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{Material, MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    reflect::TypePath,
    render::{
        render_resource::{
            AsBindGroup, Face, RenderPipelineDescriptor, SpecializedMeshPipelineError,
        },
    },
    shader::ShaderRef,
};

use crate::{
    countries::{lat_lon_to_vec3, GlobeSurface},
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
pub const STAR_COUNT: usize = 600;
pub const STAR_RADIUS: f32 = 40.0;
pub const STAR_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

pub struct GlobePlugin;

impl Plugin for GlobePlugin {
    fn build(&self, app: &mut App) {
        // Embed the WGSL source in the binary: no assets folder needed at runtime.
        bevy::asset::embedded_asset!(app, "shaders/atmosphere.wgsl");
        app.add_plugins(MaterialPlugin::<AtmosphereMaterial>::default());
        app.add_systems(Startup, spawn_globe);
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
) {
    commands.spawn((
        Name::new("Ocean"),
        Ocean,
        GlobeSurface,
        Mesh3d(meshes.add(Sphere::new(GLOBE_RADIUS).mesh().uv(128, 64))),
        MeshMaterial3d(materials.add(StandardMaterial {
            // HOI4 oceanDeep #182430.
            base_color: Color::srgb(24.0 / 255.0, 36.0 / 255.0, 48.0 / 255.0),
            perceptual_roughness: 0.85,
            metallic: 0.0,
            unlit: true,
            ..default()
        })),
    ));

    // Fresnel rim halo (BackSide shell, flipped normals in the shader):
    // alpha peaks on the limb annulus and fades inward; the opaque ocean
    // occludes the shell over the disc. Same rgb as the old flat shell;
    // alpha 0.65 is the peak scale the shader multiplies the rim by.
    commands.spawn((
        Name::new("Atmosphere"),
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
        Mesh3d(meshes.add(segments_mesh(&graticule_segments()))),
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

fn segments_mesh(segments: &[(Vec3, Vec3)]) -> Mesh {
    let mut positions = Vec::with_capacity(segments.len() * 2);
    let mut normals = Vec::with_capacity(segments.len() * 2);
    for (a, b) in segments {
        positions.push(a.to_array());
        positions.push(b.to_array());
        normals.push(a.normalize_or_zero().to_array());
        normals.push(b.normalize_or_zero().to_array());
    }
    Mesh::new(
        PrimitiveTopology::LineList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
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
