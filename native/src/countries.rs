use std::collections::{BTreeMap, BTreeSet};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use geo::{Coord, LineString, Polygon, TriangulateEarcut};
use geojson::{GeoJson, Geometry, GeometryValue};

use crate::blocs::BlocId;
use crate::economy::{player_iso, NationEconomy};
use crate::game::{GlobePresentation, MapMode};
use crate::globe::{setup_globe_textures, GlobeTextures, GLOBE_RADIUS};
use crate::picking::{nation_look, NationFocus};

const COUNTRY_RADIUS: f32 = GLOBE_RADIUS + 0.009;
pub(crate) const BORDER_RADIUS: f32 = GLOBE_RADIUS + 0.013;
/// Half-width of the globe border ribbon. Full width 0.009 world units on
/// R=2.0 is ~0.26° of arc (~1-2px at typical globe sizes), clearly visible
/// where a 1px LineList was lost under Fxaa, without swallowing small states.
const BORDER_HALF_WIDTH: f32 = 0.0045;

#[derive(Component)]
pub struct GlobeSurface;

#[derive(Component)]
pub struct MapSurface;

pub struct CountriesPlugin;

impl Plugin for CountriesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_countries.after(setup_globe_textures))
            .add_systems(Update, recolor_nations_by_mode);
    }
}

#[derive(Component)]
pub struct Nation {
    pub iso_num: String,
    pub name: String,
}

/// (lat, lon) centroid of the nation's largest exterior ring; globe labels
/// only. Kept separate from `Nation` so other spawn sites stay untouched.
#[derive(Component)]
pub struct NationCentroid {
    pub lat_lon: (f32, f32),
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

/// Soglie e colori reali delle fasce tematiche: unica fonte per
/// `paint_color` e per la legenda del dock (`game::MapMode::legend_model`).
pub(crate) const GDP_PER_CAPITA_THRESHOLDS: [f64; 2] = [10.0, 30.0];
pub(crate) const GDP_PER_CAPITA_COLORS: [[u8; 3]; 3] = [
    [0x8a, 0x4a, 0x3a], // <10k #8a4a3a
    [0xb0, 0x8d, 0x4f], // 10-30k #b08d4f
    [0x4f, 0x7d, 0x8a], // >=30k #4f7d8a
];
pub(crate) const ENERGY_THRESHOLDS: [f64; 2] = [0.97, 1.0];
pub(crate) const ENERGY_COLORS: [[u8; 3]; 3] = [
    [0x9c, 0x3d, 0x34], // <0.97 #9c3d34
    [0xc1, 0x9a, 0x3f], // 0.97-1.0 #c19a3f
    [0x4f, 0x7d, 0x5a], // >=1.0 #4f7d5a
];
pub(crate) const DEBT_THRESHOLDS: [f64; 2] = [60.0, 100.0];
pub(crate) const DEBT_COLORS: [[u8; 3]; 3] = [
    [0x4f, 0x7d, 0x8a], // <60 #4f7d8a
    [0xc1, 0x9a, 0x3f], // 60-100 #c19a3f
    [0x9c, 0x3d, 0x34], // >100 #9c3d34
];
pub(crate) const DROUGHT_THRESHOLDS: [f64; 2] = [0.2, 0.5];
pub(crate) const DROUGHT_COLORS: [[u8; 3]; 3] = [
    [0x4f, 0x7d, 0x5a], // <0.2 #4f7d5a
    [0xc1, 0x9a, 0x3f], // 0.2-0.5 #c19a3f
    [0x9c, 0x3d, 0x34], // >0.5 #9c3d34
];
pub(crate) const BLOC_WESTERN_COLOR: [u8; 3] = [0x3a, 0x6e, 0xa5];
pub(crate) const BLOC_EASTERN_COLOR: [u8; 3] = [0xa5, 0x3a, 0x3a];
pub(crate) const BLOC_NONALIGNED_COLOR: [u8; 3] = [0x8a, 0x8f, 0x98];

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
/// usa il colore HOI4 esistente; negli altri modi, metriche assenti o non
/// finite => `NO_DATA_COLOR`.
fn paint_color(mode: MapMode, iso_num: &str, metrics: Option<NationMetrics>) -> Color {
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
            |m| gdp_per_capita_color(m.gdp_per_capita_k),
        ),
        MapMode::Energia => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| energy_color(m.energy_reserve_ratio),
        ),
        MapMode::Debito => {
            finite.map_or_else(|| srgb(NO_DATA_COLOR), |m| debt_color(m.debt_to_gdp_pct))
        }
        MapMode::Clima => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| drought_color(m.drought_severity),
        ),
        MapMode::Blocco => finite.map_or_else(
            || srgb(NO_DATA_COLOR),
            |m| m.bloc.map_or_else(|| srgb(NO_DATA_COLOR), bloc_color),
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

/// RGB reale del colore politico HOI4 di una nazione, per i campioni della
/// legenda `Politica` (stessa palette di `paint_color`).
pub(crate) fn nation_rgb(iso_num: &str) -> [u8; 3] {
    let c = nation_color(iso_num).to_srgba();
    [
        (c.red * 255.0).round() as u8,
        (c.green * 255.0).round() as u8,
        (c.blue * 255.0).round() as u8,
    ]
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

/// Political tint matching web `resolveHoi4NationTint`: controlled nations
/// take the controller's HOI4 color; the player's own territory and land held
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
) -> Color {
    if mode == MapMode::Politica {
        political_base_color(iso_num, controller_iso, player)
    } else {
        paint_color(mode, iso_num, metrics)
    }
}

/// Default/political alpha values: opaque on the globe; on the flat HOI4 map
/// the political wash is translucent so the terrain texture breathes through
/// (web alphas: 0.46 in political mode, 0.6 in the other modes).
pub(crate) fn paint_alpha(mode: MapMode, is_map: bool) -> f32 {
    if !is_map {
        1.0
    } else if mode == MapMode::Politica {
        0.46
    } else {
        0.6
    }
}

const GEOGRAPHIC_GLOBE_FILL_ALPHA: f32 = 0.52;

fn paint_alpha_for_surface(mode: MapMode, is_map: bool, presentation: GlobePresentation) -> f32 {
    if is_map {
        paint_alpha(mode, true)
    } else if presentation == GlobePresentation::Geographic {
        GEOGRAPHIC_GLOBE_FILL_ALPHA
    } else {
        paint_alpha(mode, false)
    }
}

fn paint_alpha_mode_for_surface(is_map: bool, presentation: GlobePresentation) -> AlphaMode {
    if is_map || presentation == GlobePresentation::Geographic {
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
) {
    if last_sig.is_some() && !mode.is_changed() && !presentation.is_changed() && changed.is_empty()
    {
        return;
    }
    let player = player_iso();
    let mut controller_sig: Vec<String> = economies
        .iter()
        .map(|(nation, economy)| format!("{}:{}", nation.iso_num, economy.controller_iso))
        .collect();
    controller_sig.sort();
    let mut sig = format!(
        "{:?}|{:?}|{}|{}",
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
                format!(
                    "{}:{:.4}:{:.4}:{:.4}",
                    nation.iso_num,
                    per_capita,
                    economy.energy_reserve_ratio,
                    economy.debt_to_gdp_pct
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
            (economy.population_m > 0.0).then_some((
                nation.iso_num.clone(),
                NationMetrics {
                    gdp_per_capita_k: economy.gdp_b / economy.population_m,
                    energy_reserve_ratio: economy.energy_reserve_ratio,
                    debt_to_gdp_pct: economy.debt_to_gdp_pct,
                    drought_severity: economy.drought(),
                    bloc: economy.bloc,
                },
            ))
        })
        .collect();
    for (nation, mut paint, material, map_surface, globe_surface) in &mut paints {
        let controller_iso = controllers
            .get(&nation.iso_num)
            .map(String::as_str)
            .unwrap_or("");
        let is_map = map_surface.is_some();
        let surface_presentation = if globe_surface.is_some() {
            *presentation
        } else {
            GlobePresentation::Political
        };
        let color = with_presentation_paint_alpha(
            paint_color_with_context(
                *mode,
                &nation.iso_num,
                metrics.get(&nation.iso_num).copied(),
                controller_iso,
                player,
            ),
            *mode,
            is_map,
            surface_presentation,
        );
        paint.base = color;
        let selected = focus.selected.as_deref() == Some(nation.iso_num.as_str());
        let hovered = focus.hovered.as_deref() == Some(nation.iso_num.as_str());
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
    let border_segments = border_segments(&countries);

    for country in countries {
        let Some(mesh) = country_mesh(&country.polygons) else {
            warn!(
                "Skipping {} ({}): no triangulated mesh",
                country.name, country.iso_num
            );
            continue;
        };
        let base = nation_color(&country.iso_num);
        let centroid = country.centroid();
        commands.spawn((
            Name::new(country.name.clone()),
            Nation {
                iso_num: country.iso_num.clone(),
                name: country.name,
            },
            NationCentroid { lat_lon: centroid },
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

    if !border_segments.is_empty() {
        commands.spawn((
            Name::new("CountryBorders"),
            GlobeSurface,
            Pickable::IGNORE,
            Mesh3d(meshes.add(ribbon_mesh_from_segments(
                &border_segments,
                BORDER_RADIUS,
                BORDER_HALF_WIDTH,
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                // #13171d at 0.78 alpha, same unlit/Blend pattern as the graticule.
                base_color: Color::srgba(19.0 / 255.0, 23.0 / 255.0, 29.0 / 255.0, 0.78),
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
fn largest_exterior_centroid(polygons: &[Polygon<f64>]) -> (f32, f32) {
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

fn country_mesh(polygons: &[Polygon<f64>]) -> Option<Mesh> {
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
pub(crate) fn border_segments(countries: &[CountryShape]) -> Vec<(Vec3, Vec3)> {
    let mut seen: BTreeSet<((i64, i64), (i64, i64))> = BTreeSet::new();
    let mut segments = Vec::new();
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
                if a == b || !seen.insert(border_key(a, b)) {
                    continue;
                }
                segments.push((
                    lat_lon_to_vec3(a.y as f32, a.x as f32, BORDER_RADIUS),
                    lat_lon_to_vec3(b.y as f32, b.x as f32, BORDER_RADIUS),
                ));
            }
        }
    }
    segments
}

/// Pure: triangulated ribbon for spherical segments (wgpu lines are 1px,
/// so borders need real geometry). Each segment becomes one quad: endpoints
/// extended by `half_width` along the tangent direction (extended square
/// caps close joins between adjacent segments without miter math), sides
/// offset by ±`half_width` along perp = normalize(cross(radial, dir)).
/// Every vertex is reprojected onto `radius` so the ribbon hugs the sphere.
/// Degenerate segments (zero length / dir parallel to radial) are skipped.
/// Normals are radial; winding faces outward.
pub(crate) fn ribbon_mesh_from_segments(
    segments: &[(Vec3, Vec3)],
    radius: f32,
    half_width: f32,
) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(segments.len() * 4);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(segments.len() * 4);
    let mut indices: Vec<u32> = Vec::with_capacity(segments.len() * 6);
    for (a, b) in segments {
        let dir = (*b - *a).normalize_or_zero();
        if dir == Vec3::ZERO {
            continue;
        }
        let mut ok = true;
        // Per-endpoint perp (radial at that endpoint), extended caps.
        let ends = [
            (*a - dir * half_width, a.normalize_or_zero()),
            (*b + dir * half_width, b.normalize_or_zero()),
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
    // Faithful port of src/data/hoi4Palette.ts HOI4_COUNTRY_COLORS / HOI4_MINOR_PALETTE.
    const EXPLICIT: &[(&str, (u8, u8, u8))] = &[
        ("380", (85, 112, 78)),   // #55704e
        ("276", (88, 95, 102)),   // #585f66
        ("250", (73, 99, 128)),   // #496380
        ("826", (140, 83, 88)),   // #8c5358
        ("724", (150, 124, 75)),  // #967c4b
        ("620", (75, 104, 82)),   // #4b6852
        ("528", (149, 109, 73)),  // #956d49
        ("056", (142, 130, 90)),  // #8e825a
        ("442", (106, 124, 130)), // #6a7c82
        ("756", (133, 78, 75)),   // #854e4b
        ("040", (142, 133, 122)), // #8e857a
        ("203", (82, 112, 120)),  // #527078
        ("703", (105, 124, 132)), // #697c84
        ("616", (138, 93, 103)),  // #8a5d67
        ("348", (126, 99, 72)),   // #7e6348
        ("642", (142, 129, 74)),  // #8e814a
        ("100", (93, 112, 82)),   // #5d7052
        ("300", (90, 118, 140)),  // #5a768c
        ("372", (85, 117, 85)),   // #557555
        ("191", (103, 116, 130)), // #677482
        ("705", (93, 118, 116)),  // #5d7674
        ("688", (109, 98, 114)),  // #6d6272
        ("070", (119, 113, 95)),  // #77715f
        ("008", (125, 79, 80)),   // #7d4f50
        ("807", (133, 119, 92)),  // #85775c
        ("499", (100, 110, 94)),  // #646e5e
        ("498", (124, 120, 88)),  // #7c7858
        ("196", (138, 122, 92)),  // #8a7a5c
        ("752", (74, 100, 125)),  // #4a647d
        ("578", (122, 82, 89)),   // #7a5259
        ("246", (130, 140, 146)), // #828c92
        ("208", (128, 87, 81)),   // #805751
        ("352", (107, 126, 138)), // #6b7e8a
        ("233", (92, 114, 128)),  // #5c7280
        ("428", (122, 84, 88)),   // #7a5458
        ("440", (125, 115, 79)),  // #7d734f
        ("643", (124, 67, 63)),   // #7c433f
        ("804", (142, 128, 76)),  // #8e804c
        ("112", (100, 114, 86)),  // #647256
        ("268", (126, 90, 86)),   // #7e5a56
        ("051", (130, 106, 82)),  // #826a52
        ("031", (82, 111, 115)),  // #526f73
        ("398", (115, 125, 107)), // #737d6b
        ("860", (98, 118, 112)),  // #627670
        ("795", (127, 120, 92)),  // #7f785c
        ("417", (132, 107, 87)),  // #846b57
        ("762", (118, 103, 90)),  // #76675a
        ("792", (144, 125, 103)), // #907d67
        ("364", (93, 110, 90)),   // #5d6e5a
        ("368", (130, 115, 89)),  // #827359
        ("760", (123, 101, 87)),  // #7b6557
        ("682", (82, 108, 83)),   // #526c53
        ("784", (100, 117, 108)), // #64756c
        ("634", (122, 88, 94)),   // #7a585e
        ("414", (110, 123, 122)), // #6e7b7a
        ("512", (132, 104, 88)),  // #846858
        ("887", (123, 99, 80)),   // #7b6350
        ("400", (134, 120, 99)),  // #867863
        ("376", (86, 112, 135)),  // #567087
        ("422", (125, 98, 90)),   // #7d625a
        ("818", (143, 127, 92)),  // #8f7f5c
        ("434", (107, 117, 92)),  // #6b755c
        ("788", (130, 93, 83)),   // #825d53
        ("012", (98, 115, 92)),   // #62735c
        ("504", (133, 90, 78)),   // #855a4e
        ("729", (127, 110, 89)),  // #7f6e59
        ("710", (85, 110, 87)),   // #556e57
        ("566", (79, 108, 83)),   // #4f6c53
        ("231", (110, 114, 80)),  // #6e7250
        ("404", (124, 95, 83)),   // #7c5f53
        ("834", (90, 115, 104)),  // #5a7368
        ("180", (107, 117, 86)),  // #6b7556
        ("024", (126, 90, 80)),   // #7e5a50
        ("508", (105, 114, 90)),  // #69725a
        ("288", (135, 120, 80)),  // #877850
        ("384", (135, 109, 79)),  // #876d4f
        ("686", (101, 117, 89)),  // #657559
        ("450", (125, 101, 88)),  // #7d6558
        ("516", (133, 119, 97)),  // #857761
        ("072", (98, 117, 126)),  // #62757e
        ("716", (119, 108, 82)),  // #776c52
        ("894", (95, 115, 89)),   // #5f7359
        ("706", (91, 114, 125)),  // #5b727d
        ("466", (132, 120, 90)),  // #84785a
        ("562", (137, 115, 88)),  // #897358
        ("148", (121, 111, 91)),  // #796f5b
        ("120", (92, 112, 86)),   // #5c7056
        ("840", (71, 99, 127)),   // #47637f
        ("124", (133, 88, 83)),   // #855853
        ("484", (83, 110, 83)),   // #536e53
        ("076", (74, 107, 75)),   // #4a6b4b
        ("032", (90, 118, 138)),  // #5a768a
        ("152", (125, 86, 82)),   // #7d5652
        ("170", (140, 126, 78)),  // #8c7e4e
        ("604", (134, 106, 85)),  // #866a55
        ("862", (108, 106, 80)),  // #6c6a50
        ("218", (127, 120, 84)),  // #7f7854
        ("068", (108, 115, 86)),  // #6c7356
        ("600", (98, 113, 122)),  // #62717a
        ("858", (104, 126, 138)), // #687e8a
        ("192", (91, 115, 124)),  // #5b737c
        ("304", (124, 135, 141)), // #7c878d
        ("156", (148, 124, 75)),  // #947c4b
        ("356", (140, 107, 82)),  // #8c6b52
        ("392", (149, 123, 119)), // #957b77
        ("410", (84, 111, 133)),  // #546f85
        ("408", (120, 75, 75)),   // #784b4b
        ("158", (92, 116, 133)),  // #5c7485
        ("586", (81, 109, 86)),   // #516d56
        ("050", (88, 116, 98)),   // #587462
        ("004", (123, 108, 90)),  // #7b6c5a
        ("360", (127, 91, 82)),   // #7f5b52
        ("704", (124, 92, 78)),   // #7c5c4e
        ("764", (100, 110, 124)), // #646e7c
        ("458", (120, 113, 84)),  // #787154
        ("608", (119, 109, 91)),  // #776d5b
        ("104", (110, 115, 85)),  // #6e7355
        ("496", (108, 116, 97)),  // #6c7461
        ("036", (130, 101, 86)),  // #826556
        ("554", (93, 115, 105)),  // #5d7369
        ("598", (114, 106, 87)),  // #726a57
    ];
    const MINOR: &[(u8, u8, u8)] = &[
        (90, 111, 94),   // #5a6f5e
        (93, 113, 128),  // #5d7180
        (135, 120, 88),  // #877858
        (125, 93, 91),   // #7d5d5b
        (108, 116, 92),  // #6c745c
        (117, 105, 117), // #756975
        (133, 108, 84),  // #856c54
        (89, 114, 114),  // #597272
        (124, 118, 90),  // #7c765a
        (104, 111, 120), // #686f78
        (132, 98, 88),   // #846258
        (97, 116, 100),  // #617464
        (120, 110, 96),  // #786e60
        (99, 109, 125),  // #636d7d
        (127, 114, 84),  // #7f7254
        (112, 97, 99),   // #706163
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
                GEOGRAPHIC_GLOBE_FILL_ALPHA
            );
            assert_eq!(
                paint_alpha_for_surface(mode, true, GlobePresentation::Political),
                paint_alpha(mode, true)
            );
            assert_eq!(
                paint_alpha_for_surface(mode, true, GlobePresentation::Geographic),
                paint_alpha(mode, true)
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
        assert!((globe[3] - GEOGRAPHIC_GLOBE_FILL_ALPHA).abs() < 1e-6);

        let flat_map = with_presentation_paint_alpha(
            tint,
            MapMode::Energia,
            true,
            GlobePresentation::Geographic,
        )
        .to_srgba()
        .to_f32_array();
        assert_eq!(&flat_map[..3], &tint_channels[..3]);
        assert!((flat_map[3] - paint_alpha(MapMode::Energia, true)).abs() < 1e-6);
    }

    #[test]
    fn nation_color_featured_hoi4() {
        assert_hex("380", [0x55, 0x70, 0x4e]); // Italia #55704e
        assert_hex("840", [0x47, 0x63, 0x7f]); // USA #47637f
        assert_hex("643", [0x7c, 0x43, 0x3f]); // Russia #7c433f
        assert_hex("156", [0x94, 0x7c, 0x4b]); // Cina #947c4b
    }

    #[test]
    fn nation_color_minor_falls_back_to_hoi4_minor_palette() {
        // 214 (Dominican Rep.) has no explicit HOI4 entry; web hashIso -> index 8.
        assert_hex("214", [0x7c, 0x76, 0x5a]); // #7c765a
        const MINOR: [[u8; 3]; 16] = [
            [90, 111, 94],
            [93, 113, 128],
            [135, 120, 88],
            [125, 93, 91],
            [108, 116, 92],
            [117, 105, 117],
            [133, 108, 84],
            [89, 114, 114],
            [124, 118, 90],
            [104, 111, 120],
            [132, 98, 88],
            [97, 116, 100],
            [120, 110, 96],
            [99, 109, 125],
            [127, 114, 84],
            [112, 97, 99],
        ];
        let got = srgb_channels("214");
        assert!(MINOR.iter().any(|expected| {
            (0..3).all(|i| (got[i] - expected[i] as f32 / 255.0).abs() <= 1.0 / 255.0)
        }));
        let smax = got.iter().copied().fold(f32::MIN, f32::max);
        let smin = got.iter().copied().fold(f32::MAX, f32::min);
        assert!(
            smax - smin < 0.20,
            "minor not desaturated: spread {}",
            smax - smin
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
        assert_color(gdp_per_capita_color(9.99), [0x8a, 0x4a, 0x3a]); // <10 #8a4a3a
        assert_color(gdp_per_capita_color(10.0), [0xb0, 0x8d, 0x4f]); // 10-30 #b08d4f
        assert_color(gdp_per_capita_color(29.99), [0xb0, 0x8d, 0x4f]);
        assert_color(gdp_per_capita_color(30.0), [0x4f, 0x7d, 0x8a]); // >=30 #4f7d8a
    }

    #[test]
    fn energy_bands_at_boundaries() {
        assert_color(energy_color(0.96), [0x9c, 0x3d, 0x34]); // <0.97 #9c3d34
        assert_color(energy_color(0.97), [0xc1, 0x9a, 0x3f]); // 0.97-1.0 #c19a3f
        assert_color(energy_color(0.999), [0xc1, 0x9a, 0x3f]);
        assert_color(energy_color(1.0), [0x4f, 0x7d, 0x5a]); // >=1.0 #4f7d5a
    }

    #[test]
    fn debt_bands_at_boundaries() {
        assert_color(debt_color(59.99), [0x4f, 0x7d, 0x8a]); // <60 #4f7d8a
        assert_color(debt_color(60.0), [0xc1, 0x9a, 0x3f]); // 60-100 #c19a3f
        assert_color(debt_color(100.0), [0xc1, 0x9a, 0x3f]);
        assert_color(debt_color(100.01), [0x9c, 0x3d, 0x34]); // >100 #9c3d34
    }

    #[test]
    fn drought_and_bloc_bands() {
        assert_color(drought_color(0.19), [0x4f, 0x7d, 0x5a]);
        assert_color(drought_color(0.2), [0xc1, 0x9a, 0x3f]);
        assert_color(drought_color(0.5), [0xc1, 0x9a, 0x3f]);
        assert_color(drought_color(0.51), [0x9c, 0x3d, 0x34]);
        assert_color(bloc_color(BlocId::Western), [0x3a, 0x6e, 0xa5]);
        assert_color(bloc_color(BlocId::Eastern), [0xa5, 0x3a, 0x3a]);
        assert_color(bloc_color(BlocId::Nonaligned), [0x8a, 0x8f, 0x98]);
        // No bloc yet (opening save before review) falls back to no-data grey.
        let metrics = NationMetrics {
            gdp_per_capita_k: 1.0,
            energy_reserve_ratio: 1.0,
            debt_to_gdp_pct: 10.0,
            drought_severity: 0.0,
            bloc: None,
        };
        assert_color(
            paint_color(MapMode::Blocco, "380", Some(metrics)),
            NO_DATA_COLOR,
        );
        assert_color(
            paint_color(MapMode::Clima, "380", Some(metrics)),
            [0x4f, 0x7d, 0x5a],
        );
    }

    #[test]
    fn legend_stops_match_real_paint_colors() {
        let metrics = |gdp, energy, debt, drought, bloc| NationMetrics {
            gdp_per_capita_k: gdp,
            energy_reserve_ratio: energy,
            debt_to_gdp_pct: debt,
            drought_severity: drought,
            bloc,
        };
        let assert_stops = |mode: MapMode, samples: &[NationMetrics]| {
            let model = mode.legend_model();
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
        let bloc_legend = MapMode::Blocco.legend_model();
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
        };
        assert_color(
            paint_color(MapMode::Energia, "380", Some(bad)),
            NO_DATA_COLOR,
        );
        // Politica ignora le metriche (anche assenti) e usa il colore HOI4.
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
        };
        assert_eq!(
            color_channels(paint_color_with_context(
                MapMode::PilProCapite,
                "804",
                Some(metrics),
                "643",
                "380",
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
