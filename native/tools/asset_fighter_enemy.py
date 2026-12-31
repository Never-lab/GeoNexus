#!/usr/bin/env python3
"""Hostile twin-engine fighter (slot `fighter_enemy`), nose to -Z.

Same family as `fighter`, meaner: cranked delta with claw tips, canards, two
burning nozzles, tall raked fins and missiles. `IdPanel` paints the claws, the
leading edges of the fins and the "eyes" beside the canopy.

Run the phases in order from `native/`:
python tools/asset_fighter_enemy.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, polyline_at, run_pipeline
from vehicle_kit import blended_body, contour, flat, levels, z_of
from war_paint import war_painted

BUDGET = 1500
MATERIALS = war_painted({
    "Body": {"color": "#727B83", "roughness": 0.48, "metallic": 0.35, "variation": ("#5D666E", 0.50, 5)},
    "Wing": {"color": "#5B646C", "roughness": 0.50, "metallic": 0.35, "variation": ("#495158", 0.45, 5)},
    "Dark": {"color": "#252C32", "roughness": 0.45, "metallic": 0.35},
    "Glass": {"color": "#1C3348", "roughness": 0.10, "metallic": 0.60},
    "Burner": {"color": "#E0702C", "roughness": 0.40, "metallic": 0.0, "emissive": "#FF7A2C"},
    "IdPanel": {"color": "#C25D5D", "roughness": 0.45, "metallic": 0.20},
}, enemy=True)

PLAN = {
    # Starboard half: body, cranked wing (lead root, knee, tip, trailing tip, knee, root), canard.
    "BODY": ("yellow", [("pline", {"vertices": [[57.4, 6], [58.8, 14], [59.6, 28], [59.4, 44], [57.4, 58], [55, 70], [54, 80], [52.4, 90], [50, 99]]})]),
    "WING": ("cyan", [("pline", {"vertices": [[56, 70], [75, 40], [93, 17], [92, 10], [75, 23], [57, 15]], "closed": True})]),
    "CANARD": ("cyan", [("pline", {"vertices": [[53, 83.5], [67.5, 73], [67.5, 69.5], [53.6, 75]], "closed": True})]),
    "CANOPY": ("green", [("pline", {"vertices": [[50, 64], [52, 69], [52.6, 76], [52, 83], [50, 90]]})]),
    "INTAKE": ("red", [("pline", {"vertices": [[53.6, 71], [58.2, 66], [59.4, 42], [54, 42]], "closed": True})]),
    "NOZZLE": ("red", [("circle", {"center": [54, 6], "radius": 3.5})]),
    "MISSILE": ("magenta", [("line", {"points": [[x, y], [x, y + 21]]}) for x, y in ((66, 27), (73, 21))]),
    # Side view: height + 110 (back, belly) and the fin (root lead, tip lead, tip trail, root trail).
    "BACK": ("magenta", [("pline", {"vertices": [[113.6, 6], [114.4, 16], [115.6, 32], [116, 48], [115.4, 62], [114, 76], [112.2, 90], [110, 99]]})]),
    "BELLY": ("magenta", [("pline", {"vertices": [[113.6, 6], [114.6, 16], [115.6, 32], [115.6, 55], [114.4, 68], [112.6, 82], [111.4, 92], [110, 99]]})]),
    "FIN": ("red", [("pline", {"vertices": [[112.6, 37], [129.5, 11], [129.5, 3.5], [112.6, 13]], "closed": True})]),
    # Heights: body axis.
    "LEVELS": ("white", [("line", {"points": [[140, 5.6], [150, 5.6]]})]),
}


def build(plan):
    m = Model(MATERIALS)
    axis, = levels(plan)
    body = contour(plan["BODY"][0], 50, 1)
    back, belly = (contour(plan[k][0], 110, 1) for k in ("BACK", "BELLY"))
    width = lambda y: polyline_at(body, y) / 100
    above = lambda y: polyline_at(back, y) / 100
    below = lambda y: polyline_at(belly, y) / 100
    blended_body(m, width, above, below, axis, [6, 10, 16, 24, 34, 46, 56, 63, 69, 75, 81, 87, 92, 96, 99])

    # --- dark armoured spine
    spine = [16, 24, 34, 46, 56, 63, 66]
    for y0, y1 in zip(spine, spine[1:]):
        a, b = [(0.0045 + 0.013 * min(1.0, (y - 12) / 30), axis + above(y) * 0.985 + 0.0015, z_of(y)) for y in (y0, y1)]
        m.face("Dark", [(-a[0], *a[1:]), a, b, (-b[0], *b[1:])], (0, 1, 0))

    # --- narrow canopy
    glass = contour(plan["CANOPY"][0], 50, 1)
    rows, normals = [], []
    for y in (64, 66.5, 70, 75, 80, 84.5, 88, 90):
        w = polyline_at(glass, y) / 100
        foot = above(y) * 0.92
        arc = [math.pi * k / 8 for k in range(9)]
        rows.append([(math.cos(t) * w, axis + foot + math.sin(t) * w * 0.80, z_of(y)) for t in arc])
        lean = 0.5 if y > 82 else -0.4 if y < 70 else 0.0
        normals.append([(math.cos(t), math.sin(t) + 0.1, -lean) for t in arc])
    m.grid("Glass", rows, normals)

    nx, ny = plan["NOZZLE"][0]["center"]
    r = plan["NOZZLE"][0]["radius"] / 100
    for side in (-1, 1):
        half = lambda item: [(side * (x - 50) / 100, z_of(y)) for x, y in item["points"]]
        # --- twin nozzles with their glow
        origin = (side * (nx - 50) / 100, axis, z_of(ny + 2))
        m.lathe("Dark", origin, (0, 0, 1), [(0, r), (0.030, r * 0.95), (0.062, r * 0.74)], 12)
        m.lathe("Dark", origin, (0, 0, 1), [(0.0621, r * 0.74), (0.036, r * 0.66)], 12)
        m.face("Burner", [(origin[0] + math.cos(t) * r * 0.68, axis + math.sin(t) * r * 0.68, origin[2] + 0.040)
                          for t in (math.tau * k / 12 for k in range(12))], (0, 0, 1))

        # --- raked intakes
        (ix, iz), (ox, oz), (rx, rz), (sx, sz) = half(plan["INTAKE"][0])
        mouth = [(ix, axis + 0.016, iz), (ox, axis + 0.006, oz), (ox * 0.94, axis - 0.032, oz + 0.022), (ix, axis - 0.036, iz + 0.024)]
        rear = [(sx, axis + 0.016, sz), (rx, axis + 0.002, rz), (rx * 0.90, axis - 0.030, rz), (sx, axis - 0.038, sz)]
        core = (side * 0.06, axis - 0.008, (iz + rz) / 2)
        for i in range(3):
            flat(m, "Body", [mouth[i], mouth[i + 1], rear[i + 1], rear[i]], core)
        centre = [sum(p[k] for p in mouth) / 4 for k in range(3)]
        flat(m, "Body", mouth, core)
        flat(m, "Dark", [tuple(lerp(c, p, 0.80) - (0.001 if k == 2 else 0) for k, (c, p) in enumerate(zip(centre, q))) for q in mouth], core)

        # --- cranked delta, swept claw tips
        lead, knee, tip, tip_b, knee_b, trail = half(plan["WING"][0])
        y = axis + 0.002
        at = lambda p, h=y: (p[0], h, p[1])
        root = ((lead[0] * 0.6, y, lead[1]), (trail[0] * 0.6, y, trail[1]))
        mid = (at(knee), at(knee_b))
        cut = 0.42
        claw = (tuple(lerp(a, b, cut) for a, b in zip(at(knee), at(tip))), tuple(lerp(a, b, cut) for a, b in zip(at(knee_b), at(tip_b))))
        m.wing("Wing", root, mid, 0.024, 0.012)
        m.wing("Wing", mid, claw, 0.012, 0.008)
        m.wing("IdPanel", claw, (at(tip), at(tip_b)), 0.008, 0.003)
        c = half(plan["CANARD"][0])
        h = axis + 0.012
        m.wing("Wing", ((c[0][0] * 0.6, h, c[0][1]), (c[3][0] * 0.6, h, c[3][1])), (at(c[1], h + 0.010), at(c[2], h + 0.010)), 0.010, 0.003)

        # --- tall raked fins with painted tips
        points = [((v - 110) / 100, z_of(py)) for v, py in plan["FIN"][0]["points"]]
        cant = lambda v: side * (0.066 + (v - points[0][0]) * 0.50)
        fin = lambda v, z: (cant(v), axis + v, z)
        (h0, z0), (h1, z1), (h2, z2), (h3, z3) = points
        k = 0.66
        neck = (fin(lerp(h0, h1, k), lerp(z0, z1, k)), fin(lerp(h3, h2, k), lerp(z3, z2, k)))
        m.wing("Wing", (fin(h0, z0), fin(h3, z3)), neck, 0.012, 0.007, up=(side, -0.50, 0))
        m.wing("IdPanel", neck, (fin(h1, z1), fin(h2, z2)), 0.007, 0.004, up=(side, -0.50, 0))

        # --- missiles under the wings
        for item in plan["MISSILE"]:
            (px, z1), (_, z0) = half(item)
            z0, z1 = min(z0, z1), max(z0, z1)
            low = axis - 0.030
            m.lathe("Body", (px, low, z0), (0, 0, 1), [(0.030, 0.0085), (z1 - z0, 0.0085)], 8, cap_end=True)
            m.lathe("IdPanel", (px, low, z0), (0, 0, 1), [(0, 0.001), (0.030, 0.0085)], 8)
            m.box("Dark", (px, low + 0.006, (z0 + z1) / 2 + 0.02), (0.006, 0.024, 0.070))

        # --- eyes along the nose chine
        def skin(y, t):
            """Point on the upper facet beside the chine, t from the chine upwards."""
            w, h = width(y), above(y)
            return (side * (lerp(w, w * 0.62, t) + 0.0012), axis + h * 0.66 * t + 0.0018, z_of(y))
        flat(m, "IdPanel", [skin(91.5, 0.30), skin(84, 0.95), skin(80, 0.95), skin(83.5, 0.30)], (0, axis, z_of(85)))
    return m


if __name__ == "__main__":
    run_pipeline("fighter_enemy", "GEONEXUS - CACCIA NEMICO", PLAN, build, MATERIALS, BUDGET)
