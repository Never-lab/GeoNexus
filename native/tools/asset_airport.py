#!/usr/bin/env python3
"""Regional airport: runway, terminal, control tower (slot `airport`); runway towards +Z.

Run the phases in order from `native/`:
python tools/asset_airport.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, rect, run_pipeline, site
from settlement_kit import SOIL, strip
from surface_kit import dressed

BUDGET = 3200
MATERIALS = dressed({
    "Grass": {"color": "#6E7F4E", "roughness": 0.95, "metallic": 0.0, "variation": ("#53643A", 0.6, 6)},
    "Apron": {"color": "#7D8387", "roughness": 0.93, "metallic": 0.0, "variation": ("#666C70", 0.5, 6)},
    "Asphalt": {"color": "#2E3338", "roughness": 0.94, "metallic": 0.0},
    "White": {"color": "#EDEEE9", "roughness": 0.50, "metallic": 0.05, "variation": ("#CFD1CB", 0.35, 5)},
    "Blue": {"color": "#2D6FB0", "roughness": 0.45, "metallic": 0.25},
    "Cladding": {"color": "#EDEEE9", "roughness": 0.50, "metallic": 0.05},
    "Roof": {"color": "#2D6FB0", "roughness": 0.50, "metallic": 0.20},
    "Ochre": {"color": "#D9992E", "roughness": 0.60, "metallic": 0.10},
    "Red": {"color": "#B93A2B", "roughness": 0.60, "metallic": 0.10},
    "Steel": {"color": "#8C98A1", "roughness": 0.45, "metallic": 0.55},
    "GlassBlue": {"color": "#3A73A0", "roughness": 0.14, "metallic": 0.65, "variation": ("#24496A", 0.4, 4)},
    "Window": {"color": "#2F4354", "roughness": 0.12, "metallic": 0.50},
    "Light": {"color": "#FFE2A0", "roughness": 0.30, "metallic": 0.0, "emissive": "#FFC65C"},
})

RECT = "rectang"
GATES = (31, 57.5)
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [8, 2], [92, 2], [98, 8], [98, 92], [92, 98], [8, 98], [2, 92], [2, 8]], "closed": True})]),
    "RUNWAY": ("30", [(RECT, {"p1": [3.5, 8], "p2": [96.5, 21]})]),
    "TAXIWAY": ("30", [(RECT, {"p1": [8, 28], "p2": [92, 34]}), (RECT, {"p1": [8, 21], "p2": [15, 28]}),
                       (RECT, {"p1": [85, 21], "p2": [92, 28]})]),
    "APRON": ("white", [(RECT, {"p1": [8, 34], "p2": [92, 66]})]),
    "ACCESS": ("30", [(RECT, {"p1": [4, 87], "p2": [74, 94]})]),
    "TERMINAL": ("yellow", [(RECT, {"p1": [18, 66], "p2": [72, 82]})]),
    # Jet bridges: from the terminal front to the aircraft door.
    "BRIDGE": ("magenta", [("line", {"points": [[x + 8, 67], [x + 2.6, 57]]}) for x in GATES]),
    # Aircraft: tail -> nose lines, the length of the line is the fuselage.
    "AIRCRAFT": ("cyan", [("line", {"points": [[x, 35.5], [x, 62]]}) for x in GATES]
                 + [("line", {"points": [[72, 14.5], [45, 14.5]]})]),
    "CONTROL_TOWER": ("red", [("circle", {"center": [83, 72], "radius": 3.4})]),
    "HANGAR": ("magenta", [(RECT, {"p1": [77, 80], "p2": [95, 94]})]),
    "FUEL": ("blue", [("circle", {"center": c, "radius": 4}) for c in ((10, 71.5), (10, 81))]),
    # Heights: ground, terminal eaves (back, front), hangar crown, tower cab, tower top.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (2, 11, 17, 19, 42, 51)]),
}


def paint(m, material, x, z, sx, sz, y):
    """Flat axis-aligned marking."""
    m.face(material, [(x + a * sx / 2, y, z + b * sz / 2) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))


def vault(m, material, wall, x0, x1, profile, base):
    """Roof extruded along x over a (z, y) profile, with both end walls."""
    m.grid(material, [[(x, y, z) for z, y in profile] for x in (x0, x1)])
    for x, s in ((x0, -1), (x1, 1)):
        inset = x - s * 0.001
        m.face(wall, [(inset, base, profile[0][0]), *[(inset, y, z) for z, y in profile], (inset, base, profile[-1][0])], (s, 0, 0))


def aircraft(m, tail, nose, ground):
    """Parked airliner reduced to the silhouette of the `airliner` slot."""
    length = math.dist(tail, nose)
    f = ((nose[0] - tail[0]) / length, (nose[1] - tail[1]) / length)
    r, axis = length * 0.064, ground + length * 0.125
    at = lambda along, side, up=0.0: (tail[0] + f[0] * along * length - f[1] * side * length, axis + up * length,
                                      tail[1] + f[1] * along * length + f[0] * side * length)
    direction = (f[0], 0, f[1])
    m.lathe("Blue", at(0, 0, 0.02), (f[0], -0.09, f[1]), [(0, r * 0.25), (length * 0.24, r)], 10, cap_start=True)
    m.lathe("White", at(0.22, 0), direction, [(0, r * 0.98), (length * 0.62, r), (length * 0.71, r * 0.72), (length * 0.78, 0.001)], 10)
    for s in (-1, 1):
        m.wing("White", (at(0.62, 0, -0.02), at(0.42, 0, -0.02)), (at(0.36, s * 0.44, 0.02), at(0.29, s * 0.44, 0.02)), 0.010, 0.003)
        m.wing("White", (at(0.14, 0, 0.03), at(0.04, 0, 0.03)), (at(0.05, s * 0.17, 0.04), at(0.01, s * 0.17, 0.04)), 0.005, 0.002)
        m.lathe("Steel", at(0.47, s * 0.17, -0.065), direction, [(0, r * 0.38), (length * 0.13, r * 0.52)], 7, cap_end=True)
    m.wing("Blue", (at(0.18, 0, 0.05), at(0.02, 0, 0.05)), (at(0.05, 0, 0.25), at(-0.01, 0, 0.25)), 0.007, 0.003, up=(-f[1], 0, f[0]))
    m.lathe("Window", at(0.915, 0, 0.018), direction, [(0, r * 0.74), (length * 0.03, r * 0.45)], 8)
    for along, side in ((0.85, 0), (0.45, 0.06), (0.45, -0.06)):
        x, _, z = at(along, side)
        m.box("Steel", (x, ground, z), (0.007, axis - ground - r * 0.6, 0.007))


def build(plan):
    m = Model(MATERIALS)
    pad, back, front, crown, cab, top = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    m.slab("Grass", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)
    apron = pad + 0.003
    for layer, material, y in (("APRON", "Apron", apron), ("TAXIWAY", "Asphalt", pad + 0.004), ("RUNWAY", "Asphalt", pad + 0.005),
                               ("ACCESS", "Asphalt", pad + 0.003)):
        for item in plan[layer]:
            strip(m, material, item, y)

    # --- runway markings and edge lights
    x, z, sx, sz = rect(plan["RUNWAY"][0])
    y = pad + 0.0075
    for k in range(9):
        paint(m, "White", x + (k - 4) * sx * 0.083, z, sx * 0.045, 0.007, y)
    for s in (-1, 1):
        paint(m, "White", x, z + s * sz * 0.455, sx * 0.97, 0.004, y)
        for k in range(6):
            paint(m, "White", x + s * sx * 0.447, z + (k - 2.5) * sz * 0.135, 0.050, 0.008, y)
        for k in range(10):
            m.box("Light", (x + (k - 4.5) * sx * 0.105, pad, z + s * (sz / 2 + 0.008)), (0.009, 0.012, 0.007))
    x, z, sx, _ = rect(plan["TAXIWAY"][0])
    paint(m, "Ochre", x, z, sx * 0.93, 0.006, y)
    for item in plan["TAXIWAY"][1:]:
        cx, cz, _, cs = rect(item)
        paint(m, "Ochre", cx, cz + 0.012, 0.006, cs + 0.035, y)
    for item in plan["AIRCRAFT"][:-1]:
        cx, _ = site(item["points"][0])
        paint(m, "Ochre", cx, 0.02, 0.005, 0.30, y)

    # --- terminal: rising wave roof over a lit glass front
    x, z, sx, sz = rect(plan["TERMINAL"][0])
    x0, x1, zb, zf = x - sx / 2, x + sx / 2, z - sz / 2, z + sz / 2
    m.face("White", [(x0 - 0.008, pad, zb), (x1 + 0.008, pad, zb), (x1 + 0.008, back + 0.004, zb), (x0 - 0.008, back + 0.004, zb)], (0, 0, -1))
    m.face("GlassBlue", [(x0, pad, zf), (x1, pad, zf), (x1, front, zf), (x0, front, zf)], (0, 0, 1))
    roof = [(lerp(zf + 0.022, zb, t), lerp(front, back, t) + 0.030 * math.sin(math.pi * t)) for t in (k / 7 for k in range(8))]
    vault(m, "Cladding", "White", x0 - 0.008, x1 + 0.008, [(zz, yy + 0.004) for zz, yy in roof], pad)
    for px in (x0 - 0.002, x1 + 0.002):  # end walls carry the canopy: give them thickness
        m.box("White", (px, pad, zf + 0.011), (0.010, front - pad + 0.002, 0.0215))
    m.box("Blue", (x, front - 0.004, zf + 0.022), (sx + 0.018, 0.010, 0.006), bottom=True)
    m.face("White", [(x0 - 0.008, front + 0.001, zf), (x1 + 0.008, front + 0.001, zf), (x1 + 0.008, front + 0.001, zf + 0.022), (x0 - 0.008, front + 0.001, zf + 0.022)], (0, -1, 0))
    bays = 12
    for k in range(bays):
        cx = x0 + (k + 0.5) * sx / bays
        for y0, y1, lit in ((pad + 0.012, pad + 0.055, k % 4 != 1), (pad + 0.072, front - 0.018, k % 3 == 0)):
            m.face("Light" if lit else "Window", [(cx - sx / bays * 0.40, y0, zf + 0.0015), (cx + sx / bays * 0.40, y0, zf + 0.0015),
                                                  (cx + sx / bays * 0.40, y1, zf + 0.0015), (cx - sx / bays * 0.40, y1, zf + 0.0015)], (0, 0, 1))
        m.face("Light" if k % 3 == 1 else "Window", [(cx - sx / bays * 0.32, pad + 0.022, zb - 0.0015), (cx + sx / bays * 0.32, pad + 0.022, zb - 0.0015),
                                                     (cx + sx / bays * 0.32, pad + 0.062, zb - 0.0015), (cx - sx / bays * 0.32, pad + 0.062, zb - 0.0015)], (0, 0, -1))
    # skylights follow the slope of the roof
    for k in range(4):
        cx = x0 + (k + 0.5) * sx / 4
        (za, ya), (zc, yc) = roof[2], roof[4]
        m.face("Window", [(cx - 0.035, ya + 0.0065, za), (cx + 0.035, ya + 0.0065, za), (cx + 0.035, yc + 0.0065, zc), (cx - 0.035, yc + 0.0065, zc)],
               (0, za - zc, yc - ya))

    for item in plan["BRIDGE"]:
        (ax, az), (bx, bz) = (site(p) for p in item["points"])
        m.beam("Steel", (ax, pad + 0.042, az), (bx, pad + 0.036, bz), 0.018, 0.022)
        m.box("White", (bx, pad + 0.032, bz), (0.026, 0.030, 0.024), bottom=True)
        m.box("Steel", (lerp(ax, bx, 0.8), pad, lerp(az, bz, 0.8)), (0.010, 0.038, 0.010))
    for item in plan["AIRCRAFT"]:
        aircraft(m, *(site(p) for p in item["points"]), pad + 0.005)

    # --- control tower: tapered shaft, flared glass cab, mast
    (x, z), r = site(plan["CONTROL_TOWER"][0]["center"]), plan["CONTROL_TOWER"][0]["radius"] / 100
    m.box("White", (x, pad, z), (r * 3.4, 0.050, r * 3.0), bevel=0.004)
    m.box("Light", (x, pad + 0.016, z + r * 1.5), (r * 2.4, 0.016, 0.004))
    m.hard_lathe("White", (x, 0, z), [(pad + 0.05, r * 0.92), (cab - 0.05, r * 0.70), (cab, r * 1.35)], 12)
    m.hard_lathe("Red", (x, 0, z), [(cab - 0.105, r * 0.80), (cab - 0.080, r * 0.79)], 12)
    m.hard_lathe("Window", (x, 0, z), [(cab, r * 1.35), (cab + 0.045, r * 1.62)], 12)
    m.hard_lathe("Light", (x, 0, z), [(cab + 0.004, r * 1.40), (cab + 0.012, r * 1.45)], 12)
    m.hard_lathe("White", (x, 0, z), [(cab + 0.045, r * 1.62), (cab + 0.045, r * 1.78), (cab + 0.056, r * 1.78), (cab + 0.066, r * 0.8)], 12, cap_end=True)
    m.tube("Red", (x, cab + 0.066, z), (x, top, z), 0.004, 5)

    # --- hangar with a barrel roof, open door towards the apron
    x, z, sx, sz = rect(plan["HANGAR"][0])
    spring = pad + 0.075
    arc = [(-sx / 2 * math.cos(a), spring + (crown - spring) * math.sin(a)) for a in (math.pi * k / 8 for k in range(9))]
    m.grid("Roof", [[(x + u, y, z + s * (sz / 2 + 0.001)) for u, y in arc] for s in (-1, 1)])
    for s in (-1, 1):
        m.face("White", [(x + s * sx / 2, pad, z - sz / 2), (x + s * sx / 2, pad, z + sz / 2), (x + s * sx / 2, spring, z + sz / 2),
                         (x + s * sx / 2, spring, z - sz / 2)], (s, 0, 0))
        m.face("White", [(x - sx / 2, pad, z + s * sz / 2), *[(x + u, y, z + s * sz / 2) for u, y in arc], (x + sx / 2, pad, z + s * sz / 2)], (0, 0, s))
    m.box("Window", (x, pad, z + sz / 2), (sx * 0.76, 0.084, 0.003))
    m.box("Light", (x, pad + 0.084, z + sz / 2), (sx * 0.76, 0.012, 0.005))

    # --- fuel farm
    for item in plan["FUEL"]:
        (x, z), r = site(item["center"]), item["radius"] / 100
        m.hard_lathe("White", (x, 0, z), [(pad, r), (pad + 0.065, r), (pad + 0.080, r * 0.25)], 14, cap_end=True)
        m.hard_lathe("Red", (x, 0, z), [(pad + 0.040, r * 1.012), (pad + 0.050, r * 1.012)], 14)

    # --- car park on the access road
    x, z, sx, _ = rect(plan["ACCESS"][0])
    for k in range(14):
        if k % 5 != 3:
            m.box(("White", "Blue", "Red", "Steel")[k * 3 % 4], (x - sx * 0.46 + k * sx * 0.071, pad + 0.003, z + 0.016 * (-1) ** (k // 7)),
                  (0.013, 0.012, 0.026), bevel=0.003)
    return m


if __name__ == "__main__":
    run_pipeline("airport", "GEONEXUS - AEROPORTO", PLAN, build, MATERIALS, BUDGET, soil=SOIL)
