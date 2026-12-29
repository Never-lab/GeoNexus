#!/usr/bin/env python3
"""Twin-engine airliner for long-haul routes (slot `airliner`), nose to -Z.

Run the phases in order from `native/`:
python tools/asset_airliner.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, run_pipeline, site

BUDGET = 1500  # one per long-haul partner, always moving
MATERIALS = {
    "White": {"color": "#F0F2F2", "roughness": 0.30, "metallic": 0.15},
    "Blue": {"color": "#1F5A96", "roughness": 0.35, "metallic": 0.15},
    "Wing": {"color": "#B9C2CA", "roughness": 0.38, "metallic": 0.50, "variation": ("#A0AAB3", 0.35, 5)},
    "Engine": {"color": "#D5DADE", "roughness": 0.30, "metallic": 0.65},
    "Dark": {"color": "#1B232B", "roughness": 0.35, "metallic": 0.40},
}

PLAN = {
    "AXIS": ("white", [("line", {"points": [[50, 1], [50, 99]]})]),
    # Starboard half outlines (leading root, leading tip, trailing tip, trailing root).
    "WING": ("cyan", [("pline", {"vertices": [[53, 61], [97, 37], [97, 32], [53, 42]], "closed": True})]),
    "TAILPLANE": ("cyan", [("pline", {"vertices": [[51, 15], [67, 6.5], [67, 3], [51, 6]], "closed": True})]),
    "ENGINE": ("magenta", [("circle", {"center": [67, 57], "radius": 3.1})]),
    # Fuselage profile: distance from the tail (y) against radius (x - 110).
    "FUSELAGE": ("yellow", [("pline", {"vertices": [[111, 1], [112.6, 8], [114.6, 18], [115, 26], [115, 82],
                                                    [114.3, 90], [112.6, 95.5], [110.8, 98.4], [110.05, 99]]})]),
    # Fin side view: plan depth against height (x - 130), leading root first.
    "FIN": ("red", [("pline", {"vertices": [[144, 19], [161, 7], [161, 2], [144, 5]], "closed": True})]),
    # Heights: engine centre, wing root, fuselage axis.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (3.03, 7.5, 10)]),
}


def build(plan):
    m = Model(MATERIALS)
    engine_y, wing_y, axis_y = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    z_of = lambda y: (50 - y) / 100

    # --- fuselage: white barrel, blue tail cone, dark cockpit
    profile = sorted((y, (x - 110) / 100) for x, y in plan["FUSELAGE"][0]["points"])
    split = next(i for i, (y, _) in enumerate(profile) if y >= 26)
    tail_up = lambda y: axis_y + 0.022 * max(0.0, (26 - y) / 25) ** 1.5
    for mat, part in (("Blue", profile[:split + 1]), ("White", profile[split:])):
        rings = []
        for i, (y, r) in enumerate(part):
            k = profile.index((y, r))
            (y0, r0), (y1, r1) = profile[max(k - 1, 0)], profile[min(k + 1, len(profile) - 1)]
            slope = (r1 - r0) / max((y1 - y0) / 100, 1e-6)
            ring = [math.tau * j / 16 for j in range(17)]
            rings.append(([(math.sin(a) * r, tail_up(y) + math.cos(a) * r, z_of(y)) for a in ring],
                          [(math.sin(a), math.cos(a), slope) for a in ring]))
        m.grid(mat, [r[0] for r in rings], [r[1] for r in rings])
    y, r = profile[0]
    m.face("Dark", [(math.sin(a) * r, tail_up(y) + math.cos(a) * r, z_of(y)) for a in (math.tau * j / 16 for j in range(16))], (0, 0, 1))
    body = 0.05
    for side in (-1, 1):
        # window line and cockpit panes sit just outside the barrel
        a = 0.28
        for w0, w1 in ((28, 60), (62.5, 82)):
            pts = []
            for y in (w0, w1):
                for ang in (a - 0.09, a + 0.09):
                    pts.append((side * math.cos(ang) * body * 1.012, axis_y + math.sin(ang) * body * 1.012, z_of(y)))
            m.face("Dark", [pts[0], pts[1], pts[3], pts[2]], (side, a, 0))
        for u0, u1 in ((0.10, 0.55), (0.62, 1.05)):
            pts = []
            for y, r in ((90.6, 0.0432), (94.4, 0.0312)):
                pts.append([(side * math.sin(t) * r * 1.02, axis_y + math.cos(t) * r * 1.02, z_of(y)) for t in (u0, u1)])
            m.face("Dark", [pts[0][0], pts[0][1], pts[1][1], pts[1][0]], (side * 0.6, 0.8, -0.5))

    # --- wings, winglets, tailplane
    def half(item, side):
        return [(side * site(p)[0], site(p)[1]) for p in item["points"]]
    for side in (-1, 1):
        (lx, lz), (tx, tz), (ex, ez), (rx, rz) = half(plan["WING"][0], side)
        tip_y = wing_y + 0.035
        root, tip = ((lx, wing_y, lz), (rx, wing_y, rz)), ((tx, tip_y, tz), (ex, tip_y, ez))
        inner = ((0, wing_y, lz - 0.012), (0, wing_y, rz))
        m.wing("Wing", inner, root, 0.030, 0.026)
        m.wing("Wing", root, tip, 0.026, 0.006)
        m.wing("Blue", tip, ((tx + side * 0.012, tip_y + 0.055, tz + 0.045), (ex + side * 0.012, tip_y + 0.055, ez + 0.022)),
               0.006, 0.003, up=(side, 0.2, 0))
        (lx, lz), (tx, tz), (ex, ez), (rx, rz) = half(plan["TAILPLANE"][0], side)
        ty = axis_y + 0.022
        m.wing("Wing", ((lx * 0.5, ty, lz), (rx * 0.5, ty, rz)), ((tx, ty + 0.012, tz), (ex, ty + 0.012, ez)), 0.016, 0.005)

        # --- engine nacelle on its pylon
        ex, ez = half({"points": [plan["ENGINE"][0]["center"]]}, side)[0]
        r = plan["ENGINE"][0]["radius"] / 100
        m.lathe("Engine", (ex, engine_y, ez), (0, 0, 1), [(-0.055, r * 0.88), (-0.040, r), (0.010, r), (0.055, r * 0.72)], 14)
        m.lathe("Dark", (ex, engine_y, ez), (0, 0, 1), [(-0.0545, r * 0.86), (-0.040, r * 0.70)], 14, cap_end=False)
        m.face("Dark", [(ex + math.cos(t) * r * 0.86, engine_y + math.sin(t) * r * 0.86, ez - 0.048)
                        for t in (math.tau * k / 14 for k in range(14))], (0, 0, -1))
        m.lathe("Dark", (ex, engine_y, ez), (0, 0, 1), [(0.050, r * 0.66), (0.080, r * 0.22)], 10, cap_end=True)
        m.box("Wing", (ex, engine_y + r * 0.7, ez + 0.035), (0.008, 0.034, 0.085))

    # --- fin
    (h0, y0), (h1, y1), (h2, y2), (h3, y3) = [((p[0] - 130) / 100, p[1]) for p in plan["FIN"][0]["points"]]
    m.wing("Blue", ((0, h0 - 0.012, z_of(y0)), (0, h3 - 0.012, z_of(y3))), ((0, h1, z_of(y1)), (0, h2, z_of(y2))),
           0.016, 0.006, up=(1, 0, 0))
    return m


if __name__ == "__main__":
    run_pipeline("airliner", "GEONEXUS - AEREO DI LINEA", PLAN, build, MATERIALS, BUDGET)
