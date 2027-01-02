# Point counting

How much of each mineral does a rock hold? At the microscope, you count points. Raylith counts them for you, and tells how far off the count is.

```{picture} point-counting
300 points on a granite. Each point takes the colour of the mineral under it.

{color}`#5b8def quartz` {color}`#4fb286 plagioclase` {color}`#c5d86d microcline` {color}`#a8622d biotite`
```

## Do it yourself

If Raylith is not installed yet:

```sh
pip install raylith
```

Save this rock under the name `my_granite.yml`, then run this example, from the same folder.

```{file} my_granite.yml
name: my_granite
mosaic: { size_um: 700 }
phases:
- { mineral: biotite, fraction: 0.07, habit: crystal, size_um: 500 }
- { mineral: plagioclase, fraction: 0.28, habit: crystal, size_um: 900 }
- { mineral: microcline, fraction: 0.33, habit: crystal, size_um: 1000 }
- { mineral: quartz, fraction: rest }
```

```{run}
import raylith

section = raylith.Rock.open("my_granite.yml").cut(1000, 750, pixel_um=10, seed=2)
result = raylith.measure.point_count(section, 300)

for mineral, c in result["counts"].items():
    print(f"{mineral:12} counted {c['share']:.1%} ± {c['error']:.1%}   true {c['true_share']:.1%}")
```

## How to read it

Take microcline, a feldspar: {value}`result['counts']['microcline']['points']` points out of {value}`result['points']` fall on it, which gives {value}`result['counts']['microcline']['share'] :.1%`. The true share, over the whole image, is {value}`result['counts']['microcline']['true_share'] :.1%`.

The number after ± is the usual margin: the true share falls inside about 95 times out of 100. To halve it, you need four times as many points.

## The limits

> The margin speaks of this image, not of the whole rock. If the grains are large, count on several sections.
