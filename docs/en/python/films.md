# Films and files for other programs

Write a film of the stage that turns, go through the rock, or exchange orientations with EBSD programs.

## `save_turn`

Turns the stage and writes what the eyepiece shows: `.webp`, light; `.gif`, which opens everywhere; `.png`, exact and heavy; `.mp4`, a film, which needs `pip install "raylith[mp4]"`.

```{call} save_turn
path (str | Path): Name of the file to write. Its ending chooses the format.
section (ThinSection): The section to measure or to show.
mode (str): `"ppl"`, plain light; `"xpl"`, crossed polars; `"rl"`, reflected light.
step_deg (float, °): Angle between two images.
turn_deg (float, °): Angle of the whole turn.
frame_ms (int, ms): How long each image stays.
turn_image (bool): Turns the rock in a round field, as in the microscope. With `False`, it stays still and only its colours change.
camera (Camera | None): What the instrument adds to the image: blur, noise, tint. `None` gives the ideal image.
quality (int): Quality of the compression, 1 to 100.
view (any): Other arguments of `ThinSection.image`.
```

```{run}
import raylith

section = raylith.Rock("gabbro").cut(400, 400, pixel_um=6, seed=1)
raylith.save_turn("gabbro.webp", section, step_deg=15)
```

## `save_dive`

Goes through the rock, slide after slide, and writes the film. Grains come in, grow, shrink and go. Each image is a true section of the same rock.

```{call} save_dive
path (str | Path): Name of the file to write. Its ending chooses the format.
section (ThinSection): The section to measure or to show.
mode (str): `"ppl"`, `"xpl"`, `"rl"`; or `"mineral"` and `"scan"`, several times faster.
direction (str): `"top"` goes down; `"front"` and `"side"` cut the other faces.
length_um (float | None, µm): Length of the way. `None` takes 400, or less if there is less rock.
step_um (float, µm): Distance between two slides.
depth_um (float | None, µm): Height of the block of rock around the slide. `None` takes a usual one, from the size of the image.
frame_ms (int, ms): How long each image stays.
back (bool): Returns to the start, to play without a jump.
stage_deg (float, °): Angle of the stage.
camera (Camera | None): What the instrument adds to the image: blur, noise, tint. `None` gives the ideal image.
colors (dict | None): Colours to change, by mineral: `{"quartz": "#3d6fb6"}`.
quality (int): Quality of the compression, 1 to 100.
view (any): Other arguments of `ThinSection.image`.
```

## `save_ebsd`

Writes the orientation of the crystals as a `.ctf` file, the format of the EBSD programs.

```{call} save_ebsd
path (str | Path): Name of the `.ctf` file to write.
section (ThinSection): The section to measure or to show.
every (int): One point every so many pixels.
catalog (Catalog | None): Another catalogue of minerals. `None` takes that of Raylith.
```

## `read_ebsd`

Orientations measured on a real rock, ready for the key `lattice` of a recipe. The lineation must be along x, and the foliation across y.

```{call} read_ebsd
path (str | Path): Where the file is.
phase (str | int): Name of the mineral in the file, or its number.
most (int): Points to keep, at most.
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(200, 200, pixel_um=20, seed=1)
raylith.save_ebsd("quartzite.ctf", section)
measured = raylith.read_ebsd("quartzite.ctf", "Quartz", most=200)
print(len(measured), "orientations")
```

## `euler_to_quaternion`

Three Euler angles, in degrees, to a quaternion `w, x, y, z`. It takes one crystal or a whole map.

```{call} euler_to_quaternion
euler_deg (array, °): Angles; the last dimension holds 3 numbers.
```

## `quaternion_to_euler`

The way back.

```{call} quaternion_to_euler
quaternion (array): Quaternions; the last dimension holds 4 numbers.
```

## `flip_y`

The same crystals for a program where y goes up, such as MTEX. In Raylith, y goes down, as in images. It works both ways.

```{call} flip_y
quaternion (array): Quaternions `w, x, y, z`.
```
