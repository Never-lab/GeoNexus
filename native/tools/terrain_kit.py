"""Shared pieces of the river props: banks, rocks and bridge.

These models are scattered and turned freely, so none of them carries the
baked `Ground` shadow. `Foothill` is the only paint that touches the map: the
engine may tint it with the political colour while rock, snow and trees keep
their own.
"""

import math

from asset_kit import cross, lerp, sub
from surface_kit import surface

PAINTS = {
    "Foothill": surface("turf", 2.5),
    "Rock": surface("rock", 3.0, 0.88),
    "Gravel": surface("gravel", 3.0, 0.82),
    "Pine": surface("leaves", 3.0),
    "Reed": {"color": "#8C8450", "roughness": 0.95, "metallic": 0.0, "variation": ("#4E4A2C", 0.7, 6)},
}


def noise(*key):
    """Repeatable value in -1..1."""
    value = math.sin(sum(k * f for k, f in zip(key, (127.1, 311.7, 74.7)))) * 43758.5453
    return 2 * (value - math.floor(value)) - 1


def facet(m, material, a, b, c):
    """Flat-shaded triangle facing up (or outwards, when vertical)."""
    n = cross(sub(b, a), sub(c, a))
    m.face(material, [a, b, c], n if n[1] >= 0 else tuple(-k for k in n))


def crossings(outline, x):
    """Lowest and highest z where a vertical plan line meets the outline."""
    found = []
    for (ax, az), (bx, bz) in zip(outline, outline[1:] + outline[:1]):
        if min(ax, bx) <= x <= max(ax, bx) and abs(bx - ax) > 1e-9:
            found.append(lerp(az, bz, (x - ax) / (bx - ax)))
    return (min(found), max(found)) if found else (0.0, 0.0)


def pine(m, x, y, z, size, material="Pine"):
    """Two stacked cones, light enough for whole forests."""
    m.lathe(material, (x, y - size * 0.15, z), (0, 1, 0), [(0, size * 0.42), (size * 0.75, size * 0.05)], 5)
    m.lathe(material, (x, y + size * 0.38, z), (0, 1, 0), [(0, size * 0.32), (size * 0.72, 0.0008)], 5)


def boulder(m, material, centre, size, seed, flat=0.7):
    """Irregular faceted stone, sunk a little into the ground."""
    x, y, z = centre
    rings = []
    for level, (h, r) in enumerate(((0.0, 0.92), (0.45, 1.0), (0.85, 0.55))):
        rings.append([(x + size * r * (1 + 0.20 * noise(seed, level, k)) * math.cos(math.tau * k / 6 + level * 0.3),
                       y + size * flat * h * (1 + 0.18 * noise(seed + 9, level, k)) if level else y,
                       z + size * r * (1 + 0.20 * noise(seed + 5, level, k)) * math.sin(math.tau * k / 6 + level * 0.3)) for k in range(6)])
    middle = (x, y + size * flat * 0.6, z)

    def out(a, b, c):
        n = cross(sub(b, a), sub(c, a))
        g = tuple((a[k] + b[k] + c[k]) / 3 - (x, y + size * flat * 0.4, z)[k] for k in range(3))
        m.face(material, [a, b, c], n if sum(p * q for p, q in zip(n, g)) > 0 else tuple(-p for p in n))

    for low, high in zip(rings, rings[1:]):
        for k in range(6):
            j = (k + 1) % 6
            out(low[k], low[j], high[j])
            out(low[k], high[j], high[k])
    top = (middle[0], y + size * flat, middle[2])
    for k in range(6):
        out(rings[-1][k], rings[-1][(k + 1) % 6], top)


def reeds(m, material, centre, spread, height, count, seed):
    """Clump of thin blades leaning outwards."""
    x, y, z = centre
    for k in range(count):
        a, d = k * 2.4 + seed, spread * math.sqrt((k + 0.5) / count)
        dx, dz = math.cos(a), math.sin(a)
        h = height * (1 + 0.3 * noise(seed, k))
        m.lathe(material, (x + dx * d, y + height * 0.02, z + dz * d), (dx * 0.22, 1, dz * 0.22), [(0, height * 0.085), (h, 0.0006)], 3)
