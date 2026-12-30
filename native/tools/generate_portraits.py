"""Render the 103 fictional politician portraits in assets/portraits_hd/.

Faces come from the numbers in PEOPLE, drawn by the Rust renderer in
tools/portrait_studio and repainted there as oil on canvas: no photos, no 3D assets, no AI models. Nobody here is
modelled on, traced from or named after a real person. Keep it that way: do not
tune a preset towards the likeness of an actual politician.

    python tools/generate_portraits.py                      # rewrite them all
    python tools/generate_portraits.py --out DIR            # preview elsewhere
    python tools/generate_portraits.py --only it_premier --size 1024 --out DIR
    python tools/generate_portraits.py --clean --out DIR    # without the oil finish
"""

import argparse
import colorsys
import random
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image

STUDIO = Path(__file__).resolve().parent / "portrait_studio"
PORTRAITS = Path(__file__).resolve().parent.parent / "assets" / "portraits_hd"

SKIN = {
    "fair": "#dfb59a",
    "light": "#d3a283",
    "olive": "#bd8a66",
    "tan": "#a67350",
    "brown": "#80543a",
    "deep": "#5b3a2a",
}
HAIR = {
    "black": "#1d1b1e",
    "dark": "#2c2320",
    "brown": "#453529",
    "auburn": "#573829",
    "sand": "#7d6a50",
    "blond": "#a08c68",
    "grey": "#77736e",
    "silver": "#a29f9b",
    "white": "#c4c0b9",
}
CLOTH = {
    "navy": "#22304a",
    "slate": "#363f4b",
    "charcoal": "#272b32",
    "wine": "#582b36",
    "forest": "#27433d",
    "steel": "#4b6277",
    "sand": "#8d7c5f",
    "violet": "#4a4160",
}
TIE = {
    "brass": "#b1955a",
    "steel": "#6484a0",
    "crimson": "#8f4044",
    "emerald": "#4c7a5b",
    "violet": "#71648a",
}
IRIS = {
    "brown": "#5a3a22", "dark": "#3a2416", "hazel": "#6b5230", "green": "#5c6b45",
    "blue": "#54718a", "grey": "#66727a",
}
BACKDROP = ("#34505f", "#42523f", "#5f4a30", "#5a3a33", "#345150")


def p(key, sex, age, skin, hair, style, outfit, cloth, tie="steel", **kw):
    return key, dict(
        sex=sex, age=age, skin=skin, hair=hair, style=style,
        outfit=outfit, cloth=cloth, tie=tie, **kw,
    )


# w: temple width (75 is average), jaw: jaw width (64), long: extra face length
# in mm, lid: "fold" for a low eyelid crease, brow: thickness (8), nose: width
# (16.5), lip: fullness (1).
PEOPLE = dict([
    p("ar_president", "m", 58, "olive", "silver", "crew", "suit", "slate", "emerald", w=80, jaw=74, glasses="round"),
    p("bg_president", "m", 55, "light", "dark", "bald", "suit", "navy", "brass", beard="full", w=77, brow=9),
    p("bo_president", "m", 52, "tan", "black", "slick", "suit", "forest", "brass", beard="goatee", w=82, jaw=74, nose=19),
    p("br_president", "m", 59, "brown", "black", "curly", "suit", "slate", "emerald", w=77, nose=20, lip=1.25),
    p("by_president", "m", 60, "fair", "sand", "part", "suit", "forest", "steel", w=72, jaw=60, long=10, glasses="square"),
    p("cn_president", "m", 65, "light", "silver", "slick", "suit", "slate", "brass", w=74, jaw=60, long=8, lid="fold", glasses="square", eye=15),
    p("de_chancellor", "m", 64, "light", "grey", "wavy", "suit", "forest", "brass", beard="full", w=78, jaw=70),
    p("ec_president", "m", 56, "tan", "grey", "part", "suit", "navy", "crimson", beard="moustache", w=79, jaw=69, nose=19),
    p("es_pm", "m", 51, "olive", "dark", "bald", "suit", "charcoal", "violet", beard="stubble", w=80, jaw=72, glasses="round", brow=9),
    p("fr_president", "m", 49, "olive", "brown", "curly", "suit", "slate", "violet", beard="full", w=75, long=6),
    p("it_defense", "m", 57, "olive", "grey", "crew", "suit", "forest", "brass", beard="moustache", w=81, jaw=75),
    p("it_economy", "m", 61, "light", "white", "wavy", "suit", "slate", "violet", w=72, jaw=59, long=10, glasses="round"),
    p("it_energy", "f", 47, "light", "auburn", "pixie", "blazer", "forest", w=71, jaw=57),
    p("it_foreign", "m", 54, "olive", "dark", "receding", "suit", "navy", "emerald", beard="stubble", w=75, nose=17),
    p("it_health", "f", 55, "olive", "grey", "bob", "blazer", "steel", w=73, jaw=60, glasses="square"),
    p("it_intel", "m", 63, "light", "white", "buzz", "turtleneck", "charcoal", w=76, jaw=71, beard="goatee"),
    p("it_interior", "m", 50, "tan", "black", "slick", "suit", "charcoal", "crimson", w=79, jaw=74, brow=9),
    p("it_justice", "m", 66, "fair", "silver", "receding", "suit", "slate", "crimson", beard="full", w=74, long=6, glasses="round"),
    p("it_opp_avs", "m", 41, "olive", "brown", "wavy", "open", "forest", beard="stubble", w=71, jaw=58, long=6),
    p("it_opp_az", "f", 43, "fair", "sand", "bun", "blazer", "navy", w=69, jaw=54, glasses="round"),
    p("it_opp_m5s", "m", 53, "light", "grey", "crew", "suit", "steel", "brass", w=73, jaw=61, long=8),
    p("it_opposition", "f", 46, "olive", "black", "curlylong", "blazer", "wine", w=72, jaw=56, lip=1.2),
    p("it_premier", "f", 50, "olive", "black", "bob", "blazer", "steel", w=75, jaw=62, long=4, glasses="square", nose=16),
    p("it_res_fdi", "f", 52, "light", "brown", "bun", "pearls", "violet", w=70, jaw=56, long=6),
    p("it_res_lega", "m", 48, "light", "auburn", "part", "open", "navy", beard="full", w=80, jaw=72),
    p("it_res_pd", "m", 45, "tan", "black", "curly", "suit", "slate", "steel", w=72, jaw=60, glasses="square"),
    p("it_tech_energy", "f", 44, "light", "dark", "ponytail", "blazer", "slate", w=70, jaw=55, long=4),
    p("kg_president", "m", 54, "light", "grey", "crew", "suit", "forest", "steel", beard="goatee", w=83, jaw=74, lid="fold", eye=15),
    p("kz_president", "m", 62, "olive", "black", "receding", "suit", "navy", "brass", beard="moustache", w=80, jaw=68, lid="fold", eye=15),
    p("mil_m_1", "m", 58, "olive", "grey", "buzz", "uniform", "slate", w=79, jaw=76, brow=9),
    p("mil_m_2", "m", 52, "fair", "sand", "crew", "uniform", "forest", w=76, jaw=72, beard="moustache", brow=9),
    p("pl_pm", "m", 58, "fair", "brown", "receding", "suit", "slate", "crimson", beard="goatee", w=76, jaw=66, glasses="round"),
    p("pool_f_1", "f", 45, "fair", "black", "bangs", "blazer", "steel", w=73, jaw=55, lid="fold", eye=15),
    p("pool_f_2", "f", 61, "fair", "white", "pixie", "pearls", "navy", w=72, jaw=58, long=4),
    p("pool_f_3", "f", 42, "brown", "black", "long", "blazer", "forest", w=71, jaw=55, lip=1.2),
    p("pool_f_af_1", "f", 49, "deep", "black", "afro", "blazer", "sand", w=74, jaw=59, nose=19, lip=1.45),
    p("pool_f_af_2", "f", 37, "deep", "black", "bun", "pearls", "wine", w=72, jaw=56, nose=18.5, lip=1.4),
    p("pool_f_af_3", "f", 56, "brown", "dark", "pixie", "drape", "forest", w=75, jaw=61, nose=19, lip=1.35, glasses="round"),
    p("pool_f_ea_1", "f", 51, "light", "dark", "bun", "blazer", "slate", w=74, jaw=57, lid="fold", eye=15, glasses="round"),
    p("pool_f_ea_2", "f", 38, "fair", "black", "bob", "blazer", "wine", w=71, jaw=53, lid="fold", eye=15),
    p("pool_f_ea_3", "f", 46, "light", "black", "ponytail", "blazer", "navy", w=72, jaw=55, lid="fold", eye=15),
    p("pool_f_ea_4", "f", 60, "fair", "grey", "pixie", "pearls", "steel", w=74, jaw=58, lid="fold", eye=15, glasses="square"),
    p("pool_f_ea_5", "f", 42, "olive", "dark", "long", "blazer", "forest", w=73, jaw=56, lid="fold", eye=15),
    p("pool_f_eu_1", "f", 48, "fair", "blond", "ponytail", "blazer", "navy", w=71, jaw=57),
    p("pool_f_eu_2", "f", 57, "light", "silver", "bob", "blazer", "forest", w=74, jaw=62),
    p("pool_f_eu_3", "f", 44, "fair", "auburn", "curlylong", "blazer", "slate", w=70, jaw=55, glasses="round"),
    p("pool_f_eu_4", "f", 39, "light", "brown", "long", "blazer", "violet", w=69, jaw=53, long=5),
    p("pool_f_eu_5", "f", 53, "fair", "blond", "bun", "pearls", "wine", w=73, jaw=58, glasses="square"),
    p("pool_f_eu_6", "f", 36, "olive", "dark", "bangs", "blazer", "steel", w=70, jaw=54, lip=1.15),
    p("pool_f_eu_7", "f", 64, "light", "white", "bob", "pearls", "charcoal", w=75, jaw=61, long=4),
    p("pool_f_eu_8", "f", 45, "fair", "auburn", "pixie", "blazer", "navy", w=71, jaw=56, brow=7),
    p("pool_f_lat_1", "f", 46, "tan", "dark", "ponytail", "blazer", "wine", w=74, jaw=60, lip=1.25),
    p("pool_f_lat_2", "f", 38, "olive", "black", "curlylong", "blazer", "forest", w=72, jaw=57, lip=1.2),
    p("pool_f_lat_3", "f", 55, "tan", "brown", "bob", "pearls", "navy", w=75, jaw=61, glasses="round"),
    p("pool_f_lat_4", "f", 43, "brown", "black", "bun", "blazer", "sand", w=73, jaw=58, nose=17.5, lip=1.3),
    p("pool_f_mena_1", "f", 44, "olive", "black", "long", "pearls", "forest", w=70, jaw=55, brow=6.5),
    p("pool_f_mena_2", "f", 52, "tan", "dark", "bun", "drape", "wine", w=73, jaw=58, brow=7.5),
    p("pool_f_mena_3", "f", 39, "olive", "brown", "bob", "blazer", "slate", w=71, jaw=56, glasses="square"),
    p("pool_f_mena_4", "f", 58, "tan", "grey", "pixie", "drape", "navy", w=74, jaw=60),
    p("pool_f_sa_1", "f", 53, "brown", "grey", "bun", "drape", "violet", w=72, jaw=57, lip=1.15),
    p("pool_f_sa_2", "f", 41, "brown", "black", "long", "drape", "wine", w=71, jaw=55, nose=17, lip=1.2),
    p("pool_f_sa_3", "f", 59, "tan", "silver", "bob", "drape", "forest", w=74, jaw=59, glasses="round"),
    p("pool_f_slav_1", "f", 41, "fair", "sand", "bangs", "blazer", "navy", w=72, jaw=57),
    p("pool_f_slav_2", "f", 50, "fair", "brown", "pixie", "blazer", "wine", w=73, jaw=60, glasses="square"),
    p("pool_f_slav_3", "f", 63, "light", "silver", "bun", "pearls", "steel", w=73, jaw=61),
    p("pool_f_slav_4", "f", 37, "fair", "blond", "long", "blazer", "slate", w=70, jaw=55),
    p("pool_f_slav_5", "f", 48, "light", "auburn", "bob", "pearls", "forest", w=72, jaw=58),
    p("pool_f_slav_6", "f", 56, "fair", "grey", "ponytail", "blazer", "charcoal", w=74, jaw=60, glasses="round"),
    p("pool_m_1", "m", 44, "olive", "dark", "part", "suit", "navy", "steel", beard="full", w=74, jaw=63),
    p("pool_m_2", "m", 52, "fair", "sand", "crew", "suit", "slate", "crimson", w=77, jaw=69),
    p("pool_m_3", "m", 56, "tan", "grey", "wavy", "suit", "charcoal", "brass", beard="goatee", w=75, nose=18),
    p("pool_m_4", "m", 49, "light", "black", "part", "suit", "slate", "violet", w=76, jaw=63, lid="fold", eye=15),
    p("pool_m_5", "m", 54, "deep", "black", "buzz", "suit", "navy", "brass", beard="goatee", w=79, jaw=71, nose=21, lip=1.45),
    p("pool_m_6", "m", 42, "olive", "brown", "slick", "suit", "forest", "steel", beard="stubble", w=74, jaw=64),
    p("pool_m_af_1", "m", 47, "deep", "black", "bald", "suit", "charcoal", "emerald", beard="full", w=80, jaw=73, nose=20, lip=1.4),
    p("pool_m_af_2", "m", 61, "brown", "grey", "crew", "suit", "slate", "brass", beard="moustache", w=78, jaw=69, nose=19.5, lip=1.35, glasses="round"),
    p("pool_m_ea_1", "m", 55, "light", "dark", "slick", "suit", "navy", "crimson", w=75, jaw=62, lid="fold", eye=15, glasses="square"),
    p("pool_m_ea_2", "m", 43, "fair", "black", "part", "open", "charcoal", w=74, jaw=60, lid="fold", eye=15),
    p("pool_m_ea_3", "m", 64, "olive", "silver", "receding", "suit", "forest", "brass", w=76, jaw=64, lid="fold", eye=15),
    p("pool_m_eu_1", "m", 46, "fair", "blond", "part", "suit", "navy", "steel", beard="stubble", w=76, jaw=67),
    p("pool_m_eu_2", "m", 63, "light", "white", "bald", "suit", "charcoal", "crimson", beard="moustache", w=79, jaw=72, glasses="round"),
    p("pool_m_eu_3", "m", 39, "olive", "brown", "wavy", "open", "slate", w=73, jaw=62, long=5),
    p("pool_m_eu_4", "m", 57, "fair", "auburn", "receding", "suit", "forest", "brass", beard="full", w=78, jaw=70, glasses="square"),
    p("pool_m_lat_1", "m", 45, "tan", "black", "wavy", "suit", "navy", "emerald", beard="stubble", w=77, jaw=68, nose=18),
    p("pool_m_lat_2", "m", 59, "olive", "silver", "slick", "suit", "wine", "brass", beard="moustache", w=79, jaw=71, glasses="round"),
    p("pool_m_lat_3", "m", 51, "brown", "dark", "curly", "open", "forest", beard="full", w=76, jaw=67, nose=18.5, lip=1.2),
    p("pool_m_mena_1", "m", 48, "olive", "black", "crew", "suit", "charcoal", "brass", beard="full", w=78, jaw=70, brow=9),
    p("pool_m_mena_2", "m", 62, "tan", "white", "receding", "suit", "navy", "crimson", beard="moustache", w=76, jaw=66, nose=18.5, glasses="square"),
    p("pool_m_mena_3", "m", 41, "tan", "dark", "part", "turtleneck", "slate", beard="goatee", w=75, jaw=65),
    p("pool_m_sa_1", "m", 60, "brown", "grey", "crew", "suit", "steel", "violet", beard="stubble", w=73, jaw=61, nose=18),
    p("pool_m_sa_2", "m", 47, "brown", "black", "wavy", "suit", "navy", "brass", beard="moustache", w=76, jaw=65, nose=18.5, glasses="round"),
    p("pool_m_slav_1", "m", 50, "fair", "sand", "buzz", "suit", "charcoal", "steel", w=80, jaw=73, brow=9),
    p("pool_m_slav_2", "m", 61, "light", "silver", "part", "suit", "navy", "crimson", beard="moustache", w=77, jaw=68, glasses="square"),
    p("pool_m_slav_3", "m", 43, "fair", "brown", "slick", "turtleneck", "forest", beard="stubble", w=75, jaw=66, long=4),
    p("py_president", "m", 50, "tan", "black", "crew", "suit", "steel", "crimson", beard="full", w=78, jaw=69),
    p("ro_president", "m", 53, "light", "black", "wavy", "suit", "wine", "steel", beard="moustache", w=74, jaw=63, long=4),
    p("ru_president", "m", 66, "light", "white", "wavy", "suit", "charcoal", "emerald", beard="full", w=82, jaw=76, long=4, glasses="square"),
    p("tm_president", "m", 57, "olive", "grey", "receding", "suit", "slate", "emerald", beard="full", w=77, jaw=66, lid="fold", eye=15),
    p("tr_president", "m", 62, "olive", "black", "curly", "suit", "forest", "crimson", w=74, jaw=62, long=9, glasses="round", nose=18),
    p("ua_president", "m", 46, "light", "auburn", "wavy", "suit", "wine", "steel", w=70, jaw=57, long=9, glasses="round"),
    p("uk_pm", "m", 57, "brown", "grey", "buzz", "suit", "navy", "violet", beard="goatee", w=77, jaw=67, nose=19, lip=1.2, glasses="square"),
    p("us_president", "m", 62, "tan", "dark", "crew", "suit", "charcoal", "steel", beard="stubble", w=78, jaw=70, long=5, nose=18),
    p("ve_president", "m", 55, "light", "silver", "receding", "suit", "slate", "violet", w=73, jaw=60, glasses="round"),
])


def mute(colour, sat, light=1.0):
    """The palette is drawn for flat art; real materials are duller."""
    rgb = [int(colour[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    h, s, v = colorsys.rgb_to_hsv(*rgb)
    return "#" + "".join(f"{round(min(1, c) * 255):02x}" for c in colorsys.hsv_to_rgb(h, s * sat, min(1, v * light)))


def options(key, d):
    """Turn a PEOPLE preset into the renderer's key=value options."""
    rng = random.Random(key)
    female = d["sex"] == "f"
    pale = d["skin"] in ("fair", "light")
    if d.get("lid") == "fold":
        iris = "dark"
    elif d["hair"] in ("blond", "sand", "auburn") or (pale and rng.random() < 0.45):
        iris = rng.choice(["blue", "grey", "green", "hazel"])
    else:
        iris = "dark" if d["skin"] in ("deep", "brown") else rng.choice(["brown", "brown", "hazel"])
    turn = rng.uniform(0.06, 0.30) * rng.choice([-1, 1])
    values = dict(
        seed=rng.randrange(1, 400),
        sex=d["sex"],
        age=d["age"],
        skull=(0.955 if female else 1.0) * (1 + (d.get("w", 75) - 75) / 75 * 0.6),
        jaw=(1.0 if female else 1.02) * (1 + (d.get("jaw", 57 if female else 65) - 64) / 64 * 0.65),
        chin=(0.86 if female else 1.0) + rng.uniform(-0.16, 0.20),
        long=d.get("long", 0) * 0.08 + rng.uniform(-0.35, 0.25) - (0.35 if female else 0),
        nose=(0.90 if female else 1.0) * d.get("nose", 16.5) / 16.5 * rng.uniform(0.90, 1.12),
        nose_long=rng.uniform(-0.40, 0.45) - (0.2 if female else 0),
        hump=rng.uniform(-0.40, 0.35) - (0.12 if female else 0),
        lip=d.get("lip", 1.0) * rng.uniform(0.74, 1.02) * (1.08 if female else 0.94),
        lid=d.get("lid", ""),
        eye_open=(0.88 if d.get("lid") == "fold" else 1.0) * rng.uniform(0.80, 1.00) - max(0, d["age"] - 50) * 0.006,
        tilt=rng.uniform(0.0, 0.07) + (0.05 if d.get("lid") == "fold" else 0),
        brow=d.get("brow", 8) / 8 * rng.uniform(0.85, 1.15),
        full=rng.uniform(-0.25, 0.55) + (0.2 if d.get("jaw", 0) >= 72 else 0),
        smile=rng.uniform(0.2, 1.7),
        yaw=turn,
        roll=rng.uniform(-0.045, 0.045),
        gaze=rng.choice([0.0, 0.0, 0.05, -0.05]),
        eye_gap=rng.uniform(-0.16, 0.20),
        brow_y=rng.uniform(-0.22, 0.20),
        mouth=rng.uniform(0.88, 1.10),
        cheek=rng.uniform(0.80, 1.18),
        style=d["style"],
        beard=d.get("beard", ""),
        outfit=d["outfit"],
        glasses=d.get("glasses", ""),
        skin=mute(SKIN[d["skin"]], 0.88 if pale else 0.74, {"fair": 0.93, "brown": 1.12, "deep": 1.2}.get(d["skin"], 1.0)),
        hair=HAIR[d["hair"]],
        cloth=mute(CLOTH[d["cloth"]], 0.95, 0.90),
        tie=mute(TIE[d["tie"]], 1.15, 0.90),
        iris=mute(IRIS[iris], 0.75),
        back=rng.choice(BACKDROP),
    )
    return [f"{k}={v}" for k, v in values.items()]


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--out", type=Path, default=PORTRAITS)
    ap.add_argument("--only", nargs="*", help="keys to render")
    ap.add_argument("--size", type=int, default=512)
    ap.add_argument("--ss", type=int, default=2, help="supersampling per axis")
    ap.add_argument("--clean", action="store_true", help="skip the oil finish")
    ap.add_argument("--threads", type=int, default=6, help="CPU threads in all")
    args = ap.parse_args()
    unknown = set(args.only or ()) - set(PEOPLE)
    if unknown:
        sys.exit(f"unknown portraits: {', '.join(sorted(unknown))}")

    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=STUDIO, check=True)
    exe = STUDIO / "target" / "release" / ("portrait-studio.exe" if sys.platform == "win32" else "portrait-studio")
    # Leave the machine usable while rendering.
    calm = {"creationflags": subprocess.BELOW_NORMAL_PRIORITY_CLASS} if sys.platform == "win32" else {}
    args.out.mkdir(parents=True, exist_ok=True)
    keys = args.only or list(PEOPLE)
    with tempfile.TemporaryDirectory() as tmp:
        # The brush pass is serial, so a few faces at once use the same threads better.
        jobs = max(1, min(3, args.threads // 2))

        def render(key):
            raw = Path(tmp) / f"{key}.ppm"
            size = [f"size={args.size}", f"ss={args.ss}", f"threads={args.threads // jobs}",
                    f"finish={'clean' if args.clean else 'oil'}"]
            subprocess.run([exe, raw, *size, *options(key, PEOPLE[key])], check=True, **calm)
            with Image.open(raw) as image:
                image.save(args.out / f"{key}.png", optimize=True)
            raw.unlink()
            print(key, flush=True)

        with ThreadPoolExecutor(jobs) as pool:
            list(pool.map(render, keys))
    print(f"{len(keys)} portraits written to {args.out}")


if __name__ == "__main__":
    main()
