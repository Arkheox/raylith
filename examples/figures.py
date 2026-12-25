"""Interference figures of the grains of some rocks, with a circle where each optic axis comes out:
python examples/figures.py docs/images/conoscopy.jpg"""
import sys

import numpy as np
import raylith
from PIL import Image, ImageDraw

SIZE = 260
SHOWN = [("mica_schist", "quartz"), ("marble", "calcite"), ("granite", "muscovite"), ("dunite", "olivine"), ("granite", "orthoclase")]

columns = []
for rock, mineral in SHOWN:
    section = raylith.Rock(rock).cut(700, 700, pixel_um=4, seed=2)
    column = []
    for figure in raylith.conoscopy.figures(section, minerals=[mineral], pick="optic_axis", stage_deg=[0, 45], size_px=SIZE):
        truth, image = figure.truth, Image.fromarray(figure.image)
        pen = ImageDraw.Draw(image)
        for place in filter(None, truth["optic_axes_px"]):
            pen.ellipse([place[0] - 5, place[1] - 5, place[0] + 5, place[1] + 5], outline="red", width=2)
        column.append(np.asarray(image))
    angle = f", 2V {truth['two_v_deg']:.0f}" if truth["two_v_deg"] else ""
    label = Image.new("RGB", (SIZE, 24))
    ImageDraw.Draw(label).text((SIZE // 2, 12), f"{mineral}: {truth['optic_class']} {truth['optic_sign']}{angle}", anchor="mm")
    columns.append(np.vstack([*column, np.asarray(label)]))
Image.fromarray(np.hstack(columns)).save(sys.argv[1], quality=90)
