#!/usr/bin/env python3
"""Coal power station with coal yard and inclined conveyor (slot `coal`).

Run the phases in order from `native/`:
python tools/asset_coal.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, rect, run_pipeline, site, smoothstep
from surface_kit import dressed

BUDGET = 4000
MATERIALS = dressed({
    "Pad": {"color": "#7B7A70", "roughness": 0.94, "metallic": 0.0, "variation": ("#5F5E56", 0.55, 5)},
    "Asphalt": {"color": "#3A3C3F", "roughness": 0.94, "metallic": 0.0},
    "Brick": {"color": "#9A5138", "roughness": 0.80, "metallic": 0.0, "variation": ("#7A3D2A", 0.5, 7)},
    "Wall": {"color": "#D8D2C4", "roughness": 0.68, "metallic": 0.05, "variation": ("#B3AC9C", 0.45, 6)},
    "Roof": {"color": "#47525A", "roughness": 0.52, "metallic": 0.35, "variation": ("#363F46", 0.5, 5)},
    "Steel": {"color": "#8796A0", "roughness": 0.45, "metallic": 0.55, "variation": ("#66747E", 0.5, 6)},
    "Coal": {"color": "#1B1C1F", "roughness": 0.88, "metallic": 0.05, "variation": ("#34363A", 0.5, 9)},
    "Concrete": {"color": "#C9C5BB", "roughness": 0.86, "metallic": 0.0, "variation": ("#A29E94", 0.45, 5)},
    "Red": {"color": "#C0392B", "roughness": 0.55, "metallic": 0.0},
    "Yellow": {"color": "#E9B32A", "roughness": 0.45, "metallic": 0.15},
    "Dark": {"color": "#2C3238", "roughness": 0.80, "metallic": 0.20},
    "Light": {"color": "#FFDF9A", "roughness": 0.30, "metallic": 0.0, "emissive": "#FFC860"},
})

RECT = "rectang"
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [8, 1], [92, 1], [96.5, 3.5], [99, 8], [99, 92], [96.5, 96.5], [92, 99],
        [8, 99], [3.5, 96.5], [1, 92], [1, 8], [3.5, 3.5]], "closed": True})]),
    "ROAD": ("30", [(RECT, {"p1": [53, 2], "p2": [58, 98]})]),
    # Power block, front to back: turbine hall, boiler house, filter, chimney.
    "TURBINE_HALL": ("cyan", [(RECT, {"p1": [5, 7], "p2": [49, 26]})]),
    "BOILER_HOUSE": ("magenta", [(RECT, {"p1": [8, 26], "p2": [38, 54]})]),
    "BUNKER_BAY": ("magenta", [(RECT, {"p1": [38, 29], "p2": [48, 51]})]),
    "FILTER": ("blue", [(RECT, {"p1": [10, 58], "p2": [36, 74]})]),
    "CHIMNEY": ("red", [("circle", {"center": [23, 86], "radius": 6.5})]),
    "TRANSFORMER": ("green", [(RECT, {"p1": [43, y], "p2": [49, y + 9]}) for y in (59, 73)]),
    "SILO": ("yellow", [("circle", {"center": [x, 86], "radius": 6}) for x in (67, 82)]),
    # Coal yard: two ridges with the stacker running between them.
    "PILE": ("30", [(RECT, {"p1": [61, 6], "p2": [75, 60]}), (RECT, {"p1": [84, 6], "p2": [97, 60]})]),
    "TRACK": ("white", [("line", {"points": [[79.5, 5], [79.5, 66]]})]),
    "STACKER": ("yellow", [("circle", {"center": [79.5, 34], "radius": 3.5})]),
    "TRANSFER": ("green", [(RECT, {"p1": [75, 65], "p2": [84, 74]})]),
    "CONVEYOR": ("green", [("line", {"points": [[77, 68], [45, 42]]})]),
    # Heights: pad, conveyor start, filter hoppers, hall eaves, hall ridge, filter top,
    # conveyor end, bunker roof, boiler shoulder, boiler roof, chimney.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]})
                         for h in (3, 11, 12, 17, 21, 28, 36, 43, 50, 57, 93)]),
}


def pile(m, item, base, height):
    """Coal ridge with rounded ends and a slightly uneven crest."""
    x, z, sx, sz = rect(item)
    rows = []
    for j in range(17):
        v = -math.cos(math.pi * j / 16)  # denser rows on the rounded ends
        dz = v * sz / 2
        over = max(0.0, abs(dz) - (sz / 2 - sx / 2)) / (sx / 2)
        half = sx / 2 * math.sqrt(max(0.0, 1 - over * over)) + 1e-4
        crest = height * (half / (sx / 2)) * (1 + 0.09 * math.sin(dz * 34 + x * 20) + 0.05 * math.sin(dz * 71))
        rows.append([(x + u * half, base + crest * smoothstep(1 - abs(u) ** 1.25), z + dz)
                     for u in (-1, -0.72, -0.42, -0.16, 0.16, 0.42, 0.72, 1)])
    m.grid("Coal", rows)


def build(plan):
    m = Model(MATERIALS)
    (pad, belt_low, hopper, eaves, ridge, filter_top, belt_high, bunker_top,
     shoulder, boiler_top, chimney_top) = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])

    # --- ground
    m.slab("Pad", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)
    x, z, sx, sz = rect(plan["ROAD"][0])
    m.face("Asphalt", [(x + a * sx / 2, pad + 0.002, z + b * sz / 2)
                       for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))

    # --- turbine hall: pitched roof, glazed front
    x, z, sx, sz = rect(plan["TURBINE_HALL"][0])
    front, back = z + sz / 2, z - sz / 2
    m.box("Wall", (x, pad, z), (sx, eaves - pad, sz))
    for side in (1, -1):
        edge = z + side * (sz / 2 + 0.008)
        m.face("Roof", [(x - sx / 2 - 0.008, eaves, edge), (x + sx / 2 + 0.008, eaves, edge),
                        (x + sx / 2 + 0.008, ridge, z), (x - sx / 2 - 0.008, ridge, z)], (0, sz / 2, side * (ridge - eaves)))
        m.face("Wall", [(x + side * sx / 2, eaves, front), (x + side * sx / 2, eaves, back),
                        (x + side * sx / 2, ridge, z)], (side, 0, 0))
    for k in range(7):
        m.box("Light", (x + (k - 3) * 0.058, 0.085, front), (0.036, 0.050, 0.006))
    m.box("Brick", (x, pad, front), (sx + 0.006, 0.030, 0.008))
    m.box("Steel", (x, ridge - 0.012, z), (sx * 0.8, 0.026, 0.035), bevel=0.006)

    # --- boiler house: two stepped volumes with vertical ribs and lit stair tower
    x, z, sx, sz = rect(plan["BOILER_HOUSE"][0])
    m.box("Brick", (x, pad, z), (sx, shoulder - pad, sz), bevel=0.008)
    m.box("Steel", (x, shoulder, z), (sx * 0.80, boiler_top - shoulder, sz * 0.72), bevel=0.012)
    for k in range(5):
        for s in (-1, 1):
            m.box("Wall", (x + (k - 2) * sx * 0.22, ridge if s > 0 else pad, z + s * sz / 2),
                  (0.012, shoulder - 0.014 - (ridge if s > 0 else pad), 0.012))
    for k in range(3):
        m.box("Wall", (x - sx / 2, pad, z + (k - 1) * sz * 0.36), (0.012, shoulder - 0.014 - pad, 0.012))
    for k in range(4):
        m.box("Light", (x + (k - 1.5) * sx * 0.22, 0.30, z + sz / 2), (0.034, 0.11, 0.006))
    for k in range(3):
        m.box("Dark", (x + (k - 1) * sx * 0.24, boiler_top, z), (0.045, 0.022, sz * 0.5), bevel=0.004)
    bx, bz, bsx, bsz = rect(plan["BUNKER_BAY"][0])
    m.box("Wall", (bx, pad, bz), (bsx, bunker_top - pad, bsz), bevel=0.008)
    for k in range(3):
        m.box("Dark", (bx + bsx / 2, 0.10 + k * 0.075, bz + 0.03), (0.006, 0.030, bsz * 0.6))

    # --- electrostatic filter on hoppers, with the flue to the chimney
    x, z, sx, sz = rect(plan["FILTER"][0])
    m.box("Steel", (x, hopper, z), (sx, filter_top - hopper, sz), bevel=0.010, bottom=True)
    for i in (-1, 0, 1):
        for j in (-1, 1):
            c = (x + i * sx * 0.32, z + j * sz * 0.25)
            m.lathe("Dark", (c[0], 0, c[1]), (0, 1, 0), [(pad + 0.02, 0.010), (hopper, 0.036)], 8)
            m.box("Dark", (x + i * sx * 0.47, pad, z + j * sz * 0.44), (0.012, hopper - pad, 0.012))
        m.box("Dark", (x + i * sx * 0.32, filter_top, z), (0.045, 0.016, sz * 0.7))
    boiler_back = rect(plan["BOILER_HOUSE"][0])
    m.beam("Steel", (x, 0.20, boiler_back[1] - boiler_back[3] / 2 + 0.01), (x, 0.16, z + sz / 2 - 0.01), 0.14, 0.09)
    (cx, cz), r = site(plan["CHIMNEY"][0]["center"]), plan["CHIMNEY"][0]["radius"] / 100
    m.beam("Steel", (x, 0.15, z - sz / 2 + 0.01), (cx, 0.13, cz + r * 0.6), 0.09, 0.08)

    # --- chimney with aviation bands
    rad = lambda y: r * lerp(1.0, 0.62, ((y - pad) / (chimney_top - pad)) ** 0.8)
    levels = [(pad, "Concrete"), (0.30, "Concrete"), (0.58, "Red"), (0.67, "Concrete"), (0.76, "Red"),
              (0.85, "Concrete"), (chimney_top, None)]
    for (y0, mat), (y1, _) in zip(levels, levels[1:]):
        m.lathe(mat, (cx, 0, cz), (0, 1, 0), [(y0, rad(y0)), ((y0 + y1) / 2, rad((y0 + y1) / 2)), (y1, rad(y1))], 24)
    rim = rad(chimney_top)
    m.hard_lathe("Dark", (cx, 0, cz), [(chimney_top, rim), (chimney_top, rim + 0.005), (chimney_top + 0.014, rim + 0.005),
                                       (chimney_top + 0.014, rim * 0.72), (chimney_top - 0.04, rim * 0.70)], 24, cap_end=True)
    for y in (0.44, 0.72):
        m.hard_lathe("Dark", (cx, 0, cz), [(y, rad(y)), (y, rad(y) + 0.010), (y + 0.010, rad(y) + 0.010),
                                           (y + 0.010, rad(y))], 24)

    # --- ash silos
    for item in plan["SILO"]:
        (sx0, sz0), r = site(item["center"]), item["radius"] / 100
        m.hard_lathe("Concrete", (sx0, 0, sz0), [(pad, r), (0.24, r)], 20)
        m.hard_lathe("Steel", (sx0, 0, sz0), [(0.24, r + 0.004), (0.29, 0.012), (0.305, 0.012)], 20, cap_end=True)
        m.hard_lathe("Red", (sx0, 0, sz0), [(0.20, r + 0.002), (0.222, r + 0.002)], 20)
    a, b = (site(i["center"]) for i in plan["SILO"])
    m.beam("Dark", (a[0], 0.262, a[1]), (b[0], 0.262, b[1]), 0.022, 0.012)

    # --- step-up transformers
    for item in plan["TRANSFORMER"]:
        x, z, sx, sz = rect(item)
        m.box("Steel", (x, pad, z), (sx, 0.055, sz * 0.7), bevel=0.006)
        for d in (-1, 0, 1):
            m.box("Dark", (x + d * sx * 0.32, pad, z + sz * 0.42), (0.010, 0.045, 0.012))
            m.hard_lathe("Red", (x + d * sx * 0.3, 0, z), [(pad + 0.055, 0.006), (pad + 0.085, 0.006)], 6, cap_end=True)

    # --- coal yard
    for item, height in zip(plan["PILE"], (0.115, 0.095)):
        pile(m, item, pad, height)
    (tx, tz0), (_, tz1) = (site(p) for p in plan["TRACK"][0]["points"])
    for s in (-1, 1):
        m.box("Steel", (tx + s * 0.012, pad, (tz0 + tz1) / 2), (0.005, 0.006, abs(tz1 - tz0)))
    (kx, kz), kr = site(plan["STACKER"][0]["center"]), plan["STACKER"][0]["radius"] / 100
    m.box("Yellow", (kx, pad + 0.006, kz), (0.05, 0.035, 0.085), bevel=0.006)
    m.hard_lathe("Yellow", (kx, 0, kz), [(pad + 0.04, kr * 0.7), (0.13, kr * 0.45)], 10, cap_end=True)
    m.box("Wall", (kx, 0.13, kz), (0.036, 0.032, 0.044), bevel=0.004)
    m.beam("Yellow", (kx - 0.02, 0.150, kz + 0.02), (kx - 0.13, 0.185, kz + 0.11), 0.018, 0.016)
    m.beam("Yellow", (kx, 0.150, kz), (kx + 0.055, 0.165, kz - 0.045), 0.018, 0.016)
    m.box("Dark", (kx + 0.055, 0.145, kz - 0.045), (0.034, 0.034, 0.034))
    for tip in ((kx - 0.10, 0.176, kz + 0.085), (kx + 0.05, 0.164, kz - 0.04)):
        m.tube("Dark", (kx, 0.215, kz), tip, 0.0028, 4)
    m.box("Yellow", (kx, 0.16, kz), (0.010, 0.058, 0.010))

    # --- conveyor gallery from the transfer house to the bunker
    x, z, sx, sz = rect(plan["TRANSFER"][0])
    m.box("Wall", (x, pad, z), (sx, 0.17 - pad, sz), bevel=0.006)
    m.box("Steel", (x, 0.17, z), (sx * 0.8, 0.012, sz * 0.8))
    (ax, az), (bx, bz) = (site(p) for p in plan["CONVEYOR"][0]["points"])
    start, end = (ax, belt_low, az), (bx, belt_high, bz)
    m.beam("Yellow", start, end, 0.046, 0.036)
    lift = lambda p: (p[0], p[1] + 0.036, p[2])
    m.beam("Steel", lift(start), lift(end), 0.054, 0.008)
    for t in (0.20, 0.56):
        px, py, pz = (lerp(p, q, t) for p, q in zip(start, end))
        dx, dz = (bz - az), -(bx - ax)
        k = 0.028 / math.hypot(dx, dz)
        for s in (-1, 1):
            m.tube("Dark", (px + s * dx * k * 0.9, pad, pz + s * dz * k * 0.9), (px + s * dx * k * 0.5, py + 0.004, pz + s * dz * k * 0.5), 0.006, 6)
    return m


if __name__ == "__main__":
    run_pipeline("coal", "GEONEXUS - CENTRALE A CARBONE", PLAN, build, MATERIALS, BUDGET, soil="#57503F")
