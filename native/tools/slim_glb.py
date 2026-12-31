"""Lighter textures for models that are only seen as miniatures on the map.

python tools/slim_glb.py tank frigate ...   (instead of `asset_<slot>.py import`)

Reads `<slot>_texturecraft.glb` and writes the embedded GLB. Colour keeps its
size on the main surfaces and is halved on small parts; normals and
roughness/occlusion are always half of the colour. Geometry is untouched.
Needs Pillow.
"""

import io
import math
import sys

from PIL import Image

from asset_kit import AUTHORING, EMBEDDED, _compact, _read_accessor, read_glb

SMALL = 0.12  # share of the model's surface below which a material is a detail


def areas(doc, binary):
    out = [0.0] * len(doc["materials"])
    for mesh in doc["meshes"]:
        for prim in mesh["primitives"]:
            points = _read_accessor(doc, binary, prim["attributes"]["POSITION"])
            index = [i[0] for i in _read_accessor(doc, binary, prim["indices"])]
            for t in range(0, len(index), 3):
                a, b, c = (points[i] for i in index[t:t + 3])
                u, v = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(a, c)]
                out[prim["material"]] += math.hypot(u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]) / 2
    return [a / sum(out) for a in out]


def slim(source, target, small=SMALL):
    """`small` = 0 keeps every colour picture whole: bricks and seams need it."""
    doc, binary = read_glb(source)
    binary, limit = bytearray(binary), {}
    for material, share in zip(doc["materials"], areas(doc, binary)):
        pbr, full = material["pbrMetallicRoughness"], 512 if share >= small else 256
        for texture, size in ((pbr.get("baseColorTexture"), full), (material.get("emissiveTexture"), full),
                              (pbr.get("metallicRoughnessTexture"), full // 2), (material.get("occlusionTexture"), full // 2),
                              (material.get("normalTexture"), full // 2)):
            if texture:
                image = doc["textures"][texture["index"]]["source"]
                limit[image] = max(size, limit.get(image, 0))
    for i, size in limit.items():
        view = doc["bufferViews"][doc["images"][i]["bufferView"]]
        start = view.get("byteOffset", 0)
        picture = Image.open(io.BytesIO(bytes(binary[start:start + view["byteLength"]])))
        if picture.width > size:
            picture = picture.resize((size, size), Image.BOX)
        packed = io.BytesIO()
        picture.save(packed, "PNG", optimize=True)
        doc["images"][i] = {**doc["images"][i], "bufferView": len(doc["bufferViews"]), "mimeType": "image/png"}
        doc["bufferViews"].append({"buffer": 0, "byteOffset": len(binary), "byteLength": packed.tell()})
        binary += packed.getvalue()
    _compact(doc, binary, target)


if __name__ == "__main__":
    for slot in sys.argv[1:]:
        source, target = AUTHORING / slot / f"{slot}_texturecraft.glb", EMBEDDED / f"{slot}.glb"
        slim(source, target)
        print(f"{slot}: {source.stat().st_size} -> {target.stat().st_size} bytes")
