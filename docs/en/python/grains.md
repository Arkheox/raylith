# ThinSection: grains, pores and summaries

Measurements of a section, one line for each grain or one summary for the whole.

## `ThinSection.grains`

One line for each grain, as columns of equal length, ready for a data frame: number, mineral, area, diameter, perimeter, centre, aspect, direction, neighbours, mean orientation of the crystal. Pores are left out. `cut` says which grains touch the edge of the image.

```{call} ThinSection.grains
particles (bool): With `True`, each fragment of rock counts as one grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
grains = section.grains()

print(list(grains))
largest = grains["area_um2"].argmax()
print(grains["mineral"][largest], f"{grains['diameter_um'][largest]:.0f} µm")
```

## `ThinSection.stats`

A summary of the section, mineral by mineral: share, number of grains, diameters, main direction, layering, and how the crystals are turned. Shares are parts of the area, and add up to 1.

```{call} ThinSection.stats
particles (bool): With `True`, each fragment of rock counts as one grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
stats = section.stats()

for name, one in stats["minerals"].items():
    size = one["diameter_um"]
    print(f"{name:12} {one['share']:6.1%}  {one['grains']:4} grains  {size['mean'] if size else 0:.0f} µm")
```

## `ThinSection.pores`

One line for each pore, by its number in `pore_map`. `raylith.measure.pores` sums them up.

```{call} ThinSection.pores
```

## `ThinSection.true_grains`

The real size of each grain seen in the section, which no microscope can give: Raylith knows the rock above and below the slide.

```{call} ThinSection.true_grains
particles (bool): With `True`, each fragment of rock counts as one grain.
```

## `ThinSection.true_stats`

The real sizes and shares, beside those that the section shows. It serves to test the corrections that go from two to three dimensions. An example is in [the guide on grain size](../guides/grain-size).

```{call} ThinSection.true_stats
particles (bool): With `True`, each fragment of rock counts as one grain.
```

## `ThinSection.pole_figure`

Pole figure: in which directions an axis of the crystals of a mineral points, in multiples of a rock without any order. `NaN` outside the disc.

```{call} ThinSection.pole_figure
mineral (str): Name of the mineral, as in `raylith.minerals()`.
axis (str | list): Axis of the crystal: `"a"`, `"c"`, `"c*"`, `[x, y, z]`.
size_px (int): Side of the image, in pixels.
by (str): `"grain"`: each grain counts once; `"area"`: by its area.
halfwidth_deg (float | None, °): Smoothing. `None` takes the setting `measure.texture_halfwidth_deg`.
lower (bool): Shows the ends of the axes that go down, as geologists do.
```

```{run}
:images: poles.png = c axes of quartz: dark where they gather
import numpy as np
import raylith
from PIL import Image

rock = raylith.Rock("quartzite").replace(phases=[{"mineral": "quartz", "fraction": 1, "lattice": "quartz_girdle"}])
figure = rock.cut(600, 600, pixel_um=10, seed=1).pole_figure("quartz", "c", size_px=300)
print(f"strongest: {np.nanmax(figure):.1f} times a rock without order")

grey = np.nan_to_num(1 - figure / np.nanmax(figure), nan=1)
Image.fromarray((255 * grey).astype(np.uint8)).save("poles.png")
```

## `ThinSection.check`

Checks that the grains fill the slide exactly, without holes or overlaps. All three counts are 0 in a sound section.

```{call} ThinSection.check
```
