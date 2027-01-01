# ThinSection: the exact maps

Each map is an array with the shape of the image: what is really there, pixel by pixel. That is what a program is trained or checked against. In these maps, `NaN` means that there is no value at that place.

## Six maps of one rock

The same section each time. [`raylith.color_map`](image) turns a map into an image.

```{run}
:images: mineral.png = `mineral_map`; grain.png = `grain_map`; distance.png = `distance_map`; retardation.png = `retardation_map`; extinction.png = `extinction_map`; twin.png = `twin_map`
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
for name in ("mineral", "grain", "distance", "retardation", "extinction", "twin"):
    Image.fromarray(raylith.color_map(section, name, legend=False)).save(f"{name}.png")
```

## `ThinSection.mineral_map`

Which mineral: its rank in `section.minerals`.

```{call} ThinSection.mineral_map
```

```{run}
:images: mineral.png = one colour for each mineral
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
minerals = section.mineral_map()
names = list(section.minerals)

for name in ("quartz", "biotite"):
    share = (minerals == names.index(name)).mean()
    print(f"{name:8} {share:.1%}")

Image.fromarray(raylith.color_map(section, "mineral", legend=False)).save("mineral.png")
```

The share of a mineral is simply the share of the pixels that hold its rank.

## `ThinSection.grain_map`

Which grain: its number, 0 in pores and bubbles.

```{call} ThinSection.grain_map
```

```{run}
:images: grain.png = one colour for each grain
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
grains = section.grain_map()
numbers, pixels = np.unique(grains[grains > 0], return_counts=True)

print(len(numbers), "grains")
print(f"the largest covers {pixels.max() / grains.size:.1%} of the image")

Image.fromarray(raylith.color_map(section, "grain", legend=False)).save("grain.png")
```

All the pixels of a grain hold the same number, so counting the numbers counts the grains.

## `ThinSection.particle_map`

The same, with each fragment of rock counted as one grain.

```{call} ThinSection.particle_map
```

```{run}
:images: particle.png = one colour for each piece
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("lithic_sandstone").cut(480, 360, pixel_um=5, seed=1)
crystals = len(np.unique(section.grain_map()))
pieces = len(np.unique(section.particle_map()))
print(f"{crystals} crystals, {pieces} pieces")

Image.fromarray(raylith.color_map(section, "particle", legend=False)).save("particle.png")
```

This sandstone holds pieces of other rocks. Each piece is made of many crystals, but it is one grain of sand: here it counts once.

## `ThinSection.structure_map`

What the rock is made of: 0 pores and bubbles, 1 grains, 2 matrix or cement, 3 cracks.

```{call} ThinSection.structure_map
```

```{run}
:images: structure.png = blue for the pores, orange for the grains, grey for the cement
import raylith
from PIL import Image

section = raylith.Rock("sandstone").cut(480, 360, pixel_um=5, seed=1)
structure = section.structure_map()
for number, name in enumerate(("pores", "grains", "cement", "cracks")):
    print(f"{name:9} {(structure == number).mean():.1%}")

Image.fromarray(raylith.color_map(section, "structure", legend=False)).save("structure.png")
```

The four shares add up to the whole image.

## `ThinSection.boundary_map`

Pixels that touch another grain, on both sides of each contact.

```{call} ThinSection.boundary_map
```

```{run}
:images: boundary.png = in black, the pixels that touch another grain
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
touching = section.boundary_map()
print(f"{touching.mean():.1%} of the pixels touch a contact")

Image.fromarray(raylith.color_map(section, "boundary", legend=False)).save("boundary.png")
```

The map holds `True` or `False`. Leave these pixels out when you want the inside of the grains only.

## `ThinSection.outline_map`

The same contacts, one pixel wide.

```{call} ThinSection.outline_map
```

```{run}
:images: outline.png = the same contacts, drawn with a thin line
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
lines = section.outline_map()
print(f"{lines.mean():.1%} of the pixels draw the contacts")

Image.fromarray(raylith.color_map(section, "outline", legend=False)).save("outline.png")
```

Fewer pixels than in `boundary_map`, since only one side of each contact is kept. It is the one to lay over an image.

## `ThinSection.distance_map`

Distance to the nearest contact between grains, in micrometres.

```{call} ThinSection.distance_map
```

```{run}
:images: distance.png = dark in the middle of the grains, light at the contacts
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
distance = section.distance_map()
print(f"{2 * distance.max():.0f} µm")

Image.fromarray(raylith.color_map(section, "distance", legend=False)).save("distance.png")
```

The largest value, doubled, is the width of the largest disc that fits inside a grain.

## `ThinSection.thickness_map`

Thickness of the slide, in micrometres.

```{call} ThinSection.thickness_map
```

```{run}
:images: thickness.png = light where the slide is thicker
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
thickness = section.thickness_map()
print(f"from {thickness.min():.1f} to {thickness.max():.1f} µm")

Image.fromarray(raylith.color_map(section, "thickness", legend=False)).save("thickness.png")
```

30 µm was asked for. As in a workshop, polishing wears the slide a little more in some places.

## `ThinSection.purity_map`

Share of the matter behind each pixel that belongs to its grain, 0 to 1. Where it is low, a contact crosses the pixel: no single answer is right there.

```{call} ThinSection.purity_map
```

```{run}
:images: purity.png = dark where a contact crosses the thickness
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
purity = section.purity_map()
print(f"{(purity < 0.9).mean():.1%} of the pixels hold two grains")

Image.fromarray(raylith.color_map(section, "purity", legend=False)).save("purity.png")
```

Contacts are seldom upright. At these pixels, the light crosses two grains, one above the other.

## `ThinSection.birefringence_map`

Birefringence of the crystal as it is cut. `NaN` when opaque.

```{call} ThinSection.birefringence_map
```

```{run}
:images: birefringence.png = light where the birefringence is high
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("gabbro").cut(480, 360, pixel_um=8, seed=1)
birefringence = section.birefringence_map()
print(f"at most {np.nanmax(birefringence):.3f}")

Image.fromarray(raylith.color_map(section, "birefringence", legend=False)).save("birefringence.png")
```

Two crystals of one mineral can differ, since each one is cut in its own direction.

## `ThinSection.retardation_map`

Path difference gained in the grain, in nanometres: what gives its colour between crossed polars.

```{call} ThinSection.retardation_map
```

```{run}
:images: retardation.png = light where the retardation is high; xpl.png = the same place, crossed polars
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("gabbro").cut(480, 360, pixel_um=8, seed=1)
retardation = section.retardation_map()
Image.fromarray(section.image("xpl", stage_deg=20)).save("xpl.png")

print(f"at most {np.nanmax(retardation):.0f} nm")

Image.fromarray(raylith.color_map(section, "retardation", legend=False)).save("retardation.png")
```

Below 300 nm, a crystal looks grey to white. Above, it turns yellow, red, then blue: compare with [the Michel-Lévy chart](catalog).

## `ThinSection.extinction_map`

Angle of the stage at which the crystal goes dark, 0 to 90 degrees.

```{call} ThinSection.extinction_map
```

```{run}
:images: dark.png = stage at this angle; bright.png = 45° further
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
angle = float(section.extinction_map()[180, 240])
print(f"{angle:.0f}°")

Image.fromarray(section.image("xpl", stage_deg=angle)).save("dark.png")
Image.fromarray(section.image("xpl", stage_deg=angle + 45)).save("bright.png")
```

Look at the grain in the middle of the image. It is dark at the angle that the map gives, and brightest 45° further.

## `ThinSection.slow_map`

Direction of the slow vibration, 0 to 180 degrees.

```{call} ThinSection.slow_map
```

```{run}
:images: slow.png = one colour for each direction
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
print(f"{section.slow_map()[180, 240]:.0f}°")

Image.fromarray(raylith.color_map(section, "slow", legend=False)).save("slow.png")
```

A crystal splits the light in two rays. This is the direction in which the slower one vibrates, for the grain in the middle.

## `ThinSection.optic_axis_map`

Where the optic axis points: direction, then dip, in degrees.

```{call} ThinSection.optic_axis_map
```

```{run}
:images: optic_axis.png = one colour for each direction of the axis
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
direction, dip = section.optic_axis_map()[180, 240]
print(f"direction {direction:.0f}°, dip {dip:.0f}°")

Image.fromarray(raylith.color_map(section, "optic_axis", legend=False)).save("optic_axis.png")
```

A dip of 0° means that the axis lies in the slide, and 90° that you look straight along it: the grain then stays dark.

## `ThinSection.orientation_map`

How each crystal is turned: three Euler angles, in degrees.

```{call} ThinSection.orientation_map
```

```{run}
:images: orientation.png = one colour for each orientation
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
print(section.orientation_map()[180, 240].round())

Image.fromarray(raylith.color_map(section, "orientation", legend=False)).save("orientation.png")
```

The three angles phi1, Phi and phi2, in Bunge’s order, as EBSD programs write them.

## `ThinSection.quaternion_map`

The same as quaternions `w, x, y, z`. Here y is down, as in the image; `raylith.flip_y` gives them with y up, for MTEX.

```{call} ThinSection.quaternion_map
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
turn = section.quaternion_map()[180, 240]
print(turn.round(2), f"{(turn ** 2).sum():.2f}")
```

Four numbers that hold the same turn as the three angles. Their squares add up to 1. Programs prefer them, because they have no special case.

## `ThinSection.misorientation_map`

Angle between the crystals on both sides of a contact between two grains of one mineral, in degrees. `NaN` elsewhere.

```{call} ThinSection.misorientation_map
```

```{run}
:images: misorientation.png = the contacts, darker when the angle is large
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
angles = section.misorientation_map()
print(f"on average {np.nanmean(angles):.0f}°")

Image.fromarray(raylith.color_map(section, "misorientation", legend=False)).save("misorientation.png")
```

Small angles, below some 15°, would show crystals that come from one larger crystal. Here the angles are large: the crystals are turned at random.

## `ThinSection.twin_map`

Twins: 0 the crystal itself, 1 and 2 its two families of twins, 3 both at once.

```{call} ThinSection.twin_map
```

```{run}
:images: twin.png = orange for the crystal itself, other colours for its twins
import raylith
from PIL import Image

section = raylith.Rock("gabbro").cut(480, 360, pixel_um=8, seed=1)
twins = section.twin_map()
plagioclase = section.mineral_map() == list(section.minerals).index("plagioclase")
print(f"{(twins[plagioclase] > 0).mean():.0%} of the plagioclase is twinned")

Image.fromarray(raylith.color_map(section, "twin", legend=False)).save("twin.png")
```

The bands are the twins that stripe plagioclase between crossed polars.

## `ThinSection.intergrowth_map`

Other minerals grown inside the grains: 0 none, 1 lamellae, 2 quartz of myrmekite, 3 a mineral that has replaced the grain, 4 flakes of white mica, 5 small crystals held inside.

```{call} ThinSection.intergrowth_map
```

```{run}
:images: intergrowth.png = light blue where a new mineral has eaten the old one
import raylith
from PIL import Image

section = raylith.Rock("foliated_gabbro").cut(480, 360, pixel_um=4, seed=1)
inside = section.intergrowth_map()
print(f"{(inside == 3).mean():.0%} of the image has been replaced")

Image.fromarray(raylith.color_map(section, "intergrowth", legend=False)).save("intergrowth.png")
```

The pyroxene of this gabbro turned into hornblende, from its edges and cracks. 3 is the number of the minerals that replace another.

## `ThinSection.composition_map`

Composition of the solid solutions, zoning included: 0.35 for An35. `NaN` in the other minerals.

```{call} ThinSection.composition_map
```

```{run}
:images: composition.png = light where the value is high
import raylith
from PIL import Image

section = raylith.Rock("basalt").cut(480, 360, pixel_um=4, seed=1)
composition = section.composition_map()
plagioclase = composition[section.mineral_map() == list(section.minerals).index("plagioclase")]
print(f"from An{100 * plagioclase.min():.0f} to An{100 * plagioclase.max():.0f}")

Image.fromarray(raylith.color_map(section, "composition", legend=False)).save("composition.png")
```

The heart of the large crystals is lighter than their edge: the magma changed while they grew.

## `ThinSection.cleavage_map`

Cleavages, by the darkness that they add. `cleavage_map() > 0.05` gives a mask.

```{call} ThinSection.cleavage_map
```

```{run}
:images: cleavage.png = the cleavages of calcite
import raylith
from PIL import Image

section = raylith.Rock("marble").cut(480, 360, pixel_um=8, seed=1)
lines = section.cleavage_map() > 0.05
print(f"{lines.mean():.0%} of the image")

Image.fromarray(raylith.color_map(section, "cleavage", legend=False)).save("cleavage.png")
```

Calcite splits along three planes, and its lines are close together. At 8 µm a pixel, most pixels hold a piece of one.

## `ThinSection.crack_map`

Fractures of the crystals and of the rock, by the darkness that they add.

```{call} ThinSection.crack_map
```

```{run}
:images: crack.png = darker where the crack is darker
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
cracks = section.crack_map() > 0.05
print(f"{cracks.mean():.1%} of the image")

Image.fromarray(raylith.color_map(section, "crack", legend=False)).save("crack.png")
```

0.05 is the darkness from which the eye sees a line. Take a higher number to keep only the wide cracks.

## `ThinSection.crushed_map`

The part of `crack_map` that comes from crushed contacts.

```{call} ThinSection.crushed_map
```

```{run}
:images: crushed.png = only the crushed contacts
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
cracks, crushed = section.crack_map() > 0.05, section.crushed_map() > 0.05
print(f"{(cracks & crushed).sum() / cracks.sum():.0%} of the cracks")

Image.fromarray(raylith.color_map(section, "crushed", legend=False)).save("crushed.png")
```

In this granite, most of what looks cracked is in fact crushed rock between the grains.

## `ThinSection.fracture_map`

Number of the crack of each pixel, 0 where there is none. Where cracks meet, each goes on along the straightest way.

```{call} ThinSection.fracture_map
networks (bool): With `True`, all the cracks that touch are one.
```

```{run}
:images: fracture.png = one colour for each crack
import raylith
from PIL import Image

section = raylith.Rock("granite").replace(damage={"breaks": 0.8, "crushed_contacts": 0}).cut(480, 360, pixel_um=8, seed=1)
cracks = section.fracture_map()
print(cracks.max(), "cracks")

Image.fromarray(raylith.color_map(section, "fracture", legend=False)).save("fracture.png")
```

The cracks are numbered from 1: the largest number is how many there are.

## `ThinSection.inclusion_map`

Bubbles, fine flat inclusions and strings of magnetite, by the darkness that they add.

```{call} ThinSection.inclusion_map
```

```{run}
:images: inclusion.png = trails of tiny bubbles in the quartz
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=2, seed=1)
inside = section.inclusion_map() > 0.05
print(f"{inside.mean():.1%} of the image")

Image.fromarray(raylith.color_map(section, "inclusion", legend=False)).save("inclusion.png")
```

The bubbles lie on old healed cracks: that is why they make lines.

## `ThinSection.alteration_map`

Clouds in altered crystals and brown stains, by the darkness that they add.

```{call} ThinSection.alteration_map
```

```{run}
:images: alteration.png = darker where the rock is more altered
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
altered = section.alteration_map() > 0.05
print(f"{altered.mean():.0%} of the image")

Image.fromarray(raylith.color_map(section, "alteration", legend=False)).save("alteration.png")
```

The feldspars are the cloudiest: water attacks them first. Quartz stays clear.

## `ThinSection.pore_map`

Number of the pore of each pixel, 0 in the grains.

```{call} ThinSection.pore_map
```

```{run}
:images: pore.png = one colour for each pore
import raylith
from PIL import Image

section = raylith.Rock("sandstone").cut(480, 360, pixel_um=5, seed=1)
pores = section.pore_map()
print(pores.max(), "pores")

Image.fromarray(raylith.color_map(section, "pore", legend=False)).save("pore.png")
```

The pores are numbered from 1. `section.pores()` gives the size of each, under the same number.
