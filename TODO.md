# What is missing

Only what remains to be done; what is finished is in the git history.
Defects are seen by comparing with the photographs in `references/` (`python examples/compare.py`).

Priority: **A** blocks the goal, **B** visible to a petrographer or needed by users, **C** detail.

## Urgent: before the repository is made public

- [ ] **A** Condition of the public release: compare every rock with one or more real thin sections, in plain and in crossed polarized
      light. The 16 rocks that come with Raylith, those of `examples/twenty_rocks` and `examples/oolitic_limestone.yml`. For each one, write down
      the photographs used, what differs, and what was corrected. Most were judged by eye or from descriptions only.
      - How: the same scale side by side (`examples/side_by_side.py`), then what can be measured on both: shares of the minerals, sizes of the
        grains, colours (`examples/compare.py`). Several photographs for a rock, since one sample is not a type. Then have a petrographer read them.
      - Already here, in `references/`: granite, dunite, gabbro, foliated gabbro, two basalts, charnockite, muscovite schist, lithic sandstone, sand.
      - Where to look for the others: the rest of RAMS (Zenodo 21704195, CC BY 4.0, the scale is not given); the thin section images of the IODP
        expeditions on Zenodo (licence on each page); the Nanjing University Rock Thin Section Dataset (ScienceDB, doi 10.11922/sciencedb.j00001.00097: about a hundred
        rocks named by their authors, licence to check); the mafic rocks of the USGS (ScienceBase, doi 10.5066/P1SUMMMI, public domain);
        Wikimedia Commons, where each image has its own licence.
      - Catalogues to look at on line, never to copy from (their terms were read on 29 December 2026):
        [Alex Strekeisen](https://www.alexstrekeisen.it/english/index.php), plutonic, volcanic, metamorphic and sedimentary rocks, written
        permission needed for any use; [MINTS](https://mints.uwc.ac.za/), minerals in both lights, personal use or teaching, with the source;
        [Virtual Microscope](https://virtualmicroscope.org/teaching-resources/manual-of-minerals/minerals), minerals and samples, CC BY-NC-SA 2.0
        but for what belongs to others.
      - Only photographs whose licence allows it go in `references/`, with their author. The others serve to compare on one's own computer:
        never in the repository, nor on a plate that is published.
      - Done on 1 January 2027: every rock was compared with at least one whole real section, by eye (`docs/registre-mineraux.md`, in French). Seven
        of them with a single section in plain light only. Not done: several sections for each, measures on both, a petrographer.
      - Defects left: cracks of the dunite too long and straight; beds of the siltstone and of the rhyolite too regular; feldspars of the arkose
        too pale; laminated shells and sea lilies of the limestone.

- [ ] **A** Minerals one by one: `docs/registre-mineraux.md` (in French) holds each finding with its source, the verdict, the order
      of the corrections and the leads that gave nothing. 13 minerals are right, 13 to touch up (30 December 2026); the 8 that were wrong are corrected.
      The next one is written at its top. `scripts/mineral_plate.py` draws them all. No petrographer has read it.

## Urgent: ease of use

- [ ] **A** `raylith studio`, first version on `dev` (30 December 2026), not yet tried by its author on an ordinary computer; the screen may
      still change. Done: one sheet for each key of the Rock screen (`python/raylith/studio/keys.json`,
      French and English, checked against the engine), the server on this computer only, the welcome window, the Rock screen and the Series
      screen (rocks ticked, sections computed in the folder of the studio, stop and go on, contact sheet). Missing or known limits:
      - clear names of images (the series keeps those of the engine: `granite_0_000000_1.jpg`); a stop waits for the section under way;
      - while one sets a rock, the page shows a working image (one ray per pixel, about three times faster); saving and the Series
        compute full quality, the same pixels as the terminal (checked by a test). The working image of fine-grained rocks is
        a little grainier in crossed polars; a newer setting stops the calculation under way at once;
      - while a Series runs, it takes every core: the Rock screen waits much longer for its images;
      - added on 30 December, not yet tried by a person: a guided tour at the first opening (four bubbles, help button to see it again),
        "Save the image" apart from saving the rock, plain words beside numbers with no unit, large text, one card per section of a
        Series with its state. Still to do: the tour does not show the Series screen; the words are the same four for every key, whatever
        it means; in large text, long names of minerals may still be cut;
      - messages of the engine are in English: the page turns the usual ones into the language chosen, and says only "value refused" for
        the others, with the place;
      - the settings of the engine (`catalog/settings.yml`) and the long keys (stretch, replacement, lattice, fragments, the layers of the
        gneiss, the small crystals held inside, the fibres and chambers of the limestones) have no sheet and no control yet: they stay in the recipe as they are, and the
        panel names them as set in the YAML for now;
      - grain under the mouse (the mineral only), measures, 3D: later. Light and dark themes are there, after the computer the first time;
      - tried in a real browser only through `scripts/studio_pictures.py` (Chrome on GitHub), not by a person.
- [ ] **A** An installer for Windows to double-click, with an icon and no Python to see, for people who know nothing of code (a teacher
      who never programmed). Not built yet. The researcher keeps `pip install`.
- [ ] **A** Installation by `pip install raylith` alone: engine already compiled, catalogue, rocks and pages of the studio inside, no Rust
      needed. To check on a clean Windows, macOS and Linux before publishing.
- [ ] **C** Show the progress in AI applications too: the server for agents (`raylith mcp`) still answers only when a tool has finished.
- [ ] **C** `raylith.show_progress` cannot cancel a calculation from Python yet; Ctrl+C in a terminal does. The studio will need it.
- [ ] **C** Progress on Windows is written for its terminals but was seen on Linux only.

## 1. Proof

- [ ] **A** Run the blind test with petrographers. The kit is ready: `examples/blind_test.py`.
- [ ] **A** Show that Raylith helps a model: train on simulated sections, then measure on real ones,
      with and without them.
- [ ] **B** Find real photographs with a free licence for `marble`, `quartzite`, `mica_schist`, the clean
      `sandstone` and a polished ore. These five have no published model.

## 2. Installation and use

- [ ] **A** Publish the packages on PyPI, once the urgent points above are done. They are built and tested for Linux, Windows and macOS.
- [ ] **B** Speed: on 4 cores, a 300 x 300 cut at 2.5 um takes 0.3 to 1.5 s for most rocks, 1.3 to 2.2 s for
      `lithic_sandstone` and `sand`. A third of a `sand` goes to placing its crystals, on one core; sharing that work between cores was
      tried and is slower. The irregular outlines cost the most in the rest: going much faster needs another method.
- [ ] **C** Only the visible part of the fragments has its parent rock built: `precision.fragment_crystals` and
      `fragment_room` set how much. Small values can show the same crystals in two fragments.
- [ ] **C** The guide (`docs/guide.md`) shows each setting alone, on small rocks, in English only. Of the 467 settings of the engine it shows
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

Shares of the minerals:

- [ ] **C** A small image of a coarse rock holds a few large crystals, or none: its shares are those of the recipe on average only, as in
      nature. Branches of a vein (`placement.branches`) come on top of the share asked.
- [ ] **C** `mineral_map` gives each pixel to the grain that fills most of the thickness: grains thinner than the slide count for a little
      less than their volume. In `tholeiitic_basalt`, magnetite of 20 um: 2.7 % seen, 3.0 % in the slide, as asked. Under a real microscope, an
      opaque grain hides what is above and below, and looks larger than it is.

Limits of `raylith.measure`:

- [ ] **B** `size_distribution`: "blocks" takes grains turned at random and all of one shape; a foliated rock, or laths of several shapes,
      moves the result, and the errors do not say it. The smallest class of all is the least sure: 5 to 25 % away on known balls. The shape must be known: the rock has it (`true_grains`), a real section does not.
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
- [ ] **B** `examples/twenty_rocks`: the shares are usual values chosen inside the limits of each name, and the textures were judged by eye:
      no photograph of these rocks was followed, and no petrographer has read them.
- [ ] **B** Layers of a gneiss (`foliation.layers`): they sort the minerals, and all share one mosaic: grains are not finer in the dark
      layers, and minerals of the mosaic follow only while enough of each is left. A real gneiss has layers over 5 mm thick; those of
      `examples/twenty_rocks/gneiss.yml` are thinner, so that a slide shows several. Around the slide, crystals keep to their layers too.
- [ ] **B** Coated grains and shells (`inside.fibres`, `growth_um`, `core`, `chambers`): one ellipsoid each, whole, with regular layers. Two
      thin shells sometimes cross. No broken shells, no two valves together, no layers that change of thickness on one side, no ooid around
      a grain of quartz or a piece of shell. The spiral has a constant step. What fills the chambers counts as the fossil in the maps, and
      these grains have no orientation there, as every `aggregate_um`. Drawn from descriptions, by eye: no photograph was followed.
- [ ] **B** Limestones: no corals, echinoderms, bryozoans nor algae, and no dolomite in the catalogue. The mud is paler than in most
      real sections.
- [ ] **B** The catalogue has no sanidine and no clay. `rhyolite` and `trachyte` change the faces of `orthoclase`, `siltstone` and `arkose` copy the
      `brown_clay` of `lithic_sandstone`.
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
      tried. On 12 simulated ones, three rocks of small grains fell 0 to 4 um away, a `gabbro` of
      large grains 1 to 13; the truth was within `error_um` for 8 of 12. Against the thickness set by hand for the compared photographs, it
      gives 24 um for 24 (`muscovite_schist`), 25, 32 and 33 for 30 (`lithic_sandstone`, `basalt`, `foliated_gabbro`), 34 for 28 (`tholeiitic_basalt`), 25, 23 and 36 for 30 (`gabbro`, `charnockite`,
      `granite`: few grains), and fails on `dunite` (eight olivines in view). `examples/compare.py` keeps those set by hand.
- [ ] **C** `photo.fit_camera`: with few grains in view, the contrast follows those that the photograph happens to hold. In a rock with
      almost no colour, and a noisy photograph, contrast and noise are taken for each other. `most_blur_px` stops the blur at 0.9 pixel unless you ask for
      more. The darkening of the corners is not looked for: give `vignetting`.
- [ ] **C** Scratches show in reflected light only.

## Where we stand

Measured with `python examples/compare.py`. Tones: mean gap out of 255, 0 is perfect. Edges and grains:
simulated over real, 1 is perfect. Spectrum: mean gap in decibels, 0 is perfect; the two halves of one
photograph are 0.4 to 1.1 apart, two different rocks 0.6 to 4.8. One pair of views each, so read them as hints, not as proof.
The draw matters: over 12 draws of an earlier `charnockite`, tones between crossed polars went from 8 to 23. This rock is now cut
at 30 um for the comparison, against 26 before.

| Rock | Tones PPL | Tones XPL | Edges PPL | Edges XPL | Grains PPL | Grains XPL | Spectrum PPL | Spectrum XPL |
|---|---|---|---|---|---|---|---|---|
| `basalt` | 3.4 | 4.8 | 1.28 | 1.32 | 0.56 | 0.80 | 0.5 | 0.8 |
| `charnockite` | 10.3 | 13.2 | 0.86 | 0.68 | 1.43 | 0.62 | 1.4 | 2.0 |
| `dunite` | 6.6 | 25.2 | 1.02 | 0.86 | 0.75 | 1.06 | 1.0 | 1.1 |
| `foliated_gabbro` | 2.0 | 5.7 | 0.92 | 1.15 | 0.93 | 0.57 | 0.7 | 0.9 |
| `gabbro` | 6.0 | 9.4 | 1.13 | 0.95 | 0.68 | 1.56 | 0.8 | 1.4 |
| `granite` | 2.5 | 11.4 | 1.70 | 1.61 | 1.11 | 0.51 | 1.1 | 1.6 |
| `lithic_sandstone` | 6.2 | 7.8 | 0.84 | 1.25 | 0.46 | 1.06 | 0.9 | 0.8 |
| `muscovite_schist` | 1.9 | 13.8 | 1.15 | 0.86 | 0.64 | 1.00 | 2.0 | 0.8 |
| `sand` | 4.9 | 8.8 | 1.13 | 1.15 | 0.92 | 0.53 | 0.9 | 1.1 |
| `tholeiitic_basalt` | 8.0 | 7.7 | 1.02 | 1.44 | 1.07 | 0.86 | 2.3 | 2.5 |

## Order of work

1. The interface, then packages and automatic tests, so that others can try Raylith.
2. The blind test: only it can tell which defects matter.
3. Maps for each pixel and faster cuts, then the training proof.
4. The rest of the specification, then the details.
