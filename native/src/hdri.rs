//! Procedural High-Dynamic-Range (HDRI) Alpine Daylight Sky Cubemap &
//! Synchronized Lighting (`HdriPlugin`).
//!
//! Generates an embedded `128x128x6` IEEE-754 `Rgba16Float` HDRI cubemap at
//! startup modeling physically-inspired Rayleigh sky scattering, a luminous
//! atmospheric horizon, a true HDR solar disc + golden Mie corona, and soft
//! ocean/earth ground bounce.
//!
//! Bevy 0.20's `GeneratedEnvironmentMapLight` automatically convolves this
//! cubemap on the GPU into:
//! - A 32x32x6 Lambertian diffuse irradiance map (giving shadowed mountain
//!   flanks and valleys natural cool azure sky-blue fill instead of dark mud)
//! - A mipmapped 128x128x6 GGX specular radiance map (giving crisp sunlit
//!   reflections on rocky clearcoat, alpine snowcaps, coastal cliffs, jets,
//!   warships, and armored miniatures).
//!
//! Synchronizes the active `DirectionalLight` (`Sun`), `EnvironmentMapLight`,
//! `OceanWaterMaterial` sun vector, and `ScreenSpaceAmbientOcclusion` radius
//! seamlessly between the 2.5D Strategic Map (`+Z` zenith, raking West-South-
//! West alpine sunlight) and the 3D Orbital Globe (`+Y` north).

use std::f32::consts::FRAC_PI_2;

use bevy::{
    asset::RenderAssetUsages,
    light::{EnvironmentMapLight, GeneratedEnvironmentMapLight},
    pbr::ScreenSpaceAmbientOcclusion,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

use crate::{
    camera::{MapCamera, MAP_CAMERA_DIST},
    game::{MapView, PlayPhase},
    water::OceanWaterMaterial,
};

/// Cubemap face resolution (power-of-two, `128x128x6` `Rgba16Float` = 768 KB).
pub const HDRI_FACE_SIZE: u32 = 128;

/// Raking West-South-West alpine sunlight direction for the 2.5D Strategic Map
/// (`+Z` zenith, camera looking north from `-Y`). Illuminates every mountain
/// chain's west/south-west slopes facing the player with crisp warm golden sun
/// while casting east/north-east flanks into rich cool HDRI sky-blue shadow!
pub fn map_sun_dir() -> Vec3 {
    Vec3::new(-0.66, -0.34, 0.68).normalize()
}

/// Orbital sunlight direction for the 3D Globe (`+Y` north).
pub fn globe_sun_dir() -> Vec3 {
    Vec3::new(4.0, 6.0, 8.0).normalize()
}

/// Marker on the primary `DirectionalLight` (`Sun`) so `HdriPlugin` can smoothly
/// align it between 2.5D Map alpine lighting and 3D Orbital Globe lighting.
#[derive(Component)]
pub(crate) struct SceneSun;

/// Holds the procedural HDRI cubemap handle created at Startup.
#[derive(Resource)]
pub(crate) struct ProceduralHdri {
    pub sky_cubemap: Handle<Image>,
}

// Light balance (#180). A lit white surface must stay near 1.0-1.5 after the
// default exposure, so that political colours keep their hue and snow keeps detail.
pub(crate) const MAP_SUN_LUX: f32 = 7_400.0;
pub(crate) const MAP_ENV_INTENSITY: f32 = 460.0;
pub(crate) const MAP_AMBIENT: f32 = 700.0;
pub(crate) const GLOBE_SUN_LUX: f32 = 9_000.0;
pub(crate) const GLOBE_ENV_INTENSITY: f32 = 400.0;
pub(crate) const GLOBE_AMBIENT: f32 = 400.0;

pub struct HdriPlugin;

impl Plugin for HdriPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, setup_procedural_hdri)
            .add_systems(Update, sync_hdri_lighting_and_ssao);
    }
}

fn setup_procedural_hdri(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let sky_cubemap = images.add(generate_alpine_hdri_cubemap(HDRI_FACE_SIZE));
    commands.insert_resource(ProceduralHdri { sky_cubemap });
}

/// Exact IEEE-754 binary32 -> binary16 (`f16`) bit conversion (pure Rust, zero
/// extra crate dependencies) for `TextureFormat::Rgba16Float` HDRI cubemaps.
pub fn f32_to_f16_bits(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exp = ((bits >> 23) & 0xff) as i32;
    let frac = bits & 0x007f_ffff;

    if exp == 0xff {
        // NaN or Infinity -> saturate cleanly to finite max half or NaN
        return if frac != 0 {
            sign | 0x7e00
        } else {
            sign | 0x7c00
        };
    }

    let unbiased = exp - 127;
    if unbiased > 15 {
        // Clamp overflow to finite max half (65504.0) to prevent HDR fireflies
        return sign | 0x7bff;
    }
    if unbiased < -24 {
        return sign;
    }
    if unbiased < -14 {
        // Subnormal half
        let mant = frac | 0x0080_0000;
        let shift = (-14 - unbiased) + 13;
        let rounded = (mant + (1u32 << (shift - 1))) >> shift;
        return sign | (rounded as u16);
    }

    let half_exp = ((unbiased + 15) as u16) << 10;
    let half_frac = ((frac + 0x1000) >> 13) as u16;
    sign | half_exp.wrapping_add(half_frac)
}

/// Maps cubemap face index (`0..6`: `+X, -X, +Y, -Y, +Z, -Z`) and UV `[0, 1]`
/// to Bevy's cubemap direction vector (exact match to `sample_cube_dir` in
/// `bevy_pbr::render::utils.wesl`).
fn cube_face_dir(face: u32, u: f32, v: f32) -> Vec3 {
    let ux = 2.0 * u - 1.0;
    let vy = 2.0 * v - 1.0;
    let d = match face {
        0 => Vec3::new(1.0, -vy, -ux),  // +X
        1 => Vec3::new(-1.0, -vy, ux),  // -X
        2 => Vec3::new(ux, 1.0, vy),    // +Y
        3 => Vec3::new(ux, -1.0, -vy),  // -Y
        4 => Vec3::new(ux, -vy, 1.0),   // +Z
        5 => Vec3::new(-ux, -vy, -1.0), // -Z
        _ => Vec3::Z,
    };
    d.normalize()
}

/// Evaluates linear HDR sky radiance `(R, G, B)` for a world-space ray
/// direction where `+Z` is sky zenith (`2.5D Strategic Map` native orientation)
/// and the sun sits at `map_sun_dir()`.
pub fn evaluate_alpine_hdri_radiance(world_dir: Vec3) -> Vec3 {
    let dir = world_dir.normalize_or(Vec3::Z);
    let sun = map_sun_dir();
    let up = dir.z; // +Z is sky zenith on the 2.5D Strategic Map!

    if up >= 0.0 {
        // Physically inspired Rayleigh daylight sky dome:
        // Rich cerulean zenith -> luminous clean azure mid-sky -> bright warm-neutral horizon.
        let zenith = Vec3::new(0.16, 0.38, 0.88);
        let mid_sky = Vec3::new(0.36, 0.60, 0.96);
        let horizon = Vec3::new(0.86, 0.90, 0.96);

        let t_mid = (1.0 - up).powf(1.65);
        let t_hor = (1.0 - up).powf(5.2);
        let mut sky = zenith.lerp(mid_sky, t_mid).lerp(horizon, t_hor);

        // Warm golden horizon haze concentrated toward the solar azimuth
        let sun_dot = dir.dot(sun).max(0.0);
        let mie_wide = sun_dot.powf(6.0);
        let mie_corona = sun_dot.powf(64.0);
        let sun_disc = ((sun_dot - 0.9965) / 0.0025).clamp(0.0, 1.0);

        sky += Vec3::new(0.55, 0.42, 0.24) * (mie_wide * (0.38 + 0.62 * t_hor));
        sky += Vec3::new(4.2, 3.6, 2.7) * mie_corona;
        // True HDR solar disc (drives glistening specular glints on snow, water & steel!)
        sky += Vec3::new(22.0, 19.5, 15.0) * (sun_disc * sun_disc);

        // Soft high-altitude cirrus luminance variation so reflections feel alive
        let azimuth = dir.y.atan2(dir.x);
        let cirrus = (0.5 + 0.5 * (azimuth * 3.0 + up * 9.0).sin() * (azimuth * 5.0 - 1.2).cos())
            * ((1.0 - up) * up * 4.0).clamp(0.0, 1.0);
        sky += Vec3::new(0.12, 0.14, 0.17) * cirrus;

        sky
    } else {
        // Lower hemisphere: soft maritime-earth bounce so coastal cliffs and
        // shaded overhangs never clip to dead black.
        let down = (-up).clamp(0.0, 1.0);
        let horizon_bounce = Vec3::new(0.20, 0.26, 0.34);
        let deep_earth = Vec3::new(0.05, 0.08, 0.13);
        horizon_bounce.lerp(deep_earth, down.powf(0.55))
    }
}

/// Generates a `size x size x 6` `Rgba16Float` HDRI cubemap `Image` compatible
/// with Bevy 0.20's `GeneratedEnvironmentMapLight` GPU prefiltering pipeline.
pub(crate) fn generate_alpine_hdri_cubemap(size: u32) -> Image {
    let s = size as usize;
    let mut bytes = Vec::with_capacity(6 * s * s * 8);
    let one_f16 = f32_to_f16_bits(1.0).to_le_bytes();

    for face in 0..6u32 {
        for y in 0..s {
            let v = (y as f32 + 0.5) / s as f32;
            for x in 0..s {
                let u = (x as f32 + 0.5) / s as f32;
                let cube_d = cube_face_dir(face, u, v);
                // Invert Bevy's left-handed cubemap Z flip (`sample_dir.z = -sample_dir.z`)
                // so unrotated world `+Z` maps directly to zenith!
                let world_dir = Vec3::new(cube_d.x, cube_d.y, -cube_d.z);
                let rgb = evaluate_alpine_hdri_radiance(world_dir);
                bytes.extend_from_slice(&f32_to_f16_bits(rgb.x).to_le_bytes());
                bytes.extend_from_slice(&f32_to_f16_bits(rgb.y).to_le_bytes());
                bytes.extend_from_slice(&f32_to_f16_bits(rgb.z).to_le_bytes());
                bytes.extend_from_slice(&one_f16);
            }
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        bytes,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image
}

/// Keeps the HDRI environment lighting, primary Sun direction, water shader
/// sun reflection vector, and SSAO radius calibrated for the active view
/// (2.5D Strategic Map vs 3D Orbital Globe).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn sync_hdri_lighting_and_ssao(
    phase: Res<State<PlayPhase>>,
    view: Res<State<MapView>>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut suns: Query<(&mut DirectionalLight, &mut Transform), With<SceneSun>>,
    mut cameras: Query<(
        &MapCamera,
        Option<&mut GeneratedEnvironmentMapLight>,
        Option<&mut EnvironmentMapLight>,
        Option<&mut ScreenSpaceAmbientOcclusion>,
    )>,
    mut water_materials: ResMut<Assets<OceanWaterMaterial>>,
    mut last_show_map: Local<Option<bool>>,
) {
    let show_map = *phase == PlayPhase::Running && *view == MapView::Map;

    // Update SSAO view-space radius smoothly as the 2.5D orthographic camera zooms!
    // In Bevy's VBAO compute shader, `sample_scale = (-0.5 * radius * clip_x) / view_z`,
    // and on our 2.5D orthographic map `view_z ≈ -MAP_CAMERA_DIST (-90.0)`, so scaling
    // `radius` proportionally to `map.height * MAP_CAMERA_DIST` yields crisp, consistent
    // screen-space crevice occlusion in mountain valleys, foothills, and cliff bases!
    for (map_cam, gen_env, env_light, ssao) in &mut cameras {
        if let Some(mut ssao) = ssao {
            if show_map {
                let target_radius = (map_cam.height * 0.055 * MAP_CAMERA_DIST).clamp(28.0, 260.0);
                if (ssao.radius - target_radius).abs() > 0.5 {
                    ssao.radius = target_radius;
                }
                if (ssao.constant_object_thickness - 0.85).abs() > 0.01 {
                    ssao.constant_object_thickness = 0.85;
                }
            } else {
                if (ssao.radius - 0.35).abs() > 0.01 {
                    ssao.radius = 0.35;
                }
                if (ssao.constant_object_thickness - 0.22).abs() > 0.01 {
                    ssao.constant_object_thickness = 0.22;
                }
            }
        }

        // Sync HDRI intensity & orientation between 2.5D Map (+Z zenith alpine sky)
        // and 3D Globe (+Y orbital daylight/space balance).
        if *last_show_map != Some(show_map) {
            let (hdri_intensity, hdri_rot) = if show_map {
                (MAP_ENV_INTENSITY, Quat::IDENTITY)
            } else {
                (GLOBE_ENV_INTENSITY, Quat::from_rotation_x(-FRAC_PI_2))
            };
            if let Some(mut gen) = gen_env {
                gen.intensity = hdri_intensity;
                gen.rotation = hdri_rot;
            }
            if let Some(mut env) = env_light {
                env.intensity = hdri_intensity;
                env.rotation = hdri_rot;
            }
        }
    }

    if *last_show_map == Some(show_map) {
        return;
    }
    *last_show_map = Some(show_map);

    // Keep GlobalAmbientLight low so real HDRI sky IBL + SSAO + 2K baked horizon AO
    // carve rich, atmospheric sky-blue valley depth without washing out shadows!
    if show_map {
        ambient.color = Color::srgb(0.98, 0.95, 0.91);
        ambient.brightness = MAP_AMBIENT;
    } else {
        ambient.color = Color::srgb(0.86, 0.91, 0.98);
        ambient.brightness = GLOBE_AMBIENT;
    }

    let sun_dir = if show_map {
        map_sun_dir()
    } else {
        globe_sun_dir()
    };
    for (mut light, mut tf) in &mut suns {
        *tf = Transform::from_translation(sun_dir * 12.0).looking_at(Vec3::ZERO, Vec3::Y);
        if show_map {
            // Crisp warm sunlit alpine key light (golden-daylight 5400K tint)
            light.color = Color::srgb(1.0, 0.96, 0.89);
            light.illuminance = MAP_SUN_LUX;
        } else {
            light.color = Color::WHITE;
            light.illuminance = GLOBE_SUN_LUX;
        }
    }

    // Keep the 2.5D ocean water shader's sun highlight & reflections synchronized
    // with the active HDRI sun direction!
    for (_, mat) in water_materials.iter_mut() {
        let is_globe = mat.params.time_mode.y > 0.5;
        let dir = if is_globe {
            globe_sun_dir()
        } else {
            map_sun_dir()
        };
        mat.params.sun_dir.x = dir.x;
        mat.params.sun_dir.y = dir.y;
        mat.params.sun_dir.z = dir.z;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f16_encoder_handles_zero_unit_and_hdr_values() {
        assert_eq!(f32_to_f16_bits(0.0), 0x0000);
        assert_eq!(f32_to_f16_bits(1.0), 0x3c00);
        assert_eq!(f32_to_f16_bits(2.0), 0x4000);
        assert_eq!(f32_to_f16_bits(0.5), 0x3800);
        // Large HDR sun radiance stays finite (never Inf/NaN)
        let hdr_sun = f32_to_f16_bits(26.0);
        assert!(hdr_sun > 0x4000 && hdr_sun < 0x7c00);
        assert_eq!(f32_to_f16_bits(100_000.0), 0x7bff);
    }

    #[test]
    fn alpine_hdri_has_cool_blue_zenith_and_hdr_solar_peak() {
        let zenith = evaluate_alpine_hdri_radiance(Vec3::Z);
        let sun = evaluate_alpine_hdri_radiance(map_sun_dir());
        let nadir = evaluate_alpine_hdri_radiance(-Vec3::Z);
        assert!(
            zenith.z > zenith.x * 2.0,
            "Zenith sky should be cool azure blue: {zenith:?}"
        );
        assert!(
            sun.x > 15.0 && sun.y > 12.0,
            "Solar disc should be true HDR > 12.0: {sun:?}"
        );
        assert!(
            nadir.length() < zenith.length() * 0.4,
            "Ground bounce should be much darker than sky zenith: {nadir:?}"
        );
    }

    #[test]
    fn generated_hdri_cubemap_has_valid_cube_descriptor_and_byte_size() {
        let img = generate_alpine_hdri_cubemap(32);
        assert_eq!(img.texture_descriptor.format, TextureFormat::Rgba16Float);
        assert_eq!(img.texture_descriptor.size.width, 32);
        assert_eq!(img.texture_descriptor.size.height, 32);
        assert_eq!(img.texture_descriptor.size.depth_or_array_layers, 6);
        assert_eq!(
            img.texture_view_descriptor.and_then(|d| d.dimension),
            Some(TextureViewDimension::Cube)
        );
        assert_eq!(img.data.expect("hdri data").len(), 6 * 32 * 32 * 8);
    }
}
