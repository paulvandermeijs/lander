"""Prepares the cockpit from Tripo: fewer triangles, small textures."""
import sys
import bpy
source, target, faces = sys.argv[1], sys.argv[2], int(sys.argv[3])
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=source)
room = next(o for o in bpy.context.scene.objects if o.type == "MESH")
bpy.context.view_layer.objects.active = room
room.select_set(True)
total = len(room.data.polygons)
reduce = room.modifiers.new("Decimate", "DECIMATE")
reduce.ratio = min(1.0, faces / total)
bpy.ops.object.modifier_apply(modifier="Decimate")
bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
print("FACES", total, len(room.data.polygons), [tuple(round(c, 3) for c in p) for p in (room.bound_box[0], room.bound_box[6])])
bpy.ops.export_scene.gltf(filepath=target, export_format="GLB", export_image_format="JPEG", export_jpeg_quality=88)
