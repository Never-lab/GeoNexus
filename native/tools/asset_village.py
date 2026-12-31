#!/usr/bin/env python3
"""Village (slot `village`): first step of urban growth, before `town`.

Run the phases in order from `native/`:
python tools/asset_village.py plan | geometry | texture | import
"""

from asset_kit import Model, rect, run_pipeline, site
from settlement_kit import CROSSROADS, PAINTS, Frame, house, pane, spire, strip, tree, turned
from surface_kit import dressed, overgrow

BUDGET = 2200  # many instances on the map
MATERIALS = dressed({
    "Grass": {"color": "#6E7F4E", "roughness": 0.95, "metallic": 0.0, "variation": ("#53643A", 0.6, 6)},
    "Track": {"color": "#A79C86", "roughness": 0.95, "metallic": 0.0, "variation": ("#857B68", 0.5, 8)},
    "Crop": {"color": "#C2A552", "roughness": 0.95, "metallic": 0.0, "variation": ("#9C8440", 0.5, 8)},
    **PAINTS,
})

FIELDS = ((8, 74, 26, 93), (60, 66, 90, 92))
FURROWS = 5
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [9, 5], [36, 2], [70, 2], [91, 5], [97, 16], [98, 48], [97, 80], [91, 95], [62, 98],
        [30, 98], [8, 95], [3, 82], [2, 50], [3, 14]], "closed": True})]),
    "ROAD": ("30", CROSSROADS),
    "SQUARE": ("30", [("rectang", {"p1": [35, 9], "p2": [73, 38]})]),
    "CHURCH": ("yellow", [turned(59, 23, 21, 13)]),
    "CAMPANILE": ("yellow", [("rectang", {"p1": [39, 19], "p2": [47, 27]})]),
    "HOUSE": ("cyan", [turned(*h) for h in (
        (20, 30.5, 15, 10), (12, 16.5, 10, 14, 8), (23.5, 14, 10, 14, -5), (84, 31, 15, 10, 4), (84.5, 15.5, 10, 14, -12),
        (20.5, 50.5, 15, 10), (10.5, 64, 10, 14, 8), (24, 66, 10, 14), (43, 50.5, 15, 10), (61.5, 51, 15, 10, -3),
        (42, 67, 10, 14), (83, 52, 17, 11, -6), (47, 84, 11, 17, 4))]),
    "CROP": ("green", [("rectang", {"p1": [x0 + (x1 - x0) * k / FURROWS, y0], "p2": [x0 + (x1 - x0) * (k + 0.62) / FURROWS, y1]})
                       for x0, y0, x1, y1 in FIELDS for k in range(FURROWS)]),
    "TREE": ("green", [("circle", {"center": c, "radius": r}) for *c, r in (
        (76, 22, 3.0), (76, 11.5, 2.6), (39, 32.5, 2.6), (51, 34, 2.4), (94, 45.5, 2.4), (72.5, 57, 3.0),
        (52, 61, 3.0), (28, 80, 2.4), (39, 93, 3.0), (55.5, 73, 2.6), (8, 33, 2.6))]),
    # Heights: ground, eaves, ridge, church eaves, church ridge, belfry, spire.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (2, 10, 16, 15, 23, 35, 46)]),
}


def build(plan):
    m = Model(MATERIALS)
    pad, eaves, nave, ridge, nave_ridge, belfry, top = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    m.slab("Grass", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)
    for k, item in enumerate(plan["ROAD"] + plan["SQUARE"]):
        strip(m, "Track", item, pad + 0.0015 + 0.0005 * k)
    for item in plan["CROP"]:
        x, z, sx, sz = rect(item)
        m.box("Crop", (x, pad, z), (sx, 0.010, sz), bevel=0.004)

    # --- church and campanile: the landmark of the smallest step
    church = plan["CHURCH"][0]
    house(m, church, pad, nave, nave_ridge, seed=1, chimney=False)
    x, z, sx, _ = rect(plan["CAMPANILE"][0])
    m.box("Stone", (x, pad, z), (sx, belfry - pad, sx))
    m.box("StoneWarm", (x, belfry, z), (sx + 0.014, 0.012, sx + 0.014), bottom=True)
    spire(m, "Terracotta", (x, z), sx / 2 + 0.004, belfry + 0.012, top)
    tower = Frame(plan["CAMPANILE"][0])
    for normal in ((0, 1), (0, -1), (1, 0), (-1, 0)):
        wall = tuple(n * (sx / 2 + 0.0015) for n in normal)
        pane(m, tower, "Light", wall, 0.016, belfry - 0.060, belfry - 0.018, normal)

    # --- houses along the lanes
    for k, item in enumerate(plan["HOUSE"]):
        lift = 0.012 * ((k * 5) % 3 - 1)
        house(m, item, pad, eaves + lift, ridge + lift, ("Stone", "StoneWarm")[k % 2], seed=k, chimney=k % 3 != 2)
    for k, item in enumerate(plan["TREE"]):
        tree(m, site(item["center"]), item["radius"] / 100, pad, tall=k % 3 == 1)
    overgrow(m, pad, 70, 0.020, keep_out=[rect(i) for i in plan["ROAD"]])
    return m


if __name__ == "__main__":
    run_pipeline("village", "GEONEXUS - VILLAGGIO", PLAN, build, MATERIALS, BUDGET, soil="#55563D")
