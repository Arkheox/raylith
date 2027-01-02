![Raylith: thin sections of rock, computed from the physics of light](docs/images/plates/hero.webp)

# Raylith

**A virtual petrographic microscope.** Raylith grows a rock crystal by crystal, cuts a slice 30 um thick, and sends
polarized light through it. You get the image that the eyepiece would show, and the exact answer for each pixel:
which mineral, which grain, turned which way.

Rust core, Python API, command line. It runs on an ordinary processor, with no graphics card, no screen, no account and no network.

**Site and examples: [raylith.arkheox.com](https://raylith.arkheox.com)**

> **Work in progress.** The minerals and the rocks are still being compared with real thin sections, one by one, and some are known to be
> wrong. No petrographer has validated anything yet: do not take an image of Raylith for a reference.
> What is checked, what is wrong and what comes next is written, with the sources, in the [register of the minerals](docs/registre-mineraux.md) (in French) and in [`TODO.md`](TODO.md).
>
> This is a first version, 0.0.1: the API can change.

## Contents

- [Why](#why)
  - [How it started](#how-it-started)
  - [What it is, and what it is not](#what-it-is-and-what-it-is-not)
  - [Five ways to use it](#five-ways-to-use-it)
- [Real or simulated?](#real-or-simulated)
- [Start in five minutes](#start-in-five-minutes)
  - [Install it](#1-install-raylith-once), [write your rock](#2-write-your-rock), [make the images](#3-make-the-images)
  - [The same in Python](#the-same-in-python)
- [The studio](#the-studio)
- [How it works](#how-it-works)
- [What you can do](#what-you-can-do)
  - [Everything it does](#everything-it-does)
  - [For everyone](#for-everyone)
    - [Write your own rock](#write-your-own-rock)
    - [Look through the microscope](#look-through-the-microscope)
    - [Turn the stage](#turn-the-stage)
    - [Add the flaws of a real slide](#add-the-flaws-of-a-real-slide)
    - [Get the exact answers](#get-the-exact-answers)
    - [Measure](#measure)
    - [See the rock in 3D](#see-the-rock-in-3d)
    - [Make a dataset](#make-a-dataset)
    - [Choose the files](#choose-the-files)
  - [For specialists](#for-specialists)
    - [Watch what the light does](#watch-what-the-light-does)
    - [Study a single crystal](#study-a-single-crystal)
    - [Find the optic axes](#find-the-optic-axes)
    - [Line up the crystals](#line-up-the-crystals)
    - [Fill the pores with blue resin](#fill-the-pores-with-blue-resin)
    - [Match your own microscope](#match-your-own-microscope)
- [The minerals](#the-minerals)
- [Gallery](#gallery)
- [Can you trust it?](#can-you-trust-it)
  - [Checked by another program](#checked-by-another-program)
  - [Raylith in numbers](#raylith-in-numbers)
  - [What was adjusted](#what-was-adjusted)
  - [Limits](#limits)
- [Change anything](#change-anything)
- [Command line](#command-line)
- [With an AI agent, or without](#with-an-ai-agent-or-without)
- [Roadmap](#roadmap)
- [Contribute, cite, licence](#contribute-cite-licence)

## Why

![A photograph is silent; a computed section comes with its minerals, grains and crystal directions](docs/images/plates/need.webp)

To train a model or to check a method, one needs sections whose content is known. A person who outlines grains by hand is slow,
and two people do not draw the same outlines. Raylith goes the other way round: the rock is known first, the image is computed from it.

### How it started

![Twenty-four coloured squares among three thousand grey ones: the annotations of one morning, and those that a model needs](docs/images/plates/story.webp)

> One morning, from 6 a.m. to noon, I outlined grains by hand on photographs of thin sections, to train PetroNet, a model that
> recognizes minerals. **Six hours later I had 24 annotations.** Drawing was slow, and deciding the exact name of each mineral was
> harder still. A model needs thousands.
>
> Two other problems had been on my mind for a long time. Which piece of rock should go to the laboratory, when each thin section
> costs time and money? And how do you teach microscopy in a university that has few microscopes, or none?
>
> The three have one answer: compute the thin section from the rock. **That is Raylith.**

### What it is, and what it is not

Raylith is a petrographic microscope in software: you describe a rock, it gives the images of its thin section and what is in them.
It replaces the long hours spent outlining grains by hand, and the trials that would each need a new slide.
It does not replace a real slide, nor the petrographer who reads it: a computed rock shows what its recipe says, not what lies in your field.

### Five ways to use it

The commands below work once Raylith is [installed](#start-in-five-minutes).

#### 1. Train a model to recognize minerals and grains

- **The problem:** a model needs hundreds of labelled images. By hand, each grain must be outlined and named.
- **With Raylith:** one file describes the rocks, and says what changes from one section to the next: sizes, proportions, scale, camera.
- **You get:** 100 sections, each in 8 aligned views, with the mask of the minerals, the mask of the grains and a COCO file.

```bash
raylith run examples/training.yml --out dataset
```

Not proven yet: that a model trained on these images works on real slides. Keep real ones to test it. [More on datasets](#make-a-dataset)

#### 2. Check a method of measurement

- **The problem:** you count points, or a program outlines the grains. Is the result right? On a real slide, nobody knows the true answer.
- **With Raylith:** run your method on a computed image, then compare with the truth, known for each pixel.
- **You get:** the images, the true masks and, here, a count of 306 points: it finds 62.1 % of quartz where there is 63.1 %.

```bash
raylith render sandstone --mode ppl xpl --maps mineral grain --measure point_count --out check
```

[More on measurements](#measure)

#### 3. Teach the microscope without a microscope

- **The problem:** polarizing microscopes and good slides are expensive, and students have to share them.
- **With Raylith:** any computer turns the stage, crosses the polars and opens the rock.
- **You get:** the images, a film of the turning stage in each light, interference figures with their answers, and a page where the
  student turns the rock in 3D.

```bash
raylith render mica_schist --mode ppl xpl --turn webp --figures optic_axis --solid html --out lesson
```

[More on the stage](#turn-the-stage), [on 3D](#see-the-rock-in-3d)

#### 4. Try an idea before sawing the rock

- **The problem:** what would this rock look like with finer grains, more mica, or a thicker slide? Each answer takes a new sample and a new slide.
- **With Raylith:** change one value, and look.
- **You get:** two images to compare. Here, the same quartzite with grains of 330 um, then of 120 um.

```bash
raylith render quartzite --mode xpl --out before
raylith render quartzite --mode xpl --set mosaic.size_um=120 --out after
```

[More on recipes](#write-your-own-rock)

#### 5. Study deformed rocks

- **The problem:** in a deformed rock, the crystals line up. Measuring it takes an electron microscope (a method called EBSD), and programs
  such as MTEX or orix to read the result.
- **With Raylith:** choose how the crystals line up, and get the file that such an instrument would write.
- **You get:** the image, a `.ctf` file for MTEX or orix, and how strongly each mineral is lined up. You can test your analysis on it, since
  the answer is known.

```bash
raylith render quartz_mylonite --mode xpl --ebsd --measure lattice --out mylonite
```

[More on lined-up crystals](#line-up-the-crystals)

## Real or simulated?

Can a computed rock look like a real one? On the left, a photograph of a real rock, taken through a microscope. On the right,
a rock of the same kind made by Raylith. Not the same grains: the same sort of rock. Each recipe was tuned on its photograph:
see [what was adjusted](#what-was-adjusted).

Each rock is shown in the two lights that geologists use:

- above, **plain light**: PPL in English, LPNA in French. It shows the minerals' own colours, their outlines and cracks.
- below, **crossed polars**: XPL in English, LPA in French. A second filter brings out the bright colours used to tell minerals apart.

### Gabbro

![Gabbro: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/gabbro.webp)

Original photograph: [IODP Expedition 345, U1415I-3R-4, section 18](https://zenodo.org/records/15556047) · [copy used here](references/gabbro) · [recipe of our rock](rocks/gabbro.yml)

### Basalt

![Basalt: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/basalt.webp)

Original photograph: [IODP Expedition 367, U1500B-67R-3, section 27](https://zenodo.org/records/14179502) · [copy used here](references/basalt) · [recipe of our rock](rocks/basalt.yml)

### Charnockite

![Charnockite: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/charnockite.webp)

Original photograph: [RAMS, Charnockite-2](https://zenodo.org/records/21704195) · [copy used here](references/charnockite) · [recipe of our rock](rocks/charnockite.yml)

### Seven more rocks

Click a name to open it.

<details>
<summary><b>Foliated gabbro</b></summary>

![Foliated gabbro: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/foliated_gabbro.webp)

Original photograph: [IODP Expedition 345, U1415I-4R-2, section 20](https://zenodo.org/records/15556047) · [copy used here](references/foliated_gabbro) · [recipe of our rock](rocks/foliated_gabbro.yml)

</details>

<details>
<summary><b>Sand set in resin</b></summary>

![Sand set in resin: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/sand.webp)

Original photograph: [IODP Expedition 345, U1415I-3R-3, section 17](https://zenodo.org/records/15556047) · [copy used here](references/sand) · [recipe of our rock](rocks/sand.yml)

</details>

<details>
<summary><b>Dunite</b></summary>

![Dunite: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/dunite.webp)

Original photograph: [RAMS, Dunite-3](https://zenodo.org/records/21704195) · [copy used here](references/dunite) · [recipe of our rock](rocks/dunite.yml)

</details>

<details>
<summary><b>Granite</b></summary>

![Granite: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/granite.webp)

Original photograph: [RAMS, Granite-1](https://zenodo.org/records/21704195) · [copy used here](references/granite) · [recipe of our rock](rocks/granite.yml)

</details>

<details>
<summary><b>Lithic sandstone</b></summary>

![Lithic sandstone: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/lithic_sandstone.webp)

Original photograph: [IODP Expedition 367, U1499B-34R-2, section 8](https://zenodo.org/records/14179502) · [copy used here](references/lithic_sandstone) · [recipe of our rock](rocks/lithic_sandstone.yml)

</details>

<details>
<summary><b>Muscovite schist</b></summary>

![Muscovite schist: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/muscovite_schist.webp)

Original photograph: [RAMS, Muscovite-Schist-2](https://zenodo.org/records/21704195) · [copy used here](references/muscovite_schist) · [recipe of our rock](rocks/muscovite_schist.yml)

</details>

<details>
<summary><b>Tholeiitic basalt</b></summary>

![Tholeiitic basalt: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/tholeiitic_basalt.webp)

Original photograph: [RAMS, Tholeiitic-Basalt-2](https://zenodo.org/records/21704195) · [copy used here](references/tholeiitic_basalt) · [recipe of our rock](rocks/tholeiitic_basalt.yml)

</details>

## Start in five minutes

![Write your rock in a file, type one command, open the folder of images](docs/images/plates/first_steps.webp)

### 1. Install Raylith, once

**The simplest way**, with [Python](https://www.python.org/downloads/) 3.10 or later and nothing else. In a terminal:

```bash
pip install raylith
```

The engine comes ready to use, there is nothing to compile, for:

| System | Computers |
|---|---|
| Windows | 64-bit Intel or AMD |
| macOS | Apple chip (macOS 11 or later) or Intel (macOS 10.12 or later) |
| Linux | 64-bit Intel, AMD or ARM (glibc 2.17 or later: Ubuntu, Debian, Fedora...) |

If the terminal does not know `pip`, write `python -m pip install raylith` on Windows, `python3 -m pip install raylith` on macOS and Linux.
If it answers `externally-managed-environment`, as recent Linux systems do, make a place for Raylith first:

```bash
python3 -m venv raylith-env
source raylith-env/bin/activate
pip install raylith
```

**The latest work, not yet released.** It is compiled on your computer, in a minute or two: you also need [Rust](https://rustup.rs) 1.85 or
later and [Git](https://git-scm.com/downloads).

```bash
pip install git+https://github.com/Arkheox/raylith.git
```

**With the source code**, to read it or change it, and to have the examples of this page. It needs Rust and Git too:

```bash
git clone https://github.com/Arkheox/raylith.git
cd raylith
pip install .
```

**Check that it works:**

```bash
raylith --version                        # raylith 0.0.1
raylith render granite --out images      # two images of a granite, in the folder images
```

From now on the command `raylith` works in any folder. Prefer the mouse? `raylith studio` opens [the studio](#the-studio) in your browser.
`pip install --upgrade raylith` brings the next version.

### 2. Write your rock

Make a folder of your own, anywhere. In it, create a text file, for example `my_rock.yml`, with the minerals, their share and their size:

```yaml
name: my_rock
mosaic: { size_um: 500 }
phases:
- { mineral: biotite, fraction: 0.12, habit: crystal, size_um: 450 }
- { mineral: plagioclase, fraction: 0.35, habit: crystal, size_um: 700 }
- { mineral: quartz, fraction: rest }
```

`fraction: 0.12` is 12 % of the rock, `rest` is what remains, and sizes are in micrometres (1000 for a millimetre).

### 3. Make the images

Open the terminal in that folder:

```bash
raylith render my_rock.yml --out images
```

Raylith says what it is doing, how far it is and how long remains, then where the images are:

![The terminal while Raylith makes a granite: each step with its time, a bar that advances, then the two files](docs/images/terminal.webp)

`Ctrl+C` stops it at once and says what is kept. `--quiet` says nothing but the files, `--verbose` says more.

It creates the folder `images` beside your file, with two images. If a word is wrong, it says which one, and on which line:

```text
raylith: my_rock.yml: phases[0].mineral: unknown mineral 'biotitte', did you mean 'biotite'? (line 4)
```

### 4. Change something, and ask for more

Change a number in the file, type the command again, and compare:

![A recipe of seven lines, and the thin section after each changed line](docs/images/plates/recipe.webp)

```bash
raylith render my_rock.yml --out images --maps mineral --color     # also which mineral is where, in colours
raylith render my_rock.yml --out images --stage-deg 0 45 --stats   # the slide turned, and the statistics
raylith render granite --out granite                               # one of the 16 rocks that come with Raylith
raylith show granite                                               # its recipe, to copy into a file of yours
```

Every setting is [shown with pictures](docs/guide.md).

### 5. Make thousands of images

A second kind of file says which rocks, how many sections, which views and which masks. [`training.yml`](examples/training.yml) is one, ready to copy:

```bash
raylith run training.yml --out dataset --count 2      # two sections first, to look at them
raylith run training.yml --out dataset                # then all of them; after a stop, the same command goes on
```

| File | Says | Command |
|---|---|---|
| A **rock** ([example](examples/my_granite.yml)) | minerals, sizes, twins, cracks, alteration... | `raylith render my_rock.yml` |
| A **simulation** ([example](examples/training.yml)) | which rocks, how many sections, views, camera, masks, files | `raylith run training.yml --out dataset` |

JSON works too.

### The same in Python

```python
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(1000, 1000, pixel_um=2.5, seed=1)

Image.fromarray(section.image("ppl")).save("ppl.png")
Image.fromarray(section.image("xpl", stage_deg=30)).save("xpl.png")
```

![Granite, plane-polarized light and crossed polars](docs/images/rocks/granite.webp)

The same seed always gives the same image. Another seed gives another sample of the same rock.

## The studio

Everything on one page, with the mouse: no file to write, no code.

```bash
raylith studio
```

![The studio: the minerals of a gabbro on the left, its thin section in plain light and between crossed polars, the settings of the plagioclase on the right, the recipe below](docs/images/studio.webp)

Your browser opens. Choose a rock in the gallery, then:

- **on the left**, the minerals of the rock and the share of each one; add one or take one away;
- **in the middle**, the thin section in both lights; drag on it to turn the stage;
- **on the right**, the settings of what you chose, each with its explanation;
- **below**, the recipe, written for you as you go, ready to be copied or used in the terminal.

**Save** keeps the recipe and both images. The **Series** screen makes many sections at once, each with the map of its minerals, to train a model.

The studio speaks English and French, in light or dark. It runs on your computer: nothing is sent anywhere, and it needs no Internet.
Its files go in a folder `raylith` where you started it; `raylith studio --folder my_rocks` chooses another.

It is young: its screens can still change, and some settings are only in the recipe for now.

## How it works

![One rock followed from its recipe to the block in 3D, the slice, the light and the photo; then what is behind it](docs/images/plates/architecture.webp)

No colour is painted and no texture is pasted. Each crystal has its place, its shape and its direction; the colours follow
from the equations below.

![The path of light and its four equations, with the Michel-Levy chart that they give](docs/images/plates/light.webp)

More in [the architecture](docs/architecture.md): the choices, what is measured and what is estimated.

## What you can do

### Everything it does

| | |
|---|---|
| **[Views](#look-through-the-microscope)** | Plain light (PPL, LPNA), crossed polars (XPL, LPA) or not quite crossed, reflected light, conoscopy, 530 nm and quarter-wave plates, quartz wedge, stage at any angle or [turning](#turn-the-stage) |
| **[Effects of light](#watch-what-the-light-does)** | Birefringence and Michel-Levy colours, extinction, wavy extinction, pleochroism, relief and Becke line, dispersion, anomalous colours |
| **[Minerals](#the-minerals)** | 33, with solid solutions: plagioclase An 0 to 100, olivine Fo 0 to 100, orthopyroxene En 70 to 100. Add yours |
| **[Rocks](#gallery)** | 16 ready, or your own recipe. Igneous, metamorphic and sedimentary textures, pieces of other rocks, folds, light and dark layers, ooids, shells and foraminifera, veins that branch, crushed bands, [foliation bent around hard grains](#write-your-own-rock) |
| **[Inside the crystals](#write-your-own-rock)** | Twins (albite, Carlsbad, tartan, calcite, [crosses of staurolite](#write-your-own-rock)), cleavages, fractures, zoning, inclusions, halos, colour that drifts, perthite, myrmekite, chiastolite cross |
| **[Alteration](#write-your-own-rock)** | Sericite, clouding, brown and green zones, anywhere or along the cracks, a mineral that replaces another |
| **[Flaws of the slide and camera](#add-the-flaws-of-a-real-slide)** | Uneven thickness, blur, focus, [aperture of the lens](#add-the-flaws-of-a-real-slide), noise, dark corners, scratches, pits, bubbles, halogen or daylight lamp |
| **[Masks and maps](#get-the-exact-answers)** | 27 of them: minerals, grains, contacts, distances, pores, cracks, birefringence, retardation, extinction angle, crystal directions (Euler angles or quaternions), thickness, twins, composition, alteration |
| **[Datasets](#make-a-dataset)** | Thousands of sections from one file, each different, all repeatable from their seed |
| **[Files](#choose-the-files)** | PNG 8 or 16 bits, JPEG, TIFF, NumPy, CSV, Parquet, JSON, COCO, HDF5, Zarr, films in MP4, GIF, WebP |
| **[Measurements](#measure)** | Point count, grain sizes, contacts, triple junctions, pores, cracks, roundness, name of the rock |
| **[3D](#see-the-rock-in-3d)** | The rock around the slide, a cut in any direction, several slides in one block, a saw, a film through the rock, the volume in small cubes, the grey images of a scanner, true sizes of the grains, export to Blender, ParaView and Fiji |
| **[Orientation of crystals](#line-up-the-crystals)** | Deformed rocks, pole figures, EBSD files read and written |
| **[Your own photographs](#match-your-own-microscope)** | Camera fitted to a photograph, [thickness of the slide](#match-your-own-microscope) found from it, and the gap measured |
| **[Settings](#change-anything)** | 465, all open, each with its meaning |

What it does not do yet is in [Limits](#limits).

### For everyone

#### Write your own rock

A recipe is a short text, in a file (`raylith.Rock.open("my_rock.yml")`) or in the program, from the first mineral to
crystallize to the last:

```python
rock = raylith.Rock.from_yaml("""
name: my_rock
mosaic: { size_um: 300, suture_um: 20 }
phases:
  - { mineral: garnet, fraction: 0.1, habit: crystal, size_um: 800 }
  - { mineral: quartz, fraction: rest }
""")
```

Real crystals are striped, cracked, bent or eaten away. Each of these details is a few words in your file:

![Eight details inside a crystal, without and with: twins, zoning, perthite, myrmekite, strain, dark cross, cracks, sericite](docs/images/plates/details_crystal.webp)

![Eight details of the whole rock, without and with: folds, foliation, crushed bands, veins, pieces of rocks, replacement, stained zones, open contacts](docs/images/plates/details_rock.webp)

Staurolite often grows as two crystals that cross, and now and then as three. Ask for more crosses, or for one angle only:

```yaml
- { mineral: staurolite, fraction: 0.2, habit: crystal, size_um: 900, twins: { share: 1, cross_deg: 60 } }     # or 90
```

![Crosses of staurolite at 60 and 90 degrees and a group of three crystals, in plain light, between crossed polars, and as Raylith knows them](docs/images/plates/crosses.webp)

Rocks have a history: they flow around their hard grains, water follows their cracks, veins branch. One line each:

```yaml
- { mineral: garnet, fraction: 0.1, habit: rounded, size_um: 520, placement: { wrapped: true } }     # the rest bends around them
```

![The same rock without and with: micas bent around garnets, a vein that branches, altered zones along the cracks, a pyroxene whose colour drifts](docs/images/plates/nature.webp)

Veins: `branches: 5` in the `placement` of a `vein`. Alteration: `along_cracks: 1` in `damage.patches`. Colour: `color_drift: 1` in
`inside`. Every line is explained in [`docs/guide.md`](docs/guide.md).

Halos around zircon, inclusions, cleavages, polishing pits, air bubbles and stains are there too.
**[The illustrated guide](docs/guide.md) shows each setting of a recipe with pictures.** A mistake in a recipe is
explained, with its place and the closest valid name.

#### Look through the microscope

![Plain light, crossed polars, turned stage, accessory plate, reflected light, conoscopy](docs/images/plates/modes.webp)

```python
schist = raylith.Rock("mica_schist").cut(800, 800, pixel_um=3, seed=7)

schist.image("ppl")                         # plane-polarized light
schist.image("xpl", stage_deg=45)           # crossed polars, stage turned
schist.image("xpl", plate_nm=530)           # with the red accessory plate
raylith.Rock("sulfide_ore").cut(600, 600).image("rl")   # reflected light
```

Also: a quarter-wave plate (`plate_nm=137`), a quartz wedge (`plate_nm=[0, 1600]`), polars not quite crossed
(`analyzer_offset_deg=10`), and images in 16 bits (`bits=16`).

#### Turn the stage

![Garnet mica schist on the turning stage, in both lights](docs/images/plates/stage.webp)

```python
raylith.save_turn("schist.mp4", schist)     # a film to post or to put in slides; needs: pip install "raylith[mp4]"
raylith.save_turn("schist.webp", schist)    # or .gif, .png: nothing to install
```

#### Add the flaws of a real slide

![Without and with: blur, noise, dark corners, out of focus, polarizers not quite crossed, slide too thick, scratches; and the usual image](docs/images/plates/instrument.webp)

Images come with light flaws, as from a good microscope. Change them, or leave them all out:

```bash
raylith render my_rock.yml --blur-um 2 --noise 0.02 --vignetting 0.3     # the camera
raylith render my_rock.yml --defocus-um 15 --analyzer-offset-deg 3       # the settings of the microscope
raylith render my_rock.yml --thickness-um 36                             # the slide: 30 um is the rule
raylith render my_rock.yml --ideal                                       # the perfect image
```

The same in Python:

```python
camera = raylith.Camera(blur_um=1.0, noise=0.01, vignetting=0.2)
schist.image("xpl", camera=camera, defocus_um=8)
schist.image("xpl", camera=None)                                    # the perfect image
```

The objective has a number engraved on it, its **aperture**. Give it, and Raylith computes the blur of that lens, in focus and out of focus:

![The same place through three lenses, in focus and 20 um out of focus](docs/images/plates/aperture.webp)

```python
lens = raylith.Camera(aperture=0.25)                                # a usual 10x lens; 0.65 for a 40x
schist.image("ppl", camera=lens, defocus_um=0)                      # in focus
schist.image("ppl", camera=lens, defocus_um=20)                     # out of focus
raylith.Camera(aperture=0.65, condenser=0.2)                        # diaphragm closed: sharp deeper, less detail
raylith.Camera(aperture=0.5, exposed_for=0.25)                      # same exposure as with the 0.25 lens: 4 times more light
```

#### Get the exact answers

With each image come up to 27 maps: the true answer for every pixel. Nothing is drawn by hand. Here they all are, in four families.

![A piece of lava circled in the image, then in the maps of minerals, grains, fragments, structure and pores; a last panel shows where the answer is unsure, on a slanted edge between two crystals](docs/images/plates/maps_what.webp)

![Contacts, distance, misorientation and cracks, beside the image](docs/images/plates/maps_edges.webp)

![Thickness, birefringence, retardation, extinction angle and crystal directions, beside the image](docs/images/plates/maps_light.webp)

![Six grains under the microscope, each beside its map: twins, composition, cleavage, inclusions, alteration and a mineral replaced by another](docs/images/plates/maps_inside.webp)

<details>
<summary><b>The 27 maps, and what each is good for</b></summary>

| Map | Good for |
|---|---|
| **What is there** | |
| `mineral_map` | Teach a model to name the minerals (semantic segmentation) |
| `grain_map` | Teach a model to part the grains (instance segmentation); measure their sizes |
| `particle_map` | The same, when a piece of rock must count as one grain |
| `pore_map` | Porosity, size of the holes |
| `structure_map` | Tell grains from cement, pores and cracks |
| `purity_map` | Leave out of a training the pixels where the answer itself is unsure |
| **Where grains meet, and where they break** | |
| `outline_map`, `boundary_map` | Teach a model to draw the contacts, thin or thick |
| `distance_map` | Part grains that touch (U-Net, watershed) |
| `misorientation_map` | Find which contacts part two crystals turned almost alike |
| `crack_map` | All the damage: cracks and crushed contacts |
| `crushed_map` | Crushed contacts alone |
| `fracture_map` | Count the cracks, measure their length and direction |
| **What the light meets** | |
| `thickness_map` | Check or correct the effect of an uneven slide |
| `birefringence_map`, `retardation_map` | Read the interference colours, test a method that measures them |
| `extinction_map`, `slow_map` | Test a method that turns the stage or adds a plate |
| `optic_axis_map` | Study how the crystals line up |
| `orientation_map`, `quaternion_map` | Give the full direction of each crystal to another program |
| **Inside the grains** | |
| `twin_map` | Find the twins, which are not separate grains |
| `composition_map` | See the zones of a crystal, and its growth |
| `cleavage_map` | Tell cleavages from cracks |
| `inclusion_map` | Find bubbles and specks |
| `alteration_map` | Measure how altered the rock is |
| `intergrowth_map` | Find a second mineral inside the first |

</details>

```python
section.mineral_map()          # mineral of each pixel
section.grain_map()            # grain of each pixel
section.birefringence_map()    # also thickness, retardation, extinction, slow, orientation
section.structure_map()        # pores, grains, matrix, cracks; also outline, boundary, distance
section.twin_map()             # also intergrowth, composition, cleavage, crack, inclusion, alteration
section.quaternion_map()       # direction of the crystal as four numbers w, x, y, z; orientation_map() gives Euler angles
```

They are NumPy arrays. From the command line, `--maps` writes them as files, one for each map:

```bash
raylith render granite --maps mineral grain birefringence --color
```

These files hold numbers, made for a program: opened as a picture, they look almost black. With `--color`, each map also comes in colours, with
its legend, to look at it:

![The map of the minerals of a granite, in colours, with its legend below](docs/images/map_color.png)

In Python, `raylith.color_map(section, "mineral")`; in a simulation file, `output: { color: true }`. To change a colour, `--color quartz=#3d6fb6`.
Raylith gives each map on its own. The plates above were put together for this page, with several maps side by side, a circle and a few words.

#### Measure

With a real slide you measure, but nobody can tell you the right answer. Here Raylith knows it, and puts it beside your measurement.

![Six measurements, each drawn on its image: a point count, the name of the rock, the size of the grains, small and large grains, holes and wear](docs/images/plates/measures_what.webp)

![Six more measurements: contacts, angles where three grains meet, roundness, cracks, crystals lined up and neighbours alike](docs/images/plates/measures_how.webp)

<details>
<summary><b>The 12 measurements, and what each is good for</b></summary>

| Measurement | Good for |
|---|---|
| **What is it made of?** | |
| `point_count` | Shares of the minerals, as counted at the microscope; how many points are enough |
| `rock_name` | Name of the rock from its minerals (QAPF for igneous rocks, Folk for sandstones) |
| `real_sizes` | True size of the grains, which a slide makes look smaller |
| `size_distribution` | How many small and large grains the rock holds (Saltykov) |
| `pores` | Share and shape of the holes, and whether they join in the volume |
| `inside` | Share of each mineral that is worn, twinned, cracked or replaced |
| **How is it put together?** | |
| `contacts` | Which minerals touch, more or less than by chance |
| `junctions` | Angles where three grains meet: near 120 degrees in a rock that had time to settle |
| `roundness` | Round or angular grains |
| `cracks` | Cracks one by one, inside a grain or through several |
| `lattice` | Whether the crystals are lined up |
| `misorientation` | Whether two neighbours are turned alike |

</details>

```python
raylith.measure.point_count(section, 300)     # with its error, and the truth
raylith.measure.size_distribution(section)
raylith.measure.contacts(section)             # which mineral touches which, more or less than by chance
raylith.measure.rock_name(section)            # also pores, roundness, misorientation...
raylith.measure.junctions(section)            # angles where three grains meet, beside those of a rock in balance
raylith.measure.cracks(section)               # cracks one by one, even those that cross; crushed contacts apart
section.stats()                               # shares, sizes, sorting, preferred orientation
section.grains()                              # one line for each grain, ready for pandas
```

#### See the rock in 3D

![The rock around the slide, open to show the thin section inside](docs/images/plates/solid.webp)

```python
raylith.save_solid("granite.html", section)           # a page to open, turn and take apart
raylith.save_solid("grain.glb", section, grain=12)    # one whole grain, for Blender; .vtp for ParaView
section.true_stats()                                  # real sizes, beside those seen in the slide
```

**Saw it:** the page has a saw. Choose a face, then move the blade with the mouse: the crystals appear one after the other.

![The page in three dimensions: a schist sawn from the front, then further, then with the saw leaning](docs/images/plates/saw.webp)

```bash
raylith render mica_schist --solid html            # open the file in a browser, then "Saw the rock"
```

**Cut it in any direction:** geologists often cut one rock three times, since a schist looks different from the front and from the side.

![One schist cut in three directions: the faces of a block, then each slide in both lights](docs/images/plates/directions.webp)

```bash
raylith render mica_schist --three                 # three slides at right angles in one block: top, front, side
raylith render mica_schist --direction 60,30       # one slide that leans by 60 degrees, towards 30
```

```python
top = raylith.Rock("mica_schist").cut(700, 700, pixel_um=4, seed=7)
front, slanted = top.across(["front", (45, 90)])   # the same grains, under the same numbers
```

Every image, map and measurement works on these slides too, and `cut: { direction: front }` asks for them in a simulation file.

**Dive through it:** a film goes down, slide after slide. Each picture is a true thin section, a little deeper than the one before.

![Going down through a schist: under the microscope, its minerals in flat colours, and in a scanner](docs/images/plates/dive.webp)

```bash
raylith render mica_schist --width 250 --height 250 --pixel-um 6 --dive webp --dive-length-um 200       # or mp4, gif
raylith render mica_schist --width 250 --height 250 --pixel-um 6 --dive webp --dive-view mineral        # or scan
```

The first computes one slide for each picture, so start small: about a minute here, on four cores. The second takes seconds.

**Like a scanner:** the whole volume in small cubes, to test a program that works in 3D, to follow the holes, or to teach. Each cube knows its
mineral and its grain; the thin section lies in the middle.

![A sandstone in small cubes: the whole block, its cement alone, its holes alone, then three layers from top to bottom](docs/images/plates/scanner.webp)

```bash
raylith render sandstone --volume tif --volume-step-um 10        # tif for Fiji, vti for ParaView, npz for Python
```

```python
volume = raylith.save_volume("sandstone.npz", section)         # or section.volume(), without a file
(volume["mineral"] == volume["minerals"].index("pore")).mean()  # share of the holes in the volume
```

**In the grey of a real scanner:** a scanner (micro-CT) does not see minerals, only greys: the heavier the mineral, the brighter. Raylith computes
that grey for 33 minerals, from their formula and the public tables of the [NIST](https://doi.org/10.18434/T4D01F), and adds blur, noise and rings.
You get images like those of a scanner, with the answer for each point: to train or to test a program before you trust it on a real rock.

![A sandstone and a schist, each under the microscope, in the scanner, then with its answer](docs/images/plates/scan.webp)

```bash
raylith render sandstone --scan tif --volume tif              # the grey images, and their answers
```

```python
scanned = raylith.scan(section, energy_kev=60, noise=0.1)     # scanned["grey"], scanned["mineral"], scanned["grain"]
raylith.attenuation("garnet", 60)                             # what garnet stops, per centimetre
```

The greys come from physics. The blur, the noise and the rings are estimates, not yet compared with a real scan: set them to match yours.

These volumes hold the minerals before alteration, without the cracks. A `.tif` needs `pip install "raylith[tiff]"`.

One slide shows a grain once. Cut several slides in the same block, and follow each grain from one to the next: they keep their numbers.
Pieces of older rocks, as in a sandstone, open too, with the grains that they are made of.

![Five slides of one schist, deeper and deeper, and a block of sandstone whose fragments show their grains](docs/images/plates/series.webp)

```python
slides = raylith.Rock("mica_schist").cut_series(400, 400, slides=5, gap_um=150, pixel_um=10)   # 150 um lost between two slides
[int((slide.grain_map() == 1).sum()) for slide in slides]     # area of grain 1 in each, in pixels
```

#### Make a dataset

![Four rocks, each with its image and two answers, which mineral and which grain; then one recipe of gabbro drawn six times](docs/images/plates/dataset.webp)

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

A stopped run goes on where it was. The same samples can feed a model without any file:

```python
simulation = raylith.Simulation.open("examples/training.yml")
sample = simulation[0]     # sample.images, sample.maps, sample.settings
```

#### Choose the files

| Content | Files |
|---|---|
| Images | PNG (8 or 16 bits), JPEG, TIFF |
| Turning stage | one image for each angle, or a film: MP4, GIF, WebP, PNG |
| Masks of minerals and grains | PNG, COCO |
| Measured maps (birefringence, angles, thickness) | NumPy `.npy` |
| Tables of grains | CSV, Parquet |
| Statistics, seed and full recipe | JSON |
| Everything in one file | HDF5, Zarr |
| 3D | HTML page, `.glb`, `.vtp`; in small cubes `.tif`, `.vti`, `.npz` |
| Crystal orientations | `.ctf` |

### For specialists

#### Watch what the light does

![Extinction, pleochroism, thickness, composition and relief, six views of each](docs/images/plates/effects.webp)

```python
schist.image("ppl", stage_deg=90)                                   # pleochroism: compare with 0
schist.extinction_map()                                             # angle where each crystal goes dark
raylith.Rock("quartzite").cut(400, 400, thickness_um=60)            # ground too thick
```

In a recipe, `composition: 0.3` on a plagioclase gives An 30, and `inside: { undulose_deg: 6 }` a wavy extinction.

#### Study a single crystal

One mineral, turned exactly as you say (Euler angles of Bunge), to check a method or to teach:

```python
crystal = raylith.Rock.from_yaml("""
name: one_crystal
mosaic: { size_um: 5000 }
phases:
  - { mineral: biotite, fraction: 1.0, lattice: [{ euler_deg: [[0, 90, 0]], spread_deg: 0 }] }
""").cut(200, 200, seed=1)
[crystal.image("ppl", stage_deg=a).mean() for a in range(0, 180, 15)]     # its absorption as it turns
crystal.crystal(100, 100)                                                # indices, 2V, sign, optic axes
```

#### Find the optic axes

![The figure of quartz, calcite, muscovite and olivine, perfect and as a camera takes it](docs/images/plates/fingerprint.webp)

```python
section.interference_figure(column=400, row=400)           # the crystal at this pixel
raylith.Catalog().interference_figure("quartz", euler_deg=(0, 0, 0), plate_nm=530)
raylith.conoscopy.figures(section, pick="optic_axis")      # the most telling grain of each mineral, its sign and 2V
section.interference_figure(400, 400, camera=raylith.Camera())    # as a camera takes it: noise, blur, dust
```

#### Line up the crystals

In a deformed rock the crystals line up. The recipe chooses how, the section measures it, and pole figures show it.

![The same grains twice: their crystals pointing everywhere, then many of them the same way](docs/images/plates/lined_up.webp)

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

Directions already measured can be given one by one, as Euler angles or as quaternions, whichever your program writes:

```yaml
lattice: [{ euler_deg: [[0, 90, 0]], spread_deg: 5 }]
# or the same direction as w, x, y, z
lattice: [{ quaternions: [[0.707, 0.707, 0, 0]], spread_deg: 5 }]
```

Raylith counts y downwards, as images do. MTEX counts it upwards: `raylith.flip_y(quaternions)` goes from one to the other. The `.ctf`
files need nothing.

#### Fill the pores with blue resin

![The same sandstone in clear and in blue resin](docs/images/plates/blue_resin.webp)

```bash
raylith render sandstone --set 'settings.mount.absorption_per_mm=[2, 12, 60]'
```

#### Match your own microscope

Give one of your photographs: Raylith finds the exposure, tint, contrast, blur and noise that bring its image closest, then measures
what still differs.

```python
import numpy as np
from raylith.photo import compare, fit_camera

photo = np.asarray(Image.open("references/granite/ppl.jpg").convert("RGB"))
granite = raylith.Rock("granite").cut(photo.shape[1], photo.shape[0], pixel_um=3, seed=5)
fitted = fit_camera(granite, photo, "ppl")                 # exposure and camera
compare(granite.image("ppl", **fitted), photo)             # tones, colours, edges, grains, spectrum
```

How thick is your slide? Raylith tries many thicknesses and keeps the one whose colours are the closest:

```python
from raylith.photo import fit_thickness

plain, crossed = (np.asarray(Image.open(f"references/muscovite_schist/{name}.jpg").convert("RGB")) for name in ("ppl", "xpl"))
found = fit_thickness(raylith.Rock("muscovite_schist"), crossed, plain, pixel_um=3)
found["thickness_um"], found["error_um"], found["range_um"]     # the best, its error, and all that do almost as well
```

On simulated slides of rocks with small grains, it falls within 1 to 2 um most of the time, 4 um at worst. On the real photographs above, it falls within 6 um of the thickness set
by hand for six rocks out of nine. It needs a hundred grains or more: with a few large ones, as in the dunite, do not trust it.

## The minerals

The catalogue holds 33 minerals. Light goes through 26 of them:

![Twenty-six minerals in their rock, each circled, in plain light and between crossed polars](docs/images/plates/minerals.webp)

The seven others stop it, and are looked at on a polished surface:

![A polished ore with pyrite, chalcopyrite, bornite, galena, tennantite, ilmenite and magnetite, numbered](docs/images/plates/ores.webp)

Refractive indices, optic angles and reflectances come from published sources, named for each mineral in
[the catalogue](catalog/README.md). Colours and textures without a published figure are estimated, and marked as such.
You can add a mineral in a recipe, without touching the code.

## Gallery

Sixteen rocks are included. All these images are computed.

| | |
|---|---|
| ![](docs/images/rocks/gabbro.webp) **Gabbro**: ophitic | ![](docs/images/rocks/basalt.webp) **Basalt**: porphyritic, needles and glass |
| ![](docs/images/rocks/granite.webp) **Granite**: granular | ![](docs/images/rocks/charnockite.webp) **Charnockite**: granular, lobed |
| ![](docs/images/rocks/marble.webp) **Marble**: granoblastic, contacts near 120° | ![](docs/images/rocks/sandstone.webp) **Sandstone**: clastic, cemented |
| ![](docs/images/rocks/dunite.webp) **Dunite**: granular, cracked | ![](docs/images/rocks/quartzite.webp) **Quartzite**: granoblastic |
| ![](docs/images/rocks/sulfide_ore.webp) **Sulfide ore**: polished ore | ![](docs/images/rocks/foliated_gabbro.webp) **Foliated gabbro**: foliated |
| ![](docs/images/rocks/sand.webp) **Sand**: loose grains in resin | ![](docs/images/rocks/muscovite_schist.webp) **Muscovite schist**: lepidoblastic |
| ![](docs/images/rocks/tholeiitic_basalt.webp) **Tholeiitic basalt**: intersertal, crossed laths | ![](docs/images/rocks/lithic_sandstone.webp) **Lithic sandstone**: clastic, pieces of rock |
| ![](docs/images/rocks/quartz_mylonite.webp) **Quartz mylonite**: mylonitic, ribbons | ![](docs/images/rocks/mica_schist.webp) **Mica schist**: folded schist, garnets |

![The same gabbro turned by 0, 45, 70 and 90 degrees: the outlined crystal goes black, then bright again](docs/images/plates/turning.webp)

## Can you trust it?

How Raylith was checked, how exact and how fast it is, what was adjusted by eye, and what it does not do.

### Checked by another program

[orix](https://orix.readthedocs.io) is a program by other authors, made to study the orientation of crystals. It shares no code with
Raylith. We gave it seven of our rocks and let it compute the same angles on its own:

| Compared | How | Points | Usual gap | Largest gap |
|---|---|---|---|---|
| Direction of each crystal | orix opens the `.ctf` file written by Raylith; its directions against `quaternion_map()` | 613,004 | 0.00005° | 0.0011° |
| Optic axis of quartz and calcite | orix turns the c axis of each crystal; against `optic_axis_map()` | 326,133 | 0.00003° | 0.0001° |
| Angle between two neighbours | orix looks for the smallest turn that symmetry allows, for quartz and olivine; against `misorientation_map()` | 35,460 | 0.00003° | 0.0002° |

The usual gap is the median. A real instrument (EBSD) measures these directions to [about half a degree](https://arxiv.org/pdf/2604.25869): the largest gap is hundreds of times smaller.
Do it again with `pip install orix`, then `python examples/orix_check.py`.

This confirms the angles of the crystals, not the rest: orix computes neither colours nor grain sizes. MTEX, the other well-known program,
was not run; our angles agree with the numbers printed in its documentation.

### Raylith in numbers

**33** minerals · **16** rocks ready to use · **27** exact maps · **12** measurements · **476** settings, all open · **845** automatic tests

#### Speed

On 4 processor cores at 2.3 GHz, without a graphics card. Images of 500 x 500 pixels, 1.25 mm wide:

| Rock | To make the section | Then, each view |
|---|---|---|
| Marble | 0.8 s | 0.2 s |
| Sandstone | 1.4 s | 0.1 s |
| Granite | 2.2 s | 0.1 s |
| Basalt | 2.5 s | 0.5 s |
| Mica schist | 3.1 s | 0.2 s |

The section is computed once. Turning the stage or changing the light then takes half a second or less.

**A whole dataset:** the 100 sections of [`examples/training.yml`](examples/training.yml) took 31 minutes, about 19 seconds each. That makes 800
images of 1000 x 1000 pixels, with the masks of the minerals and of the grains: 421 MB.

Time your own computer with `python examples/speed.py`.

#### Accuracy

- **Angles of the crystals:** at most 0.0011° away from those of [another program](#checked-by-another-program).
- **Likeness to photographs:** on ten rocks, the tones are 2 to 10 levels away from the photograph in plain light, and 5 to 25 between
  crossed polars, on a scale of 255. This is a hint, not a proof: one pair of images for each rock and each light, with the camera set to match the photograph.
  All the figures are in [TODO.md](TODO.md), under "Where we stand"; `python examples/compare.py` measures them again.

### What was adjusted

This is about the comparisons of [Real or simulated?](#real-or-simulated). The recipe of each rock was tuned on the photograph, and the brightness and tint of the camera were fitted to it. For gabbro, basalt
and granite, the sample shown was picked among a few; the seeds are in [`examples/side_by_side.py`](examples/side_by_side.py).
Petrographers have not yet sorted real from simulated in a blind test: until then, nobody can say that these images pass for real.
The measured gaps are at the end of [`TODO.md`](TODO.md).

The photographs are the work of their authors, under CC BY 4.0, cropped for this page:
[RAMS](https://zenodo.org/records/21704195), J. Zhu and J. Yang; [IODP Expedition 345](https://zenodo.org/records/15556047), K. M. Gillis, J. E. Snow, A. Klaus et al.;
[IODP Expedition 367](https://zenodo.org/records/14179502), H. C. Larsen, Z. Sun, J. M. Stock, Z. Jian et al.
Details in [`references/`](references/README.md).

```bash
python examples/side_by_side.py   # makes the comparisons again
python examples/compare.py        # measures the gaps
python examples/blind_test.py     # shuffles real and simulated views, to submit to petrographers
```

### Limits

- No blind test with petrographers yet, and no proof yet that a model trained here works on real sections.
- Light goes straight through the slice: it does not bend at slanted contacts.
- How birefringence changes with colour is known for quartz and calcite only.
- Recipes of the ten compared rocks were tuned on one photograph each, not on the variety of a rock type.

The full list, with what remains to be done for each rock, is in [`TODO.md`](TODO.md).

## Change anything

Numbers that shape the images are not hidden in the code. They are in two files, each with its meaning and origin:

- [`catalog/mineral_catalog.yml`](catalog/mineral_catalog.yml): each mineral, its indices, colours, faces,
  cleavages, twins and flaws.
- [`catalog/settings.yml`](catalog/settings.yml): the engine, 476 settings such as the lamp, the resin, the halos,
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

- **A guide that it reads** (a skill): `raylith skill --to FOLDER`, with the skills folder of your agent. Without an
  agent, paste what `raylith skill` prints in any free chat, ask for the rock that you want, and run the file that it writes.
- **Tools that it calls** (an MCP server), for applications that show images in the conversation: `pip install "raylith[mcp]"`,
  then declare it:

```json
{ "mcpServers": { "raylith": { "command": "raylith", "args": ["mcp", "--folder", "/path/to/my/images"] } } }
```

It runs on your computer and writes in that folder only. Models that run locally can use it too, if their application knows MCP.

## Roadmap

1. Optics of a crystal, whole rocks, thin sections: done, realism still improving
2. Datasets, exact maps, measurements, 3D, conoscopy: done
3. Blind test with petrographers, and training proof on real sections
4. Packages ready to install: the first ones, 0.0.1, are on PyPI
5. Tool to score a model against the truth

## Contribute, cite, licence

```bash
cargo test --release -p raylith-core
python -m pytest tests
python examples/plates.py                # makes the plates of this page again
```

Rules of the project, and the way from a change to a release: [`CONTRIBUTING.md`](CONTRIBUTING.md).

Code under [Apache-2.0](LICENSE). The photographs in `references/`, and their crops in `docs/images/compare/` and in the first plate
("Why"), keep their own licence, CC BY 4.0: cite their authors. The outline icons of the studio follow those of
[Lucide](https://lucide.dev), under the ISC licence: [notice](python/raylith/studio/page/LICENSE-icons.txt). An ArkheOx project.
