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
- [ ] **B** Speed: on 4 cores, a 300 x 300 cut at 2.5 um takes 0.4 to 2 s for most rocks, 2 to 4 s for
      `lithic_sandstone` and `sand`. Half of a `sand` goes to following the rays, a quarter to placing its crystals.
- [ ] **C** Only the visible part of the fragments has its parent rock built: `precision.fragment_crystals` and
      `fragment_room` set how much. Small values can show the same crystals in two fragments.
- [ ] **C** The guide (`docs/guide.md`) shows each setting alone, on small rocks, in English only. Of the 431 settings of the engine it shows
      one; the entries of a mineral have no images either.
- [ ] **B** The JSON Schemas are not on the web yet: `raylith schema` writes them. They do not know the limits that depend on several
      values, nor a wrong name of mineral.
- [ ] **B** Tools for agents: tried with one agent only, through the commands. To try the server in the usual applications, and with small
      local models. A `render` with many views or a slow rock can pass the time that an application allows.
- [ ] **C** Mistakes are told all at once, except: a text that is not YAML shows its first one only, and so does each entry of `minerals`;
      a wrong value can hide one that depends on it, such as the sum of the fractions. A simulation written in Python has no lines.
      Messages are in English only. `--json` exists for `raylith check` alone, and `library`, `render` and the other tools of the server
      tell sentences, not data.

## 3. Asked by the specification, not done

- [ ] **C** Interference figures are those of one perfect crystal at one spot: the twins, zones, cracks and neighbours in the field of the
      objective are left out, `least_um` does not see twins, and there is no blur, noise or dust from the camera. Rays are bent with
      the middle index alone: exact at the optic axes, approximate away from them when the birefringence is strong. The server for agents gives figures through `simulate` only.
- [ ] **C** FID and KID measured on real sets: `photo.frechet_distance` and `photo.kernel_distance` are ready, a
      network and enough photographs are not.
- [ ] **C** `Camera(aperture=)` sets the blur and the relief, for one wavelength (`focus.wavelength_nm`). A wide aperture does not brighten the
      image nor lighten the extinction, as it does on a real microscope; no oil (0.95 at most); the interference figures have
      their own `aperture`. Reflected light is taken as in focus.
- [ ] **C** Films in `.mp4` need a package (`raylith[mp4]`) or `ffmpeg`, and play once: the loop is for the player to make.
- [ ] **C** `Catalog.interference_figure` and its like take Euler angles only: convert quaternions with `raylith.quaternion_to_euler`.
- [ ] **C** Dispersion is measured for quartz and calcite only. That of `penninite` is set to give its blue, and the axes do not
      turn with the wavelength (epidote, titanite).
- [ ] **C** The quartz wedge grows from left to right only, and has no scale. Films in `.gif` have 256 colours.

## 4. More truth for researchers

What only a simulator can know comes first. To do once the rest is stable.

Limits of `raylith.measure`:

- [ ] **B** `size_distribution`: "blocks" takes grains turned at random and all of one shape; a foliated rock, or laths of several shapes,
      moves the result, and the errors do not say it. The shape must be known: the rock has it (`true_grains`), a real section does not.
- [ ] **C** `pores` in the volume: voxels lose the necks thinner than them. No permeability is computed.
- [ ] **C** `rock_name` knows no feldspathoid. It takes all quartz for detrital, overgrowths included.
- [ ] **C** Numbers of `per_mm3` take each grain for the box around it: right within a few per cent for grains smaller than the image.

- [ ] **B** `junctions` measures the slide, where angles that are all alike in the rock spread out. The spread that a rock at equilibrium
      would show is known in theory, and is not given. Curved contacts and pixels add 3 degrees of scatter.
- [ ] **B** `roundness` depends on its smoothing, and rises when a grain has less than 50 pixels across. To compare with the
      visual charts of Krumbein and Powers.
- [ ] **B** `cracks` counts a network that meets itself as one crack; crushed contacts are in no map, so that `along` misses them.
- [ ] **C** The error of `contacts` is 1.1 to 2 times too large: right for deciding, not for a precise test.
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
- [ ] **C** Several slides cut in one block.

At the very end, once the rest is done:

- [ ] **A** Score of a model against the truth: overlap by mineral (IoU), grains found (AP), error on grain sizes and
      on shares. Without it, users cannot compare two models.

Maps, each aligned with the images:

- [ ] **B** Limits of the maps inside the grains: contacts that are crushed or stained are in no map; haloes around zircon
      and holes of polishing neither; codes are read at the centre of the pixel, so that thin lamellae need small pixels.
- [ ] **C** Still in the code (rule 1 of `CONTRIBUTING.md`): number of octaves of the noises, profile that smooths thin lines at the
      size of a sample, margins of the searches. They act on how a result is computed, hardly on the result.
- [ ] **C** Linear light before the camera, and the whole spectrum of each pixel, for hyperspectral work.

## 5. Realism: minerals and grains

- [ ] **B** `quartz_mylonite`: mica does not bend around the feldspars, the ribbons are straight, and there is no photograph to compare.
- [ ] **C** Crosses of staurolite: how many crystals cross (`twin.cross_chance`), and how many at 60 degrees rather than 90, are estimates. The two
      crystals have the same size and the same centre, and meet along flat contacts; real ones are often uneven. Only for `crystal` and
      `anhedral` grains, outside veins.
- [ ] **C** The cross of chiastolite follows the edges of the prism, and has no dark core apart from it.
- [ ] **C** Iddingsite has estimated indices and colours, and no shipped rock uses it.
- [ ] **B** `gabbro`: colour changes little by little inside one real pyroxene; ours changes from one crystal to the next, or in the zones of
      alteration. Its green products lie between the feldspars in the photograph, and mostly in the pyroxenes here.
- [ ] **B** Zones of alteration (`damage.patches`): their products are a tint and a loss of colour between crossed polars, not minerals:
      the mineral map ignores them, `alteration_map()` shows them. They do not follow cracks or veins.
- [ ] **B** `muscovite_schist`: the widest sheets still end squarely.
- [ ] **B** `charnockite`: its pyroxene has 40 % of enstatite; the indices follow the straight line of the Handbook of Mineralogy, but
      its 2V is an estimate. The catalogue itself still stops at 70 %. Neighbouring pyroxenes never share an orientation.
- [ ] **B** `granite`: tones between crossed polars depend on the draw (10 to 26 of 255 over 6 draws) and are no closer than before. The
      cracks across its quartz are paler than the real ones.
- [ ] **B** Open contacts (`open_contacts_um`) take their room from the minerals, whose shares of the slide drop. All the resin
      is one grain of `pore`, and a contact opens by the same width whatever the minerals.
- [ ] **B** `lithic_sandstone`: the colours of its clay are chosen from the photograph, not measured, and the orange grains of the real
      rock, thicker than the others, are missing. Pieces of schist are too striped in plane-polarized light.
- [ ] **B** Masses of tiny crystals (`inside.aggregate_um`): their crystals are turned at random, never aligned as in a shale; a mineral
      that replaces another cannot be one; the interference figure and true sizes of their crystals are not given.
- [ ] **B** `basalt`: edges are still a little too many between crossed polars. The colours of its paste and glass are chosen from the
      photograph.
- [ ] **C** Splinters of crushed bands (`damage.shear`) have two sizes only, and are as long as wide.
- [ ] **C** `placement.vein` does nothing without `shape.roughness_um` and a thin sheet, and nothing tells the user.
- [ ] **C** Fragments of rock break across their crystals; real ones often break along them.
- [ ] **C** Folds bend a finished rock; no new mica grows along the fold axis.
- [ ] **C** `dunite`: real veins branch, ours do not.

## 6. Realism: light and camera

- [ ] **B** Thickness is set by hand for each photograph; it should be fitted like the camera.
- [ ] **C** Scratches show in reflected light only.

## Where we stand

Measured with `python examples/compare.py`. Tones: mean gap out of 255, 0 is perfect. Edges and grains:
simulated over real, 1 is perfect. Spectrum: mean gap in decibels, 0 is perfect; the two halves of one
photograph are 0.4 to 1.1 apart, two different rocks 0.6 to 4.8. One pair of views each, so read them as hints, not as proof.
The draw matters: over 12 draws of an earlier `charnockite`, tones between crossed polars went from 8 to 23. This rock is now cut
at 30 um for the comparison, against 26 before.

| Rock | Tones PPL | Tones XPL | Edges PPL | Edges XPL | Grains PPL | Grains XPL | Spectrum PPL | Spectrum XPL |
|---|---|---|---|---|---|---|---|---|
| `basalt` | 2.5 | 5.1 | 1.22 | 1.46 | 0.56 | 0.70 | 0.5 | 1.4 |
| `charnockite` | 11.6 | 12.4 | 1.04 | 0.87 | 1.00 | 0.69 | 1.5 | 1.8 |
| `dunite` | 5.7 | 18.4 | 0.94 | 0.84 | 0.92 | 0.66 | 1.3 | 1.2 |
| `foliated_gabbro` | 3.3 | 5.0 | 0.93 | 1.22 | 0.79 | 0.54 | 0.9 | 0.8 |
| `gabbro` | 6.0 | 12.1 | 1.11 | 1.02 | 0.84 | 1.06 | 0.7 | 0.7 |
| `granite` | 2.4 | 12.2 | 1.73 | 1.60 | 1.11 | 0.51 | 1.2 | 1.7 |
| `lithic_sandstone` | 5.5 | 6.9 | 1.23 | 1.15 | 0.59 | 1.06 | 1.2 | 1.1 |
| `muscovite_schist` | 2.1 | 10.3 | 0.98 | 0.95 | 0.64 | 1.17 | 1.4 | 1.3 |
| `sand` | 6.1 | 10.7 | 1.27 | 1.13 | 0.85 | 0.60 | 1.0 | 1.4 |
| `tholeiitic_basalt` | 7.8 | 7.5 | 1.01 | 1.40 | 1.00 | 0.79 | 2.1 | 2.3 |

## Order of work

1. The interface, then packages and automatic tests, so that others can try Raylith.
2. The blind test: only it can tell which defects matter.
3. Maps for each pixel and faster cuts, then the training proof.
4. The rest of the specification, then the details.
