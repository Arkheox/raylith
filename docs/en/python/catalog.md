# Catalog: the minerals

What Raylith knows of each mineral, and how one crystal looks, without a rock around it.

## `minerals`

The names of the minerals that Raylith knows.

```{call} minerals
```

```{run}
import raylith

print(len(raylith.minerals()), raylith.minerals()[:6])
```

How many there are, then the first six.

## `Catalog`

The catalogue of minerals, yours or that of Raylith. `changes` only holds what differs.

```{call} Catalog
path (str | Path | None): A catalogue in a file. `None` takes that of Raylith.
changes (dict | None): What changes, by mineral: `{"biotite": {"crystal": {"fractures": 0.2}}}`.
```

```{run}
import raylith

mine = raylith.Catalog(changes={"garnet": {"crystal": {"fractures": 0.9}}})
rock = raylith.Rock("granite", catalog=mine)

print(raylith.Catalog().entry("garnet")["crystal"]["fractures"])
print(mine.entry("garnet")["crystal"]["fractures"])
```

The first number is that of Raylith, the second yours. Give your catalogue to `Rock`, and the garnets of this rock are more cracked.

## `Catalog.names`

The names of its minerals.

```{call} Catalog.names
```

```{run}
import raylith

catalog = raylith.Catalog()
print(len(catalog.names()))
print("garnet" in catalog.names())
```

How many minerals it holds, then whether garnet is one of them.

## `Catalog.entry`

Everything that the catalogue holds about a mineral.

```{call} Catalog.entry
mineral (str): Name of the mineral, as in `raylith.minerals()`.
```

```{run}
import raylith

quartz = raylith.Catalog().entry("quartz")
print(list(quartz))
print(quartz["crystal_system"], quartz["indices"])
```

The first line lists what is known of quartz: its crystal system, its cell, its formula, its indices, and where each value comes from. The second opens two of them.

## `Catalog.indices`

The three refractive indices of a mineral, X, Y and Z, at a wavelength.

```{call} Catalog.indices
mineral (str): Name of the mineral, as in `raylith.minerals()`.
composition (float | None): Composition of a mineral that can vary, such as 0.3 for a plagioclase An30. `None` takes the usual one.
wavelength_nm (float, nm): Colour of the light, by its wavelength.
```

```{run}
import raylith

catalog = raylith.Catalog()
x, y, z = catalog.indices("olivine", 0.9)
print(f"olivine Fo90: {x:.3f} {y:.3f} {z:.3f}, birefringence {z - x:.3f}")
```

0.9 is the share of magnesium, which geologists write Fo90. The birefringence is the difference between the largest and the smallest index.

## `Catalog.section`

The two indices of a crystal cut in a given direction, and the angle of the slow one: `(fast, slow, angle)`.

```{call} Catalog.section
mineral (str): Name of the mineral, as in `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): How the crystal is turned: three Euler angles, applied to its axes of indices X, Y and Z. With `(0, 0, 0)`, you look along Z; with `(0, 90, 0)`, along Y; with `(0, 90, 90)`, along X.
composition (float | None): Composition of a mineral that can vary, such as 0.3 for a plagioclase An30. `None` takes the usual one.
wavelength_nm (float, nm): Colour of the light, by its wavelength.
```

```{run}
import raylith

fast, slow, angle = raylith.Catalog().section("biotite", (0, 90, 0))
print(f"{fast:.3f}  {slow:.3f}  {angle:.0f}°")
print(f"retardation: {(slow - fast) * 30_000:.0f} nm")
```

The difference of the two indices, times the thickness of the slide (30 µm, or 30 000 nm), gives the retardation: the colour between crossed polars.

## `Catalog.colors`

The colours of a crystal, one for each angle of the stage: red, green and blue, from 0 to 1.

```{call} Catalog.colors
mineral (str): Name of the mineral, as in `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): How the crystal is turned: three Euler angles, applied to its axes of indices X, Y and Z. With `(0, 0, 0)`, you look along Z; with `(0, 90, 0)`, along Y; with `(0, 90, 90)`, along X.
stage_deg (list[float], °): Angles of the stage.
thickness_um (float, µm): Thickness of the slide.
mode (str): `"ppl"`, plain light; `"xpl"`, crossed polars; `"rl"`, reflected light.
composition (float | None): Composition of a mineral that can vary, such as 0.3 for a plagioclase An30. `None` takes the usual one.
plate_nm (float | None, nm): Retardation of an accessory plate: 530 for the red one. Two values make a wedge.
analyzer_offset_deg (float, °): How far the polars are from being exactly crossed.
```

```{run}
:images: biotite.png = biotite from 0 to 180°: plain light above, crossed polars below
import numpy as np
import raylith
from PIL import Image

catalog = raylith.Catalog()
angles = list(range(0, 181, 5))
rows = [catalog.colors("biotite", (0, 90, 0), angles, mode=mode) for mode in ("ppl", "xpl")]
strip = (255 * np.clip(np.array(rows), 0, 1)).astype(np.uint8)
Image.fromarray(strip).resize((740, 160), Image.NEAREST).save("biotite.png")
```

Above, biotite goes from yellow to brown as the stage turns: this is pleochroism. Below, it goes dark every 90°.

## `Catalog.interference_figure`

The interference figure of a crystal alone, turned as you wish.

```{call} Catalog.interference_figure
mineral (str): Name of the mineral, as in `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): How the crystal is turned: three Euler angles, applied to its axes of indices X, Y and Z. With `(0, 0, 0)`, you look along Z; with `(0, 90, 0)`, along Y; with `(0, 90, 90)`, along X.
stage_deg (float, °): Angle of the stage.
thickness_um (float, µm): Thickness of the slide.
composition (float | None): Composition of a mineral that can vary, such as 0.3 for a plagioclase An30. `None` takes the usual one.
plate_nm (float | None, nm): Retardation of an accessory plate: 530 for the red one. Two values make a wedge.
aperture (float): Aperture of the objective, seen at the edge of the disc.
size_px (int): Side of the image, in pixels.
exposure (float | None): Brightness. `None` takes the usual one for the mode.
camera (Camera | None): What the instrument adds to the image: blur, noise, tint. `None` gives the ideal image.
bits (int): 8 or 16 bits for each colour.
```

```{run}
:images: calcite.png = calcite, uniaxial; muscovite.png = muscovite, biaxial, seen along X
import raylith
from PIL import Image

catalog = raylith.Catalog()
Image.fromarray(catalog.interference_figure("calcite", (0, 0, 0), size_px=300)).save("calcite.png")
Image.fromarray(catalog.interference_figure("muscovite", (0, 90, 90), 45, size_px=300)).save("muscovite.png")
```

A cross that stays closed tells a uniaxial crystal. Two curves apart tell a biaxial one; the closer they are, the smaller the angle 2V.

## `Catalog.reflected_color`

The colour of a mineral in reflected light: red, green and blue, from 0 to 1.

```{call} Catalog.reflected_color
mineral (str): Name of the mineral, as in `raylith.minerals()`.
```

```{run}
:images: pyrite.png = pyrite; magnetite.png = magnetite
import raylith
from PIL import Image

catalog = raylith.Catalog()
for name in ("pyrite", "magnetite"):
    color = tuple(round(255 * part) for part in catalog.reflected_color(name))
    print(name, color)
    Image.new("RGB", (240, 80), color).save(f"{name}.png")
```

The three numbers are red, green and blue, from 0 to 255. Pyrite is bright and a little yellow; magnetite is grey. That is how ores are told apart under the microscope.

## `michel_levy`

The Michel-Lévy chart: the colours between crossed polars, from left to right as the retardation grows. It gives bytes, three for each pixel.

```{call} michel_levy
width (int): Width of the image, in pixels.
height (int): Height of the image, in pixels.
max_retardation_nm (float, nm): Retardation at the right edge.
```

```{run}
:images: chart.png = from 0 to 2200 nm
import raylith
from PIL import Image

Image.frombytes("RGB", (740, 90), raylith.michel_levy(740, 90)).save("chart.png")
```

Grey, white, yellow, red: this is the first order. The colours then come back, paler and paler.

## `conoscopy.figures`

The interference figures of some grains of a section, chosen as at the microscope: at the spot of the grain farthest from its contacts.

```{call} conoscopy.figures
section (ThinSection): The section to measure or to show.
per_mineral (int): Grains of each mineral, at most.
minerals (list[str]): Only these. Empty, all but the opaque and isotropic ones.
pick (str): `"random"`, `"largest"`, or `"optic_axis"`, the grains with an axis closest to the light.
least_um (float, µm): Leaves out the grains where a disc of this width does not fit.
least_purity (float): Share of the thickness that must belong to the grain.
stage_deg (float, °): Angle of the stage.
plate_nm (float | None, nm): Retardation of an accessory plate: 530 for the red one. Two values make a wedge.
aperture (float): Aperture of the objective, seen at the edge of the disc.
size_px (int): Side of the image, in pixels.
exposure (float | None): Brightness. `None` takes the usual one for the mode.
camera (Camera | None): What the instrument adds to the image: blur, noise, tint. `None` gives the ideal image.
seed (int): Number of the draw. The same number always gives the same result.
bits (int): 8 or 16 bits for each colour.
```

```{run}
:images: quartz.png = quartz; muscovite.png = muscovite
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
found = raylith.conoscopy.figures(section, minerals=["quartz", "muscovite"], pick="optic_axis", least_um=20)

for figure in found:
    truth = figure.truth
    print(truth["mineral"], truth["optic_class"], truth["optic_sign"], truth["two_v_deg"])
    Image.fromarray(figure.image).save(f"{truth['mineral']}.png")
```

`uniaxial` means one optic axis, as in quartz; `biaxial`, two axes, as in muscovite. The last number is the angle 2V between these two axes.

## `conoscopy.Figure`

One figure: its `image`, and in `truth` what it should show, such as the optic class, the sign and 2V.

```{call} conoscopy.Figure
image (array): The image.
truth (dict): What it should show.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
figure = raylith.conoscopy.figures(section, minerals=["quartz"], least_um=20)[0]

print(figure.image.shape)
print(list(figure.truth))
```

An image of 200 by 200 pixels, and everything that is known of the grain: where it is (`column`, `row`), its indices, its axes.
