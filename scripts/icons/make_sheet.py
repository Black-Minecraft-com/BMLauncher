import sys

import blocks
import food
import items
import mobs
import pixel
from build import IconBuilder
from registry import registry
from sheet import ContactSheet, OUT

only = set(sys.argv[1:]) or None
IconBuilder(only).run()
ContactSheet().build([s.id for s in registry.all()], OUT / "sheet.png", only=only)
