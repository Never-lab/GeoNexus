#!/usr/bin/env python3
"""Shared toolkit for GeoNexus original 3D assets (standard library only).

Every asset follows the pipeline in AGENTS.md:
CAD plan (CADCraft) -> Python geometry read from the DXF -> three cleanup
passes -> textures (TextureCraft) -> import into the game.

Plan convention: 100x100 drawing units, x to the right and y up; it maps to a
1x1 glTF site, Y-up, grounded at y=0, with plan "up" pointing to -Z.
"""

from __future__ import annotations

import argparse
import base64
import json
import math
import os
import queue
import shutil
import struct
import subprocess
import threading
import time
from pathlib import Path

TAU = math.tau
NATIVE = Path(__file__).resolve().parents[1]
AUTHORING = NATIVE / "assets" / "authoring"
EMBEDDED = NATIVE / "src" / "assets" / "models"


# --- vectors ---------------------------------------------------------------

def add(a, b):
    return tuple(x + y for x, y in zip(a, b))


def sub(a, b):
    return tuple(x - y for x, y in zip(a, b))


def mul(a, k):
    return tuple(x * k for x in a)


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def normalize(v):
    length = math.sqrt(max(dot(v, v), 1e-20))
    return tuple(x / length for x in v)


def lerp(a, b, t):
    return a + (b - a) * t


def smoothstep(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3.0 - 2.0 * t)


def polyline_at(points, y):
    """x of a plan contour at height y (points sorted or not, linear)."""
    pts = sorted(points, key=lambda p: p[1])
    if y <= pts[0][1]:
        return pts[0][0]
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if y <= y1:
            return lerp(x0, x1, (y - y0) / max(y1 - y0, 1e-9))
    return pts[-1][0]


def chaikin(points, passes=2, closed=False):
    """Round the corners of a plan polyline."""
    for _ in range(passes):
        pairs = list(zip(points, points[1:] + points[:1] if closed else points[1:]))
        cut = [tuple(lerp(a, b, t) for a, b in zip(p, q)) for p, q in pairs for t in (0.25, 0.75)]
        points = cut if closed else [points[0], *cut, points[-1]]
    return points


# --- DXF -------------------------------------------------------------------

def read_dxf(path):
    """Model-space LWPOLYLINE, CIRCLE, ARC and LINE entities grouped by layer."""
    lines = Path(path).read_text(encoding="utf-8", errors="replace").splitlines()
    pairs = [(int(lines[i]), lines[i + 1].strip()) for i in range(0, len(lines) - 1, 2)]
    start = next(i for i, p in enumerate(pairs) if p == (2, "ENTITIES"))
    layers, current = {}, None

    def flush(entity):
        if entity is None:
            return
        kind, codes = entity
        get = lambda code: float(next(v for c, v in codes if c == code))
        layer = next((v for c, v in codes if c == 8), "0")
        if kind == "LWPOLYLINE":
            xs = [float(v) for c, v in codes if c == 10]
            ys = [float(v) for c, v in codes if c == 20]
            item = {"kind": "poly", "points": list(zip(xs, ys))}
        elif kind == "CIRCLE":
            item = {"kind": "circle", "center": (get(10), get(20)), "radius": get(40)}
        elif kind == "ARC":
            item = {"kind": "arc", "center": (get(10), get(20)), "radius": get(40),
                    "start": get(50), "end": get(51)}
        elif kind == "LINE":
            item = {"kind": "line", "points": [(get(10), get(20)), (get(11), get(21))]}
        else:
            return
        layers.setdefault(layer, []).append(item)

    for code, value in pairs[start + 1:]:
        if code == 0:
            flush(current)
            if value == "ENDSEC":
                break
            current = (value, [])
        elif current is not None:
            current[1].append((code, value))
    return layers


def rect(item):
    """Plan rectangle -> (cx, cz, sx, sz) in glTF site units."""
    xs, ys = [p[0] for p in item["points"]], [p[1] for p in item["points"]]
    x, z = site(((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2))
    return x, z, (max(xs) - min(xs)) / 100, (max(ys) - min(ys)) / 100


def site(point):
    return (point[0] - 50) / 100, (50 - point[1]) / 100


# --- geometry --------------------------------------------------------------

class Model:
    def __init__(self, materials):
        self.materials = materials
        self.parts = {n: {"positions": [], "normals": [], "indices": []} for n in materials}

    def vertex(self, material, position, normal):
        part = self.parts[material]
        part["positions"].append(tuple(map(float, position)))
        part["normals"].append(normalize(normal))
        return len(part["positions"]) - 1

    def tri(self, material, a, b, c):
        """Indexed triangle, wound to agree with its vertex normals."""
        part = self.parts[material]
        p, n = part["positions"], part["normals"]
        face = cross(sub(p[b], p[a]), sub(p[c], p[a]))
        if dot(face, face) < 1e-16:
            return
        if dot(face, add(add(n[a], n[b]), n[c])) < 0:
            b, c = c, b
        part["indices"].extend((a, b, c))

    def quad(self, material, a, b, c, d):
        self.tri(material, a, b, c)
        self.tri(material, a, c, d)

    def face(self, material, points, normal):
        v = [self.vertex(material, p, normal) for p in points]
        for i in range(1, len(v) - 1):
            self.tri(material, v[0], v[i], v[i + 1])

    def grid(self, material, rows, normals=None):
        """Smooth surface from rows of points. Normals: given, or oriented +Y."""
        nr, nc = len(rows), len(rows[0])
        ids = []
        for r in range(nr):
            line = []
            for c in range(nc):
                if normals:
                    n = normals[r][c]
                else:
                    du = sub(rows[r][min(c + 1, nc - 1)], rows[r][max(c - 1, 0)])
                    dv = sub(rows[min(r + 1, nr - 1)][c], rows[max(r - 1, 0)][c])
                    n = cross(du, dv)
                    n = mul(n, -1) if n[1] < 0 else n
                line.append(self.vertex(material, rows[r][c], n))
            ids.append(line)
        for r in range(nr - 1):
            for c in range(nc - 1):
                self.quad(material, ids[r][c], ids[r][c + 1], ids[r + 1][c + 1], ids[r + 1][c])

    def box(self, material, center, size, bevel=0.0, bottom=False):
        """Box standing on center.y; `bevel` chamfers the top edges."""
        x, y, z = center
        hx, h, hz = size[0] / 2, size[1], size[2] / 2
        ix, iz, yb = hx - bevel, hz - bevel, y + h - bevel
        low = [(x - hx, z - hz), (x + hx, z - hz), (x + hx, z + hz), (x - hx, z + hz)]
        top = [(x - ix, z - iz), (x + ix, z - iz), (x + ix, z + iz), (x - ix, z + iz)]
        for i, n in enumerate([(0, 0, -1), (1, 0, 0), (0, 0, 1), (-1, 0, 0)]):
            j = (i + 1) % 4
            (ax, az), (bx, bz) = low[i], low[j]
            self.face(material, [(ax, y, az), (bx, y, bz), (bx, yb, bz), (ax, yb, az)], n)
            if bevel:
                (cx, cz), (dx, dz) = top[i], top[j]
                self.face(material, [(ax, yb, az), (bx, yb, bz), (dx, y + h, dz), (cx, y + h, cz)],
                          (n[0], 1, n[2]))
        self.face(material, [(px, y + h, pz) for px, pz in top], (0, 1, 0))
        if bottom:
            self.face(material, [(px, y, pz) for px, pz in low], (0, -1, 0))

    def lathe(self, material, origin, axis, profile, segments=20, cap_start=False, cap_end=False):
        """Smooth surface of revolution. profile: [(distance along axis, radius)]."""
        axis = normalize(axis)
        u = normalize(cross(axis, (0, 1, 0) if abs(axis[1]) < 0.9 else (1, 0, 0)))
        v = cross(axis, u)
        dirs = [add(mul(u, math.cos(TAU * i / segments)), mul(v, math.sin(TAU * i / segments)))
                for i in range(segments)]
        rings = []
        for k, (t, r) in enumerate(profile):
            t0, r0 = profile[max(k - 1, 0)]
            t1, r1 = profile[min(k + 1, len(profile) - 1)]
            center = add(origin, mul(axis, t))
            rings.append([self.vertex(material, add(center, mul(d, r)),
                                      add(mul(d, t1 - t0), mul(axis, r0 - r1))) for d in dirs])
        for a, b in zip(rings, rings[1:]):
            for i in range(segments):
                j = (i + 1) % segments
                self.quad(material, a[i], a[j], b[j], b[i])
        for wanted, (t, r), sign in ((cap_start, profile[0], -1), (cap_end, profile[-1], 1)):
            if wanted:
                center = add(origin, mul(axis, t))
                self.face(material, [add(center, mul(d, r)) for d in dirs], mul(axis, sign))

    def tube(self, material, start, end, radius, segments=8):
        length = math.dist(start, end)
        self.lathe(material, start, sub(end, start), [(0, radius), (length, radius)], segments)

    def hard_lathe(self, material, origin, profile, segments, cap_end=False):
        """Vertical lathe with sharp edges: every segment keeps its own normals."""
        for k, pair in enumerate(zip(profile, profile[1:])):
            self.lathe(material, origin, (0, 1, 0), list(pair), segments,
                       cap_end=cap_end and k == len(profile) - 2)

    def slab(self, material, outline, y0, y1):
        """Extruded counter-clockwise plan polygon [(x, z)], without the bottom face."""
        self.face(material, [(x, y1, z) for x, z in outline], (0, 1, 0))
        for (ax, az), (bx, bz) in zip(outline, outline[1:] + outline[:1]):
            self.face(material, [(ax, y0, az), (bx, y0, bz), (bx, y1, bz), (ax, y1, az)],
                      (az - bz, 0, bx - ax))

    def beam(self, material, start, end, width, height):
        """Closed box along start -> end (bottom centre line), at any slope."""
        along = normalize(sub(end, start))
        side = normalize(cross(along, (0, 1, 0)))
        up = cross(side, along)
        corners = [mul(side, -width / 2), mul(side, width / 2),
                   add(mul(side, width / 2), mul(up, height)), add(mul(side, -width / 2), mul(up, height))]
        for i, n in enumerate((mul(up, -1), side, up, mul(side, -1))):
            c, d = corners[i], corners[(i + 1) % 4]
            self.face(material, [add(start, c), add(start, d), add(end, d), add(end, c)], n)
        self.face(material, [add(start, c) for c in corners], mul(along, -1))
        self.face(material, [add(end, c) for c in corners], along)

    def wing(self, material, root, tip, thickness, tip_thickness, up=(0, 1, 0)):
        """Tapered lens-section wing. root/tip: (leading edge, trailing edge) points."""
        rings = []
        for (lead, trail), t in ((root, thickness), (tip, tip_thickness)):
            mid = tuple(lerp(a, b, 0.38) for a, b in zip(lead, trail))
            rings.append([lead, add(mid, mul(up, t / 2)), trail, sub(mid, mul(up, t / 2))])
        a, b = rings
        for i, sign in ((0, 1), (1, 1), (2, -1), (3, -1)):
            j = (i + 1) % 4
            n = cross(sub(a[j], a[i]), sub(b[i], a[i]))
            n = n if dot(n, up) * sign > 0 else mul(n, -1)
            self.face(material, [a[i], a[j], b[j], b[i]], n)
        n = cross(sub(b[1], b[0]), sub(b[2], b[0]))
        self.face(material, b, n if dot(n, sub(b[0], a[0])) > 0 else mul(n, -1))

    def triangles(self):
        return sum(len(p["indices"]) // 3 for p in self.parts.values())


# --- GLB -------------------------------------------------------------------

def srgb_to_linear(v):
    return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4


def hex_linear(color):
    return [srgb_to_linear(int(color[i:i + 2], 16) / 255) for i in (1, 3, 5)]


def read_glb(path):
    data = Path(path).read_bytes()
    magic, version, total = struct.unpack_from("<4sII", data, 0)
    assert magic == b"glTF" and version == 2 and total == len(data), f"Bad GLB: {path}"
    size = struct.unpack_from("<I", data, 12)[0]
    return json.loads(data[20:20 + size]), bytearray(data[28 + size:])


def write_glb(path, doc, binary):
    binary += b"\0" * (-len(binary) % 4)
    doc["buffers"] = [{"byteLength": len(binary)}]
    head = json.dumps(doc, separators=(",", ":")).encode()
    head += b" " * (-len(head) % 4)
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    Path(path).write_bytes(
        struct.pack("<4sII", b"glTF", 2, 28 + len(head) + len(binary))
        + struct.pack("<II", len(head), 0x4E4F534A) + head
        + struct.pack("<II", len(binary), 0x004E4942) + bytes(binary))


def _append(doc, binary, rows, fmt, target, kind, component, bounds=False):
    binary += b"\0" * (-len(binary) % 4)
    raw = b"".join(struct.pack(fmt, *row) for row in rows)
    doc["bufferViews"].append({"buffer": 0, "byteOffset": len(binary), "byteLength": len(raw),
                               "target": target})
    binary += raw
    accessor = {"bufferView": len(doc["bufferViews"]) - 1, "componentType": component,
                "count": len(rows), "type": kind}
    if bounds:
        accessor["min"] = [min(r[i] for r in rows) for i in range(len(rows[0]))]
        accessor["max"] = [max(r[i] for r in rows) for i in range(len(rows[0]))]
    doc["accessors"].append(accessor)
    return len(doc["accessors"]) - 1


def export_glb(model, path, name):
    doc = {"asset": {"version": "2.0", "generator": "GeoNexus asset_kit"}, "scene": 0,
           "scenes": [{"nodes": [0]}], "nodes": [{"name": name, "mesh": 0}],
           "meshes": [{"name": name, "primitives": []}], "materials": [],
           "bufferViews": [], "accessors": []}
    binary = bytearray()
    for material, part in model.parts.items():
        if not part["indices"]:
            continue
        spec = model.materials[material]
        doc["meshes"][0]["primitives"].append({
            "attributes": {
                "POSITION": _append(doc, binary, part["positions"], "<3f", 34962, "VEC3", 5126, True),
                "NORMAL": _append(doc, binary, part["normals"], "<3f", 34962, "VEC3", 5126)},
            "indices": _append(doc, binary, [(i,) for i in part["indices"]], "<I", 34963, "SCALAR", 5125),
            "material": len(doc["materials"])})
        doc["materials"].append({"name": material, "pbrMetallicRoughness": {
            "baseColorFactor": [*hex_linear(spec["color"]), 1.0],
            "metallicFactor": spec["metallic"], "roughnessFactor": spec["roughness"]}})
    write_glb(path, doc, binary)


def _read_accessor(doc, binary, index):
    a = doc["accessors"][index]
    view = doc["bufferViews"][a["bufferView"]]
    width = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}[a["type"]]
    code = {5121: "B", 5123: "H", 5125: "I", 5126: "f"}[a["componentType"]]
    fmt = f"<{width}{code}"
    stride = view.get("byteStride", struct.calcsize(fmt))
    base = view.get("byteOffset", 0) + a.get("byteOffset", 0)
    return [struct.unpack_from(fmt, binary, base + i * stride) for i in range(a["count"])]


def split_rotors(path, materials, hubs):
    """Move triangles of `materials` to one `rotor_N` node per hub.

    TextureCraft exports a single merged node: the engine needs separate,
    hub-centred nodes to spin them around local Z.
    """
    doc, binary = read_glb(path)
    mesh = doc["meshes"][0]
    keep, moved = [], [[] for _ in hubs]
    for prim in mesh["primitives"]:
        if doc["materials"][prim["material"]]["name"] not in materials:
            keep.append(prim)
            continue
        attrs = {k: _read_accessor(doc, binary, i) for k, i in prim["attributes"].items()}
        idx = [i[0] for i in _read_accessor(doc, binary, prim["indices"])]
        groups = [[] for _ in hubs]
        for t in range(0, len(idx), 3):
            tri = idx[t:t + 3]
            c = mul(add(add(*(attrs["POSITION"][i] for i in tri[:2])), attrs["POSITION"][tri[2]]), 1 / 3)
            groups[min(range(len(hubs)), key=lambda h: math.dist(c, hubs[h]))].append(tri)
        for h, tris in enumerate(groups):
            if not tris:
                continue
            used = sorted({i for tri in tris for i in tri})
            remap = {old: new for new, old in enumerate(used)}
            out = {}
            for key, rows in attrs.items():
                rows = [rows[i] for i in used]
                if key == "POSITION":
                    rows = [sub(r, hubs[h]) for r in rows]
                out[key] = _append(doc, binary, rows, f"<{len(rows[0])}f", 34962,
                                   f"VEC{len(rows[0])}", 5126, key == "POSITION")
            moved[h].append({**prim, "attributes": out, "indices": _append(
                doc, binary, [(remap[i],) for tri in tris for i in tri], "<I", 34963, "SCALAR", 5125)})
    assert all(moved), "A rotor has no triangles"
    mesh["primitives"] = keep
    for h, prims in enumerate(moved):
        doc["meshes"].append({"name": f"rotor_{h}", "primitives": prims})
        doc["nodes"].append({"name": f"rotor_{h}", "mesh": len(doc["meshes"]) - 1,
                             "translation": list(hubs[h])})
    root = doc["scenes"][doc.get("scene", 0)]["nodes"][0]
    first = len(doc["nodes"]) - len(hubs)
    doc["nodes"][root].setdefault("children", []).extend(range(first, len(doc["nodes"])))
    _compact(doc, binary, path)


def _compact(doc, binary, path):
    """Drop accessors and buffer views that nothing references any more."""
    out, views, accessors = bytearray(), [], []

    def view(index):
        v = doc["bufferViews"][index]
        out.extend(b"\0" * (-len(out) % 4))
        start = v.get("byteOffset", 0)
        views.append({**v, "byteOffset": len(out)})
        out.extend(binary[start:start + v["byteLength"]])
        return len(views) - 1

    seen = {}

    def accessor(index):
        if index not in seen:
            a = dict(doc["accessors"][index])
            a["bufferView"] = view(a["bufferView"])
            accessors.append(a)
            seen[index] = len(accessors) - 1
        return seen[index]

    for mesh in doc["meshes"]:
        for prim in mesh["primitives"]:
            prim["attributes"] = {k: accessor(i) for k, i in prim["attributes"].items()}
            prim["indices"] = accessor(prim["indices"])
    for image in doc.get("images", []):
        image["bufferView"] = view(image["bufferView"])
    doc["bufferViews"], doc["accessors"] = views, accessors
    write_glb(path, doc, out)


def validate_glb(path, budget, rotors=0):
    doc, binary = read_glb(path)
    triangles, lo, hi = 0, [9.0] * 3, [-9.0] * 3
    offsets = {n["mesh"]: n.get("translation", [0, 0, 0]) for n in doc["nodes"] if "mesh" in n}
    for m, mesh in enumerate(doc["meshes"]):
        for prim in mesh["primitives"]:
            triangles += doc["accessors"][prim["indices"]]["count"] // 3
            points = _read_accessor(doc, binary, prim["attributes"]["POSITION"])
            for p in points:
                assert all(map(math.isfinite, p))
                lo = [min(a, b + o) for a, b, o in zip(lo, p, offsets[m])]
                hi = [max(a, b + o) for a, b, o in zip(hi, p, offsets[m])]
            assert max(i[0] for i in _read_accessor(doc, binary, prim["indices"])) < len(points)
    assert triangles <= budget, f"Triangle budget exceeded: {triangles}/{budget}"
    assert all("uri" not in x for x in doc["buffers"] + doc.get("images", []))
    assert abs(lo[1]) < 2e-3 and hi[1] <= 1.0 and all(h - l <= 1.01 for l, h in zip(lo, hi)), (lo, hi)
    found = sum(n.get("name", "").startswith("rotor_") for n in doc["nodes"])
    assert found == rotors, f"Expected {rotors} rotor nodes, found {found}"
    return {"file": Path(path).name, "triangles": triangles, "materials": len(doc["materials"]),
            "bytes": Path(path).stat().st_size,
            "min": [round(v, 3) for v in lo], "max": [round(v, 3) for v in hi]}


# --- Craft MCP servers -----------------------------------------------------

class Craft:
    """Minimal stdio MCP client for the servers declared in the OpenCode configs."""

    def __init__(self, name):
        servers = {}
        for cfg in (Path.home() / ".config/opencode/opencode.json", NATIVE.parent / "opencode.json"):
            if cfg.is_file():
                mcp = json.loads(cfg.read_text(encoding="utf-8")).get("mcp", {})
                servers.update(mcp.get("servers", mcp))
        # The configs pin one checkout: point the servers at the one we run from.
        command = list(servers[name]["command"])
        for i, arg in enumerate(command[:-1]):
            if arg.endswith(("read-root", "write-root")):
                command[i + 1] = str(NATIVE)
        self.process = subprocess.Popen(
            command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            # background work: no console window, never ahead of the foreground app
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0) | getattr(subprocess, "IDLE_PRIORITY_CLASS", 0),
            stderr=subprocess.DEVNULL, text=True, encoding="utf-8", errors="replace")
        self.lines, self.count = queue.Queue(), 0
        threading.Thread(target=lambda: [self.lines.put(x) for x in self.process.stdout],
                         daemon=True).start()
        self._rpc("initialize", {"protocolVersion": "2024-11-05", "capabilities": {},
                                 "clientInfo": {"name": "geonexus-assets", "version": "1"}})
        self._send({"jsonrpc": "2.0", "method": "notifications/initialized"})

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.process.kill()

    def _send(self, message):
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()

    def _rpc(self, method, params, timeout=300):
        self.count += 1
        self._send({"jsonrpc": "2.0", "id": self.count, "method": method, "params": params})
        end = time.time() + timeout
        while time.time() < end:
            try:
                reply = json.loads(self.lines.get(timeout=1))
            except queue.Empty:
                if self.process.poll() is not None:
                    raise RuntimeError(f"Craft server exited during {method}")
                continue
            except ValueError:
                continue
            if reply.get("id") == self.count:
                if "error" in reply:
                    raise RuntimeError(reply["error"])
                return reply["result"]
        raise TimeoutError(method)

    def call(self, tool, png=None, **arguments):
        result = self._rpc("tools/call", {"name": tool, "arguments": arguments})
        text = "\n".join(c["text"] for c in result["content"] if c["type"] == "text")
        if result.get("isError"):
            raise RuntimeError(f"{tool}: {text}")
        for content in result["content"]:
            if png and content["type"] == "image":
                Path(png).write_bytes(base64.b64decode(content["data"]))
        try:
            return json.loads(text)
        except ValueError:
            return text


def draw_plan(slot, title, layers):
    """Draw {layer: (color, [(command, params)])} in CADCraft, save DXF + PNG."""
    out = AUTHORING / slot
    out.mkdir(parents=True, exist_ok=True)
    with Craft("cadcraft") as cad:
        cad.call("new_drawing", metric=True)
        for layer, (color, items) in layers.items():
            cad.call("execute", command="layer.new",
                     params={"name": layer, "color": color, "current": True})
            for command, params in items:
                cad.call("execute", command=command, params=params)
        cad.call("execute", command="layer.new",
                 params={"name": "LABELS", "color": "yellow", "current": True})
        cad.call("execute", command="text", params={"at": [0, 104], "text": title, "height": 3})
        folder = Path(cad.call("agent_folders")["write_folder"].removeprefix("\\\\?\\"))
        for ext in ("dxf", "png"):
            target = folder / f"{slot}_site_plan.{ext}"
            if ext == "dxf":
                cad.call("save", path=str(target))
            else:
                cad.call("render", path=str(target), width=1500, height=1000,
                         background="dark", plot_style="none")
            shutil.move(target, out / target.name)


def apply_materials(tc, materials, textured):
    for ts in tc.call("command_run", id="textureSet.list"):
        spec = materials[ts["name"]]
        run = lambda command, **p: tc.call("command_run", id=command, params=p)
        run("textureSet.select", ts=ts["index"])
        if "emissive" in spec:
            run("textureSet.channel.add", ts=ts["index"], channel="emissive")
        run("layer.add.fill", name="Base", color=spec["color"], roughness=spec["roughness"],
            metallic=spec["metallic"])
        if "emissive" in spec:
            run("layer.fill.set", channel="emissive", color=spec["emissive"])
        if textured and "variation" in spec:
            color, amount, scale = spec["variation"]
            run("layer.add.fill", name="Variation", color=color,
                roughness=min(1.0, spec["roughness"] + 0.08), metallic=spec["metallic"])
            run("layer.blend", channel="all", opacity=amount)
            run("mask.add.black")
            run("effect.add.fill", target="mask", procedural=spec.get("pattern", "perlin"), scale=scale)


def render(slot, glb, materials, label, views=((35, 28), (215, 28)), size=900):
    """Render a GLB with its materials from several (yaw, pitch) angles."""
    with Craft("texturecraft") as tc:
        tc.call("mesh_import", path=Path(glb).relative_to(NATIVE).as_posix(), resolution=256)
        apply_materials(tc, materials, False)
        for yaw, pitch in views:
            tc.call("viewport_render", png=AUTHORING / slot / f"{slot}_{label}_{yaw}.png",
                    width=size, height=int(size * 0.8), yaw=yaw, pitch=pitch)
        # map check: steep camera, judged at thumbnail size
        tc.call("viewport_render", png=AUTHORING / slot / f"{slot}_{label}_map.png",
                width=160, height=128, yaw=35, pitch=55)


def texture(slot, materials, resolution=512):
    out = AUTHORING / slot
    rel = f"assets/authoring/{slot}"
    with Craft("texturecraft") as tc:
        tc.call("mesh_import", path=f"{rel}/{slot}_untextured.glb", resolution=resolution)
        apply_materials(tc, materials, True)
        # short, antialiased AO: contact shading only, no dirty texels on ridges
        tc.call("command_run", id="bake.settings", params={
            "ts": "all", "antialiasing": 4, "averageNormals": False,
            "ao": {"rays": 256, "maxDistance": 0.12, "ignoreBackface": "always"}})
        tc.call("bake", ts="all", maps=["ambientOcclusion"], resolution=resolution)
        for yaw, pitch in ((35, 28), (215, 28)):
            tc.call("viewport_render", png=out / f"{slot}_textured_{yaw}.png",
                    width=1000, height=800, yaw=yaw, pitch=pitch)
        tc.call("project_save", path=f"{rel}/{slot}_textured.tcraft")
        tc.call("mesh_export", path=f"{rel}/{slot}_texturecraft.glb", format="glb")
    return out / f"{slot}_texturecraft.glb"


def run_pipeline(slot, title, plan, build, materials, budget, rotor_materials=(), hubs=None):
    """CLI: plan | geometry [--label pass1] | texture | import."""
    parser = argparse.ArgumentParser(description=f"{title} asset pipeline")
    parser.add_argument("phase", choices=["plan", "geometry", "texture", "import"])
    parser.add_argument("--label", default="pass3", help="cleanup pass name for renders")
    args = parser.parse_args()
    out = AUTHORING / slot
    dxf, raw = out / f"{slot}_site_plan.dxf", out / f"{slot}_untextured.glb"
    final = out / f"{slot}_texturecraft.glb"
    if args.phase == "plan":
        draw_plan(slot, title, plan)
        print({k: len(v) for k, v in read_dxf(dxf).items()})
    elif args.phase == "geometry":
        model = build(read_dxf(dxf))
        export_glb(model, raw, slot)
        print(json.dumps(validate_glb(raw, budget)))
        render(slot, raw, materials, args.label)
    elif args.phase == "texture":
        texture(slot, materials)
        centers = hubs(read_dxf(dxf)) if hubs else []
        if centers:
            split_rotors(final, set(rotor_materials), centers)
        print(json.dumps(validate_glb(final, budget, len(centers))))
    else:
        centers = hubs(read_dxf(dxf)) if hubs else []
        validate_glb(final, budget, len(centers))
        target = EMBEDDED / f"{slot}.glb"
        backup = out / f"{slot}_before.glb"
        if target.is_file() and not backup.exists():
            shutil.copyfile(target, backup)
        os.makedirs(EMBEDDED, exist_ok=True)
        shutil.copyfile(final, target)
        print(f"imported {target}")
