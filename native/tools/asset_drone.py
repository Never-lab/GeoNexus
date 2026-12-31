#!/usr/bin/env python3
"""Long-endurance strike drone with pusher propeller (slot `drone`), nose to -Z.

Run the phases in order from `native/`:
python tools/asset_drone.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, chaikin, run_pipeline, site
from war_paint import war_painted

BUDGET = 1200
MATERIALS = war_painted({
    "Body": {"color": "#AEB8BF", "roughness": 0.48, "metallic": 0.25, "variation": ("#98A3AB", 0.4, 5)},
    "Wing": {"color": "#97A3AC", "roughness": 0.48, "metallic": 0.25, "variation": ("#83909A", 0.4, 5)},
    "Dark": {"color": "#252C32", "roughness": 0.45, "metallic": 0.35},
    "Red": {"color": "#C23A2C", "roughness": 0.50, "metallic": 0.05},
    "Missile": {"color": "#59643F", "roughness": 0.60, "metallic": 0.15},
    "Propeller": {"color": "#30373D", "roughness": 0.40, "metallic": 0.30},
})
ROTOR = ("Propeller",)

PLAN = {
    "WING": ("cyan", [("pline", {"vertices": [[52, 57], [99, 50], [99, 46], [52, 45]], "closed": True})]),
    "TAIL": ("cyan", [("pline", {"vertices": [[51, 17], [68, 11], [68, 6], [51, 7]], "closed": True})]),
    "PROPELLER": ("red", [("circle", {"center": [50, 5], "radius": 9})]),
    "STORE": ("green", [("line", {"points": [[x, 44], [x, 60]]}) for x in (62, 70)]),
    # Fuselage: distance from the tail (y), half width (x - 110), half height (x - 130).
    "FUSELAGE_TOP": ("yellow", [("pline", {"vertices": [[112, 7], [113, 20], [113.4, 45], [113.6, 70], [114.4, 84], [113.4, 93], [110.4, 98]]})]),
    "FUSELAGE_SIDE": ("yellow", [("pline", {"vertices": [[132, 7], [133, 20], [133.4, 45], [133.8, 70], [136.2, 84], [134.2, 93], [130.4, 98]]})]),
    # Heights: sensor ball, stores, fuselage axis, V-tail tips.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (2.2, 5.2, 9.5, 24)]),
}


def hubs(plan):
    axis = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])[2]
    x, z = site(plan["PROPELLER"][0]["center"])
    return [(x, axis, z)]


def build(plan):
    m = Model(MATERIALS)
    ball, store_y, axis, tail_y = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    z_of = lambda y: (50 - y) / 100

    # --- fuselage with the bulged satellite dome
    wide = [((x - 110) / 100, y) for x, y in chaikin(plan["FUSELAGE_TOP"][0]["points"], 1)]
    tall = [((x - 130) / 100, y) for x, y in chaikin(plan["FUSELAGE_SIDE"][0]["points"], 1)]
    rows, normals = [], []
    for i, ((w, y), (h, _)) in enumerate(zip(wide, tall)):
        a, b = max(i - 1, 0), min(i + 1, len(wide) - 1)
        slope = (wide[b][0] - wide[a][0] + tall[b][0] - tall[a][0]) / 2 / ((wide[b][1] - wide[a][1]) / 100)
        ring = [math.tau * j / 14 for j in range(15)]
        # the belly stays flat, the bulge goes up
        rows.append([(math.sin(t) * w, axis + math.cos(t) * (h if math.cos(t) > 0 else min(h, 0.036)), z_of(y)) for t in ring])
        normals.append([(math.sin(t), math.cos(t), slope) for t in ring])
    m.grid("Body", rows, normals)
    m.face("Dark", rows[0][:-1], (0, 0, 1))
    m.face("Body", rows[-1][:-1], (0, 0, -1))
    m.box("Dark", (0, axis + 0.030, z_of(26)), (0.030, 0.022, 0.075), bevel=0.008)  # engine intake

    # --- sensor ball
    m.lathe("Dark", (0, ball, z_of(88)), (0, 1, 0),
            [(0.022 * math.sin(a), max(0.022 * math.cos(a), 5e-4)) for a in (math.pi * (k / 6 - 0.5) for k in range(7))], 12)
    m.tube("Dark", (0, ball + 0.018, z_of(88)), (0, axis - 0.026, z_of(88)), 0.012, 8)

    for side in (-1, 1):
        half = lambda item: [(side * site(p)[0], site(p)[1]) for p in item["points"]]
        (lx, lz), (tx, tz), (ex, ez), (rx, rz) = half(plan["WING"][0])
        wy = axis + 0.006
        cut = 0.86  # painted wing tips
        mid = lambda a, b: a + (b - a) * cut
        root = ((0, wy, lz), (0, wy, rz))
        knee = ((mid(lx, tx), wy + 0.018, mid(lz, tz)), (mid(rx, ex), wy + 0.018, mid(rz, ez)))
        m.wing("Wing", root, knee, 0.020, 0.009)
        m.wing("Red", knee, ((tx, wy + 0.022, tz), (ex, wy + 0.022, ez)), 0.009, 0.004)
        (lx, lz), (tx, tz), (ex, ez), (rx, rz) = half(plan["TAIL"][0])
        m.wing("Wing", ((0, axis + 0.010, lz), (0, axis + 0.010, rz)), ((tx * 0.72, tail_y, tz), (ex * 0.72, tail_y, ez)),
               0.012, 0.005, up=(-side * 0.72, 0.70, 0))
        for item in plan["STORE"]:
            (sx, z0), (_, z1) = half(item)
            m.lathe("Missile", (sx, store_y, min(z0, z1)), (0, 0, 1), [(0, 0.002), (0.022, 0.009), (0.150, 0.009)], 8, cap_end=True)
            m.box("Dark", (sx, store_y + 0.007, (z0 + z1) / 2), (0.006, wy - store_y, 0.060))
            for t in (math.pi / 4, 3 * math.pi / 4):
                m.box("Missile", (sx, store_y - 0.016 if t < 1 else store_y - 0.002, max(z0, z1) - 0.018),
                      (0.004, 0.032, 0.024) if t < 1 else (0.032, 0.004, 0.024), bottom=True)

    # --- propeller, spun by the engine around local Z
    (hx, hy, hz), = hubs(plan)
    r = plan["PROPELLER"][0]["radius"] / 100
    m.lathe("Propeller", (hx, hy, hz - 0.018), (0, 0, 1), [(0, 0.016), (0.022, 0.014), (0.042, 0.002)], 10)
    for k in range(3):
        a = math.tau * k / 3 + 0.3
        d, n = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
        for z, sign in ((-0.002, -1), (0.002, 1)):
            m.face("Propeller", [(hx + d[0] * t + n[0] * w, hy + d[1] * t + n[1] * w, hz + z)
                                 for t, w in ((0.008, -0.007), (r, -0.005), (r, 0.005), (0.008, 0.007))], (0, 0, sign))
    return m


if __name__ == "__main__":
    run_pipeline("drone", "GEONEXUS - DRONE D'ATTACCO", PLAN, build, MATERIALS, BUDGET, ROTOR, hubs)
