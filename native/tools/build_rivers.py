#!/usr/bin/env python3
"""Build `assets/rivers_lakes.bin` from two Natural Earth 1:10m archives.

    python -I tools/build_rivers.py <ne_10m_rivers_lake_centerlines.zip> <ne_10m_lakes.zip>

Source: Natural Earth 5.0.0, public domain
(https://www.naturalearthdata.com/about/terms-of-use/). The archives are not in
the repository: their SHA-256 is checked, then they are read as plain data.
Standard library only.

Output, little endian: b"GNRL", u16 version, u32 number of lines, then for each
line u8 kind, u8 scalerank, u16 number of points and the points as i16 pairs
(longitude * 182, latitude * 364).
"""

import bisect
import collections
import hashlib
import io
import json
import math
import pathlib
import struct
import sys
import zipfile

RIVERS = (
    "ne_10m_rivers_lake_centerlines",
    "ded71b01870855ccfe19b51f2ec14c9bb48fae23c0e9f3c11974d426433b5c38",
)
LAKES = (
    "ne_10m_lakes",
    "0803a06f9c3cb4671d89b68c48b142aad9366ba40f665245e12a913fbc61722a",
)
NATIVE = pathlib.Path(__file__).resolve().parent.parent

# Line kinds, as in `src/rivers.rs`.
RIVER, NO_DAM, LAKE, ISLAND = range(4)

TOLERANCE = 0.02  # degrees: about 2 km
STEP = 0.02  # sampling used to cut the lines at the coast
COAST = 0.15  # no dam closer than this to the sea, degrees
AROUND = [(math.cos(i * math.tau / 8), math.sin(i * math.tau / 8)) for i in range(8)]


def layer(path, name, digest):
    """Attributes and parts of every shape of a zipped shapefile."""
    raw = pathlib.Path(path).read_bytes()
    if hashlib.sha256(raw).hexdigest() != digest:
        sys.exit(f"{path}: unexpected SHA-256, this is not {name} 5.0.0")
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        shp, dbf = (archive.read(f"{name}.{ext}") for ext in ("shp", "dbf"))
    count, header, size = struct.unpack("<IHH", dbf[4:12])
    fields, at, offset = {}, 32, 1
    while dbf[at] != 13:
        field = dbf[at : at + 11].split(b"\0")[0].decode()
        fields[field] = (offset, dbf[at + 16])
        offset += dbf[at + 16]
        at += 32
    at = 100
    for row in range(count):
        length = struct.unpack(">I", shp[at + 4 : at + 8])[0] * 2
        shape = shp[at + 8 : at + 8 + length]
        at += 8 + length
        parts = []
        if struct.unpack("<I", shape[:4])[0]:
            n_parts, n_points = struct.unpack("<II", shape[36:44])
            starts = struct.unpack(f"<{n_parts}I", shape[44 : 44 + 4 * n_parts])
            flat = struct.unpack_from(f"<{2 * n_points}d", shape, 44 + 4 * n_parts)
            points = list(zip(flat[::2], flat[1::2]))
            parts = [points[a:b] for a, b in zip(starts, (*starts[1:], n_points))]

        def value(field, base=header + row * size):
            start, width = fields[field]
            return dbf[base + start : base + start + width].decode("utf-8").strip("\0 ")

        yield int(float(value("scalerank"))), value("featurecla"), parts


def inside(x, y, ring):
    hit = False
    x0, y0 = ring[-1]
    for x1, y1 in ring:
        if (y1 > y) != (y0 > y) and x < (x0 - x1) * (y - y1) / (y0 - y1) + x1:
            hit = not hit
        x0, y0 = x1, y1
    return hit


class Land:
    """The land of the game map: a river must not run over its sea.

    One row every hundredth of a degree holds the longitudes where the row
    crosses a coast or a border: an odd number of crossings to the left is land.
    """

    def __init__(self):
        text = (NATIVE / "assets/world_countries.geojson").read_text(encoding="utf-8")
        self.rows = collections.defaultdict(list)
        for feature in json.loads(text)["features"]:
            geometry = feature["geometry"]
            polygons = geometry["coordinates"]
            if geometry["type"] == "Polygon":
                polygons = [polygons]
            for ring in (ring for rings in polygons for ring in rings):
                for (x0, y0, *_), (x1, y1, *_) in zip(ring, ring[1:]):
                    if y0 > y1:
                        x0, y0, x1, y1 = x1, y1, x0, y0
                    for row in range(math.ceil(y0 * 100 - 0.5), math.ceil(y1 * 100 - 0.5)):
                        t = ((row + 0.5) / 100 - y0) / (y1 - y0)
                        self.rows[row].append(x0 + (x1 - x0) * t)
        for row in self.rows.values():
            row.sort()

    def __contains__(self, point):
        row = self.rows.get(math.floor(point[1] * 100), ())
        return bisect.bisect_left(row, point[0]) % 2 == 1

    def far_from_sea(self, point):
        x, y = point
        wide = COAST / max(math.cos(math.radians(y)), 0.2)
        return all((x + wide * dx, y + COAST * dy) in self for dx, dy in AROUND)


def densify(line):
    points = [line[0]]
    for (x0, y0), (x1, y1) in zip(line, line[1:]):
        n = max(1, math.ceil(math.hypot(x1 - x0, y1 - y0) / STEP))
        points += [(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n) for i in range(1, n + 1)]
    return points


def simplify(line):
    """Douglas-Peucker."""
    keep, todo = {0, len(line) - 1}, [(0, len(line) - 1)]
    while todo:
        first, last = todo.pop()
        (x0, y0), (x1, y1) = line[first], line[last]
        dx, dy = x1 - x0, y1 - y0
        square = dx * dx + dy * dy
        worst, at = TOLERANCE**2, None
        for i in range(first + 1, last):
            x, y = line[i][0] - x0, line[i][1] - y0
            t = max(0.0, min(1.0, (x * dx + y * dy) / square)) if square else 0.0
            gap = (x - t * dx) ** 2 + (y - t * dy) ** 2
            if gap > worst:
                worst, at = gap, i
        if at is not None:
            keep.add(at)
            todo += [(first, at), (at, last)]
    return [line[i] for i in sorted(keep)]


def runs(points, label):
    """Consecutive points with the same label; neighbours share an end point."""
    start = 0
    labels = [label(p) for p in points]
    for i in range(1, len(points) + 1):
        if i == len(points) or labels[i] != labels[start]:
            yield labels[start], points[start : i + 1]
            start = i


def river_lines(path, land):
    for rank, feature, parts in layer(path, *RIVERS):
        if feature == "Canal":
            continue
        for part in parts:
            for on_land, piece in runs(densify(part), lambda p: p in land):
                if not on_land or len(piece) < 2:
                    continue
                if feature != "River":  # inside a lake, or dry for part of the year
                    yield NO_DAM, rank, simplify(piece)
                    continue
                for safe, reach in runs(piece, land.far_from_sea):
                    if len(reach) > 1:
                        yield RIVER if safe else NO_DAM, rank, simplify(reach)


def area2(ring):
    return sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(ring, ring[1:]))


def lake_rings(path, land):
    skipped = 0
    for rank, _, parts in layer(path, *LAKES):
        # Shapefile rings: clockwise outside, counterclockwise for the islands.
        outer = [ring for ring in parts if area2(ring) < 0]
        islands = [ring for ring in parts if area2(ring) >= 0]
        for ring in outer:
            if sum(p in land for p in ring) < 0.9 * len(ring):
                skipped += 1  # already sea on the game map
                continue
            shape = simplify(ring[: len(ring) // 2 + 1])[:-1] + simplify(ring[len(ring) // 2 :])
            if len(shape) < 4:
                continue
            yield LAKE, rank, shape
            for island in islands:
                if inside(*island[0], ring):
                    half = len(island) // 2
                    hole = simplify(island[: half + 1])[:-1] + simplify(island[half:])
                    if len(hole) >= 4 and abs(area2(hole)) > 0.002:
                        yield ISLAND, rank, hole
    print(f"lakes on the sea of the map, skipped: {skipped}")


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    land = Land()
    lines = [*river_lines(sys.argv[1], land), *lake_rings(sys.argv[2], land)]
    out = bytearray(struct.pack("<4sHI", b"GNRL", 1, len(lines)))
    for kind, rank, points in lines:
        out += struct.pack("<BBH", kind, rank, len(points))
        for lon, lat in points:
            out += struct.pack("<hh", round(lon * 182), round(lat * 364))
    (NATIVE / "assets/rivers_lakes.bin").write_bytes(out)
    totals = collections.Counter()
    for kind, _, points in lines:
        totals[("river", "no dam", "lake", "island")[kind]] += len(points)
    print(f"{len(lines)} lines, {len(out)} bytes, points: {dict(totals)}")


if __name__ == "__main__":
    main()
