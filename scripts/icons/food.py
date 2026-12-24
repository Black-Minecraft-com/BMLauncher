from core import shade, mix
from registry import Symbol, registry


@registry.register
class Apple(Symbol):
    id = "apple"
    tags = ("food", "apple", "fruit", "red")
    seed = 41

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            c = "#d9302c" if z > 2 else "#b82622"
            return shade(c, 0.96 + n * 0.08)
        m.sphere(4, 4, 3.6, 3.9, color)
        m.carve(3, 3, 7, 5, 5, 8)
        m.box(3, 3, 7, 4, 4, 8, "#7a2018")
        m.box(4, 4, 8, 5, 5, 9, "#6a4320")
        m.box(5, 4, 7, 7, 5, 8, "#4ca33a")
        m.box(6, 4, 8, 8, 5, 9, "#3b8a2c")
        m.recolor(1, 4, 5, "#ff8a7a")
        m.recolor(2, 6, 6, "#ff8a7a")


@registry.register
class GoldenApple(Symbol):
    id = "golden_apple"
    tags = ("food", "apple", "gold", "heal", "rare")
    seed = 42

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            c = "#ffd940" if z > 2 else "#e0aa1c"
            return shade(c, 0.97 + n * 0.07)
        m.sphere(4, 4, 3.6, 3.9, color)
        m.carve(3, 3, 7, 5, 5, 8)
        m.box(3, 3, 7, 4, 4, 8, "#b57a14")
        m.box(4, 4, 8, 5, 5, 9, "#6a4320")
        m.box(5, 4, 7, 7, 5, 8, "#4ca33a")
        m.box(6, 4, 8, 8, 5, 9, "#3b8a2c")
        m.recolor(1, 4, 5, "#fff6b0")
        m.recolor(2, 6, 6, "#fff6b0")
        m.recolor(2, 5, 6, "#fff6b0")


@registry.register
class Bread(Symbol):
    id = "bread"
    tags = ("food", "bread", "bake", "farm")
    seed = 43

    def build(self, m):
        def color(x, y, z):
            n = m.noise.at(x, y, z)
            if z >= 3:
                return shade("#b9712a", 0.9 + n * 0.2)
            return shade("#d6a35a", 0.92 + n * 0.14)
        m.box(0, 1, 0, 11, 5, 3, color)
        m.box(1, 0, 0, 10, 6, 3, color)
        m.box(1, 1, 3, 10, 5, 4, color)
        m.box(2, 1, 4, 9, 5, 5, lambda x, y, z: shade("#a6611f", 0.92 + m.noise.at(x, y, z) * 0.14))
        for x in (3, 6):
            for y in range(1, 5):
                m.set(x, y, 4, "#e2b36a")
                m.set(x + 1, y, 4, "#e2b36a")


@registry.register
class Carrot(Symbol):
    id = "carrot"
    tags = ("food", "carrot", "vegetable", "farm")
    seed = 44

    def build(self, m):
        radii = [3, 3, 3, 2.5, 2.5, 2, 2, 1.5, 1, 1, 0.5]
        for i, r in enumerate(radii):
            x = i + 3
            for y in range(-3, 4):
                for z in range(-3, 4):
                    if (y + 0.5) ** 2 + (z + 0.5) ** 2 <= (r + 0.2) ** 2:
                        base = "#f08a1c" if z >= 0 else "#d9701a"
                        if i % 3 == 1:
                            base = shade(base, 0.9)
                        m.set(x, y + 4, z + 4, shade(base, 0.94 + m.noise.at(x, y, z) * 0.1))
        for dy, dz in ((0, 1), (-1, 2), (1, 2), (0, 3)):
            m.set(2, 3 + dy + 1, 3 + dz, "#3f9a34")
            m.set(1, 3 + dy + 1, 3 + dz, "#52b341")
        m.box(0, 3, 6, 2, 5, 8, "#3f9a34")
        m.box(0, 3, 7, 1, 5, 9, "#58bd47")


@registry.register
class Cake(Symbol):
    id = "cake"
    tags = ("food", "cake", "party", "sweet", "birthday")
    seed = 45

    def build(self, m):
        m.box(0, 0, 0, 9, 9, 3, lambda x, y, z: shade("#8a5530", 0.92 + m.noise.at(x, y, z) * 0.14))
        m.box(0, 0, 3, 9, 9, 4, "#f7f1e6")
        m.box(0, 0, 4, 9, 9, 5, "#ffffff")
        for x, y in ((2, 2), (6, 3), (4, 6)):
            m.box(x, y, 5, x + 1, y + 1, 6, "#d9302c")
        m.box(4, 4, 5, 5, 5, 8, "#e8d68a")
        m.box(4, 4, 8, 5, 5, 9, "#ffb02e")
        for x in range(1, 9, 2):
            m.recolor(x, 8, 3, "#d9302c")
            m.recolor(8, x, 3, "#d9302c")


@registry.register
class Mushroom(Symbol):
    id = "mushroom"
    tags = ("food", "mushroom", "forest", "nature")
    seed = 46

    def build(self, m):
        m.box(2, 2, 0, 4, 4, 4, lambda x, y, z: shade("#efe4cf", 0.92 + m.noise.at(x, y, z) * 0.12))
        m.box(0, 0, 4, 6, 6, 6, "#d83a30", 0.05)
        m.box(1, 1, 6, 5, 5, 7, "#d83a30", 0.05)
        for x, y, z in ((0, 2, 5), (2, 0, 5), (5, 3, 5), (3, 5, 5), (1, 1, 6), (3, 3, 6)):
            m.set(x, y, z, "#fbf5ea")
