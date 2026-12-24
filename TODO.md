# Known imperfections

What still tells a simulated section from a real one, level by level. Seen by eye, by comparing with
the photographs in `references/`; run `python examples/compare.py` to see them.
Tick a line only after a new comparison.

Priority: **A** visible at first glance, **B** visible to a petrographer, **C** detail.

## 1. Minerals (`crystal.rs`)

- [ ] **A** Pyroxene cracks form a grid that is too regular. Real ones are bundled, curved and stop at random.
      Better: families are now broken up by patches. In `charnockite` they are still paler and longer
      than the real ones.
- [x] **A** Pyroxene edges are fresh. Real ones are replaced by green or brown amphibole (uralite).
- [x] **B** Fine parallel lines (exsolution, parting) that streak real augite are missing.
- [x] **B** Plagioclase twins are too even. Real ones mix wide and thin lamellae, stop inside the
      crystal, and cross a second set (pericline).
- [ ] **B** Olivine lacks its serpentine veins with magnetite, and its iddingsite rims.
      Veins exist, but filled with chlorite: serpentine is not in the catalogue yet.
- [ ] **C** Myrmekite forms continuous fringes; it should be isolated bulbs.
- [ ] **B** Perthite lenses in potassic feldspar are too large, too numerous and too alike.
- [x] **B** Biotite is too often a neat rectangle, without bent or altered sheets.
- [ ] **C** White mica flakes in plagioclase are all alike and spread like confetti.

## 2. Grains and shapes (`rock.rs`)

- [ ] **A** Some plagioclase is still too rectangular. Neighbours that grow together should share
      irregular boundaries.
- [ ] **A** `charnockite` pyroxenes are too blocky. Real ones are ragged and enclose rounded quartz.
- [ ] **B** Outlines show the same roughness everywhere; real ones alternate straight and jagged parts.
- [ ] **B** Broken grains (`angular`) are a little too round and compact. Real sand also has splinters
      and hollow shapes.
- [ ] **B** Rounded grains bite into each other in `sandstone`. They should touch at points, or be
      pressed together with sutured contacts.
      Done between grains of one mineral. Grains of two minerals still bite.
- [ ] **C** Fragments of rock break across their crystals; real ones often break along them.

## 3. Rock textures (`rock.rs`, `section.rs`)

- [x] **A** `charnockite`: dark minerals lack their reaction rims (amphibole and biotite around
      pyroxene and oxides).
- [x] **A** `foliated_gabbro`: cracks are spread too evenly. In the real section they gather in dark
      bands, with crushed fine grains.
- [ ] **B** `charnockite`: small recrystallised quartz grains should line the large ones.
- [ ] **B** Colours of neighbouring pyroxenes vary too much between crossed polars. Real gabbros have
      fewer, larger crystals of nearly the same colour.
      `domain_um` gives neighbours one orientation; crystals are still smaller than the real ones.
- [x] **B** No veins that cut the whole section, as in the real gabbro.
- [x] **B** `foliated_gabbro` lies flat; the real foliation is tilted and undulates around large crystals.
- [x] **B** `sand`: fragments are of two kinds only. The real sand has many: green, nearly black, sheared.
- [ ] **C** Folds bend a finished rock; no new mica grows along the fold axis.

## 4. Light and preparation (`render.rs`)

- [x] **B** Clear grains in resin have an outline that is too thin and pale.
- [ ] **B** Resin is perfectly clean: no dust, no large flat bubbles. Air bubbles are plain rings,
      without their bright centre.
      Dust and flat bubbles are in; the bright centre is not.
- [x] **B** Between crossed polars, resin is neutral black; it is dark blue in the photographs.
- [ ] **B** Some grains vary in thickness at their edges, but the slide itself has no wedge and no
      scratches.
      The wedge is in. Scratches show in reflected light only, where resin does not fill them.
- [x] **C** Reflected light: no bireflectance, no scratches, no internal reflections.

## 5. Camera

- [ ] **B** Exposure, tint and thickness are set by hand for each photograph. They should be fitted.
- [x] **C** Highlights saturate more softly in a real camera.

## 6. Proof

- [ ] **A** Resemblance is judged by eye only. Measure it: colours, grain sizes, edge density.
- [ ] **A** The blind test with petrographers has not been run.
- [ ] **B** Only five real sections have been compared. No real model yet for `basalt`, `dunite`,
      `granite`, `marble`, `mica_schist`, `quartzite` and `sandstone`.
- [ ] **B** Find a polished ore photograph with a free licence.

## 7. Speed

- [ ] **B** A 700 x 700 cut of `sand` takes 12 s on 4 cores; most rocks take 2 to 10 s.

## Order of work

1. Pyroxenes: cracks, altered edges, colours (used by five recipes).
2. Reaction rims, which also serve the altered edges.
3. Crack bands and veins.
4. Plagioclase shapes and twins.
5. Measured comparison, then the blind test.
