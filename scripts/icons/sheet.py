from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
SYMBOLS = ROOT / "static" / "instance-icons" / "symbols"
OUT = Path(__file__).resolve().parent / "out"


class ContactSheet:
    def __init__(self, columns=8, cell=128, gap=8):
        self.columns = columns
        self.cell = cell
        self.gap = gap

    def build(self, names, target, small=True, only=None):
        names = [n for n in names if only is None or n in only]
        rows = -(-len(names) // self.columns)
        h = self.cell + (40 if small else 0)
        w = self.columns * (self.cell + self.gap) + self.gap
        sheet = Image.new("RGBA", (w, rows * (h + self.gap) + self.gap), (36, 38, 46, 255))
        draw = ImageDraw.Draw(sheet)
        for i, name in enumerate(names):
            img = Image.open(SYMBOLS / f"{name}.png").convert("RGBA")
            x = self.gap + (i % self.columns) * (self.cell + self.gap)
            y = self.gap + (i // self.columns) * (h + self.gap)
            bg = Image.new("RGBA", (self.cell, self.cell), (52, 55, 66, 255))
            bg.alpha_composite(img)
            sheet.paste(bg, (x, y))
            if small:
                tiny = bg.resize((32, 32), Image.LANCZOS)
                sheet.paste(tiny, (x + 4, y + self.cell + 4))
                draw.text((x + 44, y + self.cell + 14), name, fill=(220, 220, 230, 255))
        sheet.save(target)
