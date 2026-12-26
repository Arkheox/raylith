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
- [ ] **B** Speed: on 4 cores, a 300 x 300 cut at 2.5 um takes 0.3 to 1.5 s for most rocks, 1.3 to 2.2 s for
      `lithic_sandstone` and `sand`. A third of a `sand` goes to placing its crystals, on one core; sharing that work between cores was
      tried and is slower. The irregular outlines cost the most in the rest: going much faster needs another method.
- [ ] **C** Only the visible part of the fragments has its parent rock built: `precision.fragment_crystals` and
      `fragment_room` set how much. Small values can show the same crystals in two fragments.
- [ ] **C** The guide (`docs/guide.md`) shows each setting alone, on small rocks, in English only. Of the 445 settings of the engine it shows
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
      objective are left out, `least_um` does not see twins, and the blur and dust of a camera are estimates (`figure`). Rays are bent with
      the middle index alone: exact at the optic axes, approximate away from them when the birefringence is strong. The server for agents gives figures through `simulate` only.
- [ ] **C** FID and KID measured on real sets: `photo.frechet_distance` and `photo.kernel_distance` are ready, a
      network and enough photographs are not.
- [ ] **C** `Camera(aperture=)`: blur is computed for one wavelength (`focus.wavelength_nm`); no oil (0.95 at most). Crossed polars take
      light that goes straight up, as with a condenser almost closed: a wide cone of light, which makes extinction paler, is not computed.
- [ ] **C** Dispersion is measured for quartz and calcite only. That of `penninite` is set to give its blue, and the axes do not
      turn with the wavelength (epidote, titanite).
- [ ] **C** The quartz wedge grows from left to right only, and has no scale. Films in `.gif` have 256 colours.

## 4. More truth for researchers

What only a simulator can know comes first. To do once the rest is stable.

Not checked yet, in the search for errors:

- [ ] **B** Shares of the minerals against the recipe, over many draws: `sand`, `lithic_sandstone`, `quartz_mylonite`, `muscovite_schist`
      and `tholeiitic_basalt`. The eleven other rocks were checked.
- [ ] **B** The fit to your own photographs (`raylith.photo`), the server for AI agents (`raylith.mcp`) and part of `raylith.measure`: they
      have their tests, but were not gone through again with an independent calculation.

Shares of the minerals:

- [ ] **C** A small image of a coarse rock holds a few large crystals, or none: its shares are those of the recipe on average only, as in
      nature. Branches of a vein (`placement.branches`) come on top of the share asked.

Limits of `raylith.measure`:

- [ ] **B** `size_distribution`: "blocks" takes grains turned at random and all of one shape; a foliated rock, or laths of several shapes,
      moves the result, and the errors do not say it. The shape must be known: the rock has it (`true_grains`), a real section does not.
- [ ] **C** `pores` in the volume: voxels lose the necks thinner than them. No permeability is computed.
- [ ] **C** `rock_name` knows no feldspathoid.
- [ ] **C** Numbers of `per_mm3` take each grain for the box around it: right within a few per cent for grains smaller than the image.

- [ ] **C** `junctions`: curved contacts and pixels add 3 degrees of scatter to the angles.
- [ ] **C** `roundness` depends on its smoothing, and is right from 30 pixels across only. To compare with the visual charts of Krumbein and
      Powers.
- [ ] **C** `cracks`: a crack that turns by more than 30 degrees where it meets another counts as two (`measure.crack_turn_deg`).
- [ ] **C** The error of `contacts` is 0.7 to 1.3 times the real one: right for deciding, not for a precise test.
- [ ] **C** Blue resin does not enter the cracks. Its colour is set by eye, not from a measured dye.

Limits of the orientation of crystals:

- [ ] **B** Neighbours are drawn one by one: no subgrains, and no more likeness between neighbours than chance gives.
- [ ] **B** `shape.alignment` is not for crystals with faces nor for sheets, and grains of the mosaic have `mosaic.flattening` only.
- [ ] **C** `.ctf` files were read back by another program, orix, which finds the same angles (`examples/orix_check.py`), and they agree with the numbers that the documentation of MTEX prints; no file
      was opened in MTEX itself. The `.ang` files of EDAX are neither read nor written: their
      frames change from one laboratory to the next. Lizardite (-31m) goes out under -3m, 30 degrees off for its two-fold axes.
- [ ] **C** Scatter of the named fabrics is estimated. Those of
      `quartz_mylonite` are estimates.
- [ ] **C** `alignment` spreads by a law of its own, with too many crystals close to the foliation; `lattice` is exact.
- [ ] **C** Twins and minerals that replace others are left out of `lattice` and of the pole figures.

The rock in three dimensions:

- [ ] **B** Fine matrix, cement and veins: no real size (the mosaic marked as a matrix is not measured, a vein has no known
      end).
- [ ] **C** Slides of one block (`cut_series`) are parallel, and hold the memory of all their grains: 0.2 GB for each slide of `sand`.
- [ ] **C** Slides cut in another direction (`direction`, `across`): inside the pieces of older rocks, the small grains are drawn anew in
      each slide, and only the pieces themselves carry on. The slow bends of a crystal (`undulose_deg`, curved micas) always turn
      about the light: two slides give one crystal directions up to a few degrees apart. Dust and cleavage gaps do not carry on either. Such a
      slide gives no 3D around it: ask the first one.
- [ ] **C** `placement.domain_um` draws upright columns: a slide cut across shows their length, not their width.
- [ ] **B** `volume`: the minerals are those before alteration, without cracks; it gives no direction of the crystals, and a simulation file
      (`raylith run`) cannot ask for it.
- [ ] **B** `scan`: never compared with a real scan. One energy stands for the whole spectrum of the tube; blur, noise, rings and `cupping` are drawn on
      the images, not computed from X-ray views, so that no streak leaves the heaviest grains (galena, zircon). The formulas marked
      `estimate` (`augite`, `biotite`, `chlorite`, `hornblende`...) and the glass are means: a real one can be lighter or darker.
- [ ] **C** `save_dive` in `ppl`, `xpl` or `rl` computes each slide anew: as long as so many images.
- [ ] **C** The saw of the page shows flat colours, not the slide in polarized light, and small cubes when seen close (`saw_points`).
- [ ] **C** A parent rock repeats itself in a fragment longer than its block: the real size stops at the border of the repeat.

At the very end, once the rest is done:

- [ ] **A** Score of a model against the truth: overlap by mineral (IoU), grains found (AP), error on grain sizes and
      on shares. Without it, users cannot compare two models.

Maps, each aligned with the images:

- [ ] **B** Limits of the maps inside the grains: contacts that are stained are in no map; haloes around zircon
      and holes of polishing neither; codes are read at the centre of the pixel, so that thin lamellae need small pixels.
- [ ] **C** Still in the code (rule 1 of `CONTRIBUTING.md`): number of octaves of the noises, profile that smooths thin lines at the
      size of a sample, margins of the searches. They act on how a result is computed, hardly on the result.
- [ ] **C** Linear light before the camera, and the whole spectrum of each pixel, for hyperspectral work.

## 5. Realism: minerals and grains

- [ ] **B** `quartz_mylonite`: no photograph to compare.
- [ ] **C** Foliation around hard grains (`placement.wrapped`): each grain counts as an ellipsoid that pushed the rock aside, without
      turning. No tails of small grains on its sides, no spiral, and little or no thinning of the layers between two grains that nearly touch.
      The rock moves in the plane of the image only.
- [ ] **C** Crosses of staurolite: their share changes with the rock (0.8 in Virginia, few in most places), so 0.3 is a middle (`twin.cross_chance`);
      sizes of the second crystal are an estimate (`twin.cross_size`). The two laws follow counts of real crystals. The original of 1956
      was not read, only its count as others cite it. How often three crystals group is a guess (`twin.third_chance`), and the third always
      lies in the plane of the two others. Only for `crystal` and `anhedral` grains, outside veins.
- [ ] **C** The cross of chiastolite follows the edges of the prism, and has no dark core apart from it.
- [ ] **C** Iddingsite has estimated indices and colours, and no shipped rock uses it.
- [ ] **C** The colour that drifts inside a crystal (`inside.color_drift`) is a tint set by eye: it follows no composition, and indices do not
      change with it.
- [ ] **B** `gabbro`: its green products lie between the feldspars in the photograph, and mostly in the pyroxenes here.
- [ ] **B** Zones of alteration (`damage.patches`): their products are a tint and a loss of colour between crossed polars, not minerals:
      the mineral map ignores them, `alteration_map()` shows them. They can follow the cracks and breaks of the whole rock (`along_cracks`), not
      its veins nor the small fractures of one grain.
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
- [ ] **C** Fragments of rock break across their crystals; real ones often break along them.
- [ ] **C** Folds bend a finished rock; no new mica grows along the fold axis.
- [ ] **C** Branches of a vein (`placement.branches`) are thinner copies of it that end squarely; a vein that misses the slide shows none.

## 6. Realism: light and camera

- [ ] **B** `photo.fit_thickness` needs about a hundred grains, a recipe close to the rock, and a minute. No slide of measured thickness was
      tried. Against the thickness set by hand for the compared photographs, it gives 24 um for 24 (`muscovite_schist`), 28, 32 and 33 for 30
      (`lithic_sandstone`, `basalt`, `foliated_gabbro`), 34 for 28 (`tholeiitic_basalt`), 25, 23 and 36 for 30 (`gabbro`, `charnockite`,
      `granite`: few grains), and fails on `dunite` (eight olivines in view). `examples/compare.py` keeps those set by hand.
- [ ] **C** Scratches show in reflected light only.

## Where we stand

Measured with `python examples/compare.py`. Tones: mean gap out of 255, 0 is perfect. Edges and grains:
simulated over real, 1 is perfect. Spectrum: mean gap in decibels, 0 is perfect; the two halves of one
photograph are 0.4 to 1.1 apart, two different rocks 0.6 to 4.8. One pair of views each, so read them as hints, not as proof.
The draw matters: over 12 draws of an earlier `charnockite`, tones between crossed polars went from 8 to 23. This rock is now cut
at 30 um for the comparison, against 26 before.

| Rock | Tones PPL | Tones XPL | Edges PPL | Edges XPL | Grains PPL | Grains XPL | Spectrum PPL | Spectrum XPL |
|---|---|---|---|---|---|---|---|---|
| `basalt` | 2.7 | 5.1 | 1.21 | 1.46 | 0.56 | 0.70 | 0.5 | 1.4 |
| `charnockite` | 11.1 | 13.7 | 0.85 | 0.69 | 1.43 | 0.60 | 1.4 | 1.9 |
| `dunite` | 6.1 | 24.8 | 0.91 | 0.88 | 0.92 | 1.07 | 1.4 | 1.0 |
| `foliated_gabbro` | 3.5 | 4.8 | 0.93 | 1.20 | 0.79 | 0.54 | 0.9 | 0.9 |
| `gabbro` | 5.3 | 9.0 | 1.25 | 0.99 | 0.64 | 1.56 | 0.8 | 1.4 |
| `granite` | 2.4 | 12.2 | 1.73 | 1.60 | 1.11 | 0.51 | 1.2 | 1.7 |
| `lithic_sandstone` | 6.9 | 7.8 | 1.31 | 1.52 | 0.43 | 1.00 | 1.3 | 1.4 |
| `muscovite_schist` | 2.8 | 13.7 | 1.12 | 0.86 | 0.64 | 1.00 | 1.7 | 1.2 |
| `sand` | 5.1 | 7.3 | 1.19 | 1.15 | 0.92 | 0.60 | 1.1 | 1.7 |
| `tholeiitic_basalt` | 7.9 | 7.3 | 1.01 | 1.43 | 1.00 | 0.86 | 2.2 | 2.4 |

## Order of work

1. The interface, then packages and automatic tests, so that others can try Raylith.
2. The blind test: only it can tell which defects matter.
3. Maps for each pixel and faster cuts, then the training proof.
4. The rest of the specification, then the details.
