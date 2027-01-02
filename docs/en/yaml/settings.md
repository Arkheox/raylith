# The settings of the engine

Every number that shapes the images and does not belong to a mineral is here. Change only what you need, in the `settings` part of a rock file.

```{file} my_rock.yml
:mark: "settings"
name: my_rock
mosaic: { size_um: 400 }
settings: { light: { lamp: halogen }, sensor: { read_noise: 0 } }
phases:
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 350 }
- { mineral: quartz, fraction: rest }
```

Most were set by eye, looking at photographs of real sections.

## Words to know

- **Unit:** it is in the name. `_um` means micrometres (1000 µm make a millimetre), `_nm` nanometres, `_deg` degrees, `_rad` radians (one radian is about 57 degrees), `_px` pixels.
- **Grain size:** a length “in grain sizes” is divided by the size of the grain. 0.5 is half the grain.
- **Darkness:** how strongly a thing stops the light. 0 lets everything through, 0.7 stops half of it, 2.3 stops nine tenths.
- **Noise:** a relief drawn at random, which goes up and down from one point of the image to the next, roughly between -1 and 1. It places the stains, the cracks and the dust.
- **Noise level:** the height of this relief where a thing appears. The higher it is, the rarer the thing. When there are two, the thing starts at the first and is full at the second.
- **Fixed part, random part:** the first is the same everywhere; the second is multiplied by a number drawn at random, then added.

```{settings}
```
