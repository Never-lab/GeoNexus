#!/usr/bin/env python3
"""Generate smooth, periodic source data for the ArtCraft globe material.

The image is height data, not a color texture. MaterialCraft converts it to the
final OpenGL normal map and authors the ocean albedo/roughness independently.
"""

from __future__ import annotations

import json
import math
import struct
import zlib
from pathlib import Path

SIZE = 512
OUT = Path(__file__).resolve().parents[1] / "assets" / "authoring" / "globe"


def write_gray_png(path: Path, pixels: bytes, size: int) -> None:
    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    rows = b"".join(b"\0" + pixels[y * size:(y + 1) * size] for y in range(size))
    path.write_bytes(
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", size, size, 8, 0, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(rows, 9))
        + chunk(b"IEND", b"")
    )


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    pixels = bytearray()
    waves = (
        (2, 1, 0.100, 0.35),
        (-3, 2, 0.050, 1.40),
        (5, -3, 0.025, 2.10),
    )
    for y in range(SIZE):
        v = y / SIZE
        for x in range(SIZE):
            u = x / SIZE
            height = 0.5
            for kx, ky, amplitude, phase in waves:
                angle = math.tau * (u * kx + v * ky) + phase
                height += amplitude * math.sin(angle)
            pixels.append(round(max(0.0, min(1.0, height)) * 255))
    path = OUT / "globe_wave_height.png"
    write_gray_png(path, bytes(pixels), SIZE)
    latitude_path = OUT / "globe_latitude.png"
    latitude = bytes(round(y * 255 / (SIZE - 1)) for y in range(SIZE) for _ in range(SIZE))
    write_gray_png(latitude_path, latitude, SIZE)
    common = {"size": [SIZE, SIZE], "channels": 1, "bitDepth": 8}
    metadata = {
        "height": {
            **common,
            "file": path.name,
            "colorSpace": "Non-Color height data",
            "periodic": True,
            "waves": [{"kx": kx, "ky": ky, "amplitude": amplitude, "phase": phase} for kx, ky, amplitude, phase in waves],
        },
        "latitude": {
            **common,
            "file": latitude_path.name,
            "colorSpace": "Non-Color UV coordinate",
            "row0": 0,
            "lastRow": 255,
        },
    }
    (OUT / "globe_texture_sources.json").write_text(json.dumps(metadata, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(metadata))


if __name__ == "__main__":
    main()
