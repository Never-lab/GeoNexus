#!/usr/bin/env python3
"""Infantry soldier (slot `soldier`), rifle to -Z, 0.98 tall.

Faceted miniature read from above at a few pixels: chunky limbs, big helmet.
The whole helmet and the shoulder patches are `IdPanel` (friend/foe colour).
`asset_soldier_enemy.py` reuses `body`.

Run the phases in order from `native/`:
python tools/asset_soldier.py plan | geometry | texture | import
"""

from asset_kit import Model, rect, run_pipeline
from vehicle_kit import block, flat, z_of

BUDGET = 700
MATERIALS = {
    "Uniform": {"color": "#7C7F62", "roughness": 0.88, "metallic": 0.0, "variation": ("#5F6449", 0.60, 5)},
    "Vest": {"color": "#5C604B", "roughness": 0.80, "metallic": 0.05},
    "Dark": {"color": "#2B2F31", "roughness": 0.65, "metallic": 0.20},
    "Skin": {"color": "#B98E6E", "roughness": 0.75, "metallic": 0.0},
    "IdPanel": {"color": "#5D8FC2", "roughness": 0.45, "metallic": 0.20},
}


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
    "LEG_SIDE": ("blue", [("pline", {"vertices": [[160, 51], [138, 60], [118, 56]]}), ("pline", {"vertices": [[160, 49], [137, 50], [118, 38]]})]),
    "ARM_FRONT": ("magenta", [("pline", {"vertices": [[35.5, 184], [38, 170], [53.2, 178]]}), ("pline", {"vertices": [[64.5, 184], [70, 170], [61.4, 175]]})]),
    "ARM_SIDE": ("magenta", [("pline", {"vertices": [[184, 53], [170, 62], [178, 75]]}), ("pline", {"vertices": [[184, 51], [170, 51], [175, 61]]})]),
    # Torso half contour from the front, back and chest contours from the side.
    "TORSO_FRONT": ("yellow", [("pline", {"vertices": [[61.5, 154], [61, 162], [65.5, 180], [64, 187], [55, 191]]})]),
    "TORSO_SIDE": ("yellow", [("pline", {"vertices": [[154, 42], [162, 42], [180, 41.5], [187, 44], [191, 48.5]]}),
                              ("pline", {"vertices": [[154, 58], [162, 59], [180, 63], [187, 59.5], [191, 56.5]]})]),
    # Head and helmet: rings (radius from the axis at y 53, height).
    "HEAD": ("white", [("pline", {"vertices": [[54, 189], [56.6, 193], [57.2, 199]]})]),
    "HELMET": ("green", [("pline", {"vertices": [[59.4, 197], [60, 200], [57.8, 205], [53.4, 208]]})]),
    "GUN_SIDE": ("red", gun((69, 76, 57, 72), (59.5, 69.5, 65.5, 69.5), (68, 74.5, 46, 57), (70, 75, 72, 83), (76, 79.5, 61, 68), (71.6, 73.4, 83, 95))),
}


def loft(m, mat, rings):
    """Chamfered box through rings (height, half width, y back, y front)."""
    loops = []
    for h, w, back, front in rings:
        z0, z1 = z_of(back), z_of(front)
        cx, cz = w * 0.32, (z0 - z1) * 0.28
        half = [(w - cx, z1), (w, z1 + cz), (w, z0 - cz), (w - cx, z0)]
        loops.append([(x, h, z) for x, z in half] + [(-x, h, z) for x, z in reversed(half)])
    for a, b in zip(loops, loops[1:]):
        core = [sum(p[k] for p in a + b) / 16 for k in range(3)]
        for i in range(8):
            j = (i + 1) % 8
            flat(m, mat, [a[i], a[j], b[j], b[i]], core)
    m.face(mat, loops[-1], (0, 1, 0))


def limb(m, mat, a, b, ra, rb, rounded=True):
    length = sum((q - p) ** 2 for p, q in zip(a, b)) ** 0.5
    m.lathe(mat, a, [q - p for p, q in zip(a, b)], [(-ra * 0.35, ra * 0.7)] * rounded + [(length * 0.12 * rounded, ra), (length, rb)], 6, cap_start=rounded)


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
        block(m, "Dark", (x, 0, z), (sx, sz), 0.075, (sx * 0.86, sz * 0.62), sz * 0.16)
        limb(m, "Uniform", hip, knee, 0.074, 0.054, rounded=False)
        limb(m, "Uniform", knee, ankle, 0.056, 0.047)
        m.box("Dark", (knee[0], knee[1] - 0.034, knee[2] - 0.036), (0.066, 0.070, 0.050), bevel=0.012)

    widths = plan["TORSO_FRONT"][0]["points"]
    back, chest = (item["points"] for item in plan["TORSO_SIDE"])
    rings = [((h - 110) / 100, (x - 50) / 100, b[1], c[1]) for (x, h), b, c in zip(widths, back, chest)]
    loft(m, "Uniform", rings[:2])
    loft(m, "Vest", rings[1:4])
    loft(m, "Uniform", rings[3:])
    for shoulder, elbow, hand in joints(plan, "ARM"):
        limb(m, "Uniform", shoulder, elbow, 0.058, 0.046)
        limb(m, "Uniform", elbow, hand, 0.047, 0.034)
        reach = [lo + (hi - lo) * 1.16 for lo, hi in zip(elbow, hand)]
        m.beam("Dark", hand, reach, 0.050, 0.044)


def head(m, plan, face, helmet_sides=8):
    z = z_of(53)
    ring = lambda item: [((h - 110) / 100, (x - 50) / 100) for x, h in item["points"]]
    m.lathe(face, (0, 0, z), (0, 1, 0), ring(plan["HEAD"][0]), 8)
    m.lathe("IdPanel", (0, 0, z), (0, 1, 0), ring(plan["HELMET"][0]), helmet_sides, cap_start=True, cap_end=True)
    return z


def weapon(m, plan, widths):
    x = site_x(plan)
    for item, width in zip(plan["GUN_SIDE"], widths):
        h, y, sh, sy = item_box(item)
        m.box("Dark", (x, h - sh / 2, z_of(y)), (width, sh, sy), bottom=True)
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
    # goggles across the eyes, mount on the brow
    m.box("Dark", (0, 0.838, z - 0.066), (0.116, 0.034, 0.030), bottom=True)
    m.box("Dark", (0, 0.895, z - 0.088), (0.034, 0.036, 0.026))
    # pouches, backpack with bed roll, shoulder patches
    for x in (-0.062, 0.0, 0.062):
        m.box("Vest", (x, 0.520, z_of(60)), (0.052, 0.080, 0.036), bevel=0.008)
    x, zp, sx, sz = rect(plan["PACK"][0])
    m.box("Vest", (x, 0.520, zp), (sx, 0.235, sz), bevel=0.022, bottom=True)
    m.lathe("Uniform", (-0.10, 0.775, zp), (1, 0, 0), [(0, 0.034), (0.20, 0.034)], 6, cap_start=True, cap_end=True)
    for shoulder, elbow, _ in joints(plan, "ARM"):
        side = 1 if shoulder[0] > 0 else -1
        m.box("IdPanel", (shoulder[0] + side * 0.050, shoulder[1] - 0.075, shoulder[2] - 0.022), (0.030, 0.062, 0.062))
    weapon(m, plan, (0.034, 0.024, 0.026, 0.036, 0.022, 0.016))
    return m


if __name__ == "__main__":
    run_pipeline("soldier", "GEONEXUS - SOLDATO", PLAN, build, MATERIALS, BUDGET)
