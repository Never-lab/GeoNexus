#!/usr/bin/env python3
"""Validate authored globe texture dimensions, color data and seam continuity."""

from __future__ import annotations

import json
import math
from pathlib import Path

from PIL import Image, ImageStat

NATIVE = Path(__file__).resolve().parents[1]
ART = NATIVE / "assets" / "authoring" / "globe" / "artcraft"
BLUE_MARBLE = NATIVE / "src" / "assets" / "earth" / "world.topo.bathy.200401.3x5400x2700.png"


def max_seam_delta(image: Image.Image, vertical: bool = True) -> int:
    rgb = image.convert("RGB")
    width, height = rgb.size
    outer = range(height) if vertical else range(width)
    worst = 0
    for index in outer:
        a = rgb.getpixel((0, index)) if vertical else rgb.getpixel((index, 0))
        b = rgb.getpixel((width - 1, index)) if vertical else rgb.getpixel((index, height - 1))
        worst = max(worst, *(abs(x - y) for x, y in zip(a, b)))
    return worst


def main() -> None:
    checks = []

    def check(name: str, passed: bool, detail) -> None:
        checks.append({"name": name, "pass": bool(passed), "detail": detail})

    expected = {
        "globe_ocean_baseColor.png": (2048, 1024),
        "globe_ocean_roughness.png": (2048, 1024),
        "globe_ocean_ambientOcclusion.png": (2048, 1024),
        "normal.png": (512, 512),
    }
    for filename, size in expected.items():
        path = ART / filename
        with Image.open(path) as image:
            check(f"{filename} dimensions", image.size == size, list(image.size))
            check(f"{filename} 8-bit channels", image.mode in {"L", "RGB", "RGBA"}, image.mode)
            if filename == "globe_ocean_baseColor.png":
                delta = max_seam_delta(image)
                check("baseColor antimeridian seam", delta <= 2, {"maxChannelDelta": delta})
            if filename == "globe_ocean_roughness.png":
                extrema = ImageStat.Stat(image).extrema
                check("roughness uniform", all(lo == hi for lo, hi in extrema), extrema)
            if filename == "globe_ocean_ambientOcclusion.png":
                extrema = ImageStat.Stat(image).extrema
                check("neutral ambient occlusion", all(lo == hi == 255 for lo, hi in extrema), extrema)
            if filename == "normal.png":
                rgb = image.convert("RGB")
                extrema = ImageStat.Stat(rgb).extrema
                xy_range = max(hi - lo for lo, hi in extrema[:2])
                check("normal map keeps subtle wave variation", xy_range >= 8, {"maxXYRange": xy_range})
                min_z = 1.0
                max_length_error = 0.0
                for y in range(0, rgb.height, 4):
                    for x in range(0, rgb.width, 4):
                        nx, ny, nz = ((channel / 255.0) * 2.0 - 1.0 for channel in rgb.getpixel((x, y)))
                        length = math.sqrt(nx * nx + ny * ny + nz * nz)
                        max_length_error = max(max_length_error, abs(length - 1.0))
                        min_z = min(min_z, nz)
                check("OpenGL normals face outward", min_z > 0.80, {"minZ": round(min_z, 5)})
                check("normal vectors are unit length", max_length_error < 0.04, {"maxLengthError": round(max_length_error, 5)})
                delta = max_seam_delta(rgb)
                check("normal antimeridian seam", delta <= 12, {"maxChannelDelta": delta})

    with Image.open(BLUE_MARBLE) as image:
        check("Blue Marble dimensions", image.size == (5400, 2700), list(image.size))
        check("Blue Marble color channels", image.mode in {"RGB", "RGBA"}, image.mode)

    report = {
        "passed": sum(item["pass"] for item in checks),
        "failed": sum(not item["pass"] for item in checks),
        "checks": checks,
    }
    print(json.dumps(report, indent=2))
    if report["failed"]:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
