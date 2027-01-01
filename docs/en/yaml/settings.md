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

Most were tuned by eye against photographs of real sections. Units are in the names: `_um` micrometres, `_deg` degrees, `_rad` radians. Darkness is an optical density (natural logarithm). A noise goes from about -1 to 1. When a setting has two parts, the first is fixed and the second is multiplied by a random draw, unless it says otherwise.

```{settings}
```
