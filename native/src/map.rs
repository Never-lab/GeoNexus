use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use geo::{Coord, TriangulateEarcut};
use serde::Deserialize;

use crate::{
    countries::{load_countries, nation_color, CountryShape, MapSurface, Nation, NationPaint},
    picking::Ocean,
};

pub struct MapPlugin;

/// Flat international land border ribbon: bold, crisp Victoria 3 / HOI4
/// dark obsidian frontier (full 0.112°), draped smoothly over the 3D terrain.
const FLAT_BORDER_HALF_WIDTH: f32 = 0.056;
const FLAT_BORDER_Z: f32 = 0.005;
/// Crisp maritime coastline rim sitting cleanly on top of the 3D coastal cliffs.
const COAST_BORDER_HALF_WIDTH: f32 = 0.028;
const COAST_BORDER_Z: f32 = 0.0044;
/// Regional (admin-1 province) border ribbon: refined draped hairlines below
/// the international border layer.
const REGION_BORDER_HALF_WIDTH: f32 = 0.016;
const REGION_BORDER_Z: f32 = 0.0025;

/// Miller cylindrical projection, parity with the web HOI4 map
/// (`millerRawY` in WorldMapHOI4.tsx, lat clamped to ±84°): x = lon in
/// [-180, 180], y = miller(lat) scaled to degree-equivalents (the raw
/// formula is already in radian-equivalents, derivative 1 at the equator).
pub(crate) fn flat_project(lon: f64, lat: f64) -> Vec2 {
    Vec2::new(lon as f32, miller_y(lat) as f32)
}

fn miller_y(lat: f64) -> f64 {
    let clamped = lat.clamp(-84.0, 84.0);
    1.25 * (std::f64::consts::FRAC_PI_4 + 0.4 * clamped.to_radians())
        .tan()
        .ln()
        * 180.0
        / std::f64::consts::PI
}

/// Projected y-range of the flat world (sea rectangle): miller(±84°)
/// ≈ ±114.68 degree-equivalents.
pub(crate) fn flat_y_range() -> (f32, f32) {
    (miller_y(-84.0) as f32, miller_y(84.0) as f32)
}

/// Label anchors for admin-1 regions (name, lat, lon, area deg²), drawn by
/// the UI when zoomed into the flat map. Loaded from the same HOI4 asset
/// the web map uses (`src/data/admin1.json`, copied to `native/assets/`).
#[derive(Resource, Default)]
#[allow(dead_code)]
pub(crate) struct ProvinceLabels {
    pub anchors: Vec<(String, f32, f32, f64)>,
}

/// Web graticule `rgba(170,190,206,0.08)`.
fn graticule_color() -> Color {
    Color::srgba(170.0 / 255.0, 190.0 / 255.0, 206.0 / 255.0, 0.08)
}

/// Shared 2K PBR land textures, baked 3D heightfield, and country polygons
/// kept from `spawn_map` so dynamic 3D war-conquest overlays match the exact
/// country terrain relief, normal maps, Horizon AO, and snow/border layering.
#[derive(Resource)]
pub(crate) struct MapTerrainPbrAssets {
    pub land_relief_tex: Handle<Image>,
    pub land_normal_tex: Handle<Image>,
    pub land_orm_tex: Handle<Image>,
    pub inland: Arc<crate::terrain::InlandMask>,
    pub country_polygons: BTreeMap<String, Vec<geo::Polygon<f64>>>,
}

/// Paired base mesh/material for the 2D flat map: clean political ocean +
/// subtle base by default (no brown mountains), and optional 5400x2700 NASA
/// Blue Marble satellite toggled via `GlobePresentation::Geographic`.
#[derive(Resource)]
struct MapPresentationAssets {
    political_mesh: Handle<Mesh>,
    political_material: Handle<crate::water::OceanWaterMaterial>,
    satellite_mesh: Handle<Mesh>,
    satellite_material: Handle<crate::water::OceanWaterMaterial>,
}

/// Markers for the dynamic 2.5D international border ribbons (rebuilt cleanly
/// when a nation is annexed so conqueror + annexed territory fuse seamlessly!).
#[derive(Component)]
pub(crate) struct MapCountryBordersMain;

#[derive(Component)]
pub(crate) struct MapCountryBordersHighlight;

/// Shared international frontier edge carrying the two owning ISO-numeric codes.
#[derive(Clone, Debug)]
pub(crate) struct OwnedFlatBorder {
    pub a: Vec2,
    pub b: Vec2,
    pub iso_a: String,
    pub iso_b: String,
}

/// Pre-subdivided draped border sub-segment with baked 3D terrain heights so
/// internal borders between a conqueror and annexed territories can be rebuilt
/// in < 2 ms at runtime without recomputing terrain elevation.
#[derive(Clone, Debug)]
pub(crate) struct DrapedBorderPiece {
    pub iso_a: String,
    pub iso_b: String,
    pub p0: Vec2,
    pub p1: Vec2,
    pub z0: f32,
    pub z1: f32,
    pub cap_start: bool,
    pub cap_end: bool,
}

/// Stores international border ownership & pre-draped 3D pieces for:
/// 1. Real geographic war frontline placement between neighboring belligerents
/// 2. Instant removal of internal international borders upon full annexation!
#[derive(Resource, Default)]
pub(crate) struct MapLandBorders {
    pub raw: Vec<OwnedFlatBorder>,
    pub draped: Vec<DrapedBorderPiece>,
}

impl MapLandBorders {
    /// Returns geographic `(lat, lon)` midpoints of every shared international
    /// land border segment between two nations (empty if they do not share a
    /// land frontier).
    pub(crate) fn shared_border_points(&self, iso1: &str, iso2: &str) -> Vec<(f32, f32)> {
        let mut pts = Vec::new();
        for edge in &self.raw {
            let matches = (edge.iso_a == iso1 && edge.iso_b == iso2)
                || (edge.iso_a == iso2 && edge.iso_b == iso1);
            if matches {
                let mid = (edge.a + edge.b) * 0.5;
                let lat = inverse_miller_y(f64::from(mid.y)) as f32;
                pts.push((lat, mid.x));
            }
        }
        pts
    }

    /// Rebuilds a draped international border ribbon excluding any frontier
    /// whose two sides belong to the same sovereign owner (e.g. Italy + annexed Austria).
    pub(crate) fn build_draped_mesh(
        &self,
        base_z: f32,
        half_width: f32,
        annexed_owners: &BTreeMap<String, String>,
    ) -> Mesh {
        let mut positions: Vec<[f32; 3]> = Vec::with_capacity(self.draped.len() * 4);
        let mut indices: Vec<u32> = Vec::with_capacity(self.draped.len() * 6);
        let cap = half_width * 0.35;
        for piece in &self.draped {
            let owner_a = annexed_owners
                .get(&piece.iso_a)
                .map(String::as_str)
                .unwrap_or(piece.iso_a.as_str());
            let owner_b = annexed_owners
                .get(&piece.iso_b)
                .map(String::as_str)
                .unwrap_or(piece.iso_b.as_str());
            if owner_a == owner_b {
                continue;
            }
            let dir = (piece.p1 - piece.p0).normalize_or_zero();
            if dir == Vec2::ZERO {
                continue;
            }
            let perp = Vec2::new(-dir.y, dir.x);
            let a_ext = if piece.cap_start {
                piece.p0 - dir * cap
            } else {
                piece.p0
            };
            let b_ext = if piece.cap_end {
                piece.p1 + dir * cap
            } else {
                piece.p1
            };
            let z0 = base_z + piece.z0 + 0.032;
            let z1 = base_z + piece.z1 + 0.032;
            let base = positions.len() as u32;
            let q0 = a_ext - perp * half_width;
            let q1 = a_ext + perp * half_width;
            let q2 = b_ext + perp * half_width;
            let q3 = b_ext - perp * half_width;
            positions.push([q0.x, q0.y, z0]);
            positions.push([q1.x, q1.y, z0]);
            positions.push([q2.x, q2.y, z1]);
            positions.push([q3.x, q3.y, z1]);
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
}

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MapLandBorders>()
            .add_systems(Startup, spawn_map)
            .add_systems(Update, (sync_map_presentation, sync_annexed_map_borders));
    }
}

/// Rebuilds the 2.5D international border ribbons whenever any nation's
/// annexation status changes so a conqueror and its annexed territory merge
/// into one continuous borderless nation!
#[allow(clippy::type_complexity)]
fn sync_annexed_map_borders(
    borders: Res<MapLandBorders>,
    changed: Query<(), Changed<crate::economy::NationEconomy>>,
    economies: Query<(&Nation, &crate::economy::NationEconomy)>,
    mut main_q: Query<
        &mut Mesh3d,
        (
            With<MapCountryBordersMain>,
            Without<MapCountryBordersHighlight>,
        ),
    >,
    mut hi_q: Query<
        &mut Mesh3d,
        (
            With<MapCountryBordersHighlight>,
            Without<MapCountryBordersMain>,
        ),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last_sig: Local<Option<String>>,
) {
    if borders.draped.is_empty() || (last_sig.is_some() && changed.is_empty()) {
        return;
    }
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    for (n, eco) in &economies {
        if eco.annexed && !eco.controller_iso.is_empty() && eco.controller_iso != n.iso_num {
            owners.insert(n.iso_num.clone(), eco.controller_iso.clone());
        }
    }
    let sig: String = owners
        .iter()
        .map(|(k, v)| format!("{k}>{v}"))
        .collect::<Vec<_>>()
        .join(",");
    if last_sig.as_deref() == Some(sig.as_str()) {
        return;
    }
    *last_sig = Some(sig);

    let main_mesh =
        meshes.add(borders.build_draped_mesh(FLAT_BORDER_Z, FLAT_BORDER_HALF_WIDTH, &owners));
    let hi_mesh = meshes.add(borders.build_draped_mesh(
        FLAT_BORDER_Z + 0.002,
        FLAT_BORDER_HALF_WIDTH * 0.27,
        &owners,
    ));
    for mut m in &mut main_q {
        m.0 = main_mesh.clone();
    }
    for mut m in &mut hi_q {
        m.0 = hi_mesh.clone();
    }
}

#[allow(clippy::type_complexity)]
fn sync_map_presentation(
    presentation: Res<crate::game::GlobePresentation>,
    assets: Option<Res<MapPresentationAssets>>,
    mut map_sea: Query<
        (
            &mut Mesh3d,
            &mut MeshMaterial3d<crate::water::OceanWaterMaterial>,
            &mut Transform,
        ),
        (With<Ocean>, With<MapSurface>),
    >,
) {
    if !presentation.is_changed() {
        return;
    }
    let Some(assets) = assets else {
        return;
    };
    let (mesh, mat) = match *presentation {
        crate::game::GlobePresentation::Political => {
            (&assets.political_mesh, &assets.political_material)
        }
        crate::game::GlobePresentation::Geographic => {
            (&assets.satellite_mesh, &assets.satellite_material)
        }
    };
    let sea_z = crate::terrain::map_sea_z(*presentation);
    for (mut m, mut mat_h, mut tf) in &mut map_sea {
        m.0 = mesh.clone();
        mat_h.0 = mat.clone();
        tf.translation.z = sea_z;
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_map(
    mut commands: Commands,
    water_shared: Res<crate::water::WaterSharedTextures>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut water_materials: ResMut<Assets<crate::water::OceanWaterMaterial>>,
    mut images: ResMut<Assets<Image>>,
    asset_server: Res<AssetServer>,
) {
    // Countries load first so the clean political terrain/ocean base aligns to land.
    let countries = load_countries().unwrap_or_else(|err| {
        error!("Failed to load map countries: {err}");
        Vec::new()
    });
    let political_mesh = meshes.add(full_flat_quad_mesh());
    let terrain_tex = images.add(generate_terrain_image(&countries));
    let political_material = water_materials.add(crate::water::make_ocean_material(
        terrain_tex,
        water_shared.flat_coast_mask.clone(),
        water_shared.wave_normal.clone(),
        false,
        false,
    ));

    // Optional satellite Earth base: 5400x2700 NASA Blue Marble projected on
    // the Miller grid mesh with animated ocean waves + reflections over water.
    let satellite_tex: Handle<Image> = asset_server
        .load_builder()
        .with_settings::<bevy::image::ImageLoaderSettings>(|settings| {
            settings.sampler =
                bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
                    address_mode_u: bevy::image::ImageAddressMode::Repeat,
                    mag_filter: bevy::image::ImageFilterMode::Linear,
                    min_filter: bevy::image::ImageFilterMode::Linear,
                    mipmap_filter: bevy::image::ImageFilterMode::Linear,
                    anisotropy_clamp: 8,
                    ..default()
                });
        })
        .load(crate::globe::BLUE_MARBLE_URI);
    let satellite_mesh = meshes.add(sea_mesh());
    let satellite_material = water_materials.add(crate::water::make_ocean_material(
        satellite_tex,
        water_shared.globe_coast_mask.clone(),
        water_shared.wave_normal.clone(),
        false,
        true,
    ));

    commands.insert_resource(MapPresentationAssets {
        political_mesh: political_mesh.clone(),
        political_material: political_material.clone(),
        satellite_mesh,
        satellite_material,
    });

    commands.spawn((
        Name::new("MapSea"),
        Ocean,
        MapSurface,
        Mesh3d(political_mesh),
        MeshMaterial3d(political_material),
        Transform::from_xyz(0.0, 0.0, crate::terrain::MAP_SEA_Z_POLITICAL),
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
        Transform::from_xyz(0.0, 0.0, crate::terrain::MAP_SEA_Z_POLITICAL + 0.015),
        Visibility::Hidden,
    ));

    // Generate paired 2K PBR land textures (sRGB albedo + Non-Color OpenGL
    // micro-rock normal + Non-Color packed ORM with 8-direction Horizon AO in R)
    // and smooth inland distance mask so EVERY country's own 3D mesh displaces
    // seamlessly into sculpted alpine mountain ranges!
    let (land_relief_img, land_normal_img, land_orm_img, _land_mask, inland) =
        crate::terrain::generate_flat_land_pbr_textures(
            &countries,
            TERRAIN_TW as usize,
            TERRAIN_TH as usize,
        );
    let inland = Arc::new(inland);
    crate::terrain::register_baked_terrain(inland.clone());
    let land_relief_tex = images.add(land_relief_img);
    let land_normal_tex = images.add(land_normal_img);
    let land_orm_tex = images.add(land_orm_img);

    // Same shapes as the flat polygons below; classify shared international
    // frontiers (with owner ISO pairs) separately from mathematically oriented
    // coastlines (exact polygon-winding outward normals) before consuming `countries`.
    let (owned_land_borders, oriented_coastlines) = flat_border_segments_owned(&countries);
    let coastlines: Vec<(Vec2, Vec2)> = oriented_coastlines.iter().map(|c| (c.a, c.b)).collect();
    let mut country_polygons: BTreeMap<String, Vec<geo::Polygon<f64>>> = BTreeMap::new();
    for country in countries {
        let Some(mesh) = flat_mesh_with_relief(&country.polygons, Some(inland.as_ref())) else {
            continue;
        };
        country_polygons.insert(country.iso_num.clone(), country.polygons);
        // Raised opaque PBR political state with continuous 3D terrain relief,
        // 2K OpenGL Non-Color normal map, and 2K glTF ORM (R=Horizon AO, G=Roughness, B=Metallic)!
        let base = crate::countries::with_paint_alpha(
            nation_color(&country.iso_num),
            crate::game::MapMode::Politica,
            true,
        );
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
                base_color_texture: Some(land_relief_tex.clone()),
                normal_map_texture: Some(land_normal_tex.clone()),
                flip_normal_map_y: true,
                occlusion_texture: Some(land_orm_tex.clone()),
                metallic_roughness_texture: Some(land_orm_tex.clone()),
                alpha_mode: AlphaMode::Opaque,
                perceptual_roughness: 1.0,
                metallic: 1.0,
                ..default()
            })),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(MapTerrainPbrAssets {
        land_relief_tex: land_relief_tex.clone(),
        land_normal_tex: land_normal_tex.clone(),
        land_orm_tex: land_orm_tex.clone(),
        inland: inland.clone(),
        country_polygons,
    });

    // Sculpted 3D rocky coastal cliff skirt using exact polygon-winding outward
    // normals so narrow peninsulas and islands match the exact shape of every state!
    if !oriented_coastlines.is_empty() {
        let cliffs_mesh = meshes.add(crate::terrain::build_coastal_cliffs_mesh(
            &oriented_coastlines,
        ));
        commands.spawn((
            Name::new("Map CoastalCliffs"),
            MapSurface,
            crate::terrain::PoliticalReliefSurface,
            Pickable::IGNORE,
            Mesh3d(cliffs_mesh),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.72,
                metallic: 0.05,
                clearcoat: 0.24,
                clearcoat_perceptual_roughness: 0.28,
                ..default()
            })),
            Visibility::Hidden,
        ));
    }

    // Pure crisp glacier-white alpine snowcaps hugging ONLY the highest peaks
    // of the sculpted 3D country terrain (zero brown/grey smudge on slopes!).
    let snow_veil_mesh = meshes.add(crate::terrain::build_conforming_alpine_veil_mesh(
        inland.as_ref(),
    ));
    commands.spawn((
        Name::new("Map AlpineSnowVeil"),
        MapSurface,
        crate::terrain::PoliticalReliefSurface,
        Pickable::IGNORE,
        Mesh3d(snow_veil_mesh),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::WHITE,
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.42,
            metallic: 0.02,
            clearcoat: 0.42,
            clearcoat_perceptual_roughness: 0.20,
            ..default()
        })),
        Visibility::Hidden,
    ));

    // Admin-1 regions of the existing HOI4 web map (admin1.json): refined
    // regional borders draped over the 3D terrain + label anchors for the UI.
    let provinces = load_provinces().unwrap_or_else(|err| {
        error!("Failed to load map provinces: {err}");
        Vec::new()
    });
    commands.insert_resource(ProvinceLabels {
        anchors: provinces.iter().map(province_anchor).collect(),
    });
    commands.insert_resource(crate::cities::WorldCities::build(&provinces));
    let region_segments = province_border_segments(&provinces);
    // Spatial hit-test index (web `provinceLoader.ts` parity): own rings
    // are moved into the index; borders/anchors above only borrow them.
    commands.insert_resource(ProvinceIndex::new(provinces));
    if !region_segments.is_empty() {
        commands.spawn((
            Name::new("Map RegionBorders"),
            MapSurface,
            Pickable::IGNORE,
            Mesh3d(meshes.add(flat_borders_mesh_draped(
                &region_segments,
                REGION_BORDER_Z,
                REGION_BORDER_HALF_WIDTH,
                inland.as_ref(),
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                // Refined dark slate regional boundaries draped over 3D relief.
                base_color: Color::srgba(22.0 / 255.0, 26.0 / 255.0, 32.0 / 255.0, 0.30),
                metallic: 0.0,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Visibility::Hidden,
        ));
    }

    if !coastlines.is_empty() {
        commands.spawn((
            Name::new("Map Coastlines"),
            MapSurface,
            Pickable::IGNORE,
            Mesh3d(meshes.add(flat_borders_mesh_draped(
                &coastlines,
                COAST_BORDER_Z,
                COAST_BORDER_HALF_WIDTH,
                inland.as_ref(),
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                // Crisp maritime obsidian shoreline rim on top of the 3D coastal cliffs.
                base_color: Color::srgba(14.0 / 255.0, 28.0 / 255.0, 42.0 / 255.0, 0.74),
                metallic: 0.0,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Visibility::Hidden,
        ));
    }

    let draped_pieces = build_draped_border_pieces(&owned_land_borders, inland.as_ref());
    let land_borders_res = MapLandBorders {
        raw: owned_land_borders,
        draped: draped_pieces,
    };
    let empty_owners: BTreeMap<String, String> = BTreeMap::new();
    if !land_borders_res.draped.is_empty() {
        commands.spawn((
            Name::new("Map CountryBorders"),
            // No Nation/NationPaint: recolor_nations_by_mode must not touch
            // this own-material entity.
            MapSurface,
            MapCountryBordersMain,
            Pickable::IGNORE,
            Mesh3d(meshes.add(land_borders_res.build_draped_mesh(
                FLAT_BORDER_Z,
                FLAT_BORDER_HALF_WIDTH,
                &empty_owners,
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                // Crisp, unmistakable dark obsidian international frontiers.
                base_color: Color::srgba(14.0 / 255.0, 17.0 / 255.0, 22.0 / 255.0, 0.94),
                metallic: 0.0,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Visibility::Hidden,
        ));
        // Crisp warm parchment etched inner line inside international frontiers
        // (Victoria 3 / Hearts of Iron IV cartographic double-border finish).
        commands.spawn((
            Name::new("Map CountryBordersHighlight"),
            MapSurface,
            MapCountryBordersHighlight,
            Pickable::IGNORE,
            Mesh3d(meshes.add(land_borders_res.build_draped_mesh(
                FLAT_BORDER_Z + 0.002,
                FLAT_BORDER_HALF_WIDTH * 0.27,
                &empty_owners,
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(242.0 / 255.0, 232.0 / 255.0, 208.0 / 255.0, 0.28),
                metallic: 0.0,
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Visibility::Hidden,
        ));
    }
    commands.insert_resource(land_borders_res);
}

/// Subdivided Miller-projected grid mesh whose UVs map every `(lon, lat)`
/// directly into the equirectangular 5400x2700 NASA Blue Marble satellite PNG.
fn sea_mesh() -> Mesh {
    const COLS: usize = 144;
    const ROWS: usize = 96;
    let mut positions = Vec::with_capacity((COLS + 1) * (ROWS + 1));
    let mut normals = Vec::with_capacity((COLS + 1) * (ROWS + 1));
    let mut uvs = Vec::with_capacity((COLS + 1) * (ROWS + 1));
    for r in 0..=ROWS {
        let t_lat = r as f64 / ROWS as f64;
        // lat goes from -84 (south, bottom) to +84 (north, top).
        let lat = -84.0 + 168.0 * t_lat;
        let y = miller_y(lat) as f32;
        let v = ((90.0 - lat) / 180.0) as f32;
        for c in 0..=COLS {
            let t_lon = c as f64 / COLS as f64;
            let lon = -180.0 + 360.0 * t_lon;
            positions.push([lon as f32, y, 0.0]);
            normals.push([0.0, 0.0, 1.0]);
            uvs.push([t_lon as f32, v]);
        }
    }
    let stride = (COLS + 1) as u32;
    let mut indices = Vec::with_capacity(COLS * ROWS * 6);
    for r in 0..ROWS as u32 {
        for c in 0..COLS as u32 {
            let a = r * stride + c;
            let b = a + 1;
            let d = (r + 1) * stride + c;
            let e = d + 1;
            indices.extend([a, b, e, a, e, d]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Miller-aligned full-map quad for Miller-projected overlay textures (brown
/// mountain relief overlay).
fn full_flat_quad_mesh() -> Mesh {
    let (y_min, y_max) = flat_y_range();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-180.0, y_min, 0.0],
            [180.0, y_min, 0.0],
            [180.0, y_max, 0.0],
            [-180.0, y_max, 0.0],
        ],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; 4])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
    )
    .with_inserted_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]))
}

/// Flat graticule at z=-0.01 (above sea at -0.02, below nations at 0):
/// verticals every 15° of longitude (-180..=180), horizontals every 15°
/// of latitude (-75..=75), both through the Miller projection.
fn graticule_segments() -> Vec<[[f32; 3]; 2]> {
    const Z: f32 = -0.01;
    let y_lo = miller_y(-75.0) as f32;
    let y_hi = miller_y(75.0) as f32;
    let mut segments = Vec::new();
    for i in 0..=24 {
        let lon = -180.0 + 15.0 * i as f32;
        segments.push([[lon, y_lo, Z], [lon, y_hi, Z]]);
    }
    for i in 0..=10 {
        let lat = -75.0 + 15.0 * i as f32;
        let y = miller_y(lat as f64) as f32;
        segments.push([[-180.0, y, Z], [180.0, y, Z]]);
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

/// Longitude strips for antimeridian handling: (lo, hi, offset applied to
/// x after clipping). Loader-unwrapped lons may exceed ±180 (Russia,
/// Fiji, USA); clipping each primitive to these strips and shifting the
/// outer ones back folds seam-crossing geometry onto both map edges,
/// instead of dropping the triangles that jump the dateline.
const LON_STRIPS: [(f64, f64, f64); 3] = [
    (-180.0, 180.0, 0.0),
    (180.0, 540.0, -360.0),
    (-540.0, -180.0, 360.0),
];

/// Sutherland–Hodgman clip of a convex (lon, lat) polygon to x ∈ [lo, hi].
fn clip_polygon_x(poly: &[(f64, f64)], lo: f64, hi: f64) -> Vec<(f64, f64)> {
    fn clip(input: &[(f64, f64)], keep_le: bool, bound: f64) -> Vec<(f64, f64)> {
        let inside = |p: &(f64, f64)| {
            if keep_le {
                p.0 <= bound
            } else {
                p.0 >= bound
            }
        };
        let mut clipped: Vec<(f64, f64)> = Vec::new();
        for i in 0..input.len() {
            let cur = input[i];
            let prev = input[(i + input.len() - 1) % input.len()];
            let (cur_in, prev_in) = (inside(&cur), inside(&prev));
            if cur_in != prev_in {
                let t = (bound - prev.0) / (cur.0 - prev.0);
                clipped.push((bound, prev.1 + t * (cur.1 - prev.1)));
            }
            if cur_in {
                clipped.push(cur);
            }
        }
        clipped
    }
    clip(&clip(poly, false, lo), true, hi)
}

/// Clip an unwrapped (lon, lat) segment to each strip; returns projected
/// pieces as (offset_lon_a, lat_a, offset_lon_b, lat_b) in flat coords.
pub(crate) fn clipped_segment_pieces(a: (f64, f64), b: (f64, f64)) -> Vec<(Vec2, Vec2)> {
    let mut pieces = Vec::new();
    for &(lo, hi, offset) in &LON_STRIPS {
        let (mut ta, mut tb) = (0.0f64, 1.0f64);
        let dx = b.0 - a.0;
        if dx.abs() < f64::EPSILON {
            if a.0 < lo || a.0 > hi {
                continue;
            }
        } else {
            let t_lo = (lo - a.0) / dx;
            let t_hi = (hi - a.0) / dx;
            let (t_min, t_max) = (t_lo.min(t_hi), t_lo.max(t_hi));
            ta = ta.max(t_min);
            tb = tb.min(t_max);
            if ta > tb {
                continue;
            }
        }
        let at = |t: f64| (a.0 + t * dx + offset, a.1 + t * (b.1 - a.1));
        let (pa, pb) = (at(ta), at(tb));
        pieces.push((flat_project(pa.0, pa.1), flat_project(pb.0, pb.1)));
    }
    pieces
}

/// Symmetric edge-only subdivision predicate so adjacent countries sharing a
/// border segment ALWAYS emit identical midpoint vertices at identical 3D
/// terrain elevation (zero cracks or T-junction gaps across all 173 nations!).
fn should_split_flat_edge(
    p: Vec2,
    q: Vec2,
    inland: &crate::terrain::InlandMask,
    depth: u8,
) -> bool {
    if depth >= 7 {
        return false;
    }
    let len = p.distance(q);
    if len <= 0.18 {
        return false;
    }
    if len > 3.2 {
        return true;
    }
    // Fast O(1) lookup against the pre-baked 2K mountain activity mask so
    // flat plains exit instantly while mountain chains subdivide cleanly to 0.18°!
    let m = (p + q) * 0.5;
    let q1 = p.lerp(q, 0.25);
    let q3 = p.lerp(q, 0.75);
    inland.has_mountain_xy(p.x, p.y)
        || inland.has_mountain_xy(q.x, q.y)
        || inland.has_mountain_xy(m.x, m.y)
        || inland.has_mountain_xy(q1.x, q1.y)
        || inland.has_mountain_xy(q3.x, q3.y)
}

#[allow(clippy::too_many_arguments)]
fn subdivide_flat_triangle(
    a: Vec2,
    b: Vec2,
    c: Vec2,
    depth: u8,
    inland: Option<&crate::terrain::InlandMask>,
    y_max: f32,
    y_span: f32,
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    uvs: &mut Vec<[f32; 2]>,
    tangents: &mut Vec<[f32; 4]>,
    indices: &mut Vec<u32>,
) {
    if let Some(mask) = inland {
        let sab = should_split_flat_edge(a, b, mask, depth);
        let sbc = should_split_flat_edge(b, c, mask, depth);
        let sca = should_split_flat_edge(c, a, mask, depth);
        let mab = (a + b) * 0.5;
        let mbc = (b + c) * 0.5;
        let mca = (c + a) * 0.5;
        let next = depth + 1;
        match (sab, sbc, sca) {
            (true, true, true) => {
                for (p0, p1, p2) in [(a, mab, mca), (mab, b, mbc), (mca, mbc, c), (mab, mbc, mca)] {
                    subdivide_flat_triangle(
                        p0, p1, p2, next, inland, y_max, y_span, positions, normals, uvs, tangents,
                        indices,
                    );
                }
                return;
            }
            (true, true, false) => {
                for (p0, p1, p2) in [(a, mab, c), (mab, b, mbc), (mab, mbc, c)] {
                    subdivide_flat_triangle(
                        p0, p1, p2, next, inland, y_max, y_span, positions, normals, uvs, tangents,
                        indices,
                    );
                }
                return;
            }
            (false, true, true) => {
                for (p0, p1, p2) in [(b, mbc, a), (mbc, c, mca), (mbc, mca, a)] {
                    subdivide_flat_triangle(
                        p0, p1, p2, next, inland, y_max, y_span, positions, normals, uvs, tangents,
                        indices,
                    );
                }
                return;
            }
            (true, false, true) => {
                for (p0, p1, p2) in [(c, mca, b), (mca, a, mab), (mca, mab, b)] {
                    subdivide_flat_triangle(
                        p0, p1, p2, next, inland, y_max, y_span, positions, normals, uvs, tangents,
                        indices,
                    );
                }
                return;
            }
            (true, false, false) => {
                for (p0, p1, p2) in [(a, mab, c), (mab, b, c)] {
                    subdivide_flat_triangle(
                        p0, p1, p2, next, inland, y_max, y_span, positions, normals, uvs, tangents,
                        indices,
                    );
                }
                return;
            }
            (false, true, false) => {
                for (p0, p1, p2) in [(b, mbc, a), (mbc, c, a)] {
                    subdivide_flat_triangle(
                        p0, p1, p2, next, inland, y_max, y_span, positions, normals, uvs, tangents,
                        indices,
                    );
                }
                return;
            }
            (false, false, true) => {
                for (p0, p1, p2) in [(c, mca, b), (mca, a, b)] {
                    subdivide_flat_triangle(
                        p0, p1, p2, next, inland, y_max, y_span, positions, normals, uvs, tangents,
                        indices,
                    );
                }
                return;
            }
            (false, false, false) => {}
        }
    }

    let base = positions.len() as u32;
    let pts3: [Vec3; 3] = if let Some(mask) = inland {
        [
            Vec3::new(a.x, a.y, crate::terrain::flat_terrain_z_xy(a.x, a.y, mask)),
            Vec3::new(b.x, b.y, crate::terrain::flat_terrain_z_xy(b.x, b.y, mask)),
            Vec3::new(c.x, c.y, crate::terrain::flat_terrain_z_xy(c.x, c.y, mask)),
        ]
    } else {
        [
            Vec3::new(a.x, a.y, 0.0),
            Vec3::new(b.x, b.y, 0.0),
            Vec3::new(c.x, c.y, 0.0),
        ]
    };
    // Crisp sculpted mountain faceting: on flat plains stay 100% smooth (+Z),
    // while on elevated alpine slopes blend 68% true geometric triangle normal
    // with 32% analytical terrain normal so every peak, arête ridge, and rocky
    // spur renders with razor-sharp chiseled alpine facets instead of soft blobs!
    let mut face_n = (pts3[1] - pts3[0])
        .cross(pts3[2] - pts3[0])
        .normalize_or(Vec3::Z);
    if face_n.z < 0.0 {
        face_n = -face_n;
    }
    for (p, p3) in [a, b, c].into_iter().zip(pts3) {
        let n = if let Some(mask) = inland {
            if p3.z > 0.02 || pts3[0].z > 0.02 || pts3[1].z > 0.02 || pts3[2].z > 0.02 {
                let smooth_n = crate::terrain::flat_terrain_normal_xy(p.x, p.y, mask);
                let max_z = pts3[0].z.max(pts3[1].z).max(pts3[2].z);
                let facet_weight = ((max_z - 0.03) / 0.28).clamp(0.0, 1.0) * 0.44;
                smooth_n.lerp(face_n, facet_weight).normalize_or(Vec3::Z)
            } else {
                Vec3::Z
            }
        } else {
            Vec3::Z
        };
        let t = (Vec3::X - n * n.x).normalize_or(Vec3::X);
        positions.push(p3.to_array());
        normals.push(n.to_array());
        uvs.push([
            ((p.x + 180.0) / 360.0).clamp(0.0, 1.0),
            ((y_max - p.y) / y_span).clamp(0.0, 1.0),
        ]);
        tangents.push([t.x, t.y, t.z, -1.0]);
    }
    indices.extend([base, base + 1, base + 2]);
}

#[cfg(test)]
fn flat_mesh(polygons: &[geo::Polygon<f64>]) -> Option<Mesh> {
    flat_mesh_with_relief(polygons, None)
}

fn flat_mesh_with_relief(
    polygons: &[geo::Polygon<f64>],
    inland: Option<&crate::terrain::InlandMask>,
) -> Option<Mesh> {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut tangents: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let (y_min, y_max) = flat_y_range();
    let y_span = (y_max - y_min).max(1.0);

    for polygon in polygons {
        let triangulation = polygon.earcut_triangulation();
        let vertex = |i: usize| {
            let v = &triangulation.vertices[i];
            (v[0], v[1])
        };
        for tri in triangulation.triangle_indices.as_chunks::<3>().0 {
            let triangle = [vertex(tri[0]), vertex(tri[1]), vertex(tri[2])];
            for &(lo, hi, offset) in &LON_STRIPS {
                let clipped = clip_polygon_x(&triangle, lo, hi);
                if clipped.len() < 3 {
                    continue;
                }
                let projected: Vec<Vec2> = clipped
                    .iter()
                    .map(|&(lon, lat)| flat_project(lon + offset, lat))
                    .collect();
                for i in 1..projected.len() - 1 {
                    subdivide_flat_triangle(
                        projected[0],
                        projected[i],
                        projected[i + 1],
                        0,
                        inland,
                        y_max,
                        y_span,
                        &mut positions,
                        &mut normals,
                        &mut uvs,
                        &mut tangents,
                        &mut indices,
                    );
                }
            }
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
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
        .with_inserted_indices(Indices::U32(indices)),
    )
}

/// Result of clipping a losing country's 3D terrain mesh along a live war's
/// advancing conquest contour (`progress_fraction` in `0.0..=1.0`).
pub(crate) struct WarOccupationMeshBundle {
    /// 3D terrain-draped PBR fill mesh tinted with the advancing nation's color.
    pub fill_mesh: Mesh,
    /// 3D terrain-draped tactical frontline border ribbon right along the active cut.
    pub frontline_mesh: Option<Mesh>,
    /// Representative geographic `(lat, lon)` points along the live curved frontline.
    pub frontline_points: Vec<(f32, f32)>,
}

/// Signed-distance evaluation for progressive territorial conquest rolling from
/// `border_samples` (in Miller XY) across the losing country (`<= 0` = occupied).
fn occupation_sdf(p: Vec2, border_samples: &[Vec2], d_max: f32, fraction: f32) -> f32 {
    let mut min_d = f32::INFINITY;
    for &b in border_samples {
        let d = p.distance(b);
        if d < min_d {
            min_d = d;
        }
    }
    // Gentle multi-frequency organic tactical salient curvature (HOI4 feel,
    // never an artificial ruler-straight cut across the map).
    let wave = ((p.x * 0.72 + p.y * 0.44).sin() * 0.44 + (p.x * 1.25 - p.y * 0.92).cos() * 0.28)
        * (d_max * 0.055);
    let cutoff = d_max * (0.045 + fraction.clamp(0.0, 1.0) * 0.955);
    (min_d + wave) - cutoff
}

fn subdivide_occupation_tri(
    a: Vec2,
    b: Vec2,
    c: Vec2,
    depth: u8,
    inland: Option<&crate::terrain::InlandMask>,
    out: &mut Vec<[Vec2; 3]>,
) {
    let split_edge = |p: Vec2, q: Vec2| -> bool {
        if depth >= 6 {
            return false;
        }
        let len = p.distance(q);
        if let Some(mask) = inland {
            let m = (p + q) * 0.5;
            if mask.has_mountain_xy(p.x, p.y)
                || mask.has_mountain_xy(q.x, q.y)
                || mask.has_mountain_xy(m.x, m.y)
            {
                return len > 0.22;
            }
        }
        len > 0.52
    };
    let sab = split_edge(a, b);
    let sbc = split_edge(b, c);
    let sca = split_edge(c, a);
    let mab = (a + b) * 0.5;
    let mbc = (b + c) * 0.5;
    let mca = (c + a) * 0.5;
    let next = depth + 1;
    match (sab, sbc, sca) {
        (true, true, true) => {
            for (p0, p1, p2) in [(a, mab, mca), (mab, b, mbc), (mca, mbc, c), (mab, mbc, mca)] {
                subdivide_occupation_tri(p0, p1, p2, next, inland, out);
            }
        }
        (true, true, false) => {
            for (p0, p1, p2) in [(a, mab, c), (mab, b, mbc), (mab, mbc, c)] {
                subdivide_occupation_tri(p0, p1, p2, next, inland, out);
            }
        }
        (false, true, true) => {
            for (p0, p1, p2) in [(b, mbc, a), (mbc, c, mca), (mbc, mca, a)] {
                subdivide_occupation_tri(p0, p1, p2, next, inland, out);
            }
        }
        (true, false, true) => {
            for (p0, p1, p2) in [(c, mca, b), (mca, a, mab), (mca, mab, b)] {
                subdivide_occupation_tri(p0, p1, p2, next, inland, out);
            }
        }
        (true, false, false) => {
            subdivide_occupation_tri(a, mab, c, next, inland, out);
            subdivide_occupation_tri(mab, b, c, next, inland, out);
        }
        (false, true, false) => {
            subdivide_occupation_tri(b, mbc, a, next, inland, out);
            subdivide_occupation_tri(mbc, c, a, next, inland, out);
        }
        (false, false, true) => {
            subdivide_occupation_tri(c, mca, b, next, inland, out);
            subdivide_occupation_tri(mca, a, b, next, inland, out);
        }
        (false, false, false) => out.push([a, b, c]),
    }
}

/// Builds a real-time 3D terrain-draped PBR territorial conquest mesh and
/// curved tactical frontline ribbon for the fraction `progress_fraction`
/// (`0.0..=1.0`) of `polygons` conquered from `border_points_geo` inward!
///
/// The mesh lifts cleanly (`+0.011`) above the losing nation's base terrain
/// while staying strictly beneath alpine snowcaps (`+0.022`) and international
/// country borders (`+0.037`), using identical PBR terrain UVs and normals.
pub(crate) fn build_war_occupation_meshes(
    polygons: &[geo::Polygon<f64>],
    inland: Option<&crate::terrain::InlandMask>,
    border_points_geo: &[(f32, f32)],
    fallback_anchor_geo: (f32, f32),
    progress_fraction: f32,
) -> Option<WarOccupationMeshBundle> {
    if polygons.is_empty() || progress_fraction <= 0.005 {
        return None;
    }

    // Downsample shared border polyline to <= 28 evenly spaced points for fast SDF.
    let mut border_samples: Vec<Vec2> = if border_points_geo.is_empty() {
        vec![flat_project(
            f64::from(fallback_anchor_geo.1),
            f64::from(fallback_anchor_geo.0),
        )]
    } else {
        let step = (border_points_geo.len() / 28).max(1);
        border_points_geo
            .iter()
            .step_by(step)
            .map(|&(lat, lon)| flat_project(f64::from(lon), f64::from(lat)))
            .collect()
    };
    if border_samples.is_empty() {
        border_samples.push(flat_project(
            f64::from(fallback_anchor_geo.1),
            f64::from(fallback_anchor_geo.0),
        ));
    }

    // Collect projected base triangles + compute the losing nation's true span
    // from the shared frontier (`d_max`).
    let mut raw_tris: Vec<[Vec2; 3]> = Vec::new();
    let mut d_max = 0.0f32;
    for polygon in polygons {
        let triangulation = polygon.earcut_triangulation();
        let vertex = |i: usize| {
            let v = &triangulation.vertices[i];
            (v[0], v[1])
        };
        for tri in triangulation.triangle_indices.as_chunks::<3>().0 {
            let triangle = [vertex(tri[0]), vertex(tri[1]), vertex(tri[2])];
            for &(lo, hi, offset) in &LON_STRIPS {
                let clipped = clip_polygon_x(&triangle, lo, hi);
                if clipped.len() < 3 {
                    continue;
                }
                let projected: Vec<Vec2> = clipped
                    .iter()
                    .map(|&(lon, lat)| flat_project(lon + offset, lat))
                    .collect();
                for &pt in &projected {
                    let mut min_d = f32::INFINITY;
                    for &b in &border_samples {
                        min_d = min_d.min(pt.distance(b));
                    }
                    if min_d.is_finite() {
                        d_max = d_max.max(min_d);
                    }
                }
                for i in 1..projected.len() - 1 {
                    raw_tris.push([projected[0], projected[i], projected[i + 1]]);
                }
            }
        }
    }
    if raw_tris.is_empty() || d_max < 0.05 {
        return None;
    }

    let mut fine_tris: Vec<[Vec2; 3]> = Vec::with_capacity(raw_tris.len() * 4);
    for [a, b, c] in raw_tris {
        subdivide_occupation_tri(a, b, c, 0, inland, &mut fine_tris);
    }

    let (y_min, y_max) = flat_y_range();
    let y_span = (y_max - y_min).max(1.0);
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut tangents: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut cut_segments: Vec<(Vec2, Vec2)> = Vec::new();

    let mut push_tri = |p0: Vec2, p1: Vec2, p2: Vec2| {
        let base = positions.len() as u32;
        let pts3: [Vec3; 3] = [p0, p1, p2].map(|p| {
            let z = inland.map_or_else(
                || crate::terrain::flat_surface_z_xy(p.x, p.y),
                |m| crate::terrain::flat_terrain_z_xy(p.x, p.y, m),
            );
            Vec3::new(p.x, p.y, z + 0.011)
        });
        let mut face_n = (pts3[1] - pts3[0])
            .cross(pts3[2] - pts3[0])
            .normalize_or(Vec3::Z);
        if face_n.z < 0.0 {
            face_n = -face_n;
        }
        for (p, p3) in [p0, p1, p2].into_iter().zip(pts3) {
            let n = if let Some(mask) = inland {
                if p3.z > 0.03 {
                    let smooth_n = crate::terrain::flat_terrain_normal_xy(p.x, p.y, mask);
                    let max_z = pts3[0].z.max(pts3[1].z).max(pts3[2].z);
                    let facet_w = ((max_z - 0.03) / 0.28).clamp(0.0, 1.0) * 0.44;
                    smooth_n.lerp(face_n, facet_w).normalize_or(Vec3::Z)
                } else {
                    Vec3::Z
                }
            } else {
                Vec3::Z
            };
            let t = (Vec3::X - n * n.x).normalize_or(Vec3::X);
            positions.push(p3.to_array());
            normals.push(n.to_array());
            uvs.push([
                ((p.x + 180.0) / 360.0).clamp(0.0, 1.0),
                ((y_max - p.y) / y_span).clamp(0.0, 1.0),
            ]);
            tangents.push([t.x, t.y, t.z, -1.0]);
        }
        indices.extend([base, base + 1, base + 2]);
    };

    let lerp_iso = |p_in: Vec2, f_in: f32, p_out: Vec2, f_out: f32| -> Vec2 {
        let denom = f_out - f_in;
        let t = if denom.abs() > 1e-6 {
            (-f_in / denom).clamp(0.0, 1.0)
        } else {
            0.5
        };
        p_in.lerp(p_out, t)
    };

    for [a, b, c] in fine_tris {
        let fa = occupation_sdf(a, &border_samples, d_max, progress_fraction);
        let fb = occupation_sdf(b, &border_samples, d_max, progress_fraction);
        let fc = occupation_sdf(c, &border_samples, d_max, progress_fraction);
        let ia = fa <= 0.0;
        let ib = fb <= 0.0;
        let ic = fc <= 0.0;
        match (ia, ib, ic) {
            (true, true, true) => push_tri(a, b, c),
            (false, false, false) => {}
            (true, false, false) => {
                let ab = lerp_iso(a, fa, b, fb);
                let ac = lerp_iso(a, fa, c, fc);
                push_tri(a, ab, ac);
                cut_segments.push((ab, ac));
            }
            (false, true, false) => {
                let bc = lerp_iso(b, fb, c, fc);
                let ba = lerp_iso(b, fb, a, fa);
                push_tri(b, bc, ba);
                cut_segments.push((bc, ba));
            }
            (false, false, true) => {
                let ca = lerp_iso(c, fc, a, fa);
                let cb = lerp_iso(c, fc, b, fb);
                push_tri(c, ca, cb);
                cut_segments.push((ca, cb));
            }
            (true, true, false) => {
                let ac = lerp_iso(a, fa, c, fc);
                let bc = lerp_iso(b, fb, c, fc);
                push_tri(a, b, bc);
                push_tri(a, bc, ac);
                cut_segments.push((bc, ac));
            }
            (false, true, true) => {
                let ba = lerp_iso(b, fb, a, fa);
                let ca = lerp_iso(c, fc, a, fa);
                push_tri(b, c, ca);
                push_tri(b, ca, ba);
                cut_segments.push((ca, ba));
            }
            (true, false, true) => {
                let cb = lerp_iso(c, fc, b, fb);
                let ab = lerp_iso(a, fa, b, fb);
                push_tri(c, a, ab);
                push_tri(c, ab, cb);
                cut_segments.push((ab, cb));
            }
        }
    }

    if positions.is_empty() {
        return None;
    }

    let fill_mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
    .with_inserted_indices(Indices::U32(indices));

    // Build crisp 3D-draped tactical frontline ribbon right along the active cut!
    let frontline_mesh = if !cut_segments.is_empty() {
        let mut r_pos: Vec<[f32; 3]> = Vec::with_capacity(cut_segments.len() * 4);
        let mut r_idx: Vec<u32> = Vec::with_capacity(cut_segments.len() * 6);
        let half_w = 0.068f32;
        for &(p0, p1) in &cut_segments {
            let dir = (p1 - p0).normalize_or_zero();
            if dir == Vec2::ZERO {
                continue;
            }
            let perp = Vec2::new(-dir.y, dir.x);
            let z0 = inland.map_or_else(
                || crate::terrain::flat_surface_z_xy(p0.x, p0.y),
                |m| crate::terrain::flat_terrain_z_xy(p0.x, p0.y, m),
            ) + 0.029;
            let z1 = inland.map_or_else(
                || crate::terrain::flat_surface_z_xy(p1.x, p1.y),
                |m| crate::terrain::flat_terrain_z_xy(p1.x, p1.y, m),
            ) + 0.029;
            let base = r_pos.len() as u32;
            let q0 = p0 - perp * half_w;
            let q1 = p0 + perp * half_w;
            let q2 = p1 + perp * half_w;
            let q3 = p1 - perp * half_w;
            r_pos.push([q0.x, q0.y, z0]);
            r_pos.push([q1.x, q1.y, z0]);
            r_pos.push([q2.x, q2.y, z1]);
            r_pos.push([q3.x, q3.y, z1]);
            r_idx.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
        if r_pos.is_empty() {
            None
        } else {
            let r_norm = vec![[0.0, 0.0, 1.0]; r_pos.len()];
            Some(
                Mesh::new(
                    PrimitiveTopology::TriangleList,
                    RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
                )
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, r_pos)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, r_norm)
                .with_inserted_indices(Indices::U32(r_idx)),
            )
        }
    } else {
        None
    };

    let frontline_points: Vec<(f32, f32)> = cut_segments
        .iter()
        .map(|&(p0, p1)| {
            let m = (p0 + p1) * 0.5;
            (inverse_miller_y(f64::from(m.y)) as f32, m.x)
        })
        .collect();

    Some(WarOccupationMeshBundle {
        fill_mesh,
        frontline_mesh,
        frontline_points,
    })
}

/// Undirected projected-segment dedup key (shared borders emitted once).
fn segment_key(a: Vec2, b: Vec2) -> ((i64, i64), (i64, i64)) {
    let quantize = |p: Vec2| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64);
    let (a, b) = (quantize(a), quantize(b));
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Pure: exterior-ring segments projected through Miller, split at the
/// antimeridian via `clipped_segment_pieces`, duplicates emitted once.
#[cfg(test)]
fn flat_border_segments(countries: &[CountryShape]) -> Vec<(Vec2, Vec2)> {
    let (mut land, coast) = flat_border_segments_classified(countries);
    land.extend(coast);
    land
}

#[cfg(test)]
type FlatSegment2 = (Vec2, Vec2);
type FlatSegmentKey = ((i64, i64), (i64, i64));

/// Twice the 2D signed area of a closed polygon ring (`> 0` => CCW, `< 0` => CW).
fn ring_signed_area2(ring: &[Coord<f64>]) -> f64 {
    let mut sum = 0.0f64;
    for w in ring.windows(2) {
        sum += w[0].x * w[1].y - w[1].x * w[0].y;
    }
    if let (Some(first), Some(last)) = (ring.first(), ring.last()) {
        if first != last {
            sum += last.x * first.y - first.x * last.y;
        }
    }
    sum
}

/// Classify deduplicated projected country segments into:
/// - `Vec<OwnedFlatBorder>` (international frontiers shared by >= 2 countries,
///   with both owning ISO-numeric codes preserved for war frontlines & annexation!)
/// - `Vec<OrientedCoastSegment>` (maritime coastlines with mathematically exact
///   outward ocean normals derived from each polygon ring's signed area!)
fn flat_border_segments_owned(
    countries: &[CountryShape],
) -> (
    Vec<OwnedFlatBorder>,
    Vec<crate::terrain::OrientedCoastSegment>,
) {
    struct Entry {
        a: Vec2,
        b: Vec2,
        out_normal: Vec2,
        iso_a: String,
        iso_b: Option<String>,
        count: u8,
    }
    let mut counts: BTreeMap<FlatSegmentKey, Entry> = BTreeMap::new();
    for country in countries {
        for polygon in &country.polygons {
            let ring: &[Coord<f64>] = &polygon.exterior().0;
            let ccw = ring_signed_area2(ring) >= 0.0;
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
                for (pa, pb) in clipped_segment_pieces((a.x, a.y), (b.x, b.y)) {
                    if pa == pb {
                        continue;
                    }
                    let dir = (pb - pa).normalize_or_zero();
                    if dir == Vec2::ZERO {
                        continue;
                    }
                    // CCW ring -> interior on LEFT, ocean/outward on RIGHT `(dir.y, -dir.x)`.
                    let out_normal = if ccw {
                        Vec2::new(dir.y, -dir.x)
                    } else {
                        Vec2::new(-dir.y, dir.x)
                    };
                    let key = segment_key(pa, pb);
                    counts
                        .entry(key)
                        .and_modify(|e| {
                            e.count = e.count.saturating_add(1);
                            if e.iso_b.is_none() && e.iso_a != country.iso_num {
                                e.iso_b = Some(country.iso_num.clone());
                            }
                        })
                        .or_insert_with(|| Entry {
                            a: pa,
                            b: pb,
                            out_normal,
                            iso_a: country.iso_num.clone(),
                            iso_b: None,
                            count: 1,
                        });
                }
            }
        }
    }
    let mut land = Vec::new();
    let mut coast = Vec::new();
    for (_, e) in counts {
        if e.count >= 2 {
            let iso_b = e.iso_b.unwrap_or_else(|| e.iso_a.clone());
            land.push(OwnedFlatBorder {
                a: e.a,
                b: e.b,
                iso_a: e.iso_a,
                iso_b,
            });
        } else {
            coast.push(crate::terrain::OrientedCoastSegment {
                a: e.a,
                b: e.b,
                out_normal: e.out_normal,
            });
        }
    }
    (land, coast)
}

#[cfg(test)]
pub(crate) fn build_map_land_borders_for_test(countries: &[CountryShape]) -> MapLandBorders {
    let (raw, _) = flat_border_segments_owned(countries);
    MapLandBorders {
        raw,
        draped: Vec::new(),
    }
}

#[cfg(test)]
fn flat_border_segments_classified(
    countries: &[CountryShape],
) -> (Vec<FlatSegment2>, Vec<FlatSegment2>) {
    let (land, coast) = flat_border_segments_owned(countries);
    (
        land.into_iter().map(|e| (e.a, e.b)).collect(),
        coast.into_iter().map(|c| (c.a, c.b)).collect(),
    )
}

/// Pre-subdivides international border edges over the 3D terrain once at
/// Startup so runtime border merging on annexation is instant (< 2 ms).
fn build_draped_border_pieces(
    borders: &[OwnedFlatBorder],
    inland: &crate::terrain::InlandMask,
) -> Vec<DrapedBorderPiece> {
    let mut out = Vec::with_capacity(borders.len() * 2);
    for edge in borders {
        let total_len = edge.a.distance(edge.b);
        if total_len < 1e-5 {
            continue;
        }
        let mid = (edge.a + edge.b) * 0.5;
        let in_mountains = inland.has_mountain_xy(edge.a.x, edge.a.y)
            || inland.has_mountain_xy(edge.b.x, edge.b.y)
            || inland.has_mountain_xy(mid.x, mid.y);
        let step_len = if in_mountains { 0.18 } else { 0.34 };
        let steps = ((total_len / step_len).ceil() as usize).max(1);
        for s in 0..steps {
            let t0 = s as f32 / steps as f32;
            let t1 = (s + 1) as f32 / steps as f32;
            let p0 = edge.a.lerp(edge.b, t0);
            let p1 = edge.a.lerp(edge.b, t1);
            let z0 = crate::terrain::flat_terrain_z_xy(p0.x, p0.y, inland);
            let z1 = crate::terrain::flat_terrain_z_xy(p1.x, p1.y, inland);
            out.push(DrapedBorderPiece {
                iso_a: edge.iso_a.clone(),
                iso_b: edge.iso_b.clone(),
                p0,
                p1,
                z0,
                z1,
                cap_start: s == 0,
                cap_end: s + 1 == steps,
            });
        }
    }
    out
}

/// Pure: triangulated ribbon in the XY plane (flat test helper).
#[cfg(test)]
fn flat_borders_mesh(segments: &[(Vec2, Vec2)], z: f32) -> Mesh {
    flat_borders_mesh_w(segments, z, FLAT_BORDER_HALF_WIDTH)
}

#[cfg(test)]
fn flat_borders_mesh_w(segments: &[(Vec2, Vec2)], z: f32, half_width: f32) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(segments.len() * 4);
    let mut indices: Vec<u32> = Vec::with_capacity(segments.len() * 6);
    let cap = half_width * 0.35;
    for (a, b) in segments {
        let dir = (*b - *a).normalize_or_zero();
        if dir == Vec2::ZERO {
            continue;
        }
        let perp = Vec2::new(-dir.y, dir.x);
        let a_ext = *a - dir * cap;
        let b_ext = *b + dir * cap;
        let quad = [
            a_ext - perp * half_width,
            a_ext + perp * half_width,
            b_ext + perp * half_width,
            b_ext - perp * half_width,
        ];
        let base = positions.len() as u32;
        for point in quad {
            positions.push([point.x, point.y, z]);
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

/// Triangulated border ribbon subdivided and draped tightly over the continuous
/// 3D displaced country terrain so frontiers stay razor-crisp across the Alps,
/// Pyrenees, Andes, and Himalayas with zero clipping!
fn flat_borders_mesh_draped(
    segments: &[(Vec2, Vec2)],
    base_z: f32,
    half_width: f32,
    inland: &crate::terrain::InlandMask,
) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(segments.len() * 6);
    let mut indices: Vec<u32> = Vec::with_capacity(segments.len() * 9);
    let cap = half_width * 0.35;
    for &(a, b) in segments {
        let total_len = a.distance(b);
        if total_len < 1e-5 {
            continue;
        }
        let dir = (b - a) / total_len;
        let perp = Vec2::new(-dir.y, dir.x);
        let mid = (a + b) * 0.5;
        let in_mountains = inland.has_mountain_xy(a.x, a.y)
            || inland.has_mountain_xy(b.x, b.y)
            || inland.has_mountain_xy(mid.x, mid.y);
        let step_len = if in_mountains { 0.18 } else { 0.34 };
        let steps = ((total_len / step_len).ceil() as usize).max(1);
        for s in 0..steps {
            let t0 = s as f32 / steps as f32;
            let t1 = (s + 1) as f32 / steps as f32;
            let p0 = a.lerp(b, t0);
            let p1 = a.lerp(b, t1);
            let a_ext = if s == 0 { p0 - dir * cap } else { p0 };
            let b_ext = if s + 1 == steps { p1 + dir * cap } else { p1 };
            let quad = [
                a_ext - perp * half_width,
                a_ext + perp * half_width,
                b_ext + perp * half_width,
                b_ext - perp * half_width,
            ];
            let base = positions.len() as u32;
            for pt in quad {
                let tz = crate::terrain::flat_terrain_z_xy(pt.x, pt.y, inland);
                positions.push([pt.x, pt.y, base_z + tz + 0.032]);
            }
            indices.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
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

/// One admin-1 region from `admin1.json` (HOI4 web asset): rings already
/// unwrapped sequentially in longitude, like the country loader.
pub(crate) struct ProvinceShape {
    #[allow(dead_code)] // loaded for 1-1 parity with admin1.json and asserted in tests
    pub(crate) id: String,
    #[allow(dead_code)] // loaded for 1-1 parity with admin1.json and asserted in tests
    pub(crate) iso2: String,
    pub(crate) name: String,
    /// `[min_lon, min_lat, max_lon, max_lat]` over the unwrapped rings.
    pub(crate) bbox: [f64; 4],
    pub(crate) rings: Vec<Vec<(f64, f64)>>,
}

#[derive(Deserialize)]
struct Admin1File {
    provinces: Vec<Admin1Province>,
}

#[derive(Deserialize)]
struct Admin1Province {
    #[serde(default)]
    id: String,
    #[serde(default)]
    iso2: String,
    name: String,
    #[serde(default)]
    rings: Vec<Vec<[f64; 2]>>,
}

/// Load the HOI4 admin-1 regions. Asset: copy of `src/data/admin1.json`
/// (source of truth: `scripts/build-admin1.mjs`); keep the two in sync by
/// re-copying after regeneration.
pub(crate) fn load_provinces() -> Result<Vec<ProvinceShape>, String> {
    // Embedded at compile time: the release EXE is standalone (no assets folder).
    let text = include_str!("../assets/admin1.json");
    let file: Admin1File =
        serde_json::from_str(text).map_err(|err| format!("admin1 parse: {err}"))?;
    let mut provinces = Vec::with_capacity(file.provinces.len());
    for raw in file.provinces {
        let rings: Vec<Vec<(f64, f64)>> = raw
            .rings
            .iter()
            .filter_map(|ring| {
                let pts: Vec<(f64, f64)> = ring.iter().map(|p| (p[0], p[1])).collect();
                let unwrapped = unwrap_ring(&pts);
                (unwrapped.len() >= 3).then_some(unwrapped)
            })
            .collect();
        if !rings.is_empty() {
            provinces.push(ProvinceShape {
                id: raw.id,
                iso2: raw.iso2,
                name: raw.name,
                bbox: province_bbox(&rings),
                rings,
            });
        }
    }
    Ok(provinces)
}

fn province_bbox(rings: &[Vec<(f64, f64)>]) -> [f64; 4] {
    let mut bbox = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for ring in rings {
        for &(lon, lat) in ring {
            bbox[0] = bbox[0].min(lon);
            bbox[1] = bbox[1].min(lat);
            bbox[2] = bbox[2].max(lon);
            bbox[3] = bbox[3].max(lat);
        }
    }
    if !bbox.iter().all(|value| value.is_finite()) {
        [0.0, 0.0, 0.0, 0.0]
    } else {
        bbox
    }
}

pub(crate) const PROVINCE_GRID_STEP: f64 = 4.0;
pub(crate) const PROVINCE_GRID_COLS: usize = 90;
pub(crate) const PROVINCE_GRID_ROWS: usize = 45;

/// Spatially indexed admin-1 provinces for O(1) cursor hit-testing
/// (web `provinceLoader.ts` 4°x4° grid), separate from `ProvinceLabels`
/// so the existing label WIP keeps its exact anchors/order.
#[derive(Resource, Default)]
pub(crate) struct ProvinceIndex {
    pub(crate) provinces: Vec<ProvinceShape>,
    /// 90x45 grid (`row * PROVINCE_GRID_COLS + col`) of province indices.
    pub(crate) grid: Vec<Vec<u32>>,
}

fn ranges_overlap(a_min: f64, a_max: f64, b_min: f64, b_max: f64) -> bool {
    a_max >= b_min && a_min <= b_max
}

impl ProvinceIndex {
    pub(crate) fn new(provinces: Vec<ProvinceShape>) -> Self {
        let mut grid = vec![Vec::new(); PROVINCE_GRID_COLS * PROVINCE_GRID_ROWS];
        for (idx, province) in provinces.iter().enumerate() {
            let [min_lon, min_lat, max_lon, max_lat] = province.bbox;
            let row_from = (((min_lat + 90.0) / PROVINCE_GRID_STEP).floor() as isize)
                .clamp(0, PROVINCE_GRID_ROWS as isize - 1) as usize;
            let row_to = (((max_lat + 90.0) / PROVINCE_GRID_STEP).floor() as isize)
                .clamp(0, PROVINCE_GRID_ROWS as isize - 1) as usize;
            for row in row_from..=row_to {
                for col in 0..PROVINCE_GRID_COLS {
                    let cell_min = col as f64 * PROVINCE_GRID_STEP - 180.0;
                    let cell_max = cell_min + PROVINCE_GRID_STEP;
                    let hit = ranges_overlap(cell_min, cell_max, min_lon, max_lon)
                        || ranges_overlap(cell_min, cell_max, min_lon + 360.0, max_lon + 360.0)
                        || ranges_overlap(cell_min, cell_max, min_lon - 360.0, max_lon - 360.0);
                    if hit {
                        grid[row * PROVINCE_GRID_COLS + col].push(idx as u32);
                    }
                }
            }
        }
        Self { provinces, grid }
    }
}

/// Web `findProvinceAt` normalization: in-range longitudes keep their exact
/// value (no precision drift on boundary points), out-of-range ones wrap.
pub(crate) fn wrap_lon(lon: f64) -> f64 {
    if (-180.0..=180.0).contains(&lon) {
        return lon;
    }
    let mut wrapped = lon;
    while wrapped > 180.0 {
        wrapped -= 360.0;
    }
    while wrapped < -180.0 {
        wrapped += 360.0;
    }
    wrapped
}

/// Inverse Miller projection (`flat_project`/`miller_y` in this module).
pub(crate) fn inverse_miller_y(y_deg: f64) -> f64 {
    let angle = y_deg * std::f64::consts::PI / (1.25 * 180.0);
    let lat_rad = (angle.exp().atan() - std::f64::consts::FRAC_PI_4) / 0.4;
    lat_rad.to_degrees()
}

/// Even-odd point-in-province with bbox early-out and ±360° longitude tests
/// (antimeridian parity with web `pointInMapProvince`).
pub(crate) fn province_contains(province: &ProvinceShape, lon: f64, lat: f64) -> bool {
    let [min_lon, min_lat, max_lon, max_lat] = province.bbox;
    if lat < min_lat || lat > max_lat {
        return false;
    }
    for shift in [0.0, 360.0, -360.0] {
        let x = lon + shift;
        if x < min_lon || x > max_lon {
            continue;
        }
        if province
            .rings
            .iter()
            .any(|ring| point_in_ring(x, lat, ring))
        {
            return true;
        }
    }
    false
}

/// Find the admin-1 province and its index containing `(lon, lat)` (grid + bbox + rings).
pub(crate) fn find_province_with_index(
    index: &ProvinceIndex,
    lon: f64,
    lat: f64,
) -> Option<(usize, &ProvinceShape)> {
    if !lon.is_finite() || !lat.is_finite() || !(-90.0..=90.0).contains(&lat) {
        return None;
    }
    let norm = wrap_lon(lon);
    let col = (((norm + 180.0) / PROVINCE_GRID_STEP).floor() as isize)
        .clamp(0, PROVINCE_GRID_COLS as isize - 1) as usize;
    let row = (((lat + 90.0) / PROVINCE_GRID_STEP).floor() as isize)
        .clamp(0, PROVINCE_GRID_ROWS as isize - 1) as usize;
    let cell = index.grid.get(row * PROVINCE_GRID_COLS + col)?;
    cell.iter().find_map(|&idx| {
        let i = idx as usize;
        let province = index.provinces.get(i)?;
        province_contains(province, norm, lat).then_some((i, province))
    })
}

/// Find the admin-1 province containing `(lon, lat)` (grid + bbox + rings).
#[allow(dead_code)]
pub(crate) fn find_province(index: &ProvinceIndex, lon: f64, lat: f64) -> Option<&ProvinceShape> {
    find_province_with_index(index, lon, lat).map(|(_, province)| province)
}

/// Sequential longitude unwrap (same rule as `countries.rs::unwrapped_ring`).
fn unwrap_ring(ring: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(ring.len());
    let mut prev = ring.first().map_or(0.0, |p| p.0);
    for &(lon, lat) in ring {
        let mut lon = lon;
        while lon - prev > 180.0 {
            lon -= 360.0;
        }
        while lon - prev < -180.0 {
            lon += 360.0;
        }
        out.push((lon, lat));
        prev = lon;
    }
    out
}

fn point_in_ring(lon: f64, lat: f64, ring: &[(f64, f64)]) -> bool {
    let mut inside = false;
    for i in 0..ring.len() {
        let (x1, y1) = ring[i];
        let (x2, y2) = ring[(i + ring.len() - 1) % ring.len()];
        if (y1 > lat) != (y2 > lat) && lon < (x2 - x1) * (lat - y1) / (y2 - y1 + 1e-12) + x1 {
            inside = !inside;
        }
    }
    inside
}

/// Label anchor (name, lat, lon wrapped to [-180,180], area deg²): shoelace
/// centroid of the largest ring, falling back to the midpoint of the
/// longest horizontal chord near the centroid latitude when the centroid
/// lands outside a concave ring (web `computeVisualAnchor` parity).
pub(crate) fn province_anchor(p: &ProvinceShape) -> (String, f32, f32, f64) {
    let mut best: Option<(f64, (f64, f64))> = None;
    for ring in &p.rings {
        let (mut twice_area, mut cx, mut cy) = (0.0f64, 0.0f64, 0.0f64);
        for w in ring.windows(2) {
            let cross = w[0].0 * w[1].1 - w[1].0 * w[0].1;
            twice_area += cross;
            cx += (w[0].0 + w[1].0) * cross;
            cy += (w[0].1 + w[1].1) * cross;
        }
        if twice_area.abs() < 1e-12 {
            continue;
        }
        let area = twice_area.abs() * 0.5;
        if best.is_none_or(|(a, _)| area > a) {
            best = Some((area, (cx / (3.0 * twice_area), cy / (3.0 * twice_area))));
        }
    }
    let (area, (lon, lat)) = best.unwrap_or((0.0, (0.0, 0.0)));
    let anchor = if let Some(ring) = p.rings.iter().max_by_key(|r| r.len()) {
        if point_in_ring(lon, lat, ring) {
            (lon, lat)
        } else {
            // Longest interior chord at the centroid latitude.
            let mut best_span = -1.0f64;
            let mut best_pt = (lon, lat);
            // collect crossings sorted, take widest interior pair
            let mut xs: Vec<f64> = Vec::new();
            for i in 0..ring.len() {
                let (x1, y1) = ring[i];
                let (x2, y2) = ring[(i + ring.len() - 1) % ring.len()];
                if (y1 > lat) != (y2 > lat) && (y2 - y1).abs() >= 1e-12 {
                    xs.push(x1 + (lat - y1) * (x2 - x1) / (y2 - y1));
                }
            }
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
            for pair in xs.chunks(2) {
                if pair.len() == 2 && pair[1] - pair[0] > best_span {
                    best_span = pair[1] - pair[0];
                    best_pt = ((pair[0] + pair[1]) * 0.5, lat);
                }
            }
            best_pt
        }
    } else {
        (lon, lat)
    };
    let wrapped = (anchor.0 + 180.0).rem_euclid(360.0) - 180.0;
    (p.name.clone(), anchor.1 as f32, wrapped as f32, area)
}

/// Pure: every admin-1 ring segment projected through Miller and split at
/// the antimeridian, undirected duplicates emitted once.
pub(crate) fn province_border_segments(provinces: &[ProvinceShape]) -> Vec<(Vec2, Vec2)> {
    let mut seen: BTreeSet<((i64, i64), (i64, i64))> = BTreeSet::new();
    let mut segments = Vec::new();
    for province in provinces {
        for ring in &province.rings {
            for w in ring.windows(2) {
                if w[0] == w[1] {
                    continue;
                }
                for (pa, pb) in clipped_segment_pieces(w[0], w[1]) {
                    if pa != pb && seen.insert(segment_key(pa, pb)) {
                        segments.push((pa, pb));
                    }
                }
            }
        }
    }
    segments
}

// ============================================================================
// PROCEDURAL TERRAIN TEXTURE — port of the web HOI4 generator
// (`generateTerrainTextures` in WorldMapHOI4.tsx): same hash/noise, same
// mountain belts & biome patches, same ocean/biome/hillshade formulas and
// coastal bathymetry shelves. Web compositing (biome -> political wash ->
// soft-light hillshade) is baked into one texture: hillshade is soft-light
// blended over the biome color here, then the translucent country wash
// (alpha per mode) goes over it in the 3D scene.
// ============================================================================

const TERRAIN_TW: u32 = 2048;
const TERRAIN_TH: u32 = 964;

pub(crate) fn hash2i(ix: i32, iy: i32) -> f64 {
    let mut n = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iy as u32).wrapping_mul(668_265_263));
    n ^= n >> 13;
    n = n.wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) as f64) / 4_294_967_295.0
}

fn smoothstep(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// Seamless horizontal-wrapping value noise (web `valueNoiseWrap`).
fn value_noise_wrap(x: f64, y: f64, period_x: i32) -> f64 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let fx = smoothstep(x - x0 as f64);
    let fy = smoothstep(y - y0 as f64);
    let ix0 = (x0 % period_x + period_x) % period_x;
    let ix1 = (ix0 + 1) % period_x;
    let v00 = hash2i(ix0, y0);
    let v10 = hash2i(ix1, y0);
    let v01 = hash2i(ix0, y0 + 1);
    let v11 = hash2i(ix1, y0 + 1);
    let top = v00 + (v10 - v00) * fx;
    let bot = v01 + (v11 - v01) * fx;
    top + (bot - top) * fy
}

pub(crate) fn fbm_wrap(u: f64, v: f64, base_freq_x: i32, base_freq_y: i32, octaves: u32) -> f64 {
    let (mut sum, mut amp, mut norm) = (0.0, 0.5, 0.0);
    let (mut fx, mut fy) = (base_freq_x, base_freq_y);
    for _ in 0..octaves {
        sum += value_noise_wrap(u * fx as f64, v * fy as f64, fx) * amp;
        norm += amp;
        amp *= 0.5;
        fx *= 2;
        fy *= 2;
    }
    sum / norm
}

pub(crate) fn ridged_wrap(u: f64, v: f64, base_freq_x: i32, base_freq_y: i32) -> f64 {
    let (mut sum, mut amp, mut norm) = (0.0, 0.55, 0.0);
    let (mut fx, mut fy) = (base_freq_x, base_freq_y);
    for _ in 0..3 {
        let n = value_noise_wrap(u * fx as f64, v * fy as f64, fx);
        let r = 1.0 - (n * 2.0 - 1.0).abs();
        sum += r * r * amp;
        norm += amp;
        amp *= 0.48;
        fx *= 2;
        fy *= 2;
    }
    sum / norm
}

/// (lat, lon, rLat, rLon, angleDeg, height) — web `MOUNTAIN_BELTS`.
pub(crate) const MOUNTAIN_BELTS: [(f64, f64, f64, f64, f64, f64); 30] = [
    (46.3, 10.5, 1.8, 5.5, 14.0, 0.95),     // Alps
    (42.7, 0.7, 1.0, 3.0, -10.0, 0.72),     // Pyrenees
    (42.3, 13.4, 3.2, 1.2, -32.0, 0.56),    // Apennines
    (47.4, 23.2, 2.8, 4.5, -22.0, 0.62),    // Carpathians
    (43.2, 19.8, 2.4, 3.6, -28.0, 0.58),    // Dinaric & Balkans
    (64.5, 13.5, 6.5, 2.8, 28.0, 0.65),     // Scandinavian Mts
    (42.5, 44.5, 1.6, 5.2, -18.0, 0.92),    // Caucasus
    (59.5, 59.8, 8.5, 1.8, 5.0, 0.52),      // Urals
    (38.6, 35.5, 2.5, 7.5, -6.0, 0.66),     // Anatolian / Taurus
    (33.2, 49.5, 4.5, 4.2, -38.0, 0.72),    // Zagros
    (35.2, 71.0, 3.2, 7.0, 16.0, 1.0),      // Hindu Kush & Pamir
    (30.8, 84.5, 4.2, 13.0, -16.0, 1.2),    // Himalayas & Tibet
    (34.5, 91.0, 4.8, 12.5, -4.0, 0.92),    // Tibetan Plateau
    (42.2, 82.0, 2.2, 10.5, 8.0, 0.85),     // Tian Shan
    (49.0, 89.0, 3.2, 8.5, -24.0, 0.74),    // Altai
    (56.0, 118.0, 5.0, 16.0, 14.0, 0.55),   // East Siberian Highlands
    (36.6, 138.2, 2.6, 1.4, 24.0, 0.66),    // Japanese Alps
    (33.5, -1.5, 1.9, 8.2, 18.0, 0.68),     // Atlas Mts
    (9.2, 38.8, 4.5, 3.5, 12.0, 0.76),      // Ethiopian Highlands
    (-4.0, 34.5, 7.5, 3.2, 8.0, 0.58),      // East African Rift
    (-29.0, 28.0, 3.2, 3.5, 25.0, 0.55),    // Drakensberg
    (53.0, -122.0, 10.5, 4.8, -34.0, 0.88), // Canadian Rockies
    (40.5, -110.5, 8.2, 5.5, -16.0, 0.86),  // US Rockies & Sierra
    (22.5, -102.5, 6.5, 3.2, -30.0, 0.66),  // Sierra Madre
    (38.8, -78.5, 5.5, 2.4, 32.0, 0.44),    // Appalachians
    (-1.0, -77.5, 8.5, 2.4, 12.0, 0.96),    // Northern Andes
    (-19.0, -68.5, 10.5, 3.2, -12.0, 1.08), // Central Andes / Altiplano
    (-38.5, -70.8, 12.0, 2.0, -4.0, 0.92),  // Southern Andes
    (-28.0, 149.0, 9.5, 2.4, 14.0, 0.48),   // Great Dividing Range
    (-43.2, 170.5, 3.2, 1.4, 34.0, 0.72),   // Southern Alps NZ
];

/// (lat, lon, rLat, rLon, kind, strength) — web `BIOME_PATCHES`.
/// kind: 0 = desert, 1 = forest, 2 = tundra.
pub(crate) const BIOME_PATCHES: [(f64, f64, f64, f64, u8, f64); 15] = [
    (23.5, 13.0, 8.5, 24.0, 0, 1.0),    // Sahara
    (24.0, 46.0, 7.5, 10.5, 0, 0.95),   // Arabia
    (32.0, 58.0, 6.5, 9.5, 0, 0.72),    // Iran / Karakum
    (42.0, 64.0, 6.0, 11.0, 0, 0.65),   // Central Asia
    (41.5, 96.0, 5.5, 14.0, 0, 0.78),   // Gobi / Taklamakan
    (-24.5, 132.0, 7.5, 14.5, 0, 0.88), // Outback
    (31.5, -110.0, 6.5, 8.0, 0, 0.72),  // SW US / Sonora
    (-23.0, 17.5, 5.5, 5.0, 0, 0.7),    // Namib / Kalahari
    (-4.0, -61.0, 9.5, 14.0, 1, 0.92),  // Amazon
    (0.0, 21.0, 6.5, 9.0, 1, 0.88),     // Congo
    (59.0, 92.0, 8.5, 48.0, 1, 0.78),   // Siberian Taiga
    (55.5, -102.0, 7.5, 26.0, 1, 0.76), // Canadian Boreal
    (52.0, 14.0, 8.0, 16.0, 1, 0.62),   // Central/Northern Europe
    (4.0, 108.0, 11.0, 16.0, 1, 0.82),  // SE Asia
    (73.0, -42.0, 10.5, 22.0, 2, 1.0),  // Greenland
];

/// Inverse of `miller_y` (web `mapYToLat` formula, degree-equivalents).
fn miller_inverse_y(y: f64) -> f64 {
    let raw = y * std::f64::consts::PI / 180.0;
    (2.5 * (0.8 * raw).exp().atan() - 0.625 * std::f64::consts::PI) / std::f64::consts::PI * 180.0
}

/// Scanline even-odd land mask at texture resolution, from all country
/// rings (exteriors + holes). Row 0 = north (lat ~84) like the image.
pub(crate) fn rasterize_land_pub(countries: &[CountryShape], tw: usize, th: usize) -> Vec<bool> {
    rasterize_land(countries, tw, th)
}

fn rasterize_land(countries: &[CountryShape], tw: usize, th: usize) -> Vec<bool> {
    let (y_min, y_max) = flat_y_range();
    let (y_min, y_max) = (y_min as f64, y_max as f64);
    let row_lat =
        |py: usize| miller_inverse_y(y_max - (py as f64 + 0.5) / th as f64 * (y_max - y_min));
    let row_of_y = |y: f64| ((y_max - y) / (y_max - y_min) * th as f64 - 0.5).round() as i64;

    // Bucket edges by covered rows.
    let mut row_edges: Vec<Vec<(f64, f64, f64, f64)>> = vec![Vec::new(); th];
    let push_ring = |ring: &[(f64, f64)], row_edges: &mut Vec<Vec<(f64, f64, f64, f64)>>| {
        for w in ring.windows(2) {
            let ((x1, lat1), (x2, lat2)) = (w[0], w[1]);
            if (lat2 - lat1).abs() < 1e-12 {
                continue;
            }
            let (r1, r2) = (row_of_y(miller_y(lat1)), row_of_y(miller_y(lat2)));
            let (lo, hi) = (r1.min(r2).max(0), r2.max(r1).min(th as i64 - 1));
            for r in lo..=hi {
                row_edges[r as usize].push((x1, lat1, x2, lat2));
            }
        }
    };
    for country in countries {
        for polygon in &country.polygons {
            push_ring(
                &polygon
                    .exterior()
                    .0
                    .iter()
                    .map(|c| (c.x, c.y))
                    .collect::<Vec<_>>(),
                &mut row_edges,
            );
            for interior in polygon.interiors() {
                push_ring(
                    &interior.0.iter().map(|c| (c.x, c.y)).collect::<Vec<_>>(),
                    &mut row_edges,
                );
            }
        }
    }

    let mut land = vec![false; tw * th];
    for (py, edges) in row_edges.iter().enumerate() {
        if edges.is_empty() {
            continue;
        }
        let lat = row_lat(py);
        let mut xs: Vec<f64> = Vec::with_capacity(edges.len());
        for &(x1, lat1, x2, lat2) in edges {
            if (lat2 - lat1).abs() < 1e-12 {
                continue;
            }
            let t = (lat - lat1) / (lat2 - lat1);
            if (0.0..=1.0).contains(&t) {
                xs.push(x1 + t * (x2 - x1));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for span in xs.as_chunks::<2>().0 {
            for shift in [-360.0, 0.0, 360.0] {
                let a = (span[0] + shift).max(-180.0);
                let b = (span[1] + shift).min(180.0);
                if b <= a {
                    continue;
                }
                let px0 = ((a + 180.0) / 360.0 * tw as f64 - 0.5).ceil().max(0.0) as i64;
                let px1 = ((b + 180.0) / 360.0 * tw as f64 - 0.5)
                    .floor()
                    .min((tw - 1) as f64) as i64;
                for px in px0..=px1 {
                    land[py * tw + px as usize] = true;
                }
            }
        }
    }
    land
}

/// Soft-light blend approximation (Pegtop), channels in 0..=1.
fn soft_light(backdrop: f64, source: f64) -> f64 {
    if source < 0.5 {
        backdrop - (1.0 - 2.0 * source) * backdrop * (1.0 - backdrop)
    } else {
        backdrop + (2.0 * source - 1.0) * (backdrop.sqrt() - backdrop)
    }
}

fn clamp_u8(v: f64) -> u8 {
    v.clamp(0.0, 255.0) as u8
}

/// Generate the clean flat-map political ocean + subtle terrain texture,
/// 1024x482 RGBA, north-up rows.
fn generate_terrain_image(countries: &[CountryShape]) -> Image {
    let (tw, th) = (TERRAIN_TW as usize, TERRAIN_TH as usize);
    let land = rasterize_land(countries, tw, th);

    // Distance-to-land for ocean pixels (bathymetry rings), capped at 4
    // dilation passes; 0 = land.
    let mut dist = vec![0u8; tw * th];
    let mut frontier: Vec<usize> = land
        .iter()
        .enumerate()
        .filter_map(|(i, &is_land)| is_land.then_some(i))
        .collect();
    for d in 1..=4u8 {
        let mut next = Vec::new();
        for &i in &frontier {
            let (x, y) = (i % tw, i / tw);
            for (nx, ny) in [
                (x.wrapping_add(1) % tw, y),
                ((x + tw - 1) % tw, y),
                (x, y.saturating_sub(1)),
                (x, (y + 1).min(th - 1)),
            ] {
                let j = ny * tw + nx;
                if dist[j] == 0 && !land[j] {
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
    let coastal_land: Vec<bool> = (0..tw * th)
        .map(|i| {
            if !land[i] {
                return false;
            }
            let (x, y) = (i % tw, i / tw);
            [
                (x.wrapping_add(1) % tw, y),
                ((x + tw - 1) % tw, y),
                (x, y.saturating_sub(1)),
                (x, (y + 1).min(th - 1)),
            ]
            .iter()
            .any(|&(nx, ny)| !land[ny * tw + nx])
        })
        .collect();

    let (y_min, y_max) = flat_y_range();
    let (y_min, y_max) = (y_min as f64, y_max as f64);
    let y78 = miller_y(78.0);
    let y_span_web = y78 - miller_y(-58.0);
    let belts_x: Vec<(f64, f64, f64, f64, f64, f64, f64)> = MOUNTAIN_BELTS
        .iter()
        .map(|&(lat, lon, r_lat, r_lon, angle, height)| {
            let rad = angle.to_radians();
            (lat, lon, r_lat, r_lon, rad.cos(), rad.sin(), height)
        })
        .collect();

    let mut elev = vec![0f64; tw * th];
    let mut data = vec![0u8; tw * th * 4];

    for py in 0..th {
        let lat = miller_inverse_y(y_max - (py as f64 + 0.5) / th as f64 * (y_max - y_min));
        let abs_lat = lat.abs();
        let v_web = ((y78 - miller_y(lat)) / y_span_web).clamp(0.0, 1.0);
        for px in 0..tw {
            let u = px as f64 / tw as f64;
            let lon = u * 360.0 - 180.0;
            let idx = py * tw + px;

            let macro_n = fbm_wrap(u, v_web, 10, 5, 4);
            let ridge = ridged_wrap(u, v_web, 26, 13);
            let grain = hash2i((px * 3 + 7) as i32, (py * 3 + 13) as i32) - 0.5;

            let mut mtn = 0f64;
            for &(blat, blon, r_lat, r_lon, cos_a, sin_a, height) in &belts_x {
                let mut dlon = lon - blon;
                if dlon > 180.0 {
                    dlon -= 360.0;
                }
                if dlon < -180.0 {
                    dlon += 360.0;
                }
                let dlat = lat - blat;
                if dlat.abs() > r_lat * 2.6 || dlon.abs() > r_lon * 2.6 {
                    continue;
                }
                let rx = dlon * cos_a + dlat * sin_a;
                let ry = -dlon * sin_a + dlat * cos_a;
                let dist2 = rx * rx / (r_lon * r_lon) + ry * ry / (r_lat * r_lat);
                if dist2 < 4.5 {
                    let g = (-dist2 * 1.15).exp() * height;
                    if g > mtn {
                        mtn = g;
                    }
                }
            }
            let e = macro_n * 0.32 + mtn * (0.48 + 0.65 * ridge) + ridge * 0.14;
            elev[idx] = e;

            let p4 = idx * 4;
            if land[idx] {
                // Biome base color (web pass 1 formulas).
                let (mut r, mut g, mut b) = (104f64, 107f64, 88f64);
                let polar = ((abs_lat - 57.0) / 17.0).clamp(0.0, 1.0);
                let subtrop = (1.0 - (abs_lat - 25.0).abs() / 14.0).max(0.0) * 0.28;
                r += subtrop * 22.0;
                g += subtrop * 14.0;
                b -= subtrop * 4.0;
                let (mut desert_w, mut forest_w) = (0f64, 0f64);
                let mut tundra_w = polar * 0.72;
                for &(plat, plon, r_lat, r_lon, kind, strength) in &BIOME_PATCHES {
                    let mut dlon = lon - plon;
                    if dlon > 180.0 {
                        dlon -= 360.0;
                    }
                    if dlon < -180.0 {
                        dlon += 360.0;
                    }
                    let dlat = lat - plat;
                    if dlat.abs() > r_lat * 2.2 || dlon.abs() > r_lon * 2.2 {
                        continue;
                    }
                    let d2 = dlon * dlon / (r_lon * r_lon) + dlat * dlat / (r_lat * r_lat);
                    if d2 < 3.5 {
                        let w = (-d2 * 0.95).exp() * strength;
                        match kind {
                            0 => desert_w = desert_w.max(w),
                            1 => forest_w = forest_w.max(w),
                            _ => tundra_w = tundra_w.max(w),
                        }
                    }
                }
                if forest_w > 0.0 {
                    let k = forest_w.min(0.85);
                    r += (72.0 - r) * k;
                    g += (85.0 - g) * k;
                    b += (69.0 - b) * k;
                }
                if desert_w > 0.0 {
                    let k = desert_w.min(0.88);
                    r += (142.0 - r) * k;
                    g += (131.0 - g) * k;
                    b += (107.0 - b) * k;
                }
                if tundra_w > 0.0 {
                    let k = tundra_w.min(0.85);
                    r += (122.0 - r) * k;
                    g += (129.0 - g) * k;
                    b += (130.0 - b) * k;
                }
                if e > 0.62 {
                    let k = ((e - 0.62) * 1.45).min(0.75);
                    r += (134.0 - r) * k;
                    g += (132.0 - g) * k;
                    b += (125.0 - b) * k;
                }
                if e > 0.98 {
                    let k = ((e - 0.98) * 1.6).min(0.55);
                    r += (178.0 - r) * k;
                    g += (182.0 - g) * k;
                    b += (184.0 - b) * k;
                }
                let parchment = (macro_n - 0.5) * 18.0 + grain * 7.0;
                data[p4] = clamp_u8(r + parchment);
                data[p4 + 1] = clamp_u8(g + parchment);
                data[p4 + 2] = clamp_u8(b + parchment);
            } else {
                // Ocean noise (web pass 1) + bathymetry shelf rings.
                let sea_noise = fbm_wrap(u + 0.37, v_web + 0.21, 14, 7, 3);
                let sea_shade = 1.0 - (abs_lat / 85.0).min(1.0) * 0.22;
                let wave = (sea_noise - 0.5) * 15.0 + grain * 5.0;
                let (mut r, mut g, mut b) = (
                    (28.0 * sea_shade + wave * 0.65).clamp(16.0, 54.0),
                    (43.0 * sea_shade + wave * 0.85).clamp(26.0, 72.0),
                    (58.0 * sea_shade + wave).clamp(36.0, 90.0),
                );
                // Refined naval War Room bathymetry shelf (clean crisp coastal depth).
                let shelf: Option<((f64, f64, f64), f64)> = match dist[idx] {
                    1 => Some(((46.0, 72.0, 96.0), 0.34)),
                    2 => Some(((39.0, 60.0, 82.0), 0.22)),
                    3 => Some(((33.0, 51.0, 70.0), 0.12)),
                    _ => None,
                };
                if let Some(((sr, sg, sb), a)) = shelf {
                    r += (sr - r) * a;
                    g += (sg - g) * a;
                    b += (sb - b) * a;
                }
                data[p4] = clamp_u8(r);
                data[p4 + 1] = clamp_u8(g);
                data[p4 + 2] = clamp_u8(b);
            }
            data[p4 + 3] = 255;
        }
    }

    // Hillshade pass (web NW light), soft-light + multiply baked over the
    // land biome colors; coastal land ring darkened like the web shoreline.
    let (lx, ly, lz) = (-0.64f64, -0.6f64, 0.48f64);
    for py in 0..th {
        let py_up = py.saturating_sub(1);
        let py_dn = (py + 1).min(th - 1);
        for px in 0..tw {
            let idx = py * tw + px;
            if !land[idx] {
                continue;
            }
            let px_l = (px + tw - 1) % tw;
            let px_r = (px + 1) % tw;
            let dzdx = (elev[py * tw + px_r] - elev[py * tw + px_l]) * 7.2;
            let dzdy = (elev[py_dn * tw + px] - elev[py_up * tw + px]) * 7.2;
            let inv_len = 1.0 / (dzdx * dzdx + dzdy * dzdy + 1.0).sqrt();
            let dot = (-dzdx * inv_len) * lx + (-dzdy * inv_len) * ly + inv_len * lz;
            let shade = (128.0 + (dot - 0.48) * 215.0).clamp(20.0, 242.0) / 255.0;
            let p4 = idx * 4;
            for c in 0..3 {
                let backdrop = data[p4 + c] as f64 / 255.0;
                let soft = soft_light(backdrop, shade);
                let blended = backdrop + (soft - backdrop) * 0.82;
                let multiplied = blended + (blended * shade - blended) * 0.26;
                data[p4 + c] = clamp_u8(multiplied * 255.0);
            }
            // Note: keep coastal land pixels crisp and un-smudged so close-up 2.5D
            // coastlines never show a blurry dark halo bleeding past vector borders.
            let _ = coastal_land[idx];
        }
    }

    Image::new(
        bevy::render::render_resource::Extent3d {
            width: TERRAIN_TW,
            height: TERRAIN_TH,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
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
    fn terrain_noise_is_seamless_and_bounded() {
        // Horizontal wrap: value noise at u=0 and u=1 (one full period) match.
        assert!((fbm_wrap(0.0, 0.37, 10, 5, 4) - fbm_wrap(1.0, 0.37, 10, 5, 4)).abs() < 1e-9);
        for v in [0.0, 0.25, 0.61, 1.0] {
            let n = fbm_wrap(0.37, v, 10, 5, 4);
            assert!((0.0..=1.0).contains(&n), "fbm {n}");
            let r = ridged_wrap(0.73, v, 26, 13);
            assert!((0.0..=1.0).contains(&r), "ridged {r}");
        }
        assert!((0..100).all(|i| (0.0..=1.0).contains(&hash2i(i * 7 - 50, i * 13 - 20))));
    }

    #[test]
    fn terrain_texture_classifies_land_and_ocean() {
        let countries = load_countries().expect("world geojson");
        let (tw, th) = (TERRAIN_TW as usize, TERRAIN_TH as usize);
        let land = rasterize_land(&countries, tw, th);
        let at = |lon: f64, lat: f64| {
            let px = (((lon + 180.0) / 360.0) * tw as f64) as usize;
            let (y_min, y_max) = flat_y_range();
            let py = (((y_max as f64 - miller_y(lat)) / (y_max as f64 - y_min as f64)) * th as f64)
                as usize;
            land[py.min(th - 1) * tw + px.min(tw - 1)]
        };
        assert!(at(12.5, 42.0), "Italy pixel must be land");
        assert!(at(-100.0, 40.0), "USA pixel must be land");
        assert!(at(55.0, 60.0), "Russia pixel must be land");
        assert!(!at(-30.0, 30.0), "mid-Atlantic pixel must be ocean");
        assert!(!at(0.0, -5.0), "Gulf of Guinea pixel must be ocean");

        let image = generate_terrain_image(&countries);
        assert_eq!(image.texture_descriptor.size.width, TERRAIN_TW);
        assert_eq!(image.texture_descriptor.size.height, TERRAIN_TH);
        let data = image.data.expect("rgba data");
        assert_eq!(data.len(), tw * th * 4);
        assert!(data.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
        // Italy land pixel is a biome color (not dark ocean blue).
        let px = (((12.5 + 180.0) / 360.0) * tw as f64) as usize;
        let (y_min, y_max) = flat_y_range();
        let py = (((y_max as f64 - miller_y(42.0)) / (y_max as f64 - y_min as f64)) * th as f64)
            as usize;
        let i = (py * tw + px) * 4;
        let (r, g, b) = (data[i] as i32, data[i + 1] as i32, data[i + 2] as i32);
        assert!(r > 45 && g > 45, "Italy biome too dark: {r},{g},{b}");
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
        let mesh = flat_borders_mesh(&segments, FLAT_BORDER_Z);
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
        let (y_min, y_max) = flat_y_range();
        assert!(positions.iter().all(|p| {
            (-180.0..=180.0).contains(&p[0]) && (y_min - 1.0..=y_max + 1.0).contains(&p[1])
        }));
    }

    #[test]
    fn miller_projection_matches_web_hoi4() {
        // Web millerRawY scaled to degree-equivalents: equator fixed,
        // 45° -> ~48.3, 78° -> ~100.6 (web LAT_MAX), clamped at ±84°.
        assert!(flat_project(10.0, 0.0).y.abs() < 1e-5);
        assert!((flat_project(0.0, 45.0).y - 48.29).abs() < 0.05);
        assert!((flat_project(0.0, 78.0).y - 100.55).abs() < 0.05);
        assert_eq!(flat_project(0.0, 90.0), flat_project(0.0, 84.0));
        assert_eq!(flat_project(-33.0, 12.0).x, -33.0);
        let (lo, hi) = flat_y_range();
        assert!((hi - 114.68).abs() < 0.05 && (lo + 114.68).abs() < 0.05);
    }

    #[test]
    fn antimeridian_countries_reach_both_map_edges() {
        // Seam-crossing geometry is clipped and folded to both edges
        // instead of dropping the triangles that jump the dateline.
        let countries = load_countries().expect("world geojson");
        for iso in ["643", "242"] {
            // Russia, Fiji
            let country = countries
                .iter()
                .find(|c| c.iso_num == iso)
                .unwrap_or_else(|| panic!("country {iso}"));
            let mesh = flat_mesh(&country.polygons).expect("flat mesh");
            let positions = mesh
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .expect("positions")
                .as_float3()
                .expect("float3");
            assert!(
                positions.iter().any(|p| p[0] > 179.0),
                "{iso}: nothing near +180 edge"
            );
            assert!(
                positions.iter().any(|p| p[0] < -179.0),
                "{iso}: nothing near -180 edge"
            );
        }
    }

    #[test]
    fn loads_admin1_provinces_with_italian_regions() {
        let provinces = load_provinces().expect("admin1.json");
        assert!(provinces.len() > 3000, "got {}", provinces.len());
        let piemonte = provinces
            .iter()
            .find(|p| p.name == "Piemonte")
            .expect("Piemonte region");
        let (_name, lat, lon, area) = province_anchor(piemonte);
        assert!(
            (43.0..46.5).contains(&lat) && (6.0..9.0).contains(&lon),
            "{lat},{lon}"
        );
        assert!(area > 1.0, "area {area}"); // deg², Piemonte ≈ 2.9

        let segments = province_border_segments(&provinces);
        assert!(segments.len() > 50_000, "got {}", segments.len());
        let (y_min, y_max) = flat_y_range();
        assert!(segments.iter().all(|(a, b)| {
            (-180.0..=180.0).contains(&a.x)
                && (-180.0..=180.0).contains(&b.x)
                && (y_min..=y_max).contains(&a.y)
                && (y_min..=y_max).contains(&b.y)
        }));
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

    fn province_index() -> &'static ProvinceIndex {
        static INDEX: std::sync::OnceLock<ProvinceIndex> = std::sync::OnceLock::new();
        INDEX.get_or_init(|| ProvinceIndex::new(load_provinces().expect("admin1.json")))
    }

    #[test]
    fn inverse_miller_y_round_trips_flat_project() {
        for lat in [-84.0, -60.0, -33.9, 0.0, 12.5, 41.9, 70.0, 84.0] {
            let projected = flat_project(15.0, lat).y as f64;
            let back = inverse_miller_y(projected);
            // flat_project returns f32, so allow f32-level rounding.
            assert!(
                (back - lat).abs() < 1e-4,
                "lat {lat} -> y {projected} -> {back}"
            );
        }
        let (y_min, y_max) = flat_y_range();
        assert!((inverse_miller_y(y_min as f64) + 84.0).abs() < 1e-4);
        assert!((inverse_miller_y(y_max as f64) - 84.0).abs() < 1e-4);
    }

    #[test]
    fn provinces_carry_id_iso2_and_bbox() {
        let index = province_index();
        assert_eq!(index.provinces.len(), 3594);
        assert_eq!(index.grid.len(), PROVINCE_GRID_COLS * PROVINCE_GRID_ROWS);
        let piemonte = index
            .provinces
            .iter()
            .find(|province| province.name == "Piemonte")
            .expect("Piemonte");
        assert_eq!(piemonte.id, "IT-21");
        assert_eq!(piemonte.iso2, "IT");
        let [min_lon, min_lat, max_lon, max_lat] = piemonte.bbox;
        assert!(
            min_lon <= 8.0 && max_lon >= 8.0,
            "Piemonte bbox {min_lon}..{max_lon}"
        );
        assert!(
            min_lat <= 45.0 && max_lat >= 45.0,
            "Piemonte bbox {min_lat}..{max_lat}"
        );
        assert!(index.grid.iter().filter(|cell| !cell.is_empty()).count() > 200);
    }

    #[test]
    fn find_province_matches_web_reference_points() {
        let index = province_index();
        let cases = [
            ("Milano", 9.19, 45.46, "Lombardia"),
            ("Roma", 12.49, 41.90, "Lazio"),
            ("Firenze", 11.25, 43.77, "Toscana"),
            ("Venezia", 12.32, 45.44, "Veneto"),
            ("Trieste", 13.77, 45.65, "Friuli-Venezia Giulia"),
            ("Palermo", 13.36, 38.12, "Sicilia"),
            ("Cagliari", 9.11, 39.22, "Sardegna"),
            ("Genova", 8.93, 44.41, "Liguria"),
            ("Torino", 7.68, 45.07, "Piemonte"),
            ("Piemonte", 8.0, 45.0, "Piemonte"),
            ("Parigi", 2.35, 48.86, "Île-de-France"),
            ("Barcellona", 2.17, 41.39, "Catalogna"),
            ("Londra", -0.12, 51.51, "Grande Londra"),
            ("Edimburgo", -3.19, 55.95, "Scozia"),
        ];
        for (city, lon, lat, expected) in cases {
            let found = find_province(index, lon, lat)
                .unwrap_or_else(|| panic!("{city}: no province at {lon},{lat}"));
            assert_eq!(found.name, expected, "{city}");
        }
    }

    #[test]
    fn find_province_handles_ocean_bad_input_and_antimeridian() {
        let index = province_index();
        assert!(find_province(index, -30.0, 30.0).is_none(), "Atlantic");
        assert!(find_province(index, 0.0, -5.0).is_none(), "Gulf of Guinea");
        assert!(find_province(index, f64::NAN, 10.0).is_none());
        assert!(find_province(index, 10.0, 120.0).is_none());
        assert!(find_province(index, 10.0, f64::INFINITY).is_none());
        // Antimeridian regions (unwrapped rings, ±360 fallback).
        assert_eq!(
            find_province(index, 178.5, -18.0).map(|p| p.name.as_str()),
            Some("divisione Centrale")
        );
        assert_eq!(
            find_province(index, -175.0, 66.0).map(|p| p.name.as_str()),
            Some("della Čukotka")
        );
    }

    #[test]
    fn hoi4_satellite_sea_mesh_uvs_cover_globe() {
        let sea = sea_mesh();
        assert!(sea.count_vertices() > 10_000);
        let uvs = match sea.attribute(Mesh::ATTRIBUTE_UV_0).expect("sea uvs") {
            bevy::mesh::VertexAttributeValues::Float32x2(uvs) => uvs,
            _ => panic!("expected Float32x2 UVs"),
        };
        assert!(uvs
            .iter()
            .all(|[u, v]| (0.0..=1.0).contains(u) && (0.0..=1.0).contains(v)));
    }
}
