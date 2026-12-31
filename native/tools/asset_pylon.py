#!/usr/bin/env python3
"""High-voltage lattice pylon (slot `pylon`); the line runs along local Z.

The engine draws the cables: `python tools/asset_pylon.py hooks` prints the
points they hang from, read from the same drawing as the mesh.

Run the phases in order from `native/`:
python tools/asset_pylon.py plan | geometry | texture | import
"""

import sys

import numpy as np

from asset_kit import AUTHORING, Model, polyline_at, read_dxf, rect, run_pipeline, site
from surface_kit import dressed, overgrow, tuft

BUDGET = 1200  # repeated along every power line
MATERIALS = dressed({
    "Gravel": {"color": "#A79C86", "roughness": 0.95, "metallic": 0.0, "variation": ("#857B68", 0.5, 8)},
    "Concrete": {"color": "#A9A79D", "roughness": 0.88, "metallic": 0.0},
    "Steel": {"color": "#A3AFB7", "roughness": 0.50, "metallic": 0.45},
    "Orange": {"color": "#E0702A", "roughness": 0.50, "metallic": 0.10},
})

AXIS = 150  # x of the tower axis in the elevation
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [34, 28], [66, 28], [72, 34], [72, 66], [66, 72], [34, 72], [28, 66], [28, 34]], "closed": True})]),
    "FOOT": ("white", [("rectang", {"p1": [50 + a * 13.5 - 3.5, 50 + b * 13.5 - 3.5],
                                    "p2": [50 + a * 13.5 + 3.5, 50 + b * 13.5 + 3.5]})
                       for a in (-1, 1) for b in (-1, 1)]),
    # Plan view of the three pairs of arms, tip to tip.
    "ARM_PLAN": ("cyan", [("line", {"points": [[50 - r, 50], [50 + r, 50]]}) for r in (25, 33, 22)]),
    # Elevation: right leg outline (half width, height) from the footing to the peak.
    "LEG": ("cyan", [("pline", {"vertices": [[AXIS + 13.5, 3.2], [AXIS + 5, 50], [AXIS + 3.4, 88], [AXIS, 99.5]]})]),
    # Lattice nodes: one tick per horizontal frame.
    "FRAME": ("30", [("line", {"points": [[120, h], [128, h]]}) for h in (3.2, 29, 50, 57, 72, 87)]),
    # Arms: from the body to the insulator hook.
    "ARM": ("magenta", [("line", {"points": [[AXIS, h], [AXIS + r, h]]}) for r, h in ((25, 57), (33, 72), (22, 87))]),
    # Insulator strings hanging from the arm tips.
    "INSULATOR": ("red", [("line", {"points": [[AXIS + r, h], [AXIS + r, h - 10]]})
                          for r, h in ((25, 57), (33, 72), (22, 87))]),
}


def hooks(plan):
    """Cable attachment points: six conductors, then the earth wire on the peak."""
    out = []
    for item in plan["INSULATOR"]:
        x = (item["points"][0][0] - AXIS) / 100
        y = min(p[1] for p in item["points"]) / 100
        out += [(-x, y, 0.0), (x, y, 0.0)]
    return out + [(0.0, max(p[1] for p in plan["LEG"][0]["points"]) / 100, 0.0)]


def build(plan):
    m = Model(MATERIALS)
    leg = [((x - AXIS) / 100, y / 100) for x, y in plan["LEG"][0]["points"]]
    half = lambda y: polyline_at(leg, y)
    corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
    at = lambda c, y: (c[0] * half(y), y, c[1] * half(y))
    frames = sorted(i["points"][0][1] / 100 for i in plan["FRAME"])

    m.slab("Gravel", [site(p) for p in plan["SITE"][0]["points"]], 0, frames[0] - 0.012)
    for item in plan["FOOT"]:
        x, z, sx, sz = rect(item)
        m.box("Concrete", (x, 0, z), (sx, frames[0] + 0.004, sz), bevel=0.008)
    for c in corners:
        for (_, y0), (_, y1), r in zip(leg, leg[1:], (0.0145, 0.0125, 0.0100)):
            m.tube("Steel", at(c, y0), at(c, y1), r, 4)

    peak = leg[-1][1]
    m.lathe("Steel", (0, 0, 0), (0, 1, 0), [(peak - 0.030, 0.020), (peak, 0.001)], 6)  # closes the four legs

    # --- lattice: crossed braces low down, a zigzag between the arms
    for k, (y0, y1) in enumerate(zip(frames, frames[1:])):
        for i, c in enumerate(corners):
            d = corners[(i + 1) % 4]
            if k < 2:
                m.tube("Steel", at(c, y0), at(d, y1), 0.0072, 3)
                m.tube("Steel", at(d, y0), at(c, y1), 0.0072, 3)
                m.tube("Steel", at(c, y1), at(d, y1), 0.0072, 3)
            else:
                a, b = (c, d) if k % 2 else (d, c)
                m.tube("Steel", at(a, y0), at(b, y1), 0.0068, 3)

    # --- arms: two bottom chords and two rising ties meeting at the hook
    for item, string in zip(plan["ARM"], plan["INSULATOR"]):
        y = item["points"][0][1] / 100
        reach = (max(p[0] for p in item["points"]) - AXIS) / 100
        low = min(p[1] for p in string["points"]) / 100
        for s in (-1, 1):
            tip = (s * reach, y, 0.0)
            for t in (-1, 1):
                m.tube("Steel", at((s, t), y), tip, 0.0088, 3)
                m.tube("Steel", at((s, t), y + 0.075), tip, 0.0072, 3)
            m.lathe("Orange", tip, (0, -1, 0),
                    [(-0.012, 0.001), (0.004, 0.0135), (y - low - 0.015, 0.0135), (y - low, 0.001)], 6)
    overgrow(m, frames[0] - 0.012, 30, 0.048)
    for k, item in enumerate(plan["FOOT"]):  # and out of the cracks of the plinths
        x, z, sx, _ = rect(item)
        tuft(m, x + sx * 0.30 * (-1) ** k, frames[0] + 0.004, z + sx * 0.28, 0.034, np.random.default_rng(k))
    return m


if __name__ == "__main__":
    if sys.argv[1:] == ["hooks"]:
        for point in hooks(read_dxf(AUTHORING / "pylon" / "pylon_site_plan.dxf")):
            print("({:+.3f}, {:.3f}, {:+.3f})".format(*point))
    else:
        run_pipeline("pylon", "GEONEXUS - TRALICCIO ALTA TENSIONE", PLAN, build, MATERIALS, BUDGET)  # no ground decal: its baked shadow would turn with the line
