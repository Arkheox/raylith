# ThinSection: the exact maps

Each map is an array with the shape of the image: what is really there, pixel by pixel. That is what a program is trained or checked against.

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

## `ThinSection.grain_map`

Which grain: its number, 0 in pores and bubbles.

```{call} ThinSection.grain_map
```

## `ThinSection.particle_map`

The same, with each fragment of rock counted as one grain.

```{call} ThinSection.particle_map
```

## `ThinSection.structure_map`

What the rock is made of: 0 pores and bubbles, 1 grains, 2 matrix or cement, 3 cracks.

```{call} ThinSection.structure_map
```

## `ThinSection.boundary_map`

Pixels that touch another grain, on both sides of each contact.

```{call} ThinSection.boundary_map
```

## `ThinSection.outline_map`

The same contacts, one pixel wide.

```{call} ThinSection.outline_map
```

## `ThinSection.distance_map`

Distance to the nearest contact between grains, in micrometres.

```{call} ThinSection.distance_map
```

## `ThinSection.thickness_map`

Thickness of the slide, in micrometres.

```{call} ThinSection.thickness_map
```

## `ThinSection.purity_map`

Share of the matter behind each pixel that belongs to its grain, 0 to 1. Where it is low, a contact crosses the pixel: no single answer is right there.

```{call} ThinSection.purity_map
```

## `ThinSection.birefringence_map`

Birefringence of the crystal as it is cut. `NaN` when opaque.

```{call} ThinSection.birefringence_map
```

## `ThinSection.retardation_map`

Path difference gained in the grain, in nanometres: what gives its colour between crossed polars.

```{call} ThinSection.retardation_map
```

## `ThinSection.extinction_map`

Angle of the stage at which the crystal goes dark, 0 to 90 degrees.

```{call} ThinSection.extinction_map
```

## `ThinSection.slow_map`

Direction of the slow vibration, 0 to 180 degrees.

```{call} ThinSection.slow_map
```

## `ThinSection.optic_axis_map`

Where the optic axis points: direction, then dip, in degrees.

```{call} ThinSection.optic_axis_map
```

## `ThinSection.orientation_map`

How each crystal is turned: three Euler angles, in degrees.

```{call} ThinSection.orientation_map
```

## `ThinSection.quaternion_map`

The same as quaternions `w, x, y, z`. Here y is down, as in the image; `raylith.flip_y` gives them with y up, for MTEX.

```{call} ThinSection.quaternion_map
```

## `ThinSection.misorientation_map`

Angle between the crystals on both sides of a contact between two grains of one mineral, in degrees. `NaN` elsewhere.

```{call} ThinSection.misorientation_map
```

## `ThinSection.twin_map`

Twins: 0 the crystal itself, 1 and 2 its two families of twins, 3 both at once.

```{call} ThinSection.twin_map
```

## `ThinSection.intergrowth_map`

Other minerals grown inside the grains: 0 none, 1 lamellae, 2 quartz of myrmekite, 3 a mineral that has replaced the grain, 4 flakes of white mica.

```{call} ThinSection.intergrowth_map
```

## `ThinSection.composition_map`

Composition of the solid solutions, zoning included: 0.35 for An35. `NaN` in the other minerals.

```{call} ThinSection.composition_map
```

## `ThinSection.cleavage_map`

Cleavages, by the darkness that they add. `cleavage_map() > 0.05` gives a mask.

```{call} ThinSection.cleavage_map
```

## `ThinSection.crack_map`

Fractures of the crystals and of the rock, by the darkness that they add.

```{call} ThinSection.crack_map
```

## `ThinSection.crushed_map`

The part of `crack_map` that comes from crushed contacts.

```{call} ThinSection.crushed_map
```

## `ThinSection.fracture_map`

Number of the crack of each pixel, 0 where there is none. Where cracks meet, each goes on along the straightest way.

```{call} ThinSection.fracture_map
networks (bool): With `True`, all the cracks that touch are one.
```

## `ThinSection.inclusion_map`

Bubbles, fine flat inclusions and strings of magnetite, by the darkness that they add.

```{call} ThinSection.inclusion_map
```

## `ThinSection.alteration_map`

Clouds in altered crystals and brown stains, by the darkness that they add.

```{call} ThinSection.alteration_map
```

## `ThinSection.pore_map`

Number of the pore of each pixel, 0 in the grains.

```{call} ThinSection.pore_map
```
