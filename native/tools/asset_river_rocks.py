#!/usr/bin/env python3
"""Rocks breaking the current, with a small islet (slot `river_rocks`); river along local X.

Run the phases in order from `native/`:
python tools/asset_river_rocks.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, run_pipeline, site
from terrain_kit import PAINTS, boulder, noise, pine, reeds

BUDGET = 700
MATERIALS = {
    "Rock": PAINTS["Rock"],
    "Gravel": PAINTS["Gravel"],
    "Pine": PAINTS["Pine"],
    "Reed": PAINTS["Reed"],
    "Foam": {"color": "#A9B6B6", "roughness": 0.60, "metallic": 0.0},
}

PLAN = {
    "ISLET": ("white", [("pline", {"closed": True, "vertices": [
        [30, 48], [38, 40], [52, 37], [66, 41], [74, 50], [66, 58], [50, 62], [37, 57]]})]),
    "ROCK": ("30", [("circle", {"center": c, "radius": r}) for *c, r in (
        (39, 50, 8), (50, 43, 5.5), (62, 52, 6.5), (16, 58, 6), (22, 65, 3.5), (85, 40, 5.5), (79, 34, 3), (71, 68, 3.5))]),
    "PINE": ("green", [("circle", {"center": c, "radius": r}) for *c, r in ((51, 53, 6.5), (57, 46, 4.8))]),
    "REEDS": ("cyan", [("circle", {"center": c, "radius": r}) for *c, r in ((69, 48, 3.5), (45, 58, 3.5))]),
    # Heights: islet, reeds.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (2, 10)]),
}


def build(plan):
    m = Model(MATERIALS)
    ground, reed = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    outline = [site(p) for p in plan["ISLET"][0]["points"]]
    cx, cz = (sum(p[k] for p in outline) / len(outline) for k in (0, 1))
    inner = [(cx + (x - cx) * 0.62, cz + (z - cz) * 0.62) for x, z in outline]
    for k in range(len(outline)):
        j = (k + 1) % len(outline)
        (ax, az), (bx, bz), (ix, iz), (jx, jz) = outline[k], outline[j], inner[k], inner[j]
        m.face("Gravel", [(ax, 0, az), (bx, 0, bz), (jx, ground, jz), (ix, ground, iz)], ((ax + bx) / 2 - cx, 0.25, (az + bz) / 2 - cz))
    m.face("Gravel", [(x, ground, z) for x, z in inner], (0, 1, 0))
    islet = [(cx, cz, max(math.dist((cx, cz), p) for p in outline))]
    for k, item in enumerate(plan["ROCK"]):
        (x, z), r = site(item["center"]), item["radius"] / 100
        on_islet = k < 3
        boulder(m, "Rock", (x, ground * 0.5 if on_islet else 0.0, z), r, k + 20, 0.85)
        if not on_islet:
            wake(m, x, z, r, k)
    for x, z, r in islet:
        wake(m, x, z, r * 1.02, 11, 0.62, 0.05)
    for item in plan["PINE"]:
        x, z = site(item["center"])
        pine(m, x, ground, z, item["radius"] / 100 * 2)
    for k, item in enumerate(plan["REEDS"]):
        x, z = site(item["center"])
        reeds(m, "Reed", (x, 0.004, z), item["radius"] / 100, reed, 9, k + 3)
    return m


def wake(m, x, z, r, seed, squash=1.0, width=0.11):
    """Broken foam ring on the water, drawn out downstream (+X)."""
    count = 14
    def at(k, scale):
        a = math.tau * k / count
        c = math.cos(a)
        reach = r * scale * (1 + 0.10 * noise(seed, k % count)) * (1.25 if c > 0.5 else 1.0)
        return (x + reach * c, 0.003, z + reach * math.sin(a) * squash)
    for k in range(count):
        if (k * 5 + seed) % 3:
            m.face("Foam", [at(k, 1.02), at(k + 1, 1.02), at(k + 1, 1.02 + width), at(k, 1.02 + width)], (0, 1, 0))


if __name__ == "__main__":
    run_pipeline("river_rocks", "GEONEXUS - ROCCE NEL FIUME", PLAN, build, MATERIALS, BUDGET)
