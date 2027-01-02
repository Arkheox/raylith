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

The same rock three times. The red plate turns the greys into yellow or blue, by the direction of each crystal.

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

```{run}
:images: marble.png = the section, crossed polars; figure.png = the figure of a crystal at the bottom left
import raylith
from PIL import Image

section = raylith.Rock("marble").cut(480, 360, pixel_um=8, seed=1)
Image.fromarray(section.image("xpl", stage_deg=20)).save("marble.png")
Image.fromarray(section.interference_figure(120, 350)).save("figure.png")
```

The dark cross and the coloured rings are centred on the optic axis. Here it is to the left of the middle: the crystal is cut a little at a slant.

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
print(section.minerals[section.mineral_map()[300, 400]])
for name in ("optic_class", "optic_sign", "two_v_deg"):
    print(name, crystal[name])
Image.fromarray(section.interference_figure(400, 300)).save("figure.png")
Image.fromarray(section.interference_figure(400, 300, 45)).save("figure_45.png")
```

The name of the mineral, then its optic class, its sign, and 2V, the angle between its two optic axes. Quartz has only one axis, so 2V is `None`.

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

Noise, blur, dark corners and a yellow tint: a program trained on such images is less surprised by a real microscope.

## `Camera.replace`

The same camera with some values changed.

```{call} Camera.replace
changes (any): Values to change, such as `noise=0`.
```

```{run}
import raylith

camera = raylith.Camera()
clean = camera.replace(noise=0)
print(camera.noise, clean.noise, clean.blur_um)
```

The noise is gone, and the blur has not changed.

## `Camera.to_dict`

Its values as a dictionary, to keep them beside an image.

```{call} Camera.to_dict
```

```{run}
import raylith

print(raylith.Camera().to_dict())
```

These are the values of the usual camera. `None` means that nothing is set: the camera then takes in all the detail that the pixels allow.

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

```{run}
:images: usual.png = the usual colours; mine.png = the same map, with white quartz
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
usual = raylith.color_map(section, "mineral", legend=False)
mine = raylith.color_map(section, "mineral", colors={"quartz": "#ffffff"}, legend=False)

Image.fromarray(usual).save("usual.png")
Image.fromarray(mine).save("mine.png")
```

Only the colour asked for changes. Without `legend=False`, Raylith writes the meaning of each colour under the map, in English.
