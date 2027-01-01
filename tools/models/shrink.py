"""Makes the models in a folder smaller for the browser version, in place.

    python3 shrink.py folder

Halves large textures, which also saves memory on phones, stores all textures at
a lower quality and rounds the numbers of the meshes, so they compress well on
their way to the browser. `web/build.sh` runs this on a copy of the sources.
"""
import io
import json
import pathlib
import struct
import sys

import numpy as np
from PIL import Image

LARGE = 2048
QUALITY = 84
# Steps per unit.
ROUNDING = {"POSITION": 8192, "NORMAL": 512, "TANGENT": 256, "TEXCOORD_0": 8192}


def shrink_texture(data):
    picture = Image.open(io.BytesIO(data))
    if picture.width >= LARGE:
        picture = picture.resize((picture.width // 2, picture.height // 2), Image.BOX)
    target = io.BytesIO()
    picture.save(target, "JPEG", quality=QUALITY, subsampling=0, optimize=True)
    return min(data, target.getvalue(), key=len)


def round_numbers(data, steps):
    return (np.round(np.frombuffer(data, "<f4") * steps) / steps).astype("<f4").tobytes()


def shrink(path):
    source = path.read_bytes()
    length = struct.unpack_from("<I", source, 12)[0]
    model = json.loads(source[20:20 + length])
    content = source[28 + length:]

    images = {image["bufferView"] for image in model.get("images", [])}
    kinds = {model["accessors"][accessor]["bufferView"]: kind
             for mesh in model["meshes"]
             for primitive in mesh["primitives"]
             for kind, accessor in primitive["attributes"].items()}

    target = bytearray()
    for index, view in enumerate(model["bufferViews"]):
        start = view.get("byteOffset", 0)
        data = content[start:start + view["byteLength"]]
        if index in images:
            data = shrink_texture(data)
        elif kinds.get(index) in ROUNDING:
            data = round_numbers(data, ROUNDING[kinds[index]])
        view["byteOffset"], view["byteLength"] = len(target), len(data)
        target += data + bytes(-len(data) % 4)

    model["buffers"][0]["byteLength"] = len(target)
    text = json.dumps(model, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    total = 28 + len(text) + len(target)
    path.write_bytes(struct.pack("<4sII", b"glTF", 2, total)
                     + struct.pack("<I4s", len(text), b"JSON") + text
                     + struct.pack("<I4s", len(target), b"BIN\0") + target)
    print(f"{path.name}: {len(source) / 1e6:.1f} to {total / 1e6:.1f} MB")


for file in sorted(pathlib.Path(sys.argv[1]).rglob("*.glb")):
    shrink(file)
