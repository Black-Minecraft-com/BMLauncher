from PIL import Image, ImageDraw, ImageFilter

from core import shade

TOP = 1.0
LEFT = 0.82
RIGHT = 0.62


class IsoRenderer:
    def __init__(self, unit=14, size=128, margin=6):
        self.unit = unit
        self.size = size
        self.margin = margin
        self.zscale = 1.12

    def project(self, x, y, z):
        u = self.unit
        return ((x - y) * u, (x + y) * u * 0.5 - z * u * self.zscale)

    def polygon(self, points, ox, oy):
        return [(px + ox, py + oy) for px, py in (self.project(*p) for p in points)]

    def extents(self, model):
        (x0, y0, z0), (x1, y1, z1) = model.bounds()
        pts = [
            self.project(x, y, z)
            for x in (x0, x1) for y in (y0, y1) for z in (z0, z1)
        ]
        xs = [p[0] for p in pts]
        ys = [p[1] for p in pts]
        shadow_dx = (z1 - z0) * self.unit * 0.55
        return min(xs), min(ys), max(xs) + shadow_dx, max(ys) + self.unit * 2

    def render_layer(self, model, canvas_size, ox, oy):
        img = Image.new("RGBA", canvas_size, (0, 0, 0, 0))
        draw = ImageDraw.Draw(img)
        cells = model.cells
        order = sorted(cells, key=lambda p: (p[0] + p[1] + p[2], p[2], p[0]))
        for (x, y, z) in order:
            color = cells[(x, y, z)]
            if (x, y, z + 1) not in cells:
                fill = shade(color, TOP)
                poly = self.polygon([(x, y, z + 1), (x + 1, y, z + 1), (x + 1, y + 1, z + 1), (x, y + 1, z + 1)], ox, oy)
                draw.polygon(poly, fill=fill, outline=shade(color, 0.86))
            if (x, y + 1, z) not in cells:
                fill = shade(color, LEFT)
                poly = self.polygon([(x, y + 1, z), (x + 1, y + 1, z), (x + 1, y + 1, z + 1), (x, y + 1, z + 1)], ox, oy)
                draw.polygon(poly, fill=fill, outline=shade(color, LEFT * 0.88))
            if (x + 1, y, z) not in cells:
                fill = shade(color, RIGHT)
                poly = self.polygon([(x + 1, y, z), (x + 1, y + 1, z), (x + 1, y + 1, z + 1), (x + 1, y, z + 1)], ox, oy)
                draw.polygon(poly, fill=fill, outline=shade(color, RIGHT * 0.88))
        return img

    def render_shadow(self, model, canvas_size, ox, oy):
        mask = Image.new("L", canvas_size, 0)
        draw = ImageDraw.Draw(mask)
        u = self.unit
        footprint = {}
        for (x, y, z) in model.cells:
            key = (x, y)
            footprint[key] = max(footprint.get(key, 0), z + 1)
        for (x, y), height in footprint.items():
            dx = height * u * 0.5
            dy = height * u * 0.12
            poly = self.polygon([(x, y, 0), (x + 1, y, 0), (x + 1, y + 1, 0), (x, y + 1, 0)], ox, oy)
            draw.polygon(poly, fill=255)
            draw.polygon([(px + dx, py + dy) for px, py in poly], fill=255)
            top = self.polygon([(x, y, 0), (x + 1, y, 0), (x + 1, y + 1, 0), (x, y + 1, 0)], ox, oy)
            for t in (0.35, 0.7):
                draw.polygon([(px + dx * t, py + dy * t) for px, py in top], fill=255)
        mask = mask.filter(ImageFilter.GaussianBlur(u * 0.55))
        mask = mask.point(lambda v: int(v * 0.34))
        shadow = Image.new("RGBA", canvas_size, (8, 6, 20, 0))
        shadow.putalpha(mask)
        return shadow

    def render(self, model):
        x0, y0, x1, y1 = self.extents(model)
        pad = self.unit * 3
        width = int(x1 - x0 + pad * 2)
        height = int(y1 - y0 + pad * 2)
        ox = pad - x0
        oy = pad - y0
        canvas = (width, height)
        shadow = self.render_shadow(model, canvas, ox, oy)
        body = self.render_layer(model, canvas, ox, oy)
        full = Image.alpha_composite(shadow, body)
        left, top, right, bottom = full.getbbox()
        bl, bt, br, bb = body.getbbox()
        cx = (bl + br) / 2
        cy = (bt + bb) / 2
        half_w = max(cx - left, right - cx)
        half_h = max(cy - top, bottom - cy)
        full = full.crop((round(cx - half_w), round(cy - half_h), round(cx + half_w), round(cy + half_h)))
        target = self.size - self.margin * 2
        scale = min(target / full.width, target / full.height)
        new = (max(1, round(full.width * scale)), max(1, round(full.height * scale)))
        full = full.resize(new, Image.LANCZOS)
        out = Image.new("RGBA", (self.size, self.size), (0, 0, 0, 0))
        out.paste(full, ((self.size - new[0]) // 2, (self.size - new[1]) // 2), full)
        return out
