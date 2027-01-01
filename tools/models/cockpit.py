"""Prepares the cockpit exported from Tripo for src/scene/lander_model/cockpit.glb.

    python3 cockpit.py tripo-export.glb cockpit.glb

Reduces the number of triangles and bakes the light of a lamp into the colours.
The game shows them as they are, so no light from outside reaches the cockpit.
Decode the export first with `npx @gltf-transform/cli dequantize`.
"""
import sys

import bpy

SOURCE, TARGET = sys.argv[1:3]
TRIANGLES = 30000
SIZE = 1024

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=SOURCE)
scene = bpy.context.scene
room = next(o for o in scene.objects if o.type == "MESH")
bpy.context.view_layer.objects.active = room
room.select_set(True)
reduce = room.modifiers.new("Decimate", "DECIMATE")
reduce.ratio = TRIANGLES / len(room.data.polygons)
bpy.ops.object.modifier_apply(modifier="Decimate")
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)

# Metal would only show reflections, which depend on the viewer.
tree = room.data.materials[0].node_tree
shader = next(n for n in tree.nodes if n.type == "BSDF_PRINCIPLED")
for link in list(shader.inputs["Metallic"].links):
    tree.links.remove(link)
shader.inputs["Metallic"].default_value = 0.0

# The open side of the cockpit faces +X and up is +Z.
for place, power, size in (((0.1, 0, 0.9), 5.0, 0.25), ((0.55, 0, 0.75), 2.5, 0.4)):
    lamp = bpy.data.lights.new("lamp", "AREA")
    lamp.energy, lamp.size, lamp.color = power, size, (1.0, 0.72, 0.42)
    holder = bpy.data.objects.new("lamp", lamp)
    holder.location = place
    if place[0] > 0.3:
        holder.rotation_euler = (0, 1.25, 0)
    scene.collection.objects.link(holder)

image = bpy.data.images.new("cockpit", SIZE, SIZE)
node = tree.nodes.new("ShaderNodeTexImage")
node.image = image
tree.nodes.active = node
scene.render.engine = "CYCLES"
scene.cycles.samples = 96
scene.view_settings.view_transform = "Standard"
scene.render.bake.margin = 4
scene.render.bake.use_pass_glossy = False
bpy.ops.object.bake(type="COMBINED")
image.file_format = "PNG"

lit = bpy.data.materials.new("cockpit")
lit.use_nodes = True
paint = lit.node_tree.nodes.new("ShaderNodeTexImage")
paint.image = image
lit.node_tree.links.new(paint.outputs["Color"],
                        lit.node_tree.nodes["Principled BSDF"].inputs["Base Color"])
room.data.materials.clear()
room.data.materials.append(lit)
bpy.ops.object.select_all(action="DESELECT")
room.select_set(True)
image.pack()
bpy.ops.export_scene.gltf(filepath=TARGET, export_format="GLB", use_selection=True,
                          export_image_format="JPEG", export_jpeg_quality=88)
