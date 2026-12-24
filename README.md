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

Twelve rocks are included: `raylith.rocks()`. Write your own as a short recipe:

```python
rock = raylith.Rock.from_yaml("""
name: my_rock
matrix: { size_um: 300, suture_um: 20 }
phases:                      # from the first to crystallize to the last
  - { mineral: garnet, fraction: 0.1, habit: crystal, size_um: 800 }
  - { mineral: quartz, fraction: 0.9 }
""")
```

## Make a dataset

```bash
python -m raylith.dataset out --rocks granite gabbro --count 100 --coco
```

Each sample is a new rock with its own proportions and grain sizes: one plane-polarized image, seven
images between crossed polars at 0 to 90 degrees, and exact masks of minerals and grains, all
pixel-aligned. The same seed always gives the same files.
`--supersample 1` is faster, with harder edges.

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

Gabbro on the rotating stage, at 0, 20, 45 and 70 degrees:

![](docs/images/rocks/gabbro_rotation.jpg)

## What is simulated

- **31 minerals** with sourced optical data ([catalogue](catalog/README.md)).
- **Light**: birefringence, extinction, pleochroism, dispersion, accessory plate, reflected light.
- **Grains**: crystal faces, cleavages, twins, zoning, strain, fractures, fluid inclusions, alteration,
  perthite, myrmekite, halos around zircon.
- **Alteration**: a mineral that eats another from its edges and cracks (`replaced: { by: hornblende, edge_um: 60 }`),
  with exact labels.
- **Deformation**: tilted foliation (`tilt_deg`), cracked and crushed bands (`shear`), long breaks
  (`breaks`), contacts turned into dark seams (`crushing`), veins (`vein: true`).
- **Fragments**: grains that are pieces of another rock (`rock: gabbro`), loose or packed, air bubbles.
- **Rocks**: clustered minerals, folds, weathering stains, pits left by polishing.
- **Microscope**: relief and Becke lines, uneven section thickness, objective blur, camera noise.

![Michel-Levy chart computed by Raylith](docs/images/michel_levy.png)

## Real or simulated

Real photographs are kept apart in [`references/`](references/README.md), with their authors and licences.
What still differs from them is listed in [`TODO.md`](TODO.md).

```bash
python examples/compare.py      # side by side, with the camera fitted to each photograph, and measured gaps
python examples/blind_test.py   # shuffled real and simulated views, to submit to petrographers
```

## Roadmap

1. Single-crystal optics: done
2. Whole rocks and thin sections: done, realism still improving
3. Dataset export for machine learning: images, masks and COCO done, HDF5 and Zarr to come
4. Conoscopy, reflected-light detail, finer rock textures, blind test with petrographers

## Tests

```bash
cargo test --release -p raylith-core
python -m pytest tests
```

Licensed under [Apache-2.0](LICENSE). An ArkheOx project.
