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

### See the progress

```python
with raylith.show_progress():                        # each step and a bar, as the command line
    section = raylith.Rock("granite").cut(1000, 1000)

with raylith.show_progress(lambda event: print(event["text"], event["done"], event["total"])):   # or told to a function
    section.image("xpl")
```

Without `with`, it lasts until `.stop()`. Messages go through [loguru](https://github.com/Delgan/loguru): `verbose=True`, `quiet=True` and `log="work.log"` are
those of the command line, and the outputs that your own program gave to loguru stay as they are. The function receives a dict about ten times
a second: `step`, `text`, `state` (`"running"`, `"done"` or `"message"`), `done`, `total`, `count`, `seconds`, `seconds_left` (`None` when nobody can
tell) and `inside`. It is called from another thread. Only the calculations of the thread that asked are followed; images are the same, and
the time too.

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
| `rock.cut(width, height, pixel_um=2.0, seed=0, thickness_um=30.0, supersample=2, direction=None)` | a thin section; `direction`: `"front"`, `"side"` or `(tilt, toward)` in degrees for another face of the rock |
| `rock.cut_three(width, height, depth_um=None, ...)` | `[top, front, side]`: three slides of one block, at right angles |
| `rock.cut_series(width, height, slides=5, gap_um=100, pixel_um=2.0, seed=0, thickness_um=30.0, supersample=2)` | a list of parallel slides of one block, `gap_um` of rock lost between two; a crystal keeps its number |
| `raylith.rocks()`, `raylith.minerals()`, `raylith.settings()` | what is available |

Every way to read a rock takes `catalog=Catalog(...)`, to use other minerals.

### ThinSection

| Call | Gives |
|---|---|
| `image(mode, stage_deg=0, plate_nm=None, analyzer_offset_deg=0, exposure=None, defocus_um=5.5, camera=Camera(), bits=8)` | a view; `mode` is `"ppl"`, `"xpl"` or `"rl"`; `camera=None` is the ideal image; `plate_nm=[0, 1600]` is a quartz wedge that grows from left to right |
| `mineral_map()`, `grain_map()`, `particle_map()` | what lies at each pixel |
| `structure_map()` | 0 pores, 1 grains, 2 matrix or cement, 3 cracks |
| `outline_map()`, `boundary_map()`, `distance_map()` | grain boundaries one or two pixels wide, distance to the nearest one |
| `purity_map()` | share of each pixel that belongs to its grain: low where the truth itself is uncertain |
| `twin_map()` | 0 the crystal, 1 and 2 its two families of twins, 3 both. In staurolite: 1 the second crystal of a cross at 60°, 2 at 90°, 3 the third crystal of a group of three |
| `intergrowth_map()` | minerals inside the grains: 1 lamellae, 2 myrmekite, 3 replaced, 4 flakes of white mica, 5 small crystals held inside |
| `composition_map()` | An, Fo, En... with zoning, as a molar fraction; NaN when fixed |
| `cleavage_map()`, `crack_map()`, `crushed_map()` (the part of the cracks that is crushed contacts), `inclusion_map()`, `alteration_map()` | optical density that each adds; choose your own limit for a mask, 0.05 keeps what shows |
| `birefringence_map()`, `retardation_map()`, `extinction_map()`, `slow_map()`, `orientation_map()`, `thickness_map()` | physics at each pixel |
| `quaternion_map()` | the orientation of the crystal as four numbers w, x, y, z (w at least 0), twins included; for MTEX, pass them through `raylith.flip_y` |
| `optic_axis_map()` | direction of the lower end of the optic axis (acute bisectrix if biaxial), 0 to 360, and its dip |
| `misorientation_map()` | on the contacts of a mineral with itself, angle between the two crystals |
| `fracture_map(networks=False)` | number of the crack of each pixel, crushed contacts left out; those that cross are told apart, or counted as one with `networks` |
| `minerals`, `pixel_um`, `thickness_um`, `seed`, `rock` | how to read the maps, where the section comes from |
| `grains(particles=False)` | one row per grain, see below |
| `stats(particles=False)` | summary of the section, see below |
| `pole_figure(mineral, axis="c", size_px=201, by="grain", halfwidth_deg=None, lower=True)` | density of an axis in every direction, in multiples of a random fabric |
| `pore_map()`, `pores()` | number of the pore of each pixel, one row per pore |
| `true_grains(particles=False)`, `true_stats(particles=False)` | real sizes and shares in three dimensions, see below |
| `across(directions="front", through_um=None, depth_um=None, width=None, height=None)` | the same rock cut in another direction, or in each of a list; the grains keep their numbers. `"front"` is `(90, 90)`, `"side"` is `(90, 0)`: how far the slide leans, and where to, from x towards y. `through_um`: a point it passes through, the middle by default, or a list of points, one for each slide |
| `volume(depth_um=None, step_um=None, particles=False, most_cubes=500_000_000)` | the rock around the slide in small cubes, as a scanner gives it: `mineral` and `grain`, (layers, rows, columns), from the top |
| `solid(grain=None, depth_um=None, points=128, particles=False, cubes=0)` | surfaces of the rock around the slide, or of one whole grain; with `cubes`, its inside too, in small cubes; with `particles`, a fragment of rock is one grain |
| `interference_figure(column, row, stage_deg=0, plate_nm=None, aperture=0.85, size_px=400, exposure=None, camera=None, bits=8)` | conoscopy of the crystal at a pixel; ideal, or as a `Camera` takes it: noise, tint, blur and dust (settings `figure`) |
| `crystal(column, row)` | the transparent crystal at a pixel: composition, thickness, indices, optic class, sign, 2V, optic axes |
| `raylith.conoscopy.figures(section, per_mineral=1, minerals=(), pick="random", least_um=50, least_purity=0.9, stage_deg=0, ..., seed=0)` | figures of grains chosen by the engine, each with its truth |
| `raylith.color_map(section, name, colors=None, low=None, high=None, legend=True)` | a map in colours with its legend below, to look at it; `legend=False` gives the map alone, aligned with the images; `colors={"quartz": "#3d6fb6"}` changes some, `low` and `high` fix the ends of the scale of a map that measures |
| `check()` | holes and overlaps between grains, none in a sound section |

`bits=16` gives 65536 levels instead of 256, for measurements and for training.

Grains are numbered from 1; 0 is a pore or a bubble. `particles=True` counts each fragment of rock as one grain.

**`grains()`**: `grain` (number in the map), `mineral`, `matrix`, `area_px`, `area_um2`, `diameter_um` (disc of the
same area), `perimeter_um`, `x_um`, `y_um`, `aspect`, `direction_deg` (0 to 180), `circularity` (4 pi area /
perimeter^2), `solidity` (area / convex hull), `neighbors`, `cut` (touches the edge of the image), `phi1_deg`, `phi_deg`,
`phi2_deg` (mean orientation of the crystal, as in `orientation_map()`), `left_px`, `top_px`, `right_px`, `bottom_px`.
Perimeters are counted along four directions (Crofton), so that the steps of the pixels do not lengthen them.

**`stats()`**:

| Name | Holds |
|---|---|
| `minerals`, by name, and `all` | `share` of the area, number of `grains`, how many are `whole`, `diameter_um`, `fabric`, `layering`, `lattice` |
| `diameter_um` | `mean`, `std`, `d10`, `d50`, `d90`; the same by area, `area_d10`...; `sorting` of Folk and Ward in phi |
| `fabric` | main direction, `strength` from 0 (none) to 1 (all parallel), number of long grains |
| `layering` | how the edges line up (ASTM E1268), for bands and foliation: `direction_deg`, `anisotropy` (1 without layers), `orientation` (0 to 1), `spacing_um` |
| `lattice` | how the crystals are turned: `j_index` (1 when random; far above or below with fewer than some 50 grains), `m_index` (Skemer: 0 when random, 1 for one crystal), `misorientation` between neighbours and between all pairs, `axes` a, b, c with `eigenvalues`, `point`, `girdle`, `random` and where they gather |
| `fractures` | `length_mm_per_mm2`, `width_um`, `direction_deg`, `strength`, `rose` by steps of 10 degrees |
| `pores`, `matrix`, `cracks` | shares in `structure_map()` |
| `neighbors` | mean number of neighbours |
| `contacts_mm_per_mm2` | length of the contacts per area |
| `contacts_um` | length of the contacts between each pair of minerals |

Shares of the minerals, pores included, add up to 1. Sizes, sorting, directions and neighbours leave out the
matrix and the grains cut by the edge. A mosaic is a matrix when the recipe says `mosaic: { matrix: true }`.
The limits are settings: `measure.crack_level`, `measure.least_aspect`.

**`true_grains()`**: what no microscope can tell. `grain`, `mineral`, `matrix`, `volume_um3`, `diameter_um` (ball of the
same volume), `length_um`, `breadth_um`, `thickness_um`, `seen_diameter_um` (its cut), `in_slide` (share of its volume
that the slide holds), `per_mm3` (grains of the rock that this one stands for). A grain of a
fragment stops where the fragment was broken. NaN for the matrix and the veins.

**`true_stats()`**: `minerals`, by name, with two entries, and `all_diameter_um`.

| Name | Holds |
|---|---|
| `share` | `seen` on the image, in the volume of the `slide`, asked by the `recipe` before alteration, what fragments of rock hold included; `seen` is by the thickest grain under each pixel, so grains thinner than the slide count for a little less there |
| `diameter_um` | means: `seen` in the cuts, of the same grains in reality (`met`), of all the grains of the `rock` |

`raylith.save_solid(path, section, grain=None, depth_um=None, points=128, particles=False, saw_points=200, camera=None, colors=None,
picture_px=1400,
picture_quality=90)` writes the rock in three
dimensions: `.html`, a page that opens without a network, with a saw to look inside (`saw_points`: how fine, 0 without;
`rock.html#front,0.6,20` opens it sawn: face, place from 0 to 1, tilt in degrees); `.glb` for Blender; `.vtp` for ParaView.

`raylith.save_volume(path, section, kind="mineral", depth_um=None, step_um=None, particles=False, most_cubes=500_000_000)` writes
the rock in small cubes: `.npz` for Python; `.vti` for ParaView; `.tif` for Fiji, one page for each layer, which holds the minerals or
the grains (`kind`). It needs `pip install "raylith[tiff]"`.

`raylith.save_scan(path, section, black=None, white=None, **options)` writes it in grey, as an X-ray scanner (micro-CT) sees it: `.tif` in
16 bits for Fiji, `.npz` with the attenuations and the truth. `raylith.scan(section, depth_um=None, step_um=None, energy_kev=50, blur=0.7,
noise=0.05, rings=0.01, cupping=0.03, seed=0, attenuation_per_cm=None, catalog=None, most_cubes=200_000_000)` gives the same without a file:
`grey`, per centimetre, beside all that `volume()` holds. `blur` is in cubes; `noise`, `rings` and `cupping` are shares of the
mean of the rock; they are estimates, and 0 takes one away.
`raylith.attenuation(mineral, energy_kev=50, composition=None)` and `raylith.density(mineral, composition=None)` give the numbers
behind, from the `chemistry` of the catalogue and the tables of the [NIST](https://doi.org/10.18434/T4D01F).

`raylith.save_dive(path, section, mode="xpl", direction="top", length_um=None, step_um=10, depth_um=None, frame_ms=70, back=True,
stage_deg=0, camera=Camera(), colors=None, quality=85, **view)` films a way through the rock, slide after slide, as `.mp4`, `.gif`,
`.webp` or `.png`. `mode`: `ppl`, `xpl`, `rl`, or, much faster, `mineral` and `scan`. `direction`: `top`, `front` or `side`.

`raylith.save_turn(path, section, mode="xpl", step_deg=5, turn_deg=360, frame_ms=80, turn_image=True, camera=Camera(), quality=85,
**view)` films the turning stage as `.mp4`, `.gif`, `.webp` or `.png`.
MP4 needs a package: `pip install "raylith[mp4]"`, or `ffmpeg` on the computer.

`raylith.save_ebsd(path, section, every=1, catalog=None)` writes the crystals as a `.ctf` file for MTEX and the programs of EBSD;
`raylith.read_ebsd(path, phase, most=1000)` turns a real one into the `euler_deg` of a recipe. In these files, angles are given
with y up and positions with y down, as Oxford Instruments does: load them in MTEX with `'convertEuler2SpatialReferenceFrame'`.

**`raylith.measure`**: each measure beside what is really there.

| Function | Gives |
|---|---|
| `size_distribution(section, mineral=None, real=False, correction="spheres", shape=None, edges_um=None, per_decade=5, least_grains=2, particles=False)` | crystals of each size by volume with their errors, from the cuts (Saltykov; with `correction="blocks", shape=[1, 4, 5]` for laths and sheets, after Higgins) or from the real sizes, and the line of Marsh (1988) |
| `pores(section, least_px=10, depth_um=None, points=128)` | share, sizes, shapes, part that joins two sides of the image; with `depth_um`, the same in the volume of the rock around the slide |
| `contacts(section, leave_out=(), particles=False)` | length of the contacts of each pair of minerals over what chance would give, with the error to expect from one section to the next |
| `point_count(section, points=300, of="mineral", pattern="grid", seed=0, deviations=2.0, trials=200, sections=0)` | shares by point counting, the error usually quoted, and the real one; with `sections`, how much sections of this size differ |

| `junctions(section, reach_um=None, least_points=6, particles=False)` | points where three grains meet, angles between their contacts, beside those that a slide of a rock in balance would show |
| `lattice(section, mineral=None)` | how crystals are turned, as in `stats()` |
| `misorientation(section, mineral=None, step_deg=5, low_deg=15, most_pairs=100000)` | angles between neighbours of one mineral, against all pairs |
| `cracks(section, near_um=None, least_um=0)` | cracks inside one grain, through several, along contacts; networks, crushed contacts, share of broken grains |
| `inside(section, level=0.05)` | shares of each mineral that are twinned, altered, cleaved, cracked, replaced... |
| `roundness(section, mineral=None, least_px=30, smoothing=0.15, particles=True)` | roundness (Wadell) and sphericity (Riley) of the outlines, corrected for the steps of the pixels |
| `rock_name(section, scheme="qapf", least_albite=0.05, least_share=0.25)` | name by QAPF, its volcanic form, or Folk |
| `real_sizes(section, particles=False)` | real shares and sizes, the same as `true_stats()` |

They give plain numbers and lists. In a simulation: `output: { measures: { point_count: { points: 500 }, pores: } }`, written
in `manifest.jsonl`. On the command line: `--measure pores 'point_count={points: 500}'`, one JSON file each.

`Camera(blur_um=0.7, noise=0.006, vignetting=0.12, tint=(1.0, 0.985, 0.95), contrast=1.0, seed=0, aperture=None, condenser=None, exposed_for=None)` describes the
instrument. `aperture` is the numerical aperture engraved on the objective, 0.01 to 0.95: a wide one shows finer details, but blurs
as soon as `defocus_um` leaves 0. Without it, the blur is `blur_um` alone. `condenser` is the aperture of the light under the
slide, set by its diaphragm (as wide as the objective by default): closed, it deepens the focus and loses detail. The image keeps
its brightness from one lens to another, as automatic cameras do; `exposed_for=0.25` keeps the exposure made for an aperture of 0.25,
and light then grows as the square of the aperture, at the same magnification. `raylith.photo.fit_camera(section, photo, mode)` finds the one that
matches a photograph: exposure, tint, contrast, blur (up to `most_blur_px=0.9`) and noise. Give `vignetting=0` for a photograph cropped to its middle.

`raylith.photo.fit_thickness(rock, crossed, plain=None, pixel_um=...)` finds the thickness of a real slide, from its photographs between
crossed polars and in plain light: it simulates the recipe at many thicknesses and keeps the closest colours. It gives `thickness_um`, its
`error_um`, `range_um` (all that do almost as well), `gaps` and `expected_gap`. A wide range, or a gap far above the expected one, means
that the photograph cannot tell: too few grains, or another rock than the recipe.

`raylith.photo.compare(image, photo)` measures realism: distances between tones, luminance and colours
(Wasserstein), between Fourier spectra (decibels), and ratios of edges and grain scale.
Every limit they use is an argument.
`frechet_distance` and `kernel_distance` compare two sets of images from the features of any network
(FID and KID with those of Inception); Raylith ships no network.

### Simulation

```python
simulation = raylith.Simulation.open("training.yml")
simulation.run("out")                  # writes the files
for sample in simulation:              # or feeds a model without writing anything
    sample.images, sample.maps, sample.settings
```

### Also

- Errors are `raylith.RaylithError`, a `ValueError`. Files are checked in full before anything is computed: names, kinds of
  values, and limits, both ends of each `between` included. The message tells every mistake at once, and `error.problems`
  gives them as data, one dict each, with None for what is not known:

  | Name | Content |
  |---|---|
  | `file`, `line` | where to look |
  | `place` | `phases[2].size_um` |
  | `reason` | `must be a number, got '300 um'` |
  | `given` | the value found there |
  | `hint` | what to write instead, when it can be guessed: `did you mean 'quartz'?`, `write 0.2 for 20 %` |
- Types are published, so that editors complete names and show units.
- `raylith.set_threads(4)` limits the processor cores used.

## Command line

| Command | Use |
|---|---|
| `raylith list rocks`, `raylith list minerals` | what is available |
| `raylith show granite` | prints a recipe, a mineral or the `settings`; `> my_rock.yml` gives a starting point |
| `raylith check my_rock.yml` | checks files of rocks or simulations without computing: every mistake with its line; `--json` for programs |
| `raylith render granite --mode ppl xpl --stage-deg 0 45 --seed 1 --out images` | a few images |
| `raylith render granite --blur-um 2 --noise 0.02 --vignetting 0.3 --analyzer-offset-deg 3` | the flaws of the camera and of the polarizers, stronger than usual; `--ideal` leaves out those of the camera |
| `raylith render granite --turn --conoscopy 300 200 --ebsd` | the turning stage as a film, an interference figure, the crystals for MTEX |
| `raylith render mica_schist --three` | three slides of one block, at right angles: top, front, side; `--direction front`, `side` or `60,30` for one other face |
| `raylith render mica_schist --dive mp4 --dive-length-um 600` | a film through the rock; `--dive-view mineral` or `scan`, `--dive-direction front`, `--dive-step-um` |
| `raylith render sandstone --scan tif --energy-kev 60` | the grey images of an X-ray scanner; `--volume-step-um` and `--volume-depth-um` set its cubes |
| `raylith render granite --figures optic_axis` | an interference figure for each mineral, with sign, 2V and optic axes in a .json |
| `raylith ebsd measured.ctf Quartz` | orientations of a real rock, as the `lattice` of a recipe |
| `raylith list fabrics`, `raylith show olivine_a` | published orientations of crystals |
| `raylith run training.yml --out dataset` | a whole simulation; run again to continue after a stop |
| `raylith schema rock`, `raylith schema simulation` | JSON Schema of the files, made from the engine, for editors and programs |
| `raylith skill`, `raylith skill --to FOLDER` | guide for AI agents: printed, or installed |
| `raylith mcp --folder DIR` | server for AI applications, see below |

`render` and `run` tell each step, with a bar and the time left. This goes to the error output, and the names of the files to the standard
one, so a script reads the files only. Outside a terminal there is no bar nor colour, only plain lines, one every ten seconds at most for a long
step. `NO_COLOR=1` takes the colours away. `--quiet` keeps the files and the errors, `--verbose` adds the steps inside a film or a simulation,
`--log FILE` writes everything in a file with dates. Ctrl+C stops at once and says what is kept; a second one does not wait for anything.

Options have the names of the Python arguments: `pixel_um` becomes `--pixel-um`. Errors go to stderr with exit code 2
for a wrong input and 1 for a failure.

### AI agents

`raylith mcp` speaks the Model Context Protocol on standard input and output (`pip install "raylith[mcp]"`). Seven tools:
`guide`, `library`, `check`, `render` (which shows the images, and never writes over a recipe that says something else), `measure`, `simulate`, `export_3d`. Options: `--folder`, the only place
read and written; `--most-pixels`, `--seconds`, `--preview-px`. A long simulation is made in several calls. The skill and the tools say the
same as this page, in fewer words; a test checks that no field and no measure is forgotten. Nothing in Raylith needs them.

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
damage: { weathering: 0.8, cracks: 0.06, breaks: 0, crushed_contacts: 0.45, open_contacts_um: 0 }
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

`twins: { share }` is the share of the crystals that are twinned. Staurolite grows in crosses: `twins: { share: 1, cross_deg: 60 }`
keeps those at 60 degrees, `90` the others. They need whole crystals, `habit: crystal` or `anhedral`.

#### Orientation of the crystals

`lattice`, in a phase, lists families of crystals turned alike. Shares may add up to less than 1: the others follow
`placement: { alignment }`, or chance.

| Family | Example |
|---|---|
| an axis along a direction of the rock | `{ axis: c, along: lineation, spread_deg: 15, share: 0.6 }` |
| in the plane across it (girdle), or on a cone | `{ axis: c, along: lineation, angle_deg: 90 }` |
| two axes, the whole crystal being set | `{ axis: a, along: lineation, then: { axis: b, along: pole } }` |
| a published fabric, by name (`raylith list fabrics`) | `lattice: olivine_a`, without a list |
| orientations measured on a real rock (EBSD) | `{ euler_deg: [[40, 60, 25], [100, 20, 0]], spread_deg: 5 }` |
| the same as quaternions w, x, y, z | `{ quaternions: [[0.5, 0.5, 0.5, 0.5]], spread_deg: 5 }` |

- `axis`: `a`, `a*`, `b`, `c`, `c*`, `[x, y, z]` with x along a*, y along b and z along c, an angle such as
  `{ from_c_to_a_deg: 30 }`, the pole of a plane `{ plane: [1, 0, 1] }` or a row `{ row: [1, 0, 0] }` by their indices (h, k, l; u, v, w).
- `along`: `lineation`, `pole` (across the foliation), `side` (in the foliation, across the lineation), or
  `[x, y, z]` along these three.
- `spread_deg`: standard deviation of the turn about each direction (isotropic Gaussian on rotations).
- `foliation: { tilt_deg, lineation_deg }` places the foliation in the image, then the lineation in the foliation: 0 in
  the image, 90 along the light. Euler angles are in this frame too.
- Quaternions turn the crystal onto the slide, as in MTEX. For a program that does the opposite, change the sign of x, y and z.
  y is down here, as in the image, and up in MTEX: `raylith.flip_y(quaternions)` goes from one to the other, both ways. `.ctf` files
  are converted already.
  `raylith.euler_to_quaternion` and `raylith.quaternion_to_euler` go from one to the other.
- Outside the mosaic, a grain turns with its faces and its `stretch`: the crystal and its shape go together.
  For `rounded`, `angular` and `anhedral` grains, `shape: { alignment }` turns the outline on its own: 1 lays it flat in the
  foliation, long side on the lineation, and leaves the crystal free.

| Before | Now | Why |
|---|---|---|
| `matrix:` and `habit: matrix` | `mosaic:` and `habit: mosaic` | in a granite, a petrographer does not call the last quartz a matrix |
| shares must add up to exactly 1 | the same, and one phase may say `rest` | no arithmetic by hand |
| `composition: 0.22` | the same, or `An22`, `Fo85`, `En70` | the usual notation |
| `cracking`, `breaks`, `crushing`, `weathering`, `shear` | `damage: { cracks, breaks, crushed_contacts, weathering, shear, patches }` | five close words, now in one place |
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
conoscopy:                 # interference figures; none without this group
  per_mineral: 1           # grains of each mineral, in each section
  minerals: []             # all but the opaque and isotropic ones
  pick: random             # or largest, or optic_axis: an axis closest to the light
  least_um: 50             # a disc of this width must fit in the grain
  least_purity: 0.9        # share of the thickness that belongs to the grain
  stage_deg: [0, 45]
  plate_nm: null           # 530 to read the sign
  camera: false            # true: noise, tint, blur and dust, as in the images
  aperture: 0.85
  size_px: 200
  exposure: null
output:
  format: folder           # or hdf5, zarr: everything in one file
  image: jpg               # or png, tif
  bits: 8                  # or 16, not with jpg
  maps: [mineral, grain]   # also particle, pore, fracture, structure, boundary, outline, distance, purity, thickness,
                           # birefringence, retardation, extinction, slow, optic_axis, orientation, quaternion, misorientation, composition, twin,
                           # intergrowth, cleavage, crack, inclusion, alteration
  color: false             # true: these maps in colours too, each with its legend, in mineral_color/ and so on;
                           # or { quartz: "#3d6fb6" } to change a colour. Format folder only
  measures: {}             # see raylith.measure
  quality: 95              # of the jpg images
  coco_least_px: 16        # smaller grains are left out of coco.json
  stats: true              # summary in manifest.jsonl, one table of grains per section
  table: csv               # or parquet, with pip install "raylith[parquet]"
  coco: true
```

Each figure has a line in `manifest.jsonl`, under `figures`: its file, `mineral`, `grain`, `column` and `row` of the spot, `stage_deg`,
`optic_class`, `optic_sign`, `two_v_deg`, `optic_axes_deg`, and `optic_axes_px`, where each axis comes out in the image (null outside the
disc). A mineral without a grain wide and pure enough gives none.

With `format: hdf5` or `zarr`, `samples.h5` or `samples.zarr` holds a group for each section:

```python
root = h5py.File("out/samples.h5")                    # or zarr.open_group("out/samples.zarr")
section = root["granite_42_000000"]
section["images"][0]                                   # first view, (height, width, 3)
section["figures"][0]                                  # first interference figure; section.attrs["figures"]: their truth
section["maps/mineral"][...]                           # codes of json.loads(root.attrs["labels"])
section["grains/area_um2"][...]                        # with stats: true
json.loads(section.attrs["settings"])                  # what is needed to compute it again
```

Formats need a package: `pip install "raylith[hdf5]"`, `[zarr]` (Python 3.11 or later), `[tiff]`, `[parquet]`, `[mp4]`.

An optional `settings` section changes the engine for all the rocks. `between` draws a value for each section; all the views of a section share it. Paths are read from the place of the file.

## What is exposed, and what is not

- **Exposed**: everything above. It is documented, tested, and changes only with a new major version after 1.0.
- **Marked experimental**: `raylith.photo`, and settings whose effect is still being tuned.
- **Exposed for researchers**: the 465 settings of the engine (`catalog/settings.yml`) and the full description of each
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
6. Done: physical maps, measurements, 16 bits, HDF5 and Zarr, conoscopy, the rock in three dimensions.
