import blocks
import food
import items
import mobs
import pixel
from build import IconBuilder
from manifest import ManifestWriter
from registry import registry
from sheet import ContactSheet, OUT

IconBuilder().run()
ManifestWriter().write()
ContactSheet().build([s.id for s in registry.all()], OUT / "sheet.png")
print(len(registry.all()))
