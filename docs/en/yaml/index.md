# The rock file (YAML)

A rock is a short text file, in a format called YAML. Here is every key it can hold, each with its images.

```{file} my_rock.yml
:mark: "size_um: 350"
name: my_rock
mosaic: { size_um: 200 }
phases:
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 350 }
- { mineral: quartz, fraction: rest }
```

Only `name`, `mosaic` and `phases` are required. Lengths are in micrometres (`_um`), angles in degrees (`_deg`), and shares go from 0 to 1. A name with a dot, such as `mosaic.size_um`, means the key `size_um` inside `mosaic`.

## Change a key

In the terminal, without touching the file:

```{terminal}
raylith render my_rock.yml --set mosaic.size_um=500 --out images
```

In Python, `replace` gives the same rock with what you change:

```{run}
import raylith

rock = raylith.Rock.open("my_rock.yml")
coarser = rock.replace(mosaic={"size_um": 500})
print(coarser.to_dict()["mosaic"]["size_um"])
```

The size of the grains is now 500; the file itself has not changed.

## All the keys

```{keys}
:without: settings
:order: mosaic phases foliation damage
```

```{toctree}
:hidden:

rock
mosaic
foliation
damage
phases
phases-size_um
placement
composition
alteration
inside
inclusions
coated
lattice
slide
settings
```
