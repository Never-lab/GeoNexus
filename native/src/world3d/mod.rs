//! Physical 3D world entities, embedded CC0 `.glb` + user Blender `.glb`
//! drop-in asset pipeline, sculpted bespoke hero meshes, live 2.5D flat-map
//! traffic, naval chokepoint task forces, war front miniatures, and tactical VFX.

pub mod infra;
pub mod military;
pub mod models;
pub mod sculpt;

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::countries::lat_lon_to_vec3;
use crate::globe::GLOBE_RADIUS;
use crate::map::flat_project;

pub struct World3dPlugin;

impl Plugin for World3dPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<models::BlenderModelOverrides>()
            .init_resource::<models::BuiltinGlbCatalog>()
            .init_resource::<infra::MapInfraSync>()
            .init_resource::<infra::MapTrafficSync>()
            .init_resource::<infra::CitySkylineSync>()
            .init_resource::<military::Military3dSync>()
            .add_systems(
                Startup,
                (
                    models::init_world3d_palette,
                    models::load_builtin_glb_models,
                    models::scan_blender_glb_overrides,
                ),
            )
            .add_systems(
                Update,
                (
                    infra::sync_map_infrastructure,
                    infra::sync_city_skylines,
                    infra::sync_map_traffic,
                    infra::animate_map_traffic,
                    infra::animate_world3d_parts,
                    military::sync_chokepoint_fleets,
                    military::sync_war_front_units,
                    military::drain_tactical_vfx,
                    military::animate_military_and_vfx,
                ),
            );
    }
}

/// Transform that seats a Y-up 3D miniature flush on the 2.5D flat map plane
/// (`z = altitude`, with Blender `+Y` rotated onto map `+Z` up and `heading_rad`
/// rotating around the vertical axis).
pub(crate) fn map_ground_transform(
    lat: f32,
    lon: f32,
    altitude: f32,
    scale: f32,
    heading_rad: f32,
) -> Transform {
    let p = flat_project(f64::from(lon), f64::from(lat));
    let yaw = Quat::from_rotation_z(heading_rad);
    let y_up_to_z_up = Quat::from_rotation_x(FRAC_PI_2);
    Transform {
        translation: Vec3::new(p.x, p.y, altitude),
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

/// Physical diorama scale for 3D miniatures on the 2.5D flat map:
/// keeps a real physical world footprint as you zoom in close (`height < 32`)
/// so zooming 4.5x closer actually makes buildings, turbines, skyscrapers,
/// tanks and carriers grow dramatically larger and crystal-clear on screen!
pub(crate) fn map_unit_scale(map_height: f32, base: f32) -> f32 {
    let factor = if map_height <= 32.0 {
        // Real physical size in diorama close-up (gently shrinks only at ultra-close
        // zoom < 8 so giant cities still frame comfortably).
        (0.88 + (map_height - 10.0) * 0.006).clamp(0.76, 1.02)
    } else {
        (map_height / 32.0).clamp(1.0, 1.65)
    };
    base * factor
}
