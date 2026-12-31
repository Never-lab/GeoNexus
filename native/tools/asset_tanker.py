#!/usr/bin/env python3
"""LNG carrier with four spherical tanks (slot `tanker`), bow to -Z.

Run the phases in order from `native/`:
python tools/asset_tanker.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, rect, run_pipeline, site
from vehicle_kit import block, contour, hull, levels, lifeboat, mast, z_of

BUDGET = 2000  # many on screen at once
MATERIALS = {
    "Hull": {"color": "#4C5863", "roughness": 0.52, "metallic": 0.30, "variation": ("#3C4751", 0.45, 6)},
    "Boot": {"color": "#B0392C", "roughness": 0.62, "metallic": 0.10},
    "Deck": {"color": "#8F4F42", "roughness": 0.88, "metallic": 0.05, "variation": ("#7A4338", 0.5, 8)},
    "White": {"color": "#EDEEE9", "roughness": 0.50, "metallic": 0.05, "variation": ("#CFD1CB", 0.35, 5)},
    "Ochre": {"color": "#D9992E", "roughness": 0.60, "metallic": 0.10},
    "Steel": {"color": "#8C98A1", "roughness": 0.45, "metallic": 0.55},
    "Dark": {"color": "#23292E", "roughness": 0.60, "metallic": 0.20},
}

RECT = "rectang"
PLAN = {
    # Starboard contours, mirrored around x=50.
    "HULL_TOP": ("magenta", [("pline", {"vertices": [[59.5, 1], [61.6, 6], [61.8, 40], [61.8, 80], [60.5, 90], [56, 96.5], [50, 99]]})]),
    "HULL_WATER": ("blue", [("pline", {"vertices": [[56, 3], [60.6, 12], [61.2, 40], [61, 74], [58.5, 87], [54, 94], [50, 96.5]]})]),
    "SHEER": ("yellow", [("pline", {"vertices": [[118.2, 1], [118.2, 87.5], [120.2, 89], [121, 99]]})]),
    "DOME": ("red", [("circle", {"center": [50, y], "radius": 7.7}) for y in (30.5, 46.7, 62.9, 79.1)]),
    "HOUSE": ("cyan", [(RECT, {"p1": [40.5, 8], "p2": [59.5, 18]})]),
    "BRIDGE": ("cyan", [(RECT, {"p1": [38.4, 12], "p2": [61.6, 18]})]),
    "FUNNEL": ("green", [(RECT, {"p1": [46.6, 3.5], "p2": [53.4, 8.6]})]),
    "MANIFOLD": ("green", [(RECT, {"p1": [38.8, 53.3], "p2": [61.2, 56.3]})]),
    "MAST": ("white", [("circle", {"center": [50, 94], "radius": 0.6}), ("circle", {"center": [50, 14.5], "radius": 0.6})]),
    # Heights: boot top, tank centre, bridge floor, bridge roof, funnel top, mast top.
    "LEVELS": ("white", [("line", {"points": [[140, h], [150, h]]}) for h in (2.6, 11.6, 21.5, 25, 26.5, 31)]),
}


def build(plan):
    m = Model(MATERIALS)
    boot, dome_y, bridge, roof, chimney, top = levels(plan)
    deck_at, wide_at = hull(m, contour(plan["HULL_TOP"][0]), contour(plan["HULL_WATER"][0]), contour(plan["SHEER"][0], 110, 0),
                            boot, [1, 4, 9, 30, 60, 80, 87.5, 89, 92, 95, 97.5, 99], bulwark=0.008)
    deck = deck_at(50)

    # --- spherical tanks on their skirts, joined by the pipe gallery
    domes = sorted(plan["DOME"], key=lambda c: c["center"][1])
    crown = 0.0
    for item in domes:
        (x, z), r = site(item["center"]), item["radius"] / 100
        crown = dome_y + r
        m.hard_lathe("Steel", (x, 0, z), [(deck, r * 1.07), (dome_y - 0.004, r * 1.07), (dome_y + 0.004, r * 1.0)], 16)
        m.lathe("White", (x, dome_y, z), (0, 1, 0),
                [(r * math.sin(a), max(r * math.cos(a), 1e-3)) for a in (math.pi / 2 * k / 5 for k in range(6))], 16)
        m.hard_lathe("Steel", (x, 0, z), [(crown - 0.004, 0.017), (crown + 0.008, 0.015)], 8, cap_end=True)
    first, last = site(domes[0]["center"])[1], site(domes[-1]["center"])[1]
    m.beam("Steel", (0, crown + 0.001, first + 0.13), (0, crown + 0.001, last), 0.011, 0.006)
    m.beam("Ochre", (0.012, crown + 0.001, first + 0.13), (0.012, crown + 0.001, last), 0.005, 0.005)
    for a, b in zip(domes, domes[1:]):
        m.box("Steel", (0, deck, z_of((a["center"][1] + b["center"][1]) / 2)), (0.014, crown - deck, 0.006))

    # --- cargo manifold, deck pipes and forward compressor house
    x, z, sx, sz = rect(plan["MANIFOLD"][0])
    for k in (-1, 1):
        m.tube("Ochre", (-sx / 2, deck + 0.016, z + k * 0.008), (sx / 2, deck + 0.016, z + k * 0.008), 0.0045, 6)
    for side in (-1, 1):
        m.box("Dark", (side * (sx / 2 - 0.012), deck, z), (0.012, 0.012, 0.034))
        m.beam("Steel", (side * 0.105, deck + 0.004, z_of(22)), (side * 0.105, deck + 0.004, z_of(82)), 0.006, 0.006)
    m.box("White", (0, deck_at(90), z_of(89.6)), (0.080, 0.022, 0.030), bevel=0.004)
    m.box("Dark", (0, deck_at(90) + 0.008, z_of(89.6)), (0.060, 0.008, 0.033))

    # --- accommodation block, bridge with wings, funnel
    x, z, sx, sz = rect(plan["HOUSE"][0])
    m.box("White", (x, deck, z), (sx, bridge - deck, sz), bevel=0.003)
    for k in range(4):
        m.box("Dark", (x, deck + 0.028 + k * 0.026, z), (sx * 0.86, 0.009, sz + 0.003))
        m.box("Dark", (x, deck + 0.028 + k * 0.026, z), (sx + 0.003, 0.009, sz * 0.66))
    x, z, sx, sz = rect(plan["BRIDGE"][0])
    m.box("White", (x, bridge, z), (sx, 0.010, sz), bottom=True)
    m.box("White", (x, bridge + 0.010, z + 0.004), (sx * 0.70, roof - bridge - 0.010, sz * 0.80), bevel=0.003)
    m.box("Dark", (x, bridge + 0.014, z + 0.004), (sx * 0.70 + 0.003, 0.011, sz * 0.80 + 0.003))
    x, z, sx, sz = rect(plan["FUNNEL"][0])
    block(m, "Boot", (x, deck, z), (sx, sz), chimney - 0.022 - deck, (sx * 0.92, sz * 0.9))
    block(m, "White", (x, chimney - 0.022, z), (sx * 0.92, sz * 0.9), 0.012, (sx * 0.9, sz * 0.88))
    block(m, "Dark", (x, chimney - 0.010, z), (sx * 0.9, sz * 0.88), 0.010, (sx * 0.8, sz * 0.75))
    for side in (-1, 1):
        lifeboat(m, "Ochre", side * 0.104, deck + 0.050, z_of(12.5), 0.052)

    # --- foremast, radar mast and windlasses
    (fx, fz), (rx, rz) = (site(c["center"]) for c in sorted(plan["MAST"], key=lambda c: -c["center"][1]))
    mast(m, "Steel", fx, fz, deck_at(94), 0.175)
    mast(m, "White", rx, rz, roof, top)
    m.box("Dark", (rx, roof + 0.022, rz), (0.040, 0.005, 0.007), bottom=True)
    for side in (-1, 1):
        m.box("Dark", (side * 0.026, deck_at(91), z_of(90.6)), (0.018, 0.012, 0.016))
    return m


if __name__ == "__main__":
    run_pipeline("tanker", "GEONEXUS - METANIERA", PLAN, build, MATERIALS, BUDGET)
