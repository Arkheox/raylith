# `phases.size_um`

**Grain size.** The longest dimension of a usual grain of this mineral.

```{key} phases.size_um
:unit: µm
:allowed: any number above 0
:where: in each mineral of the list `phases`
:studio: slider “Grain size”, from 5 to 5000 µm
```

## How to write it

```{file} my_rock.yml
:mark: "size_um: 350"
name: my_rock
mosaic: { size_um: 200 }
phases:
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 350 }
- { mineral: quartz, fraction: rest }
```

## What it changes

The same rock, the same place in the sample. Only this key changes.

```{compare} size_um
:values: 150 350 800
```

## What to know

Sizes are written in micrometres: 1000 µm make one millimetre. A grain of 350 µm is just visible to the naked eye.

It is the size of the grain in the rock, not in the image. The slide cuts most grains away from their middle, so many look smaller than the number you wrote. That is also true of a real thin section.

Grains are not all alike: around this size, `shape.size_spread` says how uneven they are.

:::{attention}
With `habit: mosaic`, this key has no effect. Those grains fill what the others leave, and take the size written in `mosaic.size_um`.
:::

## In Python

```{run}
import raylith

rock = raylith.Rock.open("my_rock.yml")

phases = rock.to_dict()["phases"]
phases[0]["size_um"] = 800
bigger = rock.replace(phases=phases)
```

## In the terminal

```{terminal}
:made: Files made
raylith render my_rock.yml --mode ppl xpl --out images
```

Change the number in the file, then type the command again. The option `--set` does not reach the minerals of the list.

## If you make a mistake

Raylith refuses the file before computing, and says where to look.

A size of zero or less.

```{refused}
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 0 }
```

The name of the key is misspelt.

```{refused}
- { mineral: hornblende, fraction: 0.3, habit: crystal, sizeum: 350 }
```
