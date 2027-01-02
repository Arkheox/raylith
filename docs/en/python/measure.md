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

**An example, its result and how to read it:** [the guide on point counting](../guides/point-counting).

## `measure.rock_name`

The name that the shares of the minerals give, by the usual diagrams. You choose the diagram that suits the rock. See [the guide](../guides/rock-name).

```{call} measure.rock_name
section (ThinSection): The section to measure or to show.
scheme (str): `"qapf"` for rocks cooled at depth, `"volcanic"` for lavas, `"folk"` for sandstones.
least_albite (float): Plagioclase with less anorthite than this counts as an alkali feldspar.
least_share (float): For a sandstone: gives no name when the grains fill less than this share.
```

**An example, its result and how to read it:** [the guide on the name of the rock](../guides/rock-name).

## `measure.real_sizes`

Real shares and sizes in the rock, beside those seen. See [the guide](../guides/grain-size).

```{call} measure.real_sizes
section (ThinSection): The section to measure or to show.
particles (bool): With `True`, each fragment of rock counts as one grain.
```

**An example, its result and how to read it:** [the guide on grain size](../guides/grain-size).

## `measure.pores`

Sizes, shapes and connections of the pores. With `depth_um`, it also tells how they join in the rock, above and below the slide. See [the guide](../guides/pores).

```{call} measure.pores
section (ThinSection): The section to measure or to show.
least_px (int): Leaves out what is smaller than this number of pixels.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
points (int): Points along the longest side: more shows finer details.
```

**An example, its result and how to read it:** [the guide on pores](../guides/pores).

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

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
sizes = raylith.measure.size_distribution(section, "quartz")

for low, high, grains, count in zip(sizes["low_um"], sizes["high_um"], sizes["grains"], sizes["per_mm3"]):
    if grains >= 5:
        print(f"from {low:4.0f} to {high:4.0f} µm: {count:.2f} crystals")
```

Each line is a class of size, and its number is how many quartz crystals of this size one cubic millimetre holds. Only the classes with at least 5 grains are shown. A 0 means that the cuts of this size all come from larger grains, cut near their edge.

## `measure.contacts`

Which minerals touch, against what chance would give. A `ratio` above 1 means that they gather, below 1 that they avoid each other. `error` is how much this ratio would change, give or take, in another section of the same rock. Trust the ratio only when it is further from 1 than twice the error: 1.50 with an error of 0.10 tells something, 1.15 does not.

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

The ratio is close to 1, well within the error: quartz and biotite touch as often as chance would have it.

## `measure.junctions`

Points where three grains meet, and the angles between their contacts: 120 degrees in a rock at balance at high temperature. A slide cuts the contacts at a slant, so the angles spread around 120 even then.

```{call} measure.junctions
section (ThinSection): The section to measure or to show.
reach_um (float | None, µm): How far from the point the contacts are followed. `None` takes 8 pixels.
least_points (int): Least length of a contact, in sides of pixels.
particles (bool): With `True`, each fragment of rock counts as one grain.
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(600, 450, pixel_um=8, seed=1)
meetings = raylith.measure.junctions(section)

angles = meetings["angle_deg"]
print(meetings["junctions"], "points")
print(f"{angles['mean']:.0f}° on average, 8 out of 10 between {angles['d10']:.0f}° and {angles['d90']:.0f}°")
```

The mean is always 120°, since three angles make a full turn. Look at the spread: the narrower it is, the closer the rock is to balance.

## `measure.misorientation`

Angles between the crystals of one mineral that touch, beside those of all its crystals. Neighbours more alike than chance tell of recrystallization.

```{call} measure.misorientation
section (ThinSection): The section to measure or to show.
mineral (str | None): One mineral only. `None` takes all of them.
step_deg (float, °): Width of the classes of the histogram.
low_deg (float, °): Below this angle, a crystal counts as broken into subgrains.
most_pairs (int): Pairs drawn at random, at most.
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(600, 450, pixel_um=8, seed=1)
quartz = raylith.measure.misorientation(section, "quartz")["quartz"]

print(f"neighbours   {quartz['neighbors']['mean']:.0f}°")
print(f"at random  {quartz['pairs']['mean']:.0f}°")
```

Here the two numbers are almost equal: a crystal is no more like its neighbour than like any other.

## `measure.lattice`

How the crystals of each mineral are turned. `j_index` is 1 without order and grows as they line up; below some 50 grains, chance alone moves it far.

```{call} measure.lattice
section (ThinSection): The section to measure or to show.
mineral (str | None): One mineral only. `None` takes all of them.
```

```{run}
import raylith

for name in ("quartzite", "quartz_mylonite"):
    section = raylith.Rock(name).cut(600, 450, pixel_um=8, seed=1)
    quartz = raylith.measure.lattice(section, "quartz")["quartz"]
    print(f"{name:16} J = {quartz['j_index']:.1f}")
```

Close to 1, the crystals of the quartzite point everywhere. Those of the mylonite, a sheared rock, are more alike.

## `measure.roundness`

Roundness and sphericity of the grains, for sands and sandstones. Use pixels small enough: below 30 pixels across, a grain has too few pixels for its corners to be seen, and it is left out. `too_small` in the answer is the number of grains left out for this reason. When it is large, cut the section again with a smaller `pixel_um`.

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

Both go from 0 to 1. Roundness looks at the corners: worn grains are close to 1. Sphericity looks at the whole shape: 1 for a ball.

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

for kind, name in (("along", "along"), ("through", "through"), ("inside", "inside")):
    print(f"{name:10} {cracks[kind]['cracks']:4} cracks, {cracks[kind]['share']:.0%} of the length")
```

`along` follows the contacts, `through` crosses several grains, `inside` stays in one. The cracks that stay in one grain are the most numerous.

## `measure.inside`

What the crystals of each mineral hold, in shares of its area: twins, lamellae, mica flakes, small crystals held inside, clouds, cleavages, cracks, inclusions.

```{call} measure.inside
section (ThinSection): The section to measure or to show.
level (float): Darkness from which a place counts as altered, cleaved or cracked.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
inside = raylith.measure.inside(section)

for mineral in ("quartz", "plagioclase"):
    one = inside[mineral]
    print(f"{mineral:12} twins {one['twinned']:.0%}   clouds {one['altered']:.0%}   cracks {one['cracked']:.0%}")
```

Plagioclase is twinned and cloudy; quartz is hardly either. It is one of the ways to tell them apart.

## `measure.run`

A measure by its name, with its options: what files and the command line use.

```{call} measure.run
section (ThinSection): The section to measure or to show.
name (str): Name of the measure, such as `"pores"`.
options (dict | None): Its parameters.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
counted = raylith.measure.run(section, "point_count", {"points": 300})
print(f"{counted['counts']['quartz']['share']:.0%} of quartz")
```

The same answer as `raylith.measure.point_count(section, 300)`.
