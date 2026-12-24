use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use geo::TriangulateEarcut;

use crate::{
    countries::{load_countries, nation_color, MapSurface, Nation, NationPaint},
    picking::Ocean,
};

pub struct MapPlugin;

/// HOI4 `oceanDeep` #182430.
const SEA_RGB: [u8; 3] = [24, 36, 48];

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
    fn graticule_segment_count() {
        let segments = graticule_segments();
        // 25 verticals (lon -180..=180 step 15) + 11 horizontals (lat -75..=75 step 15).
        assert_eq!(segments.len(), 36);
        assert_eq!(
            segments
                .iter()
                .filter(|seg| seg[0][0] == seg[1][0])
                .count(),
            25
        );
        assert_eq!(
            segments
                .iter()
                .filter(|seg| seg[0][1] == seg[1][1])
                .count(),
            11
        );
        assert!(segments
            .iter()
            .all(|seg| seg.iter().all(|point| point[2] == -0.01)));
        assert_eq!(graticule_mesh().count_vertices(), 72);
    }
}
