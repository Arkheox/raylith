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

The names of the rocks shipped. `rock` is then ready to be cut.

## `Rock.open`

A rock written in a file, YAML or JSON.

```{call} Rock.open
path (str | Path): Where the file is.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

```{file} my_rock.yml
name: my_rock
mosaic: { size_um: 300 }
phases:
- { mineral: garnet, fraction: 0.15, habit: crystal, size_um: 500 }
- { mineral: quartz, fraction: rest }
```

```{run}
import raylith

rock = raylith.Rock.open("my_rock.yml")
print(rock.cut(300, 300, pixel_um=10, seed=1).minerals)
```

The file above gives a rock with two minerals, ready to be cut.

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

The first mineral of the list is read back: garnet.

## `Rock.from_dict`

The same from a Python dictionary.

```{call} Rock.from_dict
data (dict): The recipe, with the keys of the rock file.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

```{run}
import raylith

rock = raylith.Rock.from_dict({
    "name": "my_rock",
    "mosaic": {"size_um": 300},
    "phases": [
        {"mineral": "garnet", "fraction": 0.15, "habit": "crystal", "size_um": 500},
        {"mineral": "quartz", "fraction": "rest"},
    ],
})
print(rock.cut(300, 300, pixel_um=10, seed=1).minerals)
```

The same keys as in a file, with the braces and quotes of Python.

## `Rock.to_dict`

The complete recipe as a dictionary, defaults included.

```{call} Rock.to_dict
```

```{run}
import raylith

recipe = raylith.Rock("quartzite").to_dict()
print(list(recipe))
print(recipe["mosaic"])
```

The first line lists the parts of the recipe; the second opens one of them. They are the keys of [the rock file](../yaml/index).

## `Rock.to_yaml`

The complete recipe as a text, defaults included: what to keep beside a result, to make it again.

```{call} Rock.to_yaml
```

```{run}
import raylith

text = raylith.Rock("quartzite").to_yaml()
print(text[:160])
```

Here is the start of the text. Save it in a file, and `Rock.open` gives the same rock again.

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

`breaks` adds long cracks, `weathering` brown stains. The grains stay where they were.

## `Rock.vary`

Another sample of the same kind of rock: proportions, sizes and alteration drift a little. It is what makes the sections of a series different.

```{call} Rock.vary
amount (float): How far it drifts: 0.2 for about 20%.
seed (int): Number of the draw. The same number always gives the same result.
```

```{run}
import raylith

rock = raylith.Rock("granite")
for seed in (1, 2, 3):
    sample = rock.vary(0.3, seed=seed).to_dict()
    biotite = next(p for p in sample["phases"] if p.get("mineral") == "biotite")
    print(f"sample {seed}: {biotite['fraction']:.1%} biotite, {biotite['size_um']:.0f} µm")
```

Three pieces of one granite: a little more or less biotite, in larger or smaller grains.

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

The mica makes ribbons in the first and the third slides, which cut across the layers. The second one is cut flat in them: the mica has no clear direction there.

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

180 µm is the thickness of a slide, 30 µm, and the 150 µm of rock lost by the saw.
