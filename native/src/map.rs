use std::collections::BTreeSet;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use geo::{Coord, TriangulateEarcut};

use crate::{
    countries::{load_countries, nation_color, CountryShape, MapSurface, Nation, NationPaint},
    picking::Ocean,
};

pub struct MapPlugin;

/// HOI4 `oceanDeep` #182430.
const SEA_RGB: [u8; 3] = [24, 36, 48];

/// Flat border ribbon: half-width in degrees (full 0.44°), at z just above
/// the flat nations (z=0; sea -0.02, graticule -0.01, so +0.005 matches the
/// existing layer step).
const FLAT_BORDER_HALF_WIDTH: f32 = 0.22;
const FLAT_BORDER_Z: f32 = 0.005;

fn sea_color() -> Color {
    Color::srgb(
        SEA_RGB[0] as f32 / 255.0,
        SEA_RGB[1] as f32 / 255.0,
        SEA_RGB[2] as f32 / 255.0,
    )
}

/// Web graticule `rgba(170,190,206,0.08)`.
fn graticule_color() -> Color {
    Color::srgba(170.0 / 255.0, 190.0 / 255.0, 206.0 / 255.0, 0.08)
}

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_map);
    }
}

fn spawn_map(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new("MapSea"),
        Ocean,
        MapSurface,
        Mesh3d(meshes.add(sea_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: sea_color(),
            perceptual_roughness: 0.9,
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, -0.02),
        Visibility::Hidden,
    ));

    commands.spawn((
        Name::new("MapGraticule"),
        MapSurface,
        Mesh3d(meshes.add(graticule_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: graticule_color(),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.9,
            unlit: true,
            ..default()
        })),
        Visibility::Hidden,
    ));

    let countries = load_countries().unwrap_or_else(|err| {
        error!("Failed to load map countries: {err}");
        Vec::new()
    });
    // Same shapes as the flat polygons below; borders computed before the
    // Vec is consumed by the per-nation loop.
    let border_segments = flat_border_segments(&countries);
    for country in countries {
        let Some(mesh) = flat_mesh(&country.polygons) else {
            continue;
        };
        let base = nation_color(&country.iso_num);
        commands.spawn((
            Name::new(format!("Map {}", country.name)),
            Nation {
                iso_num: country.iso_num,
                name: country.name,
            },
            NationPaint { base },
            MapSurface,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: base,
                perceptual_roughness: 0.8,
                unlit: true,
                ..default()
            })),
            Visibility::Hidden,
        ));
    }

    if !border_segments.is_empty() {
        commands.spawn((
            Name::new("Map CountryBorders"),
            // No Nation/NationPaint: recolor_nations_by_mode must not touch
            // this own-material entity.
            MapSurface,
            Pickable::IGNORE,
            Mesh3d(meshes.add(flat_borders_mesh(&border_segments))),
            MeshMaterial3d(materials.add(StandardMaterial {
                // #13171d at 0.78 alpha, same as the globe borders.
                base_color: Color::srgba(19.0 / 255.0, 23.0 / 255.0, 29.0 / 255.0, 0.78),
                metallic: 0.0,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Visibility::Hidden,
        ));
    }
}

fn sea_mesh() -> Mesh {
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-180.0, -90.0, 0.0],
            [180.0, -90.0, 0.0],
            [180.0, 90.0, 0.0],
            [-180.0, 90.0, 0.0],
        ],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
    .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// Flat graticule at z=-0.01 (above sea at -0.02, below nations at 0):
/// verticals every 15° of longitude (-180..=180), horizontals every 15°
/// of latitude (-75..=75).
fn graticule_segments() -> Vec<[[f32; 3]; 2]> {
    const Z: f32 = -0.01;
    let mut segments = Vec::new();
    for i in 0..=24 {
        let lon = -180.0 + 15.0 * i as f32;
        segments.push([[lon, -75.0, Z], [lon, 75.0, Z]]);
    }
    for i in 0..=10 {
        let lat = -75.0 + 15.0 * i as f32;
        segments.push([[-180.0, lat, Z], [180.0, lat, Z]]);
    }
    segments
}

fn graticule_mesh() -> Mesh {
    // Single LineList mesh: a LineStrip would join line ends with spurious diagonals.
    let segments = graticule_segments();
    let mut positions = Vec::with_capacity(segments.len() * 2);
    for segment in &segments {
        positions.extend(segment.iter().copied());
    }
    let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::LineList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

fn wrap_lon(lon: f32) -> f32 {
    (lon + 180.0).rem_euclid(360.0) - 180.0
}

fn flat_mesh(polygons: &[geo::Polygon<f64>]) -> Option<Mesh> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for polygon in polygons {
        let triangulation = polygon.earcut_triangulation();
        let base = positions.len() as u32;
        for vertex in &triangulation.vertices {
            positions.push([wrap_lon(vertex[0] as f32), vertex[1] as f32, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
        }
        for tri in triangulation.triangle_indices.as_chunks::<3>().0 {
            let a = positions[(base + tri[0] as u32) as usize][0];
            let b = positions[(base + tri[1] as u32) as usize][0];
            let c = positions[(base + tri[2] as u32) as usize][0];
            // shortcut: drop triangles that jump the dateline instead of splitting the ring
            if (a - b).abs() > 180.0 || (b - c).abs() > 180.0 || (c - a).abs() > 180.0 {
                continue;
            }
            indices.extend([
                base + tri[0] as u32,
                base + tri[1] as u32,
                base + tri[2] as u32,
            ]);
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

/// Pure: exterior-ring segments in flat (lon/lat, wrapped) coordinates,
/// undirected duplicates emitted once. Segments jumping the antimeridian
/// after wrapping are dropped, like `flat_mesh` drops those triangles.
fn flat_border_segments(countries: &[CountryShape]) -> Vec<(Vec2, Vec2)> {
    fn key(a: Vec2, b: Vec2) -> ((i64, i64), (i64, i64)) {
        let quantize = |p: Vec2| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64);
        let (a, b) = (quantize(a), quantize(b));
        if a <= b {
            (a, b)
        } else {
            (b, a)
        }
    }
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
                if a == b {
                    continue;
                }
                let a = Vec2::new(wrap_lon(a.x as f32), a.y as f32);
                let b = Vec2::new(wrap_lon(b.x as f32), b.y as f32);
                if a == b || (a.x - b.x).abs() > 180.0 || !seen.insert(key(a, b)) {
                    continue;
                }
                segments.push((a, b));
            }
        }
    }
    segments
}

/// Pure: triangulated ribbon in the XY plane. Per segment: 2D perpendicular
/// offset ±`FLAT_BORDER_HALF_WIDTH`, endpoints extended by the same amount
/// along the direction (extended square caps close joins), fixed
/// `FLAT_BORDER_Z`. Degenerate segments are skipped. Winding faces +Z.
fn flat_borders_mesh(segments: &[(Vec2, Vec2)]) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(segments.len() * 4);
    let mut indices: Vec<u32> = Vec::with_capacity(segments.len() * 6);
    for (a, b) in segments {
        let dir = (*b - *a).normalize_or_zero();
        if dir == Vec2::ZERO {
            continue;
        }
        let perp = Vec2::new(-dir.y, dir.x);
        let a_ext = *a - dir * FLAT_BORDER_HALF_WIDTH;
        let b_ext = *b + dir * FLAT_BORDER_HALF_WIDTH;
        let quad = [
            a_ext - perp * FLAT_BORDER_HALF_WIDTH,
            a_ext + perp * FLAT_BORDER_HALF_WIDTH,
            b_ext + perp * FLAT_BORDER_HALF_WIDTH,
            b_ext - perp * FLAT_BORDER_HALF_WIDTH,
        ];
        let base = positions.len() as u32;
        for point in quad {
            positions.push([point.x, point.y, FLAT_BORDER_Z]);
        }
        indices.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
    }
    let normals = vec![[0.0, 0.0, 1.0]; positions.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn italy_has_a_flat_mesh() {
        let countries = load_countries().expect("world geojson");
        let italy = countries
            .iter()
            .find(|country| country.iso_num == "380")
            .expect("Italy");
        let mesh = flat_mesh(&italy.polygons).expect("Italy map mesh");
        assert!(mesh.count_vertices() > 3);
    }

    #[test]
    fn russia_map_mesh_stays_on_the_world() {
        let countries = load_countries().expect("world geojson");
        let russia = countries
            .iter()
            .find(|country| country.iso_num == "643")
            .expect("Russia");
        let mesh = flat_mesh(&russia.polygons).expect("Russia map mesh");
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions")
            .as_float3()
            .expect("float3");
        assert!(positions
            .iter()
            .all(|point| (-180.0..=180.0).contains(&point[0])));
    }

    #[test]
    fn sea_color_is_ocean_deep_182430() {
        assert_eq!(SEA_RGB, [0x18, 0x24, 0x30]);
        let c = sea_color().to_srgba();
        assert_eq!(
            [
                (c.red * 255.0).round() as u8,
                (c.green * 255.0).round() as u8,
                (c.blue * 255.0).round() as u8,
            ],
            SEA_RGB
        );
    }

    #[test]
    fn flat_borders_dedup_shared_edge_and_ribbon_counts() {
        use geo::{LineString, Polygon};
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
        let segments = flat_border_segments(&countries);
        // 4 + 4 edges minus the shared lon=10 edge.
        assert_eq!(segments.len(), 7);
        let mesh = flat_borders_mesh(&segments);
        assert_eq!(mesh.count_vertices(), 28);
        let indices = match mesh.indices().expect("indices") {
            Indices::U32(indices) => indices,
            Indices::U16(_) => panic!("expected U32 indices"),
        };
        assert_eq!(indices.len(), 42);
        let positions = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .expect("positions")
            .as_float3()
            .expect("float3");
        // Nations sit at z=0: borders just above, all finite, on the world.
        assert!(positions
            .iter()
            .all(|p| p.iter().all(|c| c.is_finite()) && p[2] == FLAT_BORDER_Z));
        assert!(positions
            .iter()
            .all(|p| (-180.0..=180.0).contains(&p[0]) && (-90.0..=90.0).contains(&p[1])));
    }

    #[test]
    fn graticule_segment_count() {
        let segments = graticule_segments();
        // 25 verticals (lon -180..=180 step 15) + 11 horizontals (lat -75..=75 step 15).
        assert_eq!(segments.len(), 36);
        assert_eq!(
            segments.iter().filter(|seg| seg[0][0] == seg[1][0]).count(),
            25
        );
        assert_eq!(
            segments.iter().filter(|seg| seg[0][1] == seg[1][1]).count(),
            11
        );
        assert!(segments
            .iter()
            .all(|seg| seg.iter().all(|point| point[2] == -0.01)));
        assert_eq!(graticule_mesh().count_vertices(), 72);
    }
}
