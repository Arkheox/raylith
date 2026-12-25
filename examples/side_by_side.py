"""Real photograph and simulation in one strip, for the README: docs/images/compare/ROCK.jpg.

Usage: python examples/side_by_side.py [rock ...]

Only the camera is fitted to the photograph. `DRAWS` are seeds chosen among a few: the crystals of a rock are drawn at
random, and some draws have more of the colours of the photograph than others.
"""
import sys
from pathlib import Path

import numpy as np
import raylith
from compare import REAL, SETTINGS, middle
from PIL import Image
from raylith import photo

OUT = Path(__file__).parent.parent / "docs" / "images" / "compare"
DRAWS = {"gabbro": 8, "basalt": 7, "granite": 5}
SIDE, GAP, WIDE = 460, 6, 22


def strip(name):
    """Plane-polarized light then crossed polars, each time the photograph first."""
    pixel_um, thickness_um, crossed = SETTINGS[name]
    real = [np.asarray(Image.open(REAL / name / f"{f}.jpg").convert("RGB")) for f in ("ppl", crossed)]
    n = real[0].shape[0]
    section = raylith.Rock(name).cut(n, n, pixel_um=pixel_um, seed=DRAWS.get(name, 3), thickness_um=thickness_um)
    sheet = Image.new("RGB", (4 * SIDE + 2 * GAP + WIDE, SIDE), "white")
    x = 0
    for mode, view, after in zip(("ppl", "xpl"), real, (WIDE, 0)):
        made = section.image(mode, **photo.fit_camera(section, middle(view), mode))
        for image, gap in ((view, GAP), (made, after)):
            sheet.paste(Image.fromarray(middle(image)).resize((SIDE, SIDE), Image.LANCZOS), (x, 0))
            x += SIDE + gap
    return sheet


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for rock in sys.argv[1:] or SETTINGS:
        strip(rock).save(OUT / f"{rock}.jpg", quality=90)
        print(rock, flush=True)
