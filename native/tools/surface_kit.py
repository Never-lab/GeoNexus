"""Tileable painted surfaces (albedo + relief) for the natural props.

`surface(name)` gives a material's `maps`: PNG pairs written once under
`assets/authoring/_surfaces/`, projected on three axes by TextureCraft.
Delete that folder after changing a recipe. Needs numpy and Pillow.
"""

import math
import os

import numpy as np
from PIL import Image

from asset_kit import AUTHORING, muted

SIZE = 512
FOLDER = AUTHORING / "_surfaces"


def tile_noise(seed, base, octaves=5, ridged=False, stretch=(1, 1)):
    """Periodic fractal noise from -1 to 1, one octave per frequency band."""
    random = np.random.default_rng(seed)
    out, weight = np.zeros((SIZE, SIZE)), 0.0
    for k in range(octaves):
        cells = [min(SIZE, base * s * 2 ** k) for s in stretch]
        layer = np.pad(random.standard_normal(cells), 3, mode="wrap")
        axes = []
        for c in cells:
            p = np.arange(SIZE) * c / SIZE + 3
            i = p.astype(int)
            t = p - i
            axes.append((i, t * t * (3 - 2 * t)))
        (i, u), (j, v) = axes
        u, v = u[:, None], v[None, :]
        layer = ((layer[np.ix_(i, j)] * (1 - u) + layer[np.ix_(i + 1, j)] * u) * (1 - v)
                 + (layer[np.ix_(i, j + 1)] * (1 - u) + layer[np.ix_(i + 1, j + 1)] * u) * v) / 1.6
        out += 0.55 ** k * (1 - 2 * np.abs(layer) if ridged else layer)
        weight += 0.55 ** k
    return out / weight


def cells(seed, count):
    """Periodic Voronoi: distance to the border and an id shade per cell."""
    random = np.random.default_rng(seed)
    y, x = (np.mgrid[0:SIZE, 0:SIZE] + 0.5) / SIZE
    first, second = np.full((SIZE, SIZE), 9.0), np.full((SIZE, SIZE), 9.0)
    shade = np.zeros((SIZE, SIZE))
    for i in range(count):
        for j in range(count):
            px, py, tone = (i + 0.5 + 0.8 * (random.random() - 0.5)) / count, (j + 0.5 + 0.8 * (random.random() - 0.5)) / count, random.random()
            dx, dy = (np.abs(x - px) + 0.5) % 1 - 0.5, (np.abs(y - py) + 0.5) % 1 - 0.5
            d = np.hypot(dx, dy) * count
            near = d < first
            second = np.where(near, first, np.minimum(second, d))
            first, shade = np.where(near, d, first), np.where(near, tone, shade)
    return np.clip(second - first, 0, 1), shade


def ramp(field, low, high):
    t = np.clip((field - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def paint(base, *layers):
    out = over_paint(np.zeros((SIZE, SIZE, 3)), base, np.ones((SIZE, SIZE)))
    for color, weight in layers:
        out = over_paint(out, color, weight)
    return out


def over_paint(base, color, weight):
    weight = np.clip(weight, 0, 1)[..., None]
    return base * (1 - weight) + np.array([int(color[i:i + 2], 16) for i in (1, 3, 5)], float) * weight


def rock(seed):
    broad, grain = tile_noise(seed, 3, 4), tile_noise(seed + 1, 8, 6, ridged=True)
    border, _ = cells(seed + 2, 4)
    crack = ramp(border + 0.10 * grain, 0.10, 0.0)
    relief = 0.55 + 0.22 * grain + 0.10 * broad - 0.35 * crack
    return paint("#68625A", ("#45413C", 0.8 * ramp(broad, -0.2, 0.7)), ("#8A8275", 0.7 * ramp(grain, 0.25, 0.8)),
                 ("#565B3E", 0.55 * ramp(tile_noise(seed + 3, 5), 0.20, 0.55)), ("#23211F", 0.85 * crack)), relief


def masonry(seed):
    """Coursed ashlar: rows of blocks of different lengths, dark joints."""
    random = np.random.default_rng(seed)
    y, x = np.mgrid[0:SIZE, 0:SIZE] / SIZE
    rows, joint, tone = 8, np.zeros((SIZE, SIZE)), np.zeros((SIZE, SIZE))
    wobble = 0.004 * tile_noise(seed + 1, 12, 3)
    v = ((y + wobble) % 1) * rows
    for r in range(rows):
        inside = v.astype(int) == r
        cuts = np.sort((np.arange(4) + 0.5 * random.random(4)) / 4 + random.random()) % 1
        cuts.sort()
        for a, b in zip(cuts, np.append(cuts[1:], cuts[0] + 1)):
            u = (x + wobble - a) % 1
            block = inside & (u < b - a)
            edge = np.minimum(np.minimum(u, b - a - u) * SIZE, np.minimum(v - r, r + 1 - v) / rows * SIZE)
            joint = np.where(block, edge, joint)
            tone = np.where(block, random.random(), tone)
    grain, broad = tile_noise(seed + 2, 10, 5), tile_noise(seed + 3, 3, 4)
    gap = ramp(joint, 4.0, 1.0)
    relief = 0.62 + 0.10 * grain + 0.10 * (tone - 0.5) - 0.45 * gap
    return paint("#736B5E", ("#4E4941", 0.9 * tone), ("#8D8472", 0.6 * ramp(grain, 0.1, 0.8)),
                 ("#3A372F", 0.65 * ramp(broad, 0.0, 0.7)), ("#4B5236", 0.5 * ramp(broad + 0.6 * grain, 0.35, 0.8)),
                 ("#1F1D1A", 0.9 * gap)), relief


def gravel(seed):
    """Wet shingle: two sizes of pebbles in dark mud."""
    big, a = cells(seed, 11)
    small, b = cells(seed + 1, 26)
    broad = tile_noise(seed + 2, 3, 4)
    top = ramp(big, 0.12, 0.45) * (a > 0.45)
    low = ramp(small, 0.10, 0.45)
    shade = np.where(top > 0.2, a, b)
    body = np.maximum(top, 0.7 * low)
    return paint("#2F2A23", ("#6E6556", body), ("#4A453D", body * ramp(shade, 0.55, 0.95)), ("#8B8272", body * ramp(shade, 0.35, 0.0) * 0.8),
                 ("#2B2720", 0.55 * ramp(broad, 0.05, 0.7))), 0.20 + 0.45 * top + 0.25 * low


def turf(seed):
    broad, blades = tile_noise(seed, 4, 4), tile_noise(seed + 1, 20, 4, stretch=(1, 2))
    return paint("#454B31", ("#2E3524", 0.9 * ramp(blades, -0.1, 0.6)), ("#6B6642", 0.6 * ramp(broad, 0.1, 0.7)),
                 ("#4A3E2E", 0.8 * ramp(tile_noise(seed + 2, 5), 0.35, 0.65))), 0.5 + 0.30 * blades


def road(seed):
    """Worn setts of the carriageway, muddy where the wheels pass."""
    joint, tone = cells(seed, 14)
    broad, grain = tile_noise(seed + 1, 3, 4), tile_noise(seed + 2, 12, 4)
    gap = ramp(joint, 0.18, 0.03)
    return paint("#5E574B", ("#433F38", 0.8 * tone), ("#7A7160", 0.5 * ramp(grain, 0.1, 0.7)), ("#3B3226", 0.75 * ramp(broad, 0.0, 0.6)),
                 ("#211E1A", 0.8 * gap)), 0.6 + 0.08 * grain - 0.40 * gap


def bark(seed):
    fibre = tile_noise(seed, 4, 5, ridged=True, stretch=(1, 6))
    return paint("#4A4034", ("#2A241D", 0.9 * ramp(fibre, 0.0, -0.6)), ("#6B5F4E", 0.7 * ramp(fibre, 0.3, 0.8))), 0.5 + 0.4 * fibre


def leaves(seed):
    clump, fine = tile_noise(seed, 9, 4), tile_noise(seed + 1, 34, 3)
    return paint("#37432B", ("#1E2719", 0.95 * ramp(clump + 0.5 * fine, 0.1, -0.6)), ("#56603A", 0.7 * ramp(clump + 0.6 * fine, 0.15, 0.8))), 0.5 + 0.25 * clump + 0.2 * fine


def rows_of(count, across, seed, wobble=0.0):
    """Offset rows of rectangles: distance to the joint (pixels) and a tone each."""
    random = np.random.default_rng(seed)
    y, x = np.mgrid[0:SIZE, 0:SIZE] / SIZE
    v = ((y + wobble) % 1) * count
    row = v.astype(int) % count
    u = (x + wobble + row * 0.5 / across) % 1 * across
    column = u.astype(int) % across
    joint = np.minimum(np.minimum(u % 1, 1 - u % 1) / across, np.minimum(v % 1, 1 - v % 1) / count) * SIZE
    return joint, random.random((count, across))[row, column], v % 1


def plaster(seed):
    """Painted render of a lived-in house: rain marks and faded patches, no holes."""
    broad, grain = tile_noise(seed, 4, 5), tile_noise(seed + 1, 20, 4)
    drips = tile_noise(seed + 2, 4, 4, stretch=(1, 9))
    return paint("#A79D8B", ("#8A8070", 0.55 * ramp(broad, -0.05, -0.7)), ("#766C5E", 0.45 * ramp(drips, 0.18, 0.75)),
                 ("#BDB4A1", 0.5 * ramp(grain, 0.1, 0.7))), 0.5 + 0.0015 * grain


def tiles(seed):
    """Clay roof tiles, laid straight, faded one by one; a little moss."""
    joint, tone, lap = rows_of(20, 20, seed)
    broad, grain = tile_noise(seed + 1, 4, 5), tile_noise(seed + 2, 20, 3)
    gap = ramp(joint, 2.2, 0.8)
    return paint("#7E4E3B", ("#623C2F", 0.8 * ramp(tone, 0.45, 1.0)), ("#93634B", 0.6 * ramp(tone, 0.35, 0.0)), ("#4A433C", 0.45 * ramp(broad, 0.1, 0.8)),
                 ("#59603C", 0.35 * ramp(broad + 0.5 * grain, 0.45, 0.9)), ("#33241E", 0.7 * gap)), 0.45 + 0.09 * lap - 0.05 * gap


def concrete(seed):
    """Paving in service: even cast slabs, straight joints, tyre and rain marks."""
    joint, tone, _ = rows_of(6, 6, seed)
    broad, grain = tile_noise(seed + 1, 4, 5), tile_noise(seed + 2, 32, 4)
    gap = ramp(joint, 2.4, 1.0)
    return paint("#77756E", ("#696760", 0.8 * tone), ("#878479", 0.4 * ramp(grain, 0.1, 0.7)), ("#57554F", 0.55 * ramp(broad, 0.10, 0.75)),
                 ("#3A3935", 0.75 * gap)), 0.5 + 0.002 * grain - 0.03 * gap


def poured(seed):
    """Cast concrete: smooth, level pour lines, rain marks running down."""
    y = np.mgrid[0:SIZE, 0:SIZE][0] / SIZE * 12
    broad, grain = tile_noise(seed + 1, 4, 5), tile_noise(seed + 2, 40, 3)
    drips = tile_noise(seed + 3, 3, 4, stretch=(1, 14))
    line = ramp(np.minimum(y % 1, 1 - y % 1) * SIZE / 12, 1.6, 0.6)
    tone = np.random.default_rng(seed).random(12)[y.astype(int)]
    return paint("#85837B", ("#7B7972", 0.5 * tone), ("#929086", 0.4 * ramp(grain, 0.1, 0.7)), ("#6A675F", 0.45 * ramp(broad, 0.15, 0.8)),
                 ("#5F5C55", 0.45 * ramp(drips, 0.15, 0.75)), ("#55534D", 0.45 * line)), np.full((SIZE, SIZE), 0.5)


def earth(seed):
    """Rolled earth and fine grit: soft patches, no stones big enough to count."""
    broad, soft, grit = tile_noise(seed, 3, 4), tile_noise(seed + 1, 12, 4), tile_noise(seed + 2, 70, 2)
    return paint("#75695A", ("#5E5345", 0.6 * ramp(soft, 0.0, 0.7)), ("#8A7E6C", 0.5 * ramp(grit, 0.1, 0.7)), ("#52483C", 0.5 * ramp(broad, 0.1, 0.7))), 0.5 + 0.02 * soft + 0.02 * grit


def heap(seed):
    """Coal heap: loose broken lumps of every size, a few shiny faces."""
    lumps, fine, broad = tile_noise(seed, 18, 5, ridged=True), tile_noise(seed + 1, 60, 3), tile_noise(seed + 2, 5, 4)
    return paint("#4A4A4C", ("#2C2C2E", 0.8 * ramp(lumps, 0.1, -0.5)), ("#77777A", 0.6 * ramp(fine, 0.2, 0.8)), ("#38383A", 0.5 * ramp(broad, 0.0, 0.7))), 0.5 + 0.10 * lumps + 0.03 * fine


def asphalt(seed):
    """Sound blacktop: fine aggregate, slightly polished and faded by traffic."""
    broad, grain = tile_noise(seed + 1, 3, 4), tile_noise(seed + 2, 64, 3)
    return paint("#3D3D3C", ("#4C4C4A", 0.6 * ramp(grain, 0.1, 0.8)), ("#313130", 0.5 * ramp(broad, 0.0, -0.7)), ("#4A4946", 0.4 * ramp(broad, 0.2, 0.8))), 0.5 + 0.004 * grain


def metal(seed):
    """Painted sheet cladding: standing seams, dust, a few rain marks."""
    grain, drips = tile_noise(seed + 1, 24, 4), tile_noise(seed + 2, 5, 4, stretch=(1, 9))
    joint, tone, _ = rows_of(2, 12, seed + 3)
    seam = ramp(joint, 2.0, 0.8)
    return paint("#8C8E8C", ("#7C7E7D", 0.6 * tone), ("#9C9E9A", 0.4 * ramp(grain, 0.2, 0.8)), ("#6C675F", 0.35 * ramp(drips, 0.20, 0.75)),
                 ("#4A4B4A", 0.65 * seam)), 0.5 - 0.03 * seam


def paintwork(seed):
    """Seamless industrial paint: faded, a little salt and dust, faint runs."""
    broad, grain = tile_noise(seed, 5, 4), tile_noise(seed + 1, 28, 4)
    drips = tile_noise(seed + 2, 6, 4, stretch=(1, 9))
    return paint("#8C8E8C", ("#7D7F7D", 0.6 * ramp(broad, 0.0, -0.7)), ("#9B9D99", 0.4 * ramp(grain, 0.2, 0.8)), ("#6F665B", 0.30 * ramp(drips, 0.22, 0.75))), 0.5 + 0.0008 * grain


def galvanized(seed):
    """Hot-dip galvanized iron: crystalline zinc spangle, matt grey, hardly any rust."""
    border, tone = cells(seed, 26)
    broad = tile_noise(seed + 1, 4, 4)
    return paint("#8B9194", ("#7F868A", 0.6 * tone), ("#979DA0", 0.5 * ramp(tone, 0.3, 0.0)), ("#6B6F70", 0.45 * ramp(broad, 0.1, 0.8))), np.full((SIZE, SIZE), 0.5)


def hull(seed):
    """Working hull: sound paint with salt, rust weeping from the fittings."""
    color, relief = paintwork(seed)
    runs = tile_noise(seed + 5, 6, 4, stretch=(1, 10)) + 0.25 * tile_noise(seed + 6, 20, 3)
    return over_paint(color, "#6A4530", 0.65 * ramp(runs, 0.42, 0.80)), relief


def brick(seed):
    """Regular brickwork with pale joints."""
    joint, tone, _ = rows_of(30, 10, seed)
    broad = tile_noise(seed + 1, 4, 4)
    gap = ramp(joint, 2.0, 0.9)
    return paint("#7C4A3A", ("#5E382D", 0.9 * ramp(tone, 0.5, 1.0)), ("#93604B", 0.7 * ramp(tone, 0.35, 0.0)), ("#4B3A33", 0.45 * ramp(broad, 0.1, 0.8)),
                 ("#8C8375", 0.75 * gap)), 0.5 - 0.02 * gap


def lawn(seed):
    """Mown grass: even, with a few dry patches."""
    broad, blades = tile_noise(seed, 4, 4), tile_noise(seed + 1, 40, 3)
    return paint("#4A5434", ("#384128", 0.7 * ramp(blades, 0.0, 0.7)), ("#67663F", 0.55 * ramp(broad, 0.1, 0.8))), 0.5 + 0.018 * blades


def curtain(seed):
    """Glass facade: slim vertical mullions, panes that reflect a little differently."""
    random = np.random.default_rng(seed)
    y, x = np.mgrid[0:SIZE, 0:SIZE] / SIZE
    u, v = x * 32, y * 16
    tone = random.random((16, 32))[v.astype(int), u.astype(int)]
    mullion = ramp(np.minimum(u % 1, 1 - u % 1), 0.12, 0.05)
    floor = ramp(np.minimum(v % 1, 1 - v % 1), 0.05, 0.02)
    broad = tile_noise(seed + 2, 3, 4)
    return paint("#7F8588", ("#6C7275", 0.8 * tone), ("#8F9699", 0.6 * ramp(tone, 0.25, 0.0)), ("#646868", 0.5 * ramp(broad, 0.0, 0.7)),
                 ("#54595C", 0.45 * floor), ("#4A4F52", 0.60 * mullion)), np.full((SIZE, SIZE), 0.5)


def planks(seed):
    joint, tone, _ = rows_of(14, 2, seed)
    fibre = tile_noise(seed + 1, 3, 5, stretch=(10, 1))
    gap = ramp(joint, 2.6, 0.9)
    return paint("#6E5B43", ("#4B3D2D", 0.8 * tone), ("#8A7558", 0.6 * ramp(fibre, 0.1, 0.7)), ("#3A2F23", 0.6 * ramp(fibre, -0.1, -0.7)), ("#191410", 0.9 * gap)), 0.5 + 0.004 * fibre - 0.03 * gap


def crop(seed):
    """Ripe field seen from above: dense ears, green and trampled patches."""
    broad, ears = tile_noise(seed, 5, 4), tile_noise(seed + 1, 44, 3, stretch=(1, 2))
    return paint("#6C6440", ("#4C452C", 0.8 * ramp(ears, 0.0, -0.6)), ("#857A4E", 0.7 * ramp(ears, 0.1, 0.7)), ("#525A34", 0.7 * ramp(broad, 0.0, 0.6))), 0.5 + 0.03 * ears


def apron(seed):
    """Aerodrome concrete: large square slabs in line, sealed joints, fuel and tyre stains."""
    random = np.random.default_rng(seed)
    y, x = np.mgrid[0:SIZE, 0:SIZE] / SIZE * 6
    tone = random.random((6, 6))[y.astype(int), x.astype(int)]
    joint = np.minimum(np.minimum(x % 1, 1 - x % 1), np.minimum(y % 1, 1 - y % 1)) * SIZE / 6
    broad, grain = tile_noise(seed + 1, 5, 4), tile_noise(seed + 2, 40, 3)
    return paint("#74736D", ("#676660", 0.7 * tone), ("#807E75", 0.4 * ramp(grain, 0.1, 0.7)), ("#4B4A46", 0.6 * ramp(broad, 0.30, 0.85)),
                 ("#33322F", 0.8 * ramp(joint, 1.8, 0.7))), np.full((SIZE, SIZE), 0.5)


RECIPES = {"rock": (rock, 3), "masonry": (masonry, 8), "gravel": (gravel, 14), "turf": (turf, 21), "road": (road, 30), "bark": (bark, 40),
           "leaves": (leaves, 50), "plaster": (plaster, 60), "tiles": (tiles, 70), "concrete": (concrete, 80), "asphalt": (asphalt, 92),
           "metal": (metal, 100), "paintwork": (paintwork, 130), "galvanized": (galvanized, 150), "hull": (hull, 160), "brick": (brick, 170), "lawn": (lawn, 180), "curtain": (curtain, 140), "planks": (planks, 110), "crop": (crop, 120), "apron": (apron, 190),
           "poured": (poured, 200), "earth": (earth, 210), "heap": (heap, 220)}


def save(path, field):
    """Written aside and renamed: several assets may ask for it at once."""
    FOLDER.mkdir(parents=True, exist_ok=True)
    draft = path.with_suffix(f".{os.getpid()}.png")
    Image.fromarray(np.clip(field, 0, 255).astype(np.uint8)).save(draft)
    try:
        os.replace(draft, path)
    except PermissionError:  # Windows: another asset wrote the same picture and is reading it
        draft.unlink()
        if not path.is_file():
            raise


def surface(name, scale, roughness=0.94, metallic=0.0, tint=None):
    """Material spec painted with one of the recipes; `scale` = repeats across the
    model, `tint` = paint colour (sRGB hex) that replaces the average one."""
    albedo, relief = FOLDER / f"{name}_albedo.png", FOLDER / f"{name}_relief.png"
    if not (albedo.is_file() and relief.is_file()):
        recipe, seed = RECIPES[name]
        color, height = recipe(seed)
        save(albedo, color)
        save(relief, height * 255)
    color = np.asarray(Image.open(albedo)).astype(float)
    if tint:
        paint_color = np.array([int(tint[i:i + 2], 16) for i in (1, 3, 5)], float)
        light = color.mean(2, keepdims=True)
        albedo = FOLDER / f"{name}_{tint[1:]}_albedo.png"
        if not albedo.is_file():
            # stains, rust and moss keep part of their own colour
            save(albedo, 0.72 * paint_color * light / light.mean() + 0.28 * color)
        color = np.asarray(Image.open(albedo)).astype(float)
    flat = color.reshape(-1, 3).mean(0)
    return {"color": "#" + "".join(f"{int(c):02X}" for c in flat), "roughness": roughness, "metallic": metallic,
            "maps": (albedo, relief), "projection": "triplanar", "scale": scale}


# What each paint of the asset scripts is made of: recipe, repeats, keeps its colour.
# Everything in service is sound: wear is dust, rain and fading, never damage.
DRESS = {
    "Grass": ("lawn", 2.5, False), "Park": ("leaves", 4.0, False), "Dirt": ("gravel", 2.5, True), "Gravel": ("gravel", 3.0, False),
    "Rock": ("rock", 3.0, False), "Track": ("road", 3.0, False), "Crop": ("crop", 2.5, False), "Pad": ("concrete", 4.5, False), "Quay": ("apron", 2.0, False), "Apron": ("apron", 1.8, False),
    "Concrete": ("poured", 1.6, True), "ConcreteDark": ("poured", 1.6, True), "Asphalt": ("asphalt", 2.5, False),
    "Stone": ("plaster", 2.0, True), "StoneWarm": ("plaster", 2.0, True), "Wall": ("plaster", 2.0, True),
    "Terracotta": ("tiles", 3.0, False), "TerracottaBrick": ("brick", 4.5, False), "Brick": ("brick", 4.5, True),
    "Deck": ("planks", 2.5, False), "Coal": ("heap", 2.0, True), "Hull": ("hull", 1.6, True), "Copper": ("metal", 2.0, True),
    **{k: ("curtain", 1.6, True) for k in ("GlassBlue", "GlassTeal", "Glass", "Obsidian")},
    **{k: ("galvanized", 6.0, True) for k in ("Steel", "Frame", "Cooler")},
    **{k: ("metal", 2.0, True) for k in ("Roof", "Panel", "Boiler", "Cladding")},
    **{k: ("paintwork", 2.0, True) for k in ("White", "Blue", "Red", "Green", "Ochre", "Orange", "Yellow", "Crane", "Tank", "GasPipe", "Safety", "Tower", "Nacelle")},
}
WEED = {"color": "#7F9148", "roughness": 0.95, "metallic": 0.0, "variation": ("#5E6A34", 0.7, 6)}


def dressed(materials, **swap):
    """Same materials with a detailed surface each; lights, windows and water stay as they are.

    `swap` = the `DRESS` entries that differ on this model."""
    rules = {**DRESS, **swap}
    out = {}
    for name, spec in materials.items():
        if name not in rules or "maps" in spec or "emissive" in spec:
            out[name] = spec
            continue
        recipe, scale, keep = rules[name]
        out[name] = surface(recipe, scale, max(spec["roughness"], 0.30 if recipe == "curtain" else 0.45), spec["metallic"], muted(spec["color"], *{"curtain": (0.55, 0.58), "plaster": (0.80, 0.62)}.get(recipe, (0.80, 0.66))) if keep else None)
    return {**out, "Weed": WEED}


def overgrow(m, level, count, size=0.020, keep_out=(), seed=1):
    """Tufts of grass at the foot of the walls and plinths that stand on `level`.

    Reads the wall edges from the mesh, so it works on any model; `keep_out` =
    drawn rectangles (roads, runways) that stay clear.
    """
    random = np.random.default_rng(seed)
    edges = []
    for material, part in m.parts.items():
        if material == "Weed":
            continue
        points, normals, idx = part["positions"], part["normals"], part["indices"]
        for t in range(0, len(idx), 3):
            # walls may start on the pad or be sunk through it
            low = [i for i in idx[t:t + 3] if points[i][1] < level + 0.004]
            if len(low) == 2 and max(points[i][1] for i in idx[t:t + 3]) > level + 0.005:
                (a, b), n = (points[i] for i in low), normals[low[0]]
                flat, run = math.hypot(n[0], n[2]), math.hypot(b[0] - a[0], b[2] - a[2])
                if flat > 0.7 and run > 0.008:
                    edges.append((run, a, b, (n[0] / flat, n[2] / flat)))
    if not edges:
        raise ValueError("overgrow: no wall stands on this level")
    weights = np.array([e[0] for e in edges])
    placed = tries = 0
    while placed < count and tries < count * 30:
        tries += 1
        _, a, b, n = edges[random.choice(len(edges), p=weights / weights.sum())]
        t, away = random.random(), size * (0.15 + 0.5 * random.random())
        x, z = a[0] + (b[0] - a[0]) * t + n[0] * away, a[2] + (b[2] - a[2]) * t + n[1] * away
        if max(abs(x), abs(z)) > 0.48 or any(abs(x - cx) < sx / 2 + size * 0.3 and abs(z - cz) < sz / 2 + size * 0.3 for cx, cz, sx, sz in keep_out):
            continue
        tuft(m, x, level, z, size * (0.6 + 0.8 * random.random()), random)
        placed += 1


def tuft(m, x, y, z, tall, random):
    """Five leaning blades, seen from both sides."""
    turn = random.random() * math.tau
    for k in range(5):
        a = turn + k * math.tau / 5
        dx, dz, lean = math.cos(a), math.sin(a), tall * (0.25 + 0.35 * random.random())
        w = tall * 0.13
        base = [(x + dx * w - dz * w * s, y, z + dz * w + dx * w * s) for s in (-1, 1)]
        tip = (x + dx * lean, y + tall * (0.7 + 0.5 * random.random()), z + dz * lean)
        # one triangle per side, both lit from above; `Model.tri` would wind them alike
        ids = [m.vertex("Weed", p, (dx * 0.4, 1.0, dz * 0.4)) for p in (*base, tip)]
        m.parts["Weed"]["indices"].extend((*ids, *reversed(ids)))


if __name__ == "__main__":
    for key in RECIPES:
        surface(key, 1)
