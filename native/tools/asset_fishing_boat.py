#!/usr/bin/env python3
"""Small trawler for the local harbour traffic (slot `fishing_boat`), bow to -Z.

Run the phases in order from `native/`:
python tools/asset_fishing_boat.py plan | geometry | texture | import
"""

from asset_kit import Model, lerp, polyline_at, rect, run_pipeline, site
from surface_kit import dressed

BUDGET = 1000  # many boats around every harbour
MATERIALS = dressed({
    "Hull": {"color": "#2D6FB0", "roughness": 0.45, "metallic": 0.15},
    "Red": {"color": "#B93A2B", "roughness": 0.60, "metallic": 0.10},
    "White": {"color": "#EDEEE9", "roughness": 0.50, "metallic": 0.05, "variation": ("#CFD1CB", 0.35, 5)},
    "Deck": {"color": "#A88456", "roughness": 0.85, "metallic": 0.0, "variation": ("#86683F", 0.5, 8)},
    "Steel": {"color": "#8C98A1", "roughness": 0.45, "metallic": 0.55},
    "Ochre": {"color": "#D9992E", "roughness": 0.60, "metallic": 0.10},
    "Net": {"color": "#3C8158", "roughness": 0.90, "metallic": 0.0},
    "Window": {"color": "#2F4354", "roughness": 0.12, "metallic": 0.50},
})

STATIONS = (3, 14, 30, 48, 64, 77, 87, 94, 98.5)
PLAN = {
    # Starboard half breadths, bow up: rail and waterline.
    "RAIL": ("cyan", [("pline", {"vertices": [[64.5, 3], [67, 14], [68, 30], [68, 48], [66.5, 64], [62.5, 77], [57.5, 87], [53, 94], [50, 98.5]]})]),
    "WATERLINE": ("blue", [("pline", {"vertices": [[61, 3], [63.5, 14], [64.5, 30], [64, 48], [61, 64], [56.5, 77], [53, 87], [50.8, 94], [50, 98.5]]})]),
    # Side view: height (x - 120) of the rail along the boat.
    "SHEER": ("cyan", [("pline", {"vertices": [[137, 3], [135.5, 14], [135, 30], [136, 48], [139, 64], [143, 77], [147, 87], [150, 94], [152, 98.5]]})]),
    "WHEELHOUSE": ("yellow", [("rectang", {"p1": [39, 50], "p2": [61, 70]})]),
    "MAST": ("red", [("circle", {"center": [50, 46], "radius": 1.3})]),
    "GANTRY": ("magenta", [("line", {"points": [[37, 9], [63, 9]]})]),
    "NET_DRUM": ("green", [("rectang", {"p1": [41, 15], "p2": [59, 24]})]),
    "CRATE": ("30", [("rectang", {"p1": p, "p2": [p[0] + 7, p[1] + 5]}) for p in ((37, 30), (45, 30), (37, 36.5), (56, 33))]),
    # Heights: boot top, deck, wheelhouse roof, gantry, mast head.
    "LEVELS": ("white", [("line", {"points": [[105, h], [115, h]]}) for h in (5.5, 10, 36, 37, 66)]),
}


def build(plan):
    m = Model(MATERIALS)
    boot, deck, roof, gantry, head = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    half = lambda layer, y, origin=50: (polyline_at(plan[layer][0]["points"], y) - origin) / 100
    z_of = lambda y: (50 - y) / 100

    # --- hull: red boot top, blue topsides, white rail, plank deck
    low, mid, rail, inner, floor = [], [], [], [], []
    for y in STATIONS:
        w, r, top = half("WATERLINE", y), half("RAIL", y), half("SHEER", y, 120)
        # the stem rakes forward above the water
        rake = 0.05 * max(0.0, (y - 80) / 18.5)
        low.append((w, 0.0, z_of(y) + rake))
        mid.append((lerp(w, r, 0.42), boot, z_of(y) + rake * 0.75))
        rail.append((r, top, z_of(y)))
        inner.append((max(r - 0.020, 0.0), top, z_of(y) + (0.012 if y > 95 else 0.0)))
        # the bulwark follows the flare: at deck level the hull is narrower
        t = (deck - boot) / (top - boot)
        floor.append((max(lerp(mid[-1][0], r, t) - 0.014, 0.0), deck, lerp(mid[-1][2], z_of(y), t) + (0.020 if y > 95 else 0.0)))
    flip = lambda p, s: (p[0] * s, p[1], p[2])
    for s in (-1, 1):
        for material, a, b in (("Red", low, mid), ("Hull", mid, rail)):
            rows = [[flip(p, s) for p in line] for line in (a, b)]
            normals = []
            for k in range(len(STATIONS)):
                i, j = max(k - 1, 0), min(k + 1, len(STATIONS) - 1)
                slope = (b[j][0] - b[i][0]) / (b[i][2] - b[j][2])
                normals.append((s, (a[k][0] - b[k][0]) / (b[k][1] - a[k][1]), -max(-slope, -1.5)))
            m.grid(material, rows, [normals, normals])
        m.grid("White", [[flip(p, s) for p in line] for line in (rail, inner)])
        # inside of the bulwark
        m.grid("White", [[flip(p, s) for p in line] for line in (floor, inner)], [[(-s, 0, 0.3)] * len(STATIONS)] * 2)
    m.grid("Deck", [[flip(p, s) for p in floor] for s in (-1, 1)])
    # transom, both faces
    for material, a, b in (("Red", low[0], mid[0]), ("Hull", mid[0], rail[0])):
        m.face(material, [flip(a, -1), a, b, flip(b, -1)], (0, 0, 1))
    (r, top, z), f = rail[0], floor[0]
    m.face("White", [(-r, top + 0.001, z), (r, top + 0.001, z), (r - 0.02, top + 0.001, z - 0.02), (0.02 - r, top + 0.001, z - 0.02)], (0, 1, 0))
    m.face("White", [(-f[0], deck, z - 0.02), (f[0], deck, z - 0.02), (r - 0.02, top + 0.001, z - 0.02), (0.02 - r, top + 0.001, z - 0.02)], (0, 0, -1))

    # --- wheelhouse: raked window band, coloured roof, funnel
    x, z, sx, sz = rect(plan["WHEELHOUSE"][0])
    sill = lerp(deck, roof, 0.52)
    m.box("White", (x, deck, z), (sx, roof - deck, sz))
    for s in (-1, 1):
        for k in (-1, 1):
            m.box("Window", (x + s * sx / 2, sill, z + k * sz * 0.23), (0.004, 0.075, sz * 0.36))
    for k in (-1, 0, 1):
        m.box("Window", (x + k * sx * 0.31, sill, z - sz / 2), (sx * 0.26, 0.075, 0.004))
    m.box("Window", (x - sx * 0.22, deck, z + sz / 2), (0.050, 0.150, 0.008))
    m.box("Hull", (x, deck + 0.050, z), (sx + 0.004, 0.018, sz + 0.004))
    m.box("Red", (x, roof, z), (sx + 0.030, 0.020, sz + 0.036), bevel=0.008, bottom=True)
    m.box("Steel", (x + sx * 0.20, roof + 0.020, z + 0.02), (0.050, 0.030, 0.050), bevel=0.006)
    m.box("White", (x - sx * 0.20, roof + 0.045, z - 0.03), (0.085, 0.014, 0.018), bottom=True)
    m.tube("Steel", (x - sx * 0.20, roof + 0.018, z - 0.03), (x - sx * 0.20, roof + 0.047, z - 0.03), 0.006, 5)

    # --- mast, boom and stays
    (x, z), r = site(plan["MAST"][0]["center"]), plan["MAST"][0]["radius"] / 100
    m.hard_lathe("Ochre", (x, 0, z), [(deck, r), (head, r * 0.6)], 7, cap_end=True)
    (gx, gz), (hx, _) = (site(p) for p in plan["GANTRY"][0]["points"])
    m.tube("Ochre", (x, deck + 0.13, z), (x, head - 0.14, gz - 0.06), 0.0085, 5)
    m.tube("Steel", (x, head - 0.02, z), (x, head - 0.14, gz - 0.06), 0.0040, 4)
    m.tube("Steel", (x, head - 0.02, z), (0, rail[-2][1], rail[-2][2] + 0.02), 0.0040, 4)

    # --- stern gantry and net drum
    for px in (gx, hx):
        m.box("Ochre", (px, deck, gz), (0.020, gantry - deck, 0.024))
    m.box("Ochre", ((gx + hx) / 2, gantry - 0.004, gz), (hx - gx + 0.020, 0.022, 0.026), bottom=True)
    for k in (-1, 1):
        m.box("Steel", (k * 0.075, gantry - 0.040, gz), (0.022, 0.038, 0.014), bottom=True)
    x, z, sx, sz = rect(plan["NET_DRUM"][0])
    axis = deck + sz / 2 + 0.012
    m.lathe("Net", (x - sx / 2, axis, z), (1, 0, 0), [(0, sz * 0.40), (sx / 2, sz * 0.46), (sx, sz * 0.40)], 10)
    for s in (-1, 1):
        m.lathe("Steel", (x + s * sx / 2, axis, z), (s, 0, 0), [(-0.006, sz * 0.52), (0.006, sz * 0.52)], 10, cap_start=True, cap_end=True)

    # --- crates and fenders
    for k, item in enumerate(plan["CRATE"]):
        x, z, sx, sz = rect(item)
        m.box(("Ochre", "White", "White", "Red")[k], (x, deck, z), (sx, (0.050, 0.035, 0.050, 0.040)[k], sz), bevel=0.005)
    for s in (-1, 1):
        for y in (22, 42):
            top = half("SHEER", y, 120)
            m.lathe("Ochre", (s * (half("RAIL", y) + 0.008), top - 0.075, z_of(y)), (0, 1, 0), [(0, 0.005), (0.012, 0.015), (0.048, 0.015), (0.060, 0.001)], 6)
    return m


if __name__ == "__main__":
    run_pipeline("fishing_boat", "GEONEXUS - PESCHERECCIO", PLAN, build, MATERIALS, BUDGET)
