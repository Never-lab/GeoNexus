#!/usr/bin/env python3
"""Town (slot `town`): middle step of urban growth, `village` -> `town` -> `city_skyline`.

Run the phases in order from `native/`:
python tools/asset_town.py plan | geometry | texture | import
"""

from asset_city_skyline import MATERIALS as CITY, tower
from asset_kit import Model, rect, run_pipeline, site
from settlement_kit import CROSSROADS, PAINTS, SOIL, Frame, house, pane, spire, strip, tree, turned
from surface_kit import dressed, overgrow

BUDGET = 2600  # many instances on the map
MATERIALS = dressed({**{k: CITY[k] for k in ("Pad", "Asphalt", "Copper", "GlassTeal", "Steel", "Grass", "TerracottaBrick")}, **PAINTS})

# Terraces: corner of the row, size of one house, direction of the row, houses.
TERRACES = (((8, 25), (6.6, 10), (1, 0), 3), ((8, 7.5), (6.6, 10), (1, 0), 3), ((37.5, 78), (6.6, 13), (1, 0), 4),
            ((9, 70), (13, 7), (0, 1), 3), ((38, 46), (6.8, 11), (1, 0), 2))
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [10, 3], [90, 3], [97, 10], [97, 90], [90, 97], [10, 97], [3, 90], [3, 10]], "closed": True})]),
    "ROAD": ("30", [*CROSSROADS, ("rectang", {"p1": [66, 43], "p2": [71, 97]})]),
    "GREEN": ("green", [("rectang", {"p1": [73, 8], "p2": [94, 35]}), ("rectang", {"p1": [38, 64], "p2": [64, 75]})]),
    "TOWN_HALL": ("yellow", [("rectang", {"p1": [40, 15], "p2": [69, 28]})]),
    "CLOCK_TOWER": ("yellow", [("rectang", {"p1": [50, 19], "p2": [59, 28]})]),
    "TERRACE": ("cyan", [("rectang", {"p1": [x + dx * w * k, y + dy * d * k], "p2": [x + dx * w * k + w, y + dy * d * k + d]})
                         for (x, y), (w, d), (dx, dy), n in TERRACES for k in range(n)]),
    # Apartment blocks; the order matches BLOCK_HEIGHT and STYLES.
    "BLOCK": ("red", [("rectang", {"p1": a, "p2": b}) for a, b in (
        ([9, 48], [26, 63]), ([76, 48], [92, 62]), ([76, 72], [91, 89]), ([53.5, 45.5], [64, 59]))]),
    "BLOCK_HEIGHT": ("red", [("line", {"points": [[110 + 6 * i, 0], [110 + 6 * i, h]]}) for i, h in enumerate((27, 33, 41, 22))]),
    "TREE": ("green", [("circle", {"center": c, "radius": r}) for *c, r in (
        (78, 12.5, 3.0), (89, 13, 2.6), (83, 21, 3.2), (77.5, 30, 2.6), (90, 29, 3.0),
        (42, 69.5, 2.8), (51, 69.5, 3.0), (60, 69.5, 2.8))]),
    # Heights: ground, terrace eaves, terrace ridge, town hall, belfry, spire.
    "LEVELS": ("white", [("line", {"points": [[104, h], [108, h]]}) for h in (2, 13, 19.5, 16, 41, 54)]),
}
STYLES = (("Stone", 5), ("TerracottaBrick", 6), ("GlassTeal", 8), ("StoneWarm", 4))


def build(plan):
    m = Model(MATERIALS)
    pad, eaves, hall, ridge, belfry, top = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    m.slab("Pad", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)
    for k, item in enumerate(plan["ROAD"]):
        strip(m, "Asphalt", item, pad + 0.0015 + 0.0005 * k)
    for item in plan["GREEN"]:
        x, z, sx, sz = rect(item)
        m.box("Grass", (x, pad, z), (sx, 0.006, sz))
    for k, item in enumerate(plan["TREE"]):
        tree(m, site(item["center"]), item["radius"] / 100, pad + 0.006, tall=k % 3 == 1)

    # --- town hall with its clock tower, where the capital has the parliament
    x, z, sx, sz = rect(plan["TOWN_HALL"][0])
    m.box("Stone", (x, pad, z), (sx + 0.03, 0.012, sz + 0.03))
    m.box("Stone", (x, pad + 0.012, z), (sx, hall - pad - 0.012, sz), bevel=0.006)
    m.box("Terracotta", (x, hall, z), (sx * 0.96, 0.036, sz * 0.86), bevel=0.034)
    front = Frame(plan["TOWN_HALL"][0])
    for s in (-1, 1):
        for k in (-4, -3, -2, 2, 3, 4):
            for y0 in (pad + 0.030, pad + 0.084):
                pane(m, front, "Light" if (k + s + round(y0 * 100)) % 3 else "Window", (k * sx * 0.105, s * (sz / 2 + 0.0015)), 0.009, y0, y0 + 0.034, (0, s))
    x, z, sx, _ = rect(plan["CLOCK_TOWER"][0])
    z += 0.008  # proud of the facade
    m.box("Stone", (x, pad, z), (sx, belfry - pad, sx))
    m.box("StoneWarm", (x, belfry, z), (sx + 0.016, 0.014, sx + 0.016), bottom=True)
    m.box("StoneWarm", (x, hall + 0.034, z), (sx + 0.010, 0.010, sx + 0.010), bottom=True)
    spire(m, "Copper", (x, z), sx / 2 + 0.003, belfry + 0.014, top)
    m.box("Light", (x, pad + 0.012, z + sx / 2), (0.026, 0.060, 0.004))
    for axis, normal in (((0, 0, 1), (0, 1)), ((0, 0, -1), (0, -1)), ((1, 0, 0), (1, 0)), ((-1, 0, 0), (-1, 0))):
        # clock faces: lit discs with a dark centre
        for material, radius, lift in (("Window", 0.032, 0.0015), ("Light", 0.026, 0.0030)):
            centre = (x + normal[0] * (sx / 2 + lift), belfry - 0.045, z + normal[1] * (sx / 2 + lift))
            m.lathe(material, centre, axis, [(0, radius), (0.0002, 0.0005)], 10)

    # --- terraces: narrow gabled houses sharing their walls
    for k, item in enumerate(plan["TERRACE"]):
        lift = 0.014 * ((k * 2) % 3 - 1)
        house(m, item, pad, eaves + lift, ridge + lift, ("StoneWarm", "Stone", "TerracottaBrick")[k % 3] if k % 2 else "Stone",
              floors=2, seed=k, chimney=k % 2 == 0)

    # --- apartment blocks and the first glass office
    heights = [max(p[1] for p in i["points"]) / 100 for i in plan["BLOCK_HEIGHT"]]
    for item, height, (material, floors) in zip(plan["BLOCK"], heights, STYLES):
        tower(m, material, rect(item), pad, height, floors)
    overgrow(m, pad, 30, 0.016, keep_out=[rect(i) for i in plan["ROAD"]])
    return m


if __name__ == "__main__":
    run_pipeline("town", "GEONEXUS - CITTADINA", PLAN, build, MATERIALS, BUDGET, soil=SOIL)
