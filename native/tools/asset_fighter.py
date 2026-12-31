#!/usr/bin/env python3
"""Single-engine stealth fighter (slot `fighter`), nose to -Z.

`IdPanel` is recoloured by the engine for friend or foe: wing and fin tips.

Run the phases in order from `native/`:
python tools/asset_fighter.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, polyline_at, run_pipeline
from vehicle_kit import contour, flat, levels, z_of

BUDGET = 1500
MATERIALS = {
    "Body": {"color": "#AEB8BF", "roughness": 0.48, "metallic": 0.30, "variation": ("#98A3AB", 0.45, 5)},
    "Wing": {"color": "#97A3AC", "roughness": 0.48, "metallic": 0.30, "variation": ("#83909A", 0.4, 5)},
    "Dark": {"color": "#252C32", "roughness": 0.45, "metallic": 0.35},
    "Glass": {"color": "#1C3348", "roughness": 0.10, "metallic": 0.60},
    "Burner": {"color": "#E08A3C", "roughness": 0.40, "metallic": 0.0, "emissive": "#FF9A3C"},
    "IdPanel": {"color": "#C8AE74", "roughness": 0.45, "metallic": 0.20},
}

PLAN = {
    # Starboard half: body with intakes, wing, tailplane, canopy.
    "BODY": ("yellow", [("pline", {"vertices": [[54.6, 5], [57, 12], [58.6, 26], [59.4, 45], [58.6, 58], [56, 68], [54.6, 76], [54, 84], [52.6, 92], [50, 99]]})]),
    "WING": ("cyan", [("pline", {"vertices": [[58, 61], [88, 34.5], [88, 28], [57, 23]], "closed": True})]),
    "TAILPLANE": ("cyan", [("pline", {"vertices": [[56.5, 20], [74, 8.5], [74, 4], [56, 3.5]], "closed": True})]),
    "CANOPY": ("green", [("pline", {"vertices": [[50, 60], [52.4, 65], [53, 72], [52.5, 80], [50, 87.5]]})]),
    "INTAKE": ("red", [("pline", {"vertices": [[54, 71.5], [58.8, 68.5], [59.2, 46], [54, 46]], "closed": True})]),
    # Side view: height + 110 (back, belly) and the fin (root lead, tip lead, tip trail, root trail).
    "BACK": ("magenta", [("pline", {"vertices": [[114, 5], [115, 14], [116, 30], [116.4, 48], [115.6, 62], [114.2, 76], [112.4, 90], [110, 99]]})]),
    "BELLY": ("magenta", [("pline", {"vertices": [[113.4, 5], [114.4, 14], [115.4, 30], [115.4, 55], [114.4, 68], [112.6, 82], [111.4, 92], [110, 99]]})]),
    "FIN": ("red", [("pline", {"vertices": [[113.5, 29], [128.5, 14.5], [128.5, 7.5], [113.5, 9.5]], "closed": True})]),
    # Heights: body axis.
    "LEVELS": ("white", [("line", {"points": [[140, 5.4], [150, 5.4]]})]),
}


def build(plan):
    m = Model(MATERIALS)
    axis, = levels(plan)
    body = contour(plan["BODY"][0], 50, 1)
    back, belly = (contour(plan[k][0], 110, 1) for k in ("BACK", "BELLY"))
    width = lambda y: polyline_at(body, y) / 100
    above = lambda y: polyline_at(back, y) / 100
    below = lambda y: polyline_at(belly, y) / 100

    # --- blended body: soft back and belly meeting at a sharp chine
    stations = [5, 9, 14, 22, 32, 44, 54, 62, 67, 72, 78, 85, 91, 95.5, 99]
    upper = ((0.0, 1.0), (0.32, 0.94), (0.62, 0.66), (1.0, 0.0))
    lower = ((1.0, 0.0), (0.72, 0.74), (0.40, 1.0), (0.0, 1.0))
    for shape, high, sign in ((upper, above, 1), (lower, below, -1)):
        for side in (-1, 1):
            rows = [[(side * width(y) * a, axis + sign * high(y) * b, z_of(y)) for a, b in shape] for y in stations]
            normals = []
            for r, y in enumerate(stations):
                y0, y1 = stations[max(r - 1, 0)], stations[min(r + 1, len(stations) - 1)]
                slope = ((width(y1) + high(y1)) - (width(y0) + high(y0))) / 2 / ((y1 - y0) / 100)
                line = []
                for c in range(len(shape)):
                    (a0, b0), (a1, b1) = shape[max(c - 1, 0)], shape[min(c + 1, len(shape) - 1)]
                    dx, dy = (a1 - a0) * width(min(y, 96)), (b1 - b0) * high(min(y, 96))
                    nx, ny = abs(dy), abs(dx)
                    if shape[c][0] == 0.0:
                        nx = 0.0
                    k = math.hypot(nx, ny) or 1.0
                    line.append((side * nx / k, sign * ny / k, slope))
                normals.append(line)
            m.grid("Body", rows[:-2], normals[:-2])
            m.grid("Wing", rows[-3:], normals[-3:])  # radome
    ring = [(width(5) * a, above(5) * b) for a, b in upper] + [(width(5) * a, -below(5) * b) for a, b in lower[1:]]
    ring += [(-x, y) for x, y in reversed(ring) if x > 1e-6]
    m.face("Dark", [(x, axis + y, z_of(5)) for x, y in ring], (0, 0, 1))

    # --- engine nozzle with its glow
    m.lathe("Dark", (0, axis, z_of(7)), (0, 0, 1), [(0, 0.041), (0.030, 0.038), (0.056, 0.030)], 12)
    m.lathe("Dark", (0, axis, z_of(7)), (0, 0, 1), [(0.0561, 0.030), (0.034, 0.026)], 12)
    m.face("Burner", [(math.cos(t) * 0.027, axis + math.sin(t) * 0.027, z_of(7) + 0.036) for t in (math.tau * k / 12 for k in range(12))], (0, 0, 1))

    # --- canopy
    glass = contour(plan["CANOPY"][0], 50, 1)
    spots = [60, 62.5, 66, 71, 76, 81, 85, 87.5]
    rows, normals = [], []
    for y in spots:
        w = polyline_at(glass, y) / 100
        h = w * 0.86
        foot = above(y) * 0.93
        arc = [math.pi * k / 8 for k in range(9)]
        rows.append([(math.cos(t) * w, axis + foot + math.sin(t) * h, z_of(y)) for t in arc])
        lean = 0.5 if y > 80 else -0.4 if y < 66 else 0.0
        normals.append([(math.cos(t), math.sin(t) + 0.1, -lean) for t in arc])
    m.grid("Glass", rows, normals)

    for side in (-1, 1):
        half = lambda item: [(side * (x - 50) / 100, z_of(y)) for x, y in item["points"]]
        # intake ducts merging into the wing root
        (ix, iz), (ox, oz), (rx, rz), (sx, sz) = half(plan["INTAKE"][0])
        mouth = [(ix, axis + 0.018, iz), (ox, axis + 0.006, oz), (ox * 0.96, axis - 0.028, oz + 0.012), (ix, axis - 0.034, iz + 0.014)]
        rear = [(sx, axis + 0.018, sz), (rx, axis + 0.002, rz), (rx * 0.90, axis - 0.028, rz), (sx, axis - 0.036, sz)]
        core = (side * 0.06, axis - 0.008, (iz + rz) / 2)
        for i in range(3):
            flat(m, "Body", [mouth[i], mouth[i + 1], rear[i + 1], rear[i]], core)
        centre = [sum(p[k] for p in mouth) / 4 for k in range(3)]
        flat(m, "Body", mouth, core)
        flat(m, "Dark", [tuple(lerp(c, p, 0.80) - (0.001 if k == 2 else 0) for k, (c, p) in enumerate(zip(centre, q))) for q in mouth], core)

        # wings and tailplanes with painted tips
        for item, root_t, tip_t, cut in ((plan["WING"][0], 0.022, 0.006, 0.80), (plan["TAILPLANE"][0], 0.012, 0.004, 1.0)):
            (lx, lz), (tx, tz), (ex, ez), (rx, rz) = half(item)
            y = axis + 0.002
            mid = lambda a, b: lerp(a, b, cut)
            knee = ((mid(lx, tx), y, mid(lz, tz)), (mid(rx, ex), y, mid(rz, ez)))
            m.wing("Wing", ((lx * 0.6, y, lz), (rx * 0.6, y, rz)), knee, root_t, lerp(root_t, tip_t, cut))
            if cut < 1:
                m.wing("IdPanel", knee, ((tx, y, tz), (ex, y, ez)), lerp(root_t, tip_t, cut), tip_t)

        # canted fins
        points = [((h - 110) / 100, z_of(y)) for h, y in plan["FIN"][0]["points"]]
        cant = lambda h: side * (0.052 + (h - points[0][0]) * 0.42)
        at = lambda h, z: (cant(h), axis + h, z)
        (h0, z0), (h1, z1), (h2, z2), (h3, z3) = points
        k = 0.76
        knee = (at(lerp(h0, h1, k), lerp(z0, z1, k)), at(lerp(h3, h2, k), lerp(z3, z2, k)))
        m.wing("Wing", (at(h0, z0), at(h3, z3)), knee, 0.012, 0.006, up=(side, -0.42, 0))
        m.wing("IdPanel", knee, (at(h1, z1), at(h2, z2)), 0.006, 0.004, up=(side, -0.42, 0))
    return m


if __name__ == "__main__":
    run_pipeline("fighter", "GEONEXUS - CACCIA STEALTH", PLAN, build, MATERIALS, BUDGET)
