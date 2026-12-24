from core import shade, mix
from registry import Symbol, registry


def mottled(m, base, spread=0.18):
    def pick(x, y, z):
        return shade(base, 1 - spread / 2 + m.noise.at(x, y, z) * spread)
    return pick


@registry.register
class Creeper(Symbol):
    id = "creeper"
    tags = ("mob", "creeper", "hostile", "explosive", "green")
    seed = 51

    def build(self, m):
        green = mottled(m, "#4fb04a", 0.3)
        m.box(1, 2, 3, 7, 6, 9, green)
        for x in (1, 5):
            for y in (2, 4):
                m.box(x, y, 0, x + 2, y + 2, 3, green)
        m.box(0, 0, 9, 8, 8, 17, green)
        m.face("+y", [
            "........",
            "........",
            ".kk..kk.",
            ".kk..kk.",
            "...kk...",
            "..kkkk..",
            "..kkkk..",
            "..k..k..",
        ], {"k": "#0e2a12"}, box=(0, 0, 9, 8, 8, 17))


@registry.register
class Zombie(Symbol):
    id = "zombie"
    tags = ("mob", "zombie", "hostile", "undead")
    seed = 52

    def build(self, m):
        skin = mottled(m, "#5f9a4a", 0.2)
        m.box(1, 2, 0, 4, 6, 4, mottled(m, "#3a3f9a", 0.16))
        m.box(4, 2, 0, 7, 6, 4, mottled(m, "#34388c", 0.16))
        m.box(1, 2, 4, 7, 6, 11, mottled(m, "#2f98b4", 0.14))
        m.box(-1, 2, 9, 1, 10, 11, skin)
        m.box(7, 2, 9, 9, 10, 11, skin)
        m.box(-1, 2, 9, 1, 4, 11, mottled(m, "#2f98b4", 0.14))
        m.box(7, 2, 9, 9, 4, 11, mottled(m, "#2f98b4", 0.14))
        m.box(0, 0, 11, 8, 8, 19, skin)
        m.face("+y", [
            "........",
            "........",
            ".dd..dd.",
            ".bb..bb.",
            "...dd...",
            "..dddd..",
            "..d..d..",
            "........",
        ], {"d": "#2d5a26", "b": "#3b6ad0"}, box=(0, 0, 11, 8, 8, 19))


@registry.register
class Skeleton(Symbol):
    id = "skeleton"
    tags = ("mob", "skeleton", "hostile", "undead", "bone")
    seed = 53

    def build(self, m):
        bone = mottled(m, "#d9d9d0", 0.1)
        m.box(2, 3, 0, 4, 5, 5, bone)
        m.box(4, 3, 0, 6, 5, 5, bone)
        m.box(1, 2, 5, 7, 6, 11, lambda x, y, z: "#3b3b40" if z % 2 == 0 else shade("#d9d9d0", 0.95))
        m.box(3, 2, 5, 5, 6, 11, bone)
        m.box(-1, 3, 4, 1, 5, 11, bone)
        m.box(7, 3, 4, 9, 5, 11, bone)
        m.box(0, 0, 11, 8, 8, 19, bone)
        m.face("+y", [
            "........",
            "........",
            ".kk..kk.",
            ".kk..kk.",
            "...kk...",
            "........",
            ".k.kk.k.",
            "..kkkk..",
        ], {"k": "#2a2a30"}, box=(0, 0, 11, 8, 8, 19))


@registry.register
class Pig(Symbol):
    id = "pig"
    tags = ("mob", "pig", "passive", "farm", "animal")
    seed = 54

    def build(self, m):
        pink = mottled(m, "#f2a3a8", 0.12)
        m.box(0, 0, 3, 8, 9, 9, pink)
        for x in (0, 6):
            for y in (0, 7):
                m.box(x, y, 0, x + 2, y + 2, 3, mottled(m, "#e68e96", 0.12))
        m.box(1, 9, 4, 7, 13, 10, pink)
        m.box(2, 13, 4, 6, 14, 7, mottled(m, "#f7b9be", 0.08))
        m.set(3, 13, 5, "#a8505a")
        m.set(4, 13, 5, "#a8505a")
        m.face("+y", [
            "......",
            ".k..k.",
            "......",
        ], {"k": "#2a1a1c"}, box=(1, 9, 7, 7, 13, 10))


@registry.register
class Slime(Symbol):
    id = "slime"
    tags = ("mob", "slime", "hostile", "jelly", "green")
    seed = 55

    def build(self, m):
        def gel(x, y, z):
            n = m.noise.at(x, y, z)
            edge = (x in (0, 9)) + (y in (0, 9)) + (z in (0, 9))
            c = "#8ae363" if edge >= 2 else "#6fcf4c"
            return shade(c, 0.92 + n * 0.16)
        m.box(0, 0, 0, 10, 10, 10, gel)
        m.carve(0, 0, 0, 1, 1, 1)
        m.carve(9, 0, 0, 10, 1, 1)
        m.carve(0, 9, 0, 1, 10, 1)
        m.carve(9, 9, 0, 10, 10, 1)
        m.face("+y", [
            "..........",
            "..........",
            "..kk..kk..",
            "..kk..kk..",
            "..........",
            "....kk....",
            "..........",
            "..........",
            "..........",
            "..........",
        ], {"k": "#1d4a1a"}, box=(0, 0, 0, 10, 10, 10))
        m.box(2, 2, 10, 5, 5, 11, "#9ff07a")


@registry.register
class Enderman(Symbol):
    id = "enderman"
    tags = ("mob", "enderman", "end", "teleport", "tall")
    seed = 56

    def build(self, m):
        dark = mottled(m, "#1a1620", 0.25)
        m.box(1, 2, 0, 3, 4, 9, dark)
        m.box(5, 2, 0, 7, 4, 9, dark)
        m.box(1, 1, 9, 7, 5, 14, dark)
        m.box(0, 2, 5, 1, 4, 14, dark)
        m.box(7, 2, 5, 8, 4, 14, dark)
        m.box(0, 0, 14, 8, 6, 20, dark)
        m.face("+y", [
            "........",
            "........",
            ".pp..pp.",
            ".ww..ww.",
            "........",
            "........",
        ], {"p": "#c868ff", "w": "#f0d4ff"}, box=(0, 0, 14, 8, 6, 20))


@registry.register
class Chicken(Symbol):
    id = "chicken"
    tags = ("mob", "chicken", "passive", "farm", "bird")
    seed = 57

    def build(self, m):
        white = mottled(m, "#f4f2ee", 0.08)
        m.box(1, 1, 3, 7, 8, 8, white)
        m.box(0, 2, 4, 1, 6, 7, mottled(m, "#e2dfd8", 0.08))
        m.box(7, 2, 4, 8, 6, 7, mottled(m, "#e2dfd8", 0.08))
        m.box(2, 0, 7, 6, 3, 9, white)
        m.box(2, 8, 4, 6, 9, 8, mottled(m, "#e2dfd8", 0.08))
        m.box(2, 8, 5, 6, 9, 6, "#e2dfd8")
        m.box(2, 5, 8, 6, 9, 13, white)
        m.box(3, 5, 12, 5, 8, 13, "#d9302c")
        m.box(3, 9, 9, 5, 11, 10, "#f2b92a")
        m.box(3, 9, 8, 5, 10, 9, "#f2b92a")
        m.box(4, 9, 7, 5, 10, 8, "#d9302c")
        m.set(3, 9, 7, "#d9302c")
        m.set(3, 9, 11, "#1f1f24")
        m.set(5, 9, 11, "#1f1f24")
        m.set(3, 9, 10, "#f2b92a")
        for x in (2, 5):
            m.box(x, 4, 0, x + 1, 5, 3, "#f2b92a")
            m.box(x, 3, 0, x + 2, 6, 1, "#f2b92a")


@registry.register
class Cow(Symbol):
    id = "cow"
    tags = ("mob", "cow", "passive", "farm", "animal")
    seed = 58

    def build(self, m):
        def hide(x, y, z):
            h = (x // 2 * 7 + y // 2 * 13 + z // 2 * 5) % 5
            base = "#f1ede6" if h == 0 or h == 3 else "#4b3428"
            return shade(base, 0.94 + m.noise.at(x, y, z) * 0.12)
        m.box(0, 0, 3, 8, 11, 10, hide)
        for x in (0, 6):
            for y in (0, 9):
                m.box(x, y, 0, x + 2, y + 2, 3, "#4b3428", 0.08)
        m.box(0, 11, 5, 8, 16, 13, lambda x, y, z: shade("#4b3428", 0.94 + m.noise.at(x, y, z) * 0.12))
        m.box(2, 16, 5, 6, 17, 9, "#e7c9b0")
        m.box(-1, 12, 12, 0, 14, 14, "#d8d2c0")
        m.box(8, 12, 12, 9, 14, 14, "#d8d2c0")
        m.set(3, 16, 6, "#7a5a4a")
        m.set(4, 16, 6, "#7a5a4a")
        m.face("+y", [
            "........",
            "........",
            ".wk..kw.",
            ".kk..kk.",
            "........",
            "........",
            "........",
            "........",
        ], {"k": "#1f1816", "w": "#ffffff"}, box=(0, 11, 5, 8, 16, 13))
