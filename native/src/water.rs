//! Physically Based Real-Time Ocean Water (`OceanWaterMaterial` + `water.wgsl`)
//! shared across the 2.5D Strategic Map and 3D Globe (both Political & Satellite).
//!
//! Generates:
//! - Seamless 512x512 OpenGL tangent-space wave normal map (`nor_gl`, Non-Color linear)
//! - Smooth multi-pass coastal bathymetry / ocean masks (Miller 2.5D & Equirectangular 3D)
//! - Frame-synchronized wave animation respecting `GameSettings.graphics.reduced_animations`.

use std::f32::consts::TAU;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};

use crate::camera::MapCamera;
use crate::countries::{load_countries, CountryShape};
use crate::game::MapView;
use crate::settings::GameSettings;

pub const WATER_NORMAL_SIZE: u32 = 512;
pub(crate) const GLOBE_WAVE_NORMAL_URI: &str =
    "embedded://geonexus_native/assets/earth/globe_wave_normal_artcraft.png";

pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "shaders/water.wgsl");
        bevy::asset::embedded_asset!(app, "assets/earth/globe_wave_normal_artcraft.png");
        app.add_plugins(MaterialPlugin::<OceanWaterMaterial>::default())
            .add_systems(PreStartup, init_water_shared_textures)
            .add_systems(Update, animate_ocean_water);
    }
}

#[derive(ShaderType, Debug, Clone, Copy)]
pub struct OceanWaterUniform {
    /// `x`: elapsed time (s), `y`: is_globe (0/1), `z`: is_satellite (0/1), `w`: reserved
    pub time_mode: Vec4,
    /// `xyz`: normalized sun light direction, `w`: sun specular intensity
    pub sun_dir: Vec4,
    /// `rgb`: linear deep ocean color, `w`: wave normal strength
    pub deep_color: Vec4,
    /// `rgb`: linear shallow shelf turquoise-blue color, `w`: coastal foam strength
    pub shallow_color: Vec4,
    /// `rgb`: linear horizon reflection color
    pub sky_horizon: Vec4,
    /// `rgb`: linear zenith sky reflection color
    pub sky_zenith: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct OceanWaterMaterial {
    #[uniform(0)]
    pub params: OceanWaterUniform,
    #[texture(1)]
    #[sampler(2)]
    pub base_tex: Handle<Image>,
    #[texture(3)]
    #[sampler(4)]
    pub coast_mask_tex: Handle<Image>,
    #[texture(5)]
    #[sampler(6)]
    pub wave_normal_tex: Handle<Image>,
}

impl Material for OceanWaterMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://geonexus_native/shaders/water.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Opaque
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// Shared GPU textures prepared once at Startup for flat map & 3D globe water.
#[derive(Resource)]
pub(crate) struct WaterSharedTextures {
    pub wave_normal: Handle<Image>,
    pub globe_wave_normal: Handle<Image>,
    pub globe_coast_mask: Handle<Image>,
    pub flat_coast_mask: Handle<Image>,
}

/// Ensures `WaterSharedTextures` is built and inserted once (safe to call from
/// either `globe` or `map` startup regardless of system ordering).
pub(crate) fn ensure_water_shared_textures(
    world_images: &mut Assets<Image>,
    countries: &[CountryShape],
    globe_wave_normal: Handle<Image>,
) -> WaterSharedTextures {
    let wave_normal = world_images.add(generate_ocean_normal_map(WATER_NORMAL_SIZE));
    let globe_land = crate::globe::rasterize_land_equirect_pub(countries, 1024, 512);
    let globe_coast_mask = world_images.add(build_coast_mask_image(&globe_land, 1024, 512, 10));
    // 2K coastal bathymetry mask matching TERRAIN_TW x TERRAIN_TH for razor-sharp shorelines!
    let flat_land = crate::map::rasterize_land_pub(countries, 2048, 964);
    let flat_coast_mask = world_images.add(build_coast_mask_image(&flat_land, 2048, 964, 18));
    WaterSharedTextures {
        wave_normal,
        globe_wave_normal,
        globe_coast_mask,
        flat_coast_mask,
    }
}

/// Constructs a physically tuned `OceanWaterMaterial` for either the 2.5D Flat
/// Map or the 3D Globe, in Political or Satellite mode.
pub(crate) fn make_ocean_material(
    base_tex: Handle<Image>,
    coast_mask_tex: Handle<Image>,
    wave_normal_tex: Handle<Image>,
    is_globe: bool,
    is_satellite: bool,
) -> OceanWaterMaterial {
    // Unified physical Sun direction matching `HdriPlugin` (`map_sun_dir()` on
    // the 2.5D Strategic Map, `globe_sun_dir()` on the 3D Orbital Globe) so
    // ocean glints, HDRI sky reflections, and 3D mountain lighting align!
    let sun_dir = if is_globe {
        crate::hdri::globe_sun_dir()
    } else {
        crate::hdri::map_sun_dir()
    };
    OceanWaterMaterial {
        params: OceanWaterUniform {
            time_mode: Vec4::new(
                0.0,
                if is_globe { 1.0 } else { 0.0 },
                if is_satellite { 1.0 } else { 0.0 },
                1.0,
            ),
            sun_dir: Vec4::new(
                sun_dir.x,
                sun_dir.y,
                sun_dir.z,
                if is_globe { 0.92 } else { 1.48 },
            ),
            // Deep rich maritime sapphire-cerulean (linear RGB) + pronounced lively wave relief
            deep_color: Vec4::new(0.014, 0.054, 0.116, if is_globe { 0.54 } else { 0.88 }),
            // Crystalline Mediterranean shallow shelf turquoise-azure + crisp shoreline surf
            shallow_color: Vec4::new(0.026, 0.178, 0.242, if is_satellite { 0.48 } else { 0.82 }),
            // Luminous alpine HDRI sky horizon & zenith reflection
            sky_horizon: Vec4::new(0.19, 0.30, 0.43, 1.0),
            sky_zenith: Vec4::new(0.032, 0.082, 0.172, 1.0),
        },
        base_tex,
        coast_mask_tex,
        wave_normal_tex,
    }
}

/// Generates a seamless tileable `size x size` OpenGL tangent-space wave normal
/// map (`nor_gl`, Non-Color linear `Rgba8Unorm`) from multi-octave periodic
/// Gerstner-inspired ocean swells + cross-ripples.
pub(crate) fn generate_ocean_normal_map(size: u32) -> Image {
    let n = size as usize;
    let mut heights = vec![0.0f32; n * n];

    // Periodic integer wave vectors `(kx, ky, amp, phase)` guarantee 100% seamless tiling!
    const WAVES: [(f32, f32, f32, f32); 14] = [
        (1.0, 2.0, 0.34, 0.4),
        (2.0, -1.0, 0.28, 1.7),
        (-3.0, 2.0, 0.22, 2.9),
        (3.0, 3.0, 0.17, 0.8),
        (-4.0, -2.0, 0.15, 4.1),
        (5.0, -3.0, 0.12, 2.2),
        (-2.0, 6.0, 0.10, 5.0),
        (7.0, 4.0, 0.082, 1.1),
        (-6.0, 7.0, 0.072, 3.4),
        (9.0, -5.0, 0.058, 0.5),
        (-11.0, -6.0, 0.046, 2.7),
        (13.0, 8.0, 0.036, 4.8),
        (-15.0, 11.0, 0.028, 1.9),
        (19.0, -14.0, 0.022, 3.6),
    ];

    for y in 0..n {
        let v = y as f32 / n as f32;
        for x in 0..n {
            let u = x as f32 / n as f32;
            let mut h = 0.0f32;
            for &(kx, ky, amp, phase) in &WAVES {
                let a = (u * kx + v * ky) * TAU + phase;
                // Slightly peaked trochoidal wave crests (realistic ocean chop!)
                let s = a.sin();
                h += amp * (s + 0.22 * (2.0 * a).sin());
            }
            heights[y * n + x] = h;
        }
    }

    // Central-difference analytical normal map (OpenGL +X right, +Y up, +Z out)
    let mut data = vec![0u8; n * n * 4];
    let strength = 2.65f32;
    for y in 0..n {
        let ym = (y + n - 1) % n;
        let yp = (y + 1) % n;
        for x in 0..n {
            let xm = (x + n - 1) % n;
            let xp = (x + 1) % n;
            let dhdx = (heights[y * n + xp] - heights[y * n + xm]) * strength;
            let dhdy = (heights[yp * n + x] - heights[ym * n + x]) * strength;
            let normal = Vec3::new(-dhdx, -dhdy, 1.0).normalize();
            let i = (y * n + x) * 4;
            data[i] = ((normal.x * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            data[i + 1] = ((normal.y * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            data[i + 2] = ((normal.z * 0.5 + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8;
            data[i + 3] = 255;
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
        // Non-Color linear normal map!
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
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

/// Builds a smooth linear Non-Color coastal bathymetry texture from a binary
/// land mask (`true = land`, `false = ocean`):
/// - `R`: smooth ocean mask (`0 = land`, `255 = ocean`)
/// - `G`: smooth coastal shallowness (`255` at shore -> `0` in deep ocean)
/// - `B`: open-sea wave exposure (`115` near coasts -> `255` in open ocean)
pub(crate) fn build_coast_mask_image(
    land: &[bool],
    tw: usize,
    th: usize,
    max_shelf_px: u8,
) -> Image {
    let total = tw * th;
    let mut dist = vec![u8::MAX; total];
    let mut frontier: Vec<usize> = Vec::new();
    for (i, &is_land) in land.iter().enumerate() {
        if is_land {
            dist[i] = 0;
            frontier.push(i);
        }
    }
    for d in 1..=max_shelf_px {
        let mut next = Vec::new();
        for &i in &frontier {
            let x = i % tw;
            let y = i / tw;
            for (nx, ny) in [
                ((x + 1) % tw, y),
                ((x + tw - 1) % tw, y),
                (x, y.saturating_sub(1)),
                (x, (y + 1).min(th - 1)),
            ] {
                let j = ny * tw + nx;
                if dist[j] == u8::MAX {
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

    // Float shallow & ocean fields followed by 2 box-blur passes so coastal shelves
    // and surf bands are silky-smooth without any blocky pixel staircases!
    let max_f = f32::from(max_shelf_px).max(1.0);
    let mut shallow_a = vec![0.0f32; total];
    let mut ocean_a = vec![0.0f32; total];
    for i in 0..total {
        if land[i] {
            ocean_a[i] = 0.0;
            shallow_a[i] = 1.0;
        } else {
            ocean_a[i] = 1.0;
            let d = if dist[i] == u8::MAX {
                max_f
            } else {
                f32::from(dist[i])
            };
            shallow_a[i] = (-(d - 0.5).max(0.0) / (max_f * 0.34)).exp();
        }
    }

    let blur_pass = |src: &[f32]| -> Vec<f32> {
        let mut out = vec![0.0f32; total];
        for y in 0..th {
            let ym = y.saturating_sub(1);
            let yp = (y + 1).min(th - 1);
            for x in 0..tw {
                let xm = (x + tw - 1) % tw;
                let xp = (x + 1) % tw;
                let sum = src[ym * tw + xm]
                    + src[ym * tw + x] * 2.0
                    + src[ym * tw + xp]
                    + src[y * tw + xm] * 2.0
                    + src[y * tw + x] * 4.0
                    + src[y * tw + xp] * 2.0
                    + src[yp * tw + xm]
                    + src[yp * tw + x] * 2.0
                    + src[yp * tw + xp];
                out[y * tw + x] = sum / 16.0;
            }
        }
        out
    };

    let shallow_s = blur_pass(&shallow_a);
    let ocean_s = blur_pass(&ocean_a);

    let mut data = vec![0u8; total * 4];
    for i in 0..total {
        let o = ocean_s[i].clamp(0.0, 1.0);
        let sh = shallow_s[i].clamp(0.0, 1.0);
        let open = (1.0 - sh * 0.55).clamp(0.35, 1.0);
        let p = i * 4;
        data[p] = (o * 255.0).round() as u8;
        data[p + 1] = (sh * 255.0).round() as u8;
        data[p + 2] = (open * 255.0).round() as u8;
        data[p + 3] = 255;
    }

    let mut img = Image::new(
        Extent3d {
            width: tw as u32,
            height: th as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        // Non-Color linear mask data!
        TextureFormat::Rgba8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    img
}

/// Advances real-time ocean wave animation across all `OceanWaterMaterial`
/// assets. Materials are written only when time or detail changed: with
/// `reduced_animations` and a still camera nothing is re-uploaded (#106).
fn animate_ocean_water(
    time: Res<Time>,
    view: Res<MapView>,
    settings: Option<Res<GameSettings>>,
    map_cam: Query<&MapCamera>,
    mut materials: ResMut<Assets<OceanWaterMaterial>>,
) {
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced { 0.0 } else { time.delta_secs() };
    let map_h = map_cam.iter().next().map_or(48.0, |c| c.height);
    let flat_lod = ((70.0 - map_h) / 58.0).clamp(0.0, 1.0);

    let stale: Vec<_> = materials
        .iter()
        .filter_map(|(id, mat)| {
            let mut time_mode = mat.params.time_mode;
            time_mode.x = (time_mode.x + dt) % 3600.0;
            if time_mode.y < 0.5 && *view == MapView::Map {
                time_mode.w = flat_lod;
            }
            (time_mode != mat.params.time_mode).then_some((id, time_mode))
        })
        .collect();
    for (id, time_mode) in stale {
        if let Some(mut mat) = materials.get_mut(id) {
            mat.params.time_mode = time_mode;
        }
    }
}

/// Convenience helper for startup resource initialization if needed directly.
#[allow(dead_code)]
pub(crate) fn init_water_shared_textures(world: &mut World) {
    if world.contains_resource::<WaterSharedTextures>() {
        return;
    }
    let countries = load_countries().unwrap_or_default();
    let globe_wave_normal = world
        .resource::<AssetServer>()
        .load_builder()
        .with_settings::<bevy::image::ImageLoaderSettings>(|settings| {
            settings.is_srgb = false;
            settings.sampler =
                bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
                    address_mode_u: bevy::image::ImageAddressMode::Repeat,
                    address_mode_v: bevy::image::ImageAddressMode::Repeat,
                    ..default()
                });
        })
        .load(GLOBE_WAVE_NORMAL_URI);
    let shared = {
        let mut images = world.resource_mut::<Assets<Image>>();
        ensure_water_shared_textures(&mut images, &countries, globe_wave_normal)
    };
    world.insert_resource(shared);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ocean_normal_map_is_linear_unit_normals_and_seamless() {
        let img = generate_ocean_normal_map(64);
        assert_eq!(img.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        assert_eq!(img.texture_descriptor.size.width, 64);
        assert_eq!(img.texture_descriptor.size.height, 64);
        let data = img.data.expect("normal map bytes");
        assert_eq!(data.len(), 64 * 64 * 4);
        // Every texel must encode an outward-facing (+Z > 0) unit normal.
        for px in data.as_chunks::<4>().0 {
            let nx = (px[0] as f32 / 255.0) * 2.0 - 1.0;
            let ny = (px[1] as f32 / 255.0) * 2.0 - 1.0;
            let nz = (px[2] as f32 / 255.0) * 2.0 - 1.0;
            assert!(nz > 0.25, "normal z too low: ({nx},{ny},{nz})");
            let len = (nx * nx + ny * ny + nz * nz).sqrt();
            assert!((len - 1.0).abs() < 0.04, "non-unit normal len={len}");
        }
    }

    #[test]
    fn still_ocean_materials_are_not_rewritten() {
        #[derive(Resource, Default)]
        struct Writes(usize);
        let mut settings = GameSettings::default();
        settings.graphics.reduced_animations = true;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<OceanWaterMaterial>()
            .init_resource::<Writes>()
            .insert_resource(MapView::Map)
            .insert_resource(settings)
            .add_systems(Update, animate_ocean_water)
            .add_systems(
                Last,
                |mut events: MessageReader<AssetEvent<OceanWaterMaterial>>,
                 mut writes: ResMut<Writes>| {
                    writes.0 += events
                        .read()
                        .filter(|event| matches!(event, AssetEvent::Modified { .. }))
                        .count();
                },
            );
        // Strong handles, or the assets are dropped at once.
        let _materials = [false, true].map(|is_globe| {
            let material = make_ocean_material(
                Handle::default(),
                Handle::default(),
                Handle::default(),
                is_globe,
                false,
            );
            app.world_mut()
                .resource_mut::<Assets<OceanWaterMaterial>>()
                .add(material)
        });
        // First frames: the flat map takes its detail level once.
        app.update();
        app.update();
        app.world_mut().resource_mut::<Writes>().0 = 0;
        for _ in 0..20 {
            app.update();
        }
        assert_eq!(app.world().resource::<Writes>().0, 0);

        app.world_mut()
            .resource_mut::<GameSettings>()
            .graphics
            .reduced_animations = false;
        for _ in 0..5 {
            app.update();
        }
        assert!(app.world().resource::<Writes>().0 > 0, "waves must move");
    }

    #[test]
    fn coast_mask_separates_land_coastal_shelf_and_deep_ocean() {
        // 32x16 toy world with a 6x6 island in the middle
        let (tw, th) = (32usize, 16usize);
        let mut land = vec![false; tw * th];
        for y in 5..11 {
            for x in 13..19 {
                land[y * tw + x] = true;
            }
        }
        let img = build_coast_mask_image(&land, tw, th, 8);
        assert_eq!(img.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        let data = img.data.expect("mask bytes");
        let at = |x: usize, y: usize| {
            let p = (y * tw + x) * 4;
            (data[p], data[p + 1], data[p + 2])
        };
        let (land_o, _, _) = at(16, 8);
        let (shore_o, shore_sh, _) = at(20, 8);
        let (deep_o, deep_sh, deep_open) = at(0, 0);
        assert_eq!(land_o, 0, "interior land must have ocean_mask=0");
        assert!(shore_o > 180, "near-shore ocean must have ocean_mask>180");
        assert!(
            shore_sh > deep_sh,
            "coastal shelf {shore_sh} must be shallower than deep sea {deep_sh}"
        );
        assert_eq!(deep_o, 255, "deep ocean must have ocean_mask=255");
        assert!(deep_open > 220, "deep ocean must have full open_sea factor");
    }
}
