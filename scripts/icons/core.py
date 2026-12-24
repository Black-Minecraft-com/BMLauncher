import colorsys
import math
import random


def rgb(value):
    if isinstance(value, tuple):
        return value
    value = value.lstrip("#")
    return tuple(int(value[i:i + 2], 16) for i in (0, 2, 4))


def shade(color, factor):
    r, g, b = rgb(color)
    return (
        max(0, min(255, int(r * factor))),
        max(0, min(255, int(g * factor))),
        max(0, min(255, int(b * factor))),
    )


def mix(a, b, t):
    a, b = rgb(a), rgb(b)
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3))


class Noise:
    def __init__(self, seed):
        self.seed = seed

    def at(self, x, y, z):
        return random.Random(hash((self.seed, x, y, z)) & 0xFFFFFFFF).random()


class Palette:
    def __init__(self, mapping):
        self.mapping = {key: rgb(value) for key, value in mapping.items()}

    def get(self, key):
        return self.mapping.get(key)


class VoxelModel:
    def __init__(self, seed=1):
        self.cells = {}
        self.noise = Noise(seed)

    def set(self, x, y, z, color):
        if color is not None:
            self.cells[(x, y, z)] = rgb(color)

    def erase(self, x, y, z):
        self.cells.pop((x, y, z), None)

    def get(self, x, y, z):
        return self.cells.get((x, y, z))

    def box(self, x0, y0, z0, x1, y1, z1, color, variation=0.0):
        for x in range(x0, x1):
            for y in range(y0, y1):
                for z in range(z0, z1):
                    self.set(x, y, z, self.pick(color, variation, x, y, z))

    def carve(self, x0, y0, z0, x1, y1, z1):
        for x in range(x0, x1):
            for y in range(y0, y1):
                for z in range(z0, z1):
                    self.erase(x, y, z)

    def pick(self, color, variation, x, y, z):
        if callable(color):
            color = color(x, y, z)
        if color is None:
            return None
        if variation:
            n = self.noise.at(x, y, z) - 0.5
            return shade(color, 1.0 + n * 2 * variation)
        return rgb(color)

    def recolor(self, x, y, z, color, variation=0.0):
        if (x, y, z) in self.cells:
            self.set(x, y, z, self.pick(color, variation, x, y, z))

    def sphere(self, cx, cy, cz, radius, color, variation=0.0):
        r = int(math.ceil(radius))
        for x in range(int(cx - r), int(cx + r) + 1):
            for y in range(int(cy - r), int(cy + r) + 1):
                for z in range(int(cz - r), int(cz + r) + 1):
                    d = (x + .5 - cx) ** 2 + (y + .5 - cy) ** 2 + (z + .5 - cz) ** 2
                    if d <= radius * radius:
                        self.set(x, y, z, self.pick(color, variation, x, y, z))

    def bounds(self):
        xs = [c[0] for c in self.cells]
        ys = [c[1] for c in self.cells]
        zs = [c[2] for c in self.cells]
        return (min(xs), min(ys), min(zs)), (max(xs) + 1, max(ys) + 1, max(zs) + 1)

    def face(self, side, rows, palette, origin=(0, 0, 0), box=None):
        if box:
            (bx0, by0, bz0), (bx1, by1, bz1) = box[:3], box[3:]
        else:
            (bx0, by0, bz0), (bx1, by1, bz1) = self.bounds()
        pal = palette if isinstance(palette, Palette) else Palette(palette)
        ox, oy, oz = origin
        for r, row in enumerate(rows):
            for c, ch in enumerate(row):
                color = pal.get(ch)
                if color is None:
                    continue
                if side == "+x":
                    x, y, z = bx1 - 1, by1 - 1 - c - oy, bz1 - 1 - r - oz
                elif side == "+y":
                    x, y, z = bx0 + c + ox, by1 - 1, bz1 - 1 - r - oz
                else:
                    x, y, z = bx0 + r + ox, by1 - 1 - c - oy, bz1 - 1
                if (x, y, z) in self.cells:
                    self.set(x, y, z, color)

    def sprite(self, rows, palette, x0=0, y0=0, z0=0, thickness=2, edge=0.78):
        pal = palette if isinstance(palette, Palette) else Palette(palette)
        height = len(rows)
        for r, row in enumerate(rows):
            for c, ch in enumerate(row):
                color = pal.get(ch)
                if color is None:
                    continue
                for t in range(thickness):
                    shaded = color if t == thickness - 1 else shade(color, edge + 0.1)
                    self.set(x0 + c, y0 + t, z0 + height - 1 - r, shaded)

    def merge(self, other, dx=0, dy=0, dz=0):
        for (x, y, z), color in other.cells.items():
            self.cells[(x + dx, y + dy, z + dz)] = color


class PixelCanvas:
    def __init__(self, size=16):
        self.size = size
        self.cells = {}

    def fill(self, predicate, color):
        for c in range(self.size):
            for r in range(self.size):
                a = (c + r + 1) / math.sqrt(2)
                b = (c - r) / math.sqrt(2)
                if predicate(a, b, c, r):
                    self.cells[(c, r)] = rgb(color(a, b) if callable(color) else color)

    def set(self, c, r, color):
        self.cells[(c, r)] = rgb(color)

    def bevel(self, light=1.18, dark=0.8):
        out = {}
        for (c, r), col in self.cells.items():
            if (c - 1, r) not in self.cells or (c, r + 1) not in self.cells:
                col = shade(col, light)
            elif (c + 1, r) not in self.cells or (c, r - 1) not in self.cells:
                col = shade(col, dark)
            out[(c, r)] = col
        self.cells = out

    def stamp(self, model, x0=0, y0=0, z0=0, thickness=2, lift=0.446):
        for (c, r), col in self.cells.items():
            for t in range(thickness):
                model.set(x0 + c, y0 + t, z0 + r + int(round(c * lift)), col if t == thickness - 1 else shade(col, 0.88))
