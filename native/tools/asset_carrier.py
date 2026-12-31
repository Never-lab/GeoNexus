#!/usr/bin/env python3
"""Aircraft carrier with angled deck, island and parked jets (slot `carrier`).

The bow points to plan "up" (-Z, the engine's forward). The alert ring and the
spinning radar are spawned by the engine above the island mast.

Run the phases in order from `native/`:
python tools/asset_carrier.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, polyline_at, rect, run_pipeline, site
from war_paint import war_painted

BUDGET = 3000
MATERIALS = war_painted({
    "Hull": {"color": "#7C8993", "roughness": 0.50, "metallic": 0.40, "variation": ("#66727C", 0.45, 6)},
    "Boot": {"color": "#8E2F2A", "roughness": 0.65, "metallic": 0.10},
    "Deck": {"color": "#40474D", "roughness": 0.88, "metallic": 0.10, "variation": ("#33393E", 0.5, 8)},
    "White": {"color": "#EDEFEA", "roughness": 0.70, "metallic": 0.0},
    "Yellow": {"color": "#E9B52B", "roughness": 0.60, "metallic": 0.0},
    "Island": {"color": "#A5B0B8", "roughness": 0.45, "metallic": 0.40, "variation": ("#8A969F", 0.4, 6)},
    "Glass": {"color": "#1C3348", "roughness": 0.10, "metallic": 0.60},
    "Jet": {"color": "#C5CCD2", "roughness": 0.40, "metallic": 0.45},
    "Dark": {"color": "#23292E", "roughness": 0.80, "metallic": 0.20},
})

RECT = "rectang"
PLAN = {
    # Flight deck outline: angled landing strip bulging to port (left).
    "DECK": ("cyan", [("pline", {"vertices": [
        [41, 2], [60, 2], [62, 8], [65, 22], [65, 58], [61, 70], [58, 98], [44, 98],
        [42, 82], [36, 66], [32, 50], [32, 24], [38, 12]], "closed": True})]),
    # Starboard contours of the hull, mirrored around x=50.
    "HULL_TOP": ("magenta", [("pline", {"vertices": [[58, 3], [60, 14], [61, 40], [60, 68], [57, 86], [53.5, 97.5]]})]),
    "HULL_WATER": ("blue", [("pline", {"vertices": [[55, 4], [58, 14], [59, 40], [57.5, 68], [53.5, 86], [50.4, 94]]})]),
    "STRIP": ("yellow", [("line", {"points": [[49.5, 5], [37, 62]]})]),
    "CATAPULT": ("white", [("line", {"points": [[48, 62], [48, 95]]}), ("line", {"points": [[55, 60], [54, 95]]})]),
    "ELEVATOR": ("white", [(RECT, {"p1": [59, y], "p2": [64.5, y + 9]}) for y in (25, 57)]),
    "ISLAND": ("red", [(RECT, {"p1": [58.5, 38], "p2": [63.5, 53]})]),
    "JET": ("green", [("circle", {"center": c, "radius": 3}) for c in (
        [59.5, 7], [60, 16], [56, 25], [55, 33], [54, 41], [53.5, 49], [58, 69])]),
    # Heights: boot top, hangar sill, deck underside, deck, island roof, mast.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (1.4, 4, 7.5, 9, 18, 27)]),
}


def jet(m, x, y, z, heading, s=0.036):
    """Parked delta jet, nose along `heading` (0 = -Z)."""
    c, k = math.cos(heading), math.sin(heading)
    at = lambda px, py, pz: (x + (px * c - pz * k) * s, y + py * s, z + (px * k + pz * c) * s)
    nose, tail = at(0, 0.30, -1.15), at(0, 0.34, 0.85)
    left, right = at(-0.24, 0.28, 0.1), at(0.24, 0.28, 0.1)
    spine = at(0, 0.56, -0.1)
    for a, b in ((nose, left), (right, nose), (left, tail), (tail, right)):
        u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, spine)]
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        m.face("Jet", [a, b, spine], n if n[1] > 0 else tuple(-i for i in n))
    for side in (-1, 1):
        m.face("Jet", [at(side * 0.12, 0.31, -0.45), at(side * 0.92, 0.30, 0.45), at(side * 0.12, 0.31, 0.55)], (0, 1, 0))
        fin = [at(side * 0.24, 0.32, 0.35), at(side * 0.24, 0.32, 0.88), at(side * 0.36, 0.82, 0.92)]
        out = (side * c, 0.2, side * k)
        m.face("Jet", fin, out)
        m.face("Jet", fin, tuple(-v for v in out))
    m.box("Dark", (x, y, z), (0.010, 0.30 * s, 0.022))


def build(plan):
    m = Model(MATERIALS)
    boot, sill, under, deck, roof, mast = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])

    # --- lofted hull: red boot topping, flared sides, transom
    top = [(x - 50, y) for x, y in plan["HULL_TOP"][0]["points"]]
    water = [(x - 50, y) for x, y in plan["HULL_WATER"][0]["points"]]
    stations = [4, 9, 16, 28, 40, 54, 66, 76, 84, 90, 94]
    rows = {k: [] for k in ("water", "boot", "top")}
    for y in stations:
        t = (y - stations[0]) / (stations[-1] - stations[0])
        w, h = polyline_at(water, y) / 100, polyline_at(top, y) / 100
        rake = 0.035 * max(0.0, t - 0.75) / 0.25  # the stem leans forward
        z = (50 - y) / 100
        f = boot / under
        rows["water"].append((w, 0, z))
        rows["boot"].append((w + (h - w) * f, boot, z - rake * f))
        rows["top"].append((h, under, z - rake))
    for side in (-1, 1):
        flip = lambda p: (p[0] * side, p[1], p[2])
        for mat, low, high in (("Boot", "water", "boot"), ("Hull", "boot", "top")):
            a, b = [flip(p) for p in rows[low]], [flip(p) for p in rows[high]]
            normals = []
            for i in range(len(a)):
                p, q = a[max(i - 1, 0)], a[min(i + 1, len(a) - 1)]
                dx, dz = q[0] - p[0], q[2] - p[2]
                n = (-dz * side, 0, dx * side)
                normals.append((abs(n[0]) * side, -0.25, n[2] if n[0] * side > 0 else -n[2]))
            m.grid(mat, [a, b], [normals, normals])
    for mat, low, high in (("Boot", "water", "boot"), ("Hull", "boot", "top")):
        for i, n in ((0, (0, 0, 1)), (-1, (0, 0, -1))):
            a, b = rows[low][i], rows[high][i]
            m.face(mat, [(-a[0], *a[1:]), a, b, (-b[0], *b[1:])], n)

    # --- flight deck
    outline = [site(p) for p in plan["DECK"][0]["points"]]
    m.face("Deck", [(x, deck, z) for x, z in outline], (0, 1, 0))
    m.face("Hull", [(x, under, z) for x, z in outline], (0, -1, 0))
    for (ax, az), (bx, bz) in zip(outline, outline[1:] + outline[:1]):
        m.face("Hull", [(ax, under, az), (bx, under, bz), (bx, deck, bz), (ax, deck, az)], (az - bz, 0, bx - ax))

    # --- painted markings
    paint = deck + 0.0015
    def stripe(mat, p, q, width, start=0.0, stop=1.0, y=paint):
        (ax, az), (bx, bz) = site(p), site(q)
        dx, dz = bx - ax, bz - az
        k = width / 2 / math.hypot(dx, dz)
        a, b = (ax + dx * start, az + dz * start), (ax + dx * stop, az + dz * stop)
        m.face(mat, [(a[0] - dz * k, y, a[1] + dx * k), (a[0] + dz * k, y, a[1] - dx * k),
                     (b[0] + dz * k, y, b[1] - dx * k), (b[0] - dz * k, y, b[1] + dx * k)], (0, 1, 0))
    p, q = plan["STRIP"][0]["points"]
    for offset in (-5.2, 5.2):
        stripe("White", (p[0] + offset, p[1] + offset * 0.24), (q[0] + offset, q[1] + offset * 0.24), 0.006)
    for k in range(8):
        stripe("Yellow", p, q, 0.006, k / 8 + 0.02, k / 8 + 0.08)
    for k in range(4):  # arresting wires
        y = p[1] + 9 + k * 3.4
        x = p[0] + (q[0] - p[0]) * (y - p[1]) / (q[1] - p[1])
        stripe("Dark", (x - 5.6, y - 1.4), (x + 5.6, y + 1.4), 0.0025, y=paint + 0.0008)
    for item in plan["CATAPULT"]:
        stripe("White", *item["points"], 0.004)
    for item in plan["ELEVATOR"]:
        x, z, sx, sz = rect(item)
        for a, b in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            cx, cz = x + a * sx / 2, z + b * sz / 2
            w, d = (0.004, sz) if a else (sx, 0.004)
            m.face("Yellow", [(cx + i * w / 2, paint, cz + j * d / 2) for i, j in ((-1, -1), (1, -1), (1, 1), (-1, 1))], (0, 1, 0))

    # --- hangar openings and sponsons along the hull
    for side in (-1, 1):
        for y in (30, 61):
            w = (polyline_at(top, y) + polyline_at(water, y)) / 200
            m.box("Dark", (side * (w + 0.004), sill - 0.012, (50 - y) / 100), (0.018, 0.034, 0.085))
    for x, y in ((-0.079, 86), (0.103, 86), (-0.126, 12), (0.138, 12)):
        z = (50 - y) / 100
        m.box("Island", (x * 0.86, under - 0.012, z), (0.026 + abs(x) * 0.28, 0.018, 0.044), bottom=True)
        m.hard_lathe("White", (x, 0, z), [(under + 0.002, 0.007), (under + 0.020, 0.005)], 8, cap_end=True)

    # --- island
    x, z, sx, sz = rect(plan["ISLAND"][0])
    mid = deck + (roof - deck) * 0.62
    m.box("Island", (x, deck, z), (sx, mid - deck, sz), bevel=0.004)
    m.box("Island", (x, mid, z - sz * 0.10), (sx * 1.10, roof - mid, sz * 0.62), bevel=0.004, bottom=True)
    m.box("Glass", (x, mid + 0.010, z - sz * 0.10), (sx * 1.10 + 0.003, 0.012, sz * 0.62 + 0.003))
    m.box("Glass", (x, deck + 0.030, z - sz * 0.12), (sx + 0.003, 0.009, sz * 0.7))
    m.box("Dark", (x, mid, z + sz * 0.33), (sx * 0.62, 0.034, sz * 0.22), bevel=0.004)
    m.hard_lathe("Island", (x, 0, z - 0.02), [(roof, 0.009), (mast, 0.004)], 8, cap_end=True)
    for h, w in ((roof + 0.030, 0.046), (roof + 0.052, 0.030)):
        m.box("Island", (x, h, z - 0.02), (w, 0.004, 0.006), bottom=True)
    m.lathe("White", (x, roof + 0.012, z + sz * 0.12), (0, 1, 0),
            [(0.014 * math.sin(a), max(0.014 * math.cos(a), 1e-3)) for a in (-0.9, -0.3, 0.3, 0.9, 1.5)], 10)

    # --- parked jets
    for k, item in enumerate(plan["JET"]):
        jx, jz = site(item["center"])
        jet(m, jx, deck, jz, -0.5 if k < 5 else -0.15)
    return m


if __name__ == "__main__":
    run_pipeline("carrier", "GEONEXUS - PORTAEREI", PLAN, build, MATERIALS, BUDGET)
