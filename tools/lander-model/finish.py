"""Second step after convert.py: derives metal and roughness from the colours
and writes lander.glb.

    python3 finish.py output-folder lander.glb
"""
import sys

import bpy
import numpy as np
from PIL import Image, ImageFilter

OUT, TARGET = sys.argv[1:3]

color = Image.open(f"{OUT}/color.png").convert("RGB")
hsv = np.asarray(color.convert("HSV")).astype("f") / 255
hue, saturation, value = hsv[..., 0], hsv[..., 1], hsv[..., 2]
# The export has a green rim on one foot.
green = (hue > 0.16) & (hue < 0.5) & (saturation > 0.25)
hue = np.where(green, 0.115, hue)
# White paint as dark as that of the base, or sunlight bleaches the lettering.
paint = np.clip((0.3 - saturation) / 0.1, 0, 1) * np.clip((value - 0.4) / 0.2, 0, 1)
value = value * (1 - 0.17 * paint)
fixed = np.stack([hue, saturation, value], -1)
color = Image.fromarray((fixed * 255).round().astype("u1"), "HSV").convert("RGB")
color.save(f"{OUT}/color.jpg", quality=88)

gold = np.clip((saturation - 0.3) / 0.25, 0, 1) * np.clip(value / 0.25, 0, 1)
dark = np.clip((0.32 - value) / 0.12, 0, 1) * (1 - gold)
metallic = 0.8 * gold + 0.45 * dark
roughness = 0.44 - 0.16 * gold
packed = np.stack([np.zeros_like(gold), roughness, metallic], -1)
surface = Image.fromarray((packed * 255).astype("u1"), "RGB")
surface = surface.filter(ImageFilter.GaussianBlur(2)).resize((1024, 1024), Image.BOX)
surface.save(f"{OUT}/surface.jpg", quality=90)
normal = Image.open(f"{OUT}/normal.png").convert("RGB")
normal.resize((2048, 2048), Image.BOX).save(f"{OUT}/normal.jpg", quality=90)

bpy.ops.wm.open_mainfile(filepath=f"{OUT}/low.blend")
material = bpy.data.materials["lander"]
tree = material.node_tree
for node in [n for n in tree.nodes if n.type == "TEX_IMAGE"]:
    tree.nodes.remove(node)
shader = tree.nodes["Principled BSDF"]

def texture(name, colorspace):
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = bpy.data.images.load(f"{OUT}/{name}.jpg")
    node.image.colorspace_settings.name = colorspace
    return node.outputs["Color"]

tree.links.new(texture("color", "sRGB"), shader.inputs["Base Color"])
split = tree.nodes.new("ShaderNodeSeparateColor")
tree.links.new(texture("surface", "Non-Color"), split.inputs[0])
tree.links.new(split.outputs["Green"], shader.inputs["Roughness"])
tree.links.new(split.outputs["Blue"], shader.inputs["Metallic"])
bumps = tree.nodes.new("ShaderNodeNormalMap")
tree.links.new(texture("normal", "Non-Color"), bumps.inputs["Color"])
tree.links.new(bumps.outputs["Normal"], shader.inputs["Normal"])
bpy.ops.export_scene.gltf(filepath=TARGET, export_format="GLB", export_tangents=True,
                          export_image_format="AUTO", export_apply=False)
