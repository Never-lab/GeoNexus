"""Shapes shared by the vehicle models: lofted hulls, tapered blocks, stripes.

Same conventions as `asset_kit`: plan "up" is the bow, -Z in the game. Side
views are drawn right of the plan as (110 + height, distance from the stern).
"""

import math

from asset_kit import chaikin, cross, dot, normalize, polyline_at, sub


def z_of(y):
    return (50 - y) / 100


def levels(plan):
    return sorted(item["points"][0][1] / 100 for item in plan["LEVELS"])


def contour(item, axis=50, smooth=2):
    """Starboard outline -> [(half width, plan y)], stern first."""
    points = sorted(((x - axis, y) for x, y in item["points"]), key=lambda p: p[1])
    return chaikin(points, smooth) if smooth else points


def mirrored(half):
    """Starboard contour [(half width, y)] -> closed outline [(x, z)]."""
    side = [(w / 100, z_of(y)) for w, y in half]
    return side + [(-x, z) for x, z in reversed(side) if x > 1e-6]


def flat(m, mat, points, away):
    """Flat polygon whose normal points away from `away`."""
    n = (0.0, 0.0, 0.0)
    for p, q in zip(points[1:], points[2:]):
        n = tuple(a + b for a, b in zip(n, cross(sub(p, points[0]), sub(q, points[0]))))
    centre = tuple(sum(p[i] for p in points) / len(points) for i in range(3))
    m.face(mat, points, n if dot(n, sub(centre, away)) > 0 else tuple(-v for v in n))


def prism(m, mat, low, y0, high, y1, roof=None):
    """Tapered block between two outlines [(x, z)] with sharp edges."""
    core = (sum(p[0] for p in low) / len(low), (y0 + y1) / 2, sum(p[1] for p in low) / len(low))
    for i in range(len(low)):
        j = (i + 1) % len(low)
        flat(m, mat, [(low[i][0], y0, low[i][1]), (low[j][0], y0, low[j][1]),
                      (high[j][0], y1, high[j][1]), (high[i][0], y1, high[i][1])], core)
    m.face(roof or mat, [(x, y1, z) for x, z in high], (0, 1, 0))


def block(m, mat, center, size, height, top, shift=0.0, roof=None):
    """Box with sloping walls: `size` and `top` are (x, z), `shift` moves the roof along z."""
    x, y, z = center
    corners = lambda s, dz: [(x + a * s[0] / 2, z + dz + b * s[1] / 2) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
    prism(m, mat, corners(size, 0), y, corners(top, shift), y + height, roof)


def stripe(m, mat, a, b, width, y):
    """Painted line on a horizontal deck between two (x, z) points."""
    dx, dz = b[0] - a[0], b[1] - a[1]
    k = width / 2 / math.hypot(dx, dz)
    m.face(mat, [(a[0] - dz * k, y, a[1] + dx * k), (a[0] + dz * k, y, a[1] - dx * k),
                 (b[0] + dz * k, y, b[1] - dx * k), (b[0] - dz * k, y, b[1] + dx * k)], (0, 1, 0))


def extrude_side(m, mat, profile, x0, x1):
    """Side profile [(height, plan y)] extruded across the vehicle."""
    points = [(h / 100, z_of(y)) for h, y in profile]
    core = ((x0 + x1) / 2, sum(p[0] for p in points) / len(points), sum(p[1] for p in points) / len(points))
    for x in (x0, x1):
        flat(m, mat, [(x, h, z) for h, z in points], core)
    for (h0, z0), (h1, z1) in zip(points, points[1:] + points[:1]):
        flat(m, mat, [(x0, h0, z0), (x1, h0, z0), (x1, h1, z1), (x0, h1, z1)], core)


def hull(m, top, water, sheer, boot, stations, bulwark=0.0, deck="Deck", paint="Hull", band=None):
    """Ship hull: red boot topping, flared sides, transom, deck behind a bulwark.

    `top` and `water` are contours, `sheer` is [(deck height * 100, y)] and
    `stations` are plan y values along the deck edge. `band` paints the strip
    under the rim. Returns deck height and deck half width as functions of y.
    """
    y0, y1 = top[0][1], top[-1][1]
    w0, w1 = water[0][1], water[-1][1]
    height = lambda y: polyline_at(sheer, y) / 100
    sections = []
    for y in stations:
        t = (y - y0) / (y1 - y0)
        yw = w0 + (w1 - w0) * t
        wide, narrow = polyline_at(top, y) / 100, polyline_at(water, yw) / 100
        rim = height(y) + bulwark
        ring = []
        for f in (0.0, boot / rim, 0.55, 0.84, 1.0):
            ring.append((narrow + (wide - narrow) * f ** 1.5, rim * f, z_of(yw + (y - yw) * f)))
        sections.append(ring)
    paints = ["Boot", paint, paint, band or paint]
    for side in (-1, 1):
        put = lambda p: (p[0] * side, p[1], p[2])
        for k, mat in enumerate(paints):
            rows, normals = [], []
            for r in (k, k + 1):
                rows.append([put(s[r]) for s in sections])
                line = []
                for i in range(len(sections)):
                    a, b = sections[max(i - 1, 0)][r], sections[min(i + 1, len(sections) - 1)][r]
                    up = sub(sections[i][min(r + 1, 4)], sections[i][max(r - 1, 0)])
                    n = normalize(cross(sub(b, a), up))
                    n = n if n[0] > 0 else tuple(-v for v in n)
                    line.append((n[0] * side, n[1], n[2]))
                normals.append(line)
            m.grid(mat, rows, normals)
    for k, mat in enumerate(paints):  # transom
        a, b = sections[0][k], sections[0][k + 1]
        flat(m, mat, [(-a[0], *a[1:]), a, b, (-b[0], *b[1:])], (0, 0, 0))

    lip = 0.004 if bulwark else 0.0
    inner = []
    for s, y in zip(sections, stations):  # the flare is still narrower at deck height
        f = height(y) / (height(y) + bulwark)
        inner.append((max(s[0][0] + (s[-1][0] - s[0][0]) * f ** 1.5 - lip, 0.0), height(y), s[0][2] + (s[-1][2] - s[0][2]) * f))
    for i in range(len(sections) - 1):
        a, b = inner[i], inner[i + 1]
        flat(m, deck, [(-a[0], *a[1:]), a, b, (-b[0], *b[1:])], (0, -1, (a[2] + b[2]) / 2 - 0.2 * (b[1] - a[1])))
        if bulwark:
            ra, rb = sections[i][-1], sections[i + 1][-1]
            for side in (-1, 1):
                put = lambda p: (p[0] * side, p[1], p[2])
                ua, ub = (a[0], ra[1], a[2]), (b[0], rb[1], b[2])
                m.face(paint, [put(a), put(b), put(ub), put(ua)], (-side, 0, 0))
                m.face(paint, [put(ra), put(rb), put(ub), put(ua)], (0, 1, 0))
    if bulwark:
        a, rim = inner[0], sections[0][-1]
        z = rim[2] - lip
        m.face(paint, [(-a[0], a[1], z), (a[0], a[1], z), (rim[0], rim[1], z), (-rim[0], rim[1], z)], (0, 0, -1))
        m.face(paint, [(-rim[0], rim[1], z), (rim[0], rim[1], z), (rim[0], rim[1], rim[2]), (-rim[0], rim[1], rim[2])], (0, 1, 0))
    return height, lambda y: polyline_at(top, y) / 100 - lip


def lifeboat(m, mat, x, y, z, length, radius=0.0085):
    """Enclosed lifeboat along the ship axis."""
    h = length / 2
    m.lathe(mat, (x, y, z), (0, 0, 1), [(-h, radius * 0.25), (-h * 0.72, radius), (h * 0.72, radius), (h, radius * 0.25)], 6)


def mast(m, mat, x, z, y0, y1, arms=((0.55, 0.05), (0.8, 0.032)), radius=0.006):
    """Signal mast with crossed yards: arms are (fraction of the height, width)."""
    m.hard_lathe(mat, (x, 0, z), [(y0, radius), (y1, radius * 0.45)], 6, cap_end=True)
    for f, w in arms:
        m.box(mat, (x, y0 + (y1 - y0) * f, z), (w, 0.005, 0.006), bottom=True)


def running_gear(m, loop, tx, tw, wheels, ends):
    """Tracks at x = +-tx, road wheels from the plan, idler and sprocket at `ends` (y, height)."""
    for side in (-1, 1):
        extrude_side(m, "Track", loop, side * (tx - tw / 2), side * (tx + tw / 2))
        for item in wheels:
            y, r = item["center"][1], item["radius"] / 100
            m.lathe("Wheel", (side * (tx + tw / 2 - 0.004), r + 0.006, z_of(y)), (side, 0, 0), [(0, r), (0.010, r * 0.94)], 10)
            m.lathe("Wheel", (side * (tx + tw / 2 + 0.006), r + 0.006, z_of(y)), (side, 0, 0), [(0, r * 0.94), (-0.004, r * 0.45)], 10)
            m.lathe("Dark", (side * (tx + tw / 2 + 0.001), r + 0.006, z_of(y)), (side, 0, 0), [(0, r * 0.45), (0.006, r * 0.30)], 8, cap_end=True)
        for y, h in ends:
            m.lathe("Wheel", (side * (tx + tw / 2 - 0.002), h / 100, z_of(y)), (side, 0, 0), [(0, 0.033), (0.008, 0.026)], 10, cap_end=True)


def blended_body(m, width, above, below, axis, stations):
    """Aircraft body from tail to nose: `width`, `above` and `below` are functions of plan y."""
    upper = ((0.0, 1.0), (0.32, 0.94), (0.62, 0.66), (1.0, 0.0))
    lower = ((1.0, 0.0), (0.72, 0.74), (0.40, 1.0), (0.0, 1.0))
    for shape, high, sign in ((upper, above, 1), (lower, below, -1)):
        for side in (-1, 1):
            rows = [[(side * width(y) * a, axis + sign * high(y) * b, z_of(y)) for a, b in shape] for y in stations]
            normals = []
            for r, y in enumerate(stations):
                y0, y1 = stations[max(r - 1, 0)], stations[min(r + 1, len(stations) - 1)]
                slope = ((width(y1) + high(y1)) - (width(y0) + high(y0))) / 2 / ((y1 - y0) / 100)
                line = []
                for c in range(len(shape)):
                    (a0, b0), (a1, b1) = shape[max(c - 1, 0)], shape[min(c + 1, len(shape) - 1)]
                    dx, dy = (a1 - a0) * width(min(y, 96)), (b1 - b0) * high(min(y, 96))
                    nx, ny = abs(dy), abs(dx)
                    if shape[c][0] == 0.0:
                        nx = 0.0
                    k = math.hypot(nx, ny) or 1.0
                    line.append((side * nx / k, sign * ny / k, slope))
                normals.append(line)
            m.grid("Body", rows[:-2], normals[:-2])
            m.grid("Wing", rows[-3:], normals[-3:])  # radome
    tail = stations[0]
    ring = [(width(tail) * a, above(tail) * b) for a, b in upper] + [(width(tail) * a, -below(tail) * b) for a, b in lower[1:]]
    ring += [(-x, y) for x, y in reversed(ring) if x > 1e-6]
    m.face("Dark", [(x, axis + y, z_of(tail)) for x, y in ring], (0, 0, 1))
