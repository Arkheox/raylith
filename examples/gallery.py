"""Thin sections of every shipped rock, and one rock on the rotating stage.

Usage: python examples/gallery.py [output_dir] [rock ...]
"""
import sys
from pathlib import Path

import numpy as np
import raylith
from PIL import Image

OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "docs/images/rocks")
ROCKS = sys.argv[2:] or raylith.rocks()
# Micrometres per pixel: fine rocks are seen at higher magnification.
SCALE = {
    "basalt": 5.0, "lithic_sandstone": 6.0,
    "gabbro": 8.0,
    "foliated_gabbro": 10.0,
    "mica_schist": 1.8, "quartzite": 2.0, "quartz_mylonite": 1.8, "sand": 10.0,
    "sandstone": 2.0, "muscovite_schist": 2.5, "sulfide_ore": 2.0,
}


def side_by_side(images, gap=8):
    height = images[0].shape[0]
    white = np.full((height, gap, 3), 255, np.uint8)
    parts = [p for image in images for p in (image, white)][:-1]
    return Image.fromarray(np.concatenate(parts, axis=1))


OUT.mkdir(parents=True, exist_ok=True)
for name in ROCKS:
    section = raylith.Rock(name).cut(800, 800, pixel_um=SCALE.get(name, 3.0), seed=7)
    if name == "sulfide_ore":
        Image.fromarray(section.image("rl")).save(OUT / f"{name}.jpg", quality=90)
        continue
    pair = side_by_side([section.image("ppl"), section.image("xpl", 20)])
    pair.save(OUT / f"{name}.jpg", quality=90)
    if name == "gabbro":
        turns = [section.image("xpl", angle)[:400, :400] for angle in (0, 20, 45, 70)]
        side_by_side(turns).save(OUT / "gabbro_rotation.jpg", quality=90)
