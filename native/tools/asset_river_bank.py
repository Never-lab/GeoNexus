#!/usr/bin/env python3
"""River or lake bank (slot `river_bank`): water towards +Z, repeated along local X.

Both ends taper off, so neighbouring pieces overlap without a visible seam.

Run the phases in order from `native/`:
python tools/asset_river_bank.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, run_pipeline, site
from settlement_kit import tree
from surface_kit import surface
from terrain_kit import PAINTS, boulder, crossings, facet, noise, reeds

BUDGET = 1100  # repeated along every river
MATERIALS = {
    "Foothill": PAINTS["Foothill"],
    "Gravel": PAINTS["Gravel"],
    "Rock": PAINTS["Rock"],
    "Park": surface("leaves", 3.0),
    "Reed": PAINTS["Reed"],
    "Wood": surface("bark", 3.0),
}

COLUMNS = 16
PLAN = {
    # Bank outline: land side at the top, water side at the bottom.
    "SITE": ("white", [("pline", {"closed": True, "vertices": [
        [1, 50], [12, 41], [26, 37], [40, 41], [55, 35], [70, 39], [86, 41], [99, 50], [88, 60], [72, 65], [52, 67], [32, 64], [13, 60]]})]),
    "TREE": ("green", [("circle", {"center": c, "radius": r}) for *c, r in ((27, 58, 5.5), (36, 60, 3.6), (76, 58, 4.8), (62, 61, 3.2))]),
    "ROCK": ("30", [("circle", {"center": c, "radius": r}) for *c, r in (
        (17, 44, 4.2), (23, 40, 2.8), (48, 41, 5.0), (55, 37, 3.2), (42, 37, 2.4), (82, 45, 3.8), (89, 47, 2.4), (52, 56, 2.6))]),
    "REEDS": ("cyan", [("circle", {"center": c, "radius": r}) for *c, r in ((31, 40, 4.2), (67, 40, 5.0), (75, 42, 3.2), (11, 47, 2.8))]),
    "LOG": ("magenta", [("line", {"points": [[58, 47], [71, 52]]})]),
    # Heights: bank crest, reeds.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (3.2, 12)]),
}


def build(plan):
    m = Model(MATERIALS)
    crest, reed = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    outline = [site(p) for p in plan["SITE"][0]["points"]]
    x0, x1 = min(p[0] for p in outline), max(p[0] for p in outline)
    shape = (0.0, 0.55, 1.0, 0.62, 0.0)  # land edge -> crest -> beach -> water edge

    def height(x, z):
        far, near = crossings(outline, x)
        t = max(0.0, min(1.0, (z - far) / max(near - far, 1e-6))) * (len(shape) - 1)
        k = min(int(t), len(shape) - 2)
        return crest * lerp(shape[k], shape[k + 1], t - k) * min(1.0, 4 * (near - far))

    rows = []
    for i in range(COLUMNS + 1):
        x = lerp(x0 + 1e-6, x1 - 1e-6, i / COLUMNS)
        far, near = crossings(outline, x)
        row = []
        for j in range(len(shape)):
            z = lerp(far, near, j / (len(shape) - 1))
            z += 0.010 * noise(i, j) if 0 < j < len(shape) - 1 and 0 < i < COLUMNS else 0.0
            row.append((x, height(x, z), z))
        rows.append(row)
    for left, right in zip(rows, rows[1:]):
        for j in range(len(shape) - 1):
            material = "Foothill" if j < 2 else "Gravel"
            facet(m, material, left[j], left[j + 1], right[j + 1])
            facet(m, material, left[j], right[j + 1], right[j])

    for k, item in enumerate(plan["TREE"]):
        (x, z), r = site(item["center"]), item["radius"] / 100
        if k % 2:  # bush
            m.lathe("Park", (x, height(x, z) - 0.004, z), (0, 1, 0), [(0, r * 0.8), (r * 0.6, r), (r * 1.3, 0.002)], 7)
        else:
            m.tube("Wood", (x, height(x, z) - 0.004, z), (x, crest + r * 1.1, z), 0.009, 5)
            tree(m, (x, z), r, crest + r * 0.8)
    for k, item in enumerate(plan["ROCK"]):
        x, z = site(item["center"])
        boulder(m, "Rock", (x, max(0.0, height(x, z) - 0.006), z), item["radius"] / 100, k)
    for k, item in enumerate(plan["REEDS"]):
        x, z = site(item["center"])
        reeds(m, "Reed", (x, 0.0, z), item["radius"] / 100, reed, 11 + 3 * (k % 2), k)
    (ax, az), (bx, bz) = (site(p) for p in plan["LOG"][0]["points"])
    y = crest + 0.004
    m.lathe("Wood", (ax, y, az), (bx - ax, 0.0, bz - az), [(0, 0.012), (math.hypot(bx - ax, bz - az), 0.009)], 6, cap_start=True, cap_end=True)
    return m


if __name__ == "__main__":
    run_pipeline("river_bank", "GEONEXUS - RIVA DEL FIUME", PLAN, build, MATERIALS, BUDGET)
