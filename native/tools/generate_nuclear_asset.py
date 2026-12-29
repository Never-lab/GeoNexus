#!/usr/bin/env python3
"""Generate GeoNexus' original nuclear.glb without third-party dependencies.

The layout follows native/assets/authoring/nuclear/nuclear_site_plan.dxf,
authored in CADCraft. The generated glTF is Y-up, grounded at y=0 and fits a
1x1 site so it can be used directly through the existing Blender override slot.
"""

from __future__ import annotations

import argparse
import json
import math
import struct
import zlib
from pathlib import Path

TAU = math.tau
MAX_TRIANGLES = 3800


def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def mul(a, value):
    return tuple(x * value for x in a)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return (
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    )


def normalize(v):
    length = math.sqrt(max(dot(v, v), 1e-20))
    return tuple(x / length for x in v)


def srgb_channel(value):
    return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4


MATERIALS = {
    "Concrete": {"color": (0.76, 0.77, 0.73), "roughness": 0.82, "metallic": 0.03},
    "ConcreteDark": {"color": (0.29, 0.33, 0.35), "roughness": 0.88, "metallic": 0.05},
    "Interior": {"color": (0.10, 0.13, 0.15), "roughness": 0.95, "metallic": 0.0},
    "Steel": {"color": (0.53, 0.65, 0.70), "roughness": 0.32, "metallic": 0.72},
    "Roof": {"color": (0.20, 0.29, 0.34), "roughness": 0.44, "metallic": 0.55},
    "Glass": {"color": (0.10, 0.34, 0.43), "roughness": 0.16, "metallic": 0.64},
    "Asphalt": {"color": (0.12, 0.15, 0.17), "roughness": 0.96, "metallic": 0.0},
    "Safety": {"color": (0.82, 0.48, 0.12), "roughness": 0.48, "metallic": 0.18},
    "Beacon": {
        "color": (0.95, 0.12, 0.06),
        "roughness": 0.28,
        "metallic": 0.1,
        "emissive": (0.8, 0.035, 0.01),
    },
    "Light": {
        "color": (0.28, 0.86, 0.92),
        "roughness": 0.24,
        "metallic": 0.2,
        "emissive": (0.08, 0.65, 0.75),
    },
}


class Model:
    def __init__(self):
        self.parts = {
            name: {"positions": [], "normals": [], "indices": []}
            for name in MATERIALS
        }

    def vertex(self, material, position, normal):
        part = self.parts[material]
        index = len(part["positions"])
        part["positions"].append(tuple(float(v) for v in position))
        part["normals"].append(tuple(float(v) for v in normal))
        return index

    def face(self, material, points, normal=None):
        normal = normalize(normal or cross(sub(points[1], points[0]), sub(points[2], points[0])))
        start = [self.vertex(material, p, normal) for p in points]
        part = self.parts[material]
        for i in range(1, len(start) - 1):
            part["indices"].extend((start[0], start[i], start[i + 1]))

    def quad(self, material, vertices):
        part = self.parts[material]
        part["indices"].extend((vertices[0], vertices[1], vertices[2]))
        part["indices"].extend((vertices[0], vertices[2], vertices[3]))

    def box(self, material, center, size):
        x, y, z = center
        sx, sy, sz = (v * 0.5 for v in size)
        x0, x1, y0, y1, z0, z1 = x - sx, x + sx, y, y + sy, z - sz, z + sz
        faces = [
            ([(x0, y0, z1), (x1, y0, z1), (x1, y1, z1), (x0, y1, z1)], (0, 0, 1)),
            ([(x1, y0, z0), (x0, y0, z0), (x0, y1, z0), (x1, y1, z0)], (0, 0, -1)),
            ([(x1, y0, z1), (x1, y0, z0), (x1, y1, z0), (x1, y1, z1)], (1, 0, 0)),
            ([(x0, y0, z0), (x0, y0, z1), (x0, y1, z1), (x0, y1, z0)], (-1, 0, 0)),
            ([(x0, y1, z1), (x1, y1, z1), (x1, y1, z0), (x0, y1, z0)], (0, 1, 0)),
            ([(x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)], (0, -1, 0)),
        ]
        for points, normal in faces:
            self.face(material, points, normal)

    def cylinder(self, material, center, radius, height, segments=16, caps=True):
        x, y, z = center
        lower, upper = [], []
        for i in range(segments):
            angle = TAU * i / segments
            normal = (math.cos(angle), 0.0, math.sin(angle))
            lower.append(self.vertex(material, (x + radius * normal[0], y, z + radius * normal[2]), normal))
            upper.append(self.vertex(material, (x + radius * normal[0], y + height, z + radius * normal[2]), normal))
        for i in range(segments):
            j = (i + 1) % segments
            self.quad(material, (lower[i], upper[i], upper[j], lower[j]))
        if caps:
            top = self.vertex(material, (x, y + height, z), (0, 1, 0))
            bottom = self.vertex(material, (x, y, z), (0, -1, 0))
            top_ring, bottom_ring = [], []
            for i in range(segments):
                angle = TAU * i / segments
                px, pz = x + radius * math.cos(angle), z + radius * math.sin(angle)
                top_ring.append(self.vertex(material, (px, y + height, pz), (0, 1, 0)))
                bottom_ring.append(self.vertex(material, (px, y, pz), (0, -1, 0)))
            part = self.parts[material]
            for i in range(segments):
                j = (i + 1) % segments
                part["indices"].extend((top, top_ring[j], top_ring[i]))
                part["indices"].extend((bottom, bottom_ring[i], bottom_ring[j]))

    def tube(self, material, start, end, radius, segments=8):
        axis = normalize(sub(end, start))
        reference = (0, 1, 0) if abs(axis[1]) < 0.9 else (1, 0, 0)
        u = normalize(cross(axis, reference))
        v = cross(axis, u)
        rings = []
        for point in (start, end):
            ring = []
            for i in range(segments):
                angle = TAU * i / segments
                normal = normalize(add(mul(u, math.cos(angle)), mul(v, math.sin(angle))))
                ring.append(self.vertex(material, add(point, mul(normal, radius)), normal))
            rings.append(ring)
        for i in range(segments):
            j = (i + 1) % segments
            self.quad(material, (rings[0][i], rings[1][i], rings[1][j], rings[0][j]))

    def dome(self, material, center, radius, height, segments=24, rings=5):
        x, y, z = center
        grid = []
        for j in range(rings):
            phi = (math.pi * 0.5) * j / rings
            ring_radius = radius * math.cos(phi)
            py = y + height * math.sin(phi)
            ring = []
            for i in range(segments):
                angle = TAU * i / segments
                normal = normalize((
                    math.cos(angle) * math.cos(phi) / radius,
                    math.sin(phi) / height,
                    math.sin(angle) * math.cos(phi) / radius,
                ))
                ring.append(self.vertex(material, (
                    x + ring_radius * math.cos(angle), py, z + ring_radius * math.sin(angle)
                ), normal))
            grid.append(ring)
        for j in range(rings - 1):
            for i in range(segments):
                k = (i + 1) % segments
                self.quad(material, (grid[j][i], grid[j + 1][i], grid[j + 1][k], grid[j][k]))
        apex = self.vertex(material, (x, y + height, z), (0, 1, 0))
        part = self.parts[material]
        for i in range(segments):
            j = (i + 1) % segments
            part["indices"].extend((grid[-1][i], apex, grid[-1][j]))

    def cooling_tower(self, x, z, radius, height):
        base_y = 0.065
        segments = 40
        rings = 12
        throat = 0.56
        waist_factor = 0.60
        curvature = math.sqrt((1.0 / waist_factor) ** 2 - 1.0) / throat

        def radius_at(t):
            return radius * waist_factor * math.sqrt(1.0 + (curvature * (t - throat)) ** 2)

        def derivative_at(t):
            offset = t - throat
            return radius * waist_factor * curvature**2 * offset / math.sqrt(
                1.0 + (curvature * offset) ** 2
            )

        self.cylinder("ConcreteDark", (x, 0.048, z), radius * 1.06, 0.035, segments, caps=False)
        grid = []
        for j in range(rings + 1):
            t = j / rings
            r = radius_at(t)
            dr_dy = derivative_at(t) / height
            ring = []
            for i in range(segments):
                angle = TAU * i / segments
                c, s = math.cos(angle), math.sin(angle)
                normal = normalize((c, -dr_dy, s))
                ring.append(self.vertex("Concrete", (x + r * c, base_y + t * height, z + r * s), normal))
            grid.append(ring)
        for j in range(rings):
            for i in range(segments):
                k = (i + 1) % segments
                self.quad("Concrete", (grid[j][i], grid[j + 1][i], grid[j + 1][k], grid[j][k]))
        top_radius = radius_at(1.0)
        top_y = base_y + height
        inner_radius = top_radius - 0.012
        inner_low_y = top_y - 0.075
        outer_top, inner_top, inner_wall_top, inner_low = [], [], [], []
        outer_lip_low, outer_lip_high = [], []
        for i in range(segments):
            angle = TAU * i / segments
            c, s = math.cos(angle), math.sin(angle)
            outer_top.append(self.vertex("Safety", (x + top_radius * c, top_y, z + top_radius * s), (0, 1, 0)))
            inner_top.append(self.vertex("Safety", (x + inner_radius * c, top_y, z + inner_radius * s), (0, 1, 0)))
            outer_lip_low.append(self.vertex("Safety", (
                x + (top_radius - 0.004) * c, top_y - 0.012, z + (top_radius - 0.004) * s
            ), normalize((c, 0.15, s))))
            outer_lip_high.append(self.vertex("Safety", (
                x + top_radius * c, top_y, z + top_radius * s
            ), normalize((c, 0.35, s))))
            inner_wall_top.append(self.vertex("Interior", (x + inner_radius * c, top_y, z + inner_radius * s), (-c, 0, -s)))
            inner_low.append(self.vertex("Interior", (
                x + (inner_radius - 0.006) * c, inner_low_y, z + (inner_radius - 0.006) * s
            ), (-c, 0, -s)))
        for i in range(segments):
            j = (i + 1) % segments
            self.quad("Safety", (outer_lip_low[i], outer_lip_high[i], outer_lip_high[j], outer_lip_low[j]))
            self.quad("Safety", (outer_top[i], inner_top[i], inner_top[j], outer_top[j]))
            self.quad("Interior", (inner_wall_top[i], inner_low[i], inner_low[j], inner_wall_top[j]))


def build_model():
    model = Model()
    model.box("ConcreteDark", (0, 0, 0), (0.98, 0.035, 0.98))
    model.box("Concrete", (0, 0.035, 0), (0.94, 0.012, 0.94))
    model.box("Asphalt", (0, 0.047, 0.42), (0.90, 0.008, 0.065))
    model.box("Asphalt", (0.005, 0.047, 0.0), (0.06, 0.008, 0.16))

    model.cooling_tower(-0.22, -0.18, 0.16, 0.70)
    model.cooling_tower(0.17, -0.20, 0.14, 0.59)

    model.cylinder("ConcreteDark", (0.18, 0.047, 0.20), 0.152, 0.035, 32)
    model.cylinder("Steel", (0.18, 0.082, 0.20), 0.14, 0.16, 32, caps=False)
    model.dome("Steel", (0.18, 0.242, 0.20), 0.14, 0.115, 32, 6)
    model.cylinder("Safety", (0.18, 0.357, 0.20), 0.018, 0.055, 8)
    model.cylinder("Beacon", (0.18, 0.412, 0.20), 0.013, 0.018, 8)

    model.box("Concrete", (-0.235, 0.05, 0.235), (0.37, 0.12, 0.23))
    roof_y, ridge_y = 0.17, 0.22
    x0, x1, z0, z1, zm = -0.42, -0.05, 0.12, 0.35, 0.235
    model.face("Roof", [(x0, roof_y, z1), (x1, roof_y, z1), (x1, ridge_y, zm), (x0, ridge_y, zm)])
    model.face("Roof", [(x1, roof_y, z0), (x0, roof_y, z0), (x0, ridge_y, zm), (x1, ridge_y, zm)])
    model.face("Roof", [(x0, roof_y, z0), (x0, roof_y, z1), (x0, ridge_y, zm)])
    model.face("Roof", [(x1, roof_y, z1), (x1, roof_y, z0), (x1, ridge_y, zm)])
    for x in (-0.37, -0.29, -0.21, -0.13):
        model.box("Glass", (x, 0.078, 0.352), (0.052, 0.055, 0.006))
    for z in (0.16, 0.235, 0.31):
        model.box("Glass", (-0.422, 0.078, z), (0.006, 0.055, 0.047))
    for x in (-0.34, -0.235, -0.13):
        model.box("Steel", (x, 0.205, 0.235), (0.045, 0.038, 0.04))
    model.box("Light", (-0.235, 0.065, 0.356), (0.11, 0.012, 0.004))

    model.box("Asphalt", (0.40, 0.047, 0.20), (0.12, 0.015, 0.34))
    for z in (0.09, 0.20, 0.31):
        model.box("Steel", (0.40, 0.062, z), (0.075, 0.055, 0.055))
        for x in (0.38, 0.42):
            model.cylinder("Safety", (x, 0.117, z), 0.008, 0.038, 6)
    for z in (0.055, 0.145, 0.255, 0.345):
        model.tube("Steel", (0.345, 0.155, z), (0.455, 0.155, z), 0.004, 6)

    for z in (0.16, 0.23):
        model.tube("Steel", (-0.05, 0.135, z), (0.05, 0.135, z), 0.011, 8)
        model.box("ConcreteDark", (-0.005, 0.048, z), (0.018, 0.075, 0.018))
    return model


def export_glb(model, output):
    binary = bytearray()
    buffer_views, accessors, primitives = [], [], []

    def append_data(data, target):
        while len(binary) % 4:
            binary.append(0)
        offset = len(binary)
        binary.extend(data)
        buffer_views.append({"buffer": 0, "byteOffset": offset, "byteLength": len(data), "target": target})
        return len(buffer_views) - 1

    material_names = []
    for name, part in model.parts.items():
        if not part["indices"]:
            continue
        assert all(0 <= index < len(part["positions"]) for index in part["indices"]), (
            f"Invalid vertex index in material {name}"
        )
        assert all(
            all(math.isfinite(value) for value in normal) and abs(dot(normal, normal) - 1.0) < 1e-5
            for normal in part["normals"]
        ), f"Invalid unit normal in material {name}"
        positions = b"".join(struct.pack("<3f", *p) for p in part["positions"])
        normals = b"".join(struct.pack("<3f", *n) for n in part["normals"])
        indices = b"".join(struct.pack("<I", i) for i in part["indices"])
        position_view = append_data(positions, 34962)
        normal_view = append_data(normals, 34962)
        index_view = append_data(indices, 34963)
        mins = [min(p[i] for p in part["positions"]) for i in range(3)]
        maxs = [max(p[i] for p in part["positions"]) for i in range(3)]
        position_accessor = len(accessors)
        accessors.append({
            "bufferView": position_view, "componentType": 5126,
            "count": len(part["positions"]), "type": "VEC3", "min": mins, "max": maxs,
        })
        normal_accessor = len(accessors)
        accessors.append({
            "bufferView": normal_view, "componentType": 5126,
            "count": len(part["normals"]), "type": "VEC3",
        })
        index_accessor = len(accessors)
        accessors.append({
            "bufferView": index_view, "componentType": 5125,
            "count": len(part["indices"]), "type": "SCALAR",
        })
        primitives.append({
            "attributes": {"POSITION": position_accessor, "NORMAL": normal_accessor},
            "indices": index_accessor, "material": len(material_names), "mode": 4,
        })
        material_names.append(name)

    gltf_materials = []
    for name in material_names:
        source = MATERIALS[name]
        material = {
            "name": name,
            "pbrMetallicRoughness": {
                "baseColorFactor": [*(srgb_channel(c) for c in source["color"]), 1.0],
                "metallicFactor": source["metallic"],
                "roughnessFactor": source["roughness"],
            },
        }
        if "emissive" in source:
            material["emissiveFactor"] = list(source["emissive"])
        gltf_materials.append(material)

    document = {
        "asset": {"version": "2.0", "generator": "GeoNexus AI + CADCraft nuclear concept 01"},
        "scene": 0,
        "scenes": [{"name": "Nuclear Power Plant", "nodes": [0]}],
        "nodes": [{"name": "NuclearPowerPlant", "mesh": 0}],
        "meshes": [{"name": "NuclearPowerPlantMesh", "primitives": primitives}],
        "materials": gltf_materials,
        "bufferViews": buffer_views,
        "accessors": accessors,
        "buffers": [{"byteLength": len(binary)}],
    }
    json_data = json.dumps(document, separators=(",", ":")).encode("utf-8")
    json_data += b" " * ((-len(json_data)) % 4)
    binary += b"\0" * ((-len(binary)) % 4)
    total_length = 12 + 8 + len(json_data) + 8 + len(binary)
    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("wb") as handle:
        handle.write(struct.pack("<4sII", b"glTF", 2, total_length))
        handle.write(struct.pack("<II", len(json_data), 0x4E4F534A))
        handle.write(json_data)
        handle.write(struct.pack("<II", len(binary), 0x004E4942))
        handle.write(binary)
    return document


def validate_glb(path):
    data = path.read_bytes()
    magic, version, total = struct.unpack_from("<4sII", data, 0)
    assert magic == b"glTF" and version == 2 and total == len(data)
    json_length, json_type = struct.unpack_from("<II", data, 12)
    assert json_type == 0x4E4F534A
    document = json.loads(data[20:20 + json_length])
    triangles = sum(
        document["accessors"][primitive["indices"]]["count"] // 3
        for mesh in document["meshes"] for primitive in mesh["primitives"]
    )
    assert triangles <= MAX_TRIANGLES, f"Triangle budget exceeded: {triangles}/{MAX_TRIANGLES}"
    assert all("uri" not in buffer for buffer in document["buffers"])
    positions = [
        document["accessors"][primitive["attributes"]["POSITION"]]
        for mesh in document["meshes"] for primitive in mesh["primitives"]
    ]
    mins = [min(accessor["min"][i] for accessor in positions) for i in range(3)]
    maxs = [max(accessor["max"][i] for accessor in positions) for i in range(3)]
    assert mins[1] >= -0.001 and maxs[1] <= 1.0
    assert all(maxs[i] - mins[i] <= 1.01 for i in range(3))
    return {"triangles": triangles, "materials": len(document["materials"]), "min": mins, "max": maxs}


def write_png(path, width, height, pixels):
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
    rows = b"".join(b"\0" + bytes(pixels[y * width * 3:(y + 1) * width * 3]) for y in range(height))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(rows, 9))
        + chunk(b"IEND", b"")
    )


def render_preview(model, path, size=768, supersample=2):
    output_size = size
    size *= supersample
    camera = (1.30, 1.02, 1.50)
    target = (0.0, 0.30, 0.0)
    forward = normalize(sub(target, camera))
    right = normalize(cross(forward, (0, 1, 0)))
    up = cross(right, forward)
    focal = size * 1.52
    pixels = bytearray(size * size * 3)
    for y in range(size):
        t = y / size
        color = (int(11 + 16 * t), int(18 + 22 * t), int(28 + 25 * t))
        for x in range(size):
            offset = (y * size + x) * 3
            pixels[offset:offset + 3] = bytes(color)
    depth_buffer = [float("inf")] * (size * size)
    triangles = []
    for material, part in model.parts.items():
        positions = part["positions"]
        for i in range(0, len(part["indices"]), 3):
            indices = part["indices"][i:i + 3]
            world = [positions[j] for j in indices]
            normals = [part["normals"][j] for j in indices]
            projected = []
            depths = []
            for point in world:
                relative = sub(point, camera)
                depth = dot(relative, forward)
                projected.append((
                    size * 0.5 + focal * dot(relative, right) / depth,
                    size * 0.53 - focal * dot(relative, up) / depth,
                ))
                depths.append(depth)
            triangles.append((material, normals, projected, depths))

    light = normalize((-0.45, 0.85, 0.35))
    rim_light = normalize((0.7, 0.2, -0.6))
    fill_light = normalize((0.4, 0.25, 0.8))
    half_vector = normalize(add(light, normalize(sub(camera, target))))
    for material, normals, projected, depths in triangles:
        min_x = max(0, int(min(p[0] for p in projected)))
        max_x = min(size - 1, int(max(p[0] for p in projected)) + 1)
        min_y = max(0, int(min(p[1] for p in projected)))
        max_y = min(size - 1, int(max(p[1] for p in projected)) + 1)
        if min_x > max_x or min_y > max_y:
            continue
        (ax, ay), (bx, by), (cx, cy) = projected
        denominator = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        if abs(denominator) < 1e-8:
            continue
        source = MATERIALS[material]
        base = source["color"]
        roughness = source["roughness"]
        specular_power = 10.0 + 42.0 * (1.0 - roughness)
        specular_strength = 0.26 * (1.0 - roughness)
        emissive = "emissive" in source
        for py in range(min_y, max_y + 1):
            for px in range(min_x, max_x + 1):
                w0 = ((by - cy) * (px + 0.5 - cx) + (cx - bx) * (py + 0.5 - cy)) / denominator
                w1 = ((cy - ay) * (px + 0.5 - cx) + (ax - cx) * (py + 0.5 - cy)) / denominator
                w2 = 1.0 - w0 - w1
                if w0 < -1e-6 or w1 < -1e-6 or w2 < -1e-6:
                    continue
                depth = w0 * depths[0] + w1 * depths[1] + w2 * depths[2]
                index = py * size + px
                if depth >= depth_buffer[index]:
                    continue
                depth_buffer[index] = depth
                normal = normalize(tuple(
                    w0 * normals[0][axis] + w1 * normals[1][axis] + w2 * normals[2][axis]
                    for axis in range(3)
                ))
                diffuse = max(0.0, dot(normal, light))
                rim = max(0.0, dot(normal, rim_light))
                fill = max(0.0, dot(normal, fill_light))
                brightness = min(1.30, 0.32 + 0.56 * diffuse + 0.10 * rim + 0.12 * fill)
                specular = max(0.0, dot(normal, half_vector)) ** specular_power * specular_strength
                color = tuple(
                    min(255, int(255 * max(0.0, c * brightness + specular) ** (1 / 1.10)))
                    for c in base
                )
                if emissive:
                    color = tuple(min(255, int(c * 1.20 + 20)) for c in color)
                offset = index * 3
                pixels[offset:offset + 3] = bytes(color)

    if supersample > 1:
        resolved = bytearray(output_size * output_size * 3)
        samples = supersample * supersample
        for y in range(output_size):
            for x in range(output_size):
                destination = (y * output_size + x) * 3
                for channel in range(3):
                    value = 0
                    for dy in range(supersample):
                        for dx in range(supersample):
                            source = ((y * supersample + dy) * size + x * supersample + dx) * 3
                            value += pixels[source + channel]
                    resolved[destination + channel] = value // samples
        pixels = resolved
    write_png(path, output_size, output_size, pixels)


def main():
    native_dir = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=native_dir / "models" / "nuclear.glb")
    parser.add_argument("--preview", type=Path, default=native_dir / "assets" / "authoring" / "nuclear" / "nuclear_preview.png")
    args = parser.parse_args()
    model = build_model()
    export_glb(model, args.output)
    stats = validate_glb(args.output)
    render_preview(model, args.preview)
    print(json.dumps({
        "asset": str(args.output), "preview": str(args.preview),
        "bytes": args.output.stat().st_size, **stats,
    }, indent=2))


if __name__ == "__main__":
    main()
