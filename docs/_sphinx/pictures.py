"""The images of the guides that an example does not draw by itself. Each finds beside it the files written in its page."""
import subprocess
import sys
from pathlib import Path

import numpy as np
import raylith
from PIL import Image, ImageDraw

COLORS = {"quartz": "#5b8def", "plagioclase": "#4fb286", "microcline": "#c5d86d", "biotite": "#a8622d"}


def granite():
    return raylith.Rock.open("my_granite.yml").cut(1000, 750, pixel_um=10, seed=2)


def point_counting():
    """The very points of `point_count`, each in the colour of the mineral under it."""
    s = granite()
    minerals = s.mineral_map()
    big = Image.fromarray((s.image("xpl", stage_deg=20) * 0.75).astype(np.uint8))
    draw, (h, w) = ImageDraw.Draw(big), minerals.shape
    rng, step = np.random.default_rng(0), (minerals.size / 300) ** 0.5
    y, x = (np.arange(rng.uniform(0, step), n, step).astype(int) for n in (h, w))
    names = [s.minerals[minerals[v, u]] for v in y for u in x]
    assert names.count("quartz") == raylith.measure.point_count(s, 300)["counts"]["quartz"]["points"]
    for (v, u), name in zip([(v, u) for v in y for u in x], names):
        draw.ellipse((u - 9, v - 9, u + 9, v + 9), fill=COLORS[name], outline="white", width=2)
    return big


def grain_size():
    return Image.fromarray(raylith.color_map(granite(), "grain", legend=False))


def rock_name():
    return Image.fromarray(raylith.color_map(granite(), "mineral", colors=COLORS, legend=False))


def triangle(language):
    """The place of the granite in the diagram of the rocks that cooled at depth."""
    shares = raylith.measure.rock_name(granite())["shares"]
    at = lambda q, p: f"{60 + 400 * (q / 2 + (1 - q) * p):.1f},{376 - 346 * q:.1f}"
    line = lambda *points: " ".join(at(*p) for p in points)
    x, y = at(shares["quartz"], shares["plagioclase"] / (shares["plagioclase"] + shares["alkali_feldspar"])).split(",")
    alkali = {"en": "Alkali feldspar", "fr": "Feldspath alcalin"}[language]
    lines = [line((0.2, 0), (0.2, 1)), line((0.6, 0), (0.6, 1)), *(line((0.2, p), (0.6, p)) for p in (0.1, 0.35, 0.65, 0.9))]
    return (f'<svg viewBox="0 0 520 420" role="img" aria-label="monzogranite"><polygon points="{line((.2, .35), (.6, .35), (.6, .65), (.2, .65))}" class="field"/>'
            f'<polygon points="{line((0, 0), (1, 0), (0, 1))}"/>' + "".join(f'<polyline points="{p}"/>' for p in lines)
            + f'<circle cx="{x}" cy="{y}" r="7"/><text x="260" y="20" text-anchor="middle">Quartz</text><text x="60" y="402" text-anchor="middle">{alkali}</text>'
            '<text x="460" y="402" text-anchor="middle">Plagioclase</text><text x="260" y="328" class="n" text-anchor="middle">monzogranite</text></svg>')


def pores():
    s = raylith.Rock("sandstone").cut(1000, 750, pixel_um=4, seed=2)
    return Image.fromarray(np.where((s.structure_map() == 0)[..., None], np.array([11, 132, 216], np.uint8), s.image("ppl")).astype(np.uint8))


def labelled_images():
    """A section of each rock of the series: its two images, then its two maps in colours."""
    subprocess.run([str(Path(sys.executable).parent / "raylith"), "run", "series.yml", "--out", "images"], check=True, capture_output=True)
    palette = np.random.default_rng(3).integers(60, 245, (65536, 3), np.uint8)

    def shown(kind, end, rock):
        pixels = np.asarray(Image.open(sorted(Path("images", kind).glob(f"{rock}_*{end}"))[0]))
        return np.asarray(Image.fromarray(pixels if pixels.ndim == 3 else palette[pixels]).resize((400, 300)))
    columns = [np.vstack([shown(kind, end, rock) for rock in ("gabbro", "marble")]) for kind, end in (("images", "_1.jpg"), ("images", "_2.jpg"), ("mineral", ".png"), ("grain", ".png"))]
    gap = np.full((600, 8, 3), 255, np.uint8)
    return Image.fromarray(np.hstack([x for c in columns for x in (gap, c)][1:]))
