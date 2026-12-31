#!/usr/bin/env python3
"""Hostile infantry soldier (slot `soldier_enemy`), weapon to -Z.

Same body as `soldier`, meaner: crested helmet, gas mask with glowing eyes,
spiked shoulder plates, machine gun with drum and a launcher on the back.

Run the phases in order from `native/`:
python tools/asset_soldier_enemy.py plan | geometry | texture | import
"""

from asset_kit import Model, rect, run_pipeline
from asset_soldier import PLAN as FRIEND, blob, body, gun, head, item_box, joints, loft, weapon
from vehicle_kit import extrude_side, flat, z_of
from war_paint import war_painted

BUDGET = 1120
MATERIALS = war_painted({
    "Uniform": {"color": "#666B6A", "roughness": 0.88, "metallic": 0.0, "variation": ("#4C5150", 0.60, 5)},
    "Vest": {"color": "#454A4B", "roughness": 0.70, "metallic": 0.15},
    "Dark": {"color": "#24292C", "roughness": 0.60, "metallic": 0.20},
    "IdPanel": {"color": "#C25D5D", "roughness": 0.45, "metallic": 0.20},
}, enemy=True)

PLAN = FRIEND | {
    "HELMET": ("green", [("pline", {"vertices": [[60.2, 197.2], [59.9, 200.4], [57.2, 204.4], [52.4, 207]]})]),
    "CREST": ("green", [("pline", {"vertices": [[200, 64.5], [208, 56], [207, 45], [199, 40.5], [203, 50]], "closed": True})]),
    "LAUNCHER": ("cyan", [("line", {"points": [[38, 165], [62, 203]]})]),
    "PACK": ("cyan", [("rectang", {"p1": [41, 35.5], "p2": [59, 43]})]),
    "GUN_SIDE": ("red", gun((68, 76, 56, 74), (58, 68.5, 63.5, 72.5), (67.5, 74.5, 45, 56), (69, 75.5, 74, 83), (76, 78.5, 60, 72), (71, 74, 83, 95))),
}


def build(plan):
    m = Model(MATERIALS)
    body(m, plan)
    z = head(m, plan, "Dark")
    crest = [(h - 110, y) for h, y in plan["CREST"][0]["points"]]
    extrude_side(m, "IdPanel", crest, -0.011, 0.011)
    # gas mask: snout, two filters and slanted eyes
    m.lathe("Vest", (0, 0.822, z - 0.050), (0, -0.35, -1), [(0, 0.040), (0.062, 0.027)], 6, cap_end=True)
    for side in (-1, 1):
        m.lathe("Dark", (side * 0.030, 0.812, z - 0.056), (side, -0.4, -0.7), [(0, 0.021), (0.040, 0.021)], 6, cap_end=True)
        flat(m, "IdPanel", [(side * 0.012, 0.848, z - 0.082), (side * 0.060, 0.870, z - 0.064),
                            (side * 0.060, 0.848, z - 0.064), (side * 0.014, 0.832, z - 0.082)], (0, 0.84, z))
    # domed shoulder plates with a short spike
    for shoulder, elbow, _ in joints(plan, "ARM"):
        side = 1 if shoulder[0] > 0 else -1
        x, y, zs = shoulder[0] + side * 0.012, shoulder[1] - 0.012, shoulder[2]
        blob(m, "Vest", (x, y, zs), (0.076, 0.070, 0.082), 8, (-22, 28))
        blob(m, "IdPanel", (x, y, zs), (0.076, 0.070, 0.082), 8, (28, 62, 90))
        m.lathe("Dark", (x + side * 0.040, y + 0.040, zs), (side, 0.9, 0), [(0, 0.020), (0.062, 0.001)], 5)
    # ammunition boxes, thin pack, launcher slung across the back
    for x in (-0.055, 0.055):
        blob(m, "Vest", (x, 0.555, z_of(59.5)), (0.046, 0.058, 0.036), 7, (-55, 0, 55))
    x, zp, sx, sz = rect(plan["PACK"][0])
    y0, y1 = 50 - (zp + sz / 2) * 100, 50 - (zp - sz / 2) * 100
    loft(m, "Vest", [(0.500, sx * 0.38, y0 + 1.5, y1), (0.545, sx / 2, y0, y1), (0.690, sx / 2, y0, y1), (0.745, sx * 0.38, y0 + 2, y1)], 8, 0.6, cap=True)
    (x0, h0), (x1, h1) = plan["LAUNCHER"][0]["points"]
    a, b = ((x0 - 50) / 100, (h0 - 110) / 100, zp + sz / 2 + 0.016), ((x1 - 50) / 100, (h1 - 110) / 100, zp + sz / 2 + 0.016)
    length = sum((q - p) ** 2 for p, q in zip(a, b)) ** 0.5
    m.lathe("Dark", a, [q - p for p, q in zip(a, b)], [(0, 0.030), (0.05, 0.021), (length - 0.10, 0.021), (length - 0.09, 0.036), (length, 0.004)], 6, cap_start=True)
    # machine gun, bipod
    x = weapon(m, plan, (0.042, 0.062, 0.028, 0, 0.018, 0))
    h, y, _, sy = item_box(plan["GUN_SIDE"][5])
    for side in (-1, 1):
        m.tube("Dark", (x, h, z_of(y + 2)), (x + side * 0.040, h - 0.095, z_of(y + 3)), 0.007, 3)
    return m


if __name__ == "__main__":
    run_pipeline("soldier_enemy", "GEONEXUS - SOLDATO NEMICO", PLAN, build, MATERIALS, BUDGET)
