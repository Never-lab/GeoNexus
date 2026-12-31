#!/usr/bin/env python3
"""Main battle tank (slot `tank`), gun to -Z.

`IdPanel` is recoloured by the engine for friend or foe: it lies on the turret
roof and flanks, where the steep map camera sees it.

Run the phases in order from `native/`:
python tools/asset_tank.py plan | geometry | texture | import
"""

from asset_kit import Model, chaikin, rect, run_pipeline, site
from vehicle_kit import block, extrude_side, levels, prism, z_of

BUDGET = 2000
MATERIALS = {
    "Armor": {"color": "#949A6E", "roughness": 0.72, "metallic": 0.15, "variation": ("#6A714C", 0.60, 4)},
    "Track": {"color": "#33373A", "roughness": 0.90, "metallic": 0.20},
    "Wheel": {"color": "#7C8259", "roughness": 0.70, "metallic": 0.20},
    "Dark": {"color": "#23292E", "roughness": 0.70, "metallic": 0.20},
    "Glass": {"color": "#1C3348", "roughness": 0.10, "metallic": 0.60},
    "IdPanel": {"color": "#C8AE74", "roughness": 0.45, "metallic": 0.20},
}

PLAN = {
    # Plan view: hull and track widths, turret outline, gun axis.
    "HULL": ("white", [("rectang", {"p1": [31.5, 2], "p2": [68.5, 76]})]),
    "TRACK": ("blue", [("rectang", {"p1": [62.4, 2], "p2": [68, 77]})]),
    "TURRET": ("cyan", [("pline", {"vertices": [[60.5, 17], [64.4, 25], [65.4, 44], [55, 58], [50, 58]]})]),
    "GUN": ("red", [("line", {"points": [[50, 55], [50, 99]]})]),
    "WHEEL": ("green", [("circle", {"center": [70, y], "radius": 4.3}) for y in (14, 23.6, 33.2, 42.8, 52.4, 62)]),
    "HATCH": ("yellow", [("circle", {"center": [57, 37], "radius": 3.4}), ("circle", {"center": [43.6, 35], "radius": 2.6})]),
    # Side views: height + 110 against the distance from the stern.
    "SIDE_TRACK": ("blue", [("pline", {"vertices": [[110, 9], [110, 67], [114.5, 76.5], [120, 76], [123, 70], [123, 8], [119, 1.5], [115, 2]], "closed": True})]),
    "SIDE_HULL": ("magenta", [("pline", {"vertices": [[113.8, 5], [122, 2], [127, 4], [127.4, 52], [122.6, 76], [120, 77], [113.8, 68]], "closed": True})]),
    # Heights: turret base, turret roof, gun axis.
    "LEVELS": ("white", [("line", {"points": [[140, h], [150, h]]}) for h in (17.2, 27, 22)]),
}


def build(plan):
    m = Model(MATERIALS)
    base, gun, roof = levels(plan)
    _, _, hull_w, _ = rect(plan["HULL"][0])
    (tx, _, tw, _) = rect(plan["TRACK"][0])
    side_view = lambda layer: [(x - 110, y) for x, y in plan[layer][0]["points"]]

    # --- running gear
    loop = chaikin(side_view("SIDE_TRACK"), 1, closed=True)
    for side in (-1, 1):
        extrude_side(m, "Track", loop, side * (tx - tw / 2), side * (tx + tw / 2))
        for item in plan["WHEEL"]:
            y, r = item["center"][1], item["radius"] / 100
            m.lathe("Wheel", (side * (tx + tw / 2 - 0.004), r + 0.006, z_of(y)), (side, 0, 0), [(0, r), (0.010, r * 0.94)], 10)
            m.lathe("Wheel", (side * (tx + tw / 2 + 0.006), r + 0.006, z_of(y)), (side, 0, 0), [(0, r * 0.94), (-0.004, r * 0.45)], 10)
            m.lathe("Dark", (side * (tx + tw / 2 + 0.001), r + 0.006, z_of(y)), (side, 0, 0), [(0, r * 0.45), (0.006, r * 0.30)], 8, cap_end=True)
        for y, h in ((71, 7.6), (6, 7.4)):  # idler and sprocket
            m.lathe("Wheel", (side * (tx + tw / 2 - 0.002), h / 100, z_of(y)), (side, 0, 0), [(0, 0.033), (0.008, 0.026)], 10, cap_end=True)

    # --- hull: tub between the tracks, sponsons above them
    profile = side_view("SIDE_HULL")
    inner = tx - tw / 2
    extrude_side(m, "Armor", profile, -inner, inner)
    upper = [(12.6, 76), (11.4, 75), (11.4, 2.1), (12, 2), (17, 4), (17.4, 52)]
    for side in (-1, 1):
        extrude_side(m, "Armor", upper, side * inner, side * hull_w / 2)
        for k in range(5):  # skirt plates
            m.box("Armor", (side * (hull_w / 2 + 0.003), 0.084, z_of(12.5 + k * 13.4)), (0.010, 0.066, 0.128), bevel=0.003, bottom=True)
        m.box("Dark", (side * 0.150, 0.142, z_of(74) - 0.004), (0.040, 0.012, 0.016))  # headlights
    # engine deck louvres and exhaust
    for side in (-1, 1):
        for k in range(4):
            m.box("Dark", (side * 0.070, base - 0.002, z_of(6 + k * 2.3)), (0.110, 0.004, 0.013))
    m.box("Dark", (0, 0.105, z_of(2.6)), (0.200, 0.026, 0.012))
    # driver hatch on the glacis
    m.hard_lathe("Armor", (0.055, 0, z_of(60)), [(0.150, 0.026), (0.168, 0.024)], 10, cap_end=True)

    # --- turret: wedge front, tapered walls, bustle rack
    half = [((x - 50) / 100, z_of(y)) for x, y in plan["TURRET"][0]["points"]]
    outline = lambda k, dz: [(x * k, z + (dz if z < z_of(50) else 0)) for x, z in half] + [(-x * k, z + (dz if z < z_of(50) else 0)) for x, z in reversed(half) if x > 1e-6]
    belt = base + (roof - base) * 0.42
    prism(m, "Armor", outline(0.86, 0.030), base, outline(1.0, 0.0), belt)
    prism(m, "Armor", outline(1.0, 0.0), belt, outline(0.80, 0.090), roof)
    m.box("Dark", (0, base + 0.020, z_of(14.6)), (0.200, 0.052, 0.046), bottom=True)
    for k in (-1, 0, 1):
        m.box("Armor", (k * 0.062, base + 0.026, z_of(14.4)), (0.054, 0.052, 0.040), bevel=0.004)

    # --- faction panels
    m.box("IdPanel", (0, roof - 0.001, z_of(23)), (0.200, 0.005, 0.070))
    for side in (-1, 1):
        m.box("IdPanel", (side * 0.146, belt - 0.004, z_of(30.5)), (0.006, 0.030, 0.100), bottom=True)

    # --- gun with mantlet, bore evacuator and muzzle
    (gx, _), (_, tip) = (site(p) for p in plan["GUN"][0]["points"])
    block(m, "Armor", (0, gun - 0.030, z_of(55)), (0.084, 0.080), 0.058, (0.066, 0.060), 0.008)
    m.lathe("Armor", (gx, gun, z_of(57)), (0, 0, -1), [(0, 0.021), (0.050, 0.016)], 10)
    m.lathe("Armor", (gx, gun, z_of(57)), (0, 0, -1), [(0.050, 0.0125), (0.190, 0.012)], 10)
    m.lathe("Armor", (gx, gun, z_of(76)), (0, 0, -1), [(0, 0.012), (0.004, 0.018), (0.060, 0.018), (0.064, 0.0115)], 10)
    m.lathe("Armor", (gx, gun, z_of(82.4)), (0, 0, -1), [(0, 0.0115), (0.130, 0.011)], 10)
    m.lathe("Dark", (gx, gun, z_of(95.4)), (0, 0, -1), [(0, 0.0135), (z_of(95.4) - tip, 0.0135)], 10, cap_start=True, cap_end=True)

    # --- commander's cupola, loader hatch, sights, smoke launchers, aerials
    big, small = sorted(plan["HATCH"], key=lambda c: -c["radius"])
    x, z = site(big["center"])
    m.hard_lathe("Armor", (x, 0, z), [(roof, big["radius"] / 100), (roof + 0.018, big["radius"] / 100 * 0.92)], 12, cap_end=True)
    m.hard_lathe("Glass", (x, 0, z), [(roof + 0.006, big["radius"] / 100 + 0.001), (roof + 0.013, big["radius"] / 100 - 0.0002)], 12)
    m.tube("Dark", (x, roof + 0.030, z + 0.010), (x, roof + 0.034, z - 0.085), 0.0036, 5)
    m.box("Dark", (x, roof + 0.018, z + 0.004), (0.014, 0.020, 0.036))
    x, z = site(small["center"])
    m.hard_lathe("Armor", (x, 0, z), [(roof, small["radius"] / 100), (roof + 0.008, small["radius"] / 100 * 0.9)], 10, cap_end=True)
    m.box("Armor", (-0.060, roof - 0.004, z_of(45)), (0.036, 0.032, 0.038), bevel=0.004)
    m.box("Glass", (-0.060, roof + 0.008, z_of(45) - 0.018), (0.026, 0.013, 0.005))
    for side in (-1, 1):
        for k in range(3):
            m.tube("Dark", (side * (0.128 + k * 0.004), belt + 0.012, z_of(41.5 - k * 2)), (side * (0.150 + k * 0.004), belt + 0.030, z_of(43.5 - k * 2)), 0.0058, 6)
        m.tube("Dark", (side * 0.095, roof - 0.01, z_of(18.6)), (side * 0.100, roof + 0.095, z_of(16)), 0.0018, 4)
    return m


if __name__ == "__main__":
    run_pipeline("tank", "GEONEXUS - CARRO ARMATO", PLAN, build, MATERIALS, BUDGET)
