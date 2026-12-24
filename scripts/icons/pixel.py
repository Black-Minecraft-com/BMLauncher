from core import shade, mix
from registry import Symbol, registry

FUR = "#8d9198"
FUR_DARK = "#6f737a"
FUR_LIGHT = "#a6aab1"
INNER = "#c99ba3"
EYE = "#c3d66a"
NOSE = "#d68b98"
DARK = "#2a2226"

FACE = [
    "..........",
    "..........",
    ".ee....ee.",
    ".ep....pe.",
    "..........",
    "....nn....",
    "...mnnm...",
    "..........",
]
FACE_PAL = {"e": EYE, "p": DARK, "n": NOSE, "m": DARK}


def fur(m, base=FUR, spread=0.12):
    def pick(x, y, z):
        return shade(base, 1 - spread / 2 + m.noise.at(x, y, z) * spread)
    return pick


def head(m, x, y, z, w=10, d=7, h=8):
    m.box(x, y, z, x + w, y + d, z + h, fur(m))
    for ex in (x + 1, x + w - 4):
        m.box(ex, y + 1, z + h, ex + 3, y + d - 2, z + h + 1, fur(m))
        m.box(ex + 1, y + 1, z + h + 1, ex + 3, y + d - 2, z + h + 2, fur(m))
        m.box(ex + 2, y + 1, z + h + 2, ex + 3, y + d - 2, z + h + 3, fur(m))
        m.box(ex + 1, y + d - 2, z + h, ex + 2, y + d - 1, z + h + 1, INNER)
        m.box(ex + 1, y + d - 2, z + h + 1, ex + 2, y + d - 1, z + h + 2, INNER)


@registry.register
class PixelHead(Symbol):
    id = "pixel_head"
    tags = ("pixel", "cat", "mascot", "face")
    seed = 61

    def build(self, m):
        head(m, 0, 0, 0)
        m.face("+y", FACE, FACE_PAL, box=(0, 0, 0, 10, 7, 8))
        for z in (2, 3):
            m.set(-1, 6, z, FUR_LIGHT)
            m.set(10, 6, z, FUR_LIGHT)
        m.set(-1, 6, 3, FUR_LIGHT)
        m.set(10, 6, 3, FUR_LIGHT)


@registry.register
class PixelSit(Symbol):
    id = "pixel_sit"
    tags = ("pixel", "cat", "mascot", "sitting")
    seed = 62

    def build(self, m):
        m.box(2, 1, 0, 8, 6, 7, fur(m))
        m.box(2, 6, 0, 4, 8, 2, fur(m, FUR_LIGHT))
        m.box(6, 6, 0, 8, 8, 2, fur(m, FUR_LIGHT))
        m.box(3, 6, 2, 7, 7, 6, fur(m, FUR_LIGHT, 0.08))
        m.box(3, -4, 0, 5, 1, 2, fur(m, FUR_DARK))
        m.box(3, -4, 2, 5, -2, 6, fur(m, FUR_DARK))
        m.box(3, -4, 5, 5, -3, 6, fur(m, FUR_LIGHT))
        head(m, 0, 0, 7)
        m.face("+y", FACE, FACE_PAL, box=(0, 0, 7, 10, 7, 15))
        m.box(0, 0, 7, 10, 7, 8, fur(m, FUR_LIGHT))
        m.recolor(5, 6, 7, FUR_LIGHT)


@registry.register
class PixelCrate(Symbol):
    id = "pixel_crate"
    tags = ("pixel", "cat", "mascot", "crate", "box")
    seed = 63

    def build(self, m):
        wood = lambda x, y, z: shade("#b88a50", 0.9 + m.noise.at(x, y, z) * 0.18)
        m.box(0, 0, 0, 12, 10, 6, wood)
        m.box(0, 0, 0, 12, 10, 1, "#6f4a1c")
        for x in (0, 11):
            m.box(x, 0, 0, x + 1, 10, 6, "#8f6a38")
        for y in (0, 9):
            m.box(0, y, 0, 12, y + 1, 6, "#8f6a38")
        for z in (2,):
            m.box(0, 9, z, 12, 10, z + 1, "#7a5a2e")
            m.box(11, 0, z, 12, 10, z + 1, "#7a5a2e")
        m.carve(1, 1, 5, 11, 9, 6)
        m.box(1, 1, 5, 11, 9, 6, "#4a3418")
        m.box(1, 3, 4, 11, 7, 12, fur(m))
        m.box(1, 3, 10, 11, 7, 11, fur(m))
        m.carve(1, 3, 4, 11, 9, 5)
        m.box(2, 3, 12, 5, 6, 13, fur(m))
        m.box(7, 3, 12, 10, 6, 13, fur(m))
        m.box(3, 3, 13, 5, 6, 14, fur(m))
        m.box(7, 3, 13, 9, 6, 14, fur(m))
        m.set(4, 5, 14, fur(m)(4, 5, 14))
        m.box(4, 6, 12, 5, 7, 13, INNER)
        m.box(8, 6, 12, 9, 7, 13, INNER)
        m.face("+y", [
            "..........",
            ".ee....ee.",
            ".ep....pe.",
            "..........",
            "....nn....",
            "...mnnm...",
        ], FACE_PAL, origin=(0, 0, 0), box=(1, 3, 6, 11, 7, 12))
        m.box(3, 9, 5, 5, 11, 7, fur(m, FUR_LIGHT))
        m.box(7, 9, 5, 9, 11, 7, fur(m, FUR_LIGHT))


@registry.register
class PixelLoaf(Symbol):
    id = "pixel_loaf"
    tags = ("pixel", "cat", "mascot", "sleeping", "cozy")
    seed = 64

    def build(self, m):
        m.box(0, 0, 0, 10, 9, 6, fur(m, FUR_DARK, 0.12))
        for x in (0, 9):
            m.erase(x, 0, 5)
            m.erase(x, 0, 4)
            m.erase(x, 8, 5)
        m.box(1, 0, 5, 9, 8, 6, fur(m, FUR_DARK, 0.12))
        head(m, 0, 8, 0, 10, 7, 8)
        m.face("+y", [
            "..........",
            "..........",
            ".kkk..kkk.",
            "..........",
            "....nn....",
            "...mnnm...",
            "..........",
            "..........",
        ], {"k": DARK, "n": NOSE, "m": DARK}, box=(0, 8, 0, 10, 15, 8))
        m.box(10, 1, 0, 12, 9, 2, fur(m, FUR_DARK))
        m.box(10, 7, 0, 12, 13, 2, fur(m, FUR_DARK))
        m.box(11, 11, 2, 12, 13, 3, fur(m, FUR_LIGHT))
