![Raylith: thin sections of rock, computed from the physics of light](docs/images/plates/hero.webp)

# Raylith

**The rock microscope, in your computer.**

A thin section is a slice of rock so thin, 30 thousandths of a millimetre, that light passes through it. Geologists read it with a
polarizing microscope. Raylith computes it: it grows a rock crystal by crystal, cuts the slice, and sends the light through.
You get the image that the eyepiece would show, and the exact answer for each pixel: which mineral, which grain, turned which way.

It is free and open source. It runs on an ordinary computer, with no graphics card, no account, and no Internet once installed.

> **Work in progress.** The minerals and the rocks are still being compared with real thin sections, one by one, and some are known to be
> wrong. No petrographer has validated anything yet: do not take an image of Raylith for a reference.
> What is checked, what is wrong and what comes next is written, with the sources, in the [register of the minerals](docs/registre-mineraux.md) (in French) and in [`TODO.md`](TODO.md).
>
> The API can change. Raylith is not on PyPI yet: it is built from source.

[Install](#install) · [Use it with the mouse](#use-it-with-the-mouse) · [Use it from the terminal](#use-it-from-the-terminal) · [What it is for](#what-it-is-for) · [Can you trust it?](#can-you-trust-it) · [Learn more](#learn-more)

## Install

You need three free tools: [Python](https://www.python.org/downloads/) 3.10 or later, [Rust](https://rustup.rs) 1.85 or later, and
[Git](https://git-scm.com/downloads). Then copy these lines into a terminal:

```bash
git clone https://github.com/Arkheox/raylith.git
cd raylith
pip install .
```

It takes a minute or two. A simpler installation, with nothing to compile, is planned. It does not exist yet.

## Use it with the mouse

```bash
raylith studio
```

A page opens in your browser, in English or in French. It runs on your own computer: nothing is sent anywhere. Choose a rock, move the
settings, turn the stage, save the image. No code to write.

This is a first version: the screen may still change.

## Use it from the terminal

A rock is a short text. Create a file `my_rock.yml`:

```yaml
name: my_rock
mosaic: { size_um: 500 }
phases:
- { mineral: biotite, fraction: 0.12, habit: crystal, size_um: 450 }
- { mineral: plagioclase, fraction: 0.35, habit: crystal, size_um: 700 }
- { mineral: quartz, fraction: rest }
```

`fraction: 0.12` is 12 % of the rock, `rest` is what remains, and sizes are in micrometres (1000 for a millimetre). Then:

```bash
raylith render my_rock.yml --out images                            # the two images: plain light, crossed polars
raylith render my_rock.yml --out images --maps mineral --color     # also which mineral is where, in colours
raylith list rocks                                                 # the rocks that come with Raylith
raylith render granite --out granite                               # one of them
```

![A recipe of seven lines, and the thin section after each changed line](docs/images/plates/recipe.webp)

The same in Python:

```python
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(1000, 1000, pixel_um=2.5, seed=1)

Image.fromarray(section.image("ppl")).save("ppl.png")
Image.fromarray(section.image("xpl", stage_deg=30)).save("xpl.png")
minerals = section.mineral_map()      # the mineral of each pixel
```

The same seed always gives the same image. Another seed gives another sample of the same rock.

## What it is for

| | |
|---|---|
| **Teach and learn** | Turn the stage, cross the polars, guess the mineral, check the answer, without a microscope |
| **Check a method** | Count points or outline grains on an image whose true answer is known |
| **Prepare data for a model** | Many different sections from one file, with the masks of the minerals and of the grains |
| **Try an idea** | Change the size of the grains or the share of mica, and look, before sawing a sample |
| **Study deformed rocks** | Choose how the crystals line up, and get the `.ctf` file for MTEX or orix |

Each one is shown with its commands in [the manual](docs/manual.md#five-ways-to-use-it). Not proven yet: that a model trained on these images works
on real slides.

Raylith replaces neither a real slide nor the petrographer who reads it: a computed rock shows what its recipe says, not what lies in your field.

## Can you trust it?

**Look for yourself.** On the left, a photograph of a real gabbro. On the right, a gabbro computed by Raylith, whose recipe was tuned on that
photograph. Not the same grains: the same sort of rock. [Nine more rocks](docs/manual.md#real-or-simulated).

![Gabbro: a real photograph on the left, the image computed by Raylith on the right](docs/images/compare/gabbro.webp)

Photograph: [IODP Expedition 345](https://zenodo.org/records/15556047), K. M. Gillis, J. E. Snow, A. Klaus et al., CC BY 4.0, cropped.

**What is known today:**

- the values of the minerals come from published sources, and are being checked again one mineral at a time: [the register](docs/registre-mineraux.md) says
  which are right and which are still to correct;
- the directions of the crystals agree with those of [another program](docs/manual.md#checked-by-another-program), orix;
- colours and textures without a published figure are estimated, and marked as such.

**What is missing:**

- no petrographer has reviewed the images, and there has been no blind test;
- only ten rocks were set beside a real photograph, one each;
- light goes straight through the slice: it does not bend at slanted contacts;
- how birefringence changes with colour is known for quartz and calcite only.

You are a petrographer and you see a mistake? Tell us, in an issue. It is the help that we need most.

## Learn more

| | |
|---|---|
| [The manual](docs/manual.md) | Everything that Raylith does, with pictures: views, exact maps, measurements, 3D, datasets, files, Python |
| [The illustrated guide](docs/guide.md) | Each setting of a recipe, shown in pictures |
| [The interface](docs/interface.md) | Every function and every option |
| [The architecture](docs/architecture.md) | How it is made, what is measured and what is estimated |
| [The register of the minerals](docs/registre-mineraux.md) | What is checked, mineral by mineral, with the sources (in French) |
| [`TODO.md`](TODO.md) | What is missing, by priority |

## How it started

> One morning, from 6 a.m. to noon, I outlined grains by hand on photographs of thin sections, to train PetroNet, a model that
> recognizes minerals. **Six hours later I had 24 annotations.** A model needs thousands.
>
> Two other problems had been on my mind for a long time. Which piece of rock should go to the laboratory, when each thin section
> costs time and money? And how do you teach microscopy in a university that has few microscopes, or none?
>
> The three have one answer: compute the thin section from the rock. **That is Raylith.**

## Contribute, licence

The rules of the project, and the way from a change to a release: [`CONTRIBUTING.md`](CONTRIBUTING.md).

Code under [Apache-2.0](LICENSE). The photographs in `references/`, and their crops in `docs/images/compare/` and in the first plate of the manual,
keep their own licence, CC BY 4.0: cite their authors, named in [`references/`](references/README.md). The outline icons of the studio follow those of
[Lucide](https://lucide.dev), under the ISC licence: [notice](python/raylith/studio/page/LICENSE-icons.txt).

An [ArkheOx](https://arkheox.com) project.
