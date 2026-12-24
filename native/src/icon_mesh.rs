//! Flat prism meshes for the trade ship/plane icons.
//!
//! The icons were assemblies of cuboids (a rotated cuboid as the ship's
//! "bow" read as a diamond block, the plane as three slabs). A prism
//! extruded from a plan-view outline reads as a ship/plane silhouette from
//! above — the angle the icons are mostly seen from. Outlines must be
//! star-shaped around their centroid (fan triangulation) and are listed
//! counter-clockwise in the XZ plane (x = right, z = aft, so the bow/nose
//! points to -Z, matching `Transform::look_to` forward).

use bevy::{asset::RenderAssetUsages, mesh::Indices, prelude::*};

/// Extrude a plan outline (`(x, z)` points) between `y_bottom` and `y_top`.
pub(crate) fn prism_mesh(plan: &[(f32, f32)], y_bottom: f32, y_top: f32) -> Mesh {
    let centre = plan
        .iter()
        .fold((0.0f32, 0.0f32), |acc, p| (acc.0 + p.0, acc.1 + p.1));
    let centre = (centre.0 / plan.len() as f32, centre.1 / plan.len() as f32);
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();

    let push_tri = |a: [f32; 3],
                    b: [f32; 3],
                    c: [f32; 3],
                    positions: &mut Vec<[f32; 3]>,
                    normals: &mut Vec<[f32; 3]>,
                    indices: &mut Vec<u32>| {
        let (va, vb, vc) = (
            Vec3::from_array(a),
            Vec3::from_array(b),
            Vec3::from_array(c),
        );
        let normal = (vb - va).cross(vc - va).normalize_or_zero();
        let base = positions.len() as u32;
        positions.extend([a, b, c]);
        normals.extend([normal.to_array(); 3]);
        indices.extend([base, base + 1, base + 2]);
    };

    let yslab = |p: (f32, f32), y: f32| [p.0, y, p.1];
    for i in 0..plan.len() {
        let p = plan[i];
        let q = plan[(i + 1) % plan.len()];
        // Top fan: (centre, next, current) faces +Y for CCW-in-XZ outlines.
        push_tri(
            yslab(centre, y_top),
            yslab(q, y_top),
            yslab(p, y_top),
            &mut positions,
            &mut normals,
            &mut indices,
        );
        // Bottom fan, reversed.
        push_tri(
            yslab(centre, y_bottom),
            yslab(p, y_bottom),
            yslab(q, y_bottom),
            &mut positions,
            &mut normals,
            &mut indices,
        );
        // Side quad.
        push_tri(
            yslab(p, y_bottom),
            yslab(q, y_top),
            yslab(q, y_bottom),
            &mut positions,
            &mut normals,
            &mut indices,
        );
        push_tri(
            yslab(p, y_bottom),
            yslab(p, y_top),
            yslab(q, y_top),
            &mut positions,
            &mut normals,
            &mut indices,
        );
    }

    Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prism_has_top_bottom_and_sides() {
        // Square 1x1 outline, height 0.5: 4 edges * 4 tris = 16 tris.
        let mesh = prism_mesh(
            &[(0.5, 0.5), (-0.5, 0.5), (-0.5, -0.5), (0.5, -0.5)],
            0.0,
            0.5,
        );
        let positions = mesh
            .attribute(bevy::mesh::Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap();
        assert_eq!(positions.len(), 48);
        let indices = mesh.indices().unwrap();
        assert_eq!(indices.len(), 48);
    }
}
