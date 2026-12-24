# What is missing

Only what remains to be done; what is finished is in the git history.
Defects are seen by comparing with the photographs in `references/` (`python examples/compare.py`).

Priority: **A** blocks the goal, **B** visible to a petrographer or needed by users, **C** detail.

## 1. Proof

- [ ] **A** Run the blind test with petrographers. The kit is ready: `examples/blind_test.py`.
- [ ] **A** Show that Raylith helps a model: train on simulated sections, then measure on real ones,
      with and without them.
- [ ] **B** Find real photographs with a free licence for `marble`, `quartzite`, `mica_schist`, the clean
      `sandstone` and a polished ore. These five have no published model.

## 2. Installation and use

- [ ] **A** Publish the packages on PyPI. They are built and tested for Linux, Windows and macOS.
- [ ] **B** Speed: on 4 cores, a 300 x 300 cut at 2.5 um takes 0.4 to 2 s for most rocks, 4 s for `gabbro` and
      `lithic_sandstone`, 6.5 s for `sand`. A `sand` builds whole blocks of its parent rocks and uses little of them.
- [ ] **B** A user guide: every setting of a recipe, with an image of its effect.
- [ ] **B** Errors as data (`place`, `reason`, `given`, `hint`) beside the sentence, in Python and with `--json`.
- [ ] **B** The JSON Schemas are not on the web yet: `raylith schema` writes them. They do not know the limits that depend on several
      values, nor a wrong name of mineral.
- [ ] **B** Tools for agents: tried with one agent only, through the commands. To try the server in the usual applications, and with small
      local models. A `render` with many views or a slow rock can pass the time that an application allows.
- [ ] **C** Only the first error of a file is told; the others appear once it is corrected.

## 3. Asked by the specification, not done

- [ ] **C** Interference figures among the views of a simulation.
- [ ] **B** Mylonite: `quartz_mylonite` lacks ribbons of quartz, mica that bends around the feldspars, and a photograph
      to compare with.
- [ ] **C** Chiastolite cross in andalusite, crossed twins of staurolite.
- [ ] **C** FID and KID measured on real sets: `photo.frechet_distance` and `photo.kernel_distance` are ready, a
      network and enough photographs are not.
- [ ] **C** Numerical aperture of the lens.
- [ ] **C** Dispersion is measured for quartz and calcite only. That of `penninite` is set to give its blue, and the axes do not
      turn with the wavelength (epidote, titanite).
- [ ] **C** The quartz wedge grows from left to right only, and has no scale. Films in `.gif` have 256 colours.

## 4. More truth for researchers

What only a simulator can know comes first. To do once the rest is stable.

Limits of `raylith.measure`:

- [ ] **B** `size_distribution` from the cuts takes grains for balls: laths and sheets need the shape corrections of Higgins
      (2000). Few grains of a small class make its density very uncertain, and no error is given.
- [ ] **B** Pores are connected in the plane of the section only; the rock is known above and below, but not used here.
- [ ] **C** `point_count` tells the error of the count, not how well one section stands for the rock.
- [ ] **C** Numbers of `per_mm3` take each grain for the box around it: right within a few per cent for grains smaller than the image.

- [ ] **B** `junctions` measures the slide, where angles that are all alike in the rock spread out. The spread that a rock at equilibrium
      would show is known in theory, and is not given. Curved contacts and pixels add 3 degrees of scatter.
- [ ] **B** `roundness` depends on its smoothing, and rises when a grain has less than 50 pixels across. To compare with the
      visual charts of Krumbein and Powers.
- [ ] **B** `cracks` counts a network that meets itself as one crack; contacts that are opened are in no map, so that `along` misses them.
- [ ] **C** The error of `contacts` is 1.1 to 2 times too large: right for deciding, not for a precise test.
- [ ] **C** `rock_name` knows no feldspathoid, and no field of gabbros (norite, troctolite) or of hornblende rocks. It takes all
      quartz for detrital, overgrowths included.
- [ ] **C** Blue resin does not enter the cracks. Its colour is set by eye, not from a measured dye.

Limits of the orientation of crystals:

- [ ] **B** Neighbours are drawn one by one: no subgrains, and no more likeness between neighbours than chance gives.
- [ ] **B** `shape.alignment` is not for crystals with faces nor for sheets, and grains of the mosaic have `mosaic.flattening` only.
- [ ] **B** `.ctf` files were checked by calculation, not in MTEX itself. The `.ang` files of EDAX are neither read nor written: their
      frames change from one laboratory to the next. Lizardite (-31m) goes out under -3m, 30 degrees off for its two-fold axes.
- [ ] **C** Scatter of the named fabrics is estimated, and nothing stops the use of a fabric of olivine for another mineral. Those of
      `quartz_mylonite` are estimates.
- [ ] **C** `alignment` spreads by a law of its own, with too many crystals close to the foliation; `lattice` is exact.
- [ ] **C** Twins and minerals that replace others are left out of `lattice` and of the pole figures.
- [ ] **C** The slide is always perpendicular to the foliation.

The rock in three dimensions:

- [ ] **B** Fine matrix, cement and veins: no real size (the mosaic marked as a matrix is not measured, a vein has no known
      end).
- [ ] **B** Fragments of rock: real size of the grains inside, and their colours in the page.
- [ ] **B** Clusters of crystals around the slide, as crowded as in it.
- [ ] **C** Real sizes among the results of a simulation; several slides cut in one block.

At the very end, once the rest is done:

- [ ] **A** Score of a model against the truth: overlap by mineral (IoU), grains found (AP), error on grain sizes and
      on shares. Without it, users cannot compare two models.

Maps, each aligned with the images:

- [ ] **B** Limits of the maps inside the grains: contacts that are opened or stained are in no map; haloes around zircon
      and holes of polishing neither; codes are read at the centre of the pixel, so that thin lamellae need small pixels.
- [ ] **C** Still in the code (rule 1 of `CONTRIBUTING.md`): number of octaves of the noises, profile that smooths thin lines at the
      size of a sample, margins of the searches. They act on how a result is computed, hardly on the result.
- [ ] **C** Linear light before the camera, and the whole spectrum of each pixel, for hyperspectral work.

## 5. Realism: minerals and grains

- [ ] **B** Olivine lacks its iddingsite rims; the mineral is not in the catalogue.
- [ ] **B** `gabbro`: some plagioclase laths still end squarely. Neighbouring pyroxenes are smaller than the real
      ones and vary too much in colour between crossed polars.
- [ ] **B** `muscovite_schist`: the widest sheets still end squarely.
- [ ] **B** `charnockite`: small recrystallised quartz grains should line the large ones. It is the rock least
      like its model in plane-polarized light.
- [ ] **B** `granite`: brown alteration is too pale; opaque grains are too many and too black.
- [ ] **B** `lithic_sandstone`: the clay between grains is too regular and too bright between crossed polars.
- [ ] **B** `basalt` and `lithic_sandstone` show too many edges (see the table).
- [ ] **C** Fragments of rock break across their crystals; real ones often break along them.
- [ ] **C** Folds bend a finished rock; no new mica grows along the fold axis.
- [ ] **C** `dunite`: real veins branch, ours do not.

## 6. Realism: light and camera

- [ ] **B** Thickness is set by hand for each photograph; it should be fitted like the camera.
- [ ] **C** Air bubbles lack their bright centre.
- [ ] **C** Scratches show in reflected light only.

## Where we stand

Measured with `python examples/compare.py`. Tones: mean gap out of 255, 0 is perfect. Edges and grains:
simulated over real, 1 is perfect. Spectrum: mean gap in decibels, 0 is perfect; the two halves of one
photograph are 0.4 to 1.1 apart, two different rocks 0.6 to 4.8. One pair of views each, so read them as hints, not as proof.
The draw matters: over 12 draws of `charnockite`, tones between crossed polars go from 8 to 23.

| Rock | Tones PPL | Tones XPL | Edges PPL | Edges XPL | Grains PPL | Grains XPL | Spectrum PPL | Spectrum XPL |
|---|---|---|---|---|---|---|---|---|
| `basalt` | 4.1 | 10.5 | 1.45 | 1.85 | 0.56 | 0.80 | 0.9 | 1.2 |
| `charnockite` | 13.1 | 15.9 | 1.21 | 0.72 | 1.31 | 0.59 | 2.2 | 2.3 |
| `dunite` | 5.7 | 18.4 | 0.94 | 0.84 | 0.92 | 0.66 | 1.3 | 1.2 |
| `foliated_gabbro` | 3.6 | 5.2 | 0.91 | 1.18 | 0.71 | 0.57 | 0.7 | 0.8 |
| `gabbro` | 5.4 | 11.1 | 1.51 | 1.41 | 0.64 | 0.72 | 1.4 | 1.3 |
| `granite` | 6.4 | 5.9 | 1.24 | 1.32 | 2.16 | 0.49 | 2.1 | 1.4 |
| `lithic_sandstone` | 4.7 | 7.8 | 2.01 | 1.96 | 0.41 | 0.81 | 1.2 | 1.2 |
| `muscovite_schist` | 2.1 | 10.3 | 0.98 | 0.95 | 0.64 | 1.17 | 1.4 | 1.3 |
| `sand` | 6.2 | 9.8 | 1.26 | 1.14 | 0.85 | 0.60 | 1.0 | 1.6 |
| `tholeiitic_basalt` | 7.8 | 7.5 | 1.01 | 1.40 | 1.00 | 0.79 | 2.1 | 2.3 |

## Order of work

1. The interface, then packages and automatic tests, so that others can try Raylith.
2. The blind test: only it can tell which defects matter.
3. Maps for each pixel and faster cuts, then the training proof.
4. The rest of the specification, then the details.
