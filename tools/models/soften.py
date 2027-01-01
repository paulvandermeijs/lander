"""Third step after finish.py: takes the dents out of the golden tanks of the lander.

    python3 soften.py lander.glb softer.glb

Compares the surface of each tank with a perfectly round one. What differs is
split into rings, which are the same all around, folds, which run up and down,
and dents, which are the rest. The rings and the folds go back into the normal
map and the dents don't. Only the normals in the file change.

Run it on a file once. It needs numpy and Pillow, not Blender.
"""
import io
import json
import struct
import sys

import numpy as np
from PIL import Image

SOURCE, TARGET = sys.argv[1:3]

# Length over which a fold has to run on, in metres.
FOLD_LENGTH = 0.13
# Columns and rows of the unrolled tank.
COLUMNS, ROWS = 720, 360

KINDS = {5126: "<f4", 5123: "<u2", 5125: "<u4"}
WIDTHS = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}


class Model:
    """A .glb file of which the numbers can be changed in place."""

    def __init__(self, path):
        with open(path, "rb") as file:
            data = file.read()
        length = struct.unpack_from("<I", data, 12)[0]
        self.scene = json.loads(data[20:20 + length])
        blob = data[28 + length:]
        self.views = []
        for view in self.scene["bufferViews"]:
            start = view.get("byteOffset", 0)
            self.views.append(bytearray(blob[start:start + view["byteLength"]]))

    def numbers(self, index):
        accessor = self.scene["accessors"][index]
        width = WIDTHS[accessor["type"]]
        values = np.frombuffer(self.views[accessor["bufferView"]], KINDS[accessor["componentType"]],
                               accessor["count"] * width, accessor.get("byteOffset", 0))
        return values.reshape(-1, width)

    def normal_map(self):
        """The number of the view that holds the normal map."""
        texture = self.scene["materials"][0]["normalTexture"]["index"]
        return self.scene["images"][self.scene["textures"][texture]["source"]]["bufferView"]

    def save(self, path):
        blob = bytearray()
        for view, data in zip(self.scene["bufferViews"], self.views):
            view["byteOffset"], view["byteLength"] = len(blob), len(data)
            blob += data + bytes(-len(data) % 4)
        self.scene["buffers"][0]["byteLength"] = len(blob)
        text = json.dumps(self.scene, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        with open(path, "wb") as file:
            file.write(struct.pack("<III", 0x46546C67, 2, 28 + len(text) + len(blob)))
            file.write(struct.pack("<II", len(text), 0x4E4F534A) + text)
            file.write(struct.pack("<II", len(blob), 0x004E4942) + blob)


def unit(vectors):
    return vectors / (np.linalg.norm(vectors, axis=-1, keepdims=True) + 1e-9)


def dot(one, other):
    return (one * other).sum(-1)


def round_tank(points):
    """Fits a round tank: its axis, radius, middle, half height and how square its shoulders are."""
    height = points[:, 1]
    span = np.ptp(height)
    from_middle = np.abs(height - (height.min() + height.max()) / 2)
    wall = from_middle < 0.35 * span
    for _ in range(12):
        x, z = points[wall, 0], points[wall, 2]
        columns = np.stack([2 * x, 2 * z, np.ones_like(x)], -1)
        fit = np.linalg.lstsq(columns, x**2 + z**2, rcond=None)[0]
        axis, radius = fit[:2], np.sqrt(fit[2] + fit[0]**2 + fit[1]**2)
        reach = np.linalg.norm(points[:, [0, 2]] - axis, axis=1)
        wall = (from_middle < 0.25 * span) & (np.abs(reach - radius) < 0.06 * radius)

    body = reach < 1.05 * radius
    low, high = np.percentile(height[body], [0.5, 99.5])
    length = high - low
    best = (np.inf,)
    for middle in (low + high) / 2 + np.linspace(-0.1, 0.1, 9) * length:
        for half in np.linspace(0.42, 0.6, 13) * length:
            for power in np.linspace(1.8, 5, 17):
                rest = 1 - np.abs((height[body] - middle) / half)**power
                profile = np.sqrt(np.clip(rest, 0, 1)) * radius
                error = np.median(np.abs(profile - reach[body]))
                best = min(best, (error, middle, half, power))
    return axis, radius, *best[1:], low, high


def round_normals(points, normals, tank):
    """The normals of the round tank, and which points belong to it."""
    axis, radius, middle, half, power, *_ = tank
    sides = points[:, [0, 2]] - axis
    reach = np.linalg.norm(sides, axis=1)
    level = (points[:, 1] - middle) / half
    # Move every point onto the round tank first, so that no dent is left.
    scale = np.ones(len(points))
    for _ in range(30):
        outside = (scale * reach / radius)**2 + np.abs(scale * level)**power - 1
        slope = (2 * scale * (reach / radius)**2
                 + power * np.abs(level)**power * scale**(power - 1) + 1e-9)
        scale = np.clip(scale - outside / slope, 0.2, 3)
    sideways = 2 * sides * scale[:, None] / radius**2
    upward = np.sign(level) * np.abs(level * scale)**(power - 1) * power / half
    smooth = unit(np.stack([sideways[:, 0], upward, sideways[:, 1]], -1))

    profile = np.sqrt(np.clip(1 - np.abs(level)**power, 0, 1)) * radius
    share = np.clip((0.28 * radius - np.abs(profile - reach)) / (0.04 * radius), 0, 1)
    return smooth, share * (dot(smooth, normals) > 0.2)


def texels(corners, triangles, size):
    """The pixels that the triangles cover: row, column, triangle and place in it."""
    triangle = np.full((size, size), -1)
    place = np.zeros((size, size, 3))
    # A wider first round fills the margin around the islands.
    for margin in (1.5, 0):
        for index, ids in enumerate(triangles):
            a, b, c = corners[ids]
            area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
            if abs(area) < 1e-9:
                continue
            left, top = np.clip(np.floor(corners[ids].min(0) - 2).astype(int), 0, size - 1)
            right, bottom = np.clip(np.ceil(corners[ids].max(0) + 2).astype(int), 0, size - 1)
            x, y = np.meshgrid(np.arange(left, right + 1), np.arange(top, bottom + 1))
            dx, dy = x + 0.5 - a[0], y + 0.5 - a[1]
            second = (dx * (c[1] - a[1]) - dy * (c[0] - a[0])) / area
            third = ((b[0] - a[0]) * dy - (b[1] - a[1]) * dx) / area
            weights = np.stack([1 - second - third, second, third], -1)
            inside = weights.min(-1) >= -min(margin / np.sqrt(abs(area)), 1)
            triangle[y[inside], x[inside]] = index
            place[y[inside], x[inside]] = weights[inside]
    rows, columns = np.nonzero(triangle >= 0)
    return rows, columns, triangle[rows, columns], place[rows, columns]


def blur_along_height(values, rows):
    """Smooths a grid from top to bottom, mirrored at the ends."""
    mirrored = np.concatenate([values, values[::-1]])
    waves = np.fft.fftfreq(len(mirrored))[:, None]
    smooth = np.fft.ifft(np.fft.fft(mirrored, axis=0) * np.exp(-2 * (np.pi * waves * rows)**2), axis=0)
    return smooth.real[:len(values)]


def rings_and_folds(around, upward, column, row, on_tank, fold_rows):
    """Splits the slopes of the surface. Returns the slope of the rings upward
    and that of the folds around the tank, for every pixel."""
    cell = (row * COLUMNS + column)[on_tank]
    grid = (ROWS, COLUMNS)
    count = np.bincount(cell, minlength=ROWS * COLUMNS).reshape(grid)

    def mean(values):
        total = np.bincount(cell, values[on_tank], ROWS * COLUMNS)
        return total.reshape(grid) / np.maximum(count, 1)

    seen = count > 0
    rings = np.array([np.median(line[known]) if known.sum() > 40 else 0
                      for line, known in zip(mean(upward), seen)])
    folds = blur_along_height(mean(around) * seen, fold_rows)
    folds /= np.maximum(blur_along_height(seen.astype(float), fold_rows), 0.05)
    return rings[row], folds[row, column]


def soften(model, mesh, picture):
    """Smooths one tank, in its normals and in the normal map."""
    primitive = mesh["primitives"][0]
    layers = {name: model.numbers(index) for name, index in primitive["attributes"].items()}
    triangles = model.numbers(primitive["indices"]).reshape(-1, 3)
    points = layers["POSITION"].astype(float)
    normals, tangents = layers["NORMAL"].astype(float), layers["TANGENT"].astype(float)
    tank = round_tank(points)
    axis, *_, low, high = tank

    smooth, share = round_normals(points, normals, tank)
    new_normals = unit(normals + (smooth - normals) * share[:, None])
    along = tangents[:, :3] - dot(tangents[:, :3], new_normals)[:, None] * new_normals
    new_tangents = unit(along)
    layers["NORMAL"][:] = new_normals
    layers["TANGENT"][:, :3] = new_tangents

    size = picture.shape[0]
    rows, columns, triangle, place = texels(layers["TEXCOORD_0"] * size, triangles, size)
    corners = triangles[triangle]

    def spread(values):
        return (values[corners] * place[..., None]).sum(1)

    hand = tangents[corners[:, 0], 3:]
    old_normal, old_tangent = spread(normals), spread(tangents[:, :3])
    bumps = picture[rows, columns] / 127.5 - 1
    surface = unit(bumps[:, :1] * old_tangent
                   + bumps[:, 1:2] * np.cross(old_normal, old_tangent) * hand
                   + bumps[:, 2:] * old_normal)

    # The slopes of the surface on the round tank.
    new_normal, new_tangent = spread(new_normals), spread(new_tangents)
    outward = unit(new_normal)
    position = spread(points)
    sides = position[:, [0, 2]] - axis
    around = unit(np.stack([sides[:, 1], np.zeros(len(sides)), -sides[:, 0]], -1))
    upward = np.cross(outward, around)
    upward *= np.sign(upward[:, 1:2] + 1e-9)
    share = np.clip(spread(share[:, None])[:, 0], 0, 1)
    column = (np.arctan2(*sides.T) / (2 * np.pi) % 1 * COLUMNS).astype(int) % COLUMNS
    row = ((position[:, 1] - low) / (high - low) * ROWS).astype(int)
    on_tank = (share > 0.99) & (row >= 0) & (row < ROWS) & (dot(surface, outward) > 0.5)
    rings, folds = rings_and_folds(dot(surface, around), dot(surface, upward), column,
                                   np.clip(row, 0, ROWS - 1), on_tank,
                                   FOLD_LENGTH / (high - low) * ROWS)

    sideways = share * folds + (1 - share) * dot(surface, around)
    rising = share * rings + (1 - share) * dot(surface, upward)
    steepness = np.hypot(sideways, rising)
    limit = np.minimum(1, 0.9 / np.maximum(steepness, 1e-9))
    sideways, rising = sideways * limit, rising * limit
    wanted = (sideways[:, None] * around + rising[:, None] * upward
              + np.sqrt(1 - sideways**2 - rising**2)[:, None] * outward)
    wanted = np.where(share[:, None] > 0.01, wanted, surface)

    sideways = np.cross(new_normal, new_tangent) * hand
    frame = np.stack([new_tangent, sideways, new_normal], -1)
    bumps = unit(np.einsum("nij,nj->ni", np.linalg.pinv(frame), wanted))
    picture[rows, columns] = (bumps + 1) * 127.5
    print(f"SOFTENED {mesh['name']}")


model = Model(SOURCE)
view = model.normal_map()
picture = np.asarray(Image.open(io.BytesIO(model.views[view])).convert("RGB"), "f").copy()
for mesh in model.scene["meshes"]:
    if "tank_" in mesh["name"]:
        soften(model, mesh, picture)
packed = io.BytesIO()
picture = Image.fromarray(picture.round().clip(0, 255).astype("u1"))
picture.save(packed, "JPEG", quality=90, subsampling=0)
model.views[view] = packed.getvalue()
model.save(TARGET)
