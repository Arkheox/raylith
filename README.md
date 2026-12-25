![Raylith: thin sections of rock, computed from the physics of light](docs/images/plates/hero.jpg)

# Raylith

**A virtual petrographic microscope.** Raylith grows a rock crystal by crystal, cuts a slice 30 um thick, and sends
polarized light through it. You get the image that the eyepiece would show, and the exact answer for each pixel:
which mineral, which grain, turned which way.

Rust core, Python API, command line. It runs on an ordinary processor, with no graphics card, no screen, no account and no network.

> **Early development.** The API can change. Raylith is not on PyPI yet: it is built from source.

## Contents

- [Why](#why)
- [Real or simulated?](#real-or-simulated)
- [Start in five minutes](#start-in-five-minutes)
- [How it works](#how-it-works)
- [What you can do](#what-you-can-do)
  - [Look through the microscope](#look-through-the-microscope)
  - [Turn the stage](#turn-the-stage)
  - [Write your own rock](#write-your-own-rock)
  - [Get the exact answers](#get-the-exact-answers)
  - [Make a dataset](#make-a-dataset)
  - [Measure](#measure)
  - [See the rock in 3D](#see-the-rock-in-3d)
  - [Line up the crystals](#line-up-the-crystals)
  - [Find the optic axes](#find-the-optic-axes)
  - [Fill the pores with blue resin](#fill-the-pores-with-blue-resin)
  - [Match your own microscope](#match-your-own-microscope)
- [The minerals](#the-minerals)
- [Change anything](#change-anything)
- [Command line](#command-line)
- [With an AI agent, or without](#with-an-ai-agent-or-without)
- [Gallery](#gallery)
- [Limits](#limits)
- [Roadmap](#roadmap)
- [Contribute, cite, licence](#contribute-cite-licence)

## Why

![A photograph is silent; a computed section comes with its minerals, grains and crystal directions](docs/images/plates/need.jpg)

To train a model or to check a method, one needs sections whose content is known. A person who outlines grains by hand is slow,
and two people do not draw the same outlines. Raylith goes the other way round: the rock is known first, the image is computed from it.

## Real or simulated?

Can a computed rock look like a real one? On the left, a photograph of a real rock, taken through a microscope. On the right,
a rock of the same kind made by Raylith. Not the same grains: the same sort of rock.

Each rock is shown in the two lights that geologists use:

- above, **plain light**: PPL in English, LPNA in French. It shows the minerals' own colours, their outlines and cracks.
- below, **crossed polars**: XPL in English, LPA in French. A second filter brings out the bright colours used to tell minerals apart.

### Gabbro

![Gabbro: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/gabbro.jpg)

Original photograph: [IODP Expedition 345, U1415I-3R-4, section 18](https://zenodo.org/records/15556047) · [copy used here](references/gabbro) · [recipe of our rock](rocks/gabbro.yml)

### Basalt

![Basalt: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/basalt.jpg)

Original photograph: [IODP Expedition 367, U1500B-67R-3, section 27](https://zenodo.org/records/14179502) · [copy used here](references/basalt) · [recipe of our rock](rocks/basalt.yml)

### Charnockite

![Charnockite: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/charnockite.jpg)

Original photograph: [RAMS, Charnockite-2](https://zenodo.org/records/21704195) · [copy used here](references/charnockite) · [recipe of our rock](rocks/charnockite.yml)

### Seven more rocks

Click a name to open it.

<details>
<summary><b>Foliated gabbro</b></summary>

![Foliated gabbro: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/foliated_gabbro.jpg)

Original photograph: [IODP Expedition 345, U1415I-4R-2, section 20](https://zenodo.org/records/15556047) · [copy used here](references/foliated_gabbro) · [recipe of our rock](rocks/foliated_gabbro.yml)

</details>

<details>
<summary><b>Sand set in resin</b></summary>

![Sand set in resin: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/sand.jpg)

Original photograph: [IODP Expedition 345, U1415I-3R-3, section 17](https://zenodo.org/records/15556047) · [copy used here](references/sand) · [recipe of our rock](rocks/sand.yml)

</details>

<details>
<summary><b>Dunite</b></summary>

![Dunite: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/dunite.jpg)

Original photograph: [RAMS, Dunite-3](https://zenodo.org/records/21704195) · [copy used here](references/dunite) · [recipe of our rock](rocks/dunite.yml)

</details>

<details>
<summary><b>Granite</b></summary>

![Granite: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/granite.jpg)

Original photograph: [RAMS, Granite-1](https://zenodo.org/records/21704195) · [copy used here](references/granite) · [recipe of our rock](rocks/granite.yml)

</details>

<details>
<summary><b>Lithic sandstone</b></summary>

![Lithic sandstone: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/lithic_sandstone.jpg)

Original photograph: [IODP Expedition 367, U1499B-34R-2, section 8](https://zenodo.org/records/14179502) · [copy used here](references/lithic_sandstone) · [recipe of our rock](rocks/lithic_sandstone.yml)

</details>

<details>
<summary><b>Muscovite schist</b></summary>

![Muscovite schist: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/muscovite_schist.jpg)

Original photograph: [RAMS, Muscovite-Schist-2](https://zenodo.org/records/21704195) · [copy used here](references/muscovite_schist) · [recipe of our rock](rocks/muscovite_schist.yml)

</details>

<details>
<summary><b>Tholeiitic basalt</b></summary>

![Tholeiitic basalt: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/tholeiitic_basalt.jpg)

Original photograph: [RAMS, Tholeiitic-Basalt-2](https://zenodo.org/records/21704195) · [copy used here](references/tholeiitic_basalt) · [recipe of our rock](rocks/tholeiitic_basalt.yml)

</details>

### What was adjusted

The recipe of each rock was tuned on the photograph, and the brightness and tint of the camera were fitted to it. For gabbro, basalt
and granite, the sample shown was picked among a few; the seeds are in [`examples/side_by_side.py`](examples/side_by_side.py).
Petrographers have not yet sorted real from simulated in a blind test: until then, nobody can say that these images pass for real.
The measured gaps are at the end of [`TODO.md`](TODO.md).

The photographs are the work of their authors, under CC BY 4.0, cropped for this page:
[RAMS](https://zenodo.org/records/21704195), J. Zhu and J. Yang; [IODP Expedition 345](https://zenodo.org/records/15556047), K. M. Gillis, J. E. Snow, A. Klaus et al.;
[IODP Expedition 367](https://zenodo.org/records/14179502), H. C. Larsen, Z. Sun, J. M. Stock, Z. Jian et al.
Details in [`references/`](references/README.md).

```bash
python examples/side_by_side.py   # makes these images again
python examples/compare.py        # measures the gaps
python examples/blind_test.py     # shuffles real and simulated views, to submit to petrographers
```

## Start in five minutes

Needs Rust 1.85 or later and Python 3.10 or later.

```bash
pip install -e ".[dev]"
raylith render granite --mode ppl xpl --out my_images
```

The same in Python:

```python
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(1000, 1000, pixel_um=2.5, seed=1)

Image.fromarray(section.image("ppl")).save("ppl.png")
Image.fromarray(section.image("xpl", stage_deg=30)).save("xpl.png")
```

![Granite, plane-polarized light and crossed polars](docs/images/rocks/granite.jpg)

The same seed always gives the same image. Another seed gives another sample of the same rock.

## How it works

![Recipe, rock in 3D, slice, light, camera; and the layers of the software](docs/images/plates/architecture.jpg)

No colour is painted and no texture is pasted. Each crystal has its place, its shape and its direction; the colours follow
from the equations below.

![The path of light and its four equations, with the Michel-Levy chart that they give](docs/images/plates/light.jpg)

More in [the architecture](docs/architecture.md): the choices, what is measured and what is estimated.

## What you can do

### Look through the microscope

![Plain light, crossed polars, turned stage, accessory plate, reflected light, conoscopy](docs/images/plates/modes.jpg)

```python
schist = raylith.Rock("mica_schist").cut(800, 800, pixel_um=3, seed=7)

schist.image("ppl")                         # plane-polarized light
schist.image("xpl", stage_deg=45)           # crossed polars, stage turned
schist.image("xpl", plate_nm=530)           # with the red accessory plate
raylith.Rock("sulfide_ore").cut(600, 600).image("rl")   # reflected light
```

Also: polars not quite crossed, quarter-wave plate, quartz wedge, halogen lamp, relief and Becke lines, blur, noise, dark
corners, scratches, images in 8 or 16 bits.

### Turn the stage

![Garnet mica schist on the turning stage, in both lights](docs/images/plates/stage.webp)

```python
raylith.save_turn("schist.webp", schist)    # or .gif, .png
```

### Write your own rock

A recipe is a short text, from the first mineral to crystallize to the last:

```python
rock = raylith.Rock.from_yaml("""
name: my_rock
mosaic: { size_um: 300, suture_um: 20 }
phases:
  - { mineral: garnet, fraction: 0.1, habit: crystal, size_um: 800 }
  - { mineral: quartz, fraction: rest }
""")
```

![Sixteen details: twins, zoning, perthite, myrmekite, strain, chiastolite, fractures and more](docs/images/plates/details.jpg)

Halos around zircon, inclusions, cleavages, polishing pits, air bubbles and stains are there too.
**[The illustrated guide](docs/guide.md) shows each setting of a recipe with pictures.** A mistake in a recipe is
explained, with its place and the closest valid name.

### Get the exact answers

![Twelve maps aligned with the image](docs/images/plates/maps.jpg)

```python
section.mineral_map()          # mineral of each pixel
section.grain_map()            # grain of each pixel
section.birefringence_map()    # also thickness, retardation, extinction, slow, orientation
section.structure_map()        # pores, grains, matrix, cracks; also outline, boundary, distance
section.twin_map()             # also intergrowth, composition, cleavage, crack, inclusion, alteration
```

They are NumPy arrays. From the command line, `raylith render granite --maps mineral grain birefringence` writes them as files.

### Make a dataset

![Twelve samples of one simulation: image, minerals, grains](docs/images/plates/dataset.jpg)

```bash
raylith run examples/training.yml --out dataset
```

One file names the rocks, the cuts, the views and the camera; `between` draws a new value for each section
([example](examples/training.yml)):

```yaml
version: 1
rocks: [granite, gabbro, basalt, marble]
count: 100
seed: 42
vary: 0.2                                          # each section is another sample of its rock
cut: { width: 1000, height: 1000, pixel_um: { between: [2, 4] } }
views:
  - { mode: ppl }
  - { mode: xpl, stage_deg: [0, 15, 30, 45, 60, 75, 90] }
output: { image: jpg, maps: [mineral, grain], coco: true }
```

PNG, TIFF, JPEG, COCO, HDF5 or Zarr. A stopped run goes on where it was. The same samples can feed a model without any file:

```python
simulation = raylith.Simulation.open("examples/training.yml")
sample = simulation[0]     # sample.images, sample.maps, sample.settings
```

### Measure

![A point count against the truth; sizes seen in the slide against sizes in the rock](docs/images/plates/measures.jpg)

```python
raylith.measure.point_count(section, 300)     # with its error, and the truth
raylith.measure.size_distribution(section)
raylith.measure.contacts(section)             # which mineral touches which, more or less than by chance
raylith.measure.rock_name(section)            # also pores, junctions, roundness, misorientation, cracks...
section.stats()                               # shares, sizes, sorting, preferred orientation
section.grains()                              # one line for each grain, ready for pandas
```

### See the rock in 3D

![The rock around the slide, open to show the thin section inside](docs/images/plates/solid.jpg)

```python
raylith.save_solid("granite.html", section)           # a page to open, turn and take apart
raylith.save_solid("grain.glb", section, grain=12)    # one whole grain, for Blender; .vtp for ParaView
section.true_stats()                                  # real sizes, beside those seen in the slide
```

### Line up the crystals

In a deformed rock the crystals line up. The recipe chooses how, the section measures it, and pole figures show it.

![The same grains, turned at random and then lined up, with their pole figures](docs/images/orientation.jpg)

```yaml
- mineral: quartz
  fraction: rest
  lattice:
    - { axis: c, along: side, spread_deg: 20, share: 0.55 }     # the others are turned at random
```

```python
mylonite = raylith.Rock("quartz_mylonite").cut(600, 600, seed=2)
mylonite.pole_figure("quartz", "c")                   # times random, on an equal-area disc
raylith.save_ebsd("mylonite.ctf", mylonite)           # an EBSD map; `raylith ebsd` reads yours into a recipe
```

### Find the optic axes

![Interference figures of grains from four rocks; red circles: optic axes as given by the engine](docs/images/conoscopy.jpg)

```python
section.interference_figure(column=120, row=80)            # the crystal at this pixel
raylith.Catalog().interference_figure("quartz", euler_deg=(0, 0, 0), plate_nm=530)
raylith.conoscopy.figures(section, pick="optic_axis")      # the most telling grain of each mineral, its sign and 2V
```

### Fill the pores with blue resin

![The same sandstone in clear and in blue resin](docs/images/blue_resin.jpg)

```bash
raylith render sandstone --set 'settings.mount.absorption_per_mm=[2, 12, 60]'
```

### Match your own microscope

Give one of your photographs: Raylith finds the exposure, tint, contrast and blur that bring its image closest, then measures
what still differs.

```python
import numpy as np
from raylith.photo import compare, fit_camera

photo = np.asarray(Image.open("references/granite/ppl.jpg").convert("RGB"))
granite = raylith.Rock("granite").cut(photo.shape[1], photo.shape[0], pixel_um=3, seed=5)
fitted = fit_camera(granite, photo, "ppl")                 # exposure and camera
compare(granite.image("ppl", **fitted), photo)             # tones, colours, edges, grains, spectrum
```

## The minerals

The catalogue holds 33 minerals. Light goes through 26 of them:

![Twenty-six minerals in their rock, each circled, in plain light and between crossed polars](docs/images/plates/minerals.jpg)

The seven others stop it, and are looked at on a polished surface:

![A polished ore with pyrite, chalcopyrite, bornite, galena, tennantite, ilmenite and magnetite, numbered](docs/images/plates/ores.jpg)

Refractive indices, optic angles and reflectances come from published sources, named for each mineral in
[the catalogue](catalog/README.md). Colours and textures without a published figure are estimated, and marked as such.
You can add a mineral in a recipe, without touching the code.

## Change anything

Numbers that shape the images are not hidden in the code. They are in two files, each with its meaning and origin:

- [`catalog/mineral_catalog.yml`](catalog/mineral_catalog.yml): each mineral, its indices, colours, faces,
  cleavages, twins and flaws.
- [`catalog/settings.yml`](catalog/settings.yml): the engine, 429 settings such as the lamp, the resin, the halos,
  the look of cracks and dust, and the precision of the calculation.

A recipe gives only what differs:

```yaml
settings:
  light: { lamp: halogen }
  halo: { radius_um: 25 }
minerals:
  biotite: { crystal: { fractures: 0.2 } }
```

From Python: `rock.replace(settings={"light": {"lamp": "halogen"}})`. Everything is listed in [the interface](docs/interface.md).

## Command line

```bash
raylith list rocks                       # or minerals, fabrics
raylith show granite > my_rock.yml       # a starting point; also a mineral, or settings
raylith check my_rock.yml                # finds mistakes without computing
raylith render my_rock.yml --mode ppl xpl --stage-deg 0 45 --maps mineral grain --stats
raylith render my_rock.yml --turn webp --solid html --figures --ebsd
raylith run my_dataset.yml --out dataset
```

## With an AI agent, or without

Raylith needs no AI. If you work with an agent, it can use Raylith for you:

- **A guide that it reads** (a skill): `raylith skill --to ~/.claude/skills`, or the skills folder of your agent. Without an
  agent, paste what `raylith skill` prints in any free chat, ask for the rock that you want, and run the file that it writes.
- **Tools that it calls** (an MCP server), for applications that show images in the conversation: `pip install -e ".[mcp]"`,
  then declare it:

```json
{ "mcpServers": { "raylith": { "command": "raylith", "args": ["mcp", "--folder", "/path/to/my/images"] } } }
```

It runs on your computer and writes in that folder only. Models that run locally can use it too, if their application knows MCP.

## Gallery

Sixteen rocks are included. All these images are computed.

| | |
|---|---|
| ![](docs/images/rocks/gabbro.jpg) Gabbro | ![](docs/images/rocks/basalt.jpg) Basalt |
| ![](docs/images/rocks/granite.jpg) Granite | ![](docs/images/rocks/charnockite.jpg) Charnockite |
| ![](docs/images/rocks/marble.jpg) Marble | ![](docs/images/rocks/sandstone.jpg) Sandstone |
| ![](docs/images/rocks/dunite.jpg) Dunite | ![](docs/images/rocks/quartzite.jpg) Quartzite |
| ![](docs/images/rocks/sulfide_ore.jpg) Sulfide ore | ![](docs/images/rocks/foliated_gabbro.jpg) Foliated gabbro |
| ![](docs/images/rocks/sand.jpg) Sand | ![](docs/images/rocks/muscovite_schist.jpg) Muscovite schist |
| ![](docs/images/rocks/tholeiitic_basalt.jpg) Tholeiitic basalt | ![](docs/images/rocks/lithic_sandstone.jpg) Lithic sandstone |
| ![](docs/images/rocks/quartz_mylonite.jpg) Quartz mylonite | ![](docs/images/rocks/mica_schist.jpg) Mica schist |

Gabbro on the rotating stage, at 0, 20, 45 and 70 degrees:

![](docs/images/rocks/gabbro_rotation.jpg)

## Limits

- No blind test with petrographers yet, and no proof yet that a model trained here works on real sections.
- Light goes straight through the slice: it does not bend at slanted contacts.
- How birefringence changes with colour is known for quartz and calcite only.
- Recipes of the ten compared rocks were tuned on one photograph each, not on the variety of a rock type.

The full list, with what remains to be done for each rock, is in [`TODO.md`](TODO.md).

## Roadmap

1. Optics of a crystal, whole rocks, thin sections: done, realism still improving
2. Datasets, exact maps, measurements, 3D, conoscopy: done
3. Blind test with petrographers, and training proof on real sections
4. Packages ready to install
5. Tool to score a model against the truth

## Contribute, cite, licence

```bash
cargo test --release -p raylith-core
python -m pytest tests
python examples/plates.py                # makes the plates of this page again
```

Rules of the project, and the way from a change to a release: [`CONTRIBUTING.md`](CONTRIBUTING.md).

Code under [Apache-2.0](LICENSE). The photographs in `references/`, and their crops in `docs/images/compare/` and in the first plate
("Why"), keep their own licence, CC BY 4.0: cite their authors. An ArkheOx project.
