#!/usr/bin/env python3
"""Faceted War Room globe (slot `globe`), authored from a CADCraft drawing.

Run from `native/`:
python tools/asset_globe.py plan
python tools/asset_globe.py geometry --label pass1
python tools/asset_globe.py geometry --label pass2
python tools/asset_globe.py geometry --label pass3
python tools/asset_globe.py texture
python tools/asset_globe.py import
"""

from __future__ import annotations

import argparse
import json
import math
import os
import shutil
import struct
from pathlib import Path

from asset_kit import AUTHORING, EMBEDDED, draw_plan, read_dxf, read_glb, render, texture, write_glb

SLOT = "globe"
SUBDIVISIONS = 3
EXPECTED_TRIANGLES = 20 * (4 ** SUBDIVISIONS)
PLAN_RADIUS = 40.0
GAME_RADIUS = 2.0
MATERIALS = {
    "Ocean": {"color": "#E8EEF2", "roughness": 0.58, "metallic": 0.05},
}
PLAN = {
    "SITE": ("white", [("rectang", {"p1": [1, 1], "p2": [99, 99]})]),
    "OUTLINE": ("cyan", [("circle", {"center": [50, 50], "radius": PLAN_RADIUS})]),
    "RADIUS": ("30", [("line", {"points": [[50, 50], [90, 50]]})]),
    "SECTION": ("green", [("circle", {"center": [140, 50], "radius": PLAN_RADIUS})]),
    "SECTION_AXIS": ("30", [("line", {"points": [[100, 50], [180, 50]]})]),
}


def normalize(v):
    length = math.sqrt(sum(x * x for x in v))
    return tuple(x / length for x in v)


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def append(doc, binary, rows, fmt, target, kind, component, bounds=False):
    binary += b"\0" * (-len(binary) % 4)
    raw = b"".join(struct.pack(fmt, *row) for row in rows)
    doc["bufferViews"].append({
        "buffer": 0,
        "byteOffset": len(binary),
        "byteLength": len(raw),
        "target": target,
    })
    binary += raw
    accessor = {
        "bufferView": len(doc["bufferViews"]) - 1,
        "componentType": component,
        "count": len(rows),
        "type": kind,
    }
    if bounds:
        accessor["min"] = [min(row[i] for row in rows) for i in range(len(rows[0]))]
        accessor["max"] = [max(row[i] for row in rows) for i in range(len(rows[0]))]
    doc["accessors"].append(accessor)
    return len(doc["accessors"]) - 1


def accessor(doc, binary, index):
    item = doc["accessors"][index]
    view = doc["bufferViews"][item["bufferView"]]
    width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[item["type"]]
    code = {5121: "B", 5123: "H", 5125: "I", 5126: "f"}[item["componentType"]]
    fmt = f"<{width}{code}"
    stride = view.get("byteStride", struct.calcsize(fmt))
    base = view.get("byteOffset", 0) + item.get("byteOffset", 0)
    return [struct.unpack_from(fmt, binary, base + i * stride) for i in range(item["count"])]


def icosphere(subdivisions):
    t = (1.0 + math.sqrt(5.0)) / 2.0
    vertices = [
        (-1, t, 0), (1, t, 0), (-1, -t, 0), (1, -t, 0),
        (0, -1, t), (0, 1, t), (0, -1, -t), (0, 1, -t),
        (t, 0, -1), (t, 0, 1), (-t, 0, -1), (-t, 0, 1),
    ]
    vertices = [normalize(v) for v in vertices]
    faces = [
        (0, 11, 5), (0, 5, 1), (0, 1, 7), (0, 7, 10), (0, 10, 11),
        (1, 5, 9), (5, 11, 4), (11, 10, 2), (10, 7, 6), (7, 1, 8),
        (3, 9, 4), (3, 4, 2), (3, 2, 6), (3, 6, 8), (3, 8, 9),
        (4, 9, 5), (2, 4, 11), (6, 2, 10), (8, 6, 7), (9, 8, 1),
    ]
    for _ in range(subdivisions):
        cache = {}

        def midpoint(a, b):
            key = tuple(sorted((a, b)))
            if key not in cache:
                cache[key] = len(vertices)
                vertices.append(normalize(tuple((x + y) * 0.5 for x, y in zip(vertices[a], vertices[b]))))
            return cache[key]

        refined = []
        for a, b, c in faces:
            ab, bc, ca = midpoint(a, b), midpoint(b, c), midpoint(c, a)
            refined.extend(((a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)))
        faces = refined
    return vertices, faces


def uv(direction):
    x, y, z = direction
    u = (math.atan2(z, -x) / math.tau) % 1.0
    v = math.acos(max(-1.0, min(1.0, y))) / math.pi
    return [u, v]


def build(plan):
    outline = plan["OUTLINE"][0]
    section = plan["SECTION"][0]
    assert outline["kind"] == section["kind"] == "circle"
    assert abs(outline["radius"] - section["radius"]) < 1e-6
    radius = GAME_RADIUS * outline["radius"] / PLAN_RADIUS
    vertices, faces = icosphere(SUBDIVISIONS)
    positions, normals, uvs, indices = [], [], [], []
    for face in faces:
        a, b, c = (vertices[i] for i in face)
        normal = normalize(cross(sub(b, a), sub(c, a)))
        centroid = tuple((x + y + z) / 3 for x, y, z in zip(a, b, c))
        if sum(x * y for x, y in zip(normal, centroid)) < 0:
            b, c = c, b
            normal = tuple(-x for x in normal)
        triangle_uvs = [uv(v) for v in (a, b, c)]
        us = [item[0] for item in triangle_uvs]
        if max(us) - min(us) > 0.5:
            for item in triangle_uvs:
                if item[0] < 0.5:
                    item[0] += 1.0
        for direction, texcoord in zip((a, b, c), triangle_uvs):
            indices.append(len(positions))
            positions.append(tuple(x * radius for x in direction))
            normals.append(normal)
            uvs.append(texcoord)
    return positions, normals, uvs, indices, radius


def export_globe(path, positions, normals, uvs, indices, radius):
    doc = {
        "asset": {"version": "2.0", "generator": "GeoNexus asset_globe"},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"name": "GlobeFaceted", "mesh": 0}],
        "meshes": [{"name": "GlobeFaceted", "primitives": []}],
        "materials": [{
            "name": "Ocean",
            "pbrMetallicRoughness": {
                "baseColorFactor": [1.0, 1.0, 1.0, 1.0],
                "metallicFactor": 0.05,
                "roughnessFactor": 0.58,
            },
        }],
        "bufferViews": [],
        "accessors": [],
        "extras": {"geoNexusRadius": radius, "geoNexusTriangles": len(indices) // 3},
    }
    binary = bytearray()
    doc["meshes"][0]["primitives"].append({
        "attributes": {
            "POSITION": append(doc, binary, positions, "<3f", 34962, "VEC3", 5126, True),
            "NORMAL": append(doc, binary, normals, "<3f", 34962, "VEC3", 5126),
            "TEXCOORD_0": append(doc, binary, uvs, "<2f", 34962, "VEC2", 5126),
        },
        "indices": append(doc, binary, [(i,) for i in indices], "<I", 34963, "SCALAR", 5125),
        "material": 0,
    })
    write_glb(path, doc, binary)


def validate_globe(path):
    doc, binary = read_glb(path)
    triangles = 0
    radii = []
    for mesh in doc["meshes"]:
        for primitive in mesh["primitives"]:
            attributes = primitive["attributes"]
            assert all(key in attributes for key in ("POSITION", "NORMAL", "TEXCOORD_0"))
            positions = accessor(doc, binary, attributes["POSITION"])
            normals = accessor(doc, binary, attributes["NORMAL"])
            uvs = accessor(doc, binary, attributes["TEXCOORD_0"])
            assert len(positions) == len(normals) == len(uvs)
            indices = [i[0] for i in accessor(doc, binary, primitive["indices"])]
            assert len(indices) % 3 == 0 and max(indices) < len(positions)
            for point, texcoord in zip(positions, uvs):
                assert all(map(math.isfinite, point)) and all(map(math.isfinite, texcoord))
                radii.append(math.sqrt(sum(x * x for x in point)))
            for i in range(0, len(indices), 3):
                face_indices = indices[i:i + 3]
                face_normals = [normals[j] for j in face_indices]
                assert all(math.dist(face_normals[0], n) < 1e-4 for n in face_normals[1:]), "smooth normals found"
                a, b, c = (positions[j] for j in face_indices)
                winding = cross(sub(b, a), sub(c, a))
                assert sum(w * p for w, p in zip(winding, a)) > 0, "inward face found"
                face_us = [uvs[j][0] for j in face_indices]
                assert max(face_us) - min(face_us) < 0.75, "antimeridian UV stretch found"
                for j in face_indices:
                    x, y, z = (value / GAME_RADIUS for value in positions[j])
                    off = abs((uvs[j][0] - uv((x, y, z))[0] + 0.5) % 1.0 - 0.5)
                    assert off < 1e-3 or abs(y) > 0.999, "UVs are not equirectangular"
            triangles += len(indices) // 3
    assert triangles == EXPECTED_TRIANGLES, (triangles, EXPECTED_TRIANGLES)
    assert all(abs(r - GAME_RADIUS) < 1e-3 for r in radii), (min(radii), max(radii))
    for key in ("buffers", "images"):
        for item in doc.get(key, []):
            assert "uri" not in item, f"external {key}"
    return {
        "file": Path(path).name,
        "triangles": triangles,
        "vertices": len(radii),
        "materials": len(doc.get("materials", [])),
        "bytes": Path(path).stat().st_size,
        "radius": round(sum(radii) / len(radii), 5),
    }


def main():
    parser = argparse.ArgumentParser(description="GeoNexus faceted globe asset pipeline")
    parser.add_argument("phase", choices=["plan", "geometry", "texture", "import"])
    parser.add_argument("--label", default="pass3")
    args = parser.parse_args()
    out = AUTHORING / SLOT
    dxf = out / f"{SLOT}_site_plan.dxf"
    raw = out / f"{SLOT}_untextured.glb"
    final = out / f"{SLOT}_texturecraft.glb"
    if args.phase == "plan":
        draw_plan(SLOT, "GEONEXUS - GLOBO FACETTATO", PLAN)
        print({k: len(v) for k, v in read_dxf(dxf).items()})
    elif args.phase == "geometry":
        positions, normals, uvs, indices, radius = build(read_dxf(dxf))
        export_globe(raw, positions, normals, uvs, indices, radius)
        print(json.dumps(validate_globe(raw)))
        render(SLOT, raw, MATERIALS, args.label, views=((35, 28), (215, 28)))
    elif args.phase == "texture":
        texture(SLOT, MATERIALS)  # look-dev only, see the import phase
    else:
        # The engine takes just the mesh and draws it with water.wgsl. TextureCraft
        # squeezes U into 0..0.51 because the antimeridian faces go past 1, which
        # stretched the coast mask over the ocean: ship the mesh with the real UVs.
        print(json.dumps(validate_globe(raw)))
        target = EMBEDDED / f"{SLOT}.glb"
        backup = out / f"{SLOT}_before.glb"
        if target.is_file() and not backup.exists():
            shutil.copyfile(target, backup)
        os.makedirs(EMBEDDED, exist_ok=True)
        shutil.copyfile(raw, target)
        print(f"imported {target}")


if __name__ == "__main__":
    main()
