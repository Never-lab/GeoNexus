#!/usr/bin/env python3
"""Guided-missile frigate with sloped stealth superstructure (slot `frigate`), bow to -Z.

Run the phases in order from `native/`:
python tools/asset_frigate.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, rect, run_pipeline, site
from vehicle_kit import block, contour, hull, levels, prism, stripe, z_of
from war_paint import war_painted

BUDGET = 2000
MATERIALS = war_painted({
    "Hull": {"color": "#95A1AA", "roughness": 0.50, "metallic": 0.40, "variation": ("#7F8B94", 0.45, 6)},
    "Boot": {"color": "#8E2F2A", "roughness": 0.65, "metallic": 0.10},
    "Deck": {"color": "#4A5258", "roughness": 0.88, "metallic": 0.10, "variation": ("#3C4348", 0.5, 8)},
    "White": {"color": "#EDEFEA", "roughness": 0.70, "metallic": 0.0},
    "Island": {"color": "#A5B0B8", "roughness": 0.45, "metallic": 0.40, "variation": ("#8A969F", 0.4, 6)},
    "Glass": {"color": "#1C3348", "roughness": 0.10, "metallic": 0.60},
    "Dark": {"color": "#23292E", "roughness": 0.80, "metallic": 0.20},
})

RECT = "rectang"
PLAN = {
    # Starboard contours, mirrored around x=50.
    "HULL_TOP": ("magenta", [("pline", {"vertices": [[57.6, 1], [58.6, 8], [59.4, 30], [59.4, 52], [58, 68], [54.8, 84], [52, 93], [50, 99]]})]),
    "HULL_WATER": ("blue", [("pline", {"vertices": [[56, 2.5], [57.2, 12], [57.6, 40], [56, 60], [53, 76], [51, 86], [50, 91]]})]),
    "SHEER": ("yellow", [("pline", {"vertices": [[116, 1], [116, 21.5], [117.6, 22.5], [117.6, 55], [120, 99]]})]),
    # Superstructure footprints (starboard half, stern first), walls lean inwards.
    "HANGAR": ("cyan", [("pline", {"vertices": [[58, 22], [58.8, 26], [58.8, 40], [50, 40]]})]),
    "BRIDGE": ("cyan", [("pline", {"vertices": [[58.8, 45], [58.8, 58], [55.4, 66], [50, 66]]})]),
    "FUNNEL": ("green", [(RECT, {"p1": [46.4, 33], "p2": [53.6, 40]})]),
    "MAST": ("red", [(RECT, {"p1": [45.6, 49], "p2": [54.4, 57.5]}), (RECT, {"p1": [47.6, 27], "p2": [52.4, 31.5]})]),
    "VLS": ("yellow", [(RECT, {"p1": [46, 69], "p2": [54, 77]})]),
    "GUN": ("red", [("circle", {"center": [50, 83], "radius": 2.6}), ("circle", {"center": [50, 24.6], "radius": 1.6})]),
    "HELIPAD": ("white", [("circle", {"center": [50, 11.5], "radius": 5.6})]),
    # Heights: boot top, hangar roof, bridge roof, funnel top, mast shoulder, mast top.
    "LEVELS": ("white", [("line", {"points": [[140, h], [150, h]]}) for h in (1.6, 12.6, 15.4, 18.4, 24, 31)]),
}


def leaning(item, lean, rake=0.0):
    """Footprint and roof outlines of a superstructure block."""
    half = [((x - 50) / 100, z_of(y)) for x, y in item["points"]]
    low = half + [(-x, z) for x, z in reversed(half) if x > 1e-6]
    front, back = min(z for _, z in low), max(z for _, z in low)
    high = [(x - math.copysign(min(lean, abs(x)), x) if x else x,
             z + rake if z - front < 1e-6 else z - lean * 0.5 if back - z < 1e-6 else z) for x, z in low]
    return low, high


def build(plan):
    m = Model(MATERIALS)
    boot, hangar, bridge, chimney, shoulder, top = levels(plan)
    deck_at, _ = hull(m, contour(plan["HULL_TOP"][0]), contour(plan["HULL_WATER"][0]), contour(plan["SHEER"][0], 110, 0),
                      boot, [1, 4, 9, 21.5, 22.5, 38, 55, 66, 75, 84, 90, 95, 99])

    # --- helicopter deck
    aft, deck = deck_at(10), deck_at(40)
    (x, z), r = site(plan["HELIPAD"][0]["center"]), plan["HELIPAD"][0]["radius"] / 100
    ring = [(math.cos(math.tau * k / 24), math.sin(math.tau * k / 24)) for k in range(25)]
    for (a, b), (c, d) in zip(ring, ring[1:]):
        m.face("White", [(x + a * r, aft + 0.0015, z + b * r), (x + c * r, aft + 0.0015, z + d * r),
                         (x + c * r * 0.86, aft + 0.0015, z + d * r * 0.86), (x + a * r * 0.86, aft + 0.0015, z + b * r * 0.86)], (0, 1, 0))
    for side in (-1, 1):
        stripe(m, "White", (side * 0.017, z - 0.024), (side * 0.017, z + 0.024), 0.008, aft + 0.0015)
        stripe(m, "White", (side * 0.066, z_of(3)), (side * 0.066, z_of(20)), 0.004, aft + 0.0015)
    stripe(m, "White", (-0.017, z), (0.017, z), 0.008, aft + 0.0015)

    # --- hangar with roller door, bridge block flush with the hull sides
    low, high = leaning(plan["HANGAR"][0], 0.016, 0.004)
    prism(m, "Island", low, deck, high, hangar, "Deck")
    m.box("Dark", (0, deck, z_of(22) + 0.002), (0.074, 0.036, 0.010))
    low, high = leaning(plan["BRIDGE"][0], 0.020, 0.030)
    prism(m, "Island", low, deck, high, bridge, "Deck")
    # wheelhouse with its window band
    block(m, "Island", (0, bridge, z_of(56.5)), (0.112, 0.105), 0.010, (0.108, 0.098))
    block(m, "Glass", (0, bridge + 0.010, z_of(56.5)), (0.110, 0.101), 0.011, (0.100, 0.088))
    block(m, "Island", (0, bridge + 0.021, z_of(56.5)), (0.108, 0.096), 0.007, (0.100, 0.086))
    # amidships gap: boats and missile canisters
    for side in (-1, 1):
        m.lathe("Dark", (side * 0.066, deck + 0.016, z_of(42.5)), (0, 0, 1), [(-0.020, 0.002), (-0.008, 0.009), (0.020, 0.009)], 8, cap_end=True)
        for k in (0, 1):
            m.beam("Island", (side * 0.004, deck + 0.004, z_of(41.7 + k * 1.9)), (side * 0.046, deck + 0.026, z_of(41.7 + k * 1.9)), 0.013, 0.012)

    # --- funnel and masts
    x, z, sx, sz = rect(plan["FUNNEL"][0])
    block(m, "Island", (x, hangar, z), (sx * 1.25, sz), chimney - 0.012 - hangar, (sx * 0.86, sz * 0.78), 0.004)
    block(m, "Dark", (x, chimney - 0.012, z + 0.004), (sx * 0.86, sz * 0.78), 0.012, (sx * 0.74, sz * 0.66))
    main, after = sorted(plan["MAST"], key=lambda i: -i["points"][0][1])
    x, z, sx, sz = rect(main)
    foot = bridge + 0.012
    block(m, "Island", (x, foot, z), (sx, sz), shoulder - foot, (sx * 0.52, sz * 0.50))
    f = 0.55  # flat radar arrays on the four faces
    y, h = foot + (shoulder - foot) * f, (shoulder - foot) * 0.30
    w = 1 - 0.49 * f
    block(m, "Dark", (x, y, z), (sx * w * 0.72, sz * w + 0.004), h, (sx * 0.60 * 0.62, sz * (w - 0.49 * 0.30) + 0.004))
    block(m, "Dark", (x, y, z), (sx * w + 0.004, sz * w * 0.72), h, (sx * (w - 0.49 * 0.30) + 0.004, sz * 0.60 * 0.62))
    m.hard_lathe("Island", (x, 0, z), [(shoulder, 0.012), (shoulder + 0.020, 0.010)], 8, cap_end=True)
    m.hard_lathe("Island", (x, 0, z), [(shoulder + 0.020, 0.004), (top, 0.002)], 6, cap_end=True)
    m.box("Island", (x, shoulder + 0.036, z), (0.040, 0.004, 0.005), bottom=True)
    x, z, sx, sz = rect(after)
    block(m, "Island", (x, hangar, z), (sx, sz), 0.060, (sx * 0.5, sz * 0.5))
    m.box("Dark", (x, hangar + 0.062, z), (0.052, 0.012, 0.008), bottom=True)
    for side in (-1, 1):  # satellite domes
        m.lathe("White", (side * 0.044, bridge + 0.010, z_of(47)), (0, 1, 0),
                [(0.012 * math.sin(a), max(0.012 * math.cos(a), 1e-3)) for a in (-0.9, -0.2, 0.5, 1.1, 1.55)], 8)

    # --- vertical launch cells
    x, z, sx, sz = rect(plan["VLS"][0])
    y = deck_at(73)
    m.box("Island", (x, y - 0.004, z), (sx, 0.012, sz), bevel=0.002)
    for i in range(4):
        for j in range(4):
            cx, cz, s = x + (i - 1.5) * sx * 0.23, z + (j - 1.5) * sz * 0.23, sx * 0.085
            m.face("Dark", [(cx + a * s, y + 0.0088, cz + b * s) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))

    # --- faceted bow gun and close-in weapon on the hangar
    (gx, gz), (cx, cz) = (site(c["center"]) for c in sorted(plan["GUN"], key=lambda c: -c["center"][1]))
    y = deck_at(83)
    m.hard_lathe("Island", (gx, 0, gz), [(y - 0.004, 0.027), (y + 0.005, 0.027)], 12, cap_end=True)
    block(m, "Island", (gx, y + 0.005, gz + 0.004), (0.040, 0.054), 0.026, (0.022, 0.026), 0.008)
    m.tube("Dark", (gx, y + 0.018, gz - 0.012), (gx, y + 0.030, gz - 0.085), 0.0036, 6)
    m.hard_lathe("White", (cx, 0, cz), [(hangar, 0.009), (hangar + 0.022, 0.008)], 8, cap_end=True)
    m.tube("Dark", (cx, hangar + 0.012, cz), (cx, hangar + 0.014, cz + 0.024), 0.0025, 5)
    return m


if __name__ == "__main__":
    run_pipeline("frigate", "GEONEXUS - FREGATA", PLAN, build, MATERIALS, BUDGET)
