# A Blender script of Python's standard library alone: it writes a glTF 2.0
# triangle by hand, so the engine's test of `shuyi blender run` runs the
# real Blender without a line of Blender's API (ADR-0227 §5). A game's own
# scripts call Blender's exporter instead.
#
# shuyi-output: triangle.gltf

import base64
import json
import os
import random
import struct
import sys

args = sys.argv[sys.argv.index("--") + 1 :]
out = args[args.index("--out") + 1]
seed = int(args[args.index("--seed") + 1])

# The seed moves the third corner, so another seed gives another file.
rng = random.Random(seed)
top = 1 + rng.randint(0, 9) / 10
positions = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, top, 0.0]
data = struct.pack("<9f", *positions)

gltf = {
    "asset": {"version": "2.0", "generator": "shuyi-engine tests"},
    "scene": 0,
    "scenes": [{"nodes": [0]}],
    "nodes": [{"mesh": 0, "name": "triangle"}],
    "meshes": [{"name": "triangle", "primitives": [{"attributes": {"POSITION": 0}}]}],
    "buffers": [
        {
            "byteLength": len(data),
            "uri": "data:application/octet-stream;base64,"
            + base64.b64encode(data).decode("ascii"),
        }
    ],
    "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": len(data), "target": 34962}],
    "accessors": [
        {
            "bufferView": 0,
            "componentType": 5126,
            "count": 3,
            "type": "VEC3",
            "min": [0.0, 0.0, 0.0],
            "max": [1.0, top, 0.0],
        }
    ],
}

with open(os.path.join(out, "triangle.gltf"), "w", encoding="utf-8", newline="\n") as file:
    json.dump(gltf, file, indent=2, sort_keys=True)
    file.write("\n")
print("wrote triangle.gltf, seed", seed)
