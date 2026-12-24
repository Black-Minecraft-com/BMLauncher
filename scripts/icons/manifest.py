import json
from pathlib import Path

from registry import registry

ROOT = Path(__file__).resolve().parents[2]
TARGET = ROOT / "static" / "instance-icons" / "manifest.json"

BACKGROUNDS = [
    ("rose", "#d9345f", "#ff6b6b"),
    ("orange", "#ff8a2a", "#ffb347"),
    ("sun", "#ffc93c", "#ffe27a"),
    ("lime", "#7ed321", "#c6f25a"),
    ("forest", "#0f9a3a", "#3fd16a"),
    ("sky", "#2f9bff", "#7ccbff"),
    ("indigo", "#4b4bff", "#7a82ff"),
    ("violet", "#7a3cff", "#b27aff"),
    ("aqua", "#0fa3a3", "#47e0d0"),
    ("ocean", "#1f4ed8", "#3aa0ff"),
    ("slate", "#3a4256", "#69758f"),
    ("ember", "#c2410c", "#f97316"),
]


class ManifestWriter:
    def build(self):
        return {
            "symbols": [
                {"id": s.id, "file": f"symbols/{s.id}.png", "tags": list(s.tags)}
                for s in registry.all()
            ],
            "backgrounds": [
                {"id": i, "from": a, "to": b} for i, a, b in BACKGROUNDS
            ],
        }

    def write(self):
        TARGET.parent.mkdir(parents=True, exist_ok=True)
        TARGET.write_text(json.dumps(self.build(), indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
