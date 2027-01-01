"""Second step after convert.py: takes the painted light out of the
colours, derives metal and roughness from them, bakes the shade of corners and
writes lander.glb. soften.py is the last step.

    python3 finish.py output-folder lander.glb
"""
import json
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector
from PIL import Image, ImageDraw, ImageFilter

OUT, TARGET = sys.argv[1:3]

# Gibberish below the name on the hull, as left, top, right and bottom in the
# colours of 4096 pixels wide.
GIBBERISH = (1134, 3880, 1258, 3992)

bpy.ops.wm.open_mainfile(filepath=f"{OUT}/low.blend")
parts = [o for o in bpy.context.scene.objects if o.type == "MESH"]


def smooth_gibberish(image):
    """Blurs the lettering away and leaves the slow bends of the panel."""
    scale = image.width / 4096
    box = tuple(round(side * scale) for side in GIBBERISH)
    around = tuple(side + shift for side, shift in zip(box, (-40, -40, 40, 40)))
    blurred = image.crop(around).filter(ImageFilter.MedianFilter(31))
    blurred = blurred.filter(ImageFilter.GaussianBlur(12))
    width, height = box[2] - box[0], box[3] - box[1]
    feather = Image.new("L", blurred.size)
    ImageDraw.Draw(feather).rectangle((40, 40, 40 + width, 40 + height), fill=255)
    image.paste(blurred, around[:2], feather.filter(ImageFilter.GaussianBlur(5)))


def mask(names):
    """Where the parts whose name contains one of the names are in the textures."""
    image = Image.new("L", color.size)
    draw = ImageDraw.Draw(image)
    for part in parts:
        if not any(name in part.name for name in names):
            continue
        layer = part.data.uv_layers[0].data
        for face in part.data.polygons:
            corners = [layer[index].uv for index in face.loop_indices]
            draw.polygon([(u * image.width, (1 - v) * image.height) for u, v in corners],
                         fill=255, outline=255)
    return np.asarray(image.filter(ImageFilter.MaxFilter(5))) > 0


def blur(values, radius):
    # A small image is as smooth and far quicker.
    small = Image.fromarray(values.astype("f")).resize((1024, 1024), Image.BOX)
    small = np.asarray(small)
    for axis in (0, 1):
        for _ in range(3):
            total = np.cumsum(np.pad(small, [(radius + 1, radius) if a == axis else (0, 0)
                                             for a in (0, 1)]), axis=axis)
            high = np.take(total, range(2 * radius + 1, total.shape[axis]), axis)
            low = np.take(total, range(total.shape[axis] - 2 * radius - 1), axis)
            small = (high - low) / (2 * radius + 1)
    return np.asarray(Image.fromarray(small.astype("f")).resize(values.shape[::-1], Image.BILINEAR))


def bake(kind, size, samples, targets, is_float=False):
    """Bakes a property of the surfaces, from top to bottom like the textures."""
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples
    scene.render.bake.margin = 4
    scene.render.bake.use_selected_to_active = False
    scene.world = scene.world or bpy.data.worlds.new("world")
    scene.world.light_settings.distance = 2.0
    image = bpy.data.images.new(kind, size, size, float_buffer=is_float)
    image.colorspace_settings.name = "Non-Color"
    nodes = bpy.data.materials["lander"].node_tree.nodes
    node = nodes.new("ShaderNodeTexImage")
    node.image = image
    nodes.active = node
    for part in parts:
        part.hide_render = False
        part.select_set(part in targets)
    bpy.context.view_layer.objects.active = targets[0]
    bpy.ops.object.bake(type=kind)
    pixels = np.empty(size * size * 4, "f")
    image.pixels.foreach_get(pixels)
    return pixels.reshape(size, size, 4)[::-1, :, :3]


def named(*names):
    return [part for part in parts if any(name in part.name for name in names)]


def bake_positions(targets):
    """Where every spot is, in metres."""
    tree = bpy.data.materials["lander"].node_tree
    glow = tree.nodes.new("ShaderNodeEmission")
    place = tree.nodes.new("ShaderNodeNewGeometry")
    tree.links.new(place.outputs["Position"], glow.inputs["Color"])
    output = next(node for node in tree.nodes if node.type == "OUTPUT_MATERIAL")
    shader = output.inputs["Surface"].links[0].from_socket
    tree.links.new(glow.outputs[0], output.inputs["Surface"])
    positions = bake("EMIT", SIZE, 1, targets, is_float=True)
    tree.links.new(shader, output.inputs["Surface"])
    return positions


# Hue, saturation, brightness, metalness and roughness.
GOLD = (0.108, 0.72, 0.86, 0.85, 0.27)
WHITE = (0.1, 0.02, 0.74, 0.0, 0.42)
STEEL = (0.1, 0.05, 0.56, 0.8, 0.4)
RUBBER = (0.1, 0.05, 0.26, 0.2, 0.6)


def paint_legs(layers):
    """Gives the legs and feet even colours that follow their shape."""
    positions = bake_positions(named("strut_", "piston_"))
    with open(f"{OUT}/legs.json") as file:
        legs = json.load(file)

    def fill(where, finish):
        for layer, level in zip(layers, finish):
            layer[where] = level

    for side, leg in legs.items():
        point, axis = np.array(leg["point"]), np.array(leg["axis"])
        strut = mask([f"strut_{side}"])
        along = (positions - point) @ axis
        beside = np.linalg.norm(positions - point - along[..., None] * axis, axis=-1)
        fill(strut, GOLD)
        fill(strut & (along > 1.09) & (along < 2.12) & (beside < 0.25), WHITE)

        piston = mask([f"piston_{side}"])
        foot = named(f"piston_{side}")[0].location
        reach = np.hypot(positions[..., 0] - foot.x, positions[..., 1] - foot.y)
        height = positions[..., 2]
        fill(piston, GOLD)
        fill(piston & (height < 0.3) & (reach > 0.2) & (reach < 0.47), STEEL)
        fill(piston & (height < 0.08), RUBBER)


def copy_foot():
    """Gives the back leg the piston and the pad of the right leg. The export
    has hardly any pad there."""
    with open(f"{OUT}/legs.json") as file:
        legs = json.load(file)
    right, back = named("piston_right")[0], named("piston_back")[0]
    points = [Vector(legs[side]["point"]) for side in ("right", "back")]
    axes = [Vector(legs[side]["axis"]) for side in ("right", "back")]
    turn = axes[0].to_2d().angle_signed(axes[1].to_2d())
    turn = Matrix.Rotation(-turn, 3, "Z")
    height = right.location.z
    on_axis = [point + axis * ((height - point.z) / axis.z) for point, axis in zip(points, axes)]
    name = back.data.name
    back.data = right.data.copy()
    back.data.name = name
    back.data.transform(turn.to_4x4())
    corners = np.array([v.co[:] for v in back.data.vertices])
    middle = Vector((corners.min(0) + corners.max(0)) / 2)
    half = (corners.max(0) - corners.min(0)) / 2
    back.data.transform(Matrix.Translation(-middle))
    place = on_axis[1] + turn @ (right.location - on_axis[0]) + middle
    back.location = place
    print(f"PIECE piston_back ({place.x:.3f}, {place.z:.3f}, {-place.y:.3f}) "
          f"({half[0]:.3f}, {half[2]:.3f}, {half[1]:.3f})")


color = Image.open(f"{OUT}/color.png").convert("RGB")
SIZE = color.width
smooth_gibberish(color)
hsv = np.asarray(color.convert("HSV")).astype("f") / 255
hue, saturation, value = hsv[..., 0], hsv[..., 1], hsv[..., 2]
# The export has a green rim on one foot.
green = (hue > 0.16) & (hue < 0.5) & (saturation > 0.25)
hue = np.where(green, 0.115, hue)

# Tripo painted light, shade and reflections on the surfaces. They don't move
# along with the light of the game, so the lander would look like a picture.
paint = np.clip((0.3 - saturation) / 0.1, 0, 1) * np.clip((value - 0.4) / 0.15, 0, 1)
brightness = blur(value * paint, 14) / np.maximum(blur(paint, 14), 1e-3)
evened = np.clip(value / np.maximum(brightness, 0.4) * 0.74, 0, 0.8)
value = value + (evened - value) * paint
tanks, engines = mask(["tank_"]), mask(["engine_"])
gold = np.clip((saturation - 0.3) / 0.25, 0, 1) * np.clip(value / 0.25, 0, 1)
gold = np.where(tanks, np.clip((saturation - 0.2) / 0.2, 0, 1), gold)
clean = gold * tanks
hue = hue + (0.108 - hue) * clean
saturation = saturation + (0.72 - saturation) * clean
value = value + (0.86 + (value - 0.5) * 0.15 - value) * clean
bells = engines * (1 - gold)
saturation = saturation + (0.1 - saturation) * bells
value = value + (0.24 - value) * bells
dark = np.clip((0.32 - value) / 0.12, 0, 1) * (1 - gold)
metallic = 0.88 * gold + 0.45 * dark
roughness = 0.42 - 0.17 * gold
layers = [np.array(layer, "f") for layer in (hue, saturation, value, metallic, roughness)]
paint_legs(layers)
hue, saturation, value, metallic, roughness = layers
occlusion = Image.fromarray(bake("AO", 2048, 24, parts)[..., 0].astype("f"))
# Corners stay a little darker in direct light as well.
value = value * (0.72 + 0.28 * np.asarray(occlusion.resize((SIZE, SIZE), Image.BILINEAR)))
fixed = np.clip(np.stack([hue, saturation, value], -1), 0, 1)
color = Image.fromarray((fixed * 255).round().astype("u1"), "HSV").convert("RGB")
color.save(f"{OUT}/color.jpg", quality=88)

packed = np.stack([np.zeros_like(value), roughness, metallic], -1)
surface = Image.fromarray((packed * 255).astype("u1"), "RGB")
surface = np.asarray(surface.filter(ImageFilter.GaussianBlur(2)).resize((1024, 1024), Image.BOX)).copy()
occlusion = occlusion.resize((1024, 1024), Image.BOX)
surface[..., 0] = np.clip(np.asarray(occlusion) * 255, 0, 255)
Image.fromarray(surface).save(f"{OUT}/surface.jpg", quality=92, subsampling=0)
normal = Image.open(f"{OUT}/normal.png").convert("RGB")
smooth_gibberish(normal)
normal.resize((2048, 2048), Image.BOX).save(f"{OUT}/normal.jpg", quality=90)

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
copy_foot()
bpy.ops.export_scene.gltf(filepath=TARGET, export_format="GLB", export_tangents=True,
                          export_image_format="AUTO", export_apply=False)
