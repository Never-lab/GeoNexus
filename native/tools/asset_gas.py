#!/usr/bin/env python3
"""Combined-cycle gas plant with twin stacks and spherical tanks (slot `gas`).

Run the phases in order from `native/`:
python tools/asset_gas.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, rect, run_pipeline, site
from surface_kit import dressed

BUDGET = 4000
MATERIALS = dressed({
    "Pad": {"color": "#6F7773", "roughness": 0.92, "metallic": 0.0, "variation": ("#5A625F", 0.5, 5)},
    "Asphalt": {"color": "#363C41", "roughness": 0.94, "metallic": 0.0},
    "Wall": {"color": "#DADDD8", "roughness": 0.62, "metallic": 0.10, "variation": ("#B4BAB8", 0.4, 6)},
    "Roof": {"color": "#2F5870", "roughness": 0.45, "metallic": 0.40, "variation": ("#24455A", 0.5, 5)},
    "Boiler": {"color": "#7F939E", "roughness": 0.42, "metallic": 0.60, "variation": ("#5F727D", 0.5, 6)},
    "Dark": {"color": "#333C43", "roughness": 0.80, "metallic": 0.20},
    "Tank": {"color": "#F1EFE6", "roughness": 0.38, "metallic": 0.10, "variation": ("#D3D2C8", 0.35, 4)},
    "Orange": {"color": "#DE6426", "roughness": 0.48, "metallic": 0.10},
    "GasPipe": {"color": "#E8B52C", "roughness": 0.40, "metallic": 0.20},
    "Light": {"color": "#FFDF9A", "roughness": 0.30, "metallic": 0.0, "emissive": "#FFC860"},
}, Roof=("paintwork", 2.0, True))

RECT = "rectang"
TRAINS = (19, 45)  # x axis of the two gas turbine trains
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [8, 1], [92, 1], [96.5, 3.5], [99, 8], [99, 92], [96.5, 96.5], [92, 99],
        [8, 99], [3.5, 96.5], [1, 92], [1, 8], [3.5, 3.5]], "closed": True})]),
    "ROAD": ("30", [("pline", {"vertices": [[62, 2], [62, 62], [98, 62]]})]),
    # Trains run front to back: air intake, turbine hall, recovery boiler, stack.
    "HALL": ("cyan", [(RECT, {"p1": [6, 20], "p2": [58, 48]})]),
    "INTAKE": ("cyan", [(RECT, {"p1": [x - 8, 7], "p2": [x + 8, 17]}) for x in TRAINS]),
    "BOILER": ("magenta", [(RECT, {"p1": [x - 8, 48], "p2": [x + 8, 84]}) for x in TRAINS]),
    "STACK": ("red", [("circle", {"center": [x, 87], "radius": 5.5}) for x in TRAINS]),
    "TANK": ("yellow", [("circle", {"center": [81, y], "radius": 11.5}) for y in (14, 48)]),
    "COOLER": ("blue", [(RECT, {"p1": [66, 69], "p2": [95, 94]})]),
    "FAN": ("blue", [("circle", {"center": [x, y], "radius": 5.2}) for x in (73.5, 87.5) for y in (75.5, 87.5)]),
    "GAS_PIPE": ("yellow", [("pline", {"vertices": [[81, 14], [81, 32], [57.5, 32]]}),
                            ("line", {"points": [[81, 48], [81, 32]]})]),
    "TRANSFORMER": ("green", [(RECT, {"p1": [x - 2.5, 53], "p2": [x + 2.5, 60]}) for x in (32,)]),
    # Front elevation of one hall bay: offset from the axis at x=135, height up.
    "HALL_SECTION": ("cyan", [("pline", {"vertices": [[122, 19], [126, 23.5], [130.5, 26.2], [135, 27],
                                                      [139.5, 26.2], [144, 23.5], [148, 19]]})]),
    # Side elevation of a boiler: plan y + 110, height up (duct rising from the turbine).
    "BOILER_SECTION": ("magenta", [("pline", {"vertices": [[158, 14], [163, 17], [170, 38], [184, 38],
                                                           [187, 27], [194, 27]]})]),
    # Heights, bottom to top: pad, tank legs, intake base, tank centre, cooler deck, intake top, stack.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (3, 9, 14, 17, 18, 29, 82)]),
}


def skyline(m, wall, roof, top, base, lo, hi, axis, smooth=False, ends=(True, True)):
    """Extrude a roof line [(along, height)] between lo and hi on the other axis."""
    at = (lambda a, y, b: (b, y, a)) if axis == "z" else (lambda a, y, b: (a, y, b))
    slopes = [(-(q[1] - p[1]), q[0] - p[0]) for p, q in zip(top, top[1:])]
    slopes = [(s, r) if r > 0 else (-s, -r) for s, r in slopes]
    if smooth:
        around = [slopes[0], *slopes, slopes[-1]]
        normals = [at(a[0] + b[0], a[1] + b[1], 0) for a, b in zip(around, around[1:])]
        m.grid(roof, [[at(a, y, b) for a, y in top] for b in (lo, hi)], [normals, normals])
    for (p, q), (s, r) in zip(zip(top, top[1:]), slopes):
        if not smooth:
            m.face(roof, [at(p[0], p[1], lo), at(q[0], q[1], lo), at(q[0], q[1], hi), at(p[0], p[1], hi)],
                   at(s, r, 0))
        for b, n in ((lo, -1), (hi, 1)):
            m.face(wall, [at(p[0], base, b), at(q[0], base, b), at(q[0], q[1], b), at(p[0], p[1], b)], at(0, 0, n))
    first, last = min(top), max(top)
    for (a, y), n, wanted in ((first, -1, ends[0]), (last, 1, ends[1])):
        if wanted:
            m.face(wall, [at(a, base, lo), at(a, base, hi), at(a, y, hi), at(a, y, lo)], at(n, 0, 0))


def build(plan):
    m = Model(MATERIALS)
    pad, legs, intake_low, tank_y, deck, intake_top, stack_top = sorted(
        i["points"][0][1] / 100 for i in plan["LEVELS"])

    # --- ground
    outline = [site(p) for p in plan["SITE"][0]["points"]]
    m.slab("Pad", outline, 0, pad)
    road = [site(p) for p in plan["ROAD"][0]["points"]]
    for (ax, az), (bx, bz) in zip(road, road[1:]):
        w = 0.022
        x0, x1, z0, z1 = min(ax, bx) - w, max(ax, bx) + w, min(az, bz) - w, max(az, bz) + w
        x1, z1 = min(x1, 0.489), min(z1, 0.489)
        m.face("Asphalt", [(x0, pad + 0.002, z0), (x1, pad + 0.002, z0), (x1, pad + 0.002, z1),
                           (x0, pad + 0.002, z1)], (0, 1, 0))

    # --- turbine hall: one vaulted bay per train
    hx, hz, hsx, hsz = rect(plan["HALL"][0])
    vault = [((x - 135) / 100, y / 100) for x, y in plan["HALL_SECTION"][0]["points"]]
    front = hz + hsz / 2
    for item in plan["STACK"]:
        x = site(item["center"])[0]
        skyline(m, "Wall", "Roof", [(x + o, y) for o, y in vault], pad, hz - hsz / 2, front, "x", True,
                (x < hx, x > hx))
        for k in range(3):  # roof skylights: the facade is hidden by the intakes
            m.box("Light", (x, max(v for _, v in vault) - 0.004, hz + (k - 1) * 0.085), (0.05, 0.010, 0.055))
        m.box("Orange", (x, 0.165, front), (0.25, 0.018, 0.006))

    # --- air intakes in front of the hall
    for item in plan["INTAKE"]:
        x, z, sx, sz = rect(item)
        m.box("Boiler", (x, pad, z), (sx * 0.55, intake_low - pad, sz * 0.6))
        m.box("Wall", (x, intake_low, z), (sx, intake_top - intake_low, sz), bevel=0.012, bottom=True)
        for i in range(3):
            m.box("Dark", (x, intake_low + 0.022 + i * 0.038, z + sz / 2), (sx * 0.84, 0.022, 0.006))
        m.box("Boiler", (x, intake_low + 0.01, (z - sz / 2 + front) / 2), (sx * 0.5, 0.07, z - sz / 2 - front))

    # --- heat recovery boilers and stacks
    profile = [((160 - x) / 100, y / 100) for x, y in plan["BOILER_SECTION"][0]["points"]][::-1]
    for item in plan["BOILER"]:
        x, z, sx, _ = rect(item)
        skyline(m, "Boiler", "Boiler", profile, pad, x - sx / 2, x + sx / 2, "z")
        for k in range(3):
            m.box("Dark", (x, 0.38, -0.13 - k * 0.05), (sx * 0.7, 0.018, 0.026))
        for s in (-1, 1):
            for k in range(4):
                m.box("Wall", (x + s * sx / 2, pad, -0.105 - k * 0.043), (0.010, 0.345, 0.010))
    for item in plan["STACK"]:
        (x, z), r = site(item["center"]), item["radius"] / 100
        bands = [(pad, "Tank"), (0.52, "Orange"), (0.60, "Tank"), (0.70, "Orange"), (stack_top, None)]
        rad = lambda y: lerp(r, r * 0.82, (y - pad) / (stack_top - pad))
        for (y0, mat), (y1, _) in zip(bands, bands[1:]):
            m.lathe(mat, (x, 0, z), (0, 1, 0), [(y0, rad(y0)), (y1, rad(y1))], 20)
        rim = rad(stack_top)
        m.hard_lathe("Dark", (x, 0, z), [(stack_top, rim), (stack_top + 0.012, rim), (stack_top + 0.012, r * 0.62),
                                          (stack_top - 0.05, r * 0.60)], 20, cap_end=True)
        m.hard_lathe("Dark", (x, 0, z), [(0.44, rad(0.44)), (0.44, r + 0.008), (0.455, r + 0.008),
                                          (0.455, rad(0.455))], 20)

    # --- spherical gas tanks
    for item in plan["TANK"]:
        (x, z), r = site(item["center"]), item["radius"] / 100
        ball = [(tank_y - r * math.cos(math.pi * k / 12), max(r * math.sin(math.pi * k / 12), 1e-4)) for k in range(13)]
        m.lathe("Tank", (x, 0, z), (0, 1, 0), ball, 24)
        m.lathe("Orange", (x, 0, z), (0, 1, 0), [(tank_y - 0.022, r * 1.02), (tank_y + 0.022, r * 1.02)], 24)
        for k in range(8):
            a = math.tau * (k + 0.5) / 8
            px, pz = x + r * 0.93 * math.cos(a), z + r * 0.93 * math.sin(a)
            m.tube("Boiler", (px, pad, pz), (px, tank_y, pz), 0.010, 6)
        m.lathe("Boiler", (x, tank_y + r - 0.004, z), (0, 1, 0), [(0, 0.022), (0.016, 0.022)], 10, cap_end=True)

    # --- gas pipes
    y = pad + 0.040
    for item in plan["GAS_PIPE"]:
        pts = [(site(p)[0], y, site(p)[1]) for p in item["points"]]
        for p, q in zip(pts, pts[1:]):
            m.tube("GasPipe", p, q, 0.018, 8)

    # --- air-cooled condenser
    x, z, sx, sz = rect(plan["COOLER"][0])
    for dx in (-1, 0, 1):
        for dz in (-1, 1):
            m.box("Boiler", (x + dx * sx * 0.44, pad, z + dz * sz * 0.42), (0.020, deck - pad, 0.020))
    m.box("Boiler", (x, deck, z), (sx, 0.05, sz), bottom=True)
    for item in plan["FAN"]:
        (fx, fz), r = site(item["center"]), item["radius"] / 100
        top = deck + 0.05
        m.hard_lathe("Wall", (fx, top, fz), [(0, r), (0.022, r), (0.022, r * 0.86), (0.004, r * 0.86)], 14)
        m.lathe("Dark", (fx, top, fz), (0, 1, 0), [(0.004, r * 0.86)], 14, cap_end=True)
        for k in range(2):
            size = (r * 1.6, 0.006, 0.014) if k else (0.014, 0.006, r * 1.6)
            m.box("Wall", (fx, top + 0.006, fz), size)

    # --- step-up transformer between the boilers
    for item in plan["TRANSFORMER"]:
        x, z, sx, sz = rect(item)
        m.box("Dark", (x, pad, z), (sx, 0.05, sz), bevel=0.006)
        for d in (-1, 0, 1):
            m.lathe("Orange", (x, pad + 0.05, z + d * sz * 0.3), (0, 1, 0), [(0, 0.005), (0.026, 0.005)], 6, cap_end=True)
    return m


if __name__ == "__main__":
    run_pipeline("gas", "GEONEXUS - CENTRALE A GAS A CICLO COMBINATO", PLAN, build, MATERIALS, BUDGET, soil="#57503F")
