# The name of the rock

Many rocks are named from the share of a few minerals. Raylith measures these shares and gives the name that the usual diagram gives.

```{picture} rock-name
The same granite, one colour for each mineral.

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
result = raylith.measure.rock_name(section)

print(result["name"])
shares = result["shares"]
print(f"quartz             {shares['quartz']:.0%}")
print(f"alkali feldspar    {shares['alkali_feldspar']:.0%}")
print(f"plagioclase        {shares['plagioclase']:.0%}")
```

## How to read it

Quartz, alkali feldspar (here, microcline) and plagioclase are brought to 100%, and biotite is left out. Here they are nearly equal, and the rock falls in the field of monzogranites, a kind of granite.

This diagram, called QAPF, is the one geologists use for rocks that cooled at depth. For a lava, write `scheme="volcanic"`; for a sandstone, `scheme="folk"`.

```{picture} triangle
```

## The limits

> It is the name of this section. You choose the diagram that suits the rock: Raylith does not guess it.
