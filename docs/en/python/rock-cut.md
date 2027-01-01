# `Rock.cut`

Grows the rock and cuts a thin section in it.

## What to know

This is where the work is done: the crystals are placed, then cut. Afterwards, asking the section for an image, a map or another angle of the stage is quick.

The same rock with the same `seed` always gives the same section, on any computer.

## Parameters

```{call} Rock.cut
width (int): Width of the image, in pixels. Accepted: 1 or more.
height (int): Height of the image, in pixels. Accepted: 1 or more.
pixel_um (float, µm): Side of a pixel in the rock. The field seen is `width` × `pixel_um`: 1000 pixels of 2 µm show 2 mm. Accepted: above 0.
seed (int): Number of the sample. Another number gives another piece of the same rock. Accepted: 0 or more.
thickness_um (float, µm): Thickness of the slide. 30 µm is the rule in laboratories; thicker, the colours change. Accepted: above 0.
supersample (int): Rays of light along each side of a pixel: 2 makes 4 rays. More is smoother, and slower. Accepted: 1 or more.
direction (None | str | tuple[float, float]): Which face of the block is cut. `None` is the usual slide; a pair of angles, in degrees, cuts at a slant. Accepted: `None`, `"front"`, `"side"` or `(tilt, toward)`.
```

Parameters after the `*` are always given by name, as in `pixel_um=4`.

## What it returns

`ThinSection`

The section: ask it for images (`image`), exact maps (`mineral_map`, `grain_map`…) and measurements.

## Examples

### Cut, then look

```{run}
:images: plain.png = plain light; crossed.png = crossed polars
import raylith
from PIL import Image

rock = raylith.Rock("mica_schist")
section = rock.cut(640, 480, pixel_um=4, seed=14)

Image.fromarray(section.image("ppl")).save("plain.png")
Image.fromarray(section.image("xpl", stage_deg=20)).save("crossed.png")

print(section.mineral_map().shape)
print(section.minerals)
```

The first line is the size of the map: 480 pixels high, 640 wide. The second gives the minerals.

### See more or less of the rock

Same number of pixels each time; only their size changes.

```{run}
:follows:
:images: pixel_2.png = `pixel_um=2`: 1 mm wide; pixel_4.png = `pixel_um=4`: 1.9 mm; pixel_8.png = `pixel_um=8`: 3.8 mm
for size in (2, 4, 8):
    section = rock.cut(480, 360, pixel_um=size, seed=14)
    Image.fromarray(section.image("xpl", stage_deg=20)).save(f"pixel_{size}.png")
```

### Change the thickness of the slide

The same crystals. Only the thickness changes, and with it the colours between crossed polars.

```{run}
:follows:
:images: thickness_15.png = 15 µm: too thin; thickness_30.png = 30 µm: the rule; thickness_45.png = 45 µm: too thick
dunite = raylith.Rock("dunite")
for thickness in (15, 30, 45):
    section = dunite.cut(480, 360, pixel_um=8, seed=1, thickness_um=thickness)
    Image.fromarray(section.image("xpl", stage_deg=20)).save(f"thickness_{thickness}.png")
```

### Cut another face

A schist is made of layers. Cut across them, they show as ribbons; cut flat, they disappear.

```{run}
:follows:
:images: face_None.png = `None`: the usual slide; face_side.png = `"side"`: across too; face_front.png = `"front"`: flat
for face in (None, "side", "front"):
    section = rock.cut(480, 360, pixel_um=5, seed=14, direction=face)
    Image.fromarray(section.image("ppl")).save(f"face_{face}.png")
```

## If you make a mistake

Raylith raises a `RaylithError` with a sentence that says what to mend.

A pixel must have a size.

```{raises}
rock.cut(640, 480, pixel_um=0)
```

The image is too large for one section.

```{raises}
rock.cut(100000, 100000)
```

This face does not exist.

```{raises}
rock.cut(640, 480, direction="up")
```
