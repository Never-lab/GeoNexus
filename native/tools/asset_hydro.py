#!/usr/bin/env python3
"""Arch dam with reservoir, spillway and powerhouse (slot `hydro`).

Run the phases in order from `native/`:
python tools/asset_hydro.py plan | geometry | texture | import
"""

import math

from asset_kit import Model, lerp, polyline_at, rect, run_pipeline, site, smoothstep
from surface_kit import dressed

BUDGET = 4000
MATERIALS = dressed({
    "Rock": {"color": "#77736A", "roughness": 0.92, "metallic": 0.0, "variation": ("#4E4C48", 0.6, 5)},
    "Grass": {"color": "#7E9164", "roughness": 0.95, "metallic": 0.0, "variation": ("#A39C6A", 0.55, 4)},
    "Concrete": {"color": "#C9C7BD", "roughness": 0.80, "metallic": 0.02, "variation": ("#99988F", 0.45, 6)},
    "ConcreteDark": {"color": "#4A5459", "roughness": 0.88, "metallic": 0.04},
    "Water": {"color": "#1F6C8C", "roughness": 0.12, "metallic": 0.10, "variation": ("#2F8CA8", 0.5, 4)},
    "Pine": {"color": "#3F5E46", "roughness": 0.95, "metallic": 0.0},
    "Foam": {"color": "#E6F1F3", "roughness": 0.55, "metallic": 0.0, "variation": ("#A9CFDA", 0.6, 9)},
    "Steel": {"color": "#87A6B3", "roughness": 0.34, "metallic": 0.70},
    "Roof": {"color": "#334A57", "roughness": 0.46, "metallic": 0.50},
    "Safety": {"color": "#D17A1F", "roughness": 0.48, "metallic": 0.18},
    "Light": {"color": "#FFDF9A", "roughness": 0.30, "metallic": 0.0, "emissive": "#FFC860"},
})

RECT = "rectang"
PLAN = {
    "SITE": ("white", [(RECT, {"p1": [1, 1], "p2": [99, 99]})]),
    # Hill outline and canyon contours, west to east: edge, rim, bed | bed, rim, edge.
    "EDGE_W": ("white", [("pline", {"vertices": [[12, 1], [5, 5], [1, 15], [1, 85], [5, 95], [13, 99]]})]),
    "RIM_W": ("green", [("pline", {"vertices": [[19, 1], [15, 14], [13, 30], [18.5, 46], [19, 58], [17, 76], [27, 99]]})]),
    "FLOOR_W": ("30", [("pline", {"vertices": [[30, 1], [27, 14], [29, 30], [33, 46], [32, 58], [30, 76], [38, 99]]})]),
    "FLOOR_E": ("30", [("pline", {"vertices": [[76, 1], [83, 12], [81, 28], [68, 46], [68, 58], [71, 76], [63, 99]]})]),
    "RIM_E": ("green", [("pline", {"vertices": [[84, 1], [90, 12], [90, 28], [81.5, 46], [81, 58], [84, 76], [74, 99]]})]),
    "EDGE_E": ("white", [("pline", {"vertices": [[88, 1], [95, 5], [99, 15], [99, 85], [95, 95], [87, 99]]})]),
    "TREES": ("green", [("circle", {"center": c, "radius": r}) for c, r in (
        ([8, 30], 2.6), ([6, 38], 2.2), ([9, 72], 2.6), ([6, 80], 2.3), ([12, 84], 2.5), ([22, 94], 2.2),
        ([40, 95], 2.4), ([47, 94], 2.0), ([72, 95], 2.3), ([91, 84], 2.6), ([95, 77], 2.2), ([92, 66], 2.5),
        ([95, 52], 2.4), ([95, 44], 2.0), ([95, 26], 2.3))]),
    "LAKE_HEAD": ("blue", [("line", {"points": [[25, 89], [75, 89]]})]),
    # Crest upstream face; thickness by height comes from SECTION.
    "DAM": ("cyan", [("arc", {"center": [50, 0], "radius": 60, "start": 53.5, "end": 126.5})]),
    "SPILLWAY": ("blue", [("line", {"points": [[50, 0], [x, 60]]}) for x in (36.5, 43.5, 50.5, 57.5)]),
    "POWERHOUSE": ("yellow", [(RECT, {"p1": [57, 24], "p2": [75, 34]})]),
    "PENSTOCK": ("magenta", [("line", {"points": [[x, 52], [x - 1, 34]]}) for x in (63.5, 69)]),
    "INTAKE": ("magenta", [("circle", {"center": c, "radius": 2.6}) for c in ([32, 62], [66, 63.5])]),
    "SWITCHYARD": ("red", [(RECT, {"p1": [64, 9], "p2": [86, 20]})]),
    # Dam section, drawn at x=120: thickness to the right, height up.
    "SECTION": ("cyan", [("pline", {"vertices": [[120, 4], [134, 4], [130, 15], [126.5, 28], [124.5, 40],
                                                 [124.5, 44], [120, 44]], "closed": True})]),
    # Heights: tailwater, downstream rim, reservoir, rim at the dam.
    "LEVELS": ("blue", [("line", {"points": [[134, 9], [146, 9]]}), ("line", {"points": [[134, 17], [146, 17]]}),
                        ("line", {"points": [[105, 38.5], [120, 38.5]]}),
                        ("line", {"points": [[105, 49], [146, 49]]})]),
}


def build(plan):
    m = Model(MATERIALS)
    names = ("EDGE_W", "RIM_W", "FLOOR_W", "FLOOR_E", "RIM_E", "EDGE_E")
    contours = [plan[k][0]["points"] for k in names]
    contour = lambda z: [(polyline_at(c, 50 - z * 100) - 50) / 100 for c in contours]
    tail, rim_low, upstream, rim_top = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    head = site(plan["LAKE_HEAD"][0]["points"][0])[1]
    bed, foot = tail - 0.035, 0.05

    # --- hill and canyon: grid columns follow the CAD contours, so edges stay clean
    zs = [-0.49, -0.475, -0.455, -0.435, -0.42, -0.405] + [lerp(head, 0.45, r / 20) for r in range(21)] + [0.475, 0.49]

    def rim_at(z):
        back = lerp(foot, rim_top, smoothstep((z + 0.49) / 0.09))
        front = lerp(rim_top, rim_low, smoothstep((z - 0.12) / 0.27))
        return min(back, front) * (1 + 0.035 * math.sin(11 * z + 1)) if z < 0.45 else \
            lerp(rim_low, tail + 0.03, smoothstep((z - 0.42) / 0.07))

    def bed_at(z):
        # the valley bed climbs to close the lake behind the reservoir head
        return max(bed, min(rim_at(z), lerp(bed, upstream + 0.05, smoothstep((head + 0.10 - z) / 0.12))))

    def columns(z):
        ew, rw, fw, fe, re, ee = contour(z)
        jag = lambda k: 0.010 * math.sin(23 * z + 2.4 * k) + 0.006 * math.sin(41 * z + 5 * k)
        top, low = rim_at(z), bed_at(z)
        out = (0, 0.2, 0.4, 0.6, 0.8, 1)
        steps = (0.16, 0.36, 0.58, 0.80, 1.0)
        slope = lambda t: lerp(foot, top, 0.6 * smoothstep(t / 0.8) + 0.4 * math.sin(min(t / 0.8, 1) * math.pi / 2))
        wall = lambda t: lerp(top, low, 0.35 * t + 0.65 * smoothstep(t))
        a = [(lerp(ew, rw, t), slope(t), z) for t in out]
        d = [(lerp(ee, re, t), slope(t), z) for t in out]
        b = [a[-1]] + [(lerp(rw, fw, t) + jag(t * 5), wall(t), z) for t in steps]
        c = [d[-1]] + [(lerp(re, fe, t) - jag(t * 5 + 2), wall(t), z) for t in steps]
        return a, b, c, d

    sections = [columns(z) for z in zs]
    split = next(i for i, z in enumerate(zs) if z > head + 0.02)
    m.grid("Grass", [s[0] for s in sections])
    m.grid("Grass", [s[3] for s in sections])
    for k in (1, 2):
        m.grid("Grass", [s[k] for s in sections[:split + 1]])
        m.grid("Rock", [s[k] for s in sections[split:]])
    m.grid("Grass", [[s[1][-1], s[2][-1]] for s in sections[:split + 1]])
    # conifers on the outer slopes, planted on the surface drawn above
    for item in plan["TREES"]:
        x, z = site(item["center"])
        k = max(i for i, v in enumerate(zs) if v <= z)
        t = (z - zs[k]) / (zs[k + 1] - zs[k])
        line = [tuple(lerp(p, q, t) for p, q in zip(u, v)) for u, v in zip(
            sum(([*sections[k][0], *sections[k][1][1:]], sections[k][2][::-1], sections[k][3][::-1][1:]), []),
            sum(([*sections[k + 1][0], *sections[k + 1][1][1:]], sections[k + 1][2][::-1],
                 sections[k + 1][3][::-1][1:]), []))]
        y = next(lerp(p[1], q[1], (x - p[0]) / max(q[0] - p[0], 1e-6))
                 for p, q in zip(line, line[1:]) if p[0] <= x <= q[0])
        r = item["radius"] / 100
        m.lathe("Pine", (x, y - 0.012, z), (0, 1, 0), [(0.0, r), (r * 1.7, r * 0.62), (r * 3.4, 0.0005)], 7)
    # low plinth all around
    ring = [s[0][0] for s in sections] + sections[-1][0][1:] + sections[-1][1][1:] \
        + sections[-1][2][::-1] + sections[-1][3][::-1][1:] + [s[3][0] for s in sections[::-1]][1:] \
        + sections[0][3][1:] + sections[0][2][1:] + sections[0][1][::-1] + sections[0][0][::-1][1:]
    for p, q in zip(ring, ring[1:]):
        if math.dist(p, q) > 1e-6:
            m.face("Rock", [(p[0], 0, p[2]), (q[0], 0, q[2]), q, p], (-(q[2] - p[2]), 0, q[0] - p[0]))

    # --- dam body
    arc = plan["DAM"][0]
    cx, cz = site(arc["center"])
    radius = arc["radius"] / 100
    half = math.radians((arc["end"] - arc["start"]) / 2)
    section = [((x - 120) / 100, y / 100) for x, y in plan["SECTION"][0]["points"]]
    crest = max(y for _, y in section)
    down = [(t, y) for t, y in section if t > 0]
    at = lambda a, t, y: (cx + (radius - t) * math.sin(a), y, cz - (radius - t) * math.cos(a))
    segs = 32
    angles = [lerp(-half, half, i / segs) for i in range(segs + 1)]
    m.grid("Concrete", [[at(a, t, y) for a in angles] for t, y in down],
           [[(-math.sin(a), 0.25, math.cos(a)) for a in angles] for _ in down])
    m.grid("Concrete", [[at(a, 0, y) for a in angles] for y in (0.0, crest)],
           [[(math.sin(a), 0, -math.cos(a)) for a in angles]] * 2)
    width = down[-1][0]
    up = [[(0, 1, 0)] * len(angles)] * 2
    m.grid("ConcreteDark", [[at(a, t, crest) for a in angles] for t in (0, width)], up)
    for t0, t1 in ((-0.006, 0.004), (width - 0.004, width + 0.006)):
        top = crest + 0.014
        m.grid("Concrete", [[at(a, t, top) for a in angles] for t in (t0, t1)], up)
        for t, s in ((t0, 1), (t1, -1)):
            m.grid("Concrete", [[at(a, t, y) for a in angles] for y in (crest - 0.008, top)],
                   [[(s * math.sin(a), 0, -s * math.cos(a)) for a in angles]] * 2)

    # --- spillway: chutes between piers
    piers = []
    for line in plan["SPILLWAY"]:
        x, z = site(line["points"][1])
        piers.append(math.atan2(x - cx, cz - z))
    piers.sort()
    face_t = lambda y: next(lerp(t0, t1, (y - y0) / (y1 - y0)) for (t0, y0), (t1, y1)
                            in zip(down, down[1:]) if y0 <= y <= y1)
    ys = [crest - 0.02, 0.36, 0.28, 0.20, 0.13, tail - 0.01]
    for a0, a1 in zip(piers, piers[1:]):
        pad = 0.012
        cols = [lerp(a0 + pad, a1 - pad, i / 4) for i in range(5)]
        m.grid("Foam", [[at(a, face_t(y) + 0.008, y) for a in cols] for y in ys],
               [[(-math.sin(a), 0.3, math.cos(a)) for a in cols] for _ in ys])
        mid = [cols[0], cols[-1]]
        m.grid("Safety", [[at(a, width + 0.007, y) for a in mid] for y in (crest - 0.03, crest + 0.004)],
               [[(-math.sin(a), 0, math.cos(a)) for a in mid]] * 2)
    for a in piers:
        w = 0.010
        prof = [(face_t(y) + 0.022, y) for y in ys] + [(width + 0.022, crest + 0.03)]
        prof.sort(key=lambda p: p[1])
        for s in (-1, 1):
            b = a + s * w
            n = (s * math.cos(a), 0, s * math.sin(a))
            for (t0, y0), (t1, y1) in zip(prof, prof[1:]):
                m.face("Concrete", [at(b, 0.0, y0), at(b, t0, y0), at(b, t1, y1), at(b, 0.0, y1)], n)
        for (t0, y0), (t1, y1) in zip(prof, prof[1:]):
            m.face("Concrete", [at(a - w, t0, y0), at(a + w, t0, y0), at(a + w, t1, y1), at(a - w, t1, y1)],
                   (-math.sin(a), 0.3, math.cos(a)))
        top = crest + 0.03
        m.face("Concrete", [at(a - w, 0, top), at(a + w, 0, top), at(a + w, width + .022, top),
                            at(a - w, width + .022, top)], (0, 1, 0))
        m.face("Concrete", [at(a - w, 0, crest), at(a + w, 0, crest), at(a + w, 0, top), at(a - w, 0, top)],
               (math.sin(a), 0, -math.cos(a)))

    # --- water
    inner = [a for a in angles if abs(a) < half * 0.93]
    n_up = lambda rows: [[(0, 1, 0)] * len(rows[0])] * len(rows)
    shore = lambda a, z: lerp(contour(z)[1], contour(z)[4], (a / half + 1) / 2)
    rows = [[at(a, -0.001, upstream) for a in inner]]
    for k in range(1, 6):
        rows.append([(lerp(at(a, 0, 0)[0], shore(a, head), k / 5), upstream,
                      lerp(at(a, 0, 0)[2], head, k / 5)) for a in inner])
    m.grid("Water", rows, n_up(rows))
    river = []
    for z in zs:
        if z < -0.10:
            continue
        fw, fe = contour(z)[2:4]
        river.append([(lerp(fw - 0.06, fe + 0.06, i / 4), tail, z) for i in range(5)])
    m.grid("Water", river, n_up(river))
    fw, fe = river[-1][0][0], river[-1][-1][0]
    m.face("Water", [(fw + .03, 0, .4905), (fe - .03, 0, .4905), (fe - .02, tail, .4905),
                     (fw + .02, tail, .4905)], (0, 0, 1))
    pool = [[at(a, t, tail + 0.004) for a in (piers[0], 0, piers[-1])] for t in (0.10, 0.19)]
    m.grid("Foam", pool, n_up(pool))

    # --- powerhouse on the east bank of the tailrace
    px, pz, sx, sz = rect(plan["POWERHOUSE"][0])
    m.box("ConcreteDark", (px, bed, pz), (sx + 0.03, tail - bed + 0.02, sz + 0.03))
    base = tail + 0.02
    m.box("Concrete", (px, base, pz), (sx, 0.085, sz))
    m.box("Roof", (px, base + 0.085, pz), (sx + 0.012, 0.018, sz + 0.012), bevel=0.008)
    for i in range(4):
        x = px + sx * (i - 1.5) / 4.6
        m.box("Light", (x, base + 0.03, pz + sz / 2 + 0.001), (0.022, 0.032, 0.004))
    for item in plan["PENSTOCK"]:
        (x0, z0), (x1, z1) = (site(p) for p in item["points"])
        a = math.atan2(x0 - cx, cz - z0)
        pts = [at(a, face_t(0.35) - 0.02, 0.345)] + [at(a, face_t(y) + 0.012, y) for y in (0.33, 0.24, 0.16)] + [(x1, base + 0.05, z1)]
        for p, q in zip(pts, pts[1:]):
            m.tube("Steel", p, q, 0.013, 10)
        gate = pts[1]
        m.box("ConcreteDark", (gate[0], gate[1] - 0.008, gate[2]), (0.036, 0.032, 0.036), bevel=0.005)

    # --- intake towers and crest gantry
    for item in plan["INTAKE"]:
        x, z = site(item["center"])
        r = item["radius"] / 100
        m.lathe("Concrete", (x, 0.2, z), (0, 1, 0), [(0, r), (0.25, r)], 16)
        m.lathe("Roof", (x, 0.45, z), (0, 1, 0), [(0, r * 1.2), (0.02, r * 1.2)], 16, cap_end=True)
    for a in (piers[0] - 0.13, piers[-1] + 0.13):
        x, y, z = at(a, width / 2, crest + 0.012)
        m.lathe("Light", (x, y + 0.035, z), (0, 1, 0), [(0, 0.007), (0.014, 0.007)], 6, cap_end=True)
        m.lathe("Steel", (x, y, z), (0, 1, 0), [(0, 0.004), (0.035, 0.004)], 6)

    # --- switchyard beside the powerhouse
    px, pz, sx, sz = rect(plan["SWITCHYARD"][0])
    m.box("ConcreteDark", (px, bed, pz), (sx, base - bed, sz))
    for i in (-1, 0, 1):
        x = px + i * sx * 0.3
        m.box("Steel", (x, base, pz), (0.036, 0.036, 0.045), bevel=0.005)
        m.lathe("Safety", (x, base + 0.036, pz), (0, 1, 0), [(0, 0.006), (0.026, 0.006)], 6, cap_end=True)
    return m


if __name__ == "__main__":
    run_pipeline("hydro", "GEONEXUS - DIGA IDROELETTRICA AD ARCO", PLAN, build, MATERIALS, BUDGET, soil="#5B5D42")
