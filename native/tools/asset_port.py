#!/usr/bin/env python3
"""Container port with LNG terminal (slot `port`); the quay faces +Z.

Run the phases in order from `native/`:
python tools/asset_port.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, rect, run_pipeline, site
from surface_kit import dressed

BUDGET = 4000
MATERIALS = dressed({
    "Quay": {"color": "#7D8387", "roughness": 0.92, "metallic": 0.0, "variation": ("#666C70", 0.5, 6)},
    "Asphalt": {"color": "#454B50", "roughness": 0.94, "metallic": 0.0},
    "Crane": {"color": "#2D6FB0", "roughness": 0.45, "metallic": 0.25},
    "White": {"color": "#EDEEE9", "roughness": 0.50, "metallic": 0.05, "variation": ("#CFD1CB", 0.35, 5)},
    "Red": {"color": "#B93A2B", "roughness": 0.60, "metallic": 0.10},
    "Green": {"color": "#3C8158", "roughness": 0.60, "metallic": 0.10},
    "Ochre": {"color": "#D9992E", "roughness": 0.60, "metallic": 0.10},
    "Steel": {"color": "#8C98A1", "roughness": 0.45, "metallic": 0.55},
    "Dark": {"color": "#23292E", "roughness": 0.80, "metallic": 0.15},
    "Light": {"color": "#FFE2A0", "roughness": 0.30, "metallic": 0.0, "emissive": "#FFC65C"},
}, Steel=("paintwork", 2.0, True))

RECT = "rectang"
PLAN = {
    "QUAY": ("white", [("pline", {"vertices": [[2, 24], [98, 24], [98, 96], [94, 99], [6, 99], [2, 96]], "closed": True})]),
    "ROAD": ("30", [(RECT, {"p1": [2, 63], "p2": [98, 68]})]),
    # Ship-to-shore cranes: rail gauge footprint on the quay edge.
    "CRANE": ("cyan", [(RECT, {"p1": [x - 6, 27], "p2": [x + 6, 40]}) for x in (18, 42)]),
    "BOOM": ("cyan", [("line", {"points": [[x, 6], [x, 46]]}) for x in (18, 42)]),
    "YARD": ("yellow", [(RECT, {"p1": [x, 44], "p2": [x + 15, 60]}) for x in (5, 23, 41, 59)]),
    "WAREHOUSE": ("magenta", [(RECT, {"p1": [6, 73], "p2": [30, 94]}), (RECT, {"p1": [34, 73], "p2": [56, 94]})]),
    "LNG_TANK": ("red", [("circle", {"center": [79, 82], "radius": 13})]),
    "JETTY": ("green", [(RECT, {"p1": [78, 3], "p2": [83, 24]}), (RECT, {"p1": [68, 3], "p2": [93, 8]})]),
    "PIPE": ("red", [("pline", {"vertices": [[80.5, 6], [80.5, 60], [80.5, 70]]})]),
    "OFFICE": ("blue", [(RECT, {"p1": [87, 34], "p2": [95, 44]})]),
    # Heights: quay, jetty deck, crane portal, boom, crane apex, tank wall.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (4.5, 6, 21, 30, 42, 22)]),
}


def build(plan):
    m = Model(MATERIALS)
    quay, jetty, portal, tank_wall, boom_y, apex = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    outline = [site(p) for p in plan["QUAY"][0]["points"]]
    m.slab("Quay", outline, 0, quay)
    x, z, sx, sz = rect(plan["ROAD"][0])
    m.face("Asphalt", [(x + a * sx / 2, quay + 0.002, z + b * sz / 2) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))
    edge = max(p[1] for p in outline)
    m.box("Ochre", (0, quay, edge - 0.006), (0.95, 0.004, 0.010))
    for k in range(10):
        m.box("Dark", (-0.44 + k * 0.098, 0.008, edge + 0.004), (0.022, 0.028, 0.010))

    # --- ship-to-shore gantry cranes, boom over the water
    for foot, boom in zip(plan["CRANE"], plan["BOOM"]):
        x, z, sx, sz = rect(foot)
        for a in (-1, 1):
            for b in (-1, 1):
                m.box("Crane", (x + a * sx / 2, quay, z + b * sz / 2), (0.013, boom_y - quay, 0.013))
                m.box("Dark", (x + a * sx / 2, quay, z + b * sz / 2), (0.030, 0.012, 0.018))
            m.box("Crane", (x + a * sx / 2, portal - 0.10, z), (0.010, 0.012, sz), bottom=True)
            m.tube("Crane", (x + a * sx / 2, portal - 0.09, z + sz / 2), (x + a * sx / 2, boom_y, z - sz / 2), 0.0045, 5)
        for b in (-1, 1):
            m.box("Crane", (x, portal - 0.10, z + b * sz / 2), (sx, 0.012, 0.012), bottom=True)
            m.box("Crane", (x, boom_y - 0.012, z + b * sz / 2), (sx, 0.014, 0.014), bottom=True)
        (bx, z0), (_, z1) = (site(p) for p in boom["points"])
        for a in (-1, 1):
            m.beam("Crane", (bx + a * 0.016, boom_y, z0), (bx + a * 0.016, boom_y, z1), 0.009, 0.014)
        for k in range(6):
            m.box("Crane", (bx, boom_y + 0.003, z0 + (z1 - z0) * (k + 0.5) / 6), (0.032, 0.006, 0.006), bottom=True)
        front = z + sz / 2
        for a in (-1, 1):
            m.tube("Crane", (x + a * sx / 2, boom_y, front), (x, apex, front - 0.03), 0.0055, 5)
        for tz in (z0 - 0.02, (z0 + front) / 2, z1 + 0.02):
            m.tube("Dark", (x, apex - 0.004, front - 0.03), (x, boom_y + 0.012, tz), 0.0022, 4)
        m.box("White", (x, boom_y + 0.014, z - sz * 0.35), (0.050, 0.034, 0.060), bevel=0.004)
        trolley = z0 - 0.09
        m.box("White", (x, boom_y - 0.026, trolley), (0.030, 0.022, 0.026), bottom=True)
        for a in (-1, 1):
            m.tube("Dark", (x + a * 0.012, boom_y - 0.026, trolley), (x + a * 0.012, 0.135, trolley), 0.0016, 4)
        m.box("Red" if x < -0.2 else "Green", (x, 0.105, trolley), (0.026, 0.030, 0.070), bottom=True)

    # --- container yard: rows of stacks with uneven heights
    colours = ("Red", "Crane", "Ochre", "Green", "White")
    for b, block in enumerate(plan["YARD"]):
        x, z, sx, sz = rect(block)
        for i in range(4):
            for j in range(2):
                tiers = 1 + (i * 7 + j * 5 + b * 3) % 3
                for t in range(tiers):
                    m.box(colours[(i * 3 + j * 2 + t * 4 + b) % 5],
                          (x + (i - 1.5) * sx / 4, quay + t * 0.029, z + (j - 0.5) * sz / 2), (sx / 4 * 0.88, 0.028, sz / 2 * 0.93))

    # --- warehouses with pitched roofs and lit doors
    for item, roof in zip(plan["WAREHOUSE"], ("Red", "Steel")):
        x, z, sx, sz = rect(item)
        eaves, ridge = quay + 0.080, quay + 0.115
        m.box("White", (x, quay, z), (sx, eaves - quay, sz))
        for s in (-1, 1):
            ex = x + s * (sx / 2 + 0.006)
            m.face(roof, [(ex, eaves, z - sz / 2 - 0.006), (ex, eaves, z + sz / 2 + 0.006),
                          (x, ridge, z + sz / 2 + 0.006), (x, ridge, z - sz / 2 - 0.006)], (s * (ridge - eaves), sx / 2, 0))
            m.face("White", [(x - sx / 2, eaves, z + s * sz / 2), (x + sx / 2, eaves, z + s * sz / 2), (x, ridge, z + s * sz / 2)], (0, 0, s))
        for k in (-1, 0, 1):
            m.box("Light" if k == 0 else "Dark", (x + k * sx * 0.3, quay, z + sz / 2), (sx * 0.2, 0.052, 0.004))

    # --- LNG tank with domed roof and stair ring
    (x, z), r = site(plan["LNG_TANK"][0]["center"]), plan["LNG_TANK"][0]["radius"] / 100
    m.hard_lathe("Quay", (x, 0, z), [(quay, r * 1.10), (quay + 0.012, r * 1.10)], 24, cap_end=True)
    m.lathe("White", (x, 0, z), (0, 1, 0), [(quay + 0.012, r), (tank_wall, r)], 28)
    m.lathe("Crane", (x, 0, z), (0, 1, 0), [(tank_wall - 0.050, r * 1.006), (tank_wall - 0.024, r * 1.006)], 28)
    m.hard_lathe("Steel", (x, 0, z), [(tank_wall, r), (tank_wall, r * 1.03), (tank_wall + 0.008, r * 1.03), (tank_wall + 0.008, r * 0.98)], 28)
    m.lathe("White", (x, 0, z), (0, 1, 0),
            [(tank_wall + 0.008 + 0.055 * math.sin(a), max(r * 0.98 * math.cos(a), 1e-3)) for a in (math.pi / 2 * k / 6 for k in range(7))], 28)
    m.box("Steel", (x, tank_wall + 0.055, z), (0.045, 0.020, 0.030))

    # --- jetty, loading arms and cryogenic pipe
    for k, item in enumerate(plan["JETTY"]):
        jx, jz, sx, sz = rect(item)
        m.box("Quay", (jx, jetty - 0.018 + k * 0.001, jz), (sx, 0.018, sz), bottom=True)
        for a in (-1, 1):
            for b in (-1, 1):
                m.tube("Dark", (jx + a * sx * 0.42, 0, jz + b * sz * 0.38), (jx + a * sx * 0.42, jetty - 0.016, jz + b * sz * 0.38), 0.008, 6)
    jx, jz, sx, _ = rect(plan["JETTY"][1])
    for a in (-1, 0, 1):
        px = jx + a * 0.045
        m.tube("Steel", (px, jetty, jz), (px, jetty + 0.075, jz), 0.006, 6)
        m.tube("Ochre", (px, jetty + 0.073, jz), (px, jetty + 0.040, jz + 0.050), 0.005, 6)
    pts = [site(p) for p in plan["PIPE"][0]["points"]]
    for dx in (-0.010, 0.010):
        m.tube("Steel", (pts[0][0] + dx, jetty + 0.014, pts[0][1]), (pts[-1][0] + dx, jetty + 0.014, pts[-1][1]), 0.007, 8)
    for k in range(5):
        pz = 0.20 - k * 0.075
        m.box("Dark", (pts[0][0], quay, pz), (0.040, jetty + 0.006 - quay, 0.008))

    # --- harbour office with control tower
    x, z, sx, sz = rect(plan["OFFICE"][0])
    m.box("White", (x, quay, z), (sx, 0.055, sz), bevel=0.004)
    m.box("Light", (x, quay + 0.022, z + sz / 2), (sx * 0.8, 0.014, 0.004))
    m.hard_lathe("White", (x, 0, z - 0.01), [(quay + 0.055, 0.016), (0.20, 0.013)], 10)
    m.hard_lathe("Dark", (x, 0, z - 0.01), [(0.20, 0.018), (0.226, 0.024)], 10)
    m.hard_lathe("White", (x, 0, z - 0.01), [(0.226, 0.027), (0.234, 0.027), (0.242, 0.010)], 10, cap_end=True)
    m.tube("Red", (x, 0.24, z - 0.01), (x, 0.285, z - 0.01), 0.002, 4)
    return m


if __name__ == "__main__":
    run_pipeline("port", "GEONEXUS - PORTO E TERMINAL GNL", PLAN, build, MATERIALS, BUDGET)
