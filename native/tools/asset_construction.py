#!/usr/bin/env python3
"""Building site shown while a plant is under construction (slot `construction`).

Run the phases in order from `native/`:
python tools/asset_construction.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, rect, run_pipeline, site
from surface_kit import dressed, overgrow

BUDGET = 3000
MATERIALS = dressed({
    "Dirt": {"color": "#8A6A48", "roughness": 0.96, "metallic": 0.0, "variation": ("#6B5036", 0.6, 7)},
    "Concrete": {"color": "#BDBAB1", "roughness": 0.88, "metallic": 0.0, "variation": ("#98958C", 0.5, 6)},
    "Steel": {"color": "#8A4B32", "roughness": 0.65, "metallic": 0.40},
    "Yellow": {"color": "#F0B323", "roughness": 0.45, "metallic": 0.15},
    "Orange": {"color": "#E2641F", "roughness": 0.60, "metallic": 0.0},
    "White": {"color": "#ECECE6", "roughness": 0.60, "metallic": 0.05},
    "Blue": {"color": "#2C6AA3", "roughness": 0.55, "metallic": 0.15},
    "Dark": {"color": "#2B3035", "roughness": 0.80, "metallic": 0.20},
}, Dirt=("earth", 2.0, True))

RECT = "rectang"
PLAN = {
    "SITE": ("white", [("pline", {"vertices": [
        [8, 1], [92, 1], [96.5, 3.5], [99, 8], [99, 92], [96.5, 96.5], [92, 99],
        [8, 99], [3.5, 96.5], [1, 92], [1, 8], [3.5, 3.5]], "closed": True})]),
    "RAFT": ("cyan", [(RECT, {"p1": [22, 30], "p2": [78, 74]})]),
    # Column grid of the frame; the right bay is one storey behind.
    "COLUMN": ("magenta", [("circle", {"center": [x, y], "radius": 1.4}) for x in (27, 42, 57, 72) for y in (36, 52, 68)]),
    "CRANE": ("yellow", [("circle", {"center": [14, 80], "radius": 4})]),
    "JIB": ("yellow", [("line", {"points": [[4, 91], [72, 38]]})]),
    "CABIN": ("blue", [(RECT, {"p1": [74, 8], "p2": [93, 15]}), (RECT, {"p1": [74, 17], "p2": [93, 24]})]),
    "SPOIL": ("30", [("circle", {"center": [88, 84], "radius": 9})]),
    "STACK": ("red", [(RECT, {"p1": [8, 8], "p2": [28, 14]}), (RECT, {"p1": [8, 17], "p2": [28, 23]})]),
    "EXCAVATOR": ("green", [("circle", {"center": [52, 15], "radius": 5})]),
    # Heights: pad, raft, first slab, second slab, jib, crane apex.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (3, 6, 21, 36, 74, 86)]),
}


def build(plan):
    m = Model(MATERIALS)
    pad, raft, slab1, slab2, jib_y, apex = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    m.slab("Dirt", [site(p) for p in plan["SITE"][0]["points"]], 0, pad)

    # --- raft and concrete frame with starter bars
    x, z, sx, sz = rect(plan["RAFT"][0])
    m.box("Concrete", (x, pad, z), (sx, raft - pad, sz))
    columns = [site(i["center"]) for i in plan["COLUMN"]]
    xs = sorted({round(c[0], 4) for c in columns})
    for cx, cz in columns:
        top = slab1 if cx > xs[2] else slab2
        m.box("Concrete", (cx, raft, cz), (0.028, top - raft, 0.028))
        for dx in (-0.007, 0.007):
            m.box("Steel", (cx + dx, top, cz), (0.004, 0.045, 0.004))
    left, right = xs[0] - 0.03, xs[-1] + 0.03
    m.box("Concrete", ((left + right) / 2, slab1 - 0.02, z), (right - left, 0.02, sz * 0.86), bottom=True)
    m.box("Concrete", ((left + xs[2] + 0.03) / 2, slab2 - 0.02, z), (xs[2] + 0.03 - left, 0.02, sz * 0.86), bottom=True)
    # core wall and formwork on the unfinished bay
    m.box("Concrete", (xs[1] + 0.07, slab2, z - sz * 0.22), (0.10, 0.10, 0.11))
    m.box("Orange", (xs[1] + 0.07, slab2 + 0.06, z - sz * 0.22), (0.112, 0.022, 0.122), bottom=True)
    for k in range(5):  # shuttering of the next slab
        m.box("Yellow", (xs[3] - 0.035, slab1, z + (k - 2) * sz * 0.18), (0.10, 0.055, 0.006))

    # --- scaffold on the front
    front = z + sz * 0.43 + 0.022
    for k in range(7):
        px = lerp(left, xs[2] + 0.03, k / 6)
        m.box("Yellow", (px, raft, front + 0.012), (0.005, slab2 + 0.03 - raft, 0.005))
    for h in (raft + 0.07, slab1 - 0.01, slab1 + 0.07, slab2 - 0.01):
        m.box("Orange", ((left + xs[2] + 0.03) / 2, h, front), (xs[2] + 0.03 - left, 0.005, 0.030), bottom=True)

    # --- tower crane: braced mast, jib over the frame, counterweight
    (cx, cz), r = site(plan["CRANE"][0]["center"]), 0.018
    m.box("Concrete", (cx, pad, cz), (0.09, 0.022, 0.09))
    for a in (-1, 1):
        for b in (-1, 1):
            m.box("Yellow", (cx + a * r, pad + 0.022, cz + b * r), (0.007, jib_y - pad - 0.022, 0.007))
    steps = 9
    for k in range(steps):
        y0, y1 = (lerp(pad + 0.03, jib_y, (k + i) / steps) for i in (0, 1))
        s = 1 if k % 2 else -1
        for b in (-1, 1):
            m.tube("Yellow", (cx - s * r, y0, cz + b * r), (cx + s * r, y1, cz + b * r), 0.0028, 4)
            m.tube("Yellow", (cx + b * r, y0, cz - s * r), (cx + b * r, y1, cz + s * r), 0.0028, 4)
    (ax, az), (bx, bz) = (site(p) for p in plan["JIB"][0]["points"])
    m.box("White", (cx + 0.025, jib_y - 0.045, cz + 0.03), (0.035, 0.042, 0.035), bottom=True)
    m.beam("Yellow", (ax, jib_y, az), (bx, jib_y, bz), 0.026, 0.012)
    m.beam("Yellow", (cx, jib_y + 0.034, cz), (lerp(cx, bx, 0.92), jib_y + 0.030, lerp(cz, bz, 0.92)), 0.007, 0.007)
    for k in range(9):
        t0, t1 = k / 10, (k + 0.5) / 10
        for p, q in ((t0, t1), (t1, t0 + 0.1)):
            low_first = p == t0
            m.tube("Yellow", (lerp(cx, bx, p), jib_y + (0.012 if low_first else 0.034), lerp(cz, bz, p)),
                   (lerp(cx, bx, q), jib_y + (0.034 if low_first else 0.012), lerp(cz, bz, q)), 0.0026, 4)
    m.tube("Yellow", (cx, jib_y, cz), (cx, apex, cz), 0.007, 6)
    for px, pz in ((ax, az), (lerp(cx, bx, 0.62), lerp(cz, bz, 0.62))):
        m.tube("Dark", (cx, apex - 0.004, cz), (px, jib_y + 0.02, pz), 0.0022, 4)
    m.box("Concrete", (ax, jib_y - 0.045, az), (0.045, 0.045, 0.045), bottom=True)
    hx, hz = lerp(cx, bx, 0.72), lerp(cz, bz, 0.72)
    m.tube("Dark", (hx, jib_y, hz), (hx, slab2 + 0.15, hz), 0.002, 4)
    m.box("Steel", (hx, slab2 + 0.13, hz), (0.13, 0.014, 0.014), bottom=True)

    # --- site cabins, rebar and pipe stacks
    for item, colour in zip(plan["CABIN"], ("Blue", "White")):
        x, z, sx, sz = rect(item)
        m.box(colour, (x, pad, z), (sx, 0.07, sz), bevel=0.004)
        for k in (-1, 0, 1):
            m.box("Dark", (x + k * sx * 0.28, pad + 0.022, z + sz / 2), (0.028, 0.030, 0.004))
    x, z, sx, sz = rect(plan["STACK"][0])
    for row, count in ((0, 4), (1, 3), (2, 2)):
        for k in range(count):
            pz = z + (k - (count - 1) / 2) * 0.017
            py = pad + 0.008 + row * 0.0145
            m.lathe("Steel", (x - sx / 2, py, pz), (1, 0, 0), [(0, 0.0080), (sx, 0.0080)], 8, cap_start=True, cap_end=True)
    x, z, sx, sz = rect(plan["STACK"][1])
    for k in range(3):
        m.box("Concrete", (x + (k - 1) * sx * 0.32, pad, z), (sx * 0.27, 0.030 + 0.012 * (k % 2), sz * 0.9), bevel=0.003)

    # --- spoil heap
    (px, pz), r = site(plan["SPOIL"][0]["center"]), plan["SPOIL"][0]["radius"] / 100
    rows = [[(px + math.cos(a) * r * k * (1 + 0.10 * math.sin(3 * a)), pad + h * (1 + 0.12 * math.sin(2 * a + 1)),
              pz + math.sin(a) * r * k * (1 + 0.10 * math.sin(3 * a))) for a in (math.tau * i / 14 for i in range(15))]
            for k, h in ((1, 0), (0.62, 0.045), (0.30, 0.066), (0.04, 0.072))]
    m.grid("Dirt", rows)

    # --- excavator
    ex, ez = site(plan["EXCAVATOR"][0]["center"])
    for s in (-1, 1):
        m.box("Dark", (ex, pad, ez + s * 0.025), (0.085, 0.020, 0.018), bevel=0.005)
    m.box("Yellow", (ex - 0.008, pad + 0.022, ez), (0.070, 0.032, 0.056), bevel=0.006, bottom=True)
    m.box("Dark", (ex + 0.010, pad + 0.054, ez + 0.012), (0.030, 0.028, 0.026), bevel=0.004)
    elbow, wrist = (ex + 0.085, 0.145, ez), (ex + 0.135, 0.070, ez)
    m.beam("Yellow", (ex + 0.018, pad + 0.045, ez - 0.012), (elbow[0], elbow[1], ez - 0.012), 0.012, 0.014)
    m.beam("Yellow", (elbow[0] - 0.004, elbow[1] + 0.008, ez - 0.012), (wrist[0], wrist[1], ez - 0.012), 0.010, 0.011)
    m.box("Dark", (wrist[0] - 0.006, 0.040, ez - 0.012), (0.030, 0.032, 0.034), bevel=0.006, bottom=True)

    # --- safety barriers along the front edge
    for k in range(9):
        fx = -0.40 + k * 0.1
        m.box("Orange" if k % 2 else "White", (fx, pad, 0.468), (0.088, 0.026, 0.008))
    overgrow(m, pad, 40, 0.018)
    return m


if __name__ == "__main__":
    run_pipeline("construction", "GEONEXUS - CANTIERE", PLAN, build, MATERIALS, BUDGET, soil="#57503F")
