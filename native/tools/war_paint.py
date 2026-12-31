"""Weathered military surfaces: camouflage, armour plate, ship plating, cloth.

`war_painted(materials, scheme)` gives every paint of a war model a tileable
picture (albedo + relief), projected on three axes by TextureCraft, plus mud,
rust runs and chipped edges. Pictures are generated under
`assets/authoring/_surfaces/`; delete them after changing a recipe.
Needs numpy and Pillow.
"""

import os

import numpy as np
from PIL import Image

from asset_kit import AUTHORING

SIZE = 512
FOLDER = AUTHORING / "_surfaces"
MUD, DUST, RUST, STEEL = "#5C4D39", "#8A7C61", "#6B4029", "#85847C"


def rgb(color):
    return np.array([int(color[i:i + 2], 16) for i in (1, 3, 5)], float)


def noise(seed, base, octaves=4, ridged=False, stretch=(1, 1)):
    """Periodic fractal noise, about -1 to 1. `stretch` = more cells along (y, x)."""
    random, out, total = np.random.default_rng(seed), np.zeros((SIZE, SIZE)), 0.0
    for k in range(octaves):
        grid = [min(SIZE, base * s * 2 ** k) for s in stretch]
        values = random.standard_normal(grid)
        (i, u), (j, v) = ((p.astype(int), (p % 1) ** 2 * (3 - 2 * (p % 1))) for p in (np.arange(SIZE) * c / SIZE for c in grid))
        i1, j1, u, v = (i + 1) % grid[0], (j + 1) % grid[1], u[:, None], v[None, :]
        layer = ((values[np.ix_(i, j)] * (1 - u) + values[np.ix_(i1, j)] * u) * (1 - v)
                 + (values[np.ix_(i, j1)] * (1 - u) + values[np.ix_(i1, j1)] * u) * v) / 1.6
        out += 0.55 ** k * (1 - 2 * np.abs(layer) if ridged else layer)
        total += 0.55 ** k
    return out / total


def ramp(field, low, high):
    t = np.clip((field - low) / (high - low), 0, 1)
    return t * t * (3 - 2 * t)


def over(base, color, weight):
    weight = np.clip(weight, 0, 1)[..., None]
    return base * (1 - weight) + rgb(color) * weight


def blotches(seed, colors, base=3):
    """Brushed camouflage: rounded patches with a soft spray edge."""
    out = np.tile(rgb(colors[0]), (SIZE, SIZE, 1))
    for k, color in enumerate(colors[1:]):
        out = over(out, color, ramp(noise(seed + 7 * k, base, 3), 0.10, 0.17))
    return out


def splinter(seed, colors, count=6):
    """Angular camouflage: straight-edged shards."""
    random = np.random.default_rng(seed)
    y, x = (np.mgrid[0:SIZE, 0:SIZE] + 0.5) / SIZE
    near, tone = np.full((SIZE, SIZE), 9.0), np.zeros((SIZE, SIZE), int)
    for i in range(count):
        for j in range(count):
            py, px = (i + random.random()) / count, (j + random.random()) / count
            dx, dy = (np.abs(x - px) + 0.5) % 1 - 0.5, (np.abs(y - py) + 0.5) % 1 - 0.5
            d, pick = np.abs(dx) + 1.6 * np.abs(dy), random.choice(len(colors), p=[0.5, *[0.5 / (len(colors) - 1)] * (len(colors) - 1)])
            tone, near = np.where(d < near, pick, tone), np.minimum(near, d)
    return np.array([rgb(c) for c in colors])[tone]


def panels(rows, across, seed, shift=0.37):
    """Riveted plates: joint and rivet masks, one tone per plate."""
    random = np.random.default_rng(seed)
    y, x = np.mgrid[0:SIZE, 0:SIZE] / SIZE
    v = y * rows
    row = v.astype(int)
    u = (x + row * shift / across) % 1 * across
    du, dv = np.minimum(u % 1, 1 - u % 1) / across * SIZE, np.minimum(v % 1, 1 - v % 1) / rows * SIZE
    along = np.where(du < dv, v % 1 * SIZE / rows, u % 1 * SIZE / across) % 16 - 8
    rivet = np.hypot(np.minimum(du, dv) - 6, along) < 1.6
    return ramp(np.minimum(du, dv), 1.8, 0.6), rivet, random.random((rows, across))[row, u.astype(int) % across]


def aged(color, seed, plates=None, dust=0.35, rust=0.35, chips=0.5, joints=0.70, shift=0.37):
    """Sun-faded, dusty and scratched paint over any colour picture."""
    broad, grain = noise(seed, 4, 5), noise(seed + 1, 28, 4)
    runs = noise(seed + 2, 5, 4, stretch=(1, 9)) + 0.2 * grain
    out, relief = color * (1 + 0.16 * broad + 0.12 * grain)[..., None], 0.5 + 0.004 * grain
    if plates:
        joint, rivet, tone = panels(*plates, seed + 3, shift)
        out *= (0.93 + 0.14 * tone)[..., None]
        out = over(over(out, "#1E1D1A", joints * joint), "#A09A88", 0.5 * joints * rivet)
        relief = relief - 0.04 * joint + 0.03 * rivet
    out = over(out, DUST, dust * ramp(broad + 0.5 * grain, 0.0, 0.8))
    out = over(out, "#2A2620", 0.45 * ramp(runs, 0.15, 0.75))
    out = over(out, RUST, rust * ramp(runs + 0.4 * broad, 0.35, 0.80))
    flakes = noise(seed + 5, 40, 3) + 0.7 * noise(seed + 6, 6, 3)
    out = over(out, "#2C2723", chips * ramp(flakes, 0.62, 0.70))
    return over(out, STEEL, chips * ramp(flakes, 0.76, 0.84)), relief


def track(seed):
    """Steel links packed with dry mud."""
    y = np.mgrid[0:SIZE, 0:SIZE][0] / SIZE * 26 % 1
    gap, grain, broad = ramp(np.abs(y - 0.5), 0.30, 0.42), noise(seed, 24, 4), noise(seed + 1, 5, 4)
    out = np.tile(rgb("#4B4842"), (SIZE, SIZE, 1)) * (1 + 0.25 * grain)[..., None]
    out = over(out, STEEL, 0.55 * ramp(np.abs(y - 0.5), 0.16, 0.05) * ramp(grain, -0.2, 0.5))
    out = over(over(out, "#171614", 0.85 * gap), RUST, 0.40 * ramp(broad, 0.0, 0.6))
    return over(out, "#6A5A42", 0.75 * ramp(broad + 0.5 * grain, 0.05, 0.6)), 0.5 - 0.05 * gap


def cloth(color, seed, dust=0.45):
    weave, folds, broad = noise(seed, 90, 2), noise(seed + 1, 7, 3, ridged=True), noise(seed + 2, 4, 4)
    out = color * (1 + 0.16 * weave + 0.22 * folds + 0.10 * broad)[..., None]
    return over(over(out, DUST, dust * ramp(broad, 0.05, 0.8)), "#2A251D", 0.45 * ramp(noise(seed + 3, 6), 0.25, 0.8)), 0.5 + 0.01 * folds


def deck(color, seed):
    """Non-skid coating: tyre lanes, patches, oil and rust."""
    broad, grain = noise(seed, 5, 4), noise(seed + 1, 60, 3)
    joint, _, tone = panels(4, 4, seed + 2)
    out = color * (0.90 + 0.18 * tone + 0.16 * grain)[..., None]
    out = over(out, "#77736A", 0.45 * ramp(noise(seed + 3, 8, 4, stretch=(1, 4)), 0.15, 0.8))
    out = over(over(out, "#1C1B19", 0.6 * ramp(broad, 0.25, 0.8)), RUST, 0.35 * ramp(-broad, 0.35, 0.85))
    return over(out, "#1E1E1C", 0.6 * joint), 0.5 + 0.004 * grain


# Paint schemes: soft patches for the player's side, hard shards for the enemy.
CAMO = {
    "armor": lambda s: blotches(s, ("#77754D", "#5B4631", "#414A31")),
    "armor_enemy": lambda s: splinter(s, ("#686A62", "#4F3B2F", "#33363A")),
    "air": lambda s: blotches(s, ("#78817F", "#556166"), 2),
    "air_enemy": lambda s: splinter(s, ("#5C6163", "#3C4145", "#5F5344"), 5),
    "cloth": lambda s: blotches(s, ("#767250", "#4C4A34", "#5F4D37"), 7),
    "cloth_enemy": lambda s: splinter(s, ("#5E625D", "#3B3E3D", "#4D4135"), 13),
}
plain = lambda color: np.tile(rgb(color), (SIZE, SIZE, 1))
RECIPES = {
    "armor": lambda: aged(CAMO["armor"](11), 12, (3, 4)),
    "armor_enemy": lambda: aged(CAMO["armor_enemy"](21), 22, (3, 4), rust=0.5, chips=0.65),
    "air": lambda: aged(CAMO["air"](31), 32, (4, 5), dust=0.15, rust=0.10, chips=0.22, joints=0.30, shift=0),
    "air_enemy": lambda: aged(CAMO["air_enemy"](41), 42, (4, 5), dust=0.15, rust=0.12, chips=0.30, joints=0.30, shift=0),
    "cloth": lambda: cloth(CAMO["cloth"](51), 52),
    "cloth_enemy": lambda: cloth(CAMO["cloth_enemy"](61), 62, 0.30),
    "canvas": lambda: cloth(plain("#5B563C"), 71),
    "canvas_enemy": lambda: cloth(plain("#45473F"), 81, 0.35),
    "track": lambda: track(91),
    "gunmetal": lambda: aged(plain("#3A3B39"), 101, dust=0.25, rust=0.30, chips=0.45),
    "ship": lambda: aged(plain("#7E878B"), 111, (6, 5), dust=0.12, rust=0.75, chips=0.35, joints=0.40, shift=0),
    "superstructure": lambda: aged(plain("#8C9496"), 121, (6, 6), dust=0.12, rust=0.50, chips=0.25, joints=0.40, shift=0),
    "antifouling": lambda: aged(plain("#6E3029"), 131, (4, 5), dust=0.25, rust=0.45, chips=0.35),
    "flightdeck": lambda: deck(plain("#4C5052"), 141),
    "marking": lambda: aged(plain("#E2DFD6"), 151, dust=0.30, rust=0.18, chips=0.55),
}
# Material of the asset scripts -> (recipe, repeats across the model, roughness, metallic).
SHIP = {"Hull": ("ship", 2.0, 0.72, 0.15), "Boot": ("antifouling", 2.0, 0.85, 0.0), "Island": ("superstructure", 3.0, 0.70, 0.15),
        "Deck": ("flightdeck", 2.0, 0.92, 0.0), "Jet": ("air", 6.0, 0.60, 0.15)}


def schemes(side):
    armor, air, wear, vest = (f"{name}{side}" for name in ("armor", "air", "cloth", "canvas"))
    return {
        "Armor": (armor, 1.15, 0.82, 0.10), "Track": ("track", 1.0, 0.90, 0.20), "Wheel": (armor, 2.0, 0.85, 0.10),
        "Body": (air, 1.0, 0.62, 0.15), "Wing": (air, 1.0, 0.64, 0.15), "Uniform": (wear, 1.6, 0.95, 0.0), "Vest": (vest, 2.0, 0.92, 0.0),
        "Dark": ("gunmetal", 2.0, 0.62, 0.35), "Missile": ("gunmetal", 2.0, 0.70, 0.10), "IdPanel": ("marking", 1.6, 0.75, 0.05), **SHIP}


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


def surface(recipe, scale, roughness, metallic):
    albedo, relief = FOLDER / f"war_{recipe}_albedo.png", FOLDER / f"war_{recipe}_relief.png"
    if not (albedo.is_file() and relief.is_file()):
        color, height = RECIPES[recipe]()
        save(albedo, color)
        save(relief, height * 255)
    mean = np.asarray(Image.open(albedo)).reshape(-1, 3).mean(0)
    return {"color": "#" + "".join(f"{int(c):02X}" for c in mean), "roughness": roughness, "metallic": metallic,
            "maps": (albedo, relief), "projection": "triplanar", "scale": scale}


def wear(name):
    """Layers over the picture: contact dirt, rust runs, mud from the ground up, bare edges."""
    layers = [("Cavities", "#15130F", 0.95, "dirt_cavities", 0.75)]
    if name in ("Armor", "Wheel", "Track"):
        return layers + [("Streaks", RUST, 0.92, "dirt_streaks", 0.35), ("Worn", STEEL, 0.45, "edge_wear", 0.45), ("Mud", MUD, 0.97, (0.31, 0.44), 0.25 if name == "Track" else 0.60)]
    if name in ("Uniform", "Vest"):
        return layers + [("Worn", "#8E866C", 0.95, "edge_wear", 0.25), ("Mud", MUD, 0.97, (0.0, 0.30), 0.80)]
    if name in SHIP and name != "Deck":
        return layers + [("Streaks", RUST, 0.92, "dirt_streaks", 0.55), ("Worn", STEEL, 0.55, "edge_wear", 0.25)]
    return layers + [("Streaks", "#2B2620", 0.92, "dirt_streaks", 0.40), ("Worn", STEEL, 0.45, "edge_wear", 0.35)]


def war_painted(materials, enemy=False):
    """Same materials with a weathered picture each; glass and flames stay as they are."""
    paints = schemes("_enemy" if enemy else "")
    return {name: spec if name not in paints or "emissive" in spec else surface(*paints[name]) | {"wear": wear(name)}
            for name, spec in materials.items()}


def swatches(path):
    """Contact sheet of every recipe, to judge the colours before painting a model."""
    sheet = Image.new("RGB", (5 * 300, 3 * 300))
    for k, name in enumerate(RECIPES):
        surface(name, 1, 1, 0)
        sheet.paste(Image.open(FOLDER / f"war_{name}_albedo.png").resize((296, 296)), (k % 5 * 300, k // 5 * 300))
    sheet.save(path)


if __name__ == "__main__":
    swatches(FOLDER / "war_swatches.png")
