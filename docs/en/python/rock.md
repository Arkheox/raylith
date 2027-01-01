# Rock: read, change, cut

A `Rock` is a recipe: minerals, proportions, sizes and textures. It is cut to give a thin section.

## `Rock`

A rock shipped with Raylith, by its name. `raylith.rocks()` gives the names.

```{call} Rock
name (str): Name of the rock.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

```{run}
import raylith

print(raylith.rocks())
rock = raylith.Rock("granite")
```

## `Rock.open`

A rock written in a file, YAML or JSON.

```{call} Rock.open
path (str | Path): Where the file is.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

## `Rock.from_yaml`

The same from a text, when your program writes the recipe itself.

```{call} Rock.from_yaml
text (str): The recipe, as it would be in the file.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

```{run}
import raylith

rock = raylith.Rock.from_yaml("""
name: my_rock
mosaic: { size_um: 300 }
phases:
- { mineral: garnet, fraction: 0.15, habit: crystal, size_um: 500 }
- { mineral: quartz, fraction: rest }
""")
print(rock.to_dict()["phases"][0]["mineral"])
```

## `Rock.from_dict`

The same from a Python dictionary.

```{call} Rock.from_dict
data (dict): The recipe, with the keys of the rock file.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

## `Rock.to_dict`

The complete recipe as a dictionary, defaults included.

```{call} Rock.to_dict
```

## `Rock.to_yaml`

The complete recipe as a text, defaults included: what to keep beside a result, to make it again.

```{call} Rock.to_yaml
```

## `Rock.replace`

The same rock with some keys changed. Groups such as `damage` are merged; lists such as `phases` are replaced whole. The first rock does not change.

```{call} Rock.replace
changes (any): Keys of the rock file, and their new values.
```

```{run}
:images: sound.png = the granite of Raylith; broken.png = the same, broken and weathered
import raylith
from PIL import Image

rock = raylith.Rock("granite")
broken = rock.replace(damage={"breaks": 0.8, "weathering": 0.6})

for name, one in {"sound": rock, "broken": broken}.items():
    Image.fromarray(one.cut(480, 360, pixel_um=8, seed=1).image("ppl")).save(f"{name}.png")
```

## `Rock.vary`

Another sample of the same kind of rock: proportions, sizes and alteration drift a little. It is what makes the sections of a series different.

```{call} Rock.vary
amount (float): How far it drifts: 0.2 for about 20%.
seed (int): Number of the draw. The same number always gives the same result.
```

## `Rock.cut_three`

Three slides cut in one block, at right angles: `[top, front, side]`. The first is the one that `Rock.cut` gives with the same values.

```{call} Rock.cut_three
width (int): Width of the image, in pixels.
height (int): Height of the image, in pixels.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
pixel_um (float, µm): Side of a pixel in the rock.
seed (int): Number of the draw. The same number always gives the same result.
thickness_um (float, µm): Thickness of the slide.
supersample (int): Rays of light along each side of a pixel. More is smoother, and slower.
```

```{run}
:images: top.png = the usual slide; front.png = the front of the block; side.png = its side
import raylith
from PIL import Image

slides = raylith.Rock("mica_schist").cut_three(300, 300, pixel_um=5, seed=14)
for name, slide in zip(("top", "front", "side"), slides):
    Image.fromarray(slide.image("ppl")).save(f"{name}.png")
```

## `Rock.cut_series`

Several parallel slides cut in one block, one under the other, as in serial sections. A crystal keeps its number from one slide to the next.

```{call} Rock.cut_series
width (int): Width of the image, in pixels.
height (int): Height of the image, in pixels.
slides (int): Number of slides.
gap_um (float, µm): Rock lost between two slides.
pixel_um (float, µm): Side of a pixel in the rock.
seed (int): Number of the draw. The same number always gives the same result.
thickness_um (float, µm): Thickness of the slide.
supersample (int): Rays of light along each side of a pixel. More is smoother, and slower.
```

```{run}
:images: slide_0.png = the first slide; slide_1.png = 180 µm lower; slide_2.png = 180 µm lower again
import raylith
from PIL import Image

slides = raylith.Rock("granite").cut_series(300, 300, slides=3, gap_um=150, pixel_um=8, seed=1)
for k, slide in enumerate(slides):
    Image.fromarray(slide.image("xpl", stage_deg=20)).save(f"slide_{k}.png")
```
