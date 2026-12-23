use std::collections::BTreeMap;
use std::path::PathBuf;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use geo::{Coord, LineString, Polygon, TriangulateEarcut};
use geojson::{GeoJson, Geometry, GeometryValue};

use crate::globe::GLOBE_RADIUS;

const COUNTRY_RADIUS: f32 = GLOBE_RADIUS + 0.009;

pub struct CountriesPlugin;

impl Plugin for CountriesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_countries);
    }
}

#[derive(Component)]
pub struct Nation {
    pub iso_num: String,
    pub name: String,
}

#[derive(Component)]
pub struct NationPaint {
    pub base: Color,
}

fn spawn_countries(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let countries = load_countries().unwrap_or_else(|err| {
        error!("Failed to load world countries: {err}");
        Vec::new()
    });

    for country in countries {
        let Some(mesh) = country_mesh(&country.polygons) else {
            warn!(
                "Skipping {} ({}): no triangulated mesh",
                country.name, country.iso_num
            );
            continue;
        };
        let base = nation_color(&country.iso_num);
        commands.spawn((
            Name::new(country.name.clone()),
            Nation {
                iso_num: country.iso_num.clone(),
                name: country.name,
            },
            NationPaint { base },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: base,
                perceptual_roughness: 0.7,
                metallic: 0.0,
                ..default()
            })),
        ));
    }
}

struct CountryShape {
    iso_num: String,
    name: String,
    polygons: Vec<Polygon<f64>>,
}

fn load_countries() -> Result<Vec<CountryShape>, String> {
    // shortcut: load from the crate assets folder, package a copied asset path when shipping a binary
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/world_countries.geojson");
    let text =
        std::fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let geojson: GeoJson = text
        .parse()
        .map_err(|err| format!("geojson parse: {err}"))?;
    let GeoJson::FeatureCollection(collection) = geojson else {
        return Err("expected a FeatureCollection".into());
    };

    // Same 110m rules as loadWorldGeography: skip features without an ISO id and Antarctica.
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

fn country_mesh(polygons: &[Polygon<f64>]) -> Option<Mesh> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for polygon in polygons {
        let triangulation = polygon.earcut_triangulation();
        let base = positions.len() as u32;
        for vertex in &triangulation.vertices {
            let point = lat_lon_to_vec3(vertex[1] as f32, vertex[0] as f32, COUNTRY_RADIUS);
            positions.push(point.to_array());
            normals.push(point.normalize_or_zero().to_array());
        }
        for tri in triangulation.triangle_indices.as_chunks::<3>().0 {
            let i0 = base + tri[0] as u32;
            let mut i1 = base + tri[1] as u32;
            let mut i2 = base + tri[2] as u32;
            if !faces_outward(
                positions[i0 as usize],
                positions[i1 as usize],
                positions[i2 as usize],
            ) {
                std::mem::swap(&mut i1, &mut i2);
            }
            indices.extend([i0, i1, i2]);
        }
    }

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
        .with_inserted_indices(Indices::U32(indices)),
    )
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

fn nation_color(iso_num: &str) -> Color {
    let mut hash = 2166136261u32;
    for byte in iso_num.as_bytes() {
        hash ^= u32::from(*byte);
        hash = hash.wrapping_mul(16777619);
    }
    let hue = (hash % 360) as f32;
    Color::hsl(hue, 0.35, 0.48)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn north_pole_is_positive_y() {
        let point = lat_lon_to_vec3(90.0, 0.0, 2.0);
        assert!((point.y - 2.0).abs() < 1e-5);
        assert!(point.x.abs() < 1e-5);
        assert!(point.z.abs() < 1e-5);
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
        for country in &countries {
            assert!(
                crate::economy::economy_for(&country.iso_num).is_some(),
                "{} has no economy",
                country.iso_num
            );
        }
    }
}
