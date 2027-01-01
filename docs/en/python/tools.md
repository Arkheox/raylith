# Lists, settings and progress

The small functions that tell what Raylith knows, and what it is doing.

## `rocks`

The names of the rocks shipped with Raylith.

```{call} rocks
```

## `fabrics`

The published fabrics that the key `lattice` accepts by name: for each, its mineral, what it means and who measured it.

```{call} fabrics
```

```{run}
import raylith

for name, one in raylith.fabrics().items():
    print(f"{name:16} {one['mineral']:10} {one['source'].split('(')[0]}")
```

## `settings`

All the settings of the engine, by group, each with its value, its limits and its meaning. They are listed in [the settings](../yaml/settings).

```{call} settings
```

## `schema`

The description of a kind of file, for editors and programs (JSON Schema).

```{call} schema
kind (str): `"rock"` or `"simulation"`.
```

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

## `set_threads`

Limits the processor cores used. Call it before the first calculation.

```{call} set_threads
count (int): Number of cores.
```

## `RaylithError`

The error that Raylith raises for a recipe, a setting or an argument that it cannot use. Its message says where and why.

```{run}
import raylith

try:
    raylith.Rock("granit")
except raylith.RaylithError as error:
    print(error)
```
