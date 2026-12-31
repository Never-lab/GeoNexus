#!/usr/bin/env python3
"""Container ship of the trade routes (slot `cargo_ship`), bow to -Z.

Run the phases in order from `native/`:
python tools/asset_cargo_ship.py plan | geometry | texture | import
"""

import random

from asset_kit import Model, rect, run_pipeline, site
from vehicle_kit import block, contour, hull, levels, lifeboat, mast, z_of

BUDGET = 2000  # many on screen at once
MATERIALS = {
    "Hull": {"color": "#2F5F8C", "roughness": 0.52, "metallic": 0.25, "variation": ("#27507A", 0.45, 6)},
    "Boot": {"color": "#B0392C", "roughness": 0.62, "metallic": 0.10},
    "Deck": {"color": "#6A7278", "roughness": 0.88, "metallic": 0.10, "variation": ("#565D63", 0.5, 8)},
    "White": {"color": "#EDEEE9", "roughness": 0.50, "metallic": 0.05, "variation": ("#CFD1CB", 0.35, 5)},
    "Green": {"color": "#3C8158", "roughness": 0.60, "metallic": 0.10},
    "Ochre": {"color": "#D9992E", "roughness": 0.60, "metallic": 0.10},
    "Steel": {"color": "#8C98A1", "roughness": 0.45, "metallic": 0.55},
    "Dark": {"color": "#23292E", "roughness": 0.60, "metallic": 0.20},
}

RECT = "rectang"
PLAN = {
    # Starboard contours, mirrored around x=50.
    "HULL_TOP": ("magenta", [("pline", {"vertices": [[58.5, 1], [60.4, 6], [60.6, 40], [60.6, 78], [59.2, 88], [55.5, 95], [50, 99]]})]),
    "HULL_WATER": ("blue", [("pline", {"vertices": [[55.5, 3], [59.4, 12], [60, 40], [59.8, 70], [56.5, 84], [52, 91], [50, 95]]})]),
    # Side view: deck height + 110, raised forecastle.
    "SHEER": ("yellow", [("pline", {"vertices": [[117.6, 1], [117.6, 84.5], [120.2, 86], [121.6, 99]]})]),
    "BAY": ("red", [(RECT, {"p1": [40.5, y], "p2": [59.5, y + 9.4]}) for y in (3.2, 27, 37.4, 47.8, 58.2, 68.6)]
            + [(RECT, {"p1": [44.3, 79], "p2": [55.7, 84]})]),
    "HOUSE": ("cyan", [(RECT, {"p1": [41.5, 14.5], "p2": [58.5, 24.5]})]),
    "BRIDGE": ("cyan", [(RECT, {"p1": [39.4, 18], "p2": [60.6, 24.5]})]),
    "FUNNEL": ("green", [(RECT, {"p1": [47, 13.4], "p2": [53, 18]})]),
    "MAST": ("white", [("circle", {"center": [50, 91.5], "radius": 0.6}), ("circle", {"center": [50, 21], "radius": 0.6})]),
    # Heights: boot top, bridge floor, bridge roof, funnel top, mast top.
    "LEVELS": ("white", [("line", {"points": [[140, h], [150, h]]}) for h in (2.4, 22, 25.4, 28.5, 32)]),
}


def build(plan):
    m = Model(MATERIALS)
    boot, bridge, roof, chimney, top = levels(plan)
    deck_at, _ = hull(m, contour(plan["HULL_TOP"][0]), contour(plan["HULL_WATER"][0]), contour(plan["SHEER"][0], 110, 0),
                      boot, [1, 4, 9, 30, 60, 78, 84.5, 86, 90, 93.5, 96.5, 99], bulwark=0.010)

    # --- container bays: uneven stacks between lashing bridges
    colours = ("Boot", "Hull", "Ochre", "Green", "White", "Steel")
    tier = 0.0315
    pick = random.Random(12)  # fixed seed: same stacks at every run
    for b, item in enumerate(sorted(plan["BAY"], key=lambda i: i["points"][0][1])):
        x, z, sx, sz = rect(item)
        across = round(sx / 0.038)
        base = deck_at(50 - z * 100) + 0.008
        m.box("Dark", (x, base - 0.008, z), (sx, 0.008, sz))
        full = 2 if b in (0, 6) else 3 if b == 5 else 4
        last = None
        for i in range(across):
            for t in range(full - (pick.random() < 0.3)):
                last = pick.choice([c for c in colours if c != last])
                m.box(last,
                      (x + (i - (across - 1) / 2) * sx / across, base + t * tier, z), (sx / across * 0.93, tier * 0.95, sz * 0.97))
    for y in (26.2, 47.1, 67.9):
        m.box("Steel", (0, deck_at(y), z_of(y)), (0.196, 0.072, 0.005))

    # --- accommodation block, bridge with wings, funnel
    x, z, sx, sz = rect(plan["HOUSE"][0])
    deck = deck_at(20)
    m.box("White", (x, deck, z), (sx, bridge - deck, sz), bevel=0.003)
    for k in range(4):
        m.box("Dark", (x, deck + 0.030 + k * 0.028, z), (sx * 0.86, 0.009, sz + 0.003))
        m.box("Dark", (x, deck + 0.030 + k * 0.028, z), (sx + 0.003, 0.009, sz * 0.66))
    x, z, sx, sz = rect(plan["BRIDGE"][0])
    m.box("White", (x, bridge, z), (sx, 0.010, sz), bottom=True)
    m.box("White", (x, bridge + 0.010, z + 0.004), (sx * 0.72, roof - bridge - 0.010, sz * 0.80), bevel=0.003)
    m.box("Dark", (x, bridge + 0.014, z + 0.004), (sx * 0.72 + 0.003, 0.011, sz * 0.80 + 0.003))
    x, z, sx, sz = rect(plan["FUNNEL"][0])
    block(m, "Hull", (x, deck, z), (sx, sz), chimney - 0.022 - deck, (sx * 0.92, sz * 0.9))
    block(m, "White", (x, chimney - 0.022, z), (sx * 0.92, sz * 0.9), 0.012, (sx * 0.9, sz * 0.88))
    block(m, "Dark", (x, chimney - 0.010, z), (sx * 0.9, sz * 0.88), 0.010, (sx * 0.8, sz * 0.75))
    for side in (-1, 1):
        lifeboat(m, "Ochre", side * 0.094, deck + 0.052, z_of(19), 0.052)

    # --- foremast, radar mast and windlasses
    (fx, fz), (rx, rz) = (site(c["center"]) for c in sorted(plan["MAST"], key=lambda c: -c["center"][1]))
    mast(m, "Steel", fx, fz, deck_at(91.5), 0.175)
    mast(m, "White", rx, rz, roof, top)
    m.box("Dark", (rx, roof + 0.022, rz), (0.040, 0.005, 0.007), bottom=True)
    for side in (-1, 1):
        m.box("Dark", (side * 0.024, deck_at(89), z_of(88.6)), (0.018, 0.012, 0.016))
    return m


if __name__ == "__main__":
    run_pipeline("cargo_ship", "GEONEXUS - PORTACONTAINER", PLAN, build, MATERIALS, BUDGET)
