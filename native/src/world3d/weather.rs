//! Cold-Weather Volumetric Mist & Seasonal Winter Clouds (`world3d/weather.rs`).
//!
//! Renders delicate, translucent FBM/Worley volumetric mist & high-altitude
//! clouds (`VolumetricSmokeMaterial`, kind = 2) drifting serenely over cold
//! sub-Arctic, high-Alpine, and winter-season regions on the 2.5D strategic
//! map and the 3D globe — reacting naturally to the simulated calendar month
//! (`GameClock`) while keeping international borders, cities, and combat legible.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::countries::{lat_lon_to_vec3, GlobeSurface, MapSurface};
use crate::game::{GameClock, MapView, PlayPhase};
use crate::globe::{AtmosphereSurface, GLOBE_RADIUS};
use crate::map::flat_project;
use crate::settings::GameSettings;
use crate::vfx_smoke::{BillboardVfx, VolumetricVfxAssets};

#[derive(Resource, Default)]
pub(crate) struct WeatherCloudSync {
    season_key: Option<u8>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CloudSurface {
    Map,
    Globe,
}

#[derive(Component)]
pub(crate) struct ColdWeatherCloud {
    base_lat: f32,
    base_lon: f32,
    drift_span_lon: f32,
    drift_speed: f32,
    phase: f32,
    altitude: f32,
    scale_x: f32,
    scale_y: f32,
    surface: CloudSurface,
}

#[derive(Clone, Copy)]
struct CloudBankSeed {
    lat: f32,
    lon: f32,
    span_lon: f32,
    speed: f32,
    alt: f32,
    sx: f32,
    sy: f32,
    variant: usize,
    /// `0` = permanent cold/alpine/arctic, `1` = Northern winter (Nov-Mar),
    /// `2` = Southern winter (May-Sep).
    season: u8,
}

const GLOBE_CLOUD_SCALE_FROM_MAP: f32 = 0.026;
const GLOBE_CLOUD_ALTITUDE: f32 = 0.055;

fn globe_cloud_transform(
    lat: f32,
    lon: f32,
    altitude: f32,
    scale_x: f32,
    scale_y: f32,
    breathe: f32,
) -> Transform {
    Transform::from_translation(lat_lon_to_vec3(lat, lon, GLOBE_RADIUS + altitude))
        .with_scale(Vec3::new(scale_x * breathe, scale_y * breathe, 1.0))
}

/// Curated atmospheric mist & winter cloud banks over real cold/alpine regions.
const COLD_CLOUD_BANKS: &[CloudBankSeed] = &[
    // --- Permanent Arctic, Sub-Arctic & High-Mountain Cold Zones ---
    CloudBankSeed {
        lat: 67.5,
        lon: 74.0,
        span_lon: 9.0,
        speed: 0.018,
        alt: 2.3,
        sx: 14.5,
        sy: 9.2,
        variant: 0,
        season: 0,
    }, // Western Siberia
    CloudBankSeed {
        lat: 65.0,
        lon: 116.0,
        span_lon: 11.0,
        speed: 0.015,
        alt: 2.5,
        sx: 16.5,
        sy: 10.0,
        variant: 1,
        season: 0,
    }, // Central Siberia / Yakutia
    CloudBankSeed {
        lat: 68.5,
        lon: 148.0,
        span_lon: 10.0,
        speed: 0.017,
        alt: 2.4,
        sx: 14.0,
        sy: 8.8,
        variant: 2,
        season: 0,
    }, // Far East Arctic Russia
    CloudBankSeed {
        lat: 64.0,
        lon: 14.0,
        span_lon: 5.5,
        speed: 0.022,
        alt: 2.1,
        sx: 8.8,
        sy: 6.2,
        variant: 3,
        season: 0,
    }, // Scandinavian Fjells / Norway
    CloudBankSeed {
        lat: 64.8,
        lon: -19.0,
        span_lon: 5.0,
        speed: 0.024,
        alt: 2.0,
        sx: 7.5,
        sy: 5.4,
        variant: 1,
        season: 0,
    }, // Iceland North Atlantic mist
    CloudBankSeed {
        lat: 71.0,
        lon: -42.0,
        span_lon: 8.0,
        speed: 0.014,
        alt: 2.6,
        sx: 15.0,
        sy: 10.5,
        variant: 0,
        season: 0,
    }, // Greenland Ice Sheet
    CloudBankSeed {
        lat: 61.5,
        lon: -102.0,
        span_lon: 10.0,
        speed: 0.019,
        alt: 2.4,
        sx: 15.0,
        sy: 9.5,
        variant: 1,
        season: 0,
    }, // Northern Canada / Nunavut
    CloudBankSeed {
        lat: 63.5,
        lon: -151.0,
        span_lon: 7.0,
        speed: 0.020,
        alt: 2.5,
        sx: 11.0,
        sy: 7.5,
        variant: 2,
        season: 0,
    }, // Alaska Range
    CloudBankSeed {
        lat: 46.5,
        lon: 9.8,
        span_lon: 3.4,
        speed: 0.025,
        alt: 2.2,
        sx: 6.2,
        sy: 4.2,
        variant: 2,
        season: 0,
    }, // High Alps alpine mist veil
    CloudBankSeed {
        lat: 30.2,
        lon: 84.5,
        span_lon: 6.5,
        speed: 0.018,
        alt: 2.9,
        sx: 11.5,
        sy: 6.8,
        variant: 0,
        season: 0,
    }, // High Himalayas / Tibet
    CloudBankSeed {
        lat: -48.5,
        lon: -72.0,
        span_lon: 4.5,
        speed: 0.026,
        alt: 2.2,
        sx: 8.0,
        sy: 5.8,
        variant: 1,
        season: 0,
    }, // Patagonia / Southern Andes
    // --- Northern Hemisphere Winter Mist & Drifting Clouds (Nov – Mar, active Jan 2026!) ---
    CloudBankSeed {
        lat: 57.5,
        lon: 39.0,
        span_lon: 7.5,
        speed: 0.021,
        alt: 2.0,
        sx: 11.5,
        sy: 7.4,
        variant: 2,
        season: 1,
    }, // Central European Russia winter haze
    CloudBankSeed {
        lat: 51.8,
        lon: 33.5,
        span_lon: 5.5,
        speed: 0.024,
        alt: 1.9,
        sx: 8.2,
        sy: 5.4,
        variant: 2,
        season: 1,
    }, // Northern Ukraine / Belarus winter mist
    CloudBankSeed {
        lat: 58.2,
        lon: 25.5,
        span_lon: 5.0,
        speed: 0.022,
        alt: 1.9,
        sx: 8.0,
        sy: 5.2,
        variant: 1,
        season: 1,
    }, // Baltics / Finland winter fog
    CloudBankSeed {
        lat: 49.2,
        lon: 18.8,
        span_lon: 4.5,
        speed: 0.024,
        alt: 2.0,
        sx: 7.4,
        sy: 4.8,
        variant: 2,
        season: 1,
    }, // Carpathians / Central Europe winter clouds
    CloudBankSeed {
        lat: 47.4,
        lon: 13.4,
        span_lon: 3.2,
        speed: 0.026,
        alt: 2.1,
        sx: 5.8,
        sy: 4.0,
        variant: 2,
        season: 1,
    }, // Austrian / Swiss Eastern Alps winter mist
    CloudBankSeed {
        lat: 57.0,
        lon: -4.2,
        span_lon: 3.5,
        speed: 0.028,
        alt: 1.8,
        sx: 6.0,
        sy: 4.4,
        variant: 1,
        season: 1,
    }, // Scottish Highlands winter fog
    CloudBankSeed {
        lat: 51.5,
        lon: -88.0,
        span_lon: 8.5,
        speed: 0.020,
        alt: 2.1,
        sx: 12.5,
        sy: 7.8,
        variant: 0,
        season: 1,
    }, // Ontario / Great Lakes winter storm band
    CloudBankSeed {
        lat: 46.8,
        lon: -112.0,
        span_lon: 6.0,
        speed: 0.022,
        alt: 2.4,
        sx: 9.5,
        sy: 6.2,
        variant: 1,
        season: 1,
    }, // Northern Rockies winter cloud deck
    CloudBankSeed {
        lat: 43.2,
        lon: 142.5,
        span_lon: 4.0,
        speed: 0.025,
        alt: 2.0,
        sx: 6.4,
        sy: 4.5,
        variant: 2,
        season: 1,
    }, // Hokkaido / Sea of Japan winter mist
    // --- Southern Hemisphere Winter Mist & Clouds (May – Sep) ---
    CloudBankSeed {
        lat: -38.0,
        lon: -71.0,
        span_lon: 4.5,
        speed: 0.024,
        alt: 2.3,
        sx: 7.8,
        sy: 5.5,
        variant: 1,
        season: 2,
    }, // Central/Southern Andes winter clouds
    CloudBankSeed {
        lat: -43.5,
        lon: 170.5,
        span_lon: 3.8,
        speed: 0.026,
        alt: 2.1,
        sx: 6.4,
        sy: 4.4,
        variant: 2,
        season: 2,
    }, // New Zealand Southern Alps winter mist
    CloudBankSeed {
        lat: -36.5,
        lon: 148.2,
        span_lon: 3.5,
        speed: 0.022,
        alt: 1.9,
        sx: 5.8,
        sy: 4.2,
        variant: 2,
        season: 2,
    }, // Australian Snowy Mountains winter haze
];

/// Maps calendar month `0..=11` to seasonal weather bucket:
/// `1` = Northern winter (Nov..Mar), `2` = Southern winter (May..Sep), `0` = equinox/mild.
pub(crate) fn active_winter_hemisphere(month_index: u8) -> u8 {
    match month_index {
        0..=2 | 10..=11 => 1,
        4..=8 => 2,
        _ => 0,
    }
}

/// Spawns or refreshes cold-weather volumetric mist & winter cloud layers on
/// the 2.5D strategic map and the 3D globe when the play phase or season changes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn sync_cold_weather_clouds(
    mut commands: Commands,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    clock: Res<GameClock>,
    volumetric: Option<Res<VolumetricVfxAssets>>,
    existing: Query<Entity, With<ColdWeatherCloud>>,
    mut sync: ResMut<WeatherCloudSync>,
) {
    if *phase != PlayPhase::Running {
        if sync.season_key.is_some() {
            for e in &existing {
                commands.entity(e).despawn();
            }
            sync.season_key = None;
        }
        return;
    }

    let Some(vfx) = volumetric else {
        return;
    };

    let season = active_winter_hemisphere(clock.month_index());
    if sync.season_key == Some(season) {
        return;
    }
    sync.season_key = Some(season);

    for e in &existing {
        commands.entity(e).despawn();
    }

    let (map_vis, globe_vis) = if *view == MapView::Map {
        (Visibility::Visible, Visibility::Hidden)
    } else {
        (Visibility::Hidden, Visibility::Visible)
    };

    for (idx, seed) in COLD_CLOUD_BANKS.iter().enumerate() {
        if seed.season != 0 && seed.season != season {
            continue;
        }
        let p = flat_project(f64::from(seed.lon), f64::from(seed.lat));
        let gz = crate::terrain::flat_surface_z_xy(p.x, p.y);
        let phase_init = (idx as f32 * 0.37).fract();
        let roll = (idx as f32 * 1.17).rem_euclid(TAU);
        let roll_speed = 0.012 * if idx % 2 == 0 { 1.0 } else { -1.0 };
        commands.spawn((
            Name::new(format!("ColdWeatherCloud Map {idx}")),
            MapSurface,
            map_vis,
            Mesh3d(vfx.billboard_quad.clone()),
            MeshMaterial3d(vfx.winter_mist(seed.variant)),
            Transform::from_xyz(p.x, p.y, gz + seed.alt)
                .with_scale(Vec3::new(seed.sx, seed.sy, 1.0)),
            BillboardVfx {
                roll,
                roll_speed,
                cloud_layer: true,
            },
            ColdWeatherCloud {
                base_lat: seed.lat,
                base_lon: seed.lon,
                drift_span_lon: seed.span_lon,
                drift_speed: seed.speed,
                phase: phase_init,
                altitude: seed.alt,
                scale_x: seed.sx,
                scale_y: seed.sy,
                surface: CloudSurface::Map,
            },
            Pickable::IGNORE,
        ));

        let globe_scale_x = seed.sx * GLOBE_CLOUD_SCALE_FROM_MAP;
        let globe_scale_y = seed.sy * GLOBE_CLOUD_SCALE_FROM_MAP;
        commands.spawn((
            Name::new(format!("ColdWeatherCloud Globe {idx}")),
            GlobeSurface,
            AtmosphereSurface,
            globe_vis,
            Mesh3d(vfx.billboard_quad.clone()),
            MeshMaterial3d(vfx.winter_mist(seed.variant)),
            globe_cloud_transform(
                seed.lat,
                seed.lon,
                GLOBE_CLOUD_ALTITUDE,
                globe_scale_x,
                globe_scale_y,
                1.0,
            ),
            BillboardVfx {
                roll,
                roll_speed,
                cloud_layer: false,
            },
            ColdWeatherCloud {
                base_lat: seed.lat,
                base_lon: seed.lon,
                drift_span_lon: seed.span_lon,
                drift_speed: seed.speed,
                phase: phase_init,
                altitude: GLOBE_CLOUD_ALTITUDE,
                scale_x: globe_scale_x,
                scale_y: globe_scale_y,
                surface: CloudSurface::Globe,
            },
            Pickable::IGNORE,
        ));
    }
}

/// Drifts cold-weather mist & winter cloud layers on the active view while
/// preserving billboard orientation and freezing the hidden view's phase.
pub(crate) fn animate_cold_weather_clouds(
    time: Res<Time>,
    phase: Res<PlayPhase>,
    view: Res<MapView>,
    settings: Option<Res<GameSettings>>,
    mut clouds: Query<(&mut ColdWeatherCloud, &mut Transform)>,
) {
    if *phase != PlayPhase::Running {
        return;
    }
    let reduced = settings
        .as_deref()
        .is_some_and(|s| s.graphics.reduced_animations);
    let dt = if reduced { 0.0 } else { time.delta_secs() };
    let animate_map = *view == MapView::Map;

    for (mut cloud, mut tf) in &mut clouds {
        if animate_map != (cloud.surface == CloudSurface::Map) {
            continue;
        }
        cloud.phase = (cloud.phase + cloud.drift_speed * dt).fract();
        let angle = cloud.phase * TAU;
        // Smooth figure-8 gentle prevailing wind drift over the cold region
        let cur_lon = cloud.base_lon + angle.sin() * (cloud.drift_span_lon * 0.5);
        let cur_lat = (cloud.base_lat + (angle * 2.0).sin() * 0.85).clamp(-80.0, 80.0);
        let breathe = 0.94 + 0.08 * (angle * 2.0).sin();
        match cloud.surface {
            CloudSurface::Map => {
                let p = flat_project(f64::from(cur_lon), f64::from(cur_lat));
                let gz = crate::terrain::flat_surface_z_xy(p.x, p.y);
                tf.translation = Vec3::new(p.x, p.y, gz + cloud.altitude);
                tf.scale = Vec3::new(cloud.scale_x * breathe, cloud.scale_y * breathe, 1.0);
            }
            CloudSurface::Globe => {
                let globe_tf = globe_cloud_transform(
                    cur_lat,
                    cur_lon,
                    cloud.altitude,
                    cloud.scale_x,
                    cloud.scale_y,
                    breathe,
                );
                tf.translation = globe_tf.translation;
                tf.scale = globe_tf.scale;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn northern_winter_is_active_in_january_and_southern_winter_in_july() {
        assert_eq!(active_winter_hemisphere(0), 1); // January (Day-0 2026)
        assert_eq!(active_winter_hemisphere(11), 1); // December
        assert_eq!(active_winter_hemisphere(6), 2); // July
        assert_eq!(active_winter_hemisphere(3), 0); // April
    }

    #[test]
    fn globe_clouds_stay_above_the_shell_and_use_compact_globe_scale() {
        for seed in COLD_CLOUD_BANKS {
            let scale_x = seed.sx * GLOBE_CLOUD_SCALE_FROM_MAP;
            let scale_y = seed.sy * GLOBE_CLOUD_SCALE_FROM_MAP;
            let transform = globe_cloud_transform(
                seed.lat,
                seed.lon,
                GLOBE_CLOUD_ALTITUDE,
                scale_x,
                scale_y,
                1.0,
            );
            let radius = transform.translation.length();
            assert!((radius - (GLOBE_RADIUS + GLOBE_CLOUD_ALTITUDE)).abs() < 1e-4);
            assert!(transform.scale.x > 0.0 && transform.scale.x < 0.5);
            assert!(transform.scale.y > 0.0 && transform.scale.y < 0.5);
            assert!(transform.scale.x < seed.sx && transform.scale.y < seed.sy);
        }
    }
}
