# First steps

Install Raylith, write a rock, make its images. Three steps, and nothing to program.

## Install

Raylith needs Python, version 3.10 or later. On Windows, Python comes from [python.org](https://www.python.org/downloads/): during its installation, tick the box that adds Python to the PATH.

Open a terminal. On Windows, press the Windows key, type `cmd`, then press Enter. Copy this line, paste it there, and press Enter.

```sh
pip install raylith
```

## With the mouse

This line opens [the studio](guides/studio) in your browser. You choose a rock, you set it, you look at it. Nothing to write.

```sh
raylith studio
```

## With a file

A rock is written in a short text file. This one holds 12% of biotite, 35% of plagioclase, and quartz for the rest. Save it under the name `my_rock.yml`.

```{file} my_rock.yml
name: my_rock
mosaic: { size_um: 500 }
phases:
- { mineral: biotite, fraction: 0.12, habit: crystal, size_um: 450 }
- { mineral: plagioclase, fraction: 0.35, habit: crystal, size_um: 700 }
- { mineral: quartz, fraction: rest }
```

In the terminal, go to the folder of the file, then type this line.

```{terminal}
:made: Files made
raylith render my_rock.yml --out images
```

Here are the two images: plain light, then crossed polars.

```{images}
images/my_rock_ppl_0.png = plain light
images/my_rock_xpl_0.png = crossed polars
```

Change a number in the file, type the line again, and look. Every key is explained in [the rock file](yaml/index).

## In Python

The same rock, for those who program.

```{run}
:images: plain.png = plain light; crossed.png = crossed polars
import raylith
from PIL import Image

rock = raylith.Rock.open("my_rock.yml")
section = rock.cut(640, 480, pixel_um=5, seed=1)

Image.fromarray(section.image("ppl")).save("plain.png")
Image.fromarray(section.image("xpl", stage_deg=20)).save("crossed.png")
print(section.minerals)
```

Raylith prints the minerals of the section.

## If you make a mistake

Raylith refuses a file that it does not understand, before computing, and says where to look. Here the mineral is misspelt.

```{refused} my_rock.yml
biotite -> biotit
```
