import math

from core import PixelCanvas, shade, mix
from registry import Symbol, registry

WOOD = "#8a5a2b"
WOOD_DARK = "#6a4320"


class ToolSymbol(Symbol):
    size = 16

    def canvas(self):
        return PixelCanvas(self.size)

    def handle(self, canvas, top=11.0, start=1.0):
        canvas.fill(
            lambda a, b, c, r: abs(b) < 0.95 and start <= a <= top,
            lambda a, b: WOOD if b < 0 else WOOD_DARK,
        )

    def build(self, m):
        canvas = self.canvas()
        self.draw(canvas)
        canvas.bevel()
        canvas.stamp(m, thickness=3)


@registry.register
class DiamondSword(ToolSymbol):
    id = "diamond_sword"
    tags = ("tool", "weapon", "sword", "diamond", "combat")

    def draw(self, cv):
        n = 15
        for i in range(5, n):
            cv.set(i, i, "#5fe6e0")
            cv.set(i - 1, i, "#bdfdf8")
            cv.set(i, i - 1, "#2ab3b0")
            cv.set(i - 1, i - 1, "#5fe6e0")
            cv.set(i + 1, i - 1, "#1f8f8c")
            cv.set(i - 2, i, "#bdfdf8")
        cv.set(n - 1, n - 1, "#bdfdf8")
        cv.set(n - 2, n - 1, "#bdfdf8")
        for j in range(-4, 5):
            cv.set(4 + j, 4 - j, "#d8a82a")
            cv.set(4 + j, 3 - j, "#a77f1a")
            cv.set(5 + j, 4 - j, "#f1cf56")
        for i in range(1, 4):
            cv.set(i, i, WOOD)
            cv.set(i + 1, i, WOOD_DARK)
        cv.set(0, 0, "#d8a82a")
        cv.set(1, 0, "#a77f1a")
        cv.set(0, 1, "#f1cf56")


@registry.register
class DiamondPickaxe(ToolSymbol):
    id = "diamond_pickaxe"
    tags = ("tool", "pickaxe", "diamond", "mining")

    def draw(self, cv):
        self.handle(cv, top=14.0)
        t = -1.0
        while t <= 1.0:
            for depth, color in ((0, "#7af0ea"), (1, "#42c9c4"), (2, "#2a9a98")):
                a = 10.2 + (1 - t * t) * 3.2 - depth * 0.95
                b = t * 7.2
                c = int(round((a + b) / math.sqrt(2) - 0.5))
                r = int(round((a - b) / math.sqrt(2) - 0.5))
                if 0 <= c < 16 and 0 <= r < 16:
                    cv.set(c, r, color)
            t += 0.015


@registry.register
class IronAxe(ToolSymbol):
    id = "iron_axe"
    tags = ("tool", "axe", "iron", "wood")

    def draw(self, cv):
        self.handle(cv, top=12.5)

        def head(a, b, c, r):
            d = -b
            return 0 <= d <= 6.6 and abs(a - 10.4) <= 1.2 + 0.62 * d

        cv.fill(head, lambda a, b: "#f1f3f6" if -b > 5.2 else ("#c4c8d0" if -b > 3 else "#8e929b"))


@registry.register
class IronShovel(ToolSymbol):
    id = "iron_shovel"
    tags = ("tool", "shovel", "iron", "dig")

    def draw(self, cv):
        self.handle(cv, top=12.0)

        def blade(a, b, c, r):
            return ((a - 11.8) / 3.6) ** 2 + (b / 3.1) ** 2 <= 1

        cv.fill(blade, lambda a, b: "#e4e6ea" if a > 12.6 else ("#b8bcc4" if a > 11.0 else "#8e929b"))


@registry.register
class Bow(ToolSymbol):
    id = "bow"
    tags = ("tool", "weapon", "bow", "ranged", "archery")

    def plot(self, cv, a, b, color, block=1):
        c = int(round((a + b) / math.sqrt(2) - 0.5))
        r = int(round((a - b) / math.sqrt(2) - 0.5))
        for dc in range(block):
            for dr in range(block):
                if 0 <= c + dc < 16 and 0 <= r + dr < 16:
                    cv.set(c + dc, r + dr, color)

    def draw(self, cv):
        t = -1.0
        while t <= 1.0:
            self.plot(cv, 8.6, t * 7.0, "#efe8d8")
            t += 0.01
        t = -1.0
        while t <= 1.0:
            a = 8.6 + (1 - t * t) * 4.4
            b = t * 7.0
            self.plot(cv, a, b, "#8a5a2b", 2)
            t += 0.01
        t = -1.0
        while t <= 1.0:
            a = 8.6 + (1 - t * t) * 4.4 + 0.5
            b = t * 7.0
            self.plot(cv, a, b, "#c28a48", 1)
            t += 0.01


@registry.register
class Torch(Symbol):
    id = "torch"
    tags = ("light", "torch", "fire", "item")
    seed = 31

    def build(self, m):
        m.box(0, 0, 0, 2, 2, 9, lambda x, y, z: "#9a6a32" if (x + z) % 2 else "#7a4f22")
        m.box(0, 0, 9, 2, 2, 10, "#3a3330")
        m.box(0, 0, 10, 2, 2, 11, "#ffb02e")
        m.box(0, 0, 11, 2, 2, 12, "#ffe36a")
        m.box(0, 0, 12, 1, 1, 13, "#fff6b0")
        m.recolor(1, 1, 10, "#ff8a1c")


@registry.register
class Lantern(Symbol):
    id = "lantern"
    tags = ("light", "lantern", "iron", "item")
    seed = 32

    def build(self, m):
        m.box(0, 0, 0, 6, 6, 1, "#3d3f46")
        m.box(0, 0, 1, 6, 6, 5, "#ffd45a", 0.08)
        for x in (0, 5):
            for y in (0, 5):
                m.box(x, y, 1, x + 1, y + 1, 5, "#3d3f46")
        m.box(0, 0, 5, 6, 6, 6, "#3d3f46")
        m.box(1, 1, 6, 5, 5, 7, "#4b4e57")
        m.box(2, 2, 7, 4, 4, 8, "#3d3f46")
        for x, y in ((2, 2), (3, 2), (2, 3), (3, 3)):
            m.set(x, y, 8, "#3d3f46")
        m.box(2, 2, 3, 4, 4, 4, "#fff4b8")


@registry.register
class Potion(Symbol):
    id = "potion"
    tags = ("potion", "alchemy", "brewing", "magic", "item")
    seed = 33

    def build(self, m):
        def liquid(x, y, z):
            return "#4aa3e8" if z < 2 else "#3b86c9"
        m.sphere(3.5, 3.5, 2.8, 3.6, liquid, 0.05)
        m.box(2, 2, 5, 5, 5, 7, "#d7ecf6")
        m.box(2, 2, 7, 5, 5, 8, "#b98a50")
        m.box(2, 2, 8, 5, 5, 9, "#8a5a2b")
        m.recolor(2, 2, 3, "#bfe1ff")
        m.recolor(2, 3, 4, "#bfe1ff")


@registry.register
class Compass(Symbol):
    id = "compass"
    tags = ("item", "compass", "navigation", "explore")
    seed = 34

    def build(self, m):
        for x in range(12):
            for z in range(12):
                d = ((x - 5.5) ** 2 + (z - 5.5) ** 2) ** 0.5
                if d > 6.0:
                    continue
                for y in range(3):
                    m.set(x, y, z, "#9a7420" if y < 2 else "#c99a2c")
                if d > 4.8:
                    m.set(x, 2, z, "#e0b43a")
                else:
                    m.set(x, 2, z, "#f1ecdc" if d > 0.9 else "#d9d2bc")
        for z in range(1, 11):
            w = 2 if 3 <= z <= 8 else 1
            col = "#d33a30" if z >= 6 else "#2e3036"
            for x in range(6 - w, 6 + w - (1 if w == 1 else 0)):
                m.set(x, 2, z, col)
        m.set(5, 2, 5, "#f3d64a")
        m.set(6, 2, 5, "#f3d64a")
        for x, z in ((5, 10), (5, 1), (1, 5), (10, 5)):
            m.set(x, 2, z, "#5a4a22")
        m.box(4, 1, 12, 8, 3, 13, "#9a7420")
        m.box(5, 1, 13, 7, 3, 14, "#c99a2c")


@registry.register
class EnderPearl(Symbol):
    id = "ender_pearl"
    tags = ("item", "ender", "teleport", "magic", "end")
    seed = 35

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            if n > 0.82:
                return "#6fe3b8"
            if n < 0.2:
                return "#0f4a40"
            return shade("#1f8a72", 0.85 + n * 0.3)
        m.sphere(4, 4, 4, 4.2, color)


@registry.register
class Emerald(Symbol):
    id = "emerald"
    tags = ("item", "gem", "emerald", "trade", "villager")
    seed = 36

    def build(self, m):
        from core import PixelCanvas
        cv = PixelCanvas(14)
        cx, cy = 6.5, 6.5

        def gem(a, b, c, r):
            dx, dy = c + 0.5 - cx, r + 0.5 - cy
            return abs(dx) / 5.8 + abs(dy) / 6.6 <= 1.0 - 0.0 and abs(dx) + abs(dy) <= 8.2

        def color(c, r):
            dx, dy = c + 0.5 - cx, r + 0.5 - cy
            if abs(dx) < 2.2 and abs(dy) < 2.6:
                return "#9bf5b6"
            if dx + dy < 0:
                return "#41c46c"
            return "#1f8f4a" if dx - dy < 0 else "#176f3b"

        for c in range(14):
            for r in range(14):
                if gem(0, 0, c, r):
                    cv.set(c, r, color(c, r))
        cv.stamp(m, thickness=3, lift=0)


@registry.register
class Book(Symbol):
    id = "book"
    tags = ("item", "book", "enchanting", "knowledge", "library")
    seed = 37

    def build(self, m):
        m.box(0, 0, 0, 9, 7, 3, "#efe6cf")
        m.box(0, 0, 0, 9, 1, 3, "#7a1f3a")
        m.box(0, 0, 0, 9, 7, 1, "#7a1f3a")
        m.box(0, 0, 2, 9, 7, 3, "#8e2744")
        m.box(0, 0, 2, 1, 7, 3, "#5e1730")
        m.box(2, 2, 2, 7, 5, 3, "#d6ab3c")
        m.box(3, 3, 2, 6, 4, 3, "#8e2744")
        m.recolor(4, 3, 2, "#f1d47a")
