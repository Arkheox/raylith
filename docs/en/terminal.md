# The terminal

Every command of Raylith, to type in a terminal. Anything they do can also be done [in Python](python/index), and most of it [with the mouse](guides/studio).

## `raylith render`

Makes a few images of one rock: one that Raylith knows, or your own file.

```{terminal}
:made: Files made
raylith render granite --mode ppl xpl --stage-deg 0 45 --width 300 --height 200 --pixel-um 10 --out images
```

```{images}
images/granite_ppl_0.png = plain light
images/granite_xpl_0.png = crossed polars
images/granite_xpl_45.png = crossed polars, stage at 45°
```

```{command} render
# The slide
--out OUT: Folder of the images.
--width WIDTH: Width, in pixels.
--height HEIGHT: Height, in pixels.
--pixel-um PIXEL_UM: Size of a pixel, in micrometres.
--thickness-um THICKNESS_UM: Thickness of the slide, 30 as a rule.
--supersample SUPERSAMPLE: Rays along each side of a pixel: more gives softer edges, and takes longer.
--direction WAY: Cuts another face of the rock: `front`, `side`, or two angles as `60,90`: how far the slide leans, and where to.
--three: Cuts three slides at right angles in one block: `top`, `front` and `side`.
--seed SEED: The same number gives the same rock.
--vary VARY: Another sample of the same rock: 0.2 drifts by 20 %.
--set NAME=VALUE: Changes the recipe, as in `settings.light.lamp=halogen`. It can be repeated.
# The microscope
--mode MODE: `ppl`, `xpl` or `rl`, one or more.
--stage-deg ANGLE: Angles of the stage, one or more.
--plate-nm NM: Accessory plate: 530 for the red one; two values for a wedge, from left to right.
--analyzer-offset-deg ANGLE: Polarizers not quite crossed, by this angle.
--exposure EXPOSURE: Brightness.
--defocus-um DEFOCUS_UM: Distance from the focus. It shows the Becke lines.
--aperture NA: Number engraved on the objective, such as 0.10 (4x), 0.25 (10x) or 0.65 (40x).
--condenser NA: Aperture of the light under the slide; by default, that of the objective.
--ideal: Without the defects of a camera.
--blur-um BLUR_UM: Blur of the lens: 0.7 as a rule.
--noise NOISE: Grain of the camera, as a share of white: 0.006 as a rule.
--vignetting VIGNETTING: Light lost in the corners, as a share: 0.12 as a rule.
--bits {8,16}: Levels of the images.
# Films and figures
--turn FORMAT: The stage that turns, as a moving picture: `gif` (default), `webp`, `png`, or `mp4`, which needs `pip install "raylith[mp4]"`.
--turn-step-deg TURN_STEP_DEG: Angle between two images of it.
--dive FORMAT: A film that goes through the rock, slide after slide: `webp` (default), `gif`, `png` or `mp4`.
--dive-view VIEW: What it shows: `ppl`, `xpl`, `rl`, or, much faster, `mineral` or `scan`.
--dive-direction WAY: Down from slide to slide (`top`), or through another face (`front`, `side`).
--dive-length-um DIVE_LENGTH_UM: How far it goes, around the middle: 400 as a rule.
--dive-step-um DIVE_STEP_UM: From one picture to the next: 10 as a rule.
--conoscopy COLUMN ROW: Interference figure of the crystal at a pixel. It can be repeated.
--figures PICK: Interference figure of a grain of each mineral: `random` (as a rule), `largest` or `optic_axis`.
--figure-camera: Interference figures with the noise, blur and dust of a camera.
# Maps and measures
--maps MAP: Exact maps to write, as numbers. They are all in [the maps](python/maps).
--color NAME=COLOR: These maps in colours too, each with its legend; `quartz=#3d6fb6` changes a colour.
--stats: Measures the minerals and every grain.
--measure NAME=OPTIONS: Writes a measure. Names and options are those of [the measures in Python](python/measure), as in `'point_count={points: 500}'`.
--ebsd: Orientation of the crystals as a `.ctf` file, for MTEX.
# In three dimensions
--solid FORMAT: The rock around the slide: `html` (a page to look at), `glb` (Blender), `vtp` (ParaView).
--volume FORMAT: The same in small cubes: `npz` (Python), `tif` (Fiji), `vti` (ParaView).
--scan FORMAT: The same block in grey, as an X-ray scanner gives it: `tif` (Fiji), `npz` (Python, with the truth).
--energy-kev ENERGY_KEV: Energy of its X-rays, from 10 to 200: 50 as a rule.
--volume-depth-um VOLUME_DEPTH_UM: Height of the block; by default half the shortest side of the image.
--volume-step-um VOLUME_STEP_UM: Side of a cube; by default 1/200 of the longest side of the image.
# What it tells
--quiet: Only the files made and the errors.
--verbose: Each step, also those inside a film or a simulation.
--log FILE: Writes each step in this file too, with its date.
```

## `raylith run`

Makes a whole series from [a simulation file](yaml/simulation). Run again after a stop, it goes on where it was.

```{command} run
--out OUT: Folder of the results.
--count COUNT: Number of sections, instead of the one in the file.
--quiet: Only the files made and the errors.
--verbose: Each step.
--log FILE: Writes each step in this file too, with its date.
```

## `raylith check`

Reads your files without computing anything, and says what is wrong, on which line. Here, a file with two mistakes:

```{file} bad.yml
name: bad
phases:
- { mineral: quartz, fraction: 0.7, size: 300 }
- { mineral: biotite, fraction: rest }
```

```{terminal}
:prints:
raylith check bad.yml
```

Raylith found two problems: the part `mosaic` is missing, and the key `size` does not exist, on line 3. It suggests the possible names: here, it was `size_um`.

```{command} check
--json: The answer as JSON, for programs: each mistake with its line, its place and its reason.
```

## `raylith list`

Names that Raylith knows: `rocks`, `minerals`, or `fabrics`, the published orientations of crystals.

```{terminal}
:prints:
raylith list rocks
```

## `raylith show`

Prints a recipe, a mineral, a fabric, or `settings`, all the settings of the engine. It is a good start for a rock of your own: `raylith show granite > my_rock.yml`.

```{terminal}
:prints:
raylith show quartzite
```

## `raylith studio`

Opens [the studio](guides/studio) in the browser. Nothing leaves your computer.

```{command} studio
--folder FOLDER: The only place where the studio writes.
--port PORT: Port on this computer; a free one by default.
--no-browser: Prints the address without opening the browser.
```

## `raylith ebsd`

Turns orientations measured on a real rock into the `lattice` of a recipe. It takes the `.ctf` file, then the mineral: `raylith ebsd quartzite.ctf Quartz`.

```{command} ebsd
--most MOST: Number of orientations kept.
--spread-deg SPREAD_DEG: Scatter around each of them, in degrees.
```

## `raylith schema`

Prints the description of a kind of file, `rock` or `simulation`, as JSON Schema. Editors such as VS Code use it to complete the keys and underline mistakes.

## `raylith skill`

Prints the guide that teaches an AI agent to use Raylith, or installs it in the folder of its skills.

```{command} skill
--to FOLDER: Folder of the skills of the agent.
```

## `raylith mcp`

Lets an AI application use Raylith directly, by the Model Context Protocol. The application starts this command itself.

```{command} mcp
--folder FOLDER: The only place where files are read and written.
--most-pixels MOST_PIXELS: Largest section, before supersampling.
--seconds SECONDS: Longest time spent on a simulation by one call.
--preview-px PREVIEW_PX: Longest side of the images shown to the agent.
```
