# How Raylith is used

**Being built, December 2026.** Steps 1 to 4 of the [order of work](#order-of-work) are done; the rest is a plan.
The [README](../README.md) describes what works today.
Raylith is not published, so names can still change freely. After 1.0 they cannot.

## Rules

1. **One idea, three doors.** Python, command line and files use the same names, defaults and checks.
2. **Simple things take one line.** Every setting has a default that gives a realistic result.
3. **Names carry their unit**: `_um`, `_deg`, `_nm`. Shares go from 0 to 1.
4. **Nothing is ignored in silence.** A wrong name or value stops at once, and the message says where and what
   was expected.
5. **Everything can be replayed.** Outputs keep the version, the seed and the complete settings.
6. **The engine checks, not Python**, so that the three doors always agree.

## The objects

| Object | What it is | Changes when |
|---|---|---|
| `Rock` | The recipe: minerals, shares, sizes, textures | the rock changes |
| `ThinSection` | One slice of that rock, cut with a seed | it is cut again |
| `Camera` | Blur, noise, tint of the photograph | the instrument changes |
| `Simulation` | Rocks, cuts, views and outputs, for one section or a million | the experiment changes |
| `Catalog` | Optical data of the minerals | a mineral is added |

## Python

```python
import raylith

rock = raylith.Rock("granite")                       # shipped with Raylith
section = rock.cut(1000, 1000, pixel_um=2.5, seed=1)
image = section.image("xpl", stage_deg=30)           # numpy array: height, width, 3
```

### Rock

| Call | Use |
|---|---|
| `Rock("granite")` | recipe shipped with Raylith |
| `Rock.open("my_rock.yml")` | recipe in a file, YAML or JSON |
| `Rock.from_yaml(text)`, `Rock.from_dict(data)` | recipe built by a program |
| `rock.to_dict()`, `rock.to_yaml()` | the complete recipe |
| `rock.replace(damage={"cracks": 0.3})` | the same rock with some sections changed |
| `rock.settings` | every setting of the engine, defaults included |
| `rock.vary(0.2, seed=1)` | another sample of the same rock type |
| `rock.cut(width, height, pixel_um=2.0, seed=0, thickness_um=30.0, supersample=2)` | a thin section |
| `raylith.rocks()`, `raylith.minerals()`, `raylith.settings()` | what is available |

Every way to read a rock takes `catalog=Catalog(...)`, to use other minerals.

### ThinSection

| Call | Gives |
|---|---|
| `image(mode, stage_deg=0, plate_nm=None, analyzer_offset_deg=0, exposure=None, defocus_um=5.5, camera=Camera(), bits=8)` | a view; `mode` is `"ppl"`, `"xpl"` or `"rl"`; `camera=None` is the ideal image |
| `mineral_map()`, `grain_map()`, `particle_map()` | what lies at each pixel |
| `boundary_map()`, `distance_map()` | grain boundaries, distance to the nearest one |
| `birefringence_map()`, `retardation_map()`, `extinction_map()`, `orientation_map()`, `thickness_map()` | physics at each pixel |
| `minerals`, `pixel_um`, `seed`, `rock` | how to read the maps, where the section comes from |
| `grains()` | area, diameter, centre, elongation and direction of every grain |
| `stats()` | share and grain sizes of each mineral |

`bits` is still to be written.
`Camera(blur_um=0.7, noise=0.006, vignetting=0.12, tint=(1.0, 0.985, 0.95), contrast=1.0, seed=0)` describes the
instrument. `raylith.photo.fit_camera` finds the one that matches a photograph.

### Simulation

```python
simulation = raylith.Simulation.open("training.yml")
simulation.run("out")                  # writes the files
for sample in simulation:              # or feeds a model without writing anything
    sample.images, sample.maps, sample.settings
```

### Also

- Errors are `raylith.RaylithError`, a `ValueError`, with the place in the file: `phases[2].mineral`.
- Types are published, so that editors complete names and show units.
- `raylith.set_threads(4)` limits the processor cores used.

## Command line

| Command | Use |
|---|---|
| `raylith list rocks`, `raylith list minerals` | what is available |
| `raylith show granite` | prints a recipe, a mineral or the `settings`; `> my_rock.yml` gives a starting point |
| `raylith check my_rock.yml` | checks a rock or simulation file without computing |
| `raylith render granite --mode ppl xpl --stage-deg 0 45 --seed 1 --out images` | a few images |
| `raylith run training.yml --out dataset` | a whole simulation; run again to continue after a stop |

Options have the names of the Python arguments: `pixel_um` becomes `--pixel-um`. Errors go to stderr with exit code 2
for a wrong input and 1 for a failure.

## Files

Two kinds, YAML or JSON, each with a published schema: **a rock** and **a simulation**.

### A rock

The short form must be enough for most users:

```yaml
version: 1
name: my_granite
mosaic: { size_um: 500 }
phases:                    # from the first to crystallize to the last
  - { mineral: biotite, fraction: 0.08, habit: crystal, size_um: 400 }
  - { mineral: plagioclase, fraction: 0.35, habit: crystal, size_um: 900, composition: An25 }
  - { mineral: quartz, fraction: rest }
```

The long form gathers the 27 flat settings of a phase in groups:

```yaml
version: 1
name: worn_granite
mosaic: { size_um: 520, size_spread: 0.9, suture_um: 18 }
damage: { weathering: 0.8, cracks: 0.06, breaks: 0, crushed_contacts: 0.45 }
phases:
  - mineral: plagioclase
    fraction: 0.35
    habit: anhedral
    size_um: 850
    shape: { size_spread: 0.45, stretch: [1.15, 0.75, 1.0], roughness_um: 12, lobes: 0.06 }
    composition: { mean: An22, spread: 0.03, zoning: 0.12 }
    twins: { width_um: 14, taper: 0.25 }
    alteration: { clouding: 0.7, sericite: 0.06 }
  - mineral: biotite
    fraction: 0.05
    habit: anhedral
    size_um: 220
    alteration: { clouding: 0.4, replaced: { by: chlorite, edge_um: 14, share: 0.5 } }
  - { mineral: quartz, fraction: rest }
```

| Before | Now | Why |
|---|---|---|
| `matrix:` and `habit: matrix` | `mosaic:` and `habit: mosaic` | in a granite, a petrographer does not call the last quartz a matrix |
| shares must add up to exactly 1 | the same, and one phase may say `rest` | no arithmetic by hand |
| `composition: 0.22` | the same, or `An22`, `Fo85`, `En70` | the usual notation |
| `cracking`, `breaks`, `crushing`, `weathering`, `shear` | `damage: { cracks, breaks, crushed_contacts, weathering, shear }` | five close words, now in one place |
| `tilt_deg`, `fold`, phase `alignment` | `foliation: { tilt_deg, fold }`, phase `placement: { alignment }` | what bends or orients the rock |
| `size_spread`, `stretch`, `roughness_um`, `lobes` | `shape: {...}` | outline of the grains |
| `composition_spread`, `zoning` | `composition: { mean, spread, zoning }` | |
| `twin_width_um`, `twin_taper` | `twins: { width_um, taper }` | |
| `alteration`, `sericite`, `replaced` | `alteration: { clouding, sericite, replaced }` | |
| `undulose_deg`, `fractures`, `exsolution`, `myrmekite`, `pits` | `inside: {...}` | what is seen inside a grain |
| `clustering`, `domain_um`, `loose`, `vein` | `placement: {...}` | where the grains sit |

Two optional sections change the engine and the catalogue. Only what differs is written:

```yaml
settings:
  light: { lamp: halogen }
  mount: { index: 1.55 }
minerals:
  biotite: { crystal: { fractures: 0.2 } }
  my_mineral: { optical_class: isotropic, n: 1.7 }
```

A section has one microscope and one catalogue: a fragment of another rock takes those of the main recipe.

### A simulation

```yaml
version: 1
rocks: [granite, gabbro, my_rock.yml]
count: 1000                # sections, going through the rocks in turn
seed: 42
vary: 0.2                  # each section is another sample of its rock
cut: { width: 1000, height: 1000, pixel_um: { between: [2, 4] }, thickness_um: 30 }
views:
  - { mode: ppl }
  - { mode: xpl, stage_deg: [0, 15, 30, 45, 60, 75, 90] }
  - { mode: xpl, stage_deg: 45, plate_nm: 530 }
camera: { blur_um: { between: [0.4, 1.4] }, noise: { between: [0.003, 0.012] } }
output:
  format: folder           # hdf5 and zarr to come
  image: jpg               # or png; 16-bit tiff to come
  maps: [mineral, grain]   # also particle, boundary, distance, thickness, birefringence,
                           # retardation, extinction, orientation
  coco: true
```

An optional `settings` section changes the engine for all the rocks. `between` draws a value for each section; all the views of a section share it. Paths are read from the place of the file.

## What is exposed, and what is not

- **Exposed**: everything above. It is documented, tested, and changes only with a new major version after 1.0.
- **Marked experimental**: `raylith.photo`, and settings whose effect is still being tuned.
- **Exposed for researchers**: the 367 settings of the engine (`catalog/settings.yml`) and the full description of each
  mineral (`catalog/mineral_catalog.yml`). Each has a name, a meaning, limits and an origin. Their names may still
  change when an effect is rewritten; the version of Raylith is saved with every output.
- **Fixed in the code**: the CIE and sRGB standards, conversions of units, the formulas themselves, and the numbers that
  only make sense inside one formula (octaves of a noise, seeds, safety margins of a search).
- **Rust**: `raylith-core` stays private until 1.0; only Python and the command line are promised.

**Same files, same results**: promised for one version on one system. Between systems, tiny rounding differences are
possible until tests prove otherwise.

## Order of work

1. Done: new names in the files, checks and messages. The images of the fifteen recipes did not change.
2. Done: engine constants moved to `settings.yml`, properties of crystals to the catalogue. Same images.
3. Done: `Rock`, `Camera`, types and errors in Python.
4. Done: `Simulation`, then the command line on top of it.
5. Packages for Linux, Windows and macOS, tested on each.
6. Later, without changing any name above: physical maps, 16 bits, HDF5 and Zarr, conoscopy (`mode: "cono"`).
