#!/usr/bin/env python3
"""Small stone bridge (slot `bridge`): the road runs along local X, the river along Z.

Run the phases in order from `native/`:
python tools/asset_bridge.py plan | geometry | texture | import
"""

from asset_kit import Model, lerp, polyline_at, rect, run_pipeline
from settlement_kit import PAINTS as TOWN
from surface_kit import surface
from terrain_kit import PAINTS as NATURE, boulder

BUDGET = 1200
MATERIALS = {
    "Stone": surface("masonry", 2.2, 0.88),
    "StoneDark": surface("rock", 4.0, 0.88),
    "Track": surface("road", 2.2, 0.90),
    "Rock": NATURE["Rock"],
    "Steel": {"color": "#59646C", "roughness": 0.50, "metallic": 0.55},
    "Light": TOWN["Light"],
}

COLUMNS = 12
PLAN = {
    "DECK": ("white", [("rectang", {"p1": [2, 39], "p2": [98, 61]})]),
    "PIER": ("yellow", [("rectang", {"p1": [x, 36], "p2": [x + 7, 64]}) for x in (16, 77)]),
    "ROCK": ("30", [("circle", {"center": c, "radius": r}) for *c, r in (
        (21, 31, 4), (15, 33, 2.8), (80, 69, 4.2), (86, 66, 2.8), (82, 31, 3.2), (18, 69, 3.4))]),
    # Side view, drawn from x=110: road surface and underside of the arch.
    "ROAD_LINE": ("cyan", [("pline", {"vertices": [[110 + x, h] for x, h in (
        (2, 3), (12, 8), (24, 15.5), (36, 21), (50, 23), (64, 21), (76, 15.5), (88, 8), (98, 3))]})]),
    "ARCH": ("magenta", [("pline", {"vertices": [[110 + x, h] for x, h in (
        (23, 0), (24.5, 5), (28, 9.8), (33, 13.6), (40, 16.6), (50, 17.8), (60, 16.6), (67, 13.6), (72, 9.8), (75.5, 5), (77, 0))]})]),
    # Heights: parapet above the road, lamp post above the road.
    "LEVELS": ("white", [("line", {"points": [[102, h], [108, h]]}) for h in (4.5, 17)]),
}


def build(plan):
    m = Model(MATERIALS)
    parapet, lamp = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    line = lambda layer: [(y / 100, (x - 160) / 100) for x, y in plan[layer][0]["points"]]
    road, arch = line("ROAD_LINE"), line("ARCH")
    _, _, length, width = rect(plan["DECK"][0])
    half, wall = width / 2, 0.022
    a0, a1 = arch[0][1], arch[-1][1]
    under = lambda x: polyline_at(arch, x) if a0 < x < a1 else 0.0
    top = lambda x: polyline_at(road, x)
    # the arch springs vertically: keep its nodes among the columns
    xs = sorted({round(lerp(-length / 2, length / 2, k / COLUMNS), 4) for k in range(COLUMNS + 1)} | {round(x, 4) for _, x in arch})

    for p, q in zip(xs, xs[1:]):
        for s in (-1, 1):
            z, inner = s * half, s * (half - wall)
            m.face("Stone", [(p, under(p), z), (q, under(q), z), (q, top(q) + parapet, z), (p, top(p) + parapet, z)], (0, 0, s))
            m.face("Stone", [(p, top(p), inner), (q, top(q), inner), (q, top(q) + parapet, inner), (p, top(p) + parapet, inner)], (0, 0, -s))
            # coping, slightly proud of the wall
            z0, z1, y0, y1 = z + s * 0.006, inner - s * 0.004, parapet, parapet + 0.012
            m.face("StoneDark", [(p, top(p) + y1, z0), (q, top(q) + y1, z0), (q, top(q) + y1, z1), (p, top(p) + y1, z1)], (0, 1, 0))
            for face, n in ((z0, s), (z1, -s)):
                m.face("StoneDark", [(p, top(p) + y0, face), (q, top(q) + y0, face), (q, top(q) + y1, face), (p, top(p) + y1, face)], (0, 0, n))
            if a0 <= p and q <= a1:  # voussoir ring
                r = z + s * 0.004
                rise = lambda x: max(under(x), 0.0) + 0.026
                m.face("StoneDark", [(p, under(p), r), (q, under(q), r), (q, rise(q), r), (p, rise(p), r)], (0, 0, s))
        m.face("Track", [(p, top(p), half - wall), (q, top(q), half - wall), (q, top(q), wall - half), (p, top(p), wall - half)], (0, 1, 0))
        if a0 <= p and q <= a1:
            m.face("StoneDark", [(p, under(p), half), (q, under(q), half), (q, under(q), -half), (p, under(p), -half)],
                   (under(q) - under(p), p - q, 0))
    for s in (-1, 1):
        x = s * length / 2
        for t in (-1, 1):
            m.box("Stone", (x - s * 0.012, 0, t * (half - wall / 2)), (0.034, top(x) + parapet + 0.030, 0.036), bevel=0.006)
        m.face("Track", [(x, 0, half), (x, 0, -half), (x, top(x), -half), (x, top(x), half)], (s, 0, 0))

    # --- cutwaters, lamp posts and stones at the feet
    for item in plan["PIER"]:
        x, z, sx, sz = rect(item)
        for s in (-1, 1):
            m.box("Stone", (x, 0, s * (half + 0.014)), (sx, top(x) + parapet + 0.004, 0.030), bevel=0.008)
            m.box("StoneDark", (x, top(x) + parapet + 0.004, s * (half + 0.004)), (sx + 0.012, 0.012, 0.052), bottom=True)
        for s in (-1, 1) if x < 0 else (1, -1):
            y = top(x) + parapet + 0.016
            m.tube("Steel", (x, y, s * (half + 0.004)), (x, top(x) + lamp, s * (half + 0.004)), 0.0055, 5)
            m.box("Light", (x, top(x) + lamp, s * (half + 0.004)), (0.024, 0.026, 0.024), bottom=True)
            m.box("Steel", (x, top(x) + lamp + 0.026, s * (half + 0.004)), (0.032, 0.008, 0.032), bevel=0.004, bottom=True)
    for k, item in enumerate(plan["ROCK"]):
        (x, y), r = item["center"], item["radius"] / 100
        boulder(m, "Rock", ((x - 50) / 100, 0, (50 - y) / 100), r, k)
    return m


if __name__ == "__main__":
    run_pipeline("bridge", "GEONEXUS - PONTICELLO", PLAN, build, MATERIALS, BUDGET)
