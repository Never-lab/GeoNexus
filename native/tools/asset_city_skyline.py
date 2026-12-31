#!/usr/bin/env python3
"""Capital skyline: tower cluster, domed parliament and park (slot `city_skyline`).

The engine stretches the model vertically by GDP and swaps every `Light*`
material during a blackout: windows must stay on those materials.

Run the phases in order from `native/`:
python tools/asset_city_skyline.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, rect, run_pipeline, site
from surface_kit import dressed

BUDGET = 2400  # dozens of instances on the map
MATERIALS = dressed({
    "Pad": {"color": "#5F666B", "roughness": 0.93, "metallic": 0.0, "variation": ("#4B5156", 0.5, 6)},
    "Asphalt": {"color": "#2E3338", "roughness": 0.94, "metallic": 0.0},
    "Park": {"color": "#4F7A3C", "roughness": 0.95, "metallic": 0.0, "variation": ("#3B6130", 0.6, 7)},
    "GlassBlue": {"color": "#3A73A0", "roughness": 0.14, "metallic": 0.65, "variation": ("#24496A", 0.4, 4)},
    "GlassTeal": {"color": "#4A929A", "roughness": 0.16, "metallic": 0.60, "variation": ("#2D6068", 0.4, 4)},
    "Stone": {"color": "#DCD3C0", "roughness": 0.75, "metallic": 0.0, "variation": ("#BBB19C", 0.45, 6)},
    "Terracotta": {"color": "#B0623F", "roughness": 0.80, "metallic": 0.0, "variation": ("#8D4B30", 0.5, 7)},
    "TerracottaBrick": {"color": "#8F5640", "roughness": 0.85, "metallic": 0.0},
    "Grass": {"color": "#6E7F4E", "roughness": 0.95, "metallic": 0.0},
    "Copper": {"color": "#5FA08C", "roughness": 0.50, "metallic": 0.35},
    "Steel": {"color": "#C3CBD1", "roughness": 0.35, "metallic": 0.70},
    "Window": {"color": "#2F4354", "roughness": 0.12, "metallic": 0.50},
    "Light": {"color": "#FFE2A0", "roughness": 0.30, "metallic": 0.0, "emissive": "#FFC65C"},
})

RECT = "rectang"
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [10, 3], [90, 3], [97, 10], [97, 90], [90, 97], [10, 97], [3, 90], [3, 10]], "closed": True})]),
    "ROAD": ("30", [(RECT, {"p1": [3, 38], "p2": [97, 43]}), (RECT, {"p1": [30, 3], "p2": [35, 97]}),
                    (RECT, {"p1": [66, 38], "p2": [71, 97]})]),
    "PARK": ("green", [(RECT, {"p1": [73, 8], "p2": [93, 35]})]),
    "PARLIAMENT": ("yellow", [(RECT, {"p1": [40, 14], "p2": [70, 29]})]),
    "DOME": ("yellow", [("circle", {"center": [55, 21.5], "radius": 6}),]),
    # Rectangle order matches TOWERS and the elevation heights below.
    "TOWER": ("cyan", [(RECT, {"p1": a, "p2": b}) for a, b in (
        ([40, 50], [61, 71]), ([9, 49], [26, 66]), ([75, 50], [92, 68]), ([42, 77], [59, 92]),
        ([10, 73], [25, 90]), ([76, 75], [91, 91]))]),
    "BLOCK": ("red", [(RECT, {"p1": a, "p2": b}) for a, b in (
        ([8, 9], [27, 19]), ([8, 23], [27, 34]))]),
    # Tower heights, one tick per tower from left to right.
    "TOWER_HEIGHT": ("cyan", [("line", {"points": [[110 + 6 * i, 0], [110 + 6 * i, h]]})
                              for i, h in enumerate((86, 58, 50, 66, 43, 37))]),
    "LEVELS": ("white", [("line", {"points": [[104, h], [108, h]]}) for h in (2, 11, 15, 20)]),
}


def tower(m, material, box, base, top, floors, taper=0.0, crown="flat"):
    """Curtain-wall tower: solid body with lit window bands on all four sides."""
    x, z, sx, sz = box
    steps = [(base, top, 1.0)] if not taper else [
        (base, lerp(base, top, 0.62), 1.0), (lerp(base, top, 0.62), top, 1 - taper)]
    for y0, y1, k in steps:
        w, d = sx * k, sz * k
        m.box(material, (x, y0, z), (w, y1 - y0, d), bevel=0.006)
        n = max(2, round(floors * (y1 - y0) / (top - base)))
        pitch = (y1 - y0 - 0.02) / n
        for i in range(n):
            y = y0 + 0.012 + pitch * i
            h = pitch * 0.42
            for dx, dz, length in ((0, 1, w), (0, -1, w), (1, 0, d), (-1, 0, d)):
                # a dark glazing band per floor, part of it lit
                seed = (i * 5 + 3 * dx + 7 * dz + round(x * 40)) % 6
                spans = {0: [(-1, 1)], 1: [(-1, -0.1)], 3: [(0.2, 1)], 4: [(-0.45, 0.45)]}.get(seed, [])
                for mat, out, lo, hi in [("Window", 0.0012, -1, 1)] + [("Light", 0.0024, *k) for k in spans]:
                    cx, cz = x + dx * (w / 2 + out), z + dz * (d / 2 + out)
                    lo, hi = lo * 0.42 * length, hi * 0.42 * length
                    ax, az, bx, bz = cx + lo * abs(dz), cz + lo * abs(dx), cx + hi * abs(dz), cz + hi * abs(dx)
                    m.face(mat, [(ax, y, az), (bx, y, bz), (bx, y + h, bz), (ax, y + h, az)], (dx, 0, dz))
    for _, y1, k in steps:  # bitumen roof inside the parapet, whatever the facade
        m.box("Asphalt", (x, y1, z), (sx * k - 0.016, 0.0025, sz * k - 0.016))
    w, d = sx * steps[-1][2], sz * steps[-1][2]
    if crown == "spire":
        m.box("Steel", (x, top, z), (w * 0.55, 0.030, d * 0.55), bevel=0.006)
        m.hard_lathe("Steel", (x, 0, z), [(top + 0.03, 0.010), (0.985, 0.0025)], 8, cap_end=True)
    else:
        m.box("Steel", (x - w * 0.12, top, z), (w * 0.40, 0.022, d * 0.5))
        m.box("Stone", (x + w * 0.28, top, z - d * 0.15), (w * 0.16, 0.014, d * 0.2))


def round_tower(m, material, box, base, top, floors):
    """Cylindrical tower with a ring of glazing per floor and a helipad."""
    x, z, sx, sz = box
    r, seg = min(sx, sz) / 2, 16
    pitch = (top - base) / floors
    for i in range(floors):
        y = base + pitch * i
        m.lathe(material, (x, 0, z), (0, 1, 0), [(y, r), (y + pitch * 0.55, r)], seg)
        m.lathe("Light" if i % 3 == 1 else "Window", (x, 0, z), (0, 1, 0), [(y + pitch * 0.55, r), (y + pitch, r)], seg)
    m.hard_lathe(material, (x, 0, z), [(top, r), (top + 0.018, r * 0.9)], seg, cap_end=True)
    m.hard_lathe("Steel", (x, 0, z), [(top + 0.018, r * 0.62), (top + 0.034, r * 0.72)], 14, cap_end=True)


def build(plan):
    m = Model(MATERIALS)
    pad, block_low, parliament, block_high = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    m.slab("Pad", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)
    for k, item in enumerate(plan["ROAD"]):
        x, z, sx, sz = rect(item)
        y = pad + 0.0015 + k * 0.0005
        m.face("Asphalt", [(x + a * sx / 2, y, z + b * sz / 2) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))

    # --- park with a few trees
    x, z, sx, sz = rect(plan["PARK"][0])
    m.box("Grass", (x, pad, z), (sx, 0.006, sz))
    for i, (u, v) in enumerate(((-0.3, -0.34), (0.3, -0.25), (-0.1, 0.02), (0.32, 0.2), (-0.32, 0.3))):
        r = 0.026 + 0.005 * (i % 2)
        m.lathe("Park", (x + u * sx, pad + 0.006, z + v * sz), (0, 1, 0), [(0, r * 0.7), (r, r), (r * 2.4, 0.002)], 7)

    # --- parliament: colonnade, pediment block and copper dome
    x, z, sx, sz = rect(plan["PARLIAMENT"][0])
    m.box("Stone", (x, pad, z), (sx + 0.03, 0.012, sz + 0.03))
    m.box("Stone", (x, pad + 0.012, z), (sx, parliament - pad - 0.012, sz), bevel=0.006)
    m.box("Stone", (x, pad + 0.012, z + sz / 2 + 0.012), (sx * 0.36, parliament - pad + 0.004, 0.030), bevel=0.006)
    for k in range(4):
        m.box("Light", (x + (k - 1.5) * sx * 0.085, pad + 0.030, z + sz / 2 + 0.027), (0.012, 0.075, 0.004))
    for s in (-1, 1):
        for k in range(3):
            m.box("Light", (x + s * sx * (0.25 + k * 0.095), pad + 0.040, z + sz / 2), (0.014, 0.050, 0.004))
    (dx, dz), r = site(plan["DOME"][0]["center"]), plan["DOME"][0]["radius"] / 100
    m.hard_lathe("Stone", (dx, 0, dz), [(parliament, r), (parliament + 0.045, r)], 16)
    m.lathe("Copper", (dx, 0, dz), (0, 1, 0), [
        (parliament + 0.045 + r * 1.1 * math.sin(a), max(r * 1.05 * math.cos(a), 0.004))
        for a in (math.pi / 2 * k / 5 for k in range(6))], 16)
    m.hard_lathe("Steel", (dx, 0, dz), [(parliament + 0.045 + r * 1.05, 0.006), (parliament + 0.17, 0.002)], 6, cap_end=True)

    # --- towers
    styles = (("GlassBlue", 15, 0.24, "spire"), ("GlassTeal", 9, 0.0, "helipad"), ("Stone", 9, 0.0, "flat"),
              ("GlassTeal", 11, 0.20, "flat"), ("GlassBlue", 8, 0.0, "flat"), ("TerracottaBrick", 7, 0.0, "flat"))
    heights = [max(p[1] for p in i["points"]) / 100 for i in plan["TOWER_HEIGHT"]]
    for item, top, (material, floors, taper, crown) in zip(plan["TOWER"], heights, styles):
        if crown == "helipad":
            round_tower(m, material, rect(item), pad, top, floors)
        else:
            tower(m, material, rect(item), pad, top, floors, taper, crown)
    for item, top, material in zip(plan["BLOCK"], (block_low, block_high), ("TerracottaBrick", "Stone")):
        tower(m, material, rect(item), pad, top, 2 if top < 0.15 else 4)
    return m


if __name__ == "__main__":
    run_pipeline("city_skyline", "GEONEXUS - SKYLINE CAPITALE", PLAN, build, MATERIALS, BUDGET, soil="#4A4943")
