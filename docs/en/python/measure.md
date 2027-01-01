# raylith.measure: the measures of a petrographer

Each measure stands beside what is really there. Results are plain numbers, lists and dictionaries.

## `measure.point_count`

Counts points, as with a mechanical stage, and tells how wrong the count is. See [the guide](../guides/point-counting).

```{call} measure.point_count
section (ThinSection): The section to measure or to show.
points (int): Number of points, about.
of (str): `"mineral"`, or `"structure"` for pores, grains, matrix and cracks.
pattern (str): `"grid"`, a square grid, or `"random"`.
seed (int): Number of the draw. The same number always gives the same result.
deviations (float): Width of the error, in standard deviations.
trials (int): Counts made again elsewhere, to find the real error.
sections (int): Other sections cut from the same rock, to tell how well one stands for the rock.
```

## `measure.rock_name`

The name that the shares of the minerals give, by the usual diagrams. You choose the diagram that suits the rock. See [the guide](../guides/rock-name).

```{call} measure.rock_name
section (ThinSection): The section to measure or to show.
scheme (str): `"qapf"` for rocks cooled at depth, `"volcanic"` for lavas, `"folk"` for sandstones.
least_albite (float): Plagioclase with less anorthite than this counts as an alkali feldspar.
least_share (float): For a sandstone: gives no name when the grains fill less than this share.
```

## `measure.real_sizes`

Real shares and sizes in the rock, beside those seen. See [the guide](../guides/grain-size).

```{call} measure.real_sizes
section (ThinSection): The section to measure or to show.
particles (bool): With `True`, each fragment of rock counts as one grain.
```

## `measure.pores`

Sizes, shapes and connections of the pores. With `depth_um`, it also tells how they join in the rock, above and below the slide. See [the guide](../guides/pores).

```{call} measure.pores
section (ThinSection): The section to measure or to show.
least_px (int): Leaves out what is smaller than this number of pixels.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
points (int): Points along the longest side: more shows finer details.
```

## `measure.size_distribution`

How many crystals of each size a cubic millimetre of rock holds. By default, it only uses what a microscope shows, and corrects it: a cut is smaller than its grain, and large grains are cut more often.

```{call} measure.size_distribution
section (ThinSection): The section to measure or to show.
mineral (str | None): One mineral only. `None` takes all of them.
real (bool): Takes the real diameters instead, which only a simulation knows.
correction (str): `"spheres"`, `"blocks"` or `"none"`.
shape (list | None): For blocks: their proportions, such as `[1, 4, 5]`.
edges_um (list | None, µm): Limits of the classes of size. `None` makes them.
per_decade (int): Number of classes for each factor of ten.
least_grains (int): Classes with fewer grains than this are not used for the trend.
particles (bool): With `True`, each fragment of rock counts as one grain.
```

## `measure.contacts`

Which minerals touch, against what chance would give. A `ratio` above 1 means that they gather, below 1 that they avoid each other. When it is closer to 1 than two `error`, it says nothing.

```{call} measure.contacts
section (ThinSection): The section to measure or to show.
leave_out (list[str]): Minerals to ignore, such as `"pore"`.
particles (bool): With `True`, each fragment of rock counts as one grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
pair = raylith.measure.contacts(section)["quartz"]["biotite"]

print(f"quartz against biotite: {pair['ratio']:.2f} times what chance would give, error {pair['error']:.2f}")
```

## `measure.junctions`

Points where three grains meet, and the angles between their contacts: 120 degrees in a rock at balance at high temperature. A slide cuts the contacts at a slant, so the angles spread around 120 even then.

```{call} measure.junctions
section (ThinSection): The section to measure or to show.
reach_um (float | None, µm): How far from the point the contacts are followed. `None` takes 8 pixels.
least_points (int): Least length of a contact, in sides of pixels.
particles (bool): With `True`, each fragment of rock counts as one grain.
```

## `measure.misorientation`

Angles between the crystals of one mineral that touch, beside those of all its crystals. Neighbours more alike than chance tell of recrystallization.

```{call} measure.misorientation
section (ThinSection): The section to measure or to show.
mineral (str | None): One mineral only. `None` takes all of them.
step_deg (float, °): Width of the classes of the histogram.
low_deg (float, °): Below this angle, a crystal counts as broken into subgrains.
most_pairs (int): Pairs drawn at random, at most.
```

## `measure.lattice`

How the crystals of each mineral are turned. `j_index` is 1 without order and grows as they line up; below some 50 grains, chance alone moves it far.

```{call} measure.lattice
section (ThinSection): The section to measure or to show.
mineral (str | None): One mineral only. `None` takes all of them.
```

## `measure.roundness`

Roundness and sphericity of the grains, for sands and sandstones. Use pixels small enough: below 30 pixels across, a grain is left out, and `too_small` says how many.

```{call} measure.roundness
section (ThinSection): The section to measure or to show.
mineral (str | None): One mineral only. `None` takes all of them.
least_px (int): Leaves out what is smaller than this number of pixels.
smoothing (float): Smoothing of the outlines, which wipes the steps of the pixels.
particles (bool): With `True`, each fragment of rock counts as one grain.
```

```{run}
import raylith

section = raylith.Rock("sandstone").cut(1000, 750, pixel_um=4, seed=2)
sand = raylith.measure.roundness(section)["all"]

print(list(sand))
print(f"roundness {sand['roundness']['mean']:.2f}, sphericity {sand['sphericity']['mean']:.2f}")
```

## `measure.cracks`

The cracks one by one: along the contacts, through several grains, or inside one grain. And the grains that they break.

```{call} measure.cracks
section (ThinSection): The section to measure or to show.
near_um (float | None, µm): Distance under which a crack counts as along a contact. `None` takes 1.5 pixels.
least_um (float, µm): Leaves out the shorter ones.
```

```{run}
import raylith

rock = raylith.Rock("granite").replace(damage={"breaks": 0.6})
cracks = raylith.measure.cracks(rock.cut(1000, 750, pixel_um=5, seed=2))

for kind in ("along", "through", "inside"):
    print(f"{kind:8} {cracks[kind]['cracks']:4} cracks, {cracks[kind]['share']:.0%} of the length")
```

## `measure.inside`

What the crystals of each mineral hold, in shares of its area: twins, lamellae, mica flakes, clouds, cleavages, cracks, inclusions.

```{call} measure.inside
section (ThinSection): The section to measure or to show.
level (float): Darkness from which a place counts as altered, cleaved or cracked.
```

## `measure.run`

A measure by its name, with its options: what files and the command line use.

```{call} measure.run
section (ThinSection): The section to measure or to show.
name (str): Name of the measure, such as `"pores"`.
options (dict | None): Its parameters.
```
