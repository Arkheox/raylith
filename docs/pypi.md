![Raylith: thin sections of rock, computed from the physics of light](https://raw.githubusercontent.com/Arkheox/raylith/v0.0.2/docs/images/plates/hero.webp)

# Raylith

**A virtual petrographic microscope.** Raylith grows a rock crystal by crystal, cuts a slice 30 um thick, and sends
polarized light through it. You get the image that the eyepiece would show, and the exact answer for each pixel:
which mineral, which grain, turned which way.

It runs on an ordinary processor, with no graphics card, no account and no network.

**Site and examples: [raylith.arkheox.com](https://raylith.arkheox.com)**

> **First version, work in progress.** The minerals and the rocks are still being compared with real thin sections, one by one.
> No petrographer has validated anything yet: do not take an image of Raylith for a reference. The API can change.

## Install

You need Python 3.10 or later, on Windows, macOS or Linux.

```bash
pip install raylith
```

## Try it

In the browser, with nothing to write (the studio speaks English and French, and stays on your computer):

```bash
raylith studio
```

In the terminal, one of the rocks that come with Raylith, in plain light and between crossed polars:

```bash
raylith render granite --out images
```

In Python:

```python
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(1000, 1000, pixel_um=2.5, seed=1)

Image.fromarray(section.image("xpl")).save("granite.png")   # between crossed polars
minerals = section.mineral_map()                            # the mineral of each pixel
```

## Read more

- [Presentation, examples and limits](https://github.com/Arkheox/raylith/blob/v0.0.2/README.md)
- [Every setting, with pictures](https://github.com/Arkheox/raylith/blob/v0.0.2/docs/guide.md)
- [What is checked and what is not](https://github.com/Arkheox/raylith/blob/v0.0.2/TODO.md)

Code under Apache-2.0. The outline icons of the studio follow those of [Lucide](https://lucide.dev), under the ISC licence. An ArkheOx project.
