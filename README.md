<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo/raylith-tuile.svg">
  <img alt="Raylith" src="docs/images/logo/raylith-logo.svg" height="120">
</picture>

# Raylith

Artificial thin sections, computed from the physics of light.
Raylith builds a rock grain by grain, cuts a 30 um slice and puts it under a virtual petrographic
microscope. Rust core, Python API, runs on CPU without a display.

![Garnet mica schist, plane-polarized light and crossed polars](docs/images/rocks/mica_schist.jpg)
*Garnet mica schist, in plane-polarized light and between crossed polars. Entirely computed.*

**The goal: sections that a petrographer could take for real ones.** See the
[architecture](docs/architecture.md) for how it works and what is still missing.

**Status: early development.** The API can change.

## Use it

For now Raylith is built from source, which needs Rust 1.85+ and Python 3.10+.

```bash
pip install -e ".[dev]"
```

```python
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(1000, 1000, pixel_um=2.5, seed=1)

Image.fromarray(section.image("ppl")).save("ppl.png")
Image.fromarray(section.image("xpl", stage_deg=30)).save("xpl.png")

section.mineral_map()  # exact mineral of every pixel
section.grain_map()    # exact grain of every pixel
section.particle_map() # same, each fragment of rock counted as one particle
```

Sixteen rocks are included: `raylith.rocks()`. Write your own as a short recipe:

```python
rock = raylith.Rock.from_yaml("""
name: my_rock
mosaic: { size_um: 300, suture_um: 20 }
phases:                      # from the first to crystallize to the last
  - { mineral: garnet, fraction: 0.1, habit: crystal, size_um: 800 }
  - { mineral: quartz, fraction: rest }
""")
```

The [illustrated guide](docs/guide.md) shows what each setting of a recipe does.

## Change anything

Numbers that shape the images are not hidden in the code. They are in two files, each with its meaning and origin:

- [`catalog/mineral_catalog.yml`](catalog/mineral_catalog.yml): each mineral, its indices, colours, faces,
  cleavages, twins and flaws.
- [`catalog/settings.yml`](catalog/settings.yml): the engine, 417 settings such as the lamp, the resin, the halos,
  the look of cracks and dust, and the precision of the calculation.

A recipe gives only what differs:

```yaml
settings:
  light: { lamp: halogen }
  halo: { radius_um: 25 }
minerals:
  biotite: { crystal: { fractures: 0.2 } }
```

From Python: `rock.replace(settings={"light": {"lamp": "halogen"}})`. A wrong name or value is refused, with its
place and the closest valid name.

## Make a dataset

```bash
raylith run examples/training.yml --out dataset
```

The file names the rocks, the cuts, the views and the camera; `between` draws a new value for each section
([example](examples/training.yml)). Each section gives its images, exact maps of minerals and grains aligned to the
pixel, and everything needed to compute it again. A stopped run goes on where it was. The same samples can feed a
model without any file:

```python
simulation = raylith.Simulation.open("examples/training.yml")
sample = simulation[0]     # sample.images, sample.maps, sample.settings
```

`supersample: 1` is faster, with harder edges.

## Measure

Everything is known exactly, for each pixel and each grain:

```python
section.birefringence_map()    # also thickness, retardation, extinction, slow, orientation
section.structure_map()        # pores, grains, matrix, cracks; also outline, boundary, distance
section.twin_map()             # inside the grains: also intergrowth, composition, cleavage, crack, inclusion, alteration
raylith.measure.point_count(section, 300)   # also size_distribution, pores, contacts, junctions, roundness,
                                            # lattice, misorientation, cracks, inside, rock_name
section.stats()                # shares, grain sizes and sorting, preferred orientation, contacts
pandas.DataFrame(section.grains())   # size, perimeter, shape, direction and neighbours of every grain
```

A thin section cuts grains at random, so that they look smaller than they are. Raylith knows the rock around the slide:

```python
section.true_stats()["minerals"]["quartz"]["diameter_um"]   # seen in the slide, real, in the whole rock
raylith.save_solid("granite.html", section)                 # the rock in 3D, in a page to turn and open
raylith.save_solid("grain.glb", section, grain=12)          # one whole grain, for Blender; .vtp for ParaView
```

Blue resin shows the pores, as in a laboratory: `--set 'settings.mount.absorption_per_mm=[2, 12, 60]'`.

![The same sandstone in clear and in blue resin](docs/images/blue_resin.jpg)

In a deformed rock the crystals line up. A recipe chooses how, and the section measures it:

```yaml
- mineral: quartz
  fraction: rest
  lattice:
    - { axis: c, along: side, spread_deg: 20, share: 0.55 }     # those left over are turned at random
```

```python
section.pole_figure("quartz", "c")                         # times random, on an equal-area disc
section.stats()["minerals"]["quartz"]["lattice"]           # J index, eigenvalues, misorientations
```

![The same grains, turned at random and then lined up](docs/images/orientation.jpg)

Conoscopy shows the optic axes of any grain, or of a crystal of the catalogue:

```python
section.interference_figure(column=120, row=80)
raylith.Catalog().interference_figure("quartz", euler_deg=(0, 0, 0), plate_nm=530)
raylith.conoscopy.figures(section, pick="optic_axis")      # the most telling grain of each mineral, with its sign and 2V
```

![Figures of grains found in sections of four rocks, stage at 0 and 45 degrees; red circles: optic axes as given by the engine](docs/images/conoscopy.jpg)

`raylith render granite --maps birefringence orientation --stats` writes them, and a simulation too, with
`output: { maps: [...], stats: true }`.

## Command line

```bash
raylith list rocks                       # or minerals
raylith show granite > my_rock.yml       # a starting point; also a mineral, or settings
raylith check my_rock.yml                # finds mistakes without computing
raylith render my_rock.yml --mode ppl xpl --stage-deg 0 45 --set settings.light.lamp=halogen
```

## With an AI agent, or without

Raylith needs no AI, no account and no network. If you work with an agent, it can use Raylith for you:

- **A guide that it reads** (a skill): `raylith skill --to ~/.claude/skills`, or the skills folder of your agent. Without an agent, paste
  what `raylith skill` prints in any free chat, ask for the rock that you want, and run the file that it writes.
- **Tools that it calls** (an MCP server), for applications that show images in the conversation:
  `pip install "raylith[mcp]"`, then declare it:

```json
{ "mcpServers": { "raylith": { "command": "raylith", "args": ["mcp", "--folder", "/path/to/my/images"] } } }
```

It runs on your computer and writes in that folder only. Models that run locally can use it too, if their application knows MCP.

## Gallery

| | |
|---|---|
| ![](docs/images/rocks/gabbro.jpg) Gabbro | ![](docs/images/rocks/basalt.jpg) Basalt |
| ![](docs/images/rocks/granite.jpg) Granite | ![](docs/images/rocks/charnockite.jpg) Charnockite |
| ![](docs/images/rocks/marble.jpg) Marble | ![](docs/images/rocks/sandstone.jpg) Sandstone |
| ![](docs/images/rocks/dunite.jpg) Dunite | ![](docs/images/rocks/quartzite.jpg) Quartzite |
| ![](docs/images/rocks/sulfide_ore.jpg) Sulfide ore, reflected light | ![](docs/images/rocks/foliated_gabbro.jpg) Foliated gabbro |
| ![](docs/images/rocks/sand.jpg) Sand set in resin | ![](docs/images/rocks/muscovite_schist.jpg) Muscovite schist |
| ![](docs/images/rocks/tholeiitic_basalt.jpg) Tholeiitic basalt | ![](docs/images/rocks/lithic_sandstone.jpg) Lithic sandstone |
| ![](docs/images/rocks/quartz_mylonite.jpg) Quartz mylonite | |

Gabbro on the rotating stage, at 0, 20, 45 and 70 degrees:

![](docs/images/rocks/gabbro_rotation.jpg)

## What is simulated

- **33 minerals** with sourced optical data ([catalogue](catalog/README.md)).
- **Light**: birefringence, extinction, pleochroism, dispersion with its anomalous colours, accessory plate and quartz wedge,
  reflected light, and the stage that turns as a moving picture.
- **Grains**: crystal faces, cleavages, twins, zoning, strain, fractures, fluid inclusions, alteration,
  perthite, myrmekite, halos around zircon.
- **Alteration**: a mineral that eats another from its edges and cracks (`alteration: { replaced: { by: hornblende, edge_um: 60 } }`),
  with exact labels.
- **Deformation**: tilted foliation (`foliation`); cracks, long breaks, crushed bands and contacts (`damage`);
  veins (`placement: { vein: true }`).
- **Fragments**: grains that are pieces of another rock (`rock: gabbro`), loose or packed, air bubbles.
- **Rocks**: clustered minerals, folds, weathering stains, pits left by polishing.
- **Microscope**: relief and Becke lines, uneven section thickness, objective blur, camera noise.

![Michel-Levy chart computed by Raylith](docs/images/michel_levy.png)

## Real or simulated

Real photographs are kept apart in [`references/`](references/README.md), with their authors and licences.
What is still missing is listed in [`TODO.md`](TODO.md).

```bash
python examples/compare.py      # side by side, with the camera fitted to each photograph, and measured gaps
python examples/blind_test.py   # shuffled real and simulated views, to submit to petrographers
```

## Roadmap

1. Single-crystal optics: done
2. Whole rocks and thin sections: done, realism still improving
3. Dataset export for machine learning: images, masks, COCO, HDF5 and Zarr done
4. Conoscopy, reflected-light detail, finer rock textures, blind test with petrographers

## Tests

```bash
cargo test --release -p raylith-core
python -m pytest tests
```

Licensed under [Apache-2.0](LICENSE). An ArkheOx project.
