"""Eroded mountains: CAD crest and foot -> water erosion -> mesh and painted maps.

The drawing decides where the crest, the spurs and the foot are; a stream-power
erosion carves the valleys. Mesh, forest and texture all come from the same
height field, so gullies, scree and snow sit where the water put them.
Needs numpy and Pillow, like `build_blue_marble_ktx2.py`.
"""

import math

import numpy as np
from PIL import Image, ImageDraw

from asset_kit import AUTHORING, Model, chaikin, polyline_at, site

FIELD, MAP = 224, 1024
NEIGHBOURS = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]


def mountain_plan(site_outline, crest, profile, spurs, woods, levels):
    """CAD layers of a massif; heights of the crest are drawn from x=110."""
    line = lambda points: ("pline", {"vertices": [list(p) for p in points]})
    return {
        "SITE": ("white", [("pline", {"closed": True, "vertices": [list(p) for p in site_outline]})]),
        "CREST": ("cyan", [line(crest)]),
        "CREST_HEIGHT": ("cyan", [line((110 + x, h) for x, h in profile)]),
        # Spurs run from the crest down to the foot.
        "SPUR": ("magenta", [("line", {"points": [list(a), list(b)]}) for a, b in spurs]),
        "FOREST": ("green", [("circle", {"center": [x, y], "radius": r}) for x, y, r in woods]),
        # Heights: tree line, then snow line when there is one.
        "LEVELS": ("white", [("line", {"points": [[102, h], [108, h]]}) for h in levels]),
    }


# --- fields ----------------------------------------------------------------

def resize(field, n):
    return np.asarray(Image.fromarray(field.astype(np.float32)).resize((n, n), Image.BICUBIC)).astype(float)


def blur(field, sigma):
    """Gaussian blur, edges repeated."""
    r = max(1, int(3 * sigma))
    k = np.exp(-0.5 * (np.arange(-r, r + 1) / sigma) ** 2)
    k /= k.sum()
    for axis in (0, 1):
        p = np.pad(field, [(r, r) if a == axis else (0, 0) for a in (0, 1)], mode="edge")
        field = np.apply_along_axis(lambda row: np.convolve(row, k, "valid"), axis, p)
    return field


def fbm(n, seed, octaves=5, base=4, ridged=False):
    """Fractal noise, roughly -1..1."""
    random = np.random.default_rng(seed)
    out, weight = np.zeros((n, n)), 0.0
    for k in range(octaves):
        layer = resize(random.standard_normal((base * 2 ** k,) * 2), n) / 1.6
        out += 0.5 ** k * (1 - 2 * np.abs(layer) if ridged else layer)
        weight += 0.5 ** k
    return out / weight


def ramp(field, low, high):
    t = np.clip((field - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


class Mountain:
    def __init__(self, plan, seed, carve=0.35, soften=0.10, steps=45):
        self.outline = chaikin([site(p) for p in plan["SITE"][0]["points"]], 3, closed=True)
        # the foot runs in and out like real buttresses, never past the drawn line
        lobes = [0.5 + 0.5 * math.sin(k * 0.61 + seed) * math.sin(k * 0.23 + 2 * seed) for k in range(len(self.outline))]
        lobes[-3:] = [lobes[0]] * 3
        self.outline = [(x, z * (1 - 0.20 * v)) for (x, z), v in zip(self.outline, lobes)]
        self.crest = [(z, x) for x, z in (site(p) for p in plan["CREST"][0]["points"])]
        self.profile = [(y / 100, (x - 160) / 100) for x, y in plan["CREST_HEIGHT"][0]["points"]]
        self.seed = seed
        n = FIELD
        axis = (np.arange(n) + 0.5) / n - 0.5
        x, z = np.meshgrid(axis, axis)
        mask = Image.new("L", (n, n))
        ImageDraw.Draw(mask).polygon([((px + 0.5) * n, (pz + 0.5) * n) for px, pz in self.outline], fill=1)
        inside = np.asarray(mask).astype(bool)

        # envelope of the drawing: crest falling to the foot, spurs on top
        tops = np.array([polyline_at(self.profile, v) for v in axis])
        lines = np.array([polyline_at(self.crest, v) for v in axis])
        spans = [self.span(v) for v in axis]
        near, far = np.array([s[0] for s in spans]), np.array([s[1] for s in spans])
        across = np.where(z < lines, (lines - z) / np.maximum(lines - near, 1e-3), (z - lines) / np.maximum(far - lines, 1e-3))
        envelope = tops * np.clip(1 - across, 0, 1) ** 1.6
        for item in plan["SPUR"]:
            (ax, az), (bx, bz) = (site(p) for p in item["points"])
            dx, dz = bx - ax, bz - az
            t = np.clip(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz), 0, 1)
            away = np.hypot(x - ax - dx * t, z - az - dz * t)
            envelope = np.maximum(envelope, polyline_at(self.profile, ax) * 0.92 * (1 - t) ** 1.25 - away * 2.6)
        envelope = blur(np.clip(envelope, 0, None) * inside, n * 0.014) * inside

        uplift = (envelope + 0.10 * envelope.max()) * (1 + 0.55 * fbm(n, seed, 5, 5)) * inside
        height, flow = self.erode(uplift, inside, carve, soften, steps)
        # the drawing rules the proportions, the water carves ridges and gullies into it
        near = blur(height, n * 0.045) / np.maximum(blur(inside * 1.0, n * 0.045), 0.05)
        relief = np.clip(height / np.maximum(near, 1e-3), 0.40, 1.45)
        height = envelope * relief * ramp(1 - across, 0.0, 0.12)
        self.height = height * envelope.max() / height.max()
        self.flow = np.log(flow)
        self.inside = inside

    def span(self, x):
        """First and last z of the foot outline at this x."""
        found = [az + (bz - az) * (x - ax) / (bx - ax)
                 for (ax, az), (bx, bz) in zip(self.outline, self.outline[1:] + self.outline[:1])
                 if min(ax, bx) <= x <= max(ax, bx) and abs(bx - ax) > 1e-9]
        return (min(found), max(found)) if found else (0.0, 0.0)

    def erode(self, uplift, inside, carve, soften, steps):
        """Implicit stream-power erosion: each cell drains to its steepest neighbour."""
        n = FIELD
        ids, distance = np.arange(n * n).reshape(n, n), np.array([math.hypot(a, b) for a, b in NEIGHBOURS])
        offsets = np.array([a * n + b for a, b in NEIGHBOURS])
        wet = inside.ravel().tolist()
        h = (uplift * 0.3 + 0.02 * np.random.default_rng(self.seed).random((n, n))) * inside
        for _ in range(steps):
            h = h + uplift * 0.05
            p = np.pad(h, 1, constant_values=9)
            drop = np.stack([(h - p[1 + a:n + 1 + a, 1 + b:n + 1 + b]) / d for (a, b), d in zip(NEIGHBOURS, distance)])
            best = drop.argmax(0)
            target = np.where((drop.max(0) > 0) & inside, ids + offsets[best], ids).ravel().tolist()
            order = np.argsort(h.ravel()).tolist()
            area = [1.0] * (n * n)
            for i in reversed(order):
                if target[i] != i:
                    area[target[i]] += area[i]
            pull = (carve * np.sqrt(np.array(area) / n) / distance[best].ravel()).tolist()
            flat = h.ravel().tolist()
            for i in order:
                if target[i] != i and wet[i]:
                    flat[i] = (flat[i] + pull[i] * flat[target[i]]) / (1 + pull[i])
            h = np.array(flat).reshape(n, n)
            p = np.pad(h, 1, mode="edge")
            h = (h + soften * (p[:-2, 1:-1] + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:] - 4 * h)) * inside
        return h, np.array(area).reshape(n, n)

    def at(self, field, x, z):
        """Bilinear sample at a site position."""
        n = field.shape[0]
        i, j = (min(max((v + 0.5) * n - 0.5, 0), n - 1.001) for v in (x, z))
        a, b = int(i), int(j)
        u, v = i - a, j - b
        return ((field[b, a] * (1 - u) + field[b, a + 1] * u) * (1 - v) + (field[b + 1, a] * (1 - u) + field[b + 1, a + 1] * u) * v)

    # --- mesh --------------------------------------------------------------

    def mesh(self, m, material, columns, rows):
        x0, x1 = min(p[0] for p in self.outline), max(p[0] for p in self.outline)
        smooth = blur(self.height, 1.2)
        gz, gx = np.gradient(smooth * FIELD)
        points, ids = [], []
        for i in range(columns + 1):
            x = x0 + (x1 - x0) * min(max(i / columns, 1e-5), 1 - 1e-5)
            near, far = self.span(x)
            row = []
            for j in range(rows + 1):
                z = near + (far - near) * j / rows
                rim = i in (0, columns) or j in (0, rows)
                row.append((x, 0.0 if rim else max(0.0, self.at(self.height, x, z)), z))
            points.append(row)
            ids.append([m.vertex(material, p, (-self.at(gx, p[0], p[2]), 1.0, -self.at(gz, p[0], p[2]))) for p in row])
        for i in range(columns):
            for j in range(rows):
                a, b, c, d = ((i, j), (i, j + 1), (i + 1, j + 1), (i + 1, j))
                pa, pb, pc, pd = (points[p][q] for p, q in (a, b, c, d))
                middle = self.at(self.height, sum(p[0] for p in (pa, pb, pc, pd)) / 4, sum(p[2] for p in (pa, pb, pc, pd)) / 4)
                a, b, c, d = (ids[p][q] for p, q in (a, b, c, d))
                # split along the diagonal that follows the crest or the gully
                if abs((pa[1] + pc[1]) / 2 - middle) <= abs((pb[1] + pd[1]) / 2 - middle):
                    m.quad(material, a, b, c, d)
                else:
                    m.quad(material, b, c, d, a)

    def forest(self, m, plan, count, size, tree_line):
        """Dense small conifers in the drawn woods, thinning out with height and slope."""
        random = np.random.default_rng(self.seed + 7)
        gz, gx = np.gradient(blur(self.height, 1.5) * FIELD)
        steep = np.hypot(gx, gz)
        woods = [(site(i["center"]), i["radius"] / 100) for i in plan["FOREST"]]
        weights = np.array([r * r for _, r in woods])
        placed, tries = 0, 0
        while placed < count and tries < count * 40:
            tries += 1
            (cx, cz), r = woods[random.choice(len(woods), p=weights / weights.sum())]
            a, d = random.random() * math.tau, r * math.sqrt(random.random()) * 1.9
            x, z = cx + d * math.cos(a), cz + d * math.sin(a)
            near, far = self.span(x)
            if not near + 0.015 < z < far - 0.015 or max(abs(x), abs(z)) > 0.48:
                continue
            y = self.at(self.height, x, z)
            if y > tree_line * (0.75 + 0.5 * random.random()) or self.at(steep, x, z) > 1.5:
                continue
            tall = size * (0.7 + 0.6 * random.random())
            conifer(m, x, max(0.0, y - tall * 0.10), z, tall)
            placed += 1

    # --- painted maps ------------------------------------------------------

    def paint(self, folder, slot, tree_line, snow_line, woodland):
        """Albedo and height detail, seen from above, for the TextureCraft fill."""
        n, seed = MAP, self.seed
        h = resize(self.height, n)
        grain = fbm(n, seed + 1, 6, 24, ridged=True)
        fine = fbm(n, seed + 2, 4, 90)
        broad = fbm(n, seed + 3, 4, 5)
        gz, gx = np.gradient(blur(h, 1.5) * n)
        slope = np.hypot(gx, gz)
        flow = resize(self.flow, n)
        gully = ramp(flow, 2.2, 5.0)
        # hollows dark, crests light: relief that survives any lighting
        hollow = np.clip((blur(h, 6) - h) * 95, -1, 1) * 0.6 + np.clip((blur(h, 22) - h) * 32, -1, 1) * 0.4

        def color(value):
            return np.array([int(value[i:i + 2], 16) for i in (1, 3, 5)], float)

        def over(base, value, weight):
            weight = np.clip(weight, 0, 1)[..., None]
            return base * (1 - weight) + (color(value) if isinstance(value, str) else value) * weight

        # tilted rock beds, broken up by noise
        column, row = np.indices((n, n))[1] / n, np.indices((n, n))[0] / n
        beds = 0.5 + 0.5 * np.sin(h * 70 + column * 60 + row * 25 + 5.0 * broad + 2.5 * grain)
        rock = over(np.ones((n, n, 3)) * color("#615B52"), "#3E3A36", 0.40 * beds * ramp(broad + grain, -0.3, 0.6))
        rock = over(rock, "#35322F", 0.55 * ramp(flow, 0.6, 2.6))  # wet streaks down the fall line
        rock = over(rock, "#7E766A", 0.50 * ramp(grain, 0.25, 0.75))
        rock = over(rock, "#6B5443", 0.35 * ramp(broad, 0.15, 0.6))  # iron stains
        scree = over(np.ones((n, n, 3)) * color("#6F675B"), "#4E483F", 0.5 + 0.5 * fine)
        heath = over(np.ones((n, n, 3)) * color("#4F5138"), "#393C2A", 0.5 + 0.6 * broad)
        heath = over(heath, "#6A6040", 0.45 * ramp(fine, 0.1, 0.7))
        woods = over(np.ones((n, n, 3)) * color("#26301F"), "#37432B", 0.5 + 0.7 * fine)

        jitter = 0.05 * broad + 0.025 * grain
        level = h + jitter * max(h.max(), 0.35)
        out = over(rock, scree, 0.8 * gully * ramp(slope, 1.9, 0.9) + 0.35 * ramp(slope, 1.0, 0.5))
        out = over(out, heath, ramp(level, tree_line * 1.55, tree_line * 0.95) * ramp(slope, 2.8, 1.5))
        trees = ramp(level, tree_line * 1.10, tree_line * 0.75) * ramp(slope, 2.6, 1.6) * ramp(broad + 0.5 * fine + 1.4 * woodland, 0.35, 0.65)
        out = over(out, woods, trees)
        snow = np.zeros((n, n))
        if snow_line:
            # deep on ledges and in gullies, blown off the steep faces
            reach = level + 0.03 * gully - 0.030 * np.clip(slope - 1.2, 0, 3)
            snow = ramp(reach, snow_line * 0.94, snow_line * 1.10)
            out = over(out, over(np.ones((n, n, 3)) * color("#D9DDDF"), "#9FAAB4", 0.7 * ramp(hollow, 0.0, 0.8) + 0.25 * ramp(fine, 0.2, 0.8)), snow)
        shade = 1 - 0.50 * np.clip(hollow, 0, 1) * (1 - 0.55 * snow) + 0.24 * np.clip(-hollow, 0, 1)
        out = np.clip(out * shade[..., None] * (1 + 0.10 * fine * (1 - snow))[..., None], 0, 255)
        albedo = folder / f"{slot}_albedo.png"
        Image.fromarray(out.astype(np.uint8)).save(albedo)
        detail = 0.5 + 0.16 * grain * (1 - 0.8 * snow) * (1 - trees) + 0.10 * fine * (1 - snow) + 0.22 * fine * trees - 0.10 * hollow
        relief = folder / f"{slot}_relief.png"
        Image.fromarray((np.clip(detail, 0, 1) * 255).astype(np.uint8)).save(relief)
        return albedo, relief


def conifer(m, x, y, z, tall, segments=5):
    """One closed-looking cone, five triangles."""
    r, turn = tall * 0.30, x * 90 + z * 50
    for k in range(segments):
        a, b = turn + math.tau * k / segments, turn + math.tau * (k + 1) / segments
        ids = [m.vertex("Pine", (x + r * math.cos(t), y, z + r * math.sin(t)), (math.cos(t), 0.45, math.sin(t))) for t in (a, b)]
        ids.append(m.vertex("Pine", (x, y + tall, z), (math.cos((a + b) / 2), 0.6, math.sin((a + b) / 2))))
        m.tri("Pine", *ids)


PAINTS = {
    "Mountain": {"color": "#8A8378", "roughness": 0.94, "metallic": 0.0},
    "Pine": {"color": "#3F5138", "roughness": 0.95, "metallic": 0.0, "variation": ("#28341F", 0.7, 5)},
}


def mountain_materials(slot):
    maps = [AUTHORING / slot / f"{slot}_{kind}.png" for kind in ("albedo", "relief")]
    return {**PAINTS, "Mountain": {**PAINTS["Mountain"], "maps": maps}}


def build_mountain(slot, plan, seed, columns, rows, trees, tree_size, woodland=0.3, **shape):
    m = Model(PAINTS)
    levels = sorted(i["points"][0][1] / 100 for i in plan["LEVELS"])
    tree_line, snow_line = levels[0], levels[1] if len(levels) > 1 else None
    mountain = Mountain(plan, seed, **shape)
    mountain.mesh(m, "Mountain", columns, rows)
    mountain.forest(m, plan, trees, tree_size, tree_line)
    mountain.paint(AUTHORING / slot, slot, tree_line, snow_line, woodland)
    m.uv["Mountain"] = lambda p: (p[0] + 0.5, p[2] + 0.5)
    return m
