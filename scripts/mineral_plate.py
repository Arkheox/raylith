"""Every mineral alone, turned in a known way, in both lights and at several angles of the stage: one row for each.

Usage: python scripts/mineral_plate.py OUT.jpg [mineral ...]

The same scale (4 um for a pixel), thickness (30 um), lamp and camera for all. Left: the crystal lies along its length (c across the image, b
along the light). Right: it is seen from its end. The sheet of measures that goes with it is `docs/registre-mineraux.md`.
"""
import re
import sys
from pathlib import Path

import numpy as np
import raylith
from PIL import Image, ImageDraw, ImageFont

SIDE, PIXEL_UM = 150, 4
REGISTER = Path(__file__).parents[1] / "docs" / "registre-mineraux.md"
INKS = {"juste": "#1a7f37", "à retoucher": "#b35900", "faux": "#c0152a"}
SHEETS = ("biotite", "muscovite", "chlorite", "penninite", "lizardite", "antigorite", "iddingsite")
ALONG = [{"axis": "c", "along": "lineation", "then": {"axis": "b", "along": "side"}, "spread_deg": 0}]
FLAT = [{"axis": "c*", "along": "pole", "then": {"axis": "b", "along": "side"}, "spread_deg": 0}]        # sheets, seen on their edge
END = [{"axis": "c", "along": "side", "then": {"axis": "b", "along": "lineation"}, "spread_deg": 0}]
FACE = [{"axis": "c*", "along": "side", "then": {"axis": "b", "along": "lineation"}, "spread_deg": 0}]   # sheets seen flat, and (001) of a feldspar
EPIDOTE = ([{"axis": "b", "along": "lineation", "then": {"axis": "c", "along": "side"}, "spread_deg": 0}],      # long along b
           [{"axis": "b", "along": "side", "then": {"axis": "c", "along": "lineation"}, "spread_deg": 0}])
SPECIAL = {"epidote": EPIDOTE,
           "plagioclase": (ALONG, [{"axis": "a", "along": "side", "then": {"axis": "b", "along": "pole"}, "spread_deg": 0}]),
           "orthoclase": (ALONG, FACE), "microcline": (ALONG, FACE)}
VIEWS = [(0, "ppl", 0), (0, "ppl", 90), (0, "xpl", 0), (0, "xpl", 15), (0, "xpl", 30), (0, "xpl", 45),
         (1, "ppl", 0), (1, "ppl", 90), (1, "xpl", 0), (1, "xpl", 45)]


def font_of(size):
    try:
        return ImageFont.truetype("DejaVuSans.ttf", size)
    except OSError:
        return ImageFont.load_default(size)


def alone(name, lattice, seed=2, size_um=460, **more):
    """A slide of crystals set in resin, all turned alike, and the place of the one that shows best."""
    phase = {"mineral": name, "fraction": 0.22, "habit": "crystal", "size_um": size_um, "lattice": lattice,
             "shape": {"size_spread": 0}, "placement": {"loose": True}, **more}
    rock = raylith.Rock.from_dict({"name": name, "mosaic": {"size_um": 300}, "phases": [phase, {"mineral": "pore", "fraction": "rest"}]})
    s = rock.cut(560, 560, pixel_um=PIXEL_UM, seed=seed)
    grains, own = s.grain_map(), s.mineral_map() == s.minerals.index(name)
    best = (0, 280, 280)
    for g in np.unique(grains[own]):
        i, j = np.nonzero((grains == g) & own)
        y, x = (i.min() + i.max()) // 2, (j.min() + j.max()) // 2
        if SIDE // 2 <= y < 560 - SIDE // 2 and SIDE // 2 <= x < 560 - SIDE // 2:
            best = max(best, (len(i), y, x))
    return s, best[1] - SIDE // 2, best[2] - SIDE // 2


def row(name):
    long, end = SPECIAL.get(name, (FLAT, FACE) if name in SHEETS else (ALONG, END))
    slides = [alone(name, side) for side in (long, end)]
    cells = []
    for which, mode, stage in VIEWS:
        s, y, x = slides[which]
        # The stage turns about the middle of the slide: only its light is wanted here, so the picture is taken unturned.
        cells.append(s.image(mode, stage)[y:y + SIDE, x:x + SIDE])
    return cells


def main():
    catalog = raylith.Catalog()
    names = sys.argv[2:] or [n for n in catalog.names() if n not in ("pore",) and catalog.entry(n)["optical_class"] != "opaque"]
    left, top, gap = 170, 46, 4
    told = dict((m[0], m[1:]) for m in re.findall(r"^\| `(\w+)` \| ([^|]+) \| ([^|]+) \|", REGISTER.read_text(encoding="utf-8"), re.M))
    plate = Image.new("RGB", (left + len(VIEWS) * (SIDE + gap) + 14, top + len(names) * (SIDE + gap)), "white")
    draw = ImageDraw.Draw(plate)
    font, small = font_of(20), font_of(16)
    for k, (which, mode, stage) in enumerate(VIEWS):
        x = left + k * (SIDE + gap) + (14 if which else 0)
        draw.text((x + 4, 4), "Couché" if not which else "De bout", "black", small)
        draw.text((x + 4, 23), f"{'LPNA' if mode == 'ppl' else 'LPA'} {stage}°", "black", small)
    for j, name in enumerate(names):
        y = top + j * (SIDE + gap)
        label, verdict = told.get(name, (name, ""))
        draw.text((6, y + SIDE // 2 - 24), label.capitalize(), "black", font)
        draw.text((6, y + SIDE // 2 + 4), verdict, INKS.get(verdict, "black"), small)
        for k, cell in enumerate(row(name)):
            plate.paste(Image.fromarray(cell), (left + k * (SIDE + gap) + (14 if VIEWS[k][0] else 0), y))
        print(name, flush=True)
    Path(sys.argv[1]).parent.mkdir(parents=True, exist_ok=True)
    plate.save(sys.argv[1], quality=90)


if __name__ == "__main__":
    main()
