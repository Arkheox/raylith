# Lists, settings and progress

The small functions that tell what Raylith knows, and what it is doing.

## `rocks`

The names of the rocks shipped with Raylith.

```{call} rocks
```

```{run}
import raylith

print(raylith.rocks())
```

Any of these names goes into `raylith.Rock(...)`.

## `fabrics`

The published fabrics that the key `lattice` accepts by name: for each, its mineral, what it means and who measured it.

```{call} fabrics
```

```{run}
import raylith

for name, one in raylith.fabrics().items():
    print(f"{name:16} {one['mineral']:10} {one['source'].split('(')[0]}")
```

Each line gives the name to write, the mineral, and the authors of the measures.

## `settings`

All the settings of the engine, by group, each with its value, its limits and its meaning. They are listed in [the settings](../yaml/settings).

```{call} settings
```

```{run}
import raylith

settings = raylith.settings()
print(len(settings), settings["exposure"]["ppl"])
```

How many groups there are, then one setting: its value, its smallest value and what it is.

## `schema`

The description of a kind of file, for editors and programs (JSON Schema).

```{call} schema
kind (str): `"rock"` or `"simulation"`.
```

```{run}
import json
import raylith

with open("rock.schema.json", "w") as file:
    json.dump(raylith.schema("rock"), file)
print(sorted(raylith.schema("rock")["properties"]))
```

Give this file to your editor: it then completes the keys and underlines mistakes. The line shows the main keys of a rock.

## `show_progress`

Shows what Raylith is doing: each step as it ends, and a bar for the one under way.

```{call} show_progress
to (function | None): A function of yours that takes the place of the screen. It receives a dictionary.
verbose (bool): Tells more.
quiet (bool): Nothing on the screen.
log (str | None): A file where everything is written, with dates.
more (any): Options kept for the log.
```

```{run}
import raylith

with raylith.show_progress(quiet=True, log="work.log"):
    raylith.Rock("granite").cut(200, 200, pixel_um=10)
print(sum(1 for line in open("work.log")) > 0)
```

`True`: the file holds the steps of the calculation.

## `set_threads`

Limits the processor cores used. Call it before the first calculation.

```{call} set_threads
count (int): Number of cores.
```

```{file} limited.py
import raylith

raylith.set_threads(2)
section = raylith.Rock("granite").cut(200, 200, pixel_um=10)
print(len(section.minerals), "minerals")
```

```{terminal}
:prints:
python limited.py
```

Call it at the top of the program, before the first section. Raylith then leaves the other cores free for your other work, and the images do not change.

## `RaylithError`

The error that Raylith raises for a recipe, a setting or an argument that it cannot use. Its message says where and why.

```{run}
import raylith

try:
    raylith.Rock("granit")
except raylith.RaylithError as error:
    print(error)
```

The name was misspelled, and Raylith suggests the right one.
