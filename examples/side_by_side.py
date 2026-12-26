"""Real photograph beside the simulation, for the README: docs/images/compare/ROCK.webp.

Usage: python examples/side_by_side.py [rock ...]     needs Chromium or Chrome, as plates.py

Only the camera is fitted to the photograph. `DRAWS` are seeds chosen among a few: the crystals of a rock are drawn at
random, and some draws have more of the colours of the photograph than others.
"""
import sys

import numpy as np
import plates
import raylith
from compare import REAL, SETTINGS, middle
from PIL import Image
from raylith import photo

OUT = plates.DOCS / "compare"
DRAWS = {"dunite": 4, "gabbro": 8, "basalt": 7, "granite": 5}
# What to look at: what is alike, then what is not yet.
LOOK = {
    "gabbro": ("Striped plagioclase, set in large coloured pyroxenes.",
               "The photograph has one large blue pyroxene, ours several of other colours."),
    "basalt": ("A felt of small needles, a few large crystals, round bubbles.", "Our needles have sharper outlines."),
    "charnockite": ("Brown cracked pyroxene among clear quartz and feldspar.", "Ours has more black magnetite in this view."),
    "foliated_gabbro": ("Striped plagioclase that all lies the same way.", "Ours shows more large pyroxenes in this view."),
    "sand": ("Loose grains in resin, some clear, others dark pieces of rock.", "Our grains are smaller, with more bright colours."),
    "dunite": ("Large cracked olivines, bright colours, a vein.", "Our cracks are straighter and less tangled."),
    "granite": ("Clear grains with stained, dusty contacts.", "Our biotites are larger, our outlines darker."),
    "lithic_sandstone": ("Clear grains and pieces of rock in a brown paste.", "Our paste is more even."),
    "muscovite_schist": ("Flakes of mica in line between grey quartz.", "The colours of our micas are less varied."),
    "tholeiitic_basalt": ("Crossed laths, with small coloured minerals between them.", "Ours has more small dark and coloured grains."),
}
STYLE = """<style>.pairs{display:grid;grid-template-columns:1fr 1fr;gap:16px 24px}
.head{color:#fff;font-weight:700;font-size:28px;text-align:center;border-radius:8px;padding:12px}.real{background:#2a1420}.made{background:#a3195b}
.view{position:relative}.view img{width:100%;display:block;border-radius:6px}
.view span{position:absolute;left:14px;top:14px;background:#fffffff0;color:#2a1420;font-weight:600;font-size:21px;border-radius:6px;padding:5px 13px}
.look{margin-top:20px;font-size:23px}.look b{color:#a3195b}</style>"""


def compare(name):
    """Photograph on the left, simulation on the right; plain light above, crossed polars below."""
    pixel_um, thickness_um, crossed = SETTINGS[name]
    real = [np.asarray(Image.open(REAL / name / f"{f}.jpg").convert("RGB")) for f in ("ppl", crossed)]
    n = real[0].shape[0]
    section = raylith.Rock(name).cut(n, n, pixel_um=pixel_um, seed=DRAWS.get(name, 3), thickness_um=thickness_um)
    views = ""
    for mode, view, light in zip(("ppl", "xpl"), real, ("Plain light (PPL, LPNA)", "Crossed polars (XPL, LPA)")):
        made = section.image(mode, **photo.fit_camera(section, middle(view), mode, vignetting=0))
        for side, image in (("real", view), ("made", made)):
            views += f"<div class=view><img src='{plates.pic(middle(image), f'{name}_{mode}_{side}')}'><span>{light}</span></div>"
    alike, differs = LOOK[name]
    css = (plates.HERE / "plates.css").read_text(encoding="utf-8")
    page = plates.WORK / f"{name}.html"
    page.write_text(f"<!doctype html><meta charset=utf-8><style>{css}body{{height:1555px;padding:34px 40px}}</style>{STYLE}"
                    f"<div class=pairs><div class='head real'>Real photograph</div><div class='head made'>Computed by Raylith</div>{views}</div>"
                    f"<p class=look><b>Alike:</b> {alike} <b>Still different:</b> {differs}</p>", encoding="utf-8")
    plates.shoot(page, OUT / f"{name}.webp", 1400, 1555, scale=1.2)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for rock in sys.argv[1:] or SETTINGS:
        compare(rock)
        print(rock, flush=True)
    plates.shutil.rmtree(plates.WORK)
