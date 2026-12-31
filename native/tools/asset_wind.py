#!/usr/bin/env python3
"""Hilltop wind farm: three turbines with separate spinning rotors (slot `wind`).

Run the phases in order from `native/`:
python tools/asset_wind.py plan | geometry | texture | import
"""

import math

from asset_kit import (Model, add, chaikin, cross, lerp, mul, normalize, rect, run_pipeline, site,
                       smoothstep, sub)
from surface_kit import dressed

BUDGET = 3000
MATERIALS = dressed({
    "Grass": {"color": "#7E9164", "roughness": 0.95, "metallic": 0.0, "variation": ("#A39C6A", 0.55, 4)},
    "Rock": {"color": "#77736A", "roughness": 0.92, "metallic": 0.0},
    "Track": {"color": "#B3A78C", "roughness": 0.95, "metallic": 0.0, "variation": ("#8E8570", 0.5, 7)},
    "Concrete": {"color": "#C9C7BD", "roughness": 0.80, "metallic": 0.02},
    "Tower": {"color": "#E9ECEC", "roughness": 0.42, "metallic": 0.10},
    "Nacelle": {"color": "#C3CDD2", "roughness": 0.38, "metallic": 0.25},
    "Blade": {"color": "#F4F5F3", "roughness": 0.36, "metallic": 0.05},
    "BladeTip": {"color": "#C8452F", "roughness": 0.40, "metallic": 0.05},
    "Roof": {"color": "#334A57", "roughness": 0.46, "metallic": 0.50},
    "Steel": {"color": "#87A6B3", "roughness": 0.34, "metallic": 0.70},
    "Safety": {"color": "#D17A1F", "roughness": 0.48, "metallic": 0.18},
}, Track=("earth", 2.5, True))
ROTOR_MATERIALS = ("Blade", "BladeTip")

# (plan position, hub height, blade length) in drawing units
TURBINES = (((27, 60), 64, 27), ((71, 70), 58, 25), ((56, 27), 46, 20))
PLAN = {
    "SITE": ("white", [("rectang", {"p1": [1, 1], "p2": [99, 99]})]),
    "HILL": ("green", [("pline", {"closed": True, "vertices": [
        [14, 6], [38, 2], [66, 3], [88, 9], [97, 28], [98, 54], [95, 78], [82, 93], [58, 98],
        [32, 97], [12, 88], [3, 68], [2, 42], [5, 20]]})]),
    "TOWER": ("cyan", [("circle", {"center": p, "radius": 3.6}) for p, _, _ in TURBINES]),
    # Rotor sweep seen from above: a line one diameter wide, upwind of the tower.
    "ROTOR": ("magenta", [("line", {"points": [[p[0] - b, p[1] - 6], [p[0] + b, p[1] - 6]]})
                          for p, _, b in TURBINES]),
    "TRACK": ("30", [("pline", {"vertices": v}) for v in (
        [[84, 10], [74, 20], [60, 20], [44, 30], [32, 44], [27, 55]], [[60, 20], [74, 36], [76, 52], [71, 65]])]),
    "SUBSTATION": ("yellow", [("rectang", {"p1": [78, 24], "p2": [90, 34]})]),
    # Elevations, drawn from x=110: one tower axis per turbine, up to hub height.
    "ELEVATION": ("cyan", [("line", {"points": [[120 + 40 * i, 0], [120 + 40 * i, h]]})
                           for i, (_, h, _) in enumerate(TURBINES)]),
}


def turbines(plan):
    """[(x, z, hub height, blade length, rotor z)] read from the drawing."""
    out = []
    for tower, rotor, axis in zip(plan["TOWER"], plan["ROTOR"], plan["ELEVATION"]):
        x, z = site(tower["center"])
        (x0, y0), (x1, _) = rotor["points"]
        out.append((x, z, axis["points"][1][1] / 100, abs(x1 - x0) / 200, (50 - y0) / 100))
    return out


def hubs(plan):
    return [(x, h, rz) for x, _, h, _, rz in turbines(plan)]


def outline_at(points, angle):
    """Distance from the site centre to the hill outline along `angle`."""
    d = (math.cos(angle), math.sin(angle))
    best = 0.4
    for p, q in zip(points, points[1:] + points[:1]):
        (ax, az), (bx, bz) = site(p), site(q)
        ex, ez = bx - ax, bz - az
        det = d[0] * -ez + ex * d[1]
        if abs(det) < 1e-9:
            continue
        t = (ax * -ez + ex * az) / det
        s = (d[0] * az - d[1] * ax) / det
        if t > 0 and -1e-6 <= s <= 1 + 1e-6:
            best = t
    return best


def build(plan):
    m = Model(MATERIALS)
    outline = chaikin(plan["HILL"][0]["points"], 2, closed=True)
    foot, top = 0.03, 0.115
    segs, rings = 48, 7

    def height(x, z):
        r = math.hypot(x, z)
        k = r / outline_at(outline, math.atan2(z, x)) if r > 1e-6 else 0.0
        roll = 0.012 * math.sin(8 * x + 1) * math.cos(9 * z)
        return lerp(top + roll, foot, smoothstep((k - 0.25) / 0.75))

    edge = [outline_at(outline, math.tau * i / segs) for i in range(segs + 1)]
    rows = []
    for j in range(rings + 1):
        k = max(j / rings, 0.002)
        row = []
        for i in range(segs + 1):
            a = math.tau * i / segs
            x, z = k * edge[i] * math.cos(a), k * edge[i] * math.sin(a)
            row.append((x, height(x, z), z))
        rows.append(row)
    m.grid("Grass", rows)
    for p, q in zip(rows[-1], rows[-1][1:]):
        m.face("Rock", [(p[0], 0, p[2]), (q[0], 0, q[2]), q, p], (p[0], 0, p[2]))

    # --- service tracks draped on the hill
    for item in plan["TRACK"]:
        pts = [site(p) for p in chaikin(item["points"], 2)]
        dense = [(lerp(a[0], b[0], t / 2), lerp(a[1], b[1], t / 2))
                 for a, b in zip(pts, pts[1:]) for t in range(2)] + [pts[-1]]
        sides = []
        for i, (x, z) in enumerate(dense):
            a, b = dense[max(i - 1, 0)], dense[min(i + 1, len(dense) - 1)]
            n = normalize((-(b[1] - a[1]), 0, b[0] - a[0]))
            sides.append([(x + s * n[0], height(x + s * n[0], z + s * n[2]) + 0.006, z + s * n[2])
                          for s in (-0.016, 0.016)])
        m.grid("Track", sides)

    # --- turbines
    for (x, z, hub, blade, rz), tower in zip(turbines(plan), plan["TOWER"]):
        r = tower["radius"] / 100
        ring = [height(x + 1.25 * r * math.cos(a), z + 1.25 * r * math.sin(a)) for a in range(6)]
        y = min(ring) - 0.004
        pad = max(ring) - y + 0.010
        scale = blade / 0.27
        m.lathe("Concrete", (x, y, z), (0, 1, 0), [(0, r * 1.25), (pad, r * 1.2)], 20, cap_end=True)
        base = y + pad
        length = hub - base
        m.lathe("Tower", (x, base, z), (0, 1, 0),
                [(length * t, lerp(0.031, 0.0165, t) * scale) for t in (0, 0.35, 0.7, 1)], 20)
        # nacelle: rounded capsule along +Z, hub in front
        nose = rz - z
        m.lathe("Nacelle", (x, hub, z - 0.045 * scale), (0, 0, 1),
                [(0, 0.001), (0.004, 0.018 * scale), (0.018, 0.025 * scale),
                 (0.045 * scale + nose - 0.016, 0.025 * scale), (0.045 * scale + nose - 0.010, 0.018 * scale)],
                14, cap_end=True)
        rotor(m, (x, hub, rz), blade, scale)

    # --- substation
    px, pz, sx, sz = rect(plan["SUBSTATION"][0])
    y = min(height(px + a * sx / 2, pz + b * sz / 2) for a in (-1, 1) for b in (-1, 1)) - 0.005
    m.box("Concrete", (px, y, pz), (sx, 0.03, sz), bevel=0.004)
    m.box("Concrete", (px - sx * 0.22, y + 0.03, pz), (sx * 0.42, 0.04, sz * 0.62))
    m.box("Roof", (px - sx * 0.22, y + 0.07, pz), (sx * 0.48, 0.012, sz * 0.72), bevel=0.005)
    m.box("Steel", (px + sx * 0.26, y + 0.03, pz), (0.032, 0.032, 0.04), bevel=0.004)
    m.lathe("Safety", (px + sx * 0.26, y + 0.062, pz), (0, 1, 0), [(0, 0.006), (0.022, 0.006)], 6, cap_end=True)
    return m


def rotor(m, hub, length, scale):
    """Spinner plus three tapered, twisted aerofoil blades around local Z."""
    m.lathe("Blade", sub(hub, (0, 0, 0.012 * scale)), (0, 0, 1),
            [(0, 0.021 * scale), (0.016 * scale, 0.0205 * scale), (0.028 * scale, 0.014 * scale),
             (0.034 * scale, 0.0008)], 14, cap_start=True)
    # (span fraction, chord, thickness, twist)
    stations = [(0.03, 0.020, 0.016, 0.9), (0.11, 0.032, 0.015, 0.6), (0.24, 0.050, 0.012, 0.36),
                (0.50, 0.040, 0.008, 0.17), (0.78, 0.029, 0.006, 0.07), (0.94, 0.020, 0.004, 0.03),
                (1.00, 0.007, 0.002, 0.0)]
    foil = [(-0.32, 0.0), (-0.18, 0.5), (0.18, 0.42), (0.68, 0.0), (0.18, -0.30), (-0.18, -0.42)]
    for b in range(3):
        a = math.tau * b / 3 + 0.35
        span, side = (math.sin(a), math.cos(a), 0.0), (math.cos(a), -math.sin(a), 0.0)
        loops = []
        for t, chord, thick, twist in stations:
            c, s = math.cos(twist), math.sin(twist)
            center = add(hub, mul(span, t * length))
            loops.append([add(center, add(
                mul(side, (u * chord * c - v * thick * s) * scale * 1.15),
                (0, 0, (u * chord * s + v * thick * c) * scale))) for u, v in foil])
        for k in range(len(loops) - 1):
            name = "BladeTip" if stations[k][0] >= 0.78 else "Blade"
            mid = [mul(add(p, q), 0.5) for p, q in zip(loops[k], loops[k + 1])]
            center = mul(add(loops[k][0], loops[k][3]), 0.5)
            for i in range(6):
                j = (i + 1) % 6
                quad = [loops[k][i], loops[k][j], loops[k + 1][j], loops[k + 1][i]]
                n = cross(sub(quad[1], quad[0]), sub(quad[3], quad[0]))
                if n[0] * (mid[i][0] - center[0]) + n[1] * (mid[i][1] - center[1]) + n[2] * (
                        (quad[0][2] + quad[1][2]) / 2 - center[2]) < 0:
                    n = mul(n, -1)
                m.face(name, quad, n)


if __name__ == "__main__":
    run_pipeline("wind", "GEONEXUS - PARCO EOLICO", PLAN, build, MATERIALS, BUDGET, ROTOR_MATERIALS, hubs, soil="#5B5D42")
