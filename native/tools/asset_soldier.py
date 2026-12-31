#!/usr/bin/env python3
"""Infantry soldier (slot `soldier`), rifle to -Z, 0.98 tall.

Rounded, tapered miniature read from above at a few pixels: big helmet, slim ends.
The whole helmet and the shoulder patches are `IdPanel` (friend/foe colour).
`asset_soldier_enemy.py` reuses `body`.

Run the phases in order from `native/`:
python tools/asset_soldier.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, rect, run_pipeline
from vehicle_kit import z_of
from war_paint import war_painted

BUDGET = 1000
MATERIALS = war_painted({
    "Uniform": {"color": "#7C7F62", "roughness": 0.88, "metallic": 0.0, "variation": ("#5F6449", 0.60, 5)},
    "Vest": {"color": "#5C604B", "roughness": 0.80, "metallic": 0.05},
    "Dark": {"color": "#2B2F31", "roughness": 0.65, "metallic": 0.20},
    "Skin": {"color": "#B98E6E", "roughness": 0.75, "metallic": 0.0},
    "IdPanel": {"color": "#5D8FC2", "roughness": 0.45, "metallic": 0.20},
})


def gun(*parts):
    """Side view of the weapon: (height0, height1, y0, y1) boxes, then the barrel."""
    return [("rectang", {"p1": [110 + h0, y0], "p2": [110 + h1, y1]}) for h0, h1, y0, y1 in parts]


PLAN = {
    # Plan view: boots, backpack, line of fire.
    "BOOT": ("green", [("rectang", {"p1": [35.5, 50], "p2": [44.5, 69]}), ("rectang", {"p1": [57, 32], "p2": [66, 51]})]),
    "PACK": ("cyan", [("rectang", {"p1": [40.5, 33.5], "p2": [59.5, 43]})]),
    "FIRE": ("red", [("line", {"points": [[57.5, 46], [57.5, 95]]})]),
    # Front view (x, height + 110) and side view (height + 110, y) share the joint heights.
    "LEG_FRONT": ("blue", [("pline", {"vertices": [[44, 160], [41, 138], [40, 118]]}), ("pline", {"vertices": [[56, 160], [59, 137], [61.5, 118]]})]),
    "LEG_SIDE": ("blue", [("pline", {"vertices": [[160, 51], [138, 60], [118, 56]]}), ("pline", {"vertices": [[160, 50.5], [137, 50], [118, 38]]})]),
    "ARM_FRONT": ("magenta", [("pline", {"vertices": [[35.5, 184], [38, 170], [53.2, 178]]}), ("pline", {"vertices": [[64.5, 184], [70, 170], [61.4, 175]]})]),
    "ARM_SIDE": ("magenta", [("pline", {"vertices": [[184, 53], [170, 62], [178, 75]]}), ("pline", {"vertices": [[184, 51], [170, 51], [175, 61]]})]),
    # Torso half contour from the front, back and chest contours from the side.
    "TORSO_FRONT": ("yellow", [("pline", {"vertices": [[58, 151], [62.8, 156], [60, 163], [65, 178], [64, 186], [59, 190.5], [54.5, 192]]})]),
    "TORSO_SIDE": ("yellow", [("pline", {"vertices": [[151, 44.5], [156, 41.5], [163, 42.5], [178, 41], [186, 43], [190.5, 47], [192, 49.5]]}),
                              ("pline", {"vertices": [[151, 55.5], [156, 58.5], [163, 58.5], [178, 63.5], [186, 61.5], [190.5, 58], [192, 56]]})]),
    # Head and helmet: rings (radius from the axis at y 53, height).
    "HEAD": ("white", [("pline", {"vertices": [[54, 189], [56.6, 193], [57.2, 199]]})]),
    "HELMET": ("green", [("pline", {"vertices": [[59.2, 196.6], [60, 200], [57.4, 205], [52.4, 208]]})]),
    "GUN_SIDE": ("red", gun((69, 76, 57, 72), (59.5, 69.5, 65.5, 69.5), (68, 74.5, 46, 57), (70, 75, 72, 83), (76, 79.5, 61, 68), (71.6, 73.4, 83, 95))),
}


def loft(m, mat, rings, sides=10, square=0.8, cap=False, x=0.0):
    """Smooth body through rings (height, half width, y back, y front); `square` < 1 fills the corners."""
    rows, normals = [], []
    bend = lambda v: math.copysign(abs(v) ** square, v)
    for k, (h, w, back, front) in enumerate(rings):
        (h0, w0, b0, f0), (h1, w1, b1, f1) = rings[max(k - 1, 0)], rings[min(k + 1, len(rings) - 1)]
        depth, z = (front - back) / 200, z_of((front + back) / 2)
        slope = (w0 - w1 + (f0 - b0 - f1 + b1) / 200) / 2 / (h1 - h0)
        turn = [math.tau * i / sides for i in range(sides + 1)]
        rows.append([(x + w * bend(math.cos(t)), h, z + depth * bend(math.sin(t))) for t in turn])
        normals.append([(math.cos(t), slope, math.sin(t)) for t in turn])
    m.grid(mat, rows, normals)
    if cap:
        m.face(mat, rows[-1][:-1], (0, 1, 0))


def blob(m, mat, center, radii, sides=6, lats=(-90, -30, 30, 90)):
    """Ellipsoid, or a slice of it between the given latitudes."""
    rows, normals = [], []
    for lat in map(math.radians, lats):
        unit = [(math.cos(lat) * math.cos(t), math.sin(lat), math.cos(lat) * math.sin(t))
                for t in (math.tau * i / sides for i in range(sides + 1))]
        rows.append([tuple(c + r * u for c, r, u in zip(center, radii, p)) for p in unit])
        normals.append([tuple(u / r for r, u in zip(radii, p)) for p in unit])
    m.grid(mat, rows, normals)


def limb(m, mat, a, b, ra, rb, cap=False):
    length = sum((q - p) ** 2 for p, q in zip(a, b)) ** 0.5
    m.lathe(mat, a, [q - p for p, q in zip(a, b)],
            [(-ra * 0.55, ra * 0.6), (length * 0.14, ra), (length, rb)], 7, cap_start=cap)


def joints(plan, name):
    """Joint positions of both limbs, from the matching front and side views."""
    out = []
    for front, side in zip(plan[f"{name}_FRONT"], plan[f"{name}_SIDE"]):
        pairs = list(zip(front["points"], side["points"]))
        assert all(abs(f[1] - s[0]) < 1e-6 for f, s in pairs), f"{name}: joint heights differ"
        out.append([((x - 50) / 100, (h - 110) / 100, z_of(y)) for (x, h), (_, y) in pairs])
    return out


def body(m, plan):
    """Boots, legs, torso, arms and neck."""
    for item, leg in zip(plan["BOOT"], joints(plan, "LEG")):
        x, z, sx, sz = rect(item)
        hip, knee, ankle = leg
        y0, y1 = 50 - (z + sz / 2) * 100, 50 - (z - sz / 2) * 100
        loft(m, "Dark", [(h, sx / 2 * w, y0 + b, y0 + (y1 - y0) * f)
                         for h, w, b, f in ((0, 0.92, 0.6, 0.96), (0.026, 1.0, 0, 1.0), (0.058, 0.88, 0.6, 0.74), (0.105, 0.84, 1.6, 0.56))], 8, x=x)
        limb(m, "Uniform", hip, knee, 0.068, 0.050)
        limb(m, "Uniform", knee, ankle, 0.055, 0.036, cap=True)
        blob(m, "Dark", (knee[0], knee[1], knee[2] - 0.022), (0.043, 0.050, 0.042), 7, (-50, 0, 50))
    widths = plan["TORSO_FRONT"][0]["points"]
    back, chest = (item["points"] for item in plan["TORSO_SIDE"])
    rings = [((h - 110) / 100, (x - 50) / 100, b[1], c[1]) for (x, h), b, c in zip(widths, back, chest)]
    loft(m, "Uniform", rings[:3])
    loft(m, "Vest", rings[2:5])
    loft(m, "Uniform", rings[4:])
    for shoulder, elbow, hand in joints(plan, "ARM"):
        limb(m, "Uniform", shoulder, elbow, 0.057, 0.041)
        limb(m, "Uniform", elbow, hand, 0.045, 0.028, cap=True)
        reach = [lo + (hi - lo) * 1.06 for lo, hi in zip(elbow, hand)]
        blob(m, "Dark", reach, (0.031, 0.029, 0.034), 6, (-90, -25, 25, 90))


def head(m, plan, face, helmet_sides=10):
    z = z_of(53)
    ring = lambda item: [((h - 110) / 100, (x - 50) / 100) for x, h in item["points"]]
    m.lathe(face, (0, 0, z), (0, 1, 0), ring(plan["HEAD"][0]), 8)
    m.lathe("IdPanel", (0, 0, z), (0, 1, 0), ring(plan["HELMET"][0]), helmet_sides, cap_start=True, cap_end=True)
    return z


def weapon(m, plan, widths):
    x = site_x(plan)
    for item, width in zip(plan["GUN_SIDE"], widths):
        h, y, sh, sy = item_box(item)
        if width:
            m.box("Dark", (x, h - sh / 2, z_of(y)), (width, sh, sy), bevel=width * 0.22 if width > 0.025 else 0)
        else:  # round handguard and barrel
            m.lathe("Dark", (x, h, z_of(y) + sy / 2), (0, 0, -1), [(0, sh / 2), (sy, sh / 2)], 6, cap_end=True)
    return x


def site_x(plan):
    return (plan["FIRE"][0]["points"][0][0] - 50) / 100


def item_box(item):
    """Side view rectangle -> (height, plan y, height size, y size)."""
    xs, ys = zip(*item["points"])
    return ((min(xs) + max(xs)) / 2 - 110) / 100, (min(ys) + max(ys)) / 2, (max(xs) - min(xs)) / 100, (max(ys) - min(ys)) / 100


def build(plan):
    m = Model(MATERIALS)
    body(m, plan)
    z = head(m, plan, "Skin")
    # goggles wrapped around the eyes, mount on the brow
    band = [math.radians(a) for a in (205, 238, 270, 302, 335)]
    m.grid("Dark", [[(math.cos(t) * 0.078, h, z + math.sin(t) * 0.078) for t in band] for h in (0.834, 0.872)],
           [[(math.cos(t), 0.0, math.sin(t)) for t in band]] * 2)
    blob(m, "Dark", (0, 0.908, z - 0.092), (0.020, 0.020, 0.018), 5, (-30, 30, 90))
    # pouches, backpack with bed roll, painted shoulder caps
    for x in (-0.050, 0.050):
        blob(m, "Vest", (x, 0.560, z_of(59.5)), (0.042, 0.046, 0.030), 7, (-55, 0, 55))
    x, zp, sx, sz = rect(plan["PACK"][0])
    y0, y1 = 50 - (zp + sz / 2) * 100, 50 - (zp - sz / 2) * 100
    loft(m, "Vest", [(0.520, sx * 0.40, y0 + 1.5, y1), (0.560, sx / 2, y0, y1), (0.700, sx / 2, y0, y1), (0.755, sx * 0.40, y0 + 2, y1)], 8, 0.6, cap=True)
    m.lathe("Uniform", (-0.095, 0.775, zp), (1, 0, 0), [(0, 0.022), (0.014, 0.034), (0.176, 0.034), (0.190, 0.022)], 6, cap_start=True, cap_end=True)
    for shoulder, elbow, _ in joints(plan, "ARM"):
        side = 1 if shoulder[0] > 0 else -1
        blob(m, "IdPanel", (shoulder[0] + side * 0.006, shoulder[1] - 0.004, shoulder[2]), (0.066, 0.056, 0.068), 8, (-8, 40, 90))
    weapon(m, plan, (0.034, 0.024, 0.026, 0, 0.022, 0))
    return m


if __name__ == "__main__":
    run_pipeline("soldier", "GEONEXUS - SOLDATO", PLAN, build, MATERIALS, BUDGET)
