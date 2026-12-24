from core import shade, mix, Palette
from registry import Symbol, registry

N = 8


def cube(model, color, variation=0.07, size=N):
    model.box(0, 0, 0, size, size, size, color, variation)


STONE = "#8d8d90"
PLANK = "#b88a50"
PLANK_DARK = "#8f6a38"


def plank_color(model):
    def pick(x, y, z):
        row = z // 2
        base = PLANK if row % 2 == 0 else shade(PLANK, 0.93)
        if z % 2 == 0:
            base = shade(base, 0.86)
        n = model.noise.at(x, y, z) - 0.5
        return shade(base, 1 + n * 0.1)
    return pick


@registry.register
class GrassBlock(Symbol):
    id = "grass_block"
    tags = ("block", "grass", "nature", "overworld")
    seed = 11

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            if z == 7:
                return shade("#5fae3c", 0.9 + n * 0.25)
            if z == 6 and n < 0.55:
                return shade("#559f36", 0.9 + n * 0.2)
            return shade("#86592f", 0.85 + n * 0.3)
        cube(m, color, 0)


@registry.register
class Dirt(Symbol):
    id = "dirt"
    tags = ("block", "dirt", "overworld")
    seed = 12

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            if n < 0.12:
                return "#6a4524"
            if n > 0.9:
                return "#9a6b3f"
            return shade("#86592f", 0.92 + n * 0.16)
        cube(m, color, 0)


@registry.register
class Stone(Symbol):
    id = "stone"
    tags = ("block", "stone", "overworld")
    seed = 13

    def build(self, m):
        cube(m, STONE, 0.1)


@registry.register
class Cobblestone(Symbol):
    id = "cobblestone"
    tags = ("block", "stone", "overworld")
    seed = 14

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            lump = (x // 2 + y // 2 + z // 2) % 2
            base = "#8a8a8d" if lump else "#9b9b9e"
            if n < 0.2:
                return "#5f5f63"
            return shade(base, 0.9 + n * 0.2)
        cube(m, color, 0)


@registry.register
class OakPlanks(Symbol):
    id = "oak_planks"
    tags = ("block", "wood", "planks", "overworld")
    seed = 15

    def build(self, m):
        cube(m, plank_color(m), 0)


@registry.register
class OakLog(Symbol):
    id = "oak_log"
    tags = ("block", "wood", "log", "nature", "overworld")
    seed = 16

    def build(self, m):
        def bark(x, y, z):
            n = m.noise.at(x, y, z)
            col = (x + y) % 3
            base = ("#6b4f2c", "#5c4324", "#765732")[col]
            return shade(base, 0.9 + n * 0.2)
        cube(m, bark, 0)
        ring = [
            "dddddddd",
            "dllllllL",
            "dlddddlL",
            "dldllddL",
            "dldllddL",
            "dlddddlL",
            "dllllllL",
            "dddddddd",
        ]
        m.face("+z", [r.replace("L", "l") for r in ring], {"d": "#a5804a", "l": "#c9a566"})


@registry.register
class CraftingTable(Symbol):
    id = "crafting_table"
    tags = ("block", "workbench", "wood", "crafting")
    seed = 17

    def build(self, m):
        cube(m, plank_color(m), 0)
        m.face("+z", [
            "dddddddd",
            "dlllllld",
            "dlcdcdld",
            "dldcdcld",
            "dlcdcdld",
            "dldcdcld",
            "dlllllld",
            "dddddddd",
        ], {"d": "#6e4a24", "l": "#c39a5c", "c": "#d9b377"})
        m.face("+y", [
            "dddddddd",
            "dmmddnnd",
            "dmmddnnd",
            "dsssdrrd",
            "dsssdrrd",
            "dttdddsd",
            "dttdddsd",
            "dddddddd",
        ], {"d": "#6e4a24", "m": "#7a7e86", "n": "#4a4d54", "s": "#a07a42", "r": "#b94a3c", "t": "#c8c8cc"})
        m.face("+x", [
            "dddddddd",
            "dppppppd",
            "dpbbbbpd",
            "dpbyybpd",
            "dpbbbbpd",
            "dppppppd",
            "dppppppd",
            "dddddddd",
        ], {"d": "#6e4a24", "p": "#a97c44", "b": "#8a5f30", "y": "#d9b377"})


@registry.register
class Furnace(Symbol):
    id = "furnace"
    tags = ("block", "smelting", "stone", "fire")
    seed = 18

    def build(self, m):
        cube(m, STONE, 0.09)
        m.face("+z", [
            "dddddddd",
            "dsssssss",
            "dsddddsd",
            "dsddddsd",
            "dsddddsd",
            "dsddddsd",
            "dsssssss",
            "dddddddd",
        ], {"d": "#6d6d71", "s": "#a2a2a6"})
        m.face("+y", [
            "dddddddd",
            "dsssssss",
            "dkkkkkkd",
            "dkkkkkkd",
            "dkookkkd",
            "dkoyookd",
            "dsssssss",
            "dddddddd",
        ], {"d": "#6d6d71", "s": "#9a9a9e", "k": "#1f1f24", "o": "#e8641c", "y": "#ffd23f"})
        m.face("+x", [
            "dddddddd",
            "dsssssss",
            "dsssssss",
            "dsssssss",
            "dsssssss",
            "dsssssss",
            "dsssssss",
            "dddddddd",
        ], {"d": "#6d6d71", "s": "#8d8d91"})


@registry.register
class Chest(Symbol):
    id = "chest"
    tags = ("block", "storage", "wood", "loot")
    seed = 19

    def build(self, m):
        wood = lambda x, y, z: shade("#a8732f", 0.9 + m.noise.at(x, y, z) * 0.2)
        m.box(0, 0, 0, 8, 7, 7, wood)
        m.box(0, 0, 0, 8, 7, 1, "#6f4a1c")
        m.box(0, 0, 3, 8, 7, 4, "#5d3d17")
        for x in (0, 7):
            m.box(x, 0, 0, x + 1, 7, 7, "#6f4a1c")
        m.box(3, 6, 2, 5, 7, 5, "#3a3a40")
        m.box(3, 6, 3, 5, 7, 4, "#f1c93a")
        m.box(3, 6, 4, 5, 7, 5, "#d7a92a")
        m.box(0, 0, 6, 8, 7, 7, "#a8732f", 0.06)


@registry.register
class Bookshelf(Symbol):
    id = "bookshelf"
    tags = ("block", "books", "wood", "enchanting")
    seed = 20

    def build(self, m):
        cube(m, plank_color(m), 0)
        shelf = [
            "pppppppp",
            "abcdaecb",
            "abcdaecb",
            "pppppppp",
            "ecbadcea",
            "ecbadcea",
            "pppppppp",
            "pppppppp",
        ]
        pal = {"p": "#b88a50", "a": "#a33b34", "b": "#d6b25a", "c": "#3f6aa8", "d": "#5a9a4a", "e": "#7a4a8c"}
        m.face("+y", shelf, pal)
        m.face("+x", [r[::-1] for r in shelf], pal)


@registry.register
class Tnt(Symbol):
    id = "tnt"
    tags = ("block", "explosive", "redstone", "danger")
    seed = 21

    def build(self, m):
        cube(m, "#d1392d", 0.06)
        m.box(0, 0, 3, 8, 8, 6, "#efe8dc", 0.03)
        for x in range(0, 8):
            for z in (4,):
                if x in (1, 2, 4, 5, 6):
                    m.recolor(x, 7, z, "#2b2b30")
        for y in range(0, 8):
            if y in (1, 2, 4, 5, 6):
                m.recolor(7, y, 4, "#2b2b30")
        m.face("+z", [
            "dddddddd",
            "dllllllL",
            "dlllgllL",
            "dllggllL",
            "dllllllL",
            "dllllllL",
            "dllllllL",
            "dddddddd",
        ], {"d": "#9a2a22", "l": "#c8c2b6", "L": "#c8c2b6", "g": "#2b2b30"})


@registry.register
class DiamondOre(Symbol):
    id = "diamond_ore"
    tags = ("block", "ore", "diamond", "mining", "stone")
    seed = 22

    def build(self, m):
        cube(m, STONE, 0.09)
        pal = {"d": "#33d7d0", "l": "#a6fff6", "k": "#1a9a98"}
        m.face("+y", [
            "........",
            ".dl.....",
            ".dk..dl.",
            "....dk..",
            "..dl....",
            "..dk..dl",
            ".....dk.",
            "........",
        ], pal)
        m.face("+x", [
            "........",
            "..dl....",
            "..dk..dl",
            ".....dk.",
            ".dl.....",
            ".dk.dl..",
            ".....dk.",
            "........",
        ], pal)
        m.face("+z", [
            "........",
            "..dl..d.",
            "..dk.dl.",
            "......k.",
            "dl......",
            "dk..dl..",
            "....dk..",
            "........",
        ], pal)


@registry.register
class Pumpkin(Symbol):
    id = "pumpkin"
    tags = ("block", "pumpkin", "halloween", "farm")
    seed = 23

    def build(self, m):
        def rib(x, y, z):
            base = "#d9811e" if (x + y) % 3 else "#bf6b14"
            return shade(base, 0.94 + m.noise.at(x, y, z) * 0.1)
        cube(m, rib, 0)
        m.box(3, 3, 8, 5, 5, 10, "#4f7a2a")
        m.box(4, 4, 10, 5, 5, 11, "#3f6a22")
        m.face("+y", [
            "........",
            "........",
            ".kk..kk.",
            ".kk..kk.",
            "........",
            ".k.kk.k.",
            ".kkkkkk.",
            "........",
        ], {"k": "#3a1f08"})


@registry.register
class Obsidian(Symbol):
    id = "obsidian"
    tags = ("block", "nether", "portal", "dark")
    seed = 24

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            if n > 0.86:
                return "#5a3c8a"
            if n < 0.25:
                return "#120a1e"
            return shade("#1d1230", 0.9 + n * 0.5)
        cube(m, color, 0)


@registry.register
class Sand(Symbol):
    id = "sand"
    tags = ("block", "desert", "beach")
    seed = 25

    def build(self, m):
        cube(m, "#e2d298", 0.06)


@registry.register
class Bricks(Symbol):
    id = "bricks"
    tags = ("block", "brick", "build", "red")
    seed = 26

    def build(self, m):
        def color(x, y, z):
            row = z // 2
            line = z % 2 == 0
            shift = 2 if row % 2 else 0
            col = (x + y + shift) % 4
            if line or col == 0:
                return "#bfb3a6"
            return shade("#a84a3c", 0.92 + m.noise.at(x, y, z) * 0.16)
        cube(m, color, 0)


@registry.register
class GoldBlock(Symbol):
    id = "gold_block"
    tags = ("block", "gold", "treasure", "rich")
    seed = 27

    def build(self, m):
        def color(x, y, z):
            edge = (x in (0, 7)) + (y in (0, 7)) + (z in (0, 7))
            base = "#f6d03c"
            if edge >= 2:
                base = "#d9a620"
            elif (x + y + z) % 5 == 0:
                base = "#fff2a0"
            return shade(base, 0.96 + m.noise.at(x, y, z) * 0.08)
        cube(m, color, 0)


@registry.register
class Glowstone(Symbol):
    id = "glowstone"
    tags = ("block", "light", "nether", "glow")
    seed = 28

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            if n > 0.75:
                return "#fff0a8"
            if n < 0.25:
                return "#c8842a"
            return shade("#eeb54a", 0.9 + n * 0.3)
        cube(m, color, 0)
