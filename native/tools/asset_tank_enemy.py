#!/usr/bin/env python3
"""Hostile main battle tank (slot `tank_enemy`), gun to -Z.

Same family as `tank`, meaner: arrow-shaped turret, reactive armour bricks,
fanged skirts, missile pods and a heavy muzzle brake. `IdPanel` draws the roof
chevron and the narrow "eyes" on the turret cheeks.

Run the phases in order from `native/`:
python tools/asset_tank_enemy.py plan | geometry | texture | import
"""

from asset_kit import Model, chaikin, lerp, polyline_at, rect, run_pipeline, site
from vehicle_kit import block, extrude_side, flat, levels, prism, running_gear, z_of
from war_paint import war_painted

BUDGET = 2000
MATERIALS = war_painted({
    "Armor": {"color": "#70756C", "roughness": 0.66, "metallic": 0.25, "variation": ("#51564F", 0.60, 4)},
    "Track": {"color": "#33373A", "roughness": 0.90, "metallic": 0.20},
    "Wheel": {"color": "#555A53", "roughness": 0.70, "metallic": 0.20},
    "Dark": {"color": "#23292E", "roughness": 0.70, "metallic": 0.20},
    "IdPanel": {"color": "#C25D5D", "roughness": 0.45, "metallic": 0.20},
}, enemy=True)

PLAN = {
    # Plan view: hull and track widths, arrow turret, gun axis, roof chevron.
    "HULL": ("white", [("rectang", {"p1": [31, 2], "p2": [69, 76]})]),
    "TRACK": ("blue", [("rectang", {"p1": [62.2, 2], "p2": [68.4, 77]})]),
    "TURRET": ("cyan", [("pline", {"vertices": [[59.5, 13], [65, 20], [67.4, 37], [58.5, 54], [50, 61]]})]),
    "GUN": ("red", [("line", {"points": [[50, 55], [50, 99]]})]),
    "WHEEL": ("green", [("circle", {"center": [70, y], "radius": 4.3}) for y in (14, 23.6, 33.2, 42.8, 52.4, 62)]),
    "CHEVRON": ("yellow", [("pline", {"vertices": [[50, 44.5], [60.6, 26], [60.6, 16.5], [50, 33.5]], "closed": True})]),
    "POD": ("magenta", [("rectang", {"p1": [63.6, 21], "p2": [69.4, 36.5]})]),
    # Side views: height + 110 against the distance from the stern.
    "SIDE_TRACK": ("blue", [("pline", {"vertices": [[110, 9], [110, 67], [114.5, 76.5], [120, 76], [123, 70], [123, 8], [119, 1.5], [115, 2]], "closed": True})]),
    "SIDE_HULL": ("magenta", [("pline", {"vertices": [[113.8, 5], [122, 1.5], [126.6, 4], [126.8, 50], [121.4, 77.5], [119.4, 78.5], [113.8, 68]], "closed": True})]),
    # Heights: turret base, gun axis, turret roof.
    "LEVELS": ("white", [("line", {"points": [[140, h], [150, h]]}) for h in (16.6, 20.6, 25)]),
}


def build(plan):
    m = Model(MATERIALS)
    base, gun, roof = levels(plan)
    _, _, hull_w, _ = rect(plan["HULL"][0])
    tx, _, tw, _ = rect(plan["TRACK"][0])
    side_view = lambda layer: [(x - 110, y) for x, y in plan[layer][0]["points"]]
    running_gear(m, chaikin(side_view("SIDE_TRACK"), 1, closed=True), tx, tw, plan["WHEEL"], ((71, 7.6), (6, 7.4)))

    # --- low hull with a long sharp glacis
    profile = side_view("SIDE_HULL")
    inner = tx - tw / 2
    extrude_side(m, "Armor", profile, -inner, inner)
    nose, knee = profile[4], profile[3]
    top = lambda y: polyline_at([knee, nose], y) / 100
    upper = [nose, (10.4, 76), (11.0, 2.2), profile[1], profile[2], knee]
    for side in (-1, 1):
        extrude_side(m, "Armor", upper, side * inner, side * hull_w / 2)
        for k in range(5):  # fanged skirt plates
            y0, y1 = 6.4 + k * 13.2, 19.0 + k * 13.2
            extrude_side(m, "Armor", [(15.0, y0), (15.0, y1), (9.2, y1), (6.0, y0 + 9.5), (9.2, y0)], side * (hull_w / 2 - 0.002), side * (hull_w / 2 + 0.009))
        # ploughshares in front of the tracks
        for k in (-1, 0, 1):
            x = side * tx + k * 0.021
            tip = (x, 0.020, z_of(82.5))
            corners = [(x - 0.010, 0.102, z_of(76.4)), (x + 0.010, 0.102, z_of(76.4)), (x + 0.010, 0.050, z_of(75.6)), (x - 0.010, 0.050, z_of(75.6))]
            core = (x, 0.075, z_of(77.4))
            for i in range(4):
                flat(m, "Dark", [corners[i], corners[(i + 1) % 4], tip], core)
        # slanted headlight slits
        z = z_of(74.6)
        flat(m, "IdPanel", [(side * 0.098, top(73.4) + 0.0015, z_of(73.4)), (side * 0.158, top(75.4) + 0.0015, z_of(75.4)),
                            (side * 0.158, top(74.0) + 0.0015, z_of(74.0)), (side * 0.098, top(72.0) + 0.0015, z_of(72.0))], (0, 0, z))
    # reactive armour bricks on the glacis
    for r in range(3):
        y0 = 53.5 + r * 6.2
        for k in range(5):
            x = (k - 2) * 0.062
            m.beam("Armor", (x, top(y0) - 0.001, z_of(y0)), (x, top(y0 + 5.2) - 0.001, z_of(y0 + 5.2)), 0.054, 0.013)
    # engine deck louvres, twin exhausts, slat armour
    for side in (-1, 1):
        for k in range(3):
            m.box("Dark", (side * 0.075, base - 0.002, z_of(5 + k * 2.4)), (0.110, 0.005, 0.013))
        m.lathe("Dark", (side * 0.150, base + 0.010, z_of(9)), (0, 0.35, 1), [(0, 0.012), (0.075, 0.015)], 7, cap_end=True)
    for k in range(4):
        m.beam("Dark", (-0.170, 0.066 + k * 0.022, z_of(0.4)), (0.170, 0.066 + k * 0.022, z_of(0.4)), 0.006, 0.007)

    # --- arrow turret: overhanging knife edge all around
    half = [((x - 50) / 100, z_of(y)) for x, y in plan["TURRET"][0]["points"]]
    def outline(k, pull):
        ring = [(x * k, z + (pull if z < z_of(50) else 0)) for x, z in half]
        return ring + [(-x, z) for x, z in reversed(ring) if x > 1e-6]
    edge = base + (roof - base) * 0.36
    prism(m, "Armor", outline(0.82, 0.060), base, outline(1.0, 0.0), edge)
    prism(m, "Armor", outline(1.0, 0.0), edge, outline(0.74, 0.130), roof)
    # eyes: glowing slits on the front cheeks
    a, b = (half[3][0], edge, half[3][1]), (half[4][0], edge, half[4][1])
    c, d = (half[3][0] * 0.74, roof, half[3][1] + 0.130), (0.0, roof, half[4][1] + 0.130)
    def cheek(u, v):
        low, high = [lerp(p, q, u) for p, q in zip(a, b)], [lerp(p, q, u) for p, q in zip(c, d)]
        return [lerp(p, q, v) for p, q in zip(low, high)]
    for side in (-1, 1):
        quad = [cheek(0.02, 0.62), cheek(0.55, 0.34), cheek(0.55, 0.16), cheek(0.02, 0.36)]
        flat(m, "IdPanel", [(side * x, y + 0.002, z - 0.002) for x, y, z in quad], (0, base, 0.1))

    # --- roof chevron
    y = roof + 0.0015
    chevron = [((px - 50) / 100, z_of(py)) for px, py in plan["CHEVRON"][0]["points"]]
    for side in (-1, 1):
        m.face("IdPanel", [(side * x, y, z) for x, z in chevron], (0, 1, 0))

    # --- heavy gun with muzzle brake
    _, tip = (site(p)[1] for p in plan["GUN"][0]["points"])
    block(m, "Armor", (0, gun - 0.030, z_of(56)), (0.080, 0.120), 0.056, (0.056, 0.080), 0.010)
    m.lathe("Armor", (0, gun, z_of(60)), (0, 0, -1), [(0, 0.024), (0.060, 0.018)], 10)
    m.lathe("Dark", (0, gun, z_of(65)), (0, 0, -1), [(0, 0.0145), (0.290, 0.0135)], 10)
    m.lathe("Armor", (0, gun, z_of(77)), (0, 0, -1), [(0, 0.014), (0.004, 0.021), (0.060, 0.021), (0.064, 0.014)], 10)
    for y0, y1 in ((93.0, 95.2), (96.0, 98.2)):
        m.box("Armor", (0, gun - 0.017, z_of((y0 + y1) / 2)), (0.046, 0.034, (y1 - y0) / 100), bevel=0.003, bottom=True)
    m.lathe("Dark", (0, gun, z_of(93)), (0, 0, -1), [(0, 0.013), (z_of(93) - tip, 0.013)], 8, cap_end=True)

    # --- missile pods on both flanks, remote twin gun, sight, aerials
    x, z, sx, sz = rect(plan["POD"][0])
    for side in (-1, 1):
        m.box("Armor", (side * x, edge - 0.004, z), (sx, 0.046, sz), bevel=0.005, bottom=True)
        for h in (0.010, 0.030):
            m.lathe("Dark", (side * x, edge - 0.002 + h, z - sz / 2 + 0.004), (0, 0, -1), [(0, 0.0085), (0.016, 0.0085)], 6, cap_end=True)
        m.tube("Dark", (side * 0.085, roof - 0.01, z_of(15.6)), (side * 0.095, roof + 0.085, z_of(11)), 0.0018, 4)
    m.box("Armor", (0, base + 0.018, z_of(11.6)), (0.180, 0.044, 0.040), bevel=0.006, bottom=True)
    m.hard_lathe("Armor", (0.066, 0, z_of(38)), [(roof - 0.002, 0.026), (roof + 0.010, 0.022)], 8, cap_end=True)
    block(m, "Dark", (0.066, roof + 0.010, z_of(37.5)), (0.040, 0.050), 0.026, (0.026, 0.030), 0.006)
    for k in (-1, 1):
        m.tube("Dark", (0.066 + k * 0.009, roof + 0.022, z_of(39)), (0.066 + k * 0.009, roof + 0.026, z_of(50)), 0.0036, 5)
    block(m, "Dark", (-0.066, roof - 0.002, z_of(39)), (0.034, 0.040), 0.024, (0.022, 0.024), 0.006)
    return m


if __name__ == "__main__":
    run_pipeline("tank_enemy", "GEONEXUS - CARRO ARMATO NEMICO", PLAN, build, MATERIALS, BUDGET)
