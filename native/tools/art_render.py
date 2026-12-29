"""Shared SVG -> PNG helpers for the original GeoNexus artwork.

The artwork is described entirely in code (no photographs, no third-party
images, no image model) and rasterised with a headless Chromium browser.
Requires Pillow and an installed Edge or Chrome. Development tool only.
"""

import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from PIL import Image

ASSETS = Path(__file__).resolve().parent.parent / "assets"
BROWSERS = (
    Path(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
    Path(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
)


def _browser():
    for path in BROWSERS:
        if path.exists():
            return str(path)
    raise SystemExit("Edge or Chrome is required to rasterise the artwork")


def _render_page(job):
    items, width, height, cols = job
    rows = -(-len(items) // cols)
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        tmp = Path(tmp)
        cells = "".join(
            f'<div style="position:absolute;left:{i % cols * width}px;'
            f'top:{i // cols * height}px;width:{width}px;height:{height}px">{svg}</div>'
            for i, (_, svg) in enumerate(items)
        )
        page = tmp / "page.html"
        page.write_text(
            "<!doctype html><meta charset=utf-8><style>body{margin:0;background:#12171d}"
            f"svg{{display:block}}</style>{cells}",
            encoding="utf-8",
        )
        shot = tmp / "shot.png"
        subprocess.run(
            [
                _browser(),
                "--headless=new",
                "--disable-gpu",
                "--hide-scrollbars",
                "--force-device-scale-factor=1",
                f"--user-data-dir={tmp / 'profile'}",
                f"--window-size={cols * width},{rows * height}",
                f"--screenshot={shot}",
                page.as_uri(),
            ],
            check=True,
            capture_output=True,
            timeout=90,
        )
        sheet = Image.open(shot).convert("RGBA")
        assert sheet.size == (cols * width, rows * height), sheet.size
        out = {}
        for i, (name, _) in enumerate(items):
            x, y = i % cols * width, i // cols * height
            out[name] = sheet.crop((x, y, x + width, y + height))
        return out


def render(items, width, height, cols=3, per_page=9):
    """Rasterise `[(name, svg)]` and return `{name: RGBA image}`."""
    pages = [
        (items[i : i + per_page], width, height, cols)
        for i in range(0, len(items), per_page)
    ]
    result = {}
    with ThreadPoolExecutor(max_workers=3) as pool:
        for part in pool.map(_render_page, pages):
            result.update(part)
    return result
