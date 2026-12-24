"""The same quartz mylonite with crystals turned at random, then as its recipe asks. Needs matplotlib.

Usage: python examples/orientation.py [output_file]
"""
import sys

import matplotlib.pyplot as plt
import raylith

oriented = raylith.Rock("quartz_mylonite").to_dict()
random = {**oriented, "phases": [{k: v for k, v in p.items() if k != "lattice"} for p in oriented["phases"]]}

fig, axes = plt.subplots(2, 3, figsize=(13, 6.6), width_ratios=[1.4, 1.4, 1], layout="constrained")
for row, recipe, name in zip(axes, (random, oriented), ("Random", "Oriented")):
    section = raylith.Rock.from_dict(recipe).cut(700, 500, pixel_um=2.2, seed=7)
    row[0].imshow(section.image("xpl", 45))
    row[0].set_title(f"{name} quartz, crossed polars")
    row[1].imshow(section.image("xpl", 45, plate_nm=530))
    row[1].set_title("with a gypsum plate")
    figure = row[2].imshow(section.pole_figure("quartz", "c"), cmap="Purples", vmin=0, vmax=5)
    strength = section.stats()["minerals"]["quartz"]["lattice"]["j_index"]
    row[2].set_title(f"c axes, J = {strength:.1f}")
    fig.colorbar(figure, ax=row[2], shrink=0.7, label="times random")
    for ax in row:
        ax.axis("off")
fig.savefig(sys.argv[1] if len(sys.argv) > 1 else "docs/images/orientation.jpg", dpi=90)
