#!/usr/bin/env python3
"""Solar farm: tilted panel rows, battery storage and substation (slot `solar`).

Run the phases in order from `native/`:
python tools/asset_solar.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, rect, run_pipeline, site
from surface_kit import dressed, overgrow

BUDGET = 4000
MATERIALS = dressed({
    "Grass": {"color": "#6E7F4E", "roughness": 0.95, "metallic": 0.0, "variation": ("#53643A", 0.6, 6)},
    "Gravel": {"color": "#A79C86", "roughness": 0.95, "metallic": 0.0, "variation": ("#857B68", 0.5, 8)},
    "Cell": {"color": "#12305F", "roughness": 0.16, "metallic": 0.55, "variation": ("#1C4A86", 0.45, 4)},
    "Frame": {"color": "#D4DBE0", "roughness": 0.35, "metallic": 0.70},
    "Steel": {"color": "#75828B", "roughness": 0.50, "metallic": 0.60},
    "White": {"color": "#EDEDE6", "roughness": 0.50, "metallic": 0.05, "variation": ("#CFCFC7", 0.35, 5)},
    "Dark": {"color": "#2E363C", "roughness": 0.80, "metallic": 0.20},
    "Orange": {"color": "#E0702A", "roughness": 0.50, "metallic": 0.10},
    "Light": {"color": "#9BF0B4", "roughness": 0.30, "metallic": 0.0, "emissive": "#5CE08A"},
}, Gravel=("earth", 2.5, True))

RECT = "rectang"
ROWS = (12, 30.5, 49, 67.5, 86)
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [8, 1], [92, 1], [96.5, 3.5], [99, 8], [99, 92], [96.5, 96.5], [92, 99],
        [8, 99], [3.5, 96.5], [1, 92], [1, 8], [3.5, 3.5]], "closed": True})]),
    # Service road between the panel field and the technical area.
    "ROAD": ("30", [(RECT, {"p1": [68, 2], "p2": [73.5, 98]})]),
    # Each rectangle is the footprint of one tilted table, low edge to the south.
    "TABLE": ("blue", [(RECT, {"p1": [x, y - 6], "p2": [x + 29, y + 6]}) for x in (5, 36.5) for y in ROWS]),
    "BATTERY": ("green", [(RECT, {"p1": [77, y], "p2": [95, y + 7]}) for y in (8, 19, 30)]),
    "INVERTER": ("cyan", [(RECT, {"p1": [78, 45], "p2": [94, 57]})]),
    "TRANSFORMER": ("magenta", [(RECT, {"p1": [79, 65], "p2": [88, 73]})]),
    "GANTRY": ("red", [("line", {"points": [[77, 86], [95, 86]]})]),
    # Side section of a table: plan depth offset from 135, height up.
    "TABLE_SECTION": ("blue", [("line", {"points": [[129, 7], [141, 17]]})]),
    # Heights: pad, battery top, inverter top, gantry top.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (3, 12, 17, 34)]),
}


def build(plan):
    m = Model(MATERIALS)
    pad, battery_top, inverter_top, gantry_top = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])

    # --- ground
    m.slab("Grass", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)
    x, z, sx, sz = rect(plan["ROAD"][0])
    m.face("Gravel", [(x + a * sx / 2, pad + 0.002, z + b * sz / 2)
                      for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))

    # --- panel tables: one frame slab with raised cells
    (o0, h0), (o1, h1) = (((p[0] - 135) / 100, p[1] / 100) for p in plan["TABLE_SECTION"][0]["points"])
    slope = math.hypot(o1 - o0, h1 - h0)
    up = (0, (o1 - o0) / slope, (h1 - h0) / slope)  # normal of the tilted plane, facing south
    for item in plan["TABLE"]:
        x, z, sx, _ = rect(item)
        at = lambda u, v, lift: (x + u * sx, h0 + (h1 - h0) * v + up[1] * lift, z - (o0 + (o1 - o0) * v) + up[2] * lift)
        low, high = at(0, 0, 0), at(0, 1, 0)
        m.beam("Frame", low, high, sx, 0.008)
        # gravel strip under the table, torque beam behind it
        m.face("Gravel", [(x + a * sx * 0.49, pad + 0.002, z + b * 0.030) for a, b in
                          ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))
        m.beam("Steel", at(-0.47, 0.5, -0.012), at(0.47, 0.5, -0.012), 0.014, 0.012)
        cols, rows = 5, 2
        for i in range(cols):
            for j in range(rows):
                u0, u1 = (i + 0.07) / cols - 0.5, (i + 0.93) / cols - 0.5
                v0, v1 = (j + 0.05) / rows, (j + 0.95) / rows
                m.face("Cell", [at(u0, v0, 0.010), at(u1, v0, 0.010), at(u1, v1, 0.010), at(u0, v1, 0.010)], up)
        for u in (-0.36, 0.36):
            for v in (0.2, 0.8):
                foot = at(u, v, 0)
                m.box("Steel", (foot[0], pad, foot[2]), (0.008, foot[1] - pad, 0.008))

    # --- battery containers
    for item in plan["BATTERY"]:
        x, z, sx, sz = rect(item)
        m.box("Gravel", (x, pad, z), (sx + 0.016, 0.006, sz + 0.016))
        m.box("White", (x, pad + 0.006, z), (sx, battery_top - pad, sz), bevel=0.006)
        m.box("Orange", (x, pad + 0.02, z + sz / 2), (sx * 0.96, 0.012, 0.004))
        for k in range(4):
            m.box("Dark", (x + (k - 1.5) * sx * 0.23, pad + 0.040, z + sz / 2), (sx * 0.17, 0.040, 0.004))
        m.box("Light", (x + sx * 0.44, pad + 0.055, z + sz / 2), (0.008, 0.014, 0.006))
        for k in (-1, 0, 1):
            m.box("Steel", (x + k * sx * 0.29, battery_top + 0.006, z), (sx * 0.2, 0.010, sz * 0.6), bevel=0.003)

    # --- inverter house
    x, z, sx, sz = rect(plan["INVERTER"][0])
    m.box("White", (x, pad, z), (sx, inverter_top - pad, sz))
    m.box("Orange", (x, inverter_top, z), (sx + 0.012, 0.014, sz + 0.012), bevel=0.004, bottom=True)
    m.box("Dark", (x - sx * 0.25, pad, z + sz / 2), (0.040, 0.085, 0.005))
    for k in range(3):
        m.box("Dark", (x + sx * 0.18, pad + 0.03 + k * 0.03, z + sz / 2), (0.060, 0.016, 0.005))
    m.box("Light", (x - sx * 0.25, pad + 0.100, z + sz / 2), (0.040, 0.010, 0.006))

    # --- step-up transformer
    x, z, sx, sz = rect(plan["TRANSFORMER"][0])
    m.box("Steel", (x, pad, z), (sx, 0.075, sz * 0.62), bevel=0.008)
    for k in range(4):
        for s in (-1, 1):
            m.box("Dark", (x + (k - 1.5) * sx * 0.22, pad + 0.008, z + s * sz * 0.38), (0.010, 0.056, sz * 0.14))
    for k in (-1, 0, 1):
        m.hard_lathe("Orange", (x + k * sx * 0.3, 0, z), [(pad + 0.075, 0.007), (pad + 0.115, 0.005)], 8, cap_end=True)

    # --- line gantry
    (ax, az), (bx, _) = (site(p) for p in plan["GANTRY"][0]["points"])
    for px in (ax, bx):
        for s in (-1, 1):
            m.tube("Steel", (px, pad, az + s * 0.030), (px, gantry_top, az), 0.006, 6)
        m.box("Gravel", (px, pad, az), (0.030, 0.010, 0.085))
    m.beam("Steel", (ax - 0.012, gantry_top - 0.012, az), (bx + 0.012, gantry_top - 0.012, az), 0.016, 0.016)
    for k in (-1, 0, 1):
        cx = (ax + bx) / 2 + k * 0.055
        m.hard_lathe("Orange", (cx, 0, az), [(gantry_top - 0.055, 0.008), (gantry_top - 0.012, 0.008)], 8)
        m.tube("Dark", (cx, gantry_top - 0.055, az), (x + k * sx * 0.3, pad + 0.113, z), 0.003, 4)
    overgrow(m, pad, 70, 0.020, [rect(i) for i in plan["ROAD"]])
    return m


if __name__ == "__main__":
    run_pipeline("solar", "GEONEXUS - PARCO FOTOVOLTAICO", PLAN, build, MATERIALS, BUDGET, soil="#55563D")
