//! Real size of a `.glb`, measured once when it is registered, so that every
//! model fills the size the game gives to its kind whatever its own units are.

use bevy::prelude::*;
use serde_json::Value;

/// Flat square under our own sites that only carries their baked shadow: not
/// part of the body, and wider than it.
const SHADOW_MATERIAL: &str = "Ground";

/// Brings a model to 1 unit, standing on Y = 0 and centred on the other axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ModelFit {
    scale: f32,
    offset: Vec3,
}

impl Default for ModelFit {
    fn default() -> Self {
        Self {
            scale: 1.0,
            offset: Vec3::ZERO,
        }
    }
}

impl ModelFit {
    /// Measures the file: the longest side on the ground becomes 1, or the
    /// height for what stands `upright`. `None` when it is not a readable GLB.
    pub(crate) fn measure(glb: &[u8], upright: bool) -> Option<Self> {
        let (min, max) = bounds(glb)?;
        let size = max - min;
        let side = if upright { size.y } else { size.x.max(size.z) };
        (side.is_finite() && side > 1e-6).then(|| {
            let scale = side.recip();
            let centre = min.midpoint(max);
            Self {
                scale,
                offset: -Vec3::new(centre.x, min.y, centre.z) * scale,
            }
        })
    }

    /// A point given in the units of the file.
    pub(crate) fn point(&self, point: Vec3) -> Vec3 {
        point * self.scale + self.offset
    }

    /// Transform of the scene, turned by `rotation` and stretched by `stretch`.
    pub(crate) fn transform(&self, rotation: Quat, stretch: Vec3) -> Transform {
        Transform {
            translation: rotation * (self.offset * stretch),
            rotation,
            scale: stretch * self.scale,
        }
    }
}

fn floats<const N: usize>(value: &Value) -> Option<[f32; N]> {
    let list = value.as_array()?;
    let mut out = [0.0; N];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = list.get(i)?.as_f64()? as f32;
    }
    Some(out)
}

fn node_matrix(node: &Value) -> Mat4 {
    if let Some(matrix) = floats::<16>(&node["matrix"]) {
        return Mat4::from_cols_array(&matrix);
    }
    Mat4::from_scale_rotation_translation(
        floats(&node["scale"]).map_or(Vec3::ONE, Vec3::from_array),
        floats(&node["rotation"]).map_or(Quat::IDENTITY, Quat::from_array),
        floats(&node["translation"]).map_or(Vec3::ZERO, Vec3::from_array),
    )
}

/// Box around the first scene, from the limits glTF requires for positions.
fn bounds(glb: &[u8]) -> Option<(Vec3, Vec3)> {
    if glb.get(..4)? != b"glTF" {
        return None;
    }
    let length = u32::from_le_bytes(glb.get(12..16)?.try_into().ok()?) as usize;
    let doc: Value = serde_json::from_slice(glb.get(20..20usize.checked_add(length)?)?).ok()?;
    let indices = |value: &Value| -> Vec<usize> {
        let list = value.as_array().into_iter().flatten();
        list.filter_map(Value::as_u64).map(|i| i as usize).collect()
    };
    let (mut min, mut max) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    let mut pending: Vec<(usize, Mat4)> = indices(&doc["scenes"][0]["nodes"])
        .into_iter()
        .map(|node| (node, Mat4::IDENTITY))
        .collect();
    // A node has one parent: more visits than nodes mean a broken file.
    let mut left = doc["nodes"].as_array()?.len();
    while let Some((index, parent)) = pending.pop() {
        left = left.checked_sub(1)?;
        let node = &doc["nodes"][index];
        let matrix = parent * node_matrix(node);
        pending.extend(indices(&node["children"]).into_iter().map(|n| (n, matrix)));
        let Some(mesh) = node["mesh"].as_u64() else {
            continue;
        };
        let parts = doc["meshes"][mesh as usize]["primitives"].as_array();
        for part in parts.into_iter().flatten() {
            let material = part["material"].as_u64().unwrap_or(u64::MAX) as usize;
            if doc["materials"][material]["name"] == SHADOW_MATERIAL {
                continue;
            }
            let positions = part["attributes"]["POSITION"].as_u64()? as usize;
            let accessor = &doc["accessors"][positions];
            let low = Vec3::from_array(floats(&accessor["min"])?);
            let high = Vec3::from_array(floats(&accessor["max"])?);
            for corner in 0..8 {
                let pick = |axis: usize| corner >> axis & 1 == 1;
                let point = Vec3::select(BVec3::new(pick(0), pick(1), pick(2)), high, low);
                let point = matrix.transform_point3(point);
                (min, max) = (min.min(point), max.max(point));
            }
        }
    }
    min.is_finite().then_some((min, max))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The same file with every scene root moved and scaled.
    pub(crate) fn resized(glb: &[u8], scale: f32, shift: [f32; 3]) -> Vec<u8> {
        let length = u32::from_le_bytes(glb[12..16].try_into().unwrap()) as usize;
        let mut doc: Value = serde_json::from_slice(&glb[20..20 + length]).unwrap();
        let roots = doc["scenes"][0]["nodes"].clone();
        let nodes = doc["nodes"].as_array_mut().unwrap();
        let root = nodes.len();
        nodes.push(serde_json::json!({
            "children": roots, "scale": [scale, scale, scale], "translation": shift,
        }));
        doc["scenes"][0]["nodes"] = serde_json::json!([root]);
        let json = serde_json::to_vec(&doc).unwrap();
        let mut out = glb[..12].to_vec();
        out.extend((json.len() as u32).to_le_bytes());
        out.extend(b"JSON");
        out.extend(json);
        out
    }

    /// Box of the file once fitted.
    pub(crate) fn fitted_bounds(glb: &[u8], fit: ModelFit) -> (Vec3, Vec3) {
        let (min, max) = bounds(glb).unwrap();
        (fit.point(min), fit.point(max))
    }

    #[test]
    fn unreadable_files_are_not_measured() {
        assert_eq!(ModelFit::measure(b"", false), None);
        assert_eq!(
            ModelFit::measure(b"glTF but not really a file", false),
            None
        );
    }

    #[test]
    fn a_turned_model_still_stands_on_the_ground_and_in_the_middle() {
        let glb = include_bytes!("../assets/models/fishing_boat.glb");
        let fit = ModelFit::measure(&resized(glb, 2.0, [5.0, -3.0, 1.0]), false).unwrap();
        let (min, max) = bounds(&resized(glb, 2.0, [5.0, -3.0, 1.0])).unwrap();
        let turn = Quat::from_rotation_y(std::f32::consts::PI);
        let placed = fit.transform(turn, Vec3::ONE);
        let middle = placed.transform_point(min.midpoint(max));
        assert!(middle.x.abs() < 1e-4 && middle.z.abs() < 1e-4, "{middle}");
        assert!(placed.transform_point(min).y.abs() < 1e-4);
    }
}
