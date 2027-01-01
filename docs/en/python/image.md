# ThinSection: look at a section

A `ThinSection` is a slide on the stage of the microscope. `Rock.cut` gives one.

## `ThinSection.image`

The image seen in the microscope, as an array of height, width and 3 colours. The rock stays still while the polars turn, so that images at several angles lie exactly over each other.

```{call} ThinSection.image
mode (str): `"ppl"`, plain light; `"xpl"`, crossed polars; `"rl"`, reflected light.
stage_deg (float, °): Angle of the stage.
plate_nm (float | None, nm): Retardation of an accessory plate: 530 for the red one. Two values make a wedge.
analyzer_offset_deg (float, °): How far the polars are from being exactly crossed.
exposure (float | None): Brightness. `None` takes the usual one for the mode.
defocus_um (float, µm): Distance from the best focus. It shows the relief and the Becke lines.
camera (Camera | None): What the instrument adds to the image: blur, noise, tint. `None` gives the ideal image.
bits (int): 8 or 16 bits for each colour.
```

```{run}
:images: ppl.png = plain light; xpl.png = crossed polars, stage at 30°; plate.png = the same with the red plate
import raylith

section = raylith.Rock("granite").cut(800, 600, pixel_um=5, seed=1)

from PIL import Image

Image.fromarray(section.image("ppl")).save("ppl.png")
Image.fromarray(section.image("xpl", stage_deg=30)).save("xpl.png")
Image.fromarray(section.image("xpl", stage_deg=30, plate_nm=530)).save("plate.png")
```

## `ThinSection.interference_figure`

The interference figure of the grain at a pixel, between crossed polars in convergent light (conoscopy). Raylith refuses a pixel without a transparent crystal. It uses the mean composition of the grain.

```{call} ThinSection.interference_figure
column (int): Column of the pixel, from the left.
row (int): Row of the pixel, from the top.
stage_deg (float, °): Angle of the stage.
plate_nm (float | None, nm): Retardation of an accessory plate: 530 for the red one. Two values make a wedge.
aperture (float): Aperture of the objective, seen at the edge of the disc.
size_px (int): Side of the image, in pixels.
exposure (float | None): Brightness. `None` takes the usual one for the mode.
camera (Camera | None): What the instrument adds to the image: blur, noise, tint. `None` gives the ideal image.
bits (int): 8 or 16 bits for each colour.
```

## `ThinSection.crystal`

What the transparent crystal at a pixel is: refractive indices, optic class and sign, angle 2V, direction of the optic axes. `None` in a pore, in glass and in an opaque mineral.

```{call} ThinSection.crystal
column (int): Column of the pixel, from the left.
row (int): Row of the pixel, from the top.
```

```{run}
:images: figure.png = the figure of this crystal; figure_45.png = the stage turned by 45°
import raylith

section = raylith.Rock("granite").cut(800, 600, pixel_um=5, seed=1)

from PIL import Image

crystal = section.crystal(400, 300)
for name in ("mineral", "optic_class", "optic_sign", "two_v_deg"):
    print(name, crystal.get(name))
Image.fromarray(section.interference_figure(400, 300)).save("figure.png")
Image.fromarray(section.interference_figure(400, 300, 45)).save("figure_45.png")
```

## `Camera`

What the instrument adds to the ideal image. Give it to `ThinSection.image` with `camera=`.

```{call} Camera
blur_um (float, µm): Blur of the lens.
noise (float): Noise of the sensor, as a share of the full scale.
vignetting (float): Darkening of the corners.
tint (tuple[float, float, float]): Colour of an empty field: red, green, blue.
contrast (float): Above 1, shadows deepen.
aperture (float | None): Number engraved on the objective, such as 0.25 on a 10x. It sets the finest detail.
condenser (float | None): Aperture of the light under the slide. `None` fills the objective.
exposed_for (float | None): Aperture for which the exposure was set. `None` sets it again for every lens.
seed (int): Number of the draw of the noise.
```

```{run}
:images: ideal.png = the ideal image; poor.png = an old camera
import raylith

section = raylith.Rock("granite").cut(800, 600, pixel_um=5, seed=1)

from PIL import Image

poor = raylith.Camera(blur_um=6, noise=0.04, vignetting=0.5, tint=(1, 0.93, 0.8))
Image.fromarray(section.image("ppl", camera=None)).save("ideal.png")
Image.fromarray(section.image("ppl", camera=poor)).save("poor.png")
```

## `Camera.replace`

The same camera with some values changed.

```{call} Camera.replace
changes (any): Values to change, such as `noise=0`.
```

## `Camera.to_dict`

Its values as a dictionary, to keep them beside an image.

```{call} Camera.to_dict
```

## `color_map`

A map in colours, to look at it. The maps are listed in [the exact maps](maps).

```{call} color_map
section (ThinSection): The section to measure or to show.
name (str): Name of the map without `_map`: `"mineral"` for `mineral_map`.
colors (dict | None): Colours to change, by mineral: `{"quartz": "#3d6fb6"}`.
low (float | None): Value of the first colour, to compare several sections.
high (float | None): Value of the last one.
legend (bool): Writes the meaning of the colours under the map.
```
