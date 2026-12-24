"""Real photograph on the left, simulation on the right, with labels.

Usage: python examples/compare.py [output_dir] [rock ...]
"""
import sys
from pathlib import Path

import raylith
from PIL import Image, ImageDraw, ImageFont

REAL = Path(__file__).parent.parent / "references"
OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "compare")
# Scale of the photograph, thickness that matches its colours, then the settings of its camera.
WARM = {"exposure": 0.4, "tint": [1.0, 0.95, 0.83]}
SETTINGS = {
    "charnockite": (
        3.0,
        26,
        "xpl1",
        {"exposure": 0.4, "tint": [0.97, 0.98, 1.05], "contrast": 1.1},
        {"exposure": 1.35, "tint": [0.62, 0.95, 1.2], "contrast": 1.45},
    ),
    "gabbro": (17, 30, "xpl", WARM, {"exposure": 1.55}),
    "foliated_gabbro": (17, 30, "xpl", WARM, {"exposure": 1.55}),
    "sand": (17, 30, "xpl", WARM, {"exposure": 2.3}),
}
GAP, TOP = 10, 44

OUT.mkdir(parents=True, exist_ok=True)
for name in sys.argv[2:] or SETTINGS:
    pixel_um, thickness_um, crossed, ppl, xpl = SETTINGS[name]
    photos = [Image.open(REAL / name / f"{f}.jpg").convert("RGB") for f in ("ppl", crossed)]
    n = photos[0].width
    section = raylith.Rock(name).cut(n, n, pixel_um=pixel_um, seed=3, thickness_um=thickness_um)
    images = [section.image("ppl", **ppl), section.image("xpl", **xpl)]
    sheet = Image.new("RGB", (2 * n + GAP, TOP + 2 * n + GAP), "white")
    for k, (photo, image) in enumerate(zip(photos, images)):
        y = TOP + k * (n + GAP)
        sheet.paste(photo, (0, y))
        sheet.paste(Image.fromarray(image), (n + GAP, y))
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.load_default(26)
    draw.text((10, 6), "REAL PHOTOGRAPH", fill="black", font=font)
    draw.text((n + GAP + 10, 6), "SIMULATED BY RAYLITH", fill="black", font=font)
    sheet.save(OUT / f"{name}.jpg", quality=92)
