//! Real-Time Volumetric Smoke, Turbulent Fireballs, Missile Exhaust Plumes &
//! Cold-Weather Atmospheric Clouds (`VolumetricSmokeMaterial` + `smoke.wgsl`).
//!
//! Zero per-frame allocations: allocates a small fixed pool of lifecycle-staged
//! GPU material handles + one seamless 256×256 4-channel FBM/Worley/Curl noise
//! texture once at `PreStartup`. Every smoke puff, explosion fireball, rocket
//! exhaust wisp, nuclear steam cloud, and cold winter mist layer swaps cleanly
//! across pre-baked lifecycle handles while oriented as a camera-facing
//! billboard with `depth_write_enabled = false` for seamless volumetric blending.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
};

use crate::settings::GameSettings;

pub const SMOKE_NOISE_SIZE: u32 = 256;
pub const BATTLE_SMOKE_STAGES: usize = 10;
pub const FIREBALL_STAGES: usize = 8;
pub const STEAM_STAGES: usize = 8;
pub const WINTER_MIST_VARIANTS: usize = 4;

pub struct VolumetricVfxPlugin;

impl Plugin for VolumetricVfxPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "shaders/smoke.wgsl");
        app.add_plugins(MaterialPlugin::<VolumetricSmokeMaterial>::default())
            .add_systems(PreStartup, init_volumetric_vfx_assets)
            .add_systems(
                Update,
                (update_volumetric_vfx_time, orient_billboards_to_camera),
            );
    }
}

#[derive(ShaderType, Debug, Clone, Copy)]
pub struct VolumetricVfxUniform {
    /// `x`: elapsed time (s), `y`: age (0..1), `z`: kind (0=smoke, 1=fire, 2=mist, 3=steam), `w`: opacity
    pub params0: Vec4,
    /// `xyz`: normalized sun direction, `w`: seed phase
    pub params1: Vec4,
    /// `rgb`: linear sunlit scatter tint, `w`: forward-scattering rim strength
    pub tint_lit: Vec4,
    /// `rgb`: linear shadowed underside tint, `w`: internal curl turbulence speed
    pub tint_shadow: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct VolumetricSmokeMaterial {
    #[uniform(0)]
    pub vfx: VolumetricVfxUniform,
    #[texture(1)]
    #[sampler(2)]
    pub smoke_tex: Handle<Image>,
}

impl Material for VolumetricSmokeMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://geonexus_native/shaders/smoke.wgsl".into()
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
        // Double-sided camera billboards, depth-tested against terrain/models
        // without depth writes so layered volumetric smoke never pops or clips!
        descriptor.primitive.cull_mode = None;
        if let Some(depth_stencil) = descriptor.depth_stencil.as_mut() {
            depth_stencil.depth_write_enabled = Some(false);
        }
        Ok(())
    }
}

/// Camera-facing billboard component for realistic volumetric puffs & clouds.
#[derive(Component, Clone, Copy)]
pub(crate) struct BillboardVfx {
    /// Current in-plane roll angle (radians) so neighboring puffs never align identically.
    pub roll: f32,
    /// Gentle swirling roll angular velocity (rad/s).
    pub roll_speed: f32,
    /// When true, tilts gently toward horizontal rather than pure camera-facing
    /// (ideal for wide atmospheric winter clouds & ground mist sheets!).
    pub cloud_layer: bool,
}

/// Shared volumetric billboard mesh & pre-baked material stage pools allocated
/// once at `PreStartup`.
#[derive(Resource)]
pub(crate) struct VolumetricVfxAssets {
    pub billboard_quad: Handle<Mesh>,
    pub battle_smoke_stages: [Handle<VolumetricSmokeMaterial>; BATTLE_SMOKE_STAGES],
    pub fireball_stages: [Handle<VolumetricSmokeMaterial>; FIREBALL_STAGES],
    pub steam_stages: [Handle<VolumetricSmokeMaterial>; STEAM_STAGES],
    pub winter_mist_mats: [Handle<VolumetricSmokeMaterial>; WINTER_MIST_VARIANTS],
}

impl VolumetricVfxAssets {
    pub(crate) fn battle_smoke_for_age(&self, age: f32) -> Handle<VolumetricSmokeMaterial> {
        let idx = ((age.clamp(0.0, 0.999) * BATTLE_SMOKE_STAGES as f32) as usize)
            .min(BATTLE_SMOKE_STAGES - 1);
        self.battle_smoke_stages[idx].clone()
    }

    pub(crate) fn fireball_for_age(&self, age: f32) -> Handle<VolumetricSmokeMaterial> {
        let idx =
            ((age.clamp(0.0, 0.999) * FIREBALL_STAGES as f32) as usize).min(FIREBALL_STAGES - 1);
        self.fireball_stages[idx].clone()
    }

    pub(crate) fn steam_for_age(&self, age: f32) -> Handle<VolumetricSmokeMaterial> {
        let idx = ((age.clamp(0.0, 0.999) * STEAM_STAGES as f32) as usize).min(STEAM_STAGES - 1);
        self.steam_stages[idx].clone()
    }

    pub(crate) fn winter_mist(&self, variant: usize) -> Handle<VolumetricSmokeMaterial> {
        self.winter_mist_mats[variant % WINTER_MIST_VARIANTS].clone()
    }
}

/// Unit billboard quad centered at `(0, 0, 0)` in local XY facing `+Z`.
fn billboard_quad_mesh() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-0.5, -0.5, 0.0],
            [0.5, -0.5, 0.0],
            [0.5, 0.5, 0.0],
            [-0.5, 0.5, 0.0],
        ],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    )
    .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

fn hash2_u32(x: u32, y: u32, seed: u32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n ^= n >> 13;
    n = n.wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) as f32) / 4_294_967_295.0
}

fn periodic_value_noise(u: f32, v: f32, period: u32, seed: u32) -> f32 {
    let p = period.max(1);
    let fx = u * p as f32;
    let fy = v * p as f32;
    let x0 = (fx.floor() as i32).rem_euclid(p as i32) as u32;
    let y0 = (fy.floor() as i32).rem_euclid(p as i32) as u32;
    let x1 = (x0 + 1) % p;
    let y1 = (y0 + 1) % p;
    let tx = fx - fx.floor();
    let ty = fy - fy.floor();
    let sx = tx * tx * (3.0 - 2.0 * tx);
    let sy = ty * ty * (3.0 - 2.0 * ty);
    let v00 = hash2_u32(x0, y0, seed);
    let v10 = hash2_u32(x1, y0, seed);
    let v01 = hash2_u32(x0, y1, seed);
    let v11 = hash2_u32(x1, y1, seed);
    let top = v00 + (v10 - v00) * sx;
    let bot = v01 + (v11 - v01) * sx;
    top + (bot - top) * sy
}

fn periodic_fbm(u: f32, v: f32, base_freq: u32, seed: u32) -> f32 {
    let mut sum = 0.0f32;
    let mut amp = 0.52f32;
    let mut norm = 0.0f32;
    let mut f = base_freq;
    for oct in 0..4 {
        sum += periodic_value_noise(u, v, f, seed + oct * 53) * amp;
        norm += amp;
        amp *= 0.50;
        f *= 2;
    }
    (sum / norm.max(1e-4)).clamp(0.0, 1.0)
}

/// Inverted periodic Worley billow noise (`1.0` at puffy cell centers, `0.0` in
/// sharp crevices) — the core building block of Unreal Engine / Cycles clouds & smoke!
fn periodic_worley_billow(u: f32, v: f32, cells: u32, seed: u32) -> f32 {
    let p = cells.max(2);
    let px = u * p as f32;
    let py = v * p as f32;
    let ix = px.floor() as i32;
    let iy = py.floor() as i32;
    let mut min_d2 = 10.0f32;
    for dy in -1..=1 {
        let cy = (iy + dy).rem_euclid(p as i32) as u32;
        for dx in -1..=1 {
            let cx = (ix + dx).rem_euclid(p as i32) as u32;
            let jx = hash2_u32(cx, cy, seed);
            let jy = hash2_u32(cx, cy, seed + 97);
            let ox = (ix + dx) as f32 + jx - px;
            let oy = (iy + dy) as f32 + jy - py;
            let d2 = ox * ox + oy * oy;
            if d2 < min_d2 {
                min_d2 = d2;
            }
        }
    }
    (1.0 - min_d2.sqrt().clamp(0.0, 1.0)).powf(0.85)
}

/// Generates a seamless tileable `size×size` Non-Color 4-channel volumetric
/// smoke/cloud noise texture:
/// - **R**: 4-octave periodic wispy FBM
/// - **G**: 2-octave inverted Worley cauliflower billow
/// - **B / A**: smooth divergence-free-inspired curl flow warp offsets
pub(crate) fn generate_volumetric_smoke_texture(size: u32) -> Image {
    let n = size as usize;
    let mut data = vec![0u8; n * n * 4];
    let eps = 1.0 / n as f32;

    for y in 0..n {
        let v = y as f32 / n as f32;
        for x in 0..n {
            let u = x as f32 / n as f32;
            let fbm = periodic_fbm(u, v, 5, 17);
            let w1 = periodic_worley_billow(u, v, 5, 101);
            let w2 = periodic_worley_billow(u, v, 10, 211);
            let billow = (w1 * 0.65 + w2 * 0.35).clamp(0.0, 1.0);

            // Smooth curl-like warp from gradient of low-frequency potential field
            let p_xp = periodic_fbm((u + eps).rem_euclid(1.0), v, 3, 331);
            let p_xm = periodic_fbm((u - eps).rem_euclid(1.0), v, 3, 331);
            let p_yp = periodic_fbm(u, (v + eps).rem_euclid(1.0), 3, 331);
            let p_ym = periodic_fbm(u, (v - eps).rem_euclid(1.0), 3, 331);
            let curl_x = (0.5 + (p_yp - p_ym) * 14.0).clamp(0.0, 1.0);
            let curl_y = (0.5 - (p_xp - p_xm) * 14.0).clamp(0.0, 1.0);

            let idx = (y * n + x) * 4;
            data[idx] = (fbm * 255.0).round().clamp(0.0, 255.0) as u8;
            data[idx + 1] = (billow * 255.0).round().clamp(0.0, 255.0) as u8;
            data[idx + 2] = (curl_x * 255.0).round().clamp(0.0, 255.0) as u8;
            data[idx + 3] = (curl_y * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    let mut img = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        // Non-Color linear data (strict PBR convention for noise/density maps!)
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

fn init_volumetric_vfx_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<VolumetricSmokeMaterial>>,
) {
    let smoke_tex = images.add(generate_volumetric_smoke_texture(SMOKE_NOISE_SIZE));
    let billboard_quad = meshes.add(billboard_quad_mesh());
    let sun = crate::hdri::map_sun_dir();

    // 10 lifecycle stages of dense realistic war battle smoke (soot dark core
    // with warm sunlit ash-grey billows, dissolving organically into tendrils).
    let battle_smoke_stages = std::array::from_fn(|i| {
        let age = (i as f32 + 0.45) / BATTLE_SMOKE_STAGES as f32;
        materials.add(VolumetricSmokeMaterial {
            vfx: VolumetricVfxUniform {
                params0: Vec4::new(0.0, age, 0.0, 0.88),
                params1: Vec4::new(sun.x, sun.y, sun.z, i as f32 * 0.73),
                // Sunlit warm smoke grey + subtle rim scattering
                tint_lit: Vec4::new(0.42, 0.40, 0.38, 0.36),
                // Deep realistic charcoal-soot shadow underside + internal churn speed
                tint_shadow: Vec4::new(0.055, 0.058, 0.068, 0.52),
            },
            smoke_tex: smoke_tex.clone(),
        })
    });

    // 8 lifecycle stages of turbulent blackbody fireball explosion!
    let fireball_stages = std::array::from_fn(|i| {
        let age = (i as f32 + 0.35) / FIREBALL_STAGES as f32;
        materials.add(VolumetricSmokeMaterial {
            vfx: VolumetricVfxUniform {
                params0: Vec4::new(0.0, age, 1.0, 0.96),
                params1: Vec4::new(sun.x, sun.y, sun.z, i as f32 * 1.19 + 2.4),
                tint_lit: Vec4::new(0.32, 0.28, 0.26, 0.30),
                tint_shadow: Vec4::new(0.04, 0.04, 0.05, 1.15),
            },
            smoke_tex: smoke_tex.clone(),
        })
    });

    // 8 lifecycle stages of sunlit wispy white-grey missile rocket exhaust &
    // nuclear cooling-tower steam!
    let steam_stages = std::array::from_fn(|i| {
        let age = (i as f32 + 0.4) / STEAM_STAGES as f32;
        materials.add(VolumetricSmokeMaterial {
            vfx: VolumetricVfxUniform {
                params0: Vec4::new(0.0, age, 3.0, 0.76),
                params1: Vec4::new(sun.x, sun.y, sun.z, i as f32 * 0.91 + 4.1),
                tint_lit: Vec4::new(0.94, 0.96, 0.99, 0.42),
                tint_shadow: Vec4::new(0.46, 0.52, 0.60, 0.68),
            },
            smoke_tex: smoke_tex.clone(),
        })
    });

    // 4 delicate cold-weather winter mist & high-latitude cloud layers!
    let winter_mist_mats = std::array::from_fn(|i| {
        let opacity = match i {
            0 => 0.32,
            1 => 0.26,
            2 => 0.22,
            _ => 0.36,
        };
        materials.add(VolumetricSmokeMaterial {
            vfx: VolumetricVfxUniform {
                params0: Vec4::new(0.0, 0.35, 2.0, opacity),
                params1: Vec4::new(sun.x, sun.y, sun.z, i as f32 * 1.73 + 0.8),
                // Sunlit crisp alpine cloud silver-white + atmospheric forward scatter
                tint_lit: Vec4::new(0.92, 0.96, 1.00, 0.48),
                // Cool arctic ice-blue shadowed base + slow calm wind evolution
                tint_shadow: Vec4::new(0.42, 0.54, 0.68, 0.14),
            },
            smoke_tex: smoke_tex.clone(),
        })
    });

    commands.insert_resource(VolumetricVfxAssets {
        billboard_quad,
        battle_smoke_stages,
        fireball_stages,
        steam_stages,
        winter_mist_mats,
    });
}

/// Advances shader internal turbulence time across the fixed ~30 pre-allocated
/// volumetric VFX material handles (microseconds/frame, zero allocations!).
fn update_volumetric_vfx_time(
    time: Res<Time>,
    settings: Option<Res<GameSettings>>,
    assets: Option<Res<VolumetricVfxAssets>>,
    mut materials: ResMut<Assets<VolumetricSmokeMaterial>>,
    mut anim_time: Local<f32>,
) {
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    if !reduced {
        *anim_time += time.delta_secs();
    }
    let Some(assets) = assets else {
        return;
    };
    let t = *anim_time;
    for handle in assets
        .battle_smoke_stages
        .iter()
        .chain(assets.fireball_stages.iter())
        .chain(assets.steam_stages.iter())
        .chain(assets.winter_mist_mats.iter())
    {
        if let Some(mut mat) = materials.get_mut(handle) {
            mat.vfx.params0.x = t;
        }
    }
}

/// Keeps every `BillboardVfx` quad smoothly facing the active camera (handling
/// both root-level smoke/fireballs and child billboards on power plants!).
#[allow(clippy::type_complexity)]
fn orient_billboards_to_camera(
    time: Res<Time>,
    settings: Option<Res<GameSettings>>,
    cameras: Query<&GlobalTransform, (With<Camera3d>, Without<BillboardVfx>)>,
    parents: Query<&GlobalTransform, (Without<BillboardVfx>, Without<Camera3d>)>,
    mut billboards: Query<(&mut BillboardVfx, &mut Transform, Option<&ChildOf>)>,
) {
    let Some(cam_tf) = cameras.iter().next() else {
        return;
    };
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced { 0.0 } else { time.delta_secs() };
    let (_, cam_rot, _) = cam_tf.to_scale_rotation_translation();

    for (mut bb, mut tf, child_of) in &mut billboards {
        bb.roll = (bb.roll + bb.roll_speed * dt).rem_euclid(TAU);
        let desired_world = if bb.cloud_layer {
            // Atmospheric mist / winter clouds lie horizontally above the
            // landscape so they blanket alpine valleys & arctic plains cleanly.
            Quat::from_rotation_z(bb.roll)
        } else {
            // Pure camera-facing smoke/fireball billboard (+Z points toward camera).
            cam_rot * Quat::from_rotation_z(bb.roll)
        };
        if let Some(parent_ref) = child_of {
            if let Ok(p_gtf) = parents.get(parent_ref.parent()) {
                let (_, p_rot, _) = p_gtf.to_scale_rotation_translation();
                tf.rotation = p_rot.inverse() * desired_world;
                continue;
            }
        }
        tf.rotation = desired_world;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumetric_smoke_texture_is_non_color_with_rich_fbm_worley_and_curl() {
        let img = generate_volumetric_smoke_texture(64);
        assert_eq!(img.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        let bytes = img.data.as_ref().expect("noise bytes");
        assert_eq!(bytes.len(), 64 * 64 * 4);
        for ch in 0..4 {
            let mut min_v = 255u8;
            let mut max_v = 0u8;
            for px in bytes.as_chunks::<4>().0 {
                min_v = min_v.min(px[ch]);
                max_v = max_v.max(px[ch]);
            }
            assert!(
                max_v > min_v + 40,
                "channel {ch} must have rich turbulent contrast: min={min_v}, max={max_v}"
            );
        }
    }
}
