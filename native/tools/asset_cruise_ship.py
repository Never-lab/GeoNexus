#!/usr/bin/env python3
"""Cruise liner with balcony decks and lido (slot `cruise_ship`), bow to -Z.

Run the phases in order from `native/`:
python tools/asset_cruise_ship.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, polyline_at, rect, run_pipeline, site
from vehicle_kit import block, contour, hull, levels, lifeboat, mast, mirrored, z_of

BUDGET = 2000
MATERIALS = {
    "White": {"color": "#EDEEE9", "roughness": 0.50, "metallic": 0.05, "variation": ("#CFD1CB", 0.35, 5)},
    "Blue": {"color": "#1F5A96", "roughness": 0.45, "metallic": 0.15},
    "Boot": {"color": "#8E2F2A", "roughness": 0.65, "metallic": 0.10},
    "Glass": {"color": "#33485A", "roughness": 0.25, "metallic": 0.40},
    "Deck": {"color": "#A88A64", "roughness": 0.90, "metallic": 0.0, "variation": ("#957853", 0.5, 8)},
    "Ochre": {"color": "#D9992E", "roughness": 0.60, "metallic": 0.10},
    "Water": {"color": "#4FB3C4", "roughness": 0.20, "metallic": 0.0},
    "Dark": {"color": "#23292E", "roughness": 0.60, "metallic": 0.20},
}

RECT = "rectang"


def tier(w, y0, y1):
    """Starboard outline of a deck: square stern, rounded front."""
    return ("pline", {"vertices": [[50 + w * 0.9, y0], [50 + w, y0 + 2], [50 + w, y1 - 14], [50 + w * 0.93, y1 - 8],
                                  [50 + w * 0.74, y1 - 3.4], [50 + w * 0.42, y1 - 0.8], [50, y1]]})


PLAN = {
    "HULL_TOP": ("magenta", [("pline", {"vertices": [[58.8, 1], [60.6, 6], [61, 40], [61, 72], [59.4, 85], [55, 94], [50, 99]]})]),
    "HULL_WATER": ("blue", [("pline", {"vertices": [[56, 3], [59.4, 12], [60, 40], [59.6, 66], [56, 81], [52, 89], [50, 93.5]]})]),
    "SHEER": ("yellow", [("pline", {"vertices": [[117.6, 1], [117.6, 80], [119.5, 99]]})]),
    # Superstructure, lowest first: lifeboat deck, four balcony decks, lido.
    "TIER": ("cyan", [tier(8.9, 5, 87), tier(10.6, 4, 85), tier(10.6, 5.5, 83), tier(10.6, 7, 81), tier(10.6, 8.5, 78), tier(7.6, 13, 71)]),
    "BRIDGE": ("cyan", [(RECT, {"p1": [38.2, 70.5], "p2": [61.8, 75]})]),
    "POOL": ("blue", [(RECT, {"p1": [46, 49], "p2": [54, 60]}), (RECT, {"p1": [46.8, 15.5], "p2": [53.2, 20.5]})]),
    "FUNNEL": ("red", [(RECT, {"p1": [46.4, 26], "p2": [53.6, 36]})]),
    "LIFEBOAT": ("green", [("circle", {"center": [60.2, y], "radius": 0.9}) for y in range(20, 66, 9)]),
    "MAST": ("white", [("circle", {"center": [50, 66], "radius": 0.6})]),
    # Heights: boot top, first balcony deck, lido, sun deck, mast top, funnel top.
    "LEVELS": ("white", [("line", {"points": [[140, h], [150, h]]}) for h in (1.8, 10.6, 20.2, 22.4, 29, 32)]),
}


def walls(m, mat, outline, y0, y1):
    """Slab without its roof, always hidden under the deck above."""
    for (ax, az), (bx, bz) in zip(outline, outline[1:] + outline[:1]):
        m.face(mat, [(ax, y0, az), (bx, y0, bz), (bx, y1, bz), (ax, y1, az)], (az - bz, 0, bx - ax))


def build(plan):
    m = Model(MATERIALS)
    boot, first, lido, sun, top, chimney = levels(plan)
    deck_at, _ = hull(m, contour(plan["HULL_TOP"][0]), contour(plan["HULL_WATER"][0]), contour(plan["SHEER"][0], 110, 0),
                      boot, [1, 4, 9, 30, 60, 72, 80, 85, 90, 94, 97, 99], bulwark=0.006, paint="White", band="Blue")
    base = deck_at(40)
    halves = [contour(t, 50, 0) for t in sorted(plan["TIER"], key=lambda t: (-max(p[1] for p in t["points"])))]
    m.slab("White", mirrored(halves[0]), base, first)

    # --- balcony decks: recessed glazing under a protruding white slab
    step = (lido - first) / 4
    for k, half in enumerate(halves[1:5]):
        y = first + k * step
        inner = [(max(w - 0.7, 0.0), p - (0.7 if p > 50 else -0.7)) for w, p in half]
        walls(m, "Glass", mirrored(inner), y, y + step)
        m.slab("White", mirrored(half), y, y + 0.007)
        for side in (-1, 1):  # cabin dividers
            for i in range(9):
                p = 13 + i * 6.6
                x, z = side * polyline_at(half, p) / 100, z_of(p)
                low, high, back = y + 0.007, y + step, x - side * 0.007
                m.face("White", [(x, low, z - 0.002), (x, low, z + 0.002), (x, high, z + 0.002), (x, high, z - 0.002)], (side, 0, 0))
                for d in (-1, 1):
                    m.face("White", [(x, low, z + d * 0.002), (back, low, z + d * 0.002), (back, high, z + d * 0.002), (x, high, z + d * 0.002)], (0, 0, d))
    m.slab("White", mirrored(halves[4]), lido - 0.002, lido + 0.005)
    m.face("Deck", [(x * 0.95, lido + 0.0056, z * 0.985) for x, z in mirrored(halves[4])], (0, 1, 0))
    half = halves[5]
    # --- upper deck with the pool well and the sports deck
    walls(m, "Glass", mirrored([(max(w - 0.4, 0.0), p) for w, p in half]), lido + 0.005, sun)
    m.slab("White", mirrored(half), sun, sun + 0.005)
    m.face("Deck", [(x * 0.92, sun + 0.0056, z * 0.98) for x, z in mirrored(half)], (0, 1, 0))
    for k, item in enumerate(sorted(plan["POOL"], key=lambda i: -i["points"][0][1])):
        x, z, sx, sz = rect(item)
        m.box("White", (x, sun + 0.005, z), (sx + 0.016, 0.004, sz + 0.016))
        m.box("Water", (x, sun + 0.005, z), (sx, 0.005, sz))

    # --- lifeboats, bridge, funnel, mast
    for item in plan["LIFEBOAT"]:
        x, z = site(item["center"])
        for side in (-1, 1):
            lifeboat(m, "Ochre", side * x, (base + first) / 2 + 0.002, z, 0.050)
    x, z, sx, sz = rect(plan["BRIDGE"][0])
    y = first + 3 * step
    m.box("White", (x, y, z), (sx, step + 0.004, sz), bevel=0.003, bottom=True)
    m.box("Dark", (x, y + 0.008, z), (sx + 0.003, 0.010, sz + 0.003))
    x, z, sx, sz = rect(plan["FUNNEL"][0])
    y = sun + 0.005
    m.box("White", (x, y, z), (sx * 1.45, 0.018, sz * 1.25), bevel=0.004)
    y += 0.018
    lean = lambda h: 0.30 * (h - y)
    block(m, "Blue", (x, y, z), (sx, sz), chimney - 0.030 - y, (sx * 0.86, sz * 0.86), lean(chimney - 0.030))
    block(m, "White", (x, chimney - 0.030, z + lean(chimney - 0.030)), (sx * 0.86, sz * 0.86), 0.012, (sx * 0.83, sz * 0.83), 0.0036)
    block(m, "Dark", (x, chimney - 0.018, z + lean(chimney - 0.018)), (sx * 0.83, sz * 0.83), 0.018, (sx * 0.72, sz * 0.72), 0.0054)
    x, z = site(plan["MAST"][0]["center"])
    mast(m, "White", x, z, sun + 0.005, top)
    for side in (-1, 1):
        m.lathe("White", (side * 0.036, sun + 0.018, z_of(41)), (0, 1, 0),
                [(0.013 * math.sin(a), max(0.013 * math.cos(a), 1e-3)) for a in (-0.9, -0.1, 0.8, 1.55)], 8)
    return m


if __name__ == "__main__":
    run_pipeline("cruise_ship", "GEONEXUS - NAVE DA CROCIERA", PLAN, build, MATERIALS, BUDGET)
