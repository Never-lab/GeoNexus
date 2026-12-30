#!/usr/bin/env python3
"""Bring the Blender vehicles (tank, fighter, frigate, cruise ship, cargo ship,
soldier) to the shared model standard: front towards -Z, longest side 0.98, base at Y=0,
muted paint without clearcoat, and an `IdPanel` material that the game recolours
for friend or foe. Geometry and textures of the source files are untouched.

Usage: python tools/standardize_models.py
"""

import math

from asset_kit import AUTHORING, EMBEDDED, hex_linear, muted, read_glb, write_glb

SIDE = 0.98
# slot -> (node on the front of the vehicle, None if it already faces -Z, materials that show the faction)
MODELS = {
    "tank": ("Tank_MainCannon", ("Tank_Tactical_Amber", "Tank_ERA_Dark")),
    "fighter": ("F35_Radome", ("F35_RAM_LightTrim",)),
    "frigate": ("Frigate_BowTurret", ()),
    "cruise_ship": ("Cruise_BridgeWing", ()),
    "cargo_ship": (None, ()),
    "soldier": ("Soldier_TacticalRifle", ("Sol_BrassPatch", "Sol_FAST_Helmet")),
}


def to_hex(linear):
    srgb = (12.92 * c if c <= 0.0031308 else 1.055 * c ** (1 / 2.4) - 0.055 for c in linear)
    return "#" + "".join(f"{round(min(1.0, max(0.0, c)) * 255):02X}" for c in srgb)


def bounds(doc, only=None):
    lo, hi = [math.inf] * 3, [-math.inf] * 3
    for node in doc["nodes"]:
        if "mesh" not in node or (only and node["name"] != only):
            continue
        assert "rotation" not in node, node["name"]
        move, grow = node.get("translation", [0, 0, 0]), node.get("scale", [1, 1, 1])
        for prim in doc["meshes"][node["mesh"]]["primitives"]:
            box = doc["accessors"][prim["attributes"]["POSITION"]]
            lo = [min(a, b * g + m) for a, b, g, m in zip(lo, box["min"], grow, move)]
            hi = [max(a, b * g + m) for a, b, g, m in zip(hi, box["max"], grow, move)]
    return lo, hi


def standardize(slot, front, faction):
    doc, binary = read_glb(AUTHORING / slot / f"{slot}_before.glb")
    for material in doc["materials"]:
        pbr = material.setdefault("pbrMetallicRoughness", {})
        alpha = (pbr.get("baseColorFactor") or [1, 1, 1, 1])[3]
        paint = muted(to_hex((pbr.get("baseColorFactor") or [1, 1, 1])[:3]))
        pbr["baseColorFactor"] = [*hex_linear(paint)[:3], alpha]
        pbr["metallicFactor"] = pbr.get("metallicFactor", 1.0) * 0.6
        if "roughnessFactor" in pbr:
            pbr["roughnessFactor"] = max(0.30, pbr["roughnessFactor"])
        material.get("extensions", {}).pop("KHR_materials_clearcoat", None)
        if material["name"] in faction:
            material["name"] = "IdPanel"
    doc["extensionsUsed"] = [e for e in doc["extensionsUsed"] if e != "KHR_materials_clearcoat"]

    lo, hi = bounds(doc)
    scale = SIDE / max(h - l for l, h in zip(lo, hi))
    tip = bounds(doc, front)
    turn = front is not None and tip[0][2] + tip[1][2] > 0  # modelled facing +Z: half a turn around Y
    scene = doc["scenes"][doc.get("scene", 0)]
    doc["nodes"].append({
        "name": "standard", "children": scene["nodes"], "scale": [scale] * 3,
        "rotation": [0, 1, 0, 0] if turn else [0, 0, 0, 1],
        "translation": [0, -lo[1] * scale, 0]})
    scene["nodes"] = [len(doc["nodes"]) - 1]
    target = EMBEDDED / f"{slot}.glb"
    write_glb(target, doc, binary)
    size = [round((h - l) * scale, 2) for l, h in zip(lo, hi)]
    print(f"{slot}: size {size}, turned {turn}, {target.stat().st_size} bytes")


if __name__ == "__main__":
    for name, (nose, panels) in MODELS.items():
        standardize(name, nose, panels)
