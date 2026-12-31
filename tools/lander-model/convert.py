"""Turns the lander exported from Tripo into the model of the game.

    python3 convert.py tripo-export.glb output-folder

Cuts the pistons out of the legs, reduces the number of triangles and bakes the
look of the original into one set of textures. Prints the table of pieces for
src/scene/lander_model/pieces.rs. Needs the Python packages bpy, numpy and pillow.
"""
import json
import math
import sys
import time

import bpy
import bmesh  # needs bpy first
import numpy as np
from mathutils import Matrix, Vector

SOURCE, OUT = sys.argv[1:3]
SIZE = int(sys.argv[3]) if len(sys.argv) > 3 else 4096
# The front feet end up 3.1 m from the middle.
SCALE = 3.1 / 0.4214

# Triangles left in each part of the export.
PARTS = {
    0: ("machinery", 28000), 1: ("cabin", 20000), 2: ("strut_back", 4500),
    3: ("strut_right", 4500), 4: ("strut_left", 4500), 5: ("tank_right", 3000),
    6: ("tank_left", 3000), 7: ("pod_left", 2200), 8: ("pod_right", 2200),
    9: ("antenna", 2500), 10: ("dish", 2200), 11: ("engine_front", 1500),
    12: ("engine_middle", 1500), 13: ("pod_back", 2200), 14: ("window", 600),
}
PISTON_TRIANGLES = 3200

# A point on the axis of each leg and its direction, in the axes of the export,
# fitted to the round tubes of the legs.
LEGS = {
    "back": ((-0.0761, 0.1101, -0.3270), (0.1096, 0.9399, 0.3235)),
    "right": ((0.4032, 0.1096, 0.2473), (-0.2885, 0.9450, -0.1542)),
    "left": ((-0.4028, 0.1105, 0.2477), (0.3083, 0.9385, -0.1552)),
}
# Where the thin piston comes out of the leg, measured from that point.
CUT = 0.005
# How much of the piston is hidden inside the leg.
HIDDEN = 0.06

started = time.time()
def log(*words):
    print(f"[{time.time() - started:5.0f}s]", *words, flush=True)

def zup(v):
    return Vector((v[0], -v[2], v[1]))

def select(*objects):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]

def duplicate(o, name):
    copy = o.copy()
    copy.data = o.data.copy()
    copy.name = copy.data.name = name
    bpy.context.collection.objects.link(copy)
    return copy

def cut_leg(o, side):
    """Splits a leg in the strut, which keeps its place, and the piston."""
    point, axis = (zup(v) for v in LEGS[side])
    axis.normalize()
    piston = duplicate(o, f"piston_{side}")
    for target, keep_upper in ((o, True), (piston, False)):
        bm = bmesh.new()
        bm.from_mesh(target.data)
        geometry = bm.verts[:] + bm.edges[:] + bm.faces[:]
        cut = bmesh.ops.bisect_plane(bm, geom=geometry, plane_co=point + axis * CUT,
                                     plane_no=axis, clear_outer=not keep_upper,
                                     clear_inner=keep_upper)
        if not keep_upper:
            rim = [e for e in cut["geom_cut"] if isinstance(e, bmesh.types.BMEdge)]
            spread = max((v.co - point - axis * CUT).length for e in rim for v in e.verts)
            log(side, "rim edges", len(rim), "radius", round(spread, 4))
            extended = bmesh.ops.extrude_edge_only(bm, edges=rim)
            moved = [v for v in extended["geom"] if isinstance(v, bmesh.types.BMVert)]
            bmesh.ops.translate(bm, verts=moved, vec=axis * HIDDEN)
        bm.to_mesh(target.data)
        bm.free()
    return piston, axis

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=SOURCE)
scene = bpy.context.scene
highs = {}
for o in [o for o in scene.objects if o.type == "MESH"]:
    index = int(o.name.split("_")[-1])
    select(o)
    bpy.ops.object.parent_clear(type="CLEAR_KEEP_TRANSFORM")
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.remove_doubles(bm, verts=bm.verts, dist=1e-6)
    bm.to_mesh(o.data)
    bm.free()
    o.data.shade_smooth()
    if o.data.has_custom_normals:
        bpy.ops.mesh.customdata_custom_splitnormals_clear()
    name, triangles = PARTS[index]
    o.name = o.data.name = name
    highs[name] = (o, triangles)
log("imported")

# The back leg stands askew and its foot hangs above the ground.
back = highs["strut_back"][0]
foot_x = -0.0869
for v in back.data.vertices:
    v.co.x -= foot_x * max(0.0, 1 - v.co.z / 0.42)
LEGS["back"] = ((-0.0761 + 0.0869 * (1 - 0.1101 / 0.42), 0.1101, -0.3270),
                (0.1096 - 0.0869 / 0.42 * 0.9399, 0.9399, 0.3235))

for side in ("back", "right", "left"):
    piston, axis = cut_leg(highs[f"strut_{side}"][0], side)
    if side == "back":
        lowest = min(v.co.z for v in piston.data.vertices)
        piston.data.transform(Matrix.Translation(-axis * lowest / axis.z))
    highs[f"piston_{side}"] = (piston, PISTON_TRIANGLES)
    slide = Vector((axis.x, axis.z, -axis.y)) / axis.z
    print(f"SLIDE {side} {tuple(round(c, 4) for c in slide)}")

lows = {}
for name, (high, triangles) in highs.items():
    low = duplicate(high, f"{name}_low")
    low.data.materials.clear()
    select(low)
    modifier = low.modifiers.new("Decimate", "DECIMATE")
    modifier.ratio = min(1.0, triangles / len(low.data.polygons))
    modifier.use_collapse_triangulate = True
    bpy.ops.object.modifier_apply(modifier=modifier.name)
    while low.data.uv_layers:
        low.data.uv_layers.remove(low.data.uv_layers[0])
    low.data.uv_layers.new(name="UVMap")
    low.data.shade_smooth()
    lows[name] = low
log("reduced", sum(len(o.data.polygons) for o in lows.values()))

select(*lows.values())
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=0.0, area_weight=0.0)
bpy.ops.uv.average_islands_scale()
bpy.ops.object.mode_set(mode="OBJECT")
# Nobody looks closely at what is behind the tanks.
for name in ("machinery", "strut_back", "piston_back", "pod_back"):
    layer = lows[name].data.uv_layers[0].data
    uv = np.empty(len(layer) * 2, "f")
    layer.foreach_get("uv", uv)
    layer.foreach_set("uv", uv * 0.6)
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=2.0 / SIZE, shape_method="AABB")
bpy.ops.object.mode_set(mode="OBJECT")
log("unwrapped")

scene.render.engine = "CYCLES"
scene.cycles.samples = 1
scene.cycles.use_denoising = False
bake = scene.render.bake
bake.use_selected_to_active = True
bake.cage_extrusion = 0.004
bake.max_ray_distance = 0.012
bake.use_clear = False
bake.margin = 4
bake.use_pass_direct = bake.use_pass_indirect = False

material = bpy.data.materials.new("lander")
material.use_nodes = True
nodes = material.node_tree.nodes
images = {}
for kind in ("color", "normal"):
    image = bpy.data.images.new(kind, SIZE, SIZE)
    image.generated_color = (0.5, 0.5, 1, 1) if kind == "normal" else (0.1, 0.09, 0.08, 1)
    if kind == "normal":
        image.colorspace_settings.name = "Non-Color"
    node = nodes.new("ShaderNodeTexImage")
    node.image = image
    images[kind] = (image, node)
for low in lows.values():
    low.data.materials.append(material)
for o in scene.objects:
    o.hide_render = True
for name, low in lows.items():
    high = highs[name][0]
    high.hide_render = low.hide_render = False
    for kind, kind_of_pass in (("color", "DIFFUSE"), ("normal", "NORMAL")):
        nodes.active = images[kind][1]
        select(low, high)
        bpy.ops.object.bake(type=kind_of_pass)
    high.hide_render = low.hide_render = True
log("baked")

for kind, (image, _) in images.items():
    image.filepath_raw = f"{OUT}/{kind}.png"
    image.file_format = "PNG"
    image.save()

for high, _ in highs.values():
    bpy.data.objects.remove(high)
for index, name in enumerate(lows):
    low = lows[name]
    corners = np.array([v.co[:] for v in low.data.vertices])
    middle = (corners.min(0) + corners.max(0)) / 2
    half = (corners.max(0) - corners.min(0)) / 2 * SCALE
    low.data.transform(Matrix.Scale(SCALE, 4) @ Matrix.Translation(-Vector(middle)))
    middle = middle * SCALE
    low.location = middle
    low.name = low.data.name = f"{index:02}_{name}"
    print(f"PIECE {name} ({middle[0]:.3f}, {middle[2]:.3f}, {-middle[1]:.3f}) "
          f"({half[0]:.3f}, {half[2]:.3f}, {half[1]:.3f})")
# The next step paints the legs by their shape.
legs = {}
for side, (point, axis) in LEGS.items():
    legs[side] = {"point": list(zup(point) * SCALE), "axis": list(zup(axis).normalized())}
with open(f"{OUT}/legs.json", "w") as file:
    json.dump(legs, file)
bpy.ops.wm.save_as_mainfile(filepath=f"{OUT}/low.blend")
log("done")
