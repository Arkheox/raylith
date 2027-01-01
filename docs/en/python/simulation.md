# Simulation: thousands of sections

A simulation says which rocks to cut, how many times, and what to write. Its file is explained in [the guide on labelled images](../guides/labelled-images).

## `Simulation`

A simulation from a dictionary. `simulation[i]` computes one section, so that it can feed a program directly, without any file.

```{call} Simulation
data (dict): The keys of a simulation file.
folder (str | Path): Where the paths of rock files start.
```

```{run}
import raylith

simulation = raylith.Simulation({
    "rocks": ["granite", "gabbro"], "count": 6, "seed": 1,
    "cut": {"width": 200, "height": 200, "pixel_um": 8},
    "views": [{"mode": "ppl"}, {"mode": "xpl", "stage_deg": 20}],
})
sample = simulation[1]
print(len(simulation), sample.name, len(sample.images), list(sample.maps))
```

Six sections are planned. The one of rank 1 is a gabbro, with two images and two maps.

## `Simulation.open`

A simulation written in a file, YAML or JSON. Paths inside start from its folder.

```{call} Simulation.open
path (str | Path): Where the file is.
```

```{file} series.yml
version: 1
rocks: [granite, gabbro]
count: 4
seed: 1
cut: { width: 200, height: 200, pixel_um: 8 }
views:
- { mode: ppl }
```

```{run}
import raylith

simulation = raylith.Simulation.open("series.yml")
print(len(simulation), simulation[0].name)
```

Four sections are planned. Only the first one has been computed, to read its name.

## `Simulation.from_yaml`

The same from a text.

```{call} Simulation.from_yaml
text (str): The simulation, as it would be in the file.
folder (str | Path): Where the paths of rock files start.
```

```{run}
import raylith

simulation = raylith.Simulation.from_yaml("""
rocks: [marble]
count: 2
cut: { width: 200, height: 200, pixel_um: 8 }
views: [{ mode: ppl }]
""")
print([sample.name for sample in simulation])
```

The name of a section holds its rock, the `seed` of the series, then its rank, counted from 0.

## `Simulation.to_yaml`

The complete simulation as a text, defaults included.

```{call} Simulation.to_yaml
```

```{run}
import raylith

simulation = raylith.Simulation.open("series.yml")
print(simulation.to_yaml()[:220])
```

Here is the start of the text: what you wrote, and the defaults that you did not write.

## `Simulation.run`

Writes every section in a folder. Run again, it goes on where it stopped. It gives the number of sections done.

```{call} Simulation.run
out (str | Path): Folder where everything is written.
progress (function | None): Called after each section, with the number done and the total.
seconds (float | None, s): Stops after this time.
```

```{run}
import raylith
from pathlib import Path

simulation = raylith.Simulation.open("series.yml")
print(simulation.run("out"), "sections")
print(sorted(p.name for p in Path("out").iterdir()))
```

`images`, `mineral` and `grain` are folders, with one file for each section. `manifest.jsonl` holds a line for each, with everything that made it; `labels.json`, the number of each mineral in the maps. `rocks` and `simulation.yml` keep the recipes used.

## `Sample`

One section of a simulation: what `simulation[i]` gives.

```{call} Sample
name (str): Its name, used for the files.
rock (str): Name of its rock.
images (list): Its images, one for each view.
maps (dict): Its exact maps, by name.
grains (dict | None): Its table of grains, if the simulation asks for it.
stats (dict | None): Its summary, in the same case.
settings (dict): Everything that made it, to make it again.
measures (dict): Its measures.
figures (list): Its interference figures.
```

```{run}
import raylith

sample = raylith.Simulation.open("series.yml")[1]
print(sample.name, sample.rock)
print(sample.images[0].shape, sample.maps["mineral"].shape)
```

The image and the map have the same height and width: a pixel of one is the same pixel of the other.
