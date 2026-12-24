"""First images of Raylith: Michel-Levy chart and single crystals on a rotating stage.

Usage: python examples/phase1.py [output_dir]
"""
import sys
from pathlib import Path

import raylith
from PIL import Image, ImageDraw, ImageFont

OUT = Path(sys.argv[1] if len(sys.argv) > 1 else "docs/images")
CATALOG = raylith.Catalog()
FONT = ImageFont.load_default(22)
INK, PAPER = (30, 30, 30), (255, 255, 255)


def rgb(color):
    return tuple(round(255 * v) for v in color)


def michel_levy():
    width, height, top_nm = 1760, 640, 2200
    margin, foot = 90, 70
    image = Image.new("RGB", (width + 2 * margin, height + 2 * foot), PAPER)
    image.paste(
        Image.frombytes("RGB", (width, height), raylith.michel_levy(width, height, top_nm)),
        (margin, foot),
    )
    draw = ImageDraw.Draw(image)
    for nm in range(0, top_nm + 1, 200):
        x = margin + width * nm / top_nm
        draw.text((x, foot + height + 12), str(nm), INK, FONT, anchor="mt")
    draw.text((margin + width / 2, foot + height + 40), "retardation (nm)", INK, FONT, anchor="mt")
    for um in range(0, 51, 10):
        y = foot + height * (1 - um / 50)
        draw.text((margin - 10, y), f"{um}", INK, FONT, anchor="rm")
    draw.text((margin - 10, foot - 30), "um", INK, FONT, anchor="rm")
    # Lines of equal birefringence: retardation = thickness x birefringence.
    for dn in (0.005, 0.009, 0.015, 0.02, 0.03, 0.04, 0.05, 0.08, 0.12):
        um = min(50, top_nm / (dn * 1000))
        x, y = margin + width * um * dn * 1000 / top_nm, foot + height * (1 - um / 50)
        draw.line((margin, foot + height, x, y), INK, 1)
        if um == 50:
            draw.text((x, y - 6), f"{dn:g}", INK, FONT, anchor="mb")
        else:
            draw.text((x + 6, y), f"{dn:g}", INK, FONT, anchor="lm")
    y = foot + height * (1 - 30 / 50)
    draw.line((margin, y, margin + width, y), PAPER, 3)
    image.save(OUT / "michel_levy.png")


def rotating_stage():
    # Euler (0, 90, 0) looks along Y: the full birefringence of each mineral.
    rows = [
        ("quartz", "xpl"),
        ("plagioclase", "xpl"),
        ("augite", "xpl"),
        ("olivine", "xpl"),
        ("muscovite", "xpl"),
        ("calcite", "xpl"),
        ("garnet", "xpl"),
    ]
    stage = [float(a) for a in range(0, 91, 10)]
    cell, left, top = 110, 210, 60
    image = Image.new("RGB", (left + cell * len(stage) + 20, top + cell * len(rows) + 20), PAPER)
    draw = ImageDraw.Draw(image)
    for i, angle in enumerate(stage):
        draw.text((left + cell * (i + 0.5), top - 12), f"{angle:.0f}°", INK, FONT, anchor="mb")
    for j, (name, mode) in enumerate(rows):
        draw.text((left - 14, top + cell * (j + 0.5)), name, INK, FONT, anchor="rm")
        for i, color in enumerate(CATALOG.colors(name, (0, 90, 0), stage, mode=mode)):
            x, y = left + cell * i, top + cell * j
            draw.rectangle((x, y, x + cell - 4, y + cell - 4), rgb(color))
    image.save(OUT / "rotating_stage.png")


def ores():
    names = ["pyrite", "chalcopyrite", "bornite", "galena", "tennantite", "magnetite", "ilmenite", "sphalerite"]
    cell = 170
    image = Image.new("RGB", (cell * len(names), cell + 40), PAPER)
    draw = ImageDraw.Draw(image)
    for i, name in enumerate(names):
        draw.rectangle((cell * i, 0, cell * (i + 1) - 5, cell), rgb(CATALOG.reflected_color(name)))
        draw.text((cell * (i + 0.5), cell + 10), name, INK, FONT, anchor="mt")
    image.save(OUT / "ores_reflected.png")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    michel_levy()
    rotating_stage()
    ores()
