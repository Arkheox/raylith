# A simulation file, field by field

Only `rocks` is needed. Any number of `cut`, `views` and `camera` can be `{ between: [low, high] }`: each section draws its
own, and all its views share it. `raylith schema simulation` prints the same as a JSON Schema.

| Field | Meaning | Default |
|---|---|---|
| `version` | 1 | 1 |
| `rocks` | names, recipe files (paths start from this file), or recipes written in place | |
| `count` | number of sections, going through the rocks in turn | 10 |
| `seed` | the same seed gives the same sections | 0 |
| `vary` | how far each section drifts from its recipe | 0.2 |
| `settings` | settings of the engine for all the rocks | |
| `cut` | `width`, `height` (pixels), `pixel_um`, `thickness_um`, `supersample`, `direction` (`front`, `side`, or `[tilt, toward]` in degrees: another face of the rock; a foliation lies flat in `front`) | 1000, 1000, 2, 30, 2, none |
| `views` | list of `{ mode: ppl, xpl or rl, stage_deg, plate_nm, analyzer_offset_deg, exposure, defocus_um }`; `stage_deg` can be a list; `plate_nm: [0, 1600]` is a quartz wedge | ppl, and xpl at 7 angles |
| `camera` | `blur_um`, `noise`, `vignetting`, `tint: [r, g, b]`, `contrast`, `aperture` of the objective (0.25 for a usual 10x, 0.65 for a 40x), `condenser` (light under the slide), `exposed_for` | |
| `conoscopy` | interference figures, see below | none |
| `output` | see below | |

| `conoscopy` | Meaning | Default |
|---|---|---|
| `per_mineral`, `minerals` | grains of each mineral in each section; only these minerals, or all but opaque and isotropic | 1, all |
| `pick` | `random`, `largest`, or `optic_axis`: an optic axis closest to the light, the most telling figures | random |
| `least_um`, `least_purity` | a disc of this width must fit in the grain; share of the thickness that is the grain | 50, 0.9 |
| `stage_deg`, `plate_nm`, `aperture`, `size_px`, `exposure` | how it is seen; `stage_deg` can be a list | 0, none, 0.85, 200, usual |
| `camera` | `true`: figures are taken by the camera of the simulation, with its noise and tint, blur and dust | `false`: ideal |

`conoscopy: {}` is enough. The manifest gives for each figure the mineral, sign, 2V, and the place of the optic axes in the image.

| `output` | Meaning | Default |
|---|---|---|
| `format` | `folder`, or one file: `hdf5`, `zarr` | folder |
| `image`, `bits`, `quality` | `jpg`, `png` or `tif`; 8 or 16 bits (not jpg); quality of the jpg | jpg, 8, 95 |
| `maps` | `mineral`, `grain`, `particle`, `pore`, `fracture`, `structure`, `boundary`, `outline`, `distance`, `purity`, `thickness`, `birefringence`, `retardation`, `extinction`, `slow`, `optic_axis`, `orientation`, `quaternion`, `misorientation`, `composition`, `twin`, `intergrowth`, `cleavage`, `crack`, `crushed`, `inclusion`, `alteration` | mineral, grain |
| `color` | these maps in colours too, with a legend, to look at them: `true`, or `{ quartz: "#3d6fb6" }` to change a colour; `format: folder` only | false |
| `coco`, `coco_least_px` | instances for detection (needs `mineral` and `grain`); smaller grains left out | false, 16 |
| `stats`, `table` | summary in the manifest and one table of grains per section, `csv` or `parquet` | false, csv |
| `measures` | such as `{ point_count: { points: 500 }, pores: }`, in the manifest | |
| `labels` | code of each mineral, 0 to 255: `{ quartz: 1, biotite: 2 }`. Every mineral of the rocks must be there | by name, from 1 |

The folder holds `images/`, `figures/`, one folder for each map, `manifest.jsonl` (one line per section, with all that is needed to
compute it again), `labels.json`, `simulation.yml` and `rocks/`. Maps of numbers are `.npy`; codes are `.png`.

`hdf5`, `zarr`, `tif` and `parquet` need a package each: the message names it.
