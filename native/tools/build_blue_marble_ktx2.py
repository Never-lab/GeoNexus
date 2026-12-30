#!/usr/bin/env python3
"""Build the Blue Marble KTX2: full mip chain, BC7 blocks, zstd levels.

Offline asset step, run by hand when the source image changes. Needs numpy and
Pillow, plus a zstd compressor: the `zstandard` module, or the bsdtar shipped
with Windows 10/11 (`tar --format raw --zstd`). Nothing is downloaded.

    python native/tools/build_blue_marble_ktx2.py

The encoder uses BC7 mode 6 only (one subset, 7-bit endpoints plus p-bit, 4-bit
indices), a good fit for an opaque photo. Mips are box filtered in linear light.
"""

from __future__ import annotations

import os
import struct
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import numpy as np
from PIL import Image

NATIVE = Path(__file__).resolve().parents[1]
SOURCE = NATIVE / "src" / "assets" / "earth" / "world.topo.bathy.200401.3x5400x2700.png"
OUTPUT = NATIVE / "src" / "assets" / "earth" / "blue_marble_5400x2700_bc7.ktx2"

WEIGHTS = np.array([0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64])
VK_FORMAT_BC7_SRGB_BLOCK = 146
SUPERCOMPRESSION_ZSTD = 2


def to_linear(srgb: np.ndarray) -> np.ndarray:
    return np.where(srgb <= 0.04045, srgb / 12.92, ((srgb + 0.055) / 1.055) ** 2.4)


def to_srgb8(linear: np.ndarray) -> np.ndarray:
    srgb = np.where(linear <= 0.0031308, linear * 12.92, 1.055 * linear ** (1 / 2.4) - 0.055)
    return np.clip(np.rint(srgb * 255.0), 0, 255).astype(np.uint8)


def shrink_axis(image: np.ndarray, axis: int) -> np.ndarray:
    """Area average to max(1, n // 2) samples; odd sizes use fractional weights."""
    image = np.moveaxis(image, axis, 0)
    size = image.shape[0]
    if size == 1:
        return np.moveaxis(image, 0, axis)
    target = size // 2
    if size % 2 == 0:
        out = (image[0::2] + image[1::2]) * 0.5
    else:
        # Each output covers 2 + 1/target inputs: three taps.
        k = np.arange(target, dtype=np.float32).reshape(-1, *([1] * (image.ndim - 1)))
        out = (
            image[0:-1:2] * ((target - k) / size)
            + image[1::2] * (target / size)
            + image[2::2] * ((k + 1) / size)
        )
    return np.moveaxis(out.astype(np.float32), 0, axis)


def mip_chain(rgb: np.ndarray) -> list[np.ndarray]:
    levels = [rgb]
    linear = to_linear(rgb.astype(np.float32) / 255.0).astype(np.float32)
    while max(linear.shape[:2]) > 1:
        linear = shrink_axis(shrink_axis(linear, 0), 1)
        levels.append(to_srgb8(linear))
    return levels


def quantize(endpoint: np.ndarray) -> np.ndarray:
    """7-bit endpoint with the p-bit fixed to 1, so that alpha is exactly 255."""
    return np.clip(np.rint((endpoint - 1.0) / 2.0), 0, 127).astype(np.int32)


def palette(low: np.ndarray, high: np.ndarray) -> np.ndarray:
    a = (low * 2 + 1)[:, None, :]
    b = (high * 2 + 1)[:, None, :]
    w = WEIGHTS[None, :, None]
    return ((64 - w) * a + w * b + 32) >> 6


def pick_indices(pixels: np.ndarray, low: np.ndarray, high: np.ndarray):
    colors = palette(low, high).astype(np.float32)
    # |p - c|^2 without the constant |p|^2 term.
    score = (colors**2).sum(2)[:, None, :] - 2.0 * np.einsum("nic,nkc->nik", pixels, colors)
    index = score.argmin(2)
    error = np.take_along_axis(score, index[:, :, None], 2)[:, :, 0].sum(1)
    return index, error


def encode_blocks(pixels: np.ndarray) -> np.ndarray:
    """`pixels`: (n, 16, 3) float32 in 0..255. Returns (n, 16) bytes."""
    n = len(pixels)
    mean = pixels.mean(1, keepdims=True)
    centered = pixels - mean
    covariance = np.einsum("nic,nid->ncd", centered, centered)
    axis = np.linalg.eigh(covariance)[1][:, :, 2]
    t = np.einsum("nic,nc->ni", centered, axis)
    low = quantize(mean[:, 0] + axis * t.min(1, keepdims=True))
    high = quantize(mean[:, 0] + axis * t.max(1, keepdims=True))
    index, error = pick_indices(pixels, low, high)
    # Least-squares refinement of the endpoints for the chosen indices.
    for _ in range(3):
        w = WEIGHTS[index] / 64.0
        aa, bb, ab = ((1 - w) ** 2).sum(1), (w**2).sum(1), ((1 - w) * w).sum(1)
        det = aa * bb - ab * ab
        ok = det > 1e-6
        safe = np.where(ok, det, 1.0)[:, None]
        pa = np.einsum("ni,nic->nc", 1 - w, pixels)
        pb = np.einsum("ni,nic->nc", w, pixels)
        new_low = quantize((pa * bb[:, None] - pb * ab[:, None]) / safe)
        new_high = quantize((pb * aa[:, None] - pa * ab[:, None]) / safe)
        new_index, new_error = pick_indices(pixels, new_low, new_high)
        better = ok & (new_error < error)
        low[better], high[better] = new_low[better], new_high[better]
        index[better], error[better] = new_index[better], new_error[better]

    # The first index is stored on 3 bits: its top bit must be zero.
    swap = index[:, 0] >= 8
    low[swap], high[swap] = high[swap].copy(), low[swap].copy()
    index[swap] = 15 - index[swap]

    # Bit layout: mode (7), R0 R1 G0 G1 B0 B1 A0 A1 (7 each), P0 P1, indices.
    first = np.full(n, 1 << 6, dtype=np.uint64)
    shift = 7
    for channel in range(3):
        for endpoint in (low, high):
            first |= endpoint[:, channel].astype(np.uint64) << np.uint64(shift)
            shift += 7
    first |= np.uint64(127) << np.uint64(49)
    first |= np.uint64(127) << np.uint64(56)
    first |= np.uint64(1) << np.uint64(63)
    second = np.ones(n, dtype=np.uint64)
    second |= index[:, 0].astype(np.uint64) << np.uint64(1)
    for i in range(1, 16):
        second |= index[:, i].astype(np.uint64) << np.uint64(4 * i)
    return np.stack([first, second], 1).astype("<u8").view(np.uint8).reshape(n, 16)


def encode_level(rgb: np.ndarray) -> bytes:
    height, width = rgb.shape[:2]
    padded = np.pad(rgb, ((0, -height % 4), (0, -width % 4), (0, 0)), mode="edge")
    rows, cols = padded.shape[0] // 4, padded.shape[1] // 4
    blocks = padded.reshape(rows, 4, cols, 4, 3).swapaxes(1, 2).reshape(-1, 16, 3)
    chunks = [blocks[start : start + 32768] for start in range(0, len(blocks), 32768)]
    # numpy releases the GIL in the heavy steps: threads are enough.
    with ThreadPoolExecutor(4) as pool:
        out = pool.map(lambda chunk: encode_blocks(chunk.astype(np.float32)), chunks)
        return np.concatenate(list(out)).tobytes()


def decode_level(data: bytes, width: int, height: int) -> np.ndarray:
    """Mode 6 decoder, used to measure the error of what was written."""
    words = np.frombuffer(data, "<u8").reshape(-1, 2)
    first, second = words[:, 0], words[:, 1]
    assert ((first & np.uint64(127)) == 64).all(), "mode 6 only"
    ends = [((first >> np.uint64(7 + 7 * k)) & np.uint64(127)).astype(np.int32) for k in range(6)]
    colors = palette(np.stack(ends[0::2], 1), np.stack(ends[1::2], 1))
    index = np.stack(
        [(second >> np.uint64(1)) & np.uint64(7)]
        + [(second >> np.uint64(4 * i)) & np.uint64(15) for i in range(1, 16)],
        1,
    ).astype(np.int64)
    pixels = np.take_along_axis(colors, index[:, :, None], 1)
    rows, cols = (height + 3) // 4, (width + 3) // 4
    image = pixels.reshape(rows, cols, 4, 4, 3).swapaxes(1, 2).reshape(rows * 4, cols * 4, 3)
    return image[:height, :width].astype(np.uint8)


def zstd(data: bytes) -> bytes:
    try:
        import zstandard

        return zstandard.ZstdCompressor(level=19).compress(data)
    except ImportError:
        pass
    tar = Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32" / "tar.exe"
    with tempfile.TemporaryDirectory() as folder:
        (Path(folder) / "level.bin").write_bytes(data)
        subprocess.run(
            [str(tar), "--format", "raw", "--zstd", "--options", "zstd:compression-level=19",
             "-cf", "level.zst", "level.bin"],
            cwd=folder,
            check=True,
        )
        return (Path(folder) / "level.zst").read_bytes()


def write_ktx2(path: Path, width: int, height: int, levels: list[bytes]) -> None:
    # Basic data format descriptor: BC7 model, BT.709 primaries, sRGB transfer,
    # 4x4 blocks of 16 bytes, one 128-bit sample.
    dfd_block = struct.pack("<IHH4B4B8B", 0, 2, 40, 134, 1, 2, 0, 3, 3, 0, 0, 16, *[0] * 7)
    dfd_block += struct.pack("<HBB4BII", 0, 127, 0, 0, 0, 0, 0, 0, 0xFFFFFFFF)
    dfd = struct.pack("<I", 4 + len(dfd_block)) + dfd_block
    dfd_offset = 80 + 24 * len(levels)
    packed = [zstd(level) for level in levels]
    # Levels are stored smallest first, as the format asks.
    offset = dfd_offset + len(dfd)
    index = [b""] * len(levels)
    body = b""
    for i in reversed(range(len(levels))):
        index[i] = struct.pack("<QQQ", offset + len(body), len(packed[i]), len(levels[i]))
        body += packed[i]
    header = b"\xabKTX 20\xbb\r\n\x1a\n" + struct.pack(
        "<9I", VK_FORMAT_BC7_SRGB_BLOCK, 1, width, height, 0, 0, 1, len(levels), SUPERCOMPRESSION_ZSTD
    )
    header += struct.pack("<4I2Q", dfd_offset, len(dfd), 0, 0, 0, 0)
    path.write_bytes(header + b"".join(index) + dfd + body)


def main() -> None:
    rgb = np.asarray(Image.open(SOURCE).convert("RGB"))
    height, width = rgb.shape[:2]
    encoded = []
    for level, image in enumerate(mip_chain(rgb)):
        data = encode_level(image)
        encoded.append(data)
        h, w = image.shape[:2]
        delta = decode_level(data, w, h).astype(np.float32) - image
        mse = float((delta**2).mean())
        psnr = 99.0 if mse == 0 else 10 * np.log10(255.0**2 / mse)
        print(f"mip {level:2}: {w}x{h}, {len(data)} bytes, PSNR {psnr:.1f} dB, max {abs(delta).max():.0f}")
    write_ktx2(OUTPUT, width, height, encoded)
    print(f"{OUTPUT.name}: {OUTPUT.stat().st_size} bytes, {sum(map(len, encoded))} bytes in VRAM")


if __name__ == "__main__":
    main()
