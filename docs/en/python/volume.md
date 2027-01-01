# The rock in three dimensions

Raylith knows the rock around the slide. It can show it, cut it elsewhere, or give it as a scanner sees it.

## `ThinSection.across`

The same rock cut in another direction. The grains are the same, under the same numbers.

```{call} ThinSection.across
directions (str | tuple | list): `"front"`, `"side"`, or `(tilt, toward)` in degrees. A list gives one slide for each.
through_um (tuple | None, µm): A point where the new slide passes. `None` takes the middle.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
width (int | None): Width of the new image. `None` takes the largest.
height (int | None): Its height.
```

## `ThinSection.volume`

The rock around the slide in small cubes: for each, its mineral and the number of its grain.

```{call} ThinSection.volume
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
step_um (float | None, µm): Side of a cube. `None` takes 1/200 of the longest side.
particles (bool): With `True`, each fragment of rock counts as one grain.
most_cubes (int): Refuses more cubes than this, to spare the memory.
```

```{run}
import raylith

section = raylith.Rock("sandstone").cut(300, 300, pixel_um=5, seed=1)
block = section.volume(depth_um=600, step_um=15)

print(block["mineral"].shape, block["step_um"])
```

## `ThinSection.solid`

The surfaces of the grains: one whole grain, or the block of rock around the slide.

```{call} ThinSection.solid
grain (int | None): Number of the grain, in `grain_map`. `None` takes the whole block.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
points (int): Points along the longest side: more shows finer details.
particles (bool): With `True`, each fragment of rock counts as one grain.
cubes (int): Gives the inside too, in this many cubes along the longest side. 0 leaves it out.
```

## `save_solid`

Writes the rock in three dimensions: `.html`, a page to turn with the mouse; `.glb` for Blender and most 3D software; `.vtp` for ParaView.

```{call} save_solid
path (str | Path): Name of the file to write. Its ending chooses the format.
section (ThinSection): The section to measure or to show.
grain (int | None): Number of one grain. `None` writes the whole block.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
points (int): Points along the longest side: more shows finer details.
particles (bool): With `True`, each fragment of rock counts as one grain.
saw_points (int): How fine the inside is under the saw of the page. 0 makes a lighter page, without it.
camera (Camera | None): What the instrument adds to the image: blur, noise, tint. `None` gives the ideal image.
colors (dict | None): Colours to change, by mineral: `{"quartz": "#3d6fb6"}`.
picture_px (int): Longest side of the pictures of the slide, in the page.
picture_quality (int): Their quality, 1 to 100.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(300, 300, pixel_um=10, seed=1)
raylith.save_solid("granite.html", section)
```

## `save_volume`

Writes the small cubes of `ThinSection.volume`: `.npz` for Python, `.vti` for ParaView, `.tif` for Fiji.

```{call} save_volume
path (str | Path): Name of the file to write. Its ending chooses the format.
section (ThinSection): The section to measure or to show.
kind (str): For a `.tif`: `"mineral"` or `"grain"`.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
step_um (float | None, µm): Side of a cube. `None` takes 1/200 of the longest side.
particles (bool): With `True`, each fragment of rock counts as one grain.
most_cubes (int): Refuses more cubes than this, to spare the memory.
```

## `scan`

The rock as an X-ray scanner sees it (micro-CT): grey, lighter where it stops more X-rays, with the truth for each cube. The flaws of the scanner are estimates, to match to yours.

```{call} scan
section (ThinSection): The section to measure or to show.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
step_um (float | None, µm): Side of a cube. `None` takes 1/200 of the longest side.
energy_kev (float, keV): One energy, for those of the tube.
blur (float): Blur, in cubes.
noise (float): Noise, as a share of the mean grey.
rings (float): Circles left by uneven detectors, in the same share.
cupping (float): How much darker the middle is than the edges.
seed (int): Number of the draw. The same number always gives the same result.
attenuation_per_cm (dict | None): Replaces what some minerals stop: `{"garnet": 3.1}`.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
most_cubes (int): Refuses more cubes than this, to spare the memory.
```

```{run}
:images: slide.png = the slide, in plain light; scan.png = the same rock in the scanner
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("sandstone").cut(300, 300, pixel_um=5, seed=1)
grey = raylith.scan(section, depth_um=300, step_um=5)["grey"]

layer = grey[len(grey) // 2]
low, high = np.percentile(layer, (1, 99))
Image.fromarray((255 * np.clip((layer - low) / (high - low), 0, 1)).astype(np.uint8)).save("scan.png")
Image.fromarray(section.image("ppl")).save("slide.png")
```

## `save_scan`

Writes what `scan` gives: `.tif`, grey images of 16 bits; `.npz`, with the truth.

```{call} save_scan
path (str | Path): Name of the file to write. Its ending chooses the format.
section (ThinSection): The section to measure or to show.
black (float | None): Attenuation that becomes black. `None` keeps everything.
white (float | None): Attenuation that becomes white.
options (any): The parameters of `scan`.
```

## `attenuation`

Share of the X-rays that a mineral stops, per centimetre, at one energy from 10 to 200 keV. It comes from the tables of the NIST.

```{call} attenuation
mineral (str): Name of the mineral, as in `raylith.minerals()`.
energy_kev (float, keV): Energy of the X-rays.
composition (float | None): Place in a solid solution, such as 0.3 for An30. `None` takes the usual one.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

## `density`

Density of a mineral, in g/cm³, from its formula and its cell.

```{call} density
mineral (str): Name of the mineral, as in `raylith.minerals()`.
composition (float | None): Place in a solid solution, such as 0.3 for An30. `None` takes the usual one.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

```{run}
import raylith

for name in ("quartz", "biotite", "garnet"):
    print(f"{name:8} {raylith.density(name):.2f} g/cm3   {raylith.attenuation(name):.2f} per cm")
```
