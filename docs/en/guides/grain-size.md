# Grain size

A slide almost always cuts a grain beside its middle. So the grains look smaller than they are. Raylith gives the size you see, and the true one.

```{picture} grain-size
The same granite, one colour for each grain.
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
result = raylith.measure.real_sizes(section)

for mineral, m in result["minerals"].items():
    size = m["diameter_um"]
    print(f"{mineral:12} seen {size['seen']:.0f} µm   true {size['rock']:.0f} µm")
```

## How to read it

On the slide, a grain of quartz measures {value}`result['minerals']['quartz']['diameter_um']['seen'] :.0f` µm on average. In the rock, it measures {value}`result['minerals']['quartz']['diameter_um']['rock'] :.0f` µm. Both numbers are right: they do not measure the same thing.

1000 µm make one millimetre. The size is the diameter of the disc, or of the ball, that takes up as much room as the grain.

## The limits

> On a real slide, nobody can see the true size. Raylith knows it only because it built the rock.
