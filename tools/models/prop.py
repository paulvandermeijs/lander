"""Prepares a building or a crate exported from Tripo for the game.

    python3 prop.py tripo-export.glb prop.glb triangles texture-size [lowest highest [darkness]]

Reduces the number of triangles, bakes the look of the original into new
textures and gives the white paint and the gold the same colours as the lander.
Glass between the heights `lowest` and `highest` and not brighter than `darkness`
gets a warm light. Decode the export first with `npx @gltf-transform/cli dequantize`.
"""
import math
import os
import sys
import tempfile

import bpy
import numpy as np
from PIL import Image, ImageFilter
from mathutils import Matrix

SOURCE, TARGET = sys.argv[1:3]
TRIANGLES, SIZE = int(sys.argv[3]), int(sys.argv[4])
WINDOWS = tuple(map(float, sys.argv[5:7])) or None
DARKNESS = float(sys.argv[7]) if len(sys.argv) > 7 else 0.33
EDGE = math.radians(42)

ORANGE_HUE = 0.052
# Hue, saturation, brightness, metalness and roughness, as in finish.py.
GOLD = (0.108, 0.72, 0.86, 0.85, 0.27)
WHITE = 0.74


def select(*objects):
    bpy.ops.object.select_all(action="DESELECT")
    for o in objects:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objects[0]


bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=SOURCE)
scene = bpy.context.scene
high = next(o for o in scene.objects if o.type == "MESH")
select(high)
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
ground = min(v.co.z for v in high.data.vertices)
high.data.transform(Matrix.Translation((0, 0, -ground)))
low = high.copy()
low.data = high.data.copy()
bpy.context.collection.objects.link(low)
select(low)
if low.data.has_custom_normals:
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
# Seams in the textures would hold the corners in place.
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.mesh.remove_doubles(threshold=1e-5)
bpy.ops.object.mode_set(mode="OBJECT")
while low.data.uv_layers:
    low.data.uv_layers.remove(low.data.uv_layers[0])
reduce = low.modifiers.new("Decimate", "DECIMATE")
reduce.ratio = min(1.0, TRIANGLES / len(low.data.polygons))
reduce.use_collapse_triangulate = True
bpy.ops.object.modifier_apply(modifier="Decimate")
low.data.uv_layers.new(name="UVMap")
bpy.ops.object.shade_smooth_by_angle(angle=EDGE)
bpy.ops.object.mode_set(mode="EDIT")
bpy.ops.mesh.select_all(action="SELECT")
bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.0)
bpy.ops.uv.pack_islands(rotate=True, margin_method="FRACTION", margin=2.5 / SIZE,
                        shape_method="AABB")
bpy.ops.object.mode_set(mode="OBJECT")

material = bpy.data.materials.new("prop")
material.use_nodes = True
tree = material.node_tree
low.data.materials.clear()
low.data.materials.append(material)

scene.render.engine = "CYCLES"
scene.cycles.samples = 1
settings = scene.render.bake
settings.use_selected_to_active = True
settings.cage_extrusion = 0.008
settings.max_ray_distance = 0.025
settings.margin = 4

source = high.data.materials[0].node_tree
paint = next(n for n in source.nodes if n.type == "BSDF_PRINCIPLED")
output = next(n for n in source.nodes if n.type == "OUTPUT_MATERIAL")
glow = source.nodes.new("ShaderNodeEmission")
place = source.nodes.new("ShaderNodeNewGeometry")


def bake(kind, socket=None):
    """Bakes the normals, or what goes into a socket, from top to bottom."""
    image = bpy.data.images.new(kind, SIZE, SIZE, float_buffer=socket is not None)
    image.colorspace_settings.name = "Non-Color"
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    tree.nodes.active = node
    if socket is not None:
        source.links.new(socket, glow.inputs["Color"])
        source.links.new(glow.outputs[0], output.inputs["Surface"])
    select(low, high)
    bpy.ops.object.bake(type="NORMAL" if socket is None else "EMIT")
    pixels = np.empty(SIZE * SIZE * 4, "f")
    image.pixels.foreach_get(pixels)
    tree.nodes.remove(node)
    return pixels.reshape(SIZE, SIZE, 4)[::-1, :, :3].copy()


def socket_of(name):
    return paint.inputs[name].links[0].from_socket


normal = bake("normal")
color = bake("color", socket_of("Base Color"))
roughness = bake("roughness", socket_of("Roughness"))[..., 0]
metallic = bake("metallic", socket_of("Metallic"))[..., 0]
position = bake("position", place.outputs["Position"])

color = np.where(color <= 0.0031308, color * 12.92,
                 1.055 * np.maximum(color, 1e-6) ** (1 / 2.4) - 0.055)
picture = Image.fromarray((np.clip(color, 0, 1) * 255).round().astype("u1"), "RGB")
hsv = np.asarray(picture.convert("HSV")).astype("f") / 255
hue, saturation, value = (hsv[..., i].copy() for i in range(3))

white = np.clip((0.2 - saturation) / 0.1, 0, 1) * np.clip((value - 0.6) / 0.15, 0, 1)
white *= metallic < 0.5
if (white > 0.5).any():
    level = np.median(value[white > 0.5])
    value += (value * WHITE / level - value) * white
roughness += (0.42 - roughness) * white
metallic *= 1 - white

gold = np.clip((saturation - 0.4) / 0.15, 0, 1) * (hue < 0.19)
gold *= np.clip((hue - 0.082) / 0.01, 0, 1) * np.clip((value - 0.15) / 0.15, 0, 1)
if (gold > 0.5).any():
    level = np.median(value[gold > 0.5])
    bright = np.clip(value / level, 0.5, 1.1) * GOLD[2]
    for layer, goal in ((hue, GOLD[0]), (saturation, GOLD[1]), (value, bright),
                        (metallic, GOLD[3]), (roughness, GOLD[4])):
        layer += (goal - layer) * gold

orange = (saturation > 0.6) & (value > 0.4) & ((hue < 0.075) | (hue > 0.96))
hue[orange] = ORANGE_HUE

# Solar cells are almost black on the Moon.
cells = (saturation > 0.5) & (hue > 0.55) & (hue < 0.75)
saturation[cells] *= 0.7
value[cells] *= 0.5

lit = None
if WINDOWS is not None:
    height = position[..., 2]
    glass = (value < DARKNESS) & (height > WINDOWS[0]) & (height < WINDOWS[1])
    glass = Image.fromarray((glass * 255).astype("u1"))
    # Seams and screws are dark as well, but small.
    step = max(3, SIZE // 200 // 2 * 2 + 1)
    glass = glass.filter(ImageFilter.MinFilter(step)).filter(ImageFilter.MaxFilter(step + 2))
    lit = np.asarray(glass.filter(ImageFilter.GaussianBlur(1))).astype("f") / 255
    print("WINDOWS", lit.mean())

folder = tempfile.mkdtemp()


def texture(layers, name, size, quality, colorspace="Non-Color", mode="RGB"):
    picture = Image.fromarray((np.clip(layers, 0, 1) * 255).round().astype("u1"), mode)
    path = os.path.join(folder, f"{name}.jpg")
    picture = picture.convert("RGB").resize((size, size), Image.BOX)
    picture.save(path, quality=quality, subsampling=0)
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = bpy.data.images.load(path)
    node.image.colorspace_settings.name = colorspace
    return node.outputs["Color"]


shader = tree.nodes["Principled BSDF"]
painted = np.stack([hue, saturation, value], -1)
tree.links.new(texture(painted, "color", SIZE, 88, "sRGB", "HSV"), shader.inputs["Base Color"])
surface = np.stack([np.ones_like(roughness), roughness, metallic], -1)
split = tree.nodes.new("ShaderNodeSeparateColor")
tree.links.new(texture(surface, "surface", SIZE // 2, 88), split.inputs[0])
tree.links.new(split.outputs["Green"], shader.inputs["Roughness"])
tree.links.new(split.outputs["Blue"], shader.inputs["Metallic"])
bumps = tree.nodes.new("ShaderNodeNormalMap")
tree.links.new(texture(normal, "normal", min(SIZE, 1024), 92), bumps.inputs["Color"])
tree.links.new(bumps.outputs["Normal"], shader.inputs["Normal"])
if lit is not None:
    light = np.stack([lit, lit * 0.8, lit * 0.52], -1)
    tree.links.new(texture(light, "glow", SIZE // 2, 86, "sRGB"), shader.inputs["Emission Color"])
    shader.inputs["Emission Strength"].default_value = 1.0
bpy.data.objects.remove(high)
low.name = low.data.name = "prop"
select(low)
bpy.ops.export_scene.gltf(filepath=TARGET, export_format="GLB", export_tangents=True,
                          export_image_format="AUTO")
print("TRIANGLES", len(low.data.polygons))
