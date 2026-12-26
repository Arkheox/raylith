"""Real photograph on the left, simulation on the right, with measurements.

Usage: python examples/compare.py [output_dir] [rock ...]

The camera is fitted to the photograph; the rock itself is never fitted to it.
"""
import sys
from pathlib import Path

import numpy as np
import raylith
from PIL import Image, ImageDraw, ImageFont
from raylith import photo

REAL = Path(__file__).parent.parent / "references"
OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "compare")
# Scale of the photograph (um per pixel), thickness, photograph between crossed polars.
SETTINGS = {
    "basalt": (8.0, 30, "xpl"),
    "lithic_sandstone": (8.0, 30, "xpl"),
    "tholeiitic_basalt": (3.0, 28, "xpl"),
    "charnockite": (3.0, 30, "xpl1"),
    "dunite": (3.0, 30, "xpl"),
    "foliated_gabbro": (17, 30, "xpl"),
    "gabbro": (17, 30, "xpl"),
    "granite": (3.0, 30, "xpl"),
    "muscovite_schist": (3.0, 24, "xpl"),
    "sand": (17, 30, "xpl"),
}
GAP, TOP = 10, 44


def middle(image):
    """Central part: the corners of some photographs are masked."""
    n = image.shape[0]
    return image[n // 6 : -n // 6, n // 6 : -n // 6]



def main():
    OUT.mkdir(parents=True, exist_ok=True)
    font = ImageFont.load_default(24)
    print(f"{'':24}{'tones /255':>12}{'colors':>8}{'edges':>8}{'grains':>8}{'spectrum':>10}")
    for name in sys.argv[2:] or SETTINGS:
        pixel_um, thickness_um, crossed = SETTINGS[name]
        photos = [np.asarray(Image.open(REAL / name / f"{f}.jpg").convert("RGB")) for f in ("ppl", crossed)]
        n = photos[0].shape[0]
        section = raylith.Rock(name).cut(n, n, pixel_um=pixel_um, seed=3, thickness_um=thickness_um)
        sheet = Image.new("RGB", (2 * n + GAP, TOP + 2 * n + GAP), "white")
        for k, (mode, real) in enumerate(zip(("ppl", "xpl"), photos)):
            image = section.image(mode, **photo.fit_camera(section, middle(real), mode, vignetting=0))
            gap = photo.compare(middle(image), middle(real))
            print(f"{name + ' ' + mode:24}{gap['tones']:12.1f}{gap['colors']:8.1f}"
                  f"{gap['edges']:8.2f}{gap['grains']:8.2f}{gap['spectrum']:10.1f}")
            y = TOP + k * (n + GAP)
            sheet.paste(Image.fromarray(real), (0, y))
            sheet.paste(Image.fromarray(image), (n + GAP, y))
        draw = ImageDraw.Draw(sheet)
        draw.text((10, 6), "REAL PHOTOGRAPH", fill="black", font=font)
        draw.text((n + GAP + 10, 6), "SIMULATED BY RAYLITH", fill="black", font=font)
        sheet.save(OUT / f"{name}.jpg", quality=92)


if __name__ == "__main__":
    main()
