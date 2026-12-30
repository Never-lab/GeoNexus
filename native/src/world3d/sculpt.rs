//! Sculpted smooth-shaded 3D meshes for bespoke 2026 strategic structures
//! (hyperbolic nuclear cooling tower, ribbed containment dome, Nimitz-class
//! angled-deck aircraft carrier hull, curved concrete hydroelectric arch dam)
//! plus a soft radial contact-shadow disc texture so every 3D miniature sits
//! firmly grounded on the 2.5D War Room map at zero shadow-map FPS cost.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// Generates a 64x64 radial soft-darkness RGBA texture for ground contact
/// shadows beneath every 3D miniature on the 2.5D flat map.
pub(crate) fn contact_shadow_image() -> Image {
    const SIZE: u32 = 64;
    let mut data = vec![0u8; (SIZE * SIZE * 4) as usize];
    let half = (SIZE as f32 - 1.0) * 0.5;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let dx = (x as f32 - half) / half;
            let dy = (y as f32 - half) / half;
            let r = (dx * dx + dy * dy).sqrt().clamp(0.0, 1.0);
            // Smooth Gaussian-like falloff: rich shadow core, feather-soft edge.
            let alpha = ((1.0 - r).powf(2.2) * 0.62 * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            let idx = ((y * SIZE + x) * 4) as usize;
            data[idx] = 6;
            data[idx + 1] = 10;
            data[idx + 2] = 16;
            data[idx + 3] = alpha;
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Flat Y-up square quad centered at `(0, 0, 0)` in XZ for the soft contact shadow.
pub(crate) fn contact_shadow_quad_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-0.5, 0.0, -0.5],
            [0.5, 0.0, -0.5],
            [0.5, 0.0, 0.5],
            [-0.5, 0.0, 0.5],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
    mesh.insert_indices(Indices::U32(vec![0, 2, 1, 0, 3, 2]));
    mesh
}

/// Unit earthwork: a 1x1 chamfered platform whose banks spread to 1.7x at the
/// foot, so sites on uneven ground rest on soil instead of on a grey box.
pub(crate) fn embankment_mesh() -> Mesh {
    const TOP: [(f32, f32); 8] = [
        (-0.42, -0.5),
        (0.42, -0.5),
        (0.5, -0.42),
        (0.5, 0.42),
        (0.42, 0.5),
        (-0.42, 0.5),
        (-0.5, 0.42),
        (-0.5, -0.42),
    ];
    const FOOT: f32 = 1.7;
    let mut positions: Vec<[f32; 3]> = TOP.iter().map(|&(x, z)| [x, 0.5, z]).collect();
    let mut normals = vec![[0.0, 1.0, 0.0]; TOP.len()];
    let mut indices: Vec<u32> = (1..TOP.len() as u32 - 1)
        .flat_map(|i| [0, i + 1, i])
        .collect();
    for (i, &(ax, az)) in TOP.iter().enumerate() {
        let (bx, bz) = TOP[(i + 1) % TOP.len()];
        let start = positions.len() as u32;
        let bank = [
            Vec3::new(ax, 0.5, az),
            Vec3::new(bx, 0.5, bz),
            Vec3::new(bx * FOOT, -0.5, bz * FOOT),
            Vec3::new(ax * FOOT, -0.5, az * FOOT),
        ];
        let normal = (bank[1] - bank[0]).cross(bank[3] - bank[0]).normalize();
        positions.extend(bank.map(|p| p.to_array()));
        normals.extend([normal.to_array(); 4]);
        indices.extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }
    let uvs = positions.iter().map(|p| [p[0] + 0.5, p[2] + 0.5]);
    let uvs: Vec<[f32; 2]> = uvs.collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices))
}

/// Builds a smooth lathed revolution mesh around the Y axis from `(radius, y)`
/// profile rings (bottom-to-top) with properly computed smooth vertex normals.
fn lathe_profile(profile: &[(f32, f32)], segs: usize, cap_top: bool) -> Mesh {
    let rings = profile.len();
    let stride = segs + 1;
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(rings * stride + 2);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(rings * stride + 2);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(rings * stride + 2);
    let mut indices: Vec<u32> = Vec::new();

    for (ri, &(r, y)) in profile.iter().enumerate() {
        let (r_prev, y_prev) = profile[ri.saturating_sub(1)];
        let (r_next, y_next) = profile[(ri + 1).min(rings - 1)];
        let dr = r_next - r_prev;
        let dy = (y_next - y_prev).max(1e-4);
        // Outward normal in (r, y) plane is (dy, -dr)
        let n_len = (dy * dy + dr * dr).sqrt().max(1e-4);
        let nr = dy / n_len;
        let ny = -dr / n_len;
        let v = ri as f32 / (rings - 1).max(1) as f32;

        for s in 0..=segs {
            let u = s as f32 / segs as f32;
            let a = u * TAU;
            let (sin_a, cos_a) = a.sin_cos();
            positions.push([r * cos_a, y, r * sin_a]);
            normals.push([nr * cos_a, ny, nr * sin_a]);
            uvs.push([u, v]);
        }
    }

    for ri in 0..(rings - 1) {
        let row0 = (ri * stride) as u32;
        let row1 = ((ri + 1) * stride) as u32;
        for s in 0..segs as u32 {
            let a = row0 + s;
            let b = row0 + s + 1;
            let c = row1 + s;
            let d = row1 + s + 1;
            indices.extend_from_slice(&[a, b, c, b, d, c]);
        }
    }

    if cap_top {
        let &(top_r, top_y) = profile.last().unwrap_or(&(0.0, 1.0));
        if top_r > 1e-4 {
            let center_idx = positions.len() as u32;
            positions.push([0.0, top_y, 0.0]);
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([0.5, 0.5]);
            let top_row = ((rings - 1) * stride) as u32;
            for s in 0..segs as u32 {
                indices.extend_from_slice(&[center_idx, top_row + s + 1, top_row + s]);
            }
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Iconic hyperbolic Nuclear Cooling Tower (unit height `0..1.0`, pinched waist
/// at `y = 0.70`, flared intake skirt at base and rim lip at top).
pub(crate) fn hyperbolic_cooling_tower_mesh() -> Mesh {
    let mut profile = Vec::with_capacity(14);
    for i in 0..=11 {
        let t = i as f32 / 11.0;
        let d = t - 0.72;
        let r = 0.24 + 0.34 * d * d;
        profile.push((r, t));
    }
    // Slight inward lip at the open chimney mouth so top reads crisp from above.
    profile.push((0.24, 1.0));
    profile.push((0.20, 0.88));
    lathe_profile(&profile, 24, false)
}

/// Smooth cylindrical + hemispherical Nuclear Reactor Containment Dome.
pub(crate) fn reactor_dome_mesh() -> Mesh {
    let mut profile = vec![(0.46, 0.0), (0.46, 0.42)];
    for i in 1..=8 {
        let a = (i as f32 / 8.0) * FRAC_PI_2;
        let r = 0.46 * a.cos().max(0.0);
        let y = 0.42 + 0.44 * a.sin();
        profile.push((r, y));
    }
    lathe_profile(&profile, 22, true)
}

/// Sculpted Nimitz-class Aircraft Carrier flared hull (bow toward `-Z`, stern
/// at `+Z`, tapered waterline, widened angled flight-deck sponsons).
pub(crate) fn carrier_hull_mesh() -> Mesh {
    // Cross-section rings along Z from stern (+0.62) to sharp bow (-0.68):
    // (z, half_width_bottom, half_width_deck, y_deck)
    let slices: [(f32, f32, f32, f32); 6] = [
        (0.62, 0.14, 0.21, 0.22),
        (0.32, 0.16, 0.24, 0.22),
        (0.00, 0.17, 0.26, 0.22), // wide angled flight deck waist
        (-0.28, 0.15, 0.22, 0.22),
        (-0.52, 0.09, 0.15, 0.23),
        (-0.68, 0.02, 0.06, 0.24), // flared prow
    ];

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wd0, yd0) = pair[0];
        let (z1, wb1, wd1, yd1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.0, z0);
        let br0 = Vec3::new(wb0, 0.0, z0);
        let dl0 = Vec3::new(-wd0, yd0, z0);
        let dr0 = Vec3::new(wd0, yd0, z0);
        let bl1 = Vec3::new(-wb1, 0.0, z1);
        let br1 = Vec3::new(wb1, 0.0, z1);
        let dl1 = Vec3::new(-wd1, yd1, z1);
        let dr1 = Vec3::new(wd1, yd1, z1);

        // Starboard side (+X)
        push_quad(br0, br1, dr1, dr0);
        // Port side (-X)
        push_quad(bl1, bl0, dl0, dl1);
        // Flight deck top
        push_quad(dl0, dr0, dr1, dl1);
    }

    // Transom stern cap
    let (zs, wbs, wds, yds) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.0, zs),
        Vec3::new(wbs, 0.0, zs),
        Vec3::new(wds, yds, zs),
        Vec3::new(-wds, yds, zs),
    );
    // Bow prow cap
    let (zb, wbb, wdb, ydb) = *slices.last().unwrap();
    push_quad(
        Vec3::new(wbb, 0.0, zb),
        Vec3::new(-wbb, 0.0, zb),
        Vec3::new(-wdb, ydb, zb),
        Vec3::new(wdb, ydb, zb),
    );

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[2] + 0.72) * 0.72, (1.0 - p[1] * 3.6).clamp(0.0, 1.0)])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted curved concrete Arch Hydroelectric Dam spanning a 110° arc.
pub(crate) fn arch_hydro_dam_mesh() -> Mesh {
    const SEGS: usize = 14;
    let r_inner = 0.44f32;
    let r_outer = 0.58f32;
    let height = 0.56f32;
    let arc = PI * 0.62;
    let start = -arc * 0.5;

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for i in 0..SEGS {
        let a0 = start + arc * (i as f32 / SEGS as f32);
        let a1 = start + arc * ((i + 1) as f32 / SEGS as f32);
        let p = |r: f32, a: f32, y: f32| Vec3::new(a.sin() * r, y, -a.cos() * r + 0.42);
        // Sloped downstream face (wider at base than crest)
        let ob0 = p(r_outer + 0.08, a0, 0.0);
        let ob1 = p(r_outer + 0.08, a1, 0.0);
        let ot0 = p(r_outer - 0.02, a0, height);
        let ot1 = p(r_outer - 0.02, a1, height);
        let ib0 = p(r_inner, a0, 0.0);
        let ib1 = p(r_inner, a1, 0.0);
        let it0 = p(r_inner, a0, height);
        let it1 = p(r_inner, a1, height);

        // Downstream convex face
        push_quad(ob0, ob1, ot1, ot0);
        // Upstream concave face
        push_quad(ib1, ib0, it0, it1);
        // Crest roadway
        push_quad(ot0, ot1, it1, it0);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let uv_count = positions.len();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.5, 0.5]; uv_count]);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted modern stealth Guided-Missile Frigate / Destroyer hull (bow toward
/// `-Z`, stern helipad at `+Z`, tumblehome stealth sides — replaces cruise-liner).
pub(crate) fn frigate_hull_mesh() -> Mesh {
    let slices: [(f32, f32, f32, f32); 6] = [
        (0.56, 0.09, 0.11, 0.13),  // transom helipad stern
        (0.24, 0.11, 0.13, 0.15),  // aft superstructure base
        (-0.04, 0.12, 0.13, 0.16), // midship beam
        (-0.32, 0.09, 0.10, 0.17), // forward VLS deck
        (-0.52, 0.04, 0.05, 0.18), // sharp bow flare
        (-0.66, 0.005, 0.012, 0.20),
    ];

    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wd0, yd0) = pair[0];
        let (z1, wb1, wd1, yd1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.0, z0);
        let br0 = Vec3::new(wb0, 0.0, z0);
        let dl0 = Vec3::new(-wd0, yd0, z0);
        let dr0 = Vec3::new(wd0, yd0, z0);
        let bl1 = Vec3::new(-wb1, 0.0, z1);
        let br1 = Vec3::new(wb1, 0.0, z1);
        let dl1 = Vec3::new(-wd1, yd1, z1);
        let dr1 = Vec3::new(wd1, yd1, z1);
        push_quad(br0, br1, dr1, dr0);
        push_quad(bl1, bl0, dl0, dl1);
        push_quad(dl0, dr0, dr1, dl1);
    }
    let (zs, wbs, wds, yds) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.0, zs),
        Vec3::new(wbs, 0.0, zs),
        Vec3::new(wds, yds, zs),
        Vec3::new(-wds, yds, zs),
    );
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[2] + 0.68) * 0.80, (1.0 - p[1] * 4.4).clamp(0.0, 1.0)])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Helper to append a faceted box prism (with crisp normals) into mesh buffers.
fn append_wedge_plane(
    positions: &mut Vec<[f32; 3]>,
    normals: &mut Vec<[f32; 3]>,
    indices: &mut Vec<u32>,
    tris: &[[Vec3; 3]],
) {
    for [a, b, c] in tris {
        let n = (*b - *a).cross(*c - *a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [*a, *b, *c] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    }
}

/// Sleek 5th-gen delta/swept-wing Stealth Fighter Jet (nose along `-Z`, wingspan
/// ~0.92u, length ~1.05u, canted twin tail fins — replaces cartoon space racer).
pub(crate) fn fighter_jet_mesh() -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let nose = Vec3::new(0.0, 0.04, -0.54);
    let spine = Vec3::new(0.0, 0.14, -0.08);
    let tail_top = Vec3::new(0.0, 0.08, 0.44);
    let belly_mid = Vec3::new(0.0, -0.02, 0.02);
    let tail_bot = Vec3::new(0.0, 0.0, 0.44);
    let wl_root = Vec3::new(-0.10, 0.05, -0.14);
    let wr_root = Vec3::new(0.10, 0.05, -0.14);
    let wl_tip = Vec3::new(-0.46, 0.03, 0.24);
    let wr_tip = Vec3::new(0.46, 0.03, 0.24);
    let wl_aft = Vec3::new(-0.14, 0.04, 0.32);
    let wr_aft = Vec3::new(0.14, 0.04, 0.32);
    let fin_l_top = Vec3::new(-0.17, 0.22, 0.40);
    let fin_r_top = Vec3::new(0.17, 0.22, 0.40);

    let tris = [
        // Fuselage top facets
        [nose, wl_root, spine],
        [nose, spine, wr_root],
        [spine, wl_root, wl_aft],
        [spine, wl_aft, tail_top],
        [spine, wr_aft, wr_root],
        [spine, tail_top, wr_aft],
        // Fuselage bottom
        [nose, belly_mid, wl_root],
        [nose, wr_root, belly_mid],
        [belly_mid, tail_bot, wl_aft],
        [belly_mid, wr_aft, tail_bot],
        // Left & right swept delta wings (top + bottom)
        [wl_root, wl_tip, wl_aft],
        [wl_root, wl_aft, wl_tip],
        [wr_root, wr_aft, wr_tip],
        [wr_root, wr_tip, wr_aft],
        // Twin canted vertical tail stabilizers (both sides)
        [wl_aft, fin_l_top, tail_top],
        [wl_aft, tail_top, fin_l_top],
        [wr_aft, tail_top, fin_r_top],
        [wr_aft, fin_r_top, tail_top],
    ];
    append_wedge_plane(&mut positions, &mut normals, &mut indices, &tris);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[0] + 0.50).clamp(0.0, 1.0), (p[2] + 0.56).clamp(0.0, 1.0)])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sleek swept-wing Commercial Jet Airliner (nose along `-Z`, high-aspect swept
/// wings, tailplane and vertical fin — replaces sci-fi racer on trade airways).
pub(crate) fn airliner_mesh() -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let nose = Vec3::new(0.0, 0.05, -0.52);
    let mid_top = Vec3::new(0.0, 0.13, -0.05);
    let mid_l = Vec3::new(-0.075, 0.05, -0.05);
    let mid_r = Vec3::new(0.075, 0.05, -0.05);
    let tail_pt = Vec3::new(0.0, 0.07, 0.48);
    let tail_fin_top = Vec3::new(0.0, 0.28, 0.50);
    let tail_fin_front = Vec3::new(0.0, 0.10, 0.28);

    // Swept main wings
    let wl_le = Vec3::new(-0.06, 0.05, -0.10);
    let wl_te = Vec3::new(-0.06, 0.05, 0.08);
    let wl_tip_le = Vec3::new(-0.54, 0.06, 0.14);
    let wl_tip_te = Vec3::new(-0.52, 0.06, 0.21);

    let wr_le = Vec3::new(0.06, 0.05, -0.10);
    let wr_te = Vec3::new(0.06, 0.05, 0.08);
    let wr_tip_le = Vec3::new(0.54, 0.06, 0.14);
    let wr_tip_te = Vec3::new(0.52, 0.06, 0.21);

    // Horizontal tailplane
    let h_root = Vec3::new(0.0, 0.07, 0.34);
    let hl_tip = Vec3::new(-0.20, 0.08, 0.48);
    let hr_tip = Vec3::new(0.20, 0.08, 0.48);

    let tris = [
        // Fuselage diamond
        [nose, mid_l, mid_top],
        [nose, mid_top, mid_r],
        [mid_top, mid_l, tail_pt],
        [mid_top, tail_pt, mid_r],
        [nose, mid_r, mid_l],
        [mid_l, mid_r, tail_pt],
        // Left wing (top & bottom)
        [wl_le, wl_tip_le, wl_te],
        [wl_tip_le, wl_tip_te, wl_te],
        [wl_le, wl_te, wl_tip_le],
        [wl_tip_le, wl_te, wl_tip_te],
        // Right wing (top & bottom)
        [wr_le, wr_te, wr_tip_le],
        [wr_tip_le, wr_te, wr_tip_te],
        [wr_le, wr_tip_le, wr_te],
        [wr_tip_le, wr_tip_te, wr_te],
        // Horizontal tailplane
        [h_root, hl_tip, tail_pt],
        [h_root, tail_pt, hr_tip],
        [h_root, tail_pt, hl_tip],
        [h_root, hr_tip, tail_pt],
        // Vertical tail fin (both sides)
        [tail_fin_front, tail_fin_top, tail_pt],
        [tail_fin_front, tail_pt, tail_fin_top],
    ];
    append_wedge_plane(&mut positions, &mut normals, &mut indices, &tris);

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[0] + 0.55).clamp(0.0, 1.0), (p[2] + 0.55).clamp(0.0, 1.0)])
        .collect();
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted Modern Main Battle Tank sloped-glacis armored hull (Leopard 2 / M1A2
/// silhouette, facing `-Z`) with planar UVs for realistic military camo texture.
pub(crate) fn mbt_hull_mesh() -> Mesh {
    let slices: [(f32, f32, f32, f32); 5] = [
        (0.46, 0.25, 0.23, 0.22),
        (0.10, 0.26, 0.24, 0.24),
        (-0.22, 0.26, 0.23, 0.23),
        (-0.42, 0.23, 0.21, 0.14),
        (-0.50, 0.19, 0.19, 0.08),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wt0, y0) = pair[0];
        let (z1, wb1, wt1, y1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.04, z0);
        let br0 = Vec3::new(wb0, 0.04, z0);
        let tl0 = Vec3::new(-wt0, y0, z0);
        let tr0 = Vec3::new(wt0, y0, z0);
        let bl1 = Vec3::new(-wb1, 0.04, z1);
        let br1 = Vec3::new(wb1, 0.04, z1);
        let tl1 = Vec3::new(-wt1, y1, z1);
        let tr1 = Vec3::new(wt1, y1, z1);
        push_quad(br0, br1, tr1, tr0);
        push_quad(bl1, bl0, tl0, tl1);
        push_quad(tl0, tr0, tr1, tl1);
    }
    let (zs, wbs, wts, ys) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.04, zs),
        Vec3::new(wbs, 0.04, zs),
        Vec3::new(wts, ys, zs),
        Vec3::new(-wts, ys, zs),
    );
    let (zb, wbb, wtb, yb) = *slices.last().unwrap();
    push_quad(
        Vec3::new(wbb, 0.04, zb),
        Vec3::new(-wbb, 0.04, zb),
        Vec3::new(-wtb, yb, zb),
        Vec3::new(wtb, yb, zb),
    );

    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[0] + 0.35) * 1.4, (p[2] + 0.55) * 1.0])
        .collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted angular composite Main Battle Tank wedge turret (facing `-Z`).
pub(crate) fn mbt_turret_mesh() -> Mesh {
    let slices: [(f32, f32, f32, f32); 4] = [
        (0.24, 0.16, 0.14, 0.15),
        (0.02, 0.20, 0.17, 0.17),
        (-0.18, 0.15, 0.12, 0.15),
        (-0.28, 0.07, 0.06, 0.11),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wt0, y0) = pair[0];
        let (z1, wb1, wt1, y1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.0, z0);
        let br0 = Vec3::new(wb0, 0.0, z0);
        let tl0 = Vec3::new(-wt0, y0, z0);
        let tr0 = Vec3::new(wt0, y0, z0);
        let bl1 = Vec3::new(-wb1, 0.0, z1);
        let br1 = Vec3::new(wb1, 0.0, z1);
        let tl1 = Vec3::new(-wt1, y1, z1);
        let tr1 = Vec3::new(wt1, y1, z1);
        push_quad(br0, br1, tr1, tr0);
        push_quad(bl1, bl0, tl0, tl1);
        push_quad(tl0, tr0, tr1, tl1);
    }
    let (zs, wbs, wts, ys) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.0, zs),
        Vec3::new(wbs, 0.0, zs),
        Vec3::new(wts, ys, zs),
        Vec3::new(-wts, ys, zs),
    );
    let (zb, wbb, wtb, yb) = *slices.last().unwrap();
    push_quad(
        Vec3::new(wbb, 0.0, zb),
        Vec3::new(-wbb, 0.0, zb),
        Vec3::new(-wtb, yb, zb),
        Vec3::new(wtb, yb, zb),
    );

    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[0] + 0.25) * 2.0, (p[2] + 0.30) * 1.6])
        .collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted realistic Panamax Merchant Container Ship hull (facing `-Z`) with
/// flared bow, transom stern, and waterline UVs for dark steel + red hull paint.
pub(crate) fn cargo_hull_mesh() -> Mesh {
    let slices: [(f32, f32, f32, f32); 6] = [
        (0.54, 0.13, 0.15, 0.14),
        (0.28, 0.15, 0.16, 0.14),
        (-0.08, 0.15, 0.16, 0.14),
        (-0.34, 0.13, 0.14, 0.15),
        (-0.50, 0.06, 0.08, 0.17),
        (-0.62, 0.01, 0.02, 0.19),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wd0, yd0) = pair[0];
        let (z1, wb1, wd1, yd1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.0, z0);
        let br0 = Vec3::new(wb0, 0.0, z0);
        let dl0 = Vec3::new(-wd0, yd0, z0);
        let dr0 = Vec3::new(wd0, yd0, z0);
        let bl1 = Vec3::new(-wb1, 0.0, z1);
        let br1 = Vec3::new(wb1, 0.0, z1);
        let dl1 = Vec3::new(-wd1, yd1, z1);
        let dr1 = Vec3::new(wd1, yd1, z1);
        push_quad(br0, br1, dr1, dr0);
        push_quad(bl1, bl0, dl0, dl1);
        push_quad(dl0, dr0, dr1, dl1);
    }
    let (zs, wbs, wds, yds) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.0, zs),
        Vec3::new(wbs, 0.0, zs),
        Vec3::new(wds, yds, zs),
        Vec3::new(-wds, yds, zs),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[2] + 0.65) * 0.85, (1.0 - p[1] * 4.5).clamp(0.0, 1.0)])
        .collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted 3D Tactical Air-to-Ground / Cruise Missile (nose along `-Z`, tail
/// thruster at `+Z`): smooth lathed ogive seeker nose, sleek cylindrical
/// fuselage, 4 cruciform swept mid-body delta wings, and 4 cruciform tail
/// stabilizing fins with UV mapping for warhead warning bands & seeker tip.
pub(crate) fn tactical_missile_mesh() -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    // Fuselage revolution around Z axis from sharp ogive nose (-0.58) to nozzle (+0.52)
    // `(z, radius, v_uv)`
    let rings: [(f32, f32, f32); 10] = [
        (-0.58, 0.004, 0.00), // seeker tip
        (-0.50, 0.038, 0.08),
        (-0.40, 0.060, 0.17),
        (-0.28, 0.068, 0.28), // warhead band
        (-0.08, 0.068, 0.46), // mid-body
        (0.18, 0.068, 0.70),
        (0.38, 0.065, 0.88),
        (0.47, 0.056, 0.95), // boat-tail taper
        (0.52, 0.044, 1.00), // rocket nozzle rim
        (0.52, 0.002, 1.00), // closed nozzle cap
    ];
    const SEGS: usize = 14;
    let stride = SEGS + 1;
    for (ri, &(z, r, v)) in rings.iter().enumerate() {
        let (z_prev, r_prev, _) = rings[ri.saturating_sub(1)];
        let (z_next, r_next, _) = rings[(ri + 1).min(rings.len() - 1)];
        let dz = (z_next - z_prev).max(1e-4);
        let dr = r_next - r_prev;
        let len = (dz * dz + dr * dr).sqrt().max(1e-4);
        let nr = dz / len;
        let nz = -dr / len;
        for s in 0..=SEGS {
            let u = s as f32 / SEGS as f32;
            let a = u * TAU;
            let (sa, ca) = a.sin_cos();
            positions.push([r * ca, r * sa, z]);
            normals.push([nr * ca, nr * sa, nz]);
            uvs.push([u, v]);
        }
    }
    for ri in 0..(rings.len() - 1) {
        let row0 = (ri * stride) as u32;
        let row1 = ((ri + 1) * stride) as u32;
        for s in 0..SEGS as u32 {
            let a = row0 + s;
            let b = row0 + s + 1;
            let c = row1 + s;
            let d = row1 + s + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }

    // Helper to append double-sided swept cruciform fins around the fuselage
    let mut push_fin = |dir: Vec3,
                        z_le_root: f32,
                        z_te_root: f32,
                        z_tip_le: f32,
                        z_tip_te: f32,
                        r0: f32,
                        span: f32| {
        let p0 = dir * r0 + Vec3::new(0.0, 0.0, z_le_root);
        let p1 = dir * span + Vec3::new(0.0, 0.0, z_tip_le);
        let p2 = dir * span + Vec3::new(0.0, 0.0, z_tip_te);
        let p3 = dir * r0 + Vec3::new(0.0, 0.0, z_te_root);
        for [a, b, c] in [[p0, p1, p2], [p0, p2, p3], [p0, p2, p1], [p0, p3, p2]] {
            let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
            let base = positions.len() as u32;
            for pt in [a, b, c] {
                positions.push(pt.to_array());
                normals.push(n.to_array());
                uvs.push([0.5, 0.62]);
            }
            indices.extend_from_slice(&[base, base + 1, base + 2]);
        }
    };

    for dir in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        // 4 swept mid-body guidance delta wings
        push_fin(dir, -0.14, 0.08, 0.02, 0.11, 0.064, 0.25);
        // 4 rear stabilizing tail fins
        push_fin(dir, 0.30, 0.48, 0.39, 0.50, 0.056, 0.21);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sleek supersonic direct-fire APFSDS armor-piercing tank shell + tapered
/// glowing tracer dart (nose at `-Z`, tapered plasma tail at `+Z` — ZERO circles!).
pub(crate) fn tank_shell_mesh() -> Mesh {
    let rings: [(f32, f32); 6] = [
        (-0.56, 0.004), // sharp tungsten penetrator tip
        (-0.36, 0.044),
        (-0.10, 0.052), // luminous tracer core
        (0.22, 0.036),
        (0.46, 0.014), // streaking tail fade
        (0.60, 0.002),
    ];
    const SEGS: usize = 8;
    let stride = SEGS + 1;
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    for (ri, &(z, r)) in rings.iter().enumerate() {
        let v = ri as f32 / (rings.len() - 1) as f32;
        for s in 0..=SEGS {
            let u = s as f32 / SEGS as f32;
            let (sa, ca) = (u * TAU).sin_cos();
            positions.push([r * ca, r * sa, z]);
            normals.push([ca, sa, 0.0]);
            uvs.push([u, v]);
        }
    }
    for ri in 0..(rings.len() - 1) {
        let r0 = (ri * stride) as u32;
        let r1 = ((ri + 1) * stride) as u32;
        for s in 0..SEGS as u32 {
            let a = r0 + s;
            let b = r0 + s + 1;
            let c = r1 + s;
            let d = r1 + s + 1;
            indices.extend_from_slice(&[a, c, b, b, c, d]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted modern Luxury Ocean Cruise Liner hull (bow toward `-Z`, flared
/// panoramic passenger superstructure, terraced stern promenade).
pub(crate) fn cruise_ship_mesh() -> Mesh {
    let slices: [(f32, f32, f32, f32); 7] = [
        (0.60, 0.12, 0.15, 0.24),  // terraced stern lido
        (0.32, 0.15, 0.17, 0.28),  // aft cabin decks
        (0.00, 0.16, 0.18, 0.29),  // full midship beam
        (-0.28, 0.15, 0.17, 0.28), // forward observation decks
        (-0.48, 0.09, 0.12, 0.23), // flared ocean liner bow
        (-0.62, 0.03, 0.05, 0.21),
        (-0.70, 0.005, 0.014, 0.22),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wd0, yd0) = pair[0];
        let (z1, wb1, wd1, yd1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.0, z0);
        let br0 = Vec3::new(wb0, 0.0, z0);
        let dl0 = Vec3::new(-wd0, yd0, z0);
        let dr0 = Vec3::new(wd0, yd0, z0);
        let bl1 = Vec3::new(-wb1, 0.0, z1);
        let br1 = Vec3::new(wb1, 0.0, z1);
        let dl1 = Vec3::new(-wd1, yd1, z1);
        let dr1 = Vec3::new(wd1, yd1, z1);
        push_quad(br0, br1, dr1, dr0);
        push_quad(bl1, bl0, dl0, dl1);
        push_quad(dl0, dr0, dr1, dl1);
    }
    let (zs, wbs, wds, yds) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.0, zs),
        Vec3::new(wbs, 0.0, zs),
        Vec3::new(wds, yds, zs),
        Vec3::new(-wds, yds, zs),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[2] + 0.72) * 0.75, (1.0 - p[1] * 3.1).clamp(0.0, 1.0)])
        .collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sculpted VLCC Oil / LNG Super-Tanker heavy beam hull (bow toward `-Z`).
pub(crate) fn tanker_hull_mesh() -> Mesh {
    let slices: [(f32, f32, f32, f32); 6] = [
        (0.62, 0.16, 0.17, 0.15),
        (0.30, 0.18, 0.19, 0.15),
        (-0.18, 0.18, 0.19, 0.15),
        (-0.46, 0.15, 0.16, 0.16),
        (-0.60, 0.08, 0.09, 0.18),
        (-0.70, 0.02, 0.03, 0.19),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wd0, yd0) = pair[0];
        let (z1, wb1, wd1, yd1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.0, z0);
        let br0 = Vec3::new(wb0, 0.0, z0);
        let dl0 = Vec3::new(-wd0, yd0, z0);
        let dr0 = Vec3::new(wd0, yd0, z0);
        let bl1 = Vec3::new(-wb1, 0.0, z1);
        let br1 = Vec3::new(wb1, 0.0, z1);
        let dl1 = Vec3::new(-wd1, yd1, z1);
        let dr1 = Vec3::new(wd1, yd1, z1);
        push_quad(br0, br1, dr1, dr0);
        push_quad(bl1, bl0, dl0, dl1);
        push_quad(dl0, dr0, dr1, dl1);
    }
    let (zs, wbs, wds, yds) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.0, zs),
        Vec3::new(wbs, 0.0, zs),
        Vec3::new(wds, yds, zs),
        Vec3::new(-wds, yds, zs),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[2] + 0.72) * 0.74, (1.0 - p[1] * 4.8).clamp(0.0, 1.0)])
        .collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Sleek coastal luxury motor-yacht hull (bow toward `-Z`).
pub(crate) fn yacht_hull_mesh() -> Mesh {
    let slices: [(f32, f32, f32, f32); 5] = [
        (0.42, 0.10, 0.11, 0.11),
        (0.14, 0.11, 0.12, 0.13),
        (-0.14, 0.09, 0.10, 0.14),
        (-0.34, 0.04, 0.05, 0.15),
        (-0.48, 0.005, 0.01, 0.16),
    ];
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let mut push_quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y);
        let base = positions.len() as u32;
        for p in [a, b, c, d] {
            positions.push(p.to_array());
            normals.push(n.to_array());
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    for pair in slices.windows(2) {
        let (z0, wb0, wd0, yd0) = pair[0];
        let (z1, wb1, wd1, yd1) = pair[1];
        let bl0 = Vec3::new(-wb0, 0.0, z0);
        let br0 = Vec3::new(wb0, 0.0, z0);
        let dl0 = Vec3::new(-wd0, yd0, z0);
        let dr0 = Vec3::new(wd0, yd0, z0);
        let bl1 = Vec3::new(-wb1, 0.0, z1);
        let br1 = Vec3::new(wb1, 0.0, z1);
        let dl1 = Vec3::new(-wd1, yd1, z1);
        let dr1 = Vec3::new(wd1, yd1, z1);
        push_quad(br0, br1, dr1, dr0);
        push_quad(bl1, bl0, dl0, dl1);
        push_quad(dl0, dr0, dr1, dl1);
    }
    let (zs, wbs, wds, yds) = slices[0];
    push_quad(
        Vec3::new(-wbs, 0.0, zs),
        Vec3::new(wbs, 0.0, zs),
        Vec3::new(wds, yds, zs),
        Vec3::new(-wds, yds, zs),
    );
    let uvs: Vec<[f32; 2]> = positions
        .iter()
        .map(|p| [(p[2] + 0.50) * 1.05, (1.0 - p[1] * 5.2).clamp(0.0, 1.0)])
        .collect();
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
