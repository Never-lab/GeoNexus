#!/usr/bin/env python3
"""Sovereign AI data centre: twin halls around a neural core (slot `ai_datacenter`).

Every `Light*` material is switched off by the engine in standby and while
under construction; the pulsing ring around the core is spawned by the engine.

Run the phases in order from `native/`:
python tools/asset_ai_datacenter.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, rect, run_pipeline, site
from surface_kit import dressed

BUDGET = 4000
MATERIALS = dressed({
    "Pad": {"color": "#6B7178", "roughness": 0.90, "metallic": 0.0, "variation": ("#565C63", 0.5, 6)},
    "Asphalt": {"color": "#3A4046", "roughness": 0.94, "metallic": 0.0},
    "Obsidian": {"color": "#37425F", "roughness": 0.22, "metallic": 0.70, "variation": ("#475478", 0.4, 4)},
    "Panel": {"color": "#C9D0D8", "roughness": 0.45, "metallic": 0.35, "variation": ("#A8B0B9", 0.4, 6)},
    "Cooler": {"color": "#8E9AA5", "roughness": 0.45, "metallic": 0.60},
    "Dark": {"color": "#14181F", "roughness": 0.75, "metallic": 0.20},
    "Glass": {"color": "#3E5C86", "roughness": 0.10, "metallic": 0.60},
    "Amber": {"color": "#D99A35", "roughness": 0.45, "metallic": 0.30},
    "LightCyan": {"color": "#5FE6FF", "roughness": 0.25, "metallic": 0.0, "emissive": "#38D6F5"},
    "LightViolet": {"color": "#B388FF", "roughness": 0.25, "metallic": 0.0, "emissive": "#9A62FF"},
})

RECT = "rectang"
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [8, 1], [92, 1], [96.5, 3.5], [99, 8], [99, 92], [96.5, 96.5], [92, 99],
        [8, 99], [3.5, 96.5], [1, 92], [1, 8], [3.5, 3.5]], "closed": True})]),
    "PLAZA": ("30", [(RECT, {"p1": [40, 2], "p2": [60, 98]})]),
    "HALL": ("cyan", [(RECT, {"p1": [5, 9], "p2": [37, 91]}), (RECT, {"p1": [63, 9], "p2": [95, 91]})]),
    "CORE": ("magenta", [("circle", {"center": [50, 52], "radius": 8})]),
    "BRIDGE": ("magenta", [("line", {"points": [[36, y], [64, y]]}) for y in (52,)]),
    "LOBBY": ("green", [(RECT, {"p1": [42, 13], "p2": [58, 29]})]),
    "GENERATOR": ("yellow", [(RECT, {"p1": [43, y], "p2": [57, y + 6]}) for y in (70, 79, 88)]),
    "COOLER": ("blue", [("circle", {"center": [x, y], "radius": 5.6})
                        for x in (14.5, 27.5, 72.5, 85.5) for y in (22, 41, 60, 79)]),
    # Heights: pad, lobby top, bridge, hall roof, core top.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (3, 13, 17, 25, 78)]),
}


def build(plan):
    m = Model(MATERIALS)
    pad, lobby_top, bridge_y, roof, core_top = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    m.slab("Pad", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)
    x, z, sx, sz = rect(plan["PLAZA"][0])
    m.face("Asphalt", [(x + a * sx / 2, pad + 0.002, z + b * sz / 2)
                       for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))

    # --- server halls: plinth, obsidian body, lit fins and roof line
    for item in plan["HALL"]:
        x, z, sx, sz = rect(item)
        inner = -1 if x > 0 else 1
        m.box("Panel", (x, pad, z), (sx + 0.012, 0.030, sz + 0.012), bevel=0.004)
        m.box("Obsidian", (x, pad + 0.030, z), (sx, roof - pad - 0.030, sz), bevel=0.014)
        for k in range(6):
            fx = x + (k - 2.5) * sx * 0.155
            m.box("LightCyan" if k % 2 else "LightViolet", (fx, 0.080, z + sz / 2), (0.010, 0.120, 0.005))
        m.box("Panel", (x, 0.215, z + sz / 2), (sx * 0.92, 0.012, 0.010))
        for side, count in ((inner, 7), (-inner, 7)):
            for k in range(count):
                fz = z + (k - (count - 1) / 2) * sz * 0.135
                mat = "LightViolet" if k % 3 == 1 else "Glass"
                m.box(mat, (x + side * sx / 2, 0.085, fz), (0.005, 0.100, 0.062))
        for k in (-1, 1):
            m.box("LightCyan", (x + k * sx * 0.47, roof - 0.002, z), (0.006, 0.006, sz * 0.92))

    # --- rooftop chillers
    for item in plan["COOLER"]:
        (cx, cz), r = site(item["center"]), item["radius"] / 100
        m.box("Cooler", (cx, roof, cz), (r * 2.2, 0.026, r * 2.8), bevel=0.004)
        top = roof + 0.026
        m.hard_lathe("Panel", (cx, 0, cz), [(top, r), (top + 0.014, r), (top + 0.014, r * 0.84), (top + 0.003, r * 0.84)], 10)
        m.lathe("Dark", (cx, 0, cz), (0, 1, 0), [(top + 0.001, r * 0.84), (top + 0.003, r * 0.84)], 10, cap_end=True)
        for size in ((r * 1.5, 0.005, 0.010), (0.010, 0.005, r * 1.5)):
            m.box("Cooler", (cx, top + 0.004, cz), size)

    # --- neural core
    (cx, cz), r = site(plan["CORE"][0]["center"]), plan["CORE"][0]["radius"] / 100
    m.hard_lathe("Panel", (cx, 0, cz), [(pad, r * 1.35), (pad + 0.030, r * 1.35), (pad + 0.045, r * 1.15)], 20, cap_end=True)
    floors = 7
    pitch = (core_top - 0.10 - pad) / floors
    taper = lambda y: r * (1 - 0.28 * (y - pad) / (core_top - pad))
    for k in range(floors):
        y = pad + 0.045 + pitch * k
        a, b = y + pitch * 0.30, y + pitch
        m.lathe("LightViolet" if k == floors - 1 else "LightCyan", (cx, 0, cz), (0, 1, 0), [(y, taper(y) * 0.95), (a, taper(a) * 0.95)], 14)
        m.hard_lathe("Obsidian", (cx, 0, cz), [(a, taper(a) * 0.95), (a, taper(a)), (b, taper(b)), (b, taper(b) * 0.95)], 14)
    y = pad + 0.045 + pitch * floors
    m.hard_lathe("Panel", (cx, 0, cz), [(y, taper(y) * 0.95), (y + 0.018, taper(y) * 0.8)], 20, cap_end=True)
    m.hard_lathe("LightViolet", (cx, 0, cz), [(y + 0.018, 0.018), (core_top + 0.02, 0.004)], 8, cap_end=True)
    for a in range(4):
        ang = math.pi / 4 + a * math.pi / 2
        dx, dz = math.cos(ang), math.sin(ang)
        m.tube("Panel", (cx + dx * r * 1.7, pad, cz + dz * r * 1.7), (cx + dx * taper(0.42), 0.42, cz + dz * taper(0.42)), 0.009, 6)

    # --- skybridges
    (ax, az), (bx, _) = (site(p) for p in plan["BRIDGE"][0]["points"])
    m.beam("Glass", (ax, bridge_y, az), (bx, bridge_y, az), 0.050, 0.040)
    m.beam("Panel", (ax, bridge_y + 0.040, az), (bx, bridge_y + 0.040, az), 0.056, 0.008)

    # --- lobby
    x, z, sx, sz = rect(plan["LOBBY"][0])
    m.box("Glass", (x, pad, z), (sx, lobby_top - pad, sz))
    m.box("Panel", (x, lobby_top, z + 0.012), (sx + 0.030, 0.014, sz + 0.050), bevel=0.005, bottom=True)
    m.box("LightCyan", (x, pad + 0.004, z + sz / 2), (0.050, 0.060, 0.005))
    for s in (-1, 1):
        m.box("Panel", (x + s * sx * 0.52, pad, z + sz / 2 + 0.028), (0.010, lobby_top - pad, 0.010))

    # --- backup generators
    for item in plan["GENERATOR"]:
        x, z, sx, sz = rect(item)
        m.box("Amber", (x, pad, z), (sx, 0.055, sz), bevel=0.005)
        m.box("Dark", (x + sx * 0.36, pad + 0.012, z), (sx * 0.30, 0.034, sz + 0.004))
        m.hard_lathe("Dark", (x - sx * 0.3, 0, z), [(pad + 0.055, 0.008), (pad + 0.085, 0.008)], 8, cap_end=True)
    return m


if __name__ == "__main__":
    run_pipeline("ai_datacenter", "GEONEXUS - DATA CENTER AI SOVRANO", PLAN, build, MATERIALS, BUDGET, soil="#4C4A44")
