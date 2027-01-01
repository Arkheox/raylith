---
name: raylith
description: Makes artificial thin sections of rocks with Raylith, a virtual petrographic microscope. Use it to create images of rocks in plane-polarized light, crossed polars or reflected light, with exact masks of minerals and grains; to build training sets for segmentation or classification; to write or change a rock recipe; to measure grains, textures, pores or crystal orientations; or to test an image-analysis method against a known truth.
license: Apache-2.0
---

# Raylith

Raylith builds a rock grain by grain, cuts a 30 um slice and computes what a petrographic microscope shows. Every pixel
is known: mineral, grain, orientation, thickness. It runs on the processor, on the user's machine, without a network.

Check that it is there: `raylith --version`. If the tools of its MCP server are available (`render`, `measure`,
`simulate`...), use them instead of the commands below: they do the same.

## Way of working

1. **Start from an included rock**, never from nothing: `raylith list rocks`, then `raylith show granite > my_rock.yml`.
   Change a few lines. Their textures were tuned on real photographs.
2. **Check**: `raylith check my_rock.yml` costs nothing. It tells every mistake with its line, its place and often
   what to write instead: mend them all, then check again. `--json` gives the same as data.
3. **Try small and look**: 400 x 400 pixels, `--supersample 1`, a few seconds. Open the image. Does it look like what
   was asked? If not, change the recipe, not the size.
4. **Then do the real run**, with the default `supersample` of 2.
5. **Say what was made**: rock, size of a pixel, seed, files, and that the images are simulated.

```bash
raylith render my_rock.yml --mode ppl xpl --stage-deg 0 45 --width 400 --height 400 --pixel-um 5 \
    --supersample 1 --seed 1 --out try
```

## From a request to a rock

| The user says | Start from |
|---|---|
| granite, granitoid | `granite`; deep, with orthopyroxene: `charnockite` |
| gabbro, dolerite, layered or sheared gabbro | `gabbro`, `foliated_gabbro` |
| basalt, lava | `basalt` (crystals and bubbles), `tholeiitic_basalt` (fine, even) |
| peridotite, mantle, serpentinized rock | `dunite` |
| sandstone, arenite | `sandstone` (clean, with pores and cement), `lithic_sandstone` (badly sorted, clay) |
| sand, cuttings, grains in resin | `sand` |
| marble, limestone that recrystallized | `marble` |
| schist, gneiss, foliation, folds | `mica_schist` (garnet), `muscovite_schist` |
| quartzite; sheared quartz, preferred orientation | `quartzite`, `quartz_mylonite` |
| ore, sulfides, polished section | `sulfide_ore`, in reflected light: `--mode rl` |

There is no fossil, no ooid, no glass shard, no clay fabric and no carbonate mud: say so instead of imitating them with
something else. `raylith list minerals` gives the 33 minerals; `raylith show biotite` one of them.
`raylith list fabrics` gives the published orientations of crystals (olivine A to E, quartz, calcite).

## Usual changes

`references/recipe.md` explains every field. The most asked:

- **More or less of a mineral**: `fraction`. Together they make 1, and one phase says `fraction: rest`: leave it so.
- **Finer or coarser**: `size_um` of the phases and of the `mosaic`, together.
- **More altered**: `damage.weathering`, `alteration.clouding`, `alteration.sericite`, `alteration.replaced`.
- **Fractured, crushed**: `damage.cracks`, `damage.breaks`, `damage.crushed_contacts`, `damage.open_contacts_um` (grains set apart by resin), `damage.shear`.
- **Foliated**: `placement.alignment` of the sheets, `mosaic.flattening`, `foliation.tilt_deg`, `foliation.fold`; `foliation.layers` with `placement.layering` for the light and dark layers of a gneiss; `placement.wrapped` on the feldspars or garnets that the foliation bends around.
- **Garnet or staurolite full of quartz**: `inclusions`.
- **Ooids, fossils**: `inside.fibres`, `inside.growth_um`, `inside.core`, `inside.chambers`, `shape.bow`; ready examples in `references/recipe.md`.
- **Another sample of the same rock**: another `--seed`; `--vary 0.2` also drifts its shares and sizes.
- **Flaws of the photograph**: `--blur-um`, `--noise`, `--vignetting`, `--defocus-um`, `--analyzer-offset-deg`; `--ideal` for none of the camera.
- **Look of the microscope** (lamp, resin, dust, halos): `raylith show settings`, then `--set settings.light.lamp=halogen`.

The first phases of a recipe crystallize first and keep their shape; the later ones fill what is left.

## Choosing the size

- Width seen = `width` x `pixel_um`. Aim at 5 to 20 grains across: a granite with 1 mm crystals needs 5 mm or more.
- The smallest grains that matter need at least 5 pixels.
- To match real photographs, take their `pixel_um`. Usual: 1 to 5 um.
- Time grows with the number of pixels: 300 x 300 takes 0.4 to 2 s, 1000 x 1000 ten times more; `sand` and `gabbro` are
  slower.

## Training sets

Write a simulation file (`references/simulation.md`), check it, try it with `--count 2`, look at the images, then run it
in full. A stopped run goes on where it was: run the same command again.

```yaml
rocks: [granite, my_rock.yml]
count: 200
seed: 42
vary: 0.2
cut: { width: 512, height: 512, pixel_um: { between: [2, 4] } }
views:
  - { mode: ppl }
  - { mode: xpl, stage_deg: [0, 30, 60] }
camera: { blur_um: { between: [0.4, 1.4] }, noise: { between: [0.003, 0.012] } }
output: { maps: [mineral, grain], coco: true, stats: true }
```

```bash
raylith check training.yml && raylith run training.yml --count 2 --out try && raylith run training.yml --out dataset
```

- The views of a section are aligned: one mask serves them all.
- Codes of the minerals are in `labels.json`; in a simulation 0 is a pore, in `render` it is not. Grains are numbered from 1.
- `coco.json` lists the first view of each section only; its masks are right for the others too.
- One `cut` serves all the rocks: put a fine and a coarse one (basalt and gabbro) in two simulations.
- Split train and test by section, never by view of one section. Test on real photographs too: a model that is good on
  simulated images alone proves nothing.

## Measures

Steps go to the error output, file names to the standard one; `--quiet` leaves the files and the errors only.
`raylith render granite --stats` writes one row per grain and prints a summary. `--measure` writes JSON: `size_distribution`,
`pores`, `contacts`, `point_count`, `junctions`, `lattice` (crystals that line up), `misorientation`, `cracks`, `inside`
(twinned, altered... shares), `roundness`, `rock_name`, `real_sizes`; options as in `--measure 'point_count={points: 500}'`. `--maps`
writes any exact map.
In Python, `help(raylith.ThinSection)` and `help(raylith.measure)` explain everything:

```python
import raylith
section = raylith.Rock("granite").cut(1000, 1000, pixel_um=5, seed=1)
section.stats()["minerals"]["quartz"]["share"]
section.true_stats()["minerals"]["quartz"]["diameter_um"]   # seen in the slide, and real
raylith.measure.point_count(section, 300)
raylith.Rock.open("my_rock.yml")                            # a file; Rock("granite") is an included one
```

In three dimensions: `--solid html` (a page with a saw), `--three` (top, front and side of one block), `--dive webp` (a film through the rock), `--volume tif`
(minerals and grains in small cubes), `--scan tif` (the greys of an X-ray scanner, with `--volume` for their answers).

Points to count for a share p known within e (both from 0 to 1, two standard deviations): n = 4 p (1 - p) / e^2. A porosity
of 0.2 within 0.03 needs 711 points; within 3 % of its value (0.006), 17800. Ask which one is meant.

## Traps

- Quartz and feldspars are nearly alike in `ppl`: show `xpl` too. A grain can be dark in `xpl` at one angle: turn the
  stage (`stage_deg`) before calling it opaque.
- `fabric` and "shape of the grains" tell how grains are elongated, `lattice` how crystals are turned: not the same. In a
  folded rock both follow the fold, and look weaker over the whole section.
- Pores look like quartz in `ppl`. Blue resin shows them: `--set 'settings.mount.absorption_per_mm=[2, 12, 60]'`.
- Grains look smaller in a slide than they are, a third less or so: `size_um` is the longest dimension of the real grain. `stats` measures the slide, `true_stats` the rock.
- Shares of one section differ from the recipe, more so with large grains. Use several seeds before concluding.
- Grains cut by the edge are left out of the sizes: a too small field biases them.
- `cleavage`, `crack`, `crushed` (its part from crushed contacts), `inclusion` and `alteration` maps are optical densities, not masks: choose a limit, such as 0.05.
- Never present a simulated image as a photograph of a real rock, in a report, a data set or a paper.
