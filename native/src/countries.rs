use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use geo::{Coord, LineString, Polygon, TriangulateEarcut};
use geojson::{GeoJson, Geometry, GeometryValue};

use crate::blocs::BlocId;
use crate::economy::NationEconomy;
use crate::game::{GlobePresentation, MapMode};
use crate::globe::{setup_globe_textures, GlobeTextures, GLOBE_RADIUS};
use crate::picking::{nation_look, NationFocus};

pub(crate) const COUNTRY_RADIUS: f32 = GLOBE_RADIUS + 0.009;
pub(crate) const BORDER_RADIUS: f32 = GLOBE_RADIUS + 0.013;
const COAST_RADIUS: f32 = GLOBE_RADIUS + 0.0124;
/// Half-width of international land borders on the 3D globe: razor-crisp and
/// delicate (full width 0.0025 on R=2.0) instead of heavy black bars.
const BORDER_HALF_WIDTH: f32 = 0.00125;
/// Finer maritime shoreline half-width for coastlines on the 3D globe.
const COAST_HALF_WIDTH: f32 = 0.00080;

#[derive(Component)]
pub struct GlobeSurface;

#[derive(Component)]
pub struct MapSurface;

pub struct CountriesPlugin;

impl Plugin for CountriesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_countries.after(setup_globe_textures))
            .add_systems(Update, (recolor_nations_by_mode, sync_player_outline));
    }
}

/// Brass frontier of the player's nation on the satellite views.
#[derive(Component)]
struct PlayerOutline;

/// Half-widths of that frontier: flat map (degrees) and globe (world units).
const OUTLINE_HALF_WIDTH_MAP: f32 = 0.07;
const OUTLINE_HALF_WIDTH_GLOBE: f32 = 0.0035;

/// Satellite hides the political fills, so the player's nation keeps a frontier
/// drawn around it and Blue Marble stays uncovered (#185). Meshes are rebuilt
/// only when the presentation or the player changes.
#[allow(clippy::too_many_arguments)]
fn sync_player_outline(
    mut commands: Commands,
    presentation: Res<GlobePresentation>,
    player: Option<Res<crate::economy::PlayerNation>>,
    land: Option<Res<CountryLandIndex>>,
    existing: Query<Entity, With<PlayerOutline>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut built: Local<Option<(bool, &'static str)>>,
) {
    let (Some(player), Some(land)) = (player, land) else {
        return;
    };
    let wanted = (*presentation == GlobePresentation::Geographic, player.iso());
    if *built == Some(wanted) {
        return;
    }
    *built = Some(wanted);
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    if !wanted.0 {
        return;
    }
    let material = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.84, 0.40),
        unlit: true,
        ..default()
    });
    let edges: Vec<((f64, f64), (f64, f64))> = land
        .exteriors(wanted.1)
        .flat_map(|ring| ring.windows(2).map(|w| (w[0], w[1])))
        .filter(|(a, b)| a != b)
        .collect();
    let flat: Vec<(Vec2, Vec2)> = edges
        .iter()
        .map(|&((ax, ay), (bx, by))| {
            (
                crate::map::flat_project(ax, ay),
                crate::map::flat_project(bx, by),
            )
        })
        .collect();
    let radius = BORDER_RADIUS + 0.002;
    let globe: Vec<BorderSegment3> = edges
        .iter()
        .map(|&((ax, ay), (bx, by))| {
            (
                lat_lon_to_vec3(ay as f32, ax as f32, radius),
                lat_lon_to_vec3(by as f32, bx as f32, radius),
            )
        })
        .collect();
    commands.spawn((
        Name::new("Map PlayerOutline"),
        PlayerOutline,
        MapSurface,
        Pickable::IGNORE,
        Mesh3d(meshes.add(crate::map::flat_borders_mesh_w(
            &flat,
            0.02,
            OUTLINE_HALF_WIDTH_MAP,
        ))),
        MeshMaterial3d(material.clone()),
        Visibility::Hidden,
    ));
    commands.spawn((
        Name::new("Globe PlayerOutline"),
        PlayerOutline,
        GlobeSurface,
        Pickable::IGNORE,
        Mesh3d(meshes.add(ribbon_mesh_from_segments(
            &globe,
            radius,
            OUTLINE_HALF_WIDTH_GLOBE,
        ))),
        MeshMaterial3d(material),
        Visibility::Hidden,
    ));
}

#[derive(Component)]
pub struct Nation {
    pub iso_num: String,
    pub name: String,
}

/// `(lat, lon)` centroid plus visual mainland span (`lon_span`, `lat_span`,
/// `major_span` in degrees) and cartographic tilt angle (`label_angle` in
/// radians, positive = NW→SE) so country names stretch across the territory.
#[derive(Component)]
pub struct NationCentroid {
    pub lat_lon: (f32, f32),
    pub lon_span: f32,
    pub lat_span: f32,
    pub major_span: f32,
    pub label_angle: f32,
}

/// Spatial index of country land polygons (exterior rings + holes) used to
/// guarantee power plants spawn strictly on land and to validate interactive
/// map/globe plant placement clicks (#69).
#[derive(Resource, Default, Clone)]
pub struct CountryLandIndex {
    countries: BTreeMap<String, Vec<LandPolygon>>,
    /// Answers of `sample_land_sites`: the overlays ask every frame.
    samples: Arc<Mutex<SampleCache>>,
}

/// Nation, fallback position (as bits) and number of sites.
type SampleKey = (String, u32, u32, usize);
type SampleCache = BTreeMap<SampleKey, Vec<(f32, f32)>>;

#[derive(Clone)]
struct LandPolygon {
    bbox: [f64; 4],
    exterior: Vec<(f64, f64)>,
    holes: Vec<Vec<(f64, f64)>>,
    area: f64,
}

fn ring_area_abs(ring: &[(f64, f64)]) -> f64 {
    let mut area2 = 0.0;
    for w in ring.windows(2) {
        area2 += w[0].0 * w[1].1 - w[1].0 * w[0].1;
    }
    area2.abs() * 0.5
}

fn point_in_ring_2d(x: f64, y: f64, ring: &[(f64, f64)]) -> bool {
    let mut inside = false;
    let n = ring.len();
    for i in 0..n {
        let (x1, y1) = ring[i];
        let (x2, y2) = ring[(i + n - 1) % n];
        if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1 + 1e-12) + x1 {
            inside = !inside;
        }
    }
    inside
}

impl CountryLandIndex {
    /// Outer rings `(lon, lat)` of a nation, empty for an unknown code.
    pub(crate) fn exteriors(&self, iso: &str) -> impl Iterator<Item = &[(f64, f64)]> {
        self.countries
            .get(iso)
            .into_iter()
            .flatten()
            .map(|polygon| polygon.exterior.as_slice())
    }

    pub(crate) fn from_shapes(shapes: &[CountryShape]) -> Self {
        let mut countries: BTreeMap<String, Vec<LandPolygon>> = BTreeMap::new();
        for shape in shapes {
            let mut polys = Vec::new();
            for poly in &shape.polygons {
                let ext: Vec<(f64, f64)> = poly.exterior().0.iter().map(|c| (c.x, c.y)).collect();
                if ext.len() < 3 {
                    continue;
                }
                let mut bbox = [
                    f64::INFINITY,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NEG_INFINITY,
                ];
                for &(lon, lat) in &ext {
                    bbox[0] = bbox[0].min(lon);
                    bbox[1] = bbox[1].min(lat);
                    bbox[2] = bbox[2].max(lon);
                    bbox[3] = bbox[3].max(lat);
                }
                let holes: Vec<Vec<(f64, f64)>> = poly
                    .interiors()
                    .iter()
                    .map(|ring| ring.0.iter().map(|c| (c.x, c.y)).collect())
                    .filter(|r: &Vec<(f64, f64)>| r.len() >= 3)
                    .collect();
                let area = ring_area_abs(&ext);
                polys.push(LandPolygon {
                    bbox,
                    exterior: ext,
                    holes,
                    area,
                });
            }
            polys.sort_by(|a, b| b.area.total_cmp(&a.area));
            countries.insert(shape.iso_num.clone(), polys);
        }
        Self {
            countries,
            samples: Arc::default(),
        }
    }

    /// True if `(lon, lat)` falls strictly inside the land territory (exterior
    /// minus holes) of `iso_num`. Handles ±360° unwrapped antimeridian polygons.
    pub fn contains_point(&self, iso_num: &str, lon: f64, lat: f64) -> bool {
        if !lon.is_finite() || !lat.is_finite() {
            return false;
        }
        let Some(polys) = self.countries.get(iso_num) else {
            return false;
        };
        let norm = (lon + 180.0).rem_euclid(360.0) - 180.0;
        for poly in polys {
            if lat < poly.bbox[1] || lat > poly.bbox[3] {
                continue;
            }
            for shift in [0.0, 360.0, -360.0] {
                let x = norm + shift;
                if x < poly.bbox[0] || x > poly.bbox[2] {
                    continue;
                }
                if point_in_ring_2d(x, lat, &poly.exterior)
                    && !poly.holes.iter().any(|hole| point_in_ring_2d(x, lat, hole))
                {
                    return true;
                }
            }
        }
        false
    }

    /// True if `(lon, lat)` falls strictly inside ANY country's land territory.
    pub fn is_any_land(&self, lon: f64, lat: f64) -> bool {
        self.countries
            .keys()
            .any(|iso| self.contains_point(iso, lon, lat))
    }

    /// Deterministically pick up to `count` well-spaced interior land points
    /// strictly inside `iso_num`'s polygons — never in water and never in an
    /// artificial ring around the capital (#69).
    pub fn sample_land_sites(
        &self,
        iso_num: &str,
        fallback_lat: f32,
        fallback_lon: f32,
        count: usize,
    ) -> Vec<(f32, f32)> {
        if count == 0 {
            return Vec::new();
        }
        let key: SampleKey = (
            iso_num.to_owned(),
            fallback_lat.to_bits(),
            fallback_lon.to_bits(),
            count,
        );
        let mut samples = self.samples.lock().unwrap_or_else(PoisonError::into_inner);
        samples
            .entry(key)
            .or_insert_with(|| self.compute_land_sites(iso_num, fallback_lat, fallback_lon, count))
            .clone()
    }

    fn compute_land_sites(
        &self,
        iso_num: &str,
        fallback_lat: f32,
        fallback_lon: f32,
        count: usize,
    ) -> Vec<(f32, f32)> {
        let Some(polys) = self.countries.get(iso_num) else {
            return vec![(fallback_lat, fallback_lon); count];
        };
        // Collect candidate interior points from the top polygons (mainland +
        // major islands like Sicily/Sardinia or Hokkaido/Kyushu) on a dense
        // deterministic grid weighted by polygon area.
        // Overseas territories are skipped: farthest-point sampling would send
        // French plants to Guiana instead of spreading them across France.
        const MAX_MAINLAND_GAP_DEG: f64 = 15.0;
        let home = [f64::from(fallback_lon), f64::from(fallback_lat)];
        let gap_to = |poly: &LandPolygon, from: [f64; 4]| {
            let dx = (poly.bbox[0] - from[2])
                .max(from[0] - poly.bbox[2])
                .max(0.0);
            let dy = (poly.bbox[1] - from[3])
                .max(from[1] - poly.bbox[3])
                .max(0.0);
            dx.hypot(dy)
        };
        let capital = [home[0], home[1], home[0], home[1]];
        let mainland = polys
            .iter()
            .min_by(|a, b| gap_to(a, capital).total_cmp(&gap_to(b, capital)))
            .map_or(capital, |poly| poly.bbox);
        let mut candidates: Vec<(f32, f32)> = Vec::new();
        // Candidates whose surroundings are land too, so models don't hang over the sea.
        let mut inland: Vec<(f32, f32)> = Vec::new();
        const COAST_MARGIN_DEG: f64 = 0.35;
        for poly in polys
            .iter()
            .filter(|poly| gap_to(poly, mainland) <= MAX_MAINLAND_GAP_DEG)
            .take(4)
        {
            let w = (poly.bbox[2] - poly.bbox[0]).max(0.05);
            let h = (poly.bbox[3] - poly.bbox[1]).max(0.05);
            let steps_x = ((w * 2.5).ceil() as usize).clamp(6, 26);
            let steps_y = ((h * 2.5).ceil() as usize).clamp(6, 26);
            let mut grid = vec![None; steps_x * steps_y];
            for iy in 0..steps_y {
                let lat = poly.bbox[1] + h * (iy as f64 + 0.5) / steps_y as f64;
                for ix in 0..steps_x {
                    let lon = poly.bbox[0] + w * (ix as f64 + 0.5) / steps_x as f64;
                    if point_in_ring_2d(lon, lat, &poly.exterior)
                        && !poly
                            .holes
                            .iter()
                            .any(|hole| point_in_ring_2d(lon, lat, hole))
                    {
                        let wrapped = ((lon + 180.0).rem_euclid(360.0) - 180.0) as f32;
                        candidates.push((lat as f32, wrapped));
                        grid[iy * steps_x + ix] = Some((lat as f32, wrapped));
                    }
                }
            }
            let kx = (COAST_MARGIN_DEG * steps_x as f64 / w).ceil() as usize;
            let ky = (COAST_MARGIN_DEG * steps_y as f64 / h).ceil() as usize;
            for iy in ky..steps_y.saturating_sub(ky) {
                for ix in kx..steps_x.saturating_sub(kx) {
                    let land = |y: usize, x: usize| grid[y * steps_x + x].is_some();
                    if land(iy - ky, ix)
                        && land(iy + ky, ix)
                        && land(iy, ix - kx)
                        && land(iy, ix + kx)
                    {
                        inland.extend(grid[iy * steps_x + ix]);
                    }
                }
            }
        }
        if inland.len() >= count {
            candidates = inland;
        }
        if candidates.is_empty() {
            // Fallback to a point guaranteed on the main polygon centroid/vertex.
            if let Some(poly) = polys.first() {
                if let Some(&(lon, lat)) = poly.exterior.first() {
                    let wrapped = ((lon + 180.0).rem_euclid(360.0) - 180.0) as f32;
                    return vec![(lat as f32, wrapped); count];
                }
            }
            return vec![(fallback_lat, fallback_lon); count];
        }
        // Greedy farthest-point sampling starting near the capital so plants
        // spread evenly across real land territory (north-south-islands).
        let mut chosen: Vec<(f32, f32)> = Vec::with_capacity(count);
        let first_idx = candidates
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                let da = (a.0 - fallback_lat).hypot(a.1 - fallback_lon);
                let db = (b.0 - fallback_lat).hypot(b.1 - fallback_lon);
                da.total_cmp(&db)
            })
            .map(|(idx, _)| idx)
            .unwrap_or(0);
        chosen.push(candidates[first_idx]);
        while chosen.len() < count {
            let best = candidates
                .iter()
                .max_by(|a, b| {
                    let min_dist = |pt: &(f32, f32)| {
                        chosen
                            .iter()
                            .map(|c| {
                                let dlat = pt.0 - c.0;
                                let dlon = (pt.1 - c.1) * pt.0.to_radians().cos().abs().max(0.25);
                                dlat.hypot(dlon)
                            })
                            .fold(f32::INFINITY, f32::min)
                    };
                    min_dist(a).total_cmp(&min_dist(b))
                })
                .copied()
                .unwrap_or(chosen[0]);
            chosen.push(best);
        }
        chosen
    }
}

#[derive(Component)]
pub struct NationPaint {
    pub base: Color,
}

/// Metriche economiche per-nazione usate dai modi non-Politica. Solo campi
/// gia' letti in `ui.rs`; PIL pro capite in $k = `gdp_b / population_m`
/// (miliardi/milioni = migliaia di dollari, come `economy.rs`).
#[derive(Clone, Copy)]
struct NationMetrics {
    gdp_per_capita_k: f64,
    energy_reserve_ratio: f64,
    debt_to_gdp_pct: f64,
    drought_severity: f64,
    bloc: Option<BlocId>,
    relation: f64,
    stability_pct: f64,
    in_war: bool,
}

/// Fallback per nazioni senza economia (o con valori non finiti) nei modi
/// non-Politica: grigio neutro #6a7078.
pub(crate) const NO_DATA_COLOR: [u8; 3] = [0x6a, 0x70, 0x78];

fn srgb(rgb: [u8; 3]) -> Color {
    Color::srgb(
        rgb[0] as f32 / 255.0,
        rgb[1] as f32 / 255.0,
        rgb[2] as f32 / 255.0,
    )
}

/// Soglie e colori reali delle fasce tematiche (palette calda e ad alta
/// leggibilità): unica fonte per `paint_color` e per la legenda del dock.
pub(crate) const GDP_PER_CAPITA_THRESHOLDS: [f64; 2] = [10.0, 30.0];
pub(crate) const GDP_PER_CAPITA_COLORS: [[u8; 3]; 3] = [
    [0xb8, 0x5c, 0x42], // <10k terracotta calda #b85c42
    [0xd9, 0xa8, 0x4e], // 10-30k ambra dorata #d9a84e
    [0x4f, 0x99, 0x7a], // >=30k verde smeraldo caldo #4f997a
];
pub(crate) const ENERGY_THRESHOLDS: [f64; 2] = [0.97, 1.0];
pub(crate) const ENERGY_COLORS: [[u8; 3]; 3] = [
    [0xc0, 0x4b, 0x3e], // <0.97 rosso caldo #c04b3e
    [0xdc, 0xaa, 0x46], // 0.97-1.0 ambra #dcaa46
    [0x5c, 0x9b, 0x62], // >=1.0 verde vivo #5c9b62
];
pub(crate) const DEBT_THRESHOLDS: [f64; 2] = [60.0, 100.0];
pub(crate) const DEBT_COLORS: [[u8; 3]; 3] = [
    [0x56, 0x96, 0x7c], // <60 verde-acqua caldo #56967c
    [0xdc, 0xaa, 0x46], // 60-100 ambra #dcaa46
    [0xc0, 0x4b, 0x3e], // >100 cremisi caldo #c04b3e
];
pub(crate) const DROUGHT_THRESHOLDS: [f64; 2] = [0.2, 0.5];
pub(crate) const DROUGHT_COLORS: [[u8; 3]; 3] = [
    [0x5c, 0x9b, 0x62], // <0.2 verde #5c9b62
    [0xdc, 0xaa, 0x46], // 0.2-0.5 ambra #dcaa46
    [0xc0, 0x4b, 0x3e], // >0.5 rosso siccità #c04b3e
];
pub(crate) const BLOC_WESTERN_COLOR: [u8; 3] = [0x4c, 0x82, 0xb8];
pub(crate) const BLOC_EASTERN_COLOR: [u8; 3] = [0xc4, 0x4d, 0x45];
pub(crate) const BLOC_NONALIGNED_COLOR: [u8; 3] = [0xb3, 0xa2, 0x82];
pub(crate) const RELATIONS_THRESHOLDS: [f64; 2] = [-20.0, 20.0];
pub(crate) const RELATIONS_COLORS: [[u8; 3]; 3] = [
    [0xc0, 0x4b, 0x3e], // <-20 ostile
    [0xb8, 0xa9, 0x8a], // -20..+20 neutrale
    [0x4f, 0x99, 0x7a], // >+20 amichevole
];
pub(crate) const STABILITY_THRESHOLDS: [f64; 2] = [45.0, 70.0];
pub(crate) const STABILITY_COLORS: [[u8; 3]; 3] = [
    [0xc0, 0x4b, 0x3e], // <45 instabile
    [0xdc, 0xaa, 0x46], // 45-70 fragile
    [0x5c, 0x9b, 0x62], // >70 stabile
];
pub(crate) const WAR_COLORS: [[u8; 3]; 2] = [
    [0x4e, 0x6d, 0x88], // in pace
    [0xc4, 0x42, 0x3b], // in conflitto
];
/// Okabe-Ito inspired colorblind-safe 3-band palettes (#149): zero red-green ambiguity.
pub(crate) const COLORBLIND_BANDS_BAD_TO_GOOD: [[u8; 3]; 3] = [
    [0xd5, 0x5e, 0x00], // vermilion
    [0xe6, 0x9f, 0x00], // amber
    [0x00, 0x72, 0xb2], // blue
];
pub(crate) const COLORBLIND_BANDS_GOOD_TO_BAD: [[u8; 3]; 3] = [
    [0x00, 0x72, 0xb2], // blue
    [0xe6, 0x9f, 0x00], // amber
    [0xd5, 0x5e, 0x00], // vermilion
];

/// Fascia 0 (< soglia bassa), 1 (tra le soglie), 2 (oltre la soglia alta).
/// `upper_inclusive` replica i confini chiusi di debito e siccita' (<= soglia).
fn band_index(value: f64, thresholds: [f64; 2], upper_inclusive: bool) -> usize {
    if value < thresholds[0] {
        0
    } else if value < thresholds[1] || (upper_inclusive && value <= thresholds[1]) {
        1
    } else {
        2
    }
}

/// Bande PIL pro capite ($k): <10, 10-30, >=30.
fn gdp_per_capita_color(k: f64) -> Color {
    srgb(GDP_PER_CAPITA_COLORS[band_index(k, GDP_PER_CAPITA_THRESHOLDS, false)])
}

/// Bande riserva energia (ratio): <0.97, 0.97-1.0, >=1.0.
fn energy_color(ratio: f64) -> Color {
    srgb(ENERGY_COLORS[band_index(ratio, ENERGY_THRESHOLDS, false)])
}

/// Bande debito/PIL (%): <60, 60-100, >100.
fn debt_color(pct: f64) -> Color {
    srgb(DEBT_COLORS[band_index(pct, DEBT_THRESHOLDS, true)])
}

/// Colore di una nazione nel modo dato. In `Politica` ignora le metriche e
/// usa il colore politico esistente; negli altri modi, metriche assenti o non
/// finite => `NO_DATA_COLOR`.
#[cfg(test)]
fn paint_color(mode: MapMode, iso_num: &str, metrics: Option<NationMetrics>) -> Color {
    paint_color_cb(mode, iso_num, metrics, false)
}

fn paint_color_cb(
    mode: MapMode,
    iso_num: &str,
    metrics: Option<NationMetrics>,
    colorblind: bool,
) -> Color {
    let finite = metrics.filter(|m| {
        m.gdp_per_capita_k.is_finite()
            && m.energy_reserve_ratio.is_finite()
            && m.debt_to_gdp_pct.is_finite()
            && m.drought_severity.is_finite()
    });
    match mode {
        MapMode::Politica => nation_color(iso_num),
        MapMode::PilProCapite => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| {
                if colorblind {
                    srgb(
                        COLORBLIND_BANDS_BAD_TO_GOOD
                            [band_index(m.gdp_per_capita_k, GDP_PER_CAPITA_THRESHOLDS, false)],
                    )
                } else {
                    gdp_per_capita_color(m.gdp_per_capita_k)
                }
            },
        ),
        MapMode::Energia => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| {
                if colorblind {
                    srgb(
                        COLORBLIND_BANDS_BAD_TO_GOOD
                            [band_index(m.energy_reserve_ratio, ENERGY_THRESHOLDS, false)],
                    )
                } else {
                    energy_color(m.energy_reserve_ratio)
                }
            },
        ),
        MapMode::Debito => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| {
                if colorblind {
                    srgb(
                        COLORBLIND_BANDS_GOOD_TO_BAD
                            [band_index(m.debt_to_gdp_pct, DEBT_THRESHOLDS, true)],
                    )
                } else {
                    debt_color(m.debt_to_gdp_pct)
                }
            },
        ),
        MapMode::Clima => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| {
                if colorblind {
                    srgb(
                        COLORBLIND_BANDS_GOOD_TO_BAD
                            [band_index(m.drought_severity, DROUGHT_THRESHOLDS, true)],
                    )
                } else {
                    drought_color(m.drought_severity)
                }
            },
        ),
        MapMode::Blocco => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| m.bloc.map_or_else(|| srgb(NO_DATA_COLOR), bloc_color),
        ),
        MapMode::Relazioni => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| {
                let palette = if colorblind {
                    COLORBLIND_BANDS_BAD_TO_GOOD
                } else {
                    RELATIONS_COLORS
                };
                srgb(palette[band_index(m.relation, RELATIONS_THRESHOLDS, true)])
            },
        ),
        MapMode::Stabilita => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| {
                let palette = if colorblind {
                    COLORBLIND_BANDS_BAD_TO_GOOD
                } else {
                    STABILITY_COLORS
                };
                srgb(palette[band_index(m.stability_pct, STABILITY_THRESHOLDS, true)])
            },
        ),
        MapMode::Guerra => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| {
                if colorblind {
                    srgb(if m.in_war {
                        COLORBLIND_BANDS_GOOD_TO_BAD[2]
                    } else {
                        COLORBLIND_BANDS_GOOD_TO_BAD[0]
                    })
                } else {
                    srgb(if m.in_war {
                        WAR_COLORS[1]
                    } else {
                        WAR_COLORS[0]
                    })
                }
            },
        ),
    }
}

/// Bands for drought severity (0..1): <0.2 normal, 0.2-0.5 dry, >0.5 severe.
fn drought_color(severity: f64) -> Color {
    srgb(DROUGHT_COLORS[band_index(severity, DROUGHT_THRESHOLDS, true)])
}

/// RGB reale del blocco (condiviso con la legenda in `game.rs`).
pub(crate) fn bloc_rgb(bloc: BlocId) -> [u8; 3] {
    match bloc {
        BlocId::Western => BLOC_WESTERN_COLOR,
        BlocId::Eastern => BLOC_EASTERN_COLOR,
        BlocId::Nonaligned => BLOC_NONALIGNED_COLOR,
    }
}

fn bloc_color(bloc: BlocId) -> Color {
    srgb(bloc_rgb(bloc))
}

fn rgb8(color: Color) -> [u8; 3] {
    let c = color.to_srgba();
    [
        (c.red * 255.0).round() as u8,
        (c.green * 255.0).round() as u8,
        (c.blue * 255.0).round() as u8,
    ]
}

/// RGB del colore politico di una nazione, senza la tinta del giocatore.
#[cfg(test)]
pub(crate) fn nation_rgb(iso_num: &str) -> [u8; 3] {
    rgb8(nation_color(iso_num))
}

/// RGB con cui la nazione e' davvero dipinta in `Politica`, tinta del
/// giocatore compresa: campioni della legenda.
pub(crate) fn political_rgb(iso_num: &str, player_iso: &str) -> [u8; 3] {
    rgb8(political_base_color(iso_num, "", player_iso))
}

/// Country that supplies the political color: its controller when occupied
/// or annexed (`controller_iso` differs from its own ISO), otherwise itself.
pub fn effective_color_iso<'a>(iso_num: &'a str, controller_iso: &'a str) -> &'a str {
    if controller_iso.is_empty() || controller_iso == iso_num {
        iso_num
    } else {
        controller_iso
    }
}

/// Political tint matching web nation tint: controlled nations
/// take the controller's political color; the player's own territory and land held
/// by the player get the subtle warm parchment refinement (lerp 0.08 toward
/// rgb(215, 205, 175)).
pub fn political_base_color(iso_num: &str, controller_iso: &str, player_iso: &str) -> Color {
    let effective = effective_color_iso(iso_num, controller_iso);
    let base = nation_color(effective);
    if iso_num == player_iso || effective == player_iso {
        let c = base.to_srgba();
        let target = [215.0 / 255.0, 205.0 / 255.0, 175.0 / 255.0];
        Color::srgb(
            c.red + (target[0] - c.red) * 0.08,
            c.green + (target[1] - c.green) * 0.08,
            c.blue + (target[2] - c.blue) * 0.08,
        )
    } else {
        base
    }
}

fn paint_color_with_context(
    mode: MapMode,
    iso_num: &str,
    metrics: Option<NationMetrics>,
    controller_iso: &str,
    player: &str,
    colorblind: bool,
) -> Color {
    if mode == MapMode::Politica {
        political_base_color(iso_num, controller_iso, player)
    } else {
        paint_color_cb(mode, iso_num, metrics, colorblind)
    }
}

/// Default/political alpha values: opaque raised 3D states in Political mode
/// on both 3D globe and 2.5D map (zero parallax ghosting over the lowered sea);
/// Satellite mode hides political fills cleanly so NASA Blue Marble shows through.
pub(crate) fn paint_alpha(_mode: MapMode, _is_map: bool) -> f32 {
    1.0
}

/// Pure ISS Satellite mode hides colored political fills completely (alpha 0.0)
/// on both 2D Map and 3D Globe so NASA Blue Marble renders cleanly as seen from orbit.
const GEOGRAPHIC_FILL_ALPHA: f32 = 0.0;

fn paint_alpha_for_surface(mode: MapMode, is_map: bool, presentation: GlobePresentation) -> f32 {
    if presentation == GlobePresentation::Geographic {
        GEOGRAPHIC_FILL_ALPHA
    } else {
        paint_alpha(mode, is_map)
    }
}

fn paint_alpha_mode_for_surface(_is_map: bool, presentation: GlobePresentation) -> AlphaMode {
    if presentation == GlobePresentation::Geographic {
        AlphaMode::Blend
    } else {
        AlphaMode::Opaque
    }
}

pub(crate) fn with_paint_alpha(color: Color, mode: MapMode, is_map: bool) -> Color {
    let c = color.to_srgba();
    Color::srgba(c.red, c.green, c.blue, paint_alpha(mode, is_map))
}

fn with_presentation_paint_alpha(
    color: Color,
    mode: MapMode,
    is_map: bool,
    presentation: GlobePresentation,
) -> Color {
    let c = color.to_srgba();
    Color::srgba(
        c.red,
        c.green,
        c.blue,
        paint_alpha_for_surface(mode, is_map, presentation),
    )
}

/// Recolora solo al cambio di modo/presentazione o dello stato delle nazioni
/// (occupazione, salvataggio, metriche): niente scritture per frame. I colori
/// politici seguono il controllore (`controller_iso`) e la tinta giocatore come
/// il web; hover/selezione restano coerenti applicando `nation_look` di `picking.rs`.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn recolor_nations_by_mode(
    mode: Res<MapMode>,
    presentation: Res<GlobePresentation>,
    focus: Res<NationFocus>,
    settings: Res<crate::settings::GameSettings>,
    intel: Res<crate::intel::IntelState>,
    wars: Res<crate::war::ActiveWars>,
    changed: Query<(), Changed<NationEconomy>>,
    economies: Query<(&Nation, &NationEconomy)>,
    mut paints: Query<(
        &Nation,
        &mut NationPaint,
        &MeshMaterial3d<StandardMaterial>,
        Option<&MapSurface>,
        Option<&GlobeSurface>,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_sig: Local<Option<String>>,
    player: Res<crate::economy::PlayerNation>,
) {
    let player = player.iso();
    let colorblind = settings.graphics.colorblind_mode;
    if last_sig.is_some()
        && !mode.is_changed()
        && !presentation.is_changed()
        && !settings.is_changed()
        && !intel.is_changed()
        && !wars.is_changed()
        && changed.is_empty()
    {
        return;
    }
    let mut controller_sig: Vec<String> = economies
        .iter()
        .map(|(nation, economy)| format!("{}:{}", nation.iso_num, economy.controller_iso))
        .collect();
    controller_sig.sort();
    let mut sig = format!(
        "{:?}|{:?}|cb={colorblind}|{}|{}",
        *mode,
        *presentation,
        player,
        controller_sig.join(",")
    );
    if *mode != MapMode::Politica {
        let mut metric_sig: Vec<String> = economies
            .iter()
            .map(|(nation, economy)| {
                let per_capita = if economy.population_m > 0.0 {
                    economy.gdp_b / economy.population_m
                } else {
                    0.0
                };
                let relation = if nation.iso_num == player {
                    100.0
                } else {
                    intel.relation(player, &nation.iso_num)
                };
                let in_war = wars
                    .fronts
                    .iter()
                    .any(|f| f.attacker == nation.iso_num || f.defender == nation.iso_num);
                format!(
                    "{}:{:.4}:{:.4}:{:.4}:{:.4}:{:?}:{:.1}:{:.1}:{}",
                    nation.iso_num,
                    per_capita,
                    economy.energy_reserve_ratio,
                    economy.debt_to_gdp_pct,
                    economy.drought(),
                    economy.bloc,
                    relation,
                    economy.stability_pct,
                    in_war as u8
                )
            })
            .collect();
        metric_sig.sort();
        sig.push('|');
        sig.push_str(&metric_sig.join(","));
    }
    if last_sig.as_deref() == Some(sig.as_str()) {
        return;
    }
    *last_sig = Some(sig);
    let controllers: BTreeMap<String, String> = economies
        .iter()
        .map(|(nation, economy)| (nation.iso_num.clone(), economy.controller_iso.clone()))
        .collect();
    let metrics: BTreeMap<String, NationMetrics> = economies
        .iter()
        .filter_map(|(nation, economy)| {
            let relation = if nation.iso_num == player {
                100.0
            } else {
                intel.relation(player, &nation.iso_num)
            };
            let in_war = wars
                .fronts
                .iter()
                .any(|f| f.attacker == nation.iso_num || f.defender == nation.iso_num);
            (economy.population_m > 0.0).then_some((
                nation.iso_num.clone(),
                NationMetrics {
                    gdp_per_capita_k: economy.gdp_b / economy.population_m,
                    energy_reserve_ratio: economy.energy_reserve_ratio,
                    debt_to_gdp_pct: economy.debt_to_gdp_pct,
                    drought_severity: economy.drought(),
                    bloc: economy.bloc,
                    relation,
                    stability_pct: economy.stability_pct,
                    in_war,
                },
            ))
        })
        .collect();
    for (nation, mut paint, material, map_surface, _globe_surface) in &mut paints {
        let controller_iso = controllers
            .get(&nation.iso_num)
            .map(String::as_str)
            .unwrap_or("");
        let effective_iso = effective_color_iso(&nation.iso_num, controller_iso);
        let is_map = map_surface.is_some();
        let surface_presentation = *presentation;
        let color = with_presentation_paint_alpha(
            paint_color_with_context(
                *mode,
                effective_iso,
                metrics.get(effective_iso).copied(),
                controller_iso,
                player,
                colorblind,
            ),
            *mode,
            is_map,
            surface_presentation,
        );
        paint.base = color;
        let selected = focus.selected.as_deref() == Some(effective_iso);
        let hovered = focus.hovered.as_deref() == Some(effective_iso);
        let (look, emissive) = nation_look(color, selected, hovered);
        if let Some(mut asset) = materials.get_mut(&material.0) {
            asset.base_color = look;
            asset.emissive = emissive;
            asset.alpha_mode = paint_alpha_mode_for_surface(is_map, surface_presentation);
        }
    }
}

fn spawn_countries(
    mut commands: Commands,
    textures: Res<GlobeTextures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let countries = load_countries().unwrap_or_else(|err| {
        error!("Failed to load world countries: {err}");
        Vec::new()
    });
    commands.insert_resource(CountryLandIndex::from_shapes(&countries));
    let (land_borders, coastlines) = border_segments_classified(&countries);

    for country in countries {
        let Some(mesh) = country_mesh(&country.polygons) else {
            warn!(
                "Skipping {} ({}): no triangulated mesh",
                country.name, country.iso_num
            );
            continue;
        };
        let base = nation_color(&country.iso_num);
        let (centroid, lon_span, lat_span, major_span, label_angle) =
            resolve_nation_label_anchor(&country.iso_num, &country.polygons, country.centroid());
        commands.spawn((
            Name::new(country.name.clone()),
            Nation {
                iso_num: country.iso_num.clone(),
                name: country.name,
            },
            NationCentroid {
                lat_lon: centroid,
                lon_span,
                lat_span,
                major_span,
                label_angle,
            },
            NationPaint { base },
            GlobeSurface,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: base,
                // Neutral grayscale relief (mountains/coasts) multiplied over
                // the political base color; hue stays readable, unlit keeps
                // all camera angles consistent.
                base_color_texture: Some(textures.relief.clone()),
                perceptual_roughness: 0.7,
                metallic: 0.0,
                unlit: true,
                ..default()
            })),
        ));
    }

    if !coastlines.is_empty() {
        commands.spawn((
            Name::new("CountryCoastlines"),
            GlobeSurface,
            Pickable::IGNORE,
            Mesh3d(meshes.add(ribbon_mesh_from_segments(
                &coastlines,
                COAST_RADIUS,
                COAST_HALF_WIDTH,
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                // Crisp maritime slate shoreline rim.
                base_color: Color::srgba(16.0 / 255.0, 32.0 / 255.0, 48.0 / 255.0, 0.72),
                metallic: 0.0,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
        ));
    }

    if !land_borders.is_empty() {
        commands.spawn((
            Name::new("CountryBorders"),
            GlobeSurface,
            Pickable::IGNORE,
            Mesh3d(meshes.add(ribbon_mesh_from_segments(
                &land_borders,
                BORDER_RADIUS,
                BORDER_HALF_WIDTH * 1.25,
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                // Bold, crisp dark obsidian-charcoal international frontiers.
                base_color: Color::srgba(18.0 / 255.0, 22.0 / 255.0, 26.0 / 255.0, 0.88),
                metallic: 0.0,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
        ));
    }
}

pub(crate) struct CountryShape {
    pub(crate) iso_num: String,
    pub(crate) name: String,
    pub(crate) polygons: Vec<Polygon<f64>>,
}

impl CountryShape {
    /// (lat, lon) shoelace centroid of the largest exterior ring, lon in
    /// [-180, 180]. Method (not a field) because `map.rs` also constructs
    /// `CountryShape` literals outside this slice's scope.
    pub(crate) fn centroid(&self) -> (f32, f32) {
        largest_exterior_centroid(&self.polygons)
    }
}

pub(crate) fn load_countries() -> Result<Vec<CountryShape>, String> {
    // Embedded at compile time: the release EXE is standalone (no assets folder).
    let text = include_str!("../assets/world_countries.geojson");
    let geojson: GeoJson = text
        .parse()
        .map_err(|err| format!("geojson parse: {err}"))?;
    let GeoJson::FeatureCollection(collection) = geojson else {
        return Err("expected a FeatureCollection".into());
    };

    // Same rules as the web loader: skip features without a numeric ISO id and Antarctica.
    let mut by_iso: BTreeMap<String, CountryShape> = BTreeMap::new();
    for feature in collection.features {
        let Some(iso_num) = feature_iso(&feature) else {
            continue;
        };
        if iso_num == "010" {
            continue;
        }
        let name = feature
            .property("name")
            .and_then(|value| value.as_str())
            .unwrap_or("Unknown")
            .to_string();
        let Some(geometry) = feature.geometry else {
            continue;
        };
        let polygons = geometry_polygons(&geometry);
        if polygons.is_empty() {
            continue;
        }
        if let Some(country) = by_iso.get_mut(&iso_num) {
            country.polygons.extend(polygons);
        } else {
            by_iso.insert(
                iso_num.clone(),
                CountryShape {
                    iso_num,
                    name,
                    polygons,
                },
            );
        }
    }
    Ok(by_iso.into_values().collect())
}

fn feature_iso(feature: &geojson::Feature) -> Option<String> {
    let raw = match feature.id.as_ref()? {
        geojson::feature::Id::String(id) => id.trim().to_string(),
        geojson::feature::Id::Number(id) => id.to_string(),
    };
    if raw.is_empty() {
        return None;
    }
    let padded = format!("{raw:0>3}");
    if padded.len() == 3 && padded.bytes().all(|byte| byte.is_ascii_digit()) {
        Some(padded)
    } else {
        None
    }
}

fn geometry_polygons(geometry: &Geometry) -> Vec<Polygon<f64>> {
    match &geometry.value {
        GeometryValue::Polygon { coordinates } => {
            polygon_from_rings(coordinates).into_iter().collect()
        }
        GeometryValue::MultiPolygon { coordinates } => coordinates
            .iter()
            .filter_map(|rings| polygon_from_rings(rings))
            .collect(),
        _ => Vec::new(),
    }
}

fn polygon_from_rings(rings: &[Vec<geojson::Position>]) -> Option<Polygon<f64>> {
    let exterior = rings.first()?;
    let exterior = unwrapped_ring(exterior, exterior.first().map(|c| c[0]).unwrap_or(0.0));
    if exterior.0.len() < 4 {
        return None;
    }
    let seed = exterior.0[0].x;
    let holes = rings
        .iter()
        .skip(1)
        .map(|ring| unwrapped_ring(ring, seed))
        .filter(|ring| ring.0.len() >= 4)
        .collect();
    Some(Polygon::new(exterior, holes))
}

fn unwrapped_ring(ring: &[geojson::Position], seed_lon: f64) -> LineString<f64> {
    let mut coords = Vec::with_capacity(ring.len());
    let mut prev = seed_lon;
    for point in ring {
        if point.len() < 2 {
            continue;
        }
        let lon = unwrap_lon(prev, point[0]);
        coords.push(Coord {
            x: lon,
            y: point[1],
        });
        prev = lon;
    }
    if let (Some(first), Some(last)) = (coords.first().copied(), coords.last().copied()) {
        if first != last {
            coords.push(first);
        }
    }
    LineString::new(coords)
}

/// (lat, lon) shoelace centroid of the largest exterior ring (max |area| in
/// lon/lat plane). Lons are unwrapped sequentially from the ring's first
/// point so antimeridian crossings stay contiguous, then the result lon is
/// renormalized to [-180, 180]. Degenerate/empty input falls back to the
/// first exterior point, then (0, 0).
pub(crate) fn largest_exterior_centroid(polygons: &[Polygon<f64>]) -> (f32, f32) {
    let normalize_lon = |lon: f64| (lon + 180.0).rem_euclid(360.0) - 180.0;
    let mut best: Option<(f64, (f64, f64))> = None;
    for polygon in polygons {
        let ring = &polygon.exterior().0;
        if ring.len() < 3 {
            continue;
        }
        let mut pts: Vec<(f64, f64)> = Vec::with_capacity(ring.len());
        let mut prev_lon = ring[0].x;
        for point in ring {
            let lon = unwrap_lon(prev_lon, point.x);
            prev_lon = lon;
            pts.push((lon, point.y));
        }
        if let (Some(first), Some(last)) = (pts.first().copied(), pts.last().copied()) {
            if first != last {
                pts.push(first);
            }
        }
        let mut area2 = 0.0;
        let mut cx = 0.0;
        let mut cy = 0.0;
        for window in pts.windows(2) {
            let cross = window[0].0 * window[1].1 - window[1].0 * window[0].1;
            area2 += cross;
            cx += (window[0].0 + window[1].0) * cross;
            cy += (window[0].1 + window[1].1) * cross;
        }
        if area2.abs() < 1e-12 {
            continue;
        }
        let centroid = (cx / (3.0 * area2), cy / (3.0 * area2));
        if best.is_none_or(|(area, _)| area2.abs() > area) {
            best = Some((area2.abs(), centroid));
        }
    }
    match best {
        Some((_, (lon, lat))) => (lat as f32, normalize_lon(lon) as f32),
        None => polygons
            .first()
            .and_then(|polygon| polygon.exterior().0.first())
            .map_or((0.0, 0.0), |c| (c.y as f32, normalize_lon(c.x) as f32)),
    }
}

/// `(lon_span, lat_span, major_span, pca_angle_rad)` of the nation's largest
/// exterior polygon. Computes principal visual axis via vertex covariance so
/// elongated nations naturally tilt atlas-style along their geographic spine.
fn largest_exterior_geometry(polygons: &[Polygon<f64>]) -> (f32, f32, f32, f32) {
    struct ExteriorBest {
        area: f64,
        pts: Vec<(f64, f64)>,
        lon_span: f32,
        lat_span: f32,
    }
    let mut best: Option<ExteriorBest> = None;
    for polygon in polygons {
        let ring = &polygon.exterior().0;
        if ring.len() < 3 {
            continue;
        }
        let mut min_lon = f64::INFINITY;
        let mut max_lon = f64::NEG_INFINITY;
        let mut min_lat = f64::INFINITY;
        let mut max_lat = f64::NEG_INFINITY;
        let mut prev_lon = ring[0].x;
        let mut area2 = 0.0;
        let mut prev_pt = (ring[0].x, ring[0].y);
        let mut pts = Vec::with_capacity(ring.len());
        for point in ring {
            let lon = unwrap_lon(prev_lon, point.x);
            prev_lon = lon;
            min_lon = min_lon.min(lon);
            max_lon = max_lon.max(lon);
            min_lat = min_lat.min(point.y);
            max_lat = max_lat.max(point.y);
            area2 += prev_pt.0 * point.y - lon * prev_pt.1;
            prev_pt = (lon, point.y);
            pts.push((lon, point.y));
        }
        let area = area2.abs();
        let lon_span = (max_lon - min_lon).max(0.5) as f32;
        let lat_span = (max_lat - min_lat).max(0.5) as f32;
        if best.as_ref().is_none_or(|b| area > b.area) {
            best = Some(ExteriorBest {
                area,
                pts,
                lon_span,
                lat_span,
            });
        }
    }
    let Some(ExteriorBest {
        pts,
        lon_span,
        lat_span,
        ..
    }) = best
    else {
        return (3.0, 2.0, 3.0, 0.0);
    };
    let n = pts.len().max(1) as f64;
    let mx = pts.iter().map(|p| p.0).sum::<f64>() / n;
    let my = pts.iter().map(|p| p.1).sum::<f64>() / n;
    // Screen y grows downward while latitude grows upward, so screen dy = -(lat - my).
    let mut cxx = 0.0;
    let mut cyy = 0.0;
    let mut cxy = 0.0;
    for &(x, y) in &pts {
        let dx = x - mx;
        let dy = -(y - my);
        cxx += dx * dx;
        cyy += dy * dy;
        cxy += dx * dy;
    }
    let trace = cxx + cyy;
    let diff = cxx - cyy;
    let disc = (diff * diff + 4.0 * cxy * cxy).sqrt();
    let lam1 = (trace + disc) * 0.5;
    let lam2 = ((trace - disc) * 0.5).max(1e-6);
    let aspect = (lam1 / lam2).sqrt();
    let raw_angle = 0.5 * (2.0 * cxy).atan2(diff);
    // Only tilt genuinely elongated shapes; keep horizontal-ish nations level.
    let angle = if aspect > 1.55 {
        (raw_angle as f32).clamp(-0.78, 0.78)
    } else {
        0.0
    };
    let major_span = if angle.abs() > 0.12 {
        let (s, c) = angle.sin_cos();
        let mut lo = f32::INFINITY;
        let mut hi = f32::NEG_INFINITY;
        for &(x, y) in &pts {
            let proj = (x - mx) as f32 * c + (-(y - my) as f32) * s;
            lo = lo.min(proj);
            hi = hi.max(proj);
        }
        (hi - lo).max(lon_span * 0.85)
    } else {
        lon_span
    };
    (lon_span, lat_span, major_span, angle)
}

/// Resolve Atlas-grade cartographic label anchor `(lat_lon, lon_span, lat_span,
/// major_span, angle_rad)` using curated mainland anchors for iconic/multi-part
/// nations (preventing Alaska, French Guiana, or islands from pulling labels
/// off the mainland) and PCA geometry for all others.
fn resolve_nation_label_anchor(
    iso_num: &str,
    polygons: &[Polygon<f64>],
    fallback_centroid: (f32, f32),
) -> ((f32, f32), f32, f32, f32, f32) {
    let (lon_span, lat_span, major_span, angle) = largest_exterior_geometry(polygons);
    // Curated (lat, lon, major_span_deg, angle_deg) for iconic shapes.
    let curated: Option<(f32, f32, f32, f32)> = match iso_num {
        "380" => Some((42.6, 12.6, 8.6, 36.0)), // Italia lungo lo stivale
        "840" => Some((39.2, -98.5, 44.0, 0.0)), // Stati Uniti continentali
        "250" => Some((46.6, 2.4, 9.2, 0.0)),   // Francia metropolitana
        "643" => Some((62.0, 92.0, 96.0, 0.0)), // Russia continentale
        "124" => Some((57.5, -104.0, 50.0, 0.0)), // Canada
        "076" => Some((-10.5, -52.5, 29.0, 8.0)), // Brasile
        "156" => Some((35.8, 103.5, 33.0, 0.0)), // Cina
        "036" => Some((-25.0, 134.0, 31.0, 0.0)), // Australia
        "356" => Some((22.2, 79.5, 16.5, 0.0)), // India
        "578" => Some((64.6, 12.8, 13.0, -46.0)), // Norvegia
        "752" => Some((62.5, 16.0, 12.0, -48.0)), // Svezia
        "392" => Some((36.5, 138.2, 10.0, -40.0)), // Giappone
        "152" => Some((-33.5, -70.6, 18.0, 48.0)), // Cile
        "826" => Some((54.3, -2.5, 6.4, -14.0)), // Regno Unito
        "724" => Some((40.2, -3.7, 8.6, 0.0)),  // Spagna
        "276" => Some((51.2, 10.4, 6.8, 0.0)),  // Germania
        "616" => Some((52.1, 19.2, 6.8, 0.0)),  // Polonia
        "804" => Some((49.0, 31.4, 11.8, 0.0)), // Ucraina
        "792" => Some((39.1, 35.2, 13.8, 0.0)), // Turchia
        "032" => Some((-36.5, -64.5, 18.0, 18.0)), // Argentina
        "484" => Some((23.5, -102.0, 16.5, 24.0)), // Messico
        "554" => Some((-42.5, 172.0, 9.5, -42.0)), // Nuova Zelanda
        "704" => Some((16.2, 107.2, 9.0, 34.0)), // Vietnam
        "620" => Some((39.6, -8.1, 4.0, -12.0)), // Portogallo
        "300" => Some((39.2, 22.4, 5.6, 14.0)), // Grecia
        _ => None,
    };
    if let Some((lat, lon, span, deg)) = curated {
        ((lat, lon), span, lat_span, span, deg.to_radians())
    } else {
        (fallback_centroid, lon_span, lat_span, major_span, angle)
    }
}

fn unwrap_lon(prev: f64, lon: f64) -> f64 {
    let mut lon = lon;
    while lon - prev > 180.0 {
        lon -= 360.0;
    }
    while lon - prev < -180.0 {
        lon += 360.0;
    }
    lon
}

/// Adaptive-subdivision limits, parity with web Globe3D
/// (`MAX_ARC_DEG`/`MAX_SUBDIV_DEPTH`): edges longer than 6° of arc are split
/// (in lon/lat space, before projection) up to depth 5.
const MAX_ARC_DEG: f64 = 6.0;
const MAX_SUBDIV_DEPTH: u32 = 5;

/// Approximate great-circle arc length in degrees (web `approxArcDeg`).
fn approx_arc_deg(lon1: f64, lat1: f64, lon2: f64, lat2: f64) -> f64 {
    let cos_lat = (((lat1 + lat2) * 0.5).to_radians().cos()).max(0.12);
    ((lon2 - lon1) * cos_lat).hypot(lat2 - lat1)
}

/// UV into the equirectangular globe textures for a nation surface vertex:
/// u = (lon + 180) / 360 (unwrapped longitudes stay continuous and rely on
/// the repeat sampler at the antimeridian), v = (90 - lat) / 180.
pub(crate) fn globe_uv(lon: f64, lat: f64) -> [f32; 2] {
    [
        ((lon + 180.0) / 360.0) as f32,
        ((90.0 - lat) / 180.0).clamp(0.0, 1.0) as f32,
    ]
}

/// Emit one spherical triangle, projected at `COUNTRY_RADIUS`, flipped to
/// face outward when needed (web `emitSphericalTriangle` parity).
#[allow(clippy::too_many_arguments)]
fn emit_spherical_triangle(
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
) {
    let pa = lat_lon_to_vec3(a.1 as f32, a.0 as f32, COUNTRY_RADIUS);
    let mut pb = lat_lon_to_vec3(b.1 as f32, b.0 as f32, COUNTRY_RADIUS);
    let mut pc = lat_lon_to_vec3(c.1 as f32, c.0 as f32, COUNTRY_RADIUS);
    let mut uv_b = globe_uv(b.0, b.1);
    let mut uv_c = globe_uv(c.0, c.1);
    if !faces_outward(pa.to_array(), pb.to_array(), pc.to_array()) {
        std::mem::swap(&mut pb, &mut pc);
        std::mem::swap(&mut uv_b, &mut uv_c);
    }
    let uv_a = globe_uv(a.0, a.1);
    for point in [pa, pb, pc] {
        positions.push(point.to_array());
        normals.push(point.normalize_or_zero().to_array());
    }
    uvs.extend([uv_a, uv_b, uv_c]);
}

/// Crack-free edge-length-based adaptive subdivision in (lon, lat) space
/// before spherical projection (web `subdivideAndProjectTriangle` parity).
/// Without this, large earcut triangles are flat chords whose interiors sag
/// below the ocean sphere (R=2.0 < country radius 2.009), leaving hollow
/// interiors in large countries (Brazil, Russia, Canada, USA).
#[allow(clippy::too_many_arguments)]
fn subdivide_and_project_triangle(
    a: (f64, f64),
    b: (f64, f64),
    c: (f64, f64),
    depth: u32,
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
) {
    let split = |p: (f64, f64), q: (f64, f64)| {
        depth < MAX_SUBDIV_DEPTH && approx_arc_deg(p.0, p.1, q.0, q.1) > MAX_ARC_DEG
    };
    let (split_ab, split_bc, split_ca) = (split(a, b), split(b, c), split(c, a));
    let count = split_ab as u32 + split_bc as u32 + split_ca as u32;
    if count == 0 {
        emit_spherical_triangle(a, b, c, positions, normals, uvs);
        return;
    }
    let mid = |p: (f64, f64), q: (f64, f64)| ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
    let (m_ab, m_bc, m_ca) = (mid(a, b), mid(b, c), mid(c, a));
    let next = depth + 1;
    let sub = |p: (f64, f64),
               q: (f64, f64),
               r: (f64, f64),
               positions: &mut Vec<[f32; 3]>,
               normals: &mut Vec<[f32; 3]>,
               uvs: &mut Vec<[f32; 2]>| {
        subdivide_and_project_triangle(p, q, r, next, positions, normals, uvs);
    };
    match count {
        3 => {
            sub(a, m_ab, m_ca, positions, normals, uvs);
            sub(m_ab, b, m_bc, positions, normals, uvs);
            sub(m_ca, m_bc, c, positions, normals, uvs);
            sub(m_ab, m_bc, m_ca, positions, normals, uvs);
        }
        2 if !split_ca => {
            sub(m_ab, b, m_bc, positions, normals, uvs);
            sub(a, m_ab, m_bc, positions, normals, uvs);
            sub(a, m_bc, c, positions, normals, uvs);
        }
        2 if !split_ab => {
            sub(m_bc, c, m_ca, positions, normals, uvs);
            sub(b, m_bc, m_ca, positions, normals, uvs);
            sub(b, m_ca, a, positions, normals, uvs);
        }
        2 => {
            sub(m_ca, a, m_ab, positions, normals, uvs);
            sub(c, m_ca, m_ab, positions, normals, uvs);
            sub(c, m_ab, b, positions, normals, uvs);
        }
        _ if split_ab => {
            sub(a, m_ab, c, positions, normals, uvs);
            sub(m_ab, b, c, positions, normals, uvs);
        }
        _ if split_bc => {
            sub(b, m_bc, a, positions, normals, uvs);
            sub(m_bc, c, a, positions, normals, uvs);
        }
        _ => {
            sub(c, m_ca, b, positions, normals, uvs);
            sub(m_ca, a, b, positions, normals, uvs);
        }
    }
}

pub(crate) fn country_mesh(polygons: &[Polygon<f64>]) -> Option<Mesh> {
    // Non-indexed soup: subdivision emits fresh vertices per subtriangle.
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();

    for polygon in polygons {
        let triangulation = polygon.earcut_triangulation();
        for tri in triangulation.triangle_indices.as_chunks::<3>().0 {
            let vertex = |i: usize| {
                let v = &triangulation.vertices[i];
                (v[0], v[1])
            };
            subdivide_and_project_triangle(
                vertex(tri[0]),
                vertex(tri[1]),
                vertex(tri[2]),
                0,
                &mut positions,
                &mut normals,
                &mut uvs,
            );
        }
    }

    if positions.is_empty() {
        return None;
    }
    let indices: Vec<u32> = (0..positions.len() as u32).collect();

    if positions.is_empty() || indices.is_empty() {
        return None;
    }

    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_indices(Indices::U32(indices)),
    )
}

fn border_key(a: Coord<f64>, b: Coord<f64>) -> ((i64, i64), (i64, i64)) {
    // Normalize lon to [-180, 180) so antimeridian-unwrapped duplicates still match.
    let quantize = |c: Coord<f64>| {
        let lon = (c.x + 180.0).rem_euclid(360.0) - 180.0;
        ((lon * 1e6).round() as i64, (c.y * 1e6).round() as i64)
    };
    let (a, b) = (quantize(a), quantize(b));
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Pure: exterior-ring segments of every polygon, at `BORDER_RADIUS`.
/// Undirected duplicate segments (shared borders) are emitted once.
#[cfg(test)]
pub(crate) fn border_segments(countries: &[CountryShape]) -> Vec<(Vec3, Vec3)> {
    let (mut land, coast) = border_segments_classified(countries);
    land.extend(coast);
    land
}

pub(crate) type BorderSegment3 = (Vec3, Vec3);
type BorderKey = ((i64, i64), (i64, i64));

/// Classify deduplicated globe border segments into `(international_land, coastlines)`:
/// edges shared by >=2 polygons are international frontiers; single-owner edges
/// are coastlines so they can be styled finer and cleaner.
pub(crate) fn border_segments_classified(
    countries: &[CountryShape],
) -> (Vec<BorderSegment3>, Vec<BorderSegment3>) {
    let mut counts: BTreeMap<BorderKey, (u8, BorderSegment3)> = BTreeMap::new();
    for country in countries {
        for polygon in &country.polygons {
            let ring: &[Coord<f64>] = &polygon.exterior().0;
            let mut pairs: Vec<(Coord<f64>, Coord<f64>)> =
                ring.windows(2).map(|w| (w[0], w[1])).collect();
            if let (Some(first), Some(last)) = (ring.first(), ring.last()) {
                if first != last {
                    pairs.push((*last, *first));
                }
            }
            for (a, b) in pairs {
                if a == b {
                    continue;
                }
                let key = border_key(a, b);
                counts
                    .entry(key)
                    .and_modify(|e| e.0 = e.0.saturating_add(1))
                    .or_insert_with(|| {
                        (
                            1,
                            (
                                lat_lon_to_vec3(a.y as f32, a.x as f32, BORDER_RADIUS),
                                lat_lon_to_vec3(b.y as f32, b.x as f32, BORDER_RADIUS),
                            ),
                        )
                    });
            }
        }
    }
    let mut land = Vec::new();
    let mut coast = Vec::new();
    for (_, (count, seg)) in counts {
        if count >= 2 {
            land.push(seg);
        } else {
            coast.push(seg);
        }
    }
    (land, coast)
}

/// Pure: triangulated ribbon for spherical segments (wgpu lines are 1px,
/// so borders need real geometry). Uses subtle cap overlap (`0.35 * half_width`)
/// to close joins cleanly without alpha-blended dark vertex blobs.
pub(crate) fn ribbon_mesh_from_segments(
    segments: &[(Vec3, Vec3)],
    radius: f32,
    half_width: f32,
) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(segments.len() * 4);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(segments.len() * 4);
    let mut indices: Vec<u32> = Vec::with_capacity(segments.len() * 6);
    let cap = half_width * 0.35;
    for (a, b) in segments {
        let dir = (*b - *a).normalize_or_zero();
        if dir == Vec3::ZERO {
            continue;
        }
        let mut ok = true;
        // Per-endpoint perp (radial at that endpoint), sleek minimal caps.
        let ends = [
            (*a - dir * cap, a.normalize_or_zero()),
            (*b + dir * cap, b.normalize_or_zero()),
        ];
        let mut perps = [Vec3::ZERO; 2];
        for (i, (_, n)) in ends.iter().enumerate() {
            let perp = n.cross(dir).normalize_or_zero();
            if perp == Vec3::ZERO {
                ok = false;
                break;
            }
            perps[i] = perp;
        }
        if !ok {
            continue;
        }
        let quad = [
            ends[0].0 - perps[0] * half_width,
            ends[0].0 + perps[0] * half_width,
            ends[1].0 + perps[1] * half_width,
            ends[1].0 - perps[1] * half_width,
        ];
        let base = positions.len() as u32;
        for point in quad {
            let projected = point.normalize_or_zero() * radius;
            positions.push(projected.to_array());
            normals.push(projected.normalize_or_zero().to_array());
        }
        indices.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

pub fn lat_lon_to_vec3(lat: f32, lon: f32, radius: f32) -> Vec3 {
    let phi = (90.0 - lat).to_radians();
    let theta = (lon + 180.0).to_radians();
    let sin_phi = phi.sin();
    Vec3::new(
        -radius * sin_phi * theta.cos(),
        radius * phi.cos(),
        radius * sin_phi * theta.sin(),
    )
}

fn faces_outward(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> bool {
    let a = Vec3::from_array(a);
    let b = Vec3::from_array(b);
    let c = Vec3::from_array(c);
    let normal = (b - a).cross(c - a);
    normal.dot(a) >= 0.0
}

pub(crate) fn nation_color(iso_num: &str) -> Color {
    // Grand-strategy atlas palette (based on
    // cartographic color theory): vibrant jewel-tone national identities
    // with deliberate value + hue contrast between every pair of neighbors,
    // eliminating muddy drab olive/green monotony and harsh red overload.
    const EXPLICIT: &[(&str, (u8, u8, u8))] = &[
        // Western & Central Europe
        ("380", (46, 152, 82)),   // Italia — smeraldo italiano vibrante
        ("276", (82, 96, 114)),   // Germania — acciaio prussiano
        ("250", (52, 110, 214)),  // Francia — blu reale cobalto
        ("826", (188, 66, 98)),   // Regno Unito — rosa-bordeaux britannico
        ("724", (228, 184, 68)),  // Spagna — oro zafferano iberico
        ("620", (42, 138, 118)),  // Portogallo — ottanio atlantico
        ("528", (226, 126, 48)),  // Paesi Bassi — arancio d'Orange
        ("056", (204, 172, 72)),  // Belgio — oro senape reale
        ("442", (126, 186, 212)), // Lussemburgo — azzurro chiaro
        ("756", (194, 76, 86)),   // Svizzera — corallo alpino
        ("040", (218, 208, 186)), // Austria — avorio imperiale asburgico
        ("203", (142, 96, 168)),  // Rep. Ceca — viola boemo
        ("703", (96, 152, 188)),  // Slovacchia — azzurro Tatra
        ("616", (202, 94, 122)),  // Polonia — amaranto-rosa polacco
        ("348", (186, 98, 66)),   // Ungheria — terracotta magiara
        ("642", (214, 162, 64)),  // Romania — oro carpatico
        ("100", (76, 146, 116)),  // Bulgaria — giada balcanica
        ("300", (66, 152, 218)),  // Grecia — azzurro egeo
        ("372", (52, 162, 92)),   // Irlanda — verde smeraldo irlandese
        ("191", (148, 112, 178)), // Croazia — lavanda adriatica
        ("705", (74, 164, 156)),  // Slovenia — turchese alpino
        ("688", (116, 88, 156)),  // Serbia — indaco bizantino
        ("070", (198, 154, 92)),  // Bosnia — ambra dinarica
        ("008", (162, 74, 94)),   // Albania — prugna illirica
        ("807", (210, 148, 86)),  // Macedonia del Nord — albicocca calda
        ("499", (174, 124, 142)), // Montenegro — malva adriatico
        ("498", (144, 166, 204)), // Moldavia — pervinca
        ("196", (222, 164, 96)),  // Cipro — rame dorato
        // Northern & Eastern Europe + Eurasia
        ("752", (46, 108, 192)),  // Svezia — blu reale svedese
        ("578", (126, 84, 154)),  // Norvegia — viola fiordo
        ("246", (192, 214, 232)), // Finlandia — ghiaccio finlandese
        ("208", (188, 92, 86)),   // Danimarca — rame-corallo danese
        ("352", (134, 168, 194)), // Islanda — celeste artico
        ("233", (88, 144, 196)),  // Estonia — azzurro baltico
        ("428", (164, 84, 108)),  // Lettonia — bordeaux-rosa baltico
        ("440", (206, 168, 72)),  // Lituania — ambra baltica
        ("643", (44, 116, 118)),  // Russia — petrolio-ottanio imperiale
        ("804", (232, 190, 62)),  // Ucraina — oro grano
        ("112", (152, 136, 176)), // Bielorussia — malva-ardesia
        ("268", (188, 98, 108)),  // Georgia — corallo caucasico
        ("051", (212, 138, 78)),  // Armenia — albicocca armena
        ("031", (76, 154, 178)),  // Azerbaigian — turchese caspio
        ("398", (78, 164, 188)),  // Kazakistan — celeste della steppa
        ("860", (134, 174, 128)), // Uzbekistan — giada di Samarcanda
        ("795", (208, 168, 98)),  // Turkmenistan — oro del Karakum
        ("417", (186, 112, 118)), // Kirghizistan — rosa-corallo del Tian Shan
        ("762", (154, 124, 168)), // Tagikistan — ametista del Pamir
        // Middle East & North Africa
        ("792", (204, 112, 58)),  // Turchia — ambra-cannella anatolica
        ("364", (126, 84, 148)),  // Iran — porpora persiana
        ("368", (206, 166, 94)),  // Iraq — oro mesopotamico
        ("760", (168, 106, 118)), // Siria — rosa damasceno
        ("682", (52, 142, 98)),   // Arabia Saudita — smeraldo arabico
        ("784", (214, 158, 74)),  // EAU — oro del Golfo
        ("634", (156, 78, 114)),  // Qatar — porpora del Golfo
        ("414", (112, 162, 186)), // Kuwait — celeste
        ("512", (196, 128, 98)),  // Oman — terracotta omanita
        ("887", (176, 104, 84)),  // Yemen — ocra bruciata
        ("400", (188, 146, 114)), // Giordania — rosa di Petra
        ("376", (78, 142, 212)),  // Israele — azzurro
        ("422", (192, 112, 126)), // Libano — cedro-rosa
        ("818", (226, 184, 82)),  // Egitto — oro faraonico
        ("434", (146, 112, 156)), // Libia — ametista sahariana
        ("788", (208, 128, 96)),  // Tunisia — corallo cartaginese
        ("012", (62, 132, 162)),  // Algeria — blu-ottanio mediterraneo
        ("504", (196, 102, 72)),  // Marocco — terracotta di Marrakech
        ("729", (188, 122, 84)),  // Sudan — ocra nubiana
        // Sub-Saharan Africa
        ("710", (212, 158, 66)),  // Sudafrica — oro del Capo
        ("566", (48, 152, 96)),   // Nigeria — smeraldo Nigeria
        ("231", (152, 82, 122)),  // Etiopia — porpora imperiale etiope
        ("404", (194, 116, 76)),  // Kenya — terra rossa della Rift Valley
        ("834", (72, 156, 168)),  // Tanzania — turchese Zanzibar
        ("180", (82, 134, 178)),  // RD del Congo — blu cobalto Congo
        ("024", (186, 94, 82)),   // Angola — rame-ocra
        ("508", (146, 112, 162)), // Mozambico — malva dell'Oceano Indiano
        ("288", (218, 174, 68)),  // Ghana — oro Ashanti
        ("384", (222, 138, 64)),  // Costa d'Avorio — arancio avorio
        ("686", (88, 156, 124)),  // Senegal — giada atlantica
        ("450", (196, 124, 104)), // Madagascar — laterite calda
        ("516", (166, 128, 164)), // Namibia — lavanda del Namib
        ("072", (102, 168, 206)), // Botswana — celeste Kalahari
        ("716", (184, 146, 76)),  // Zimbabwe — ambra dello Zambesi
        ("894", (68, 148, 118)),  // Zambia — malachite
        ("706", (92, 158, 208)),  // Somalia — azzurro del Corno
        ("466", (196, 168, 78)),  // Mali — oro di Timbuctù
        ("562", (214, 142, 76)),  // Niger — arancio saheliano
        ("148", (168, 146, 192)), // Ciad — lavanda del Sahel
        ("120", (182, 116, 98)),  // Camerun — terracotta equatoriale
        // Americas
        ("840", (44, 114, 212)),  // Stati Uniti — blu americano
        ("124", (204, 102, 104)), // Canada — acero canadese rosato
        ("484", (52, 156, 122)),  // Messico — giada messicana
        ("076", (54, 158, 86)),   // Brasile — smeraldo brasiliano
        ("032", (98, 168, 224)),  // Argentina — celeste Patagonia
        ("152", (166, 78, 102)),  // Cile — prugna-rame andino
        ("170", (226, 182, 62)),  // Colombia — oro colombiano
        ("604", (196, 104, 72)),  // Perù — terracotta inca
        ("862", (152, 98, 164)),  // Venezuela — viola caraibico
        ("218", (212, 148, 76)),  // Ecuador — ambra andina
        ("068", (188, 146, 86)),  // Bolivia — ocra dell'Altiplano
        ("600", (168, 116, 144)), // Paraguay — malva del Chaco
        ("858", (134, 186, 218)), // Uruguay — celeste Rio de la Plata
        ("192", (76, 152, 178)),  // Cuba — turchese caraibico
        ("304", (174, 196, 214)), // Groenlandia — ghiaccio polare
        // Asia & Oceania
        ("156", (212, 132, 64)),  // Cina — ambra-cinabro imperiale
        ("356", (232, 142, 54)),  // India — zafferano reale indiano
        ("392", (222, 128, 146)), // Giappone — rosa sakura imperiale
        ("410", (66, 126, 206)),  // Corea del Sud — blu reale coreano
        ("408", (126, 74, 102)),  // Corea del Nord — grafite-prugna
        ("158", (156, 108, 188)), // Taiwan — viola-ametista
        ("586", (48, 144, 94)),   // Pakistan — smeraldo dell'Indo
        ("050", (62, 154, 136)),  // Bangladesh — turchese del Gange
        ("004", (158, 128, 166)), // Afghanistan — lapislazzuli-malva
        ("360", (204, 102, 88)),  // Indonesia — corallo dell'arcipelago
        ("704", (194, 88, 108)),  // Vietnam — cremisi-rosa indocinese
        ("764", (116, 98, 178)),  // Thailandia — indaco del Siam
        ("458", (218, 172, 66)),  // Malesia — oro malese
        ("608", (82, 148, 204)),  // Filippine — azzurro del Pacifico
        ("104", (192, 142, 84)),  // Myanmar — ambra birmana
        ("496", (166, 114, 156)), // Mongolia — viola della steppa
        ("036", (222, 166, 74)),  // Australia — oro outback
        ("554", (68, 138, 164)),  // Nuova Zelanda — blu-teal australe
        ("598", (176, 118, 92)),  // Papua Nuova Guinea — rame tropicale
    ];
    // Curated 16-hue Jewel Atlas minor palette (rich variety of golds,
    // blues, purples, corals, ambers, teals and ivories — only 2 greens!).
    const MINOR: &[(u8, u8, u8)] = &[
        (74, 144, 198),  // cerulean
        (214, 162, 72),  // saffron gold
        (158, 102, 172), // royal amethyst
        (202, 112, 86),  // warm coral-terracotta
        (68, 152, 154),  // maritime teal
        (196, 118, 134), // dusty rose
        (216, 192, 134), // imperial parchment
        (104, 118, 186), // periwinkle indigo
        (214, 136, 68),  // amber ochre
        (64, 152, 106),  // emerald jade
        (168, 128, 164), // heather plum
        (114, 168, 208), // sky azure
        (192, 144, 96),  // warm bronze
        (142, 92, 128),  // mulberry
        (82, 156, 132),  // seafoam jade
        (206, 176, 84),  // wheat gold
    ];
    if let Some(&(_, (r, g, b))) = EXPLICIT.iter().find(|(iso, _)| *iso == iso_num) {
        return Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
    }
    // FNV-1a identical to web hashIso (JS Math.abs on signed 32-bit).
    let mut h: i32 = 2166136261u32 as i32;
    for byte in iso_num.as_bytes() {
        h ^= i32::from(*byte);
        h = h.wrapping_mul(16777619);
    }
    let idx = (h.unsigned_abs() as usize) % MINOR.len();
    let (r, g, b) = MINOR[idx];
    Color::srgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn srgb_channels(iso_num: &str) -> [f32; 3] {
        let c = nation_color(iso_num).to_srgba().to_f32_array();
        [c[0], c[1], c[2]]
    }

    fn assert_hex(iso_num: &str, expected: [u8; 3]) {
        let got = srgb_channels(iso_num);
        for i in 0..3 {
            assert!(
                (got[i] - expected[i] as f32 / 255.0).abs() <= 1.0 / 255.0,
                "{iso_num} channel {i}: got {}, want {}",
                got[i],
                expected[i] as f32 / 255.0
            );
        }
    }

    #[test]
    fn geographic_presentation_alpha_is_limited_to_globe_country_fills() {
        for mode in MapMode::ALL {
            assert_eq!(
                paint_alpha_for_surface(mode, false, GlobePresentation::Political),
                1.0
            );
            assert_eq!(
                paint_alpha_for_surface(mode, false, GlobePresentation::Geographic),
                GEOGRAPHIC_FILL_ALPHA
            );
            assert_eq!(
                paint_alpha_for_surface(mode, true, GlobePresentation::Political),
                paint_alpha(mode, true)
            );
            // Pure ISS Satellite hides political fills on BOTH 3D globe and 2D flat map.
            assert_eq!(
                paint_alpha_for_surface(mode, true, GlobePresentation::Geographic),
                GEOGRAPHIC_FILL_ALPHA
            );
        }

        assert_eq!(
            paint_alpha_mode_for_surface(false, GlobePresentation::Political),
            AlphaMode::Opaque
        );
        assert_eq!(
            paint_alpha_mode_for_surface(false, GlobePresentation::Geographic),
            AlphaMode::Blend
        );
        assert_eq!(
            paint_alpha_mode_for_surface(true, GlobePresentation::Geographic),
            AlphaMode::Blend
        );
    }

    #[test]
    fn player_outline_exists_only_on_the_satellite_views() {
        let mut app = App::new();
        app.insert_resource(GlobePresentation::Political)
            .insert_resource(crate::economy::PlayerNation::default())
            .insert_resource(CountryLandIndex::from_shapes(
                &load_countries().expect("countries"),
            ))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, sync_player_outline);
        let outlines = |app: &mut App| {
            app.update();
            let world = app.world_mut();
            world.query::<&PlayerOutline>().iter(world).count()
        };
        assert_eq!(outlines(&mut app), 0);
        app.insert_resource(GlobePresentation::Geographic);
        assert_eq!(outlines(&mut app), 2, "one for the map, one for the globe");
        app.insert_resource(GlobePresentation::Political);
        assert_eq!(outlines(&mut app), 0);
    }

    #[test]
    fn presentation_alpha_preserves_country_rgb_tints() {
        let tint = Color::srgb(0.14, 0.28, 0.42);
        let tint_channels = tint.to_srgba().to_f32_array();
        let globe = with_presentation_paint_alpha(
            tint,
            MapMode::Energia,
            false,
            GlobePresentation::Geographic,
        )
        .to_srgba()
        .to_f32_array();
        assert_eq!(&globe[..3], &tint_channels[..3]);
        assert!((globe[3] - GEOGRAPHIC_FILL_ALPHA).abs() < 1e-6);

        let flat_map = with_presentation_paint_alpha(
            tint,
            MapMode::Energia,
            true,
            GlobePresentation::Geographic,
        )
        .to_srgba()
        .to_f32_array();
        assert_eq!(&flat_map[..3], &tint_channels[..3]);
        assert!((flat_map[3] - GEOGRAPHIC_FILL_ALPHA).abs() < 1e-6);
    }

    #[test]
    fn nation_color_featured_atlas() {
        assert_hex("380", [46, 152, 82]); // Italia — smeraldo italiano vibrante
        assert_hex("840", [44, 114, 212]); // USA — blu americano
        assert_hex("643", [44, 116, 118]); // Russia — petrolio-ottanio imperiale
        assert_hex("156", [212, 132, 64]); // Cina — ambra-cinabro imperiale
    }

    #[test]
    fn nation_color_minor_falls_back_to_minor_palette() {
        // 214 (Dominican Rep.) has no explicit entry; hashIso -> minor palette.
        let got = srgb_channels("214");
        let smax = got.iter().copied().fold(f32::MIN, f32::max);
        assert!(
            smax > 0.35 && smax < 0.95,
            "minor color should be legible, not too dark or too pale: {got:?}"
        );
    }

    #[test]
    fn nation_color_is_deterministic() {
        for iso in ["380", "840", "643", "156", "214"] {
            assert_eq!(
                nation_color(iso).to_srgba().to_f32_array(),
                nation_color(iso).to_srgba().to_f32_array(),
                "{iso} not deterministic"
            );
        }
    }

    #[test]
    fn north_pole_is_positive_y() {
        let point = lat_lon_to_vec3(90.0, 0.0, 2.0);
        assert!((point.y - 2.0).abs() < 1e-5);
        assert!(point.x.abs() < 1e-5);
        assert!(point.z.abs() < 1e-5);
    }

    #[test]
    fn border_segments_dedup_shared_edge_on_radius() {
        let square = |lon0: f64| {
            Polygon::new(
                LineString::new(vec![
                    Coord { x: lon0, y: 0.0 },
                    Coord {
                        x: lon0 + 10.0,
                        y: 0.0,
                    },
                    Coord {
                        x: lon0 + 10.0,
                        y: 10.0,
                    },
                    Coord { x: lon0, y: 10.0 },
                    Coord { x: lon0, y: 0.0 },
                ]),
                vec![],
            )
        };
        let countries = vec![
            CountryShape {
                iso_num: "001".into(),
                name: "A".into(),
                polygons: vec![square(0.0)],
            },
            CountryShape {
                iso_num: "002".into(),
                name: "B".into(),
                polygons: vec![square(10.0)],
            },
        ];
        let segments = border_segments(&countries);
        // 4 + 4 edges minus the shared lon=10 edge.
        assert_eq!(segments.len(), 7);
        for (a, b) in &segments {
            for point in [a, b] {
                assert!(
                    (point.length() - BORDER_RADIUS).abs() < 1e-4,
                    "point {point} off radius {BORDER_RADIUS}"
                );
            }
        }
    }

    #[test]
    fn ribbon_mesh_counts_radius_and_no_nan() {
        let segments = vec![
            (
                lat_lon_to_vec3(0.0, 0.0, BORDER_RADIUS),
                lat_lon_to_vec3(0.0, 10.0, BORDER_RADIUS),
            ),
            (
                lat_lon_to_vec3(0.0, 10.0, BORDER_RADIUS),
                lat_lon_to_vec3(10.0, 10.0, BORDER_RADIUS),
            ),
            (
                lat_lon_to_vec3(80.0, -40.0, BORDER_RADIUS),
                lat_lon_to_vec3(70.0, -30.0, BORDER_RADIUS),
            ),
            // Degenerate: skipped.
            (
                lat_lon_to_vec3(5.0, 5.0, BORDER_RADIUS),
                lat_lon_to_vec3(5.0, 5.0, BORDER_RADIUS),
            ),
        ];
        let mesh = ribbon_mesh_from_segments(&segments, BORDER_RADIUS, BORDER_HALF_WIDTH);
        // 3 valid segments: 4 verts / 6 indices each.
        assert_eq!(mesh.count_vertices(), 12);
        let indices = match mesh.indices().expect("indices") {
            Indices::U32(indices) => indices,
            Indices::U16(_) => panic!("expected U32 indices"),
        };
        assert_eq!(indices.len(), 18);
        assert!(indices.iter().all(|&i| (i as usize) < 12));
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions")
            .as_float3()
            .expect("float3");
        for point in positions {
            assert!(point.iter().all(|c| c.is_finite()), "NaN in {point:?}");
            let len = Vec3::from_array(*point).length();
            assert!(
                (len - BORDER_RADIUS).abs() < 1e-4,
                "point {point:?} off radius {BORDER_RADIUS}: {len}"
            );
        }
        // Empty input stays a valid empty TriangleList mesh.
        let empty = ribbon_mesh_from_segments(&[], BORDER_RADIUS, BORDER_HALF_WIDTH);
        assert_eq!(empty.count_vertices(), 0);
    }

    fn assert_color(color: Color, expected: [u8; 3]) {
        let got = color.to_srgba().to_f32_array();
        for i in 0..3 {
            assert!(
                (got[i] - expected[i] as f32 / 255.0).abs() <= 1.0 / 255.0,
                "channel {i}: got {}, want {}",
                got[i],
                expected[i] as f32 / 255.0
            );
        }
    }

    #[test]
    fn gdp_per_capita_bands_at_boundaries() {
        assert_color(gdp_per_capita_color(9.99), GDP_PER_CAPITA_COLORS[0]);
        assert_color(gdp_per_capita_color(10.0), GDP_PER_CAPITA_COLORS[1]);
        assert_color(gdp_per_capita_color(29.99), GDP_PER_CAPITA_COLORS[1]);
        assert_color(gdp_per_capita_color(30.0), GDP_PER_CAPITA_COLORS[2]);
    }

    #[test]
    fn energy_bands_at_boundaries() {
        assert_color(energy_color(0.96), ENERGY_COLORS[0]);
        assert_color(energy_color(0.97), ENERGY_COLORS[1]);
        assert_color(energy_color(0.999), ENERGY_COLORS[1]);
        assert_color(energy_color(1.0), ENERGY_COLORS[2]);
    }

    #[test]
    fn debt_bands_at_boundaries() {
        assert_color(debt_color(59.99), DEBT_COLORS[0]);
        assert_color(debt_color(60.0), DEBT_COLORS[1]);
        assert_color(debt_color(100.0), DEBT_COLORS[1]);
        assert_color(debt_color(100.01), DEBT_COLORS[2]);
    }

    #[test]
    fn drought_and_bloc_bands() {
        assert_color(drought_color(0.19), DROUGHT_COLORS[0]);
        assert_color(drought_color(0.2), DROUGHT_COLORS[1]);
        assert_color(drought_color(0.5), DROUGHT_COLORS[1]);
        assert_color(drought_color(0.51), DROUGHT_COLORS[2]);
        assert_color(bloc_color(BlocId::Western), BLOC_WESTERN_COLOR);
        assert_color(bloc_color(BlocId::Eastern), BLOC_EASTERN_COLOR);
        assert_color(bloc_color(BlocId::Nonaligned), BLOC_NONALIGNED_COLOR);
        // No bloc yet (opening save before review) falls back to no-data grey.
        let metrics = NationMetrics {
            gdp_per_capita_k: 1.0,
            energy_reserve_ratio: 1.0,
            debt_to_gdp_pct: 10.0,
            drought_severity: 0.0,
            bloc: None,
            relation: 0.0,
            stability_pct: 50.0,
            in_war: false,
        };
        assert_color(
            paint_color(MapMode::Blocco, "380", Some(metrics)),
            NO_DATA_COLOR,
        );
        assert_color(
            paint_color(MapMode::Clima, "380", Some(metrics)),
            DROUGHT_COLORS[0],
        );
    }

    #[test]
    fn country_land_index_keeps_sampled_sites_strictly_on_land() {
        let shapes = load_countries().expect("countries");
        let index = CountryLandIndex::from_shapes(&shapes);
        // Rome is inside Italy; mid-Tyrrhenian Sea is water (not inside Italy).
        assert!(index.contains_point("380", 12.5, 41.9));
        assert!(!index.contains_point("380", 11.2, 40.2));
        for iso in ["380", "250", "724", "392", "840"] {
            let econ = crate::economy::economy_for(iso).expect(iso);
            let sites = index.sample_land_sites(iso, econ.lat as f32, econ.lon as f32, 12);
            assert_eq!(sites.len(), 12);
            for (lat, lon) in sites {
                assert!(
                    index.contains_point(iso, f64::from(lon), f64::from(lat)),
                    "sampled site ({lat}, {lon}) for {iso} landed outside territory!"
                );
                if iso == "250" {
                    assert!(lat > 41.0, "French plant sent overseas: ({lat}, {lon})");
                }
            }
        }
    }

    #[test]
    fn legend_stops_match_real_paint_colors() {
        let metrics = |gdp, energy, debt, drought, bloc| NationMetrics {
            gdp_per_capita_k: gdp,
            energy_reserve_ratio: energy,
            debt_to_gdp_pct: debt,
            drought_severity: drought,
            bloc,
            relation: 0.0,
            stability_pct: 60.0,
            in_war: false,
        };
        let assert_stops = |mode: MapMode, samples: &[NationMetrics]| {
            let model = mode.legend_model("380");
            assert_eq!(model.stops.len(), samples.len(), "{mode:?}");
            for (stop, metrics) in model.stops.iter().zip(samples) {
                assert_color(paint_color(mode, "380", Some(*metrics)), stop.color);
            }
        };
        assert_stops(
            MapMode::PilProCapite,
            &[
                metrics(5.0, 1.0, 10.0, 0.0, Some(BlocId::Western)),
                metrics(20.0, 1.0, 10.0, 0.0, Some(BlocId::Western)),
                metrics(40.0, 1.0, 10.0, 0.0, Some(BlocId::Western)),
            ],
        );
        assert_stops(
            MapMode::Energia,
            &[
                metrics(20.0, 0.9, 10.0, 0.0, Some(BlocId::Western)),
                metrics(20.0, 0.985, 10.0, 0.0, Some(BlocId::Western)),
                metrics(20.0, 1.05, 10.0, 0.0, Some(BlocId::Western)),
            ],
        );
        assert_stops(
            MapMode::Debito,
            &[
                metrics(20.0, 1.0, 30.0, 0.0, Some(BlocId::Western)),
                metrics(20.0, 1.0, 80.0, 0.0, Some(BlocId::Western)),
                metrics(20.0, 1.0, 120.0, 0.0, Some(BlocId::Western)),
            ],
        );
        assert_stops(
            MapMode::Clima,
            &[
                metrics(20.0, 1.0, 10.0, 0.1, Some(BlocId::Western)),
                metrics(20.0, 1.0, 10.0, 0.35, Some(BlocId::Western)),
                metrics(20.0, 1.0, 10.0, 0.8, Some(BlocId::Western)),
            ],
        );
        let bloc_legend = MapMode::Blocco.legend_model("380");
        for bloc in [BlocId::Western, BlocId::Eastern, BlocId::Nonaligned] {
            let stop = bloc_legend
                .stops
                .iter()
                .find(|stop| stop.label == bloc.label())
                .expect("bloc stop");
            let m = metrics(20.0, 1.0, 10.0, 0.0, Some(bloc));
            assert_color(paint_color(MapMode::Blocco, "380", Some(m)), stop.color);
        }
        let missing = bloc_legend
            .stops
            .iter()
            .find(|stop| stop.label == "N/D")
            .expect("no-data stop");
        assert_color(paint_color(MapMode::Blocco, "380", None), missing.color);
    }

    #[test]
    fn non_politica_without_metrics_is_neutral_grey() {
        for mode in [
            MapMode::PilProCapite,
            MapMode::Energia,
            MapMode::Debito,
            MapMode::Clima,
            MapMode::Blocco,
        ] {
            assert_color(paint_color(mode, "380", None), NO_DATA_COLOR);
        }
        let bad = NationMetrics {
            gdp_per_capita_k: f64::NAN,
            energy_reserve_ratio: 1.0,
            debt_to_gdp_pct: 10.0,
            drought_severity: 0.0,
            bloc: None,
            relation: 0.0,
            stability_pct: 50.0,
            in_war: false,
        };
        assert_color(
            paint_color(MapMode::Energia, "380", Some(bad)),
            NO_DATA_COLOR,
        );
        // Politica ignora le metriche (anche assenti) e usa il colore politico.
        assert_eq!(
            paint_color(MapMode::Politica, "380", None)
                .to_srgba()
                .to_f32_array(),
            nation_color("380").to_srgba().to_f32_array()
        );
    }

    fn color_channels(color: Color) -> [f32; 3] {
        let c = color.to_srgba().to_f32_array();
        [c[0], c[1], c[2]]
    }

    #[test]
    fn controlled_territory_takes_controller_color() {
        assert_eq!(effective_color_iso("804", "643"), "643");
        assert_eq!(effective_color_iso("804", ""), "804");
        assert_eq!(effective_color_iso("380", "380"), "380");
        let controller = color_channels(nation_color("643"));
        let occupied = color_channels(political_base_color("804", "643", "380"));
        for channel in 0..3 {
            assert!(
                (occupied[channel] - controller[channel]).abs() < 1e-6,
                "channel {channel}: {occupied:?} != {controller:?}"
            );
        }
        let independent = color_channels(political_base_color("804", "", "380"));
        let own = color_channels(nation_color("804"));
        assert_eq!(independent, own);
        let self_controlled = color_channels(political_base_color("804", "804", "380"));
        assert_eq!(self_controlled, own);
        // Non-political modes ignore the controller.
        let metrics = NationMetrics {
            gdp_per_capita_k: 42.0,
            energy_reserve_ratio: 1.0,
            debt_to_gdp_pct: 80.0,
            drought_severity: 0.1,
            bloc: Some(BlocId::Western),
            relation: 30.0,
            stability_pct: 75.0,
            in_war: false,
        };
        assert_eq!(
            color_channels(paint_color_with_context(
                MapMode::PilProCapite,
                "804",
                Some(metrics),
                "643",
                "380",
                false,
            )),
            color_channels(paint_color(MapMode::PilProCapite, "804", Some(metrics),))
        );
    }

    #[test]
    fn player_and_player_held_get_warm_refinement() {
        let base = color_channels(nation_color("380"));
        let player = color_channels(political_base_color("380", "", "380"));
        let held_by_player = color_channels(political_base_color("040", "380", "380"));
        let target = [215.0 / 255.0, 205.0 / 255.0, 175.0 / 255.0];
        let distance = |c: [f32; 3]| {
            (c[0] - target[0]).powi(2) + (c[1] - target[1]).powi(2) + (c[2] - target[2]).powi(2)
        };
        assert!(distance(player) < distance(base));
        // The legend sample is the tinted colour, not the raw palette.
        assert_ne!(political_rgb("380", "380"), nation_rgb("380"));
        assert_eq!(political_rgb("840", "380"), nation_rgb("840"));
        assert_eq!(player, held_by_player);
    }

    #[test]
    fn largest_exterior_centroid_square_and_antimeridian() {
        let square = |pts: [(f64, f64); 4]| {
            let mut coords: Vec<Coord<f64>> = pts.iter().map(|&(x, y)| Coord { x, y }).collect();
            coords.push(coords[0]);
            Polygon::new(LineString::new(coords), vec![])
        };
        // lon 10..20, lat 40..50 -> center (45, 15).
        let (lat, lon) = largest_exterior_centroid(&[square([
            (10.0, 40.0),
            (20.0, 40.0),
            (20.0, 50.0),
            (10.0, 50.0),
        ])]);
        assert!((lat - 45.0).abs() < 1e-4, "lat {lat}");
        assert!((lon - 15.0).abs() < 1e-4, "lon {lon}");
        // Crossing the antimeridian: 170..-170 unwraps to 170..190 -> center lon 180.
        let (lat, lon) = largest_exterior_centroid(&[square([
            (170.0, 0.0),
            (-170.0, 0.0),
            (-170.0, 10.0),
            (170.0, 10.0),
        ])]);
        assert!((lat - 5.0).abs() < 1e-4, "lat {lat}");
        assert!(
            lon.abs() > 179.99,
            "lon {lon} not renormalized to antimeridian"
        );
    }

    #[test]
    fn large_country_triangles_do_not_sink_below_ocean() {
        // Regression: earcut triangles of large countries span tens of
        // degrees; as flat chords their interiors sagged below the ocean
        // sphere (R=GLOBE_RADIUS), leaving hollow interiors on the globe.
        // With subdivision (max arc 6°) every face stays above the ocean.
        let countries = load_countries().expect("world geojson");
        for iso in ["076", "643", "124", "840"] {
            // Brasile, Russia, Canada, USA
            let country = countries
                .iter()
                .find(|c| c.iso_num == iso)
                .unwrap_or_else(|| panic!("country {iso}"));
            let mesh = country_mesh(&country.polygons).expect("mesh");
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .expect("positions")
                .as_float3()
                .expect("float3");
            assert!(
                positions
                    .iter()
                    .all(|p| { (Vec3::from_array(*p).length() - COUNTRY_RADIUS).abs() < 1e-4 }),
                "{iso}: vertex off country radius"
            );
            for tri in positions.as_chunks::<3>().0 {
                let centroid = (Vec3::from_array(tri[0])
                    + Vec3::from_array(tri[1])
                    + Vec3::from_array(tri[2]))
                    / 3.0;
                assert!(
                    centroid.length() > GLOBE_RADIUS,
                    "{iso}: triangle centroid sinks below ocean: {} at {centroid:?}",
                    centroid.length()
                );
            }
        }
    }

    #[test]
    fn loads_world_countries_and_builds_italy() {
        let countries = load_countries().expect("world geojson");
        assert_eq!(countries.len(), 173);
        assert!(countries.iter().all(|country| country.iso_num != "010"));
        assert!(countries.iter().all(|country| country.iso_num != "000"));
        let italy = countries
            .iter()
            .find(|country| country.iso_num == "380" || country.name == "Italy")
            .expect("Italy");
        let mesh = country_mesh(&italy.polygons).expect("Italy mesh");
        assert!(mesh.count_vertices() > 3);
        // Italy bbox is roughly lat 38..47, lon 8..18: centroid must land inside.
        assert!(
            (38.0..47.0).contains(&italy.centroid().0) && (8.0..18.0).contains(&italy.centroid().1),
            "Italy centroid {:?}",
            italy.centroid()
        );
        for country in &countries {
            assert!(
                crate::economy::economy_for(&country.iso_num).is_some(),
                "{} has no economy",
                country.iso_num
            );
        }
    }

    #[test]
    fn country_mesh_carries_globe_uvs_for_relief_texture() {
        let countries = load_countries().expect("world geojson");
        let italy = countries
            .iter()
            .find(|country| country.iso_num == "380")
            .expect("Italy");
        let mesh = country_mesh(&italy.polygons).expect("Italy mesh");
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions")
            .as_float3()
            .expect("float3");
        let uvs = match mesh.attribute(Mesh::ATTRIBUTE_UV_0).expect("uvs") {
            bevy::mesh::VertexAttributeValues::Float32x2(uvs) => uvs,
            _ => panic!("expected Float32x2 UVs"),
        };
        assert_eq!(positions.len(), uvs.len());
        assert!(uvs.iter().all(|[u, v]| u.is_finite() && v.is_finite()));
        // Italy sits around lon 8..18, lat 38..47 in the equirectangular map.
        let min_u = uvs.iter().map(|uv| uv[0]).fold(f32::MAX, f32::min);
        let max_u = uvs.iter().map(|uv| uv[0]).fold(f32::MIN, f32::max);
        let min_v = uvs.iter().map(|uv| uv[1]).fold(f32::MAX, f32::min);
        let max_v = uvs.iter().map(|uv| uv[1]).fold(f32::MIN, f32::max);
        assert!(
            min_u >= 0.5 && max_u <= 0.58 && min_v >= 0.22 && max_v <= 0.31,
            "Italy UV bounds u {min_u}..{max_u} v {min_v}..{max_v}"
        );
    }
}
