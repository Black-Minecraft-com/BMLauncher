import json
import sys
from pathlib import Path

from PIL import Image


from registry import registry
from render import IsoRenderer

ROOT = Path(__file__).resolve().parents[2]
SYMBOLS = ROOT / "static" / "instance-icons" / "symbols"
OUT = Path(__file__).resolve().parent / "out"


class IconBuilder:
    def __init__(self, only=None):
        self.renderer = IsoRenderer()
        self.only = only

    def run(self):
        SYMBOLS.mkdir(parents=True, exist_ok=True)
        OUT.mkdir(exist_ok=True)
        images = []
        for symbol in registry.all():
            if self.only and symbol.id not in self.only:
                continue
            image = self.renderer.render(symbol.create())
            image.save(SYMBOLS / f"{symbol.id}.png")
            images.append((symbol.id, image))
        return images


if __name__ == "__main__":
    only = set(sys.argv[1:]) or None
    IconBuilder(only).run()
