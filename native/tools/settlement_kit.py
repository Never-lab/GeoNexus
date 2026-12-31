"""Shared pieces of the urban growth steps: `village` -> `town` -> `city_skyline`.

All three stand on the same crossroads and share paints, so that a growing
region reads as one place getting denser. `Light`, `Window` and `Stone*`
materials follow the blackout convention of the authoring README.
"""

import math

from asset_kit import site

SOIL = "#4A4943"
PAINTS = {
    "Park": {"color": "#4F7A3C", "roughness": 0.95, "metallic": 0.0, "variation": ("#3B6130", 0.6, 7)},
    "Stone": {"color": "#DCD3C0", "roughness": 0.75, "metallic": 0.0, "variation": ("#BBB19C", 0.45, 6)},
    "StoneWarm": {"color": "#D8B98A", "roughness": 0.80, "metallic": 0.0, "variation": ("#B99A6E", 0.45, 6)},
    "Terracotta": {"color": "#B0623F", "roughness": 0.80, "metallic": 0.0, "variation": ("#8D4B30", 0.5, 7)},
    "Window": {"color": "#2F4354", "roughness": 0.12, "metallic": 0.50},
    "Light": {"color": "#FFE2A0", "roughness": 0.30, "metallic": 0.0, "emissive": "#FFC65C"},
}
# Main crossroads, taken from the skyline plan.
CROSSROADS = [("rectang", {"p1": [3, 38], "p2": [97, 43]}), ("rectang", {"p1": [30, 3], "p2": [35, 97]})]


def turned(cx, cy, w, d, degrees=0):
    """Plan command for a rectangle of size w x d turned around its centre."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return ("pline", {"closed": True, "vertices": [
        [round(cx + u * w / 2 * c - v * d / 2 * s, 3), round(cy + u * w / 2 * s + v * d / 2 * c, 3)]
        for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1))]})


class Frame:
    """Local axes of a drawn rectangle: u along its longer side, v across it."""

    def __init__(self, item):
        a, b, c, d = (site(p) for p in item["points"][:4])
        self.x, self.z = (a[0] + c[0]) / 2, (a[1] + c[1]) / 2
        u, v = (b[0] - a[0], b[1] - a[1]), (a[0] - d[0], a[1] - d[1])
        if math.hypot(*u) < math.hypot(*v):
            u, v = v, (-u[0], -u[1])
        self.length, self.depth = math.hypot(*u), math.hypot(*v)
        self.u = (u[0] / self.length, u[1] / self.length)
        self.v = (v[0] / self.depth, v[1] / self.depth)

    def at(self, u, y, v):
        return (self.x + self.u[0] * u + self.v[0] * v, y, self.z + self.u[1] * u + self.v[1] * v)

    def out(self, u, y, v):
        return (self.u[0] * u + self.v[0] * v, y, self.u[1] * u + self.v[1] * v)


def house(m, item, base, eaves, ridge, wall="Stone", roof="Terracotta", floors=1, seed=0, chimney=True):
    """Gabled house on a drawn footprint, windows on all four sides."""
    f = Frame(item)
    hu, hv, over = f.length / 2, f.depth / 2, 0.007
    drop = over * (ridge - eaves) / hv
    for s in (-1, 1):
        m.face(wall, [f.at(-hu, base, s * hv), f.at(hu, base, s * hv), f.at(hu, eaves, s * hv), f.at(-hu, eaves, s * hv)], f.out(0, 0, s))
        m.face(wall, [f.at(s * hu, base, -hv), f.at(s * hu, base, hv), f.at(s * hu, eaves, hv), f.at(s * hu, ridge, 0), f.at(s * hu, eaves, -hv)],
               f.out(s, 0, 0))
        # roof slope with a thin fascia, so the eaves read as an edge
        eu, ev, low = hu + over, s * (hv + over), eaves - drop
        m.face(roof, [f.at(-eu, low, ev), f.at(eu, low, ev), f.at(eu, ridge, 0), f.at(-eu, ridge, 0)], f.out(0, hv, s * (ridge - eaves)))
        m.face(roof, [f.at(-eu, low - 0.006, ev), f.at(eu, low - 0.006, ev), f.at(eu, low, ev), f.at(-eu, low, ev)], f.out(0, 0, s))
        m.face(roof, [f.at(-eu, low - 0.006, ev), f.at(eu, low - 0.006, ev), f.at(eu, ridge - 0.010, 0), f.at(-eu, ridge - 0.010, 0)], (0, -1, 0))
        for k in (-1, 1):
            m.face(roof, [f.at(k * eu, low - 0.006, ev), f.at(k * eu, low, ev), f.at(k * eu, ridge, 0), f.at(k * eu, ridge - 0.010, 0)], f.out(k, 0, 0))
    storey = (eaves - base) / floors
    count = max(2, round(f.length / 0.045))
    for level in range(floors):
        y0, y1 = base + storey * (level + 0.32), base + storey * (level + 0.76)
        for s in (-1, 1):
            for i in range(count):
                u = (i + 0.5 - count / 2) * f.length / count
                pane(m, f, "Light" if (i * 3 + level * 5 + s + seed) % 4 < 2 else "Window", (u, s * (hv + 0.0015)), 0.0085, y0, y1, (0, s))
            pane(m, f, "Light" if (level + s + seed) % 3 == 0 else "Window", (s * (hu + 0.0015), 0), 0.0100, y0, y1, (s, 0))
    if chimney:
        x, _, z = f.at(hu * 0.45, 0, hv * 0.35)
        m.box(wall, (x, eaves, z), (0.014, ridge - eaves + 0.016, 0.014))


def pane(m, f, material, centre, half, y0, y1, normal):
    """Window quad on a wall of the frame `f`."""
    (u, v), (nu, nv) = centre, normal
    a, b = (u - half * abs(nv), v - half * abs(nu)), (u + half * abs(nv), v + half * abs(nu))
    m.face(material, [f.at(a[0], y0, a[1]), f.at(b[0], y0, b[1]), f.at(b[0], y1, b[1]), f.at(a[0], y1, a[1])], f.out(nu, 0, nv))


def spire(m, material, centre, half, y0, y1):
    """Four-sided pyramid roof with a small overhang."""
    x, z = centre
    ring = [(x - half, y0, z - half), (x + half, y0, z - half), (x + half, y0, z + half), (x - half, y0, z + half)]
    for i, n in enumerate(((0, 0, -1), (1, 0, 0), (0, 0, 1), (-1, 0, 0))):
        m.face(material, [ring[i], ring[(i + 1) % 4], (x, y1, z)], (n[0] * (y1 - y0), half, n[2] * (y1 - y0)))
    m.face(material, ring, (0, -1, 0))


def tree(m, centre, radius, base, tall=False):
    """Same lathed tree as the skyline park; `tall` makes a cypress."""
    x, z = centre
    profile = [(0, radius * 0.7), (radius, radius), (radius * 2.4, 0.002)]
    if tall:
        profile = [(0, radius * 0.45), (radius * 1.2, radius * 0.62), (radius * 4.0, 0.002)]
    m.lathe("Park", (x, base, z), (0, 1, 0), profile, 7)


def strip(m, material, item, y):
    """Flat ground patch on a drawn polygon."""
    m.face(material, [(x, y, z) for x, z in map(site, item["points"])], (0, 1, 0))
