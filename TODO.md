# Known imperfections

What still tells a simulated section from a real one, level by level. Seen by eye, by comparing with
the photographs in `references/`; run `python examples/compare.py` to see them.
Tick a line only after a new comparison.

Priority: **A** visible at first glance, **B** visible to a petrographer, **C** detail.

## 1. Minerals (`crystal.rs`)

- [x] **A** Pyroxene cracks form a grid that is too regular. Real ones are bundled, curved and stop at random.
- [x] **A** Pyroxene edges are fresh. Real ones are replaced by green or brown amphibole (uralite).
- [x] **B** Fine parallel lines (exsolution, parting) that streak real augite are missing.
- [x] **B** Plagioclase twins are too even. Real ones mix wide and thin lamellae, stop inside the
      crystal, and cross a second set (pericline).
- [ ] **B** Olivine lacks its serpentine veins with magnetite, and its iddingsite rims.
      Serpentine (lizardite) and strings of magnetite are in. Iddingsite is missing.
- [x] **C** Myrmekite forms continuous fringes; it should be isolated bulbs.
- [x] **B** Perthite lenses in potassic feldspar are too large, too numerous and too alike.
- [x] **B** Biotite is too often a neat rectangle, without bent or altered sheets.
- [x] **C** White mica flakes in plagioclase are all alike and spread like confetti.
- [x] **B** `gabbro` augite looks mottled and too yellow in plane-polarized light; the real one is greyer,
      with long streaks.

## 2. Grains and shapes (`rock.rs`)

- [ ] **B** `gabbro`: the largest plagioclases now share irregular boundaries and small tapered laths cut
      the augite, but some laths still end squarely.
- [x] **A** `charnockite` pyroxenes are too blocky. Real ones are ragged and enclose rounded quartz.
- [x] **B** Outlines show the same roughness everywhere; real ones alternate straight and jagged parts.
- [x] **B** Broken grains (`angular`) are a little too round and compact. Real sand also has splinters
      and hollow shapes.
- [x] **B** Rounded grains bite into each other in `sandstone`. They should touch at points, or be
      pressed together with sutured contacts.
      Done between all minerals: they are placed in turns and counted again after each one.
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

- [x] **B** Exposure, tint and thickness are set by hand for each photograph. They should be fitted.
      Done for exposure, tint and contrast (`raylith.photo.fit_camera`). Thickness is still set by hand.
- [x] **B** Simulated images were sharper than real ones: the blur of the lens is now fitted too.
- [x] **C** Highlights saturate more softly in a real camera.

## 6. Proof

- [x] **A** Resemblance is judged by eye only. Measure it: colours, grain sizes, edge density.
      Done (`raylith.photo.compare`), see the table below.
- [ ] **A** The blind test with petrographers has not been run. The kit is ready: `examples/blind_test.py`.
- [ ] **B** Ten real sections are compared. No real model yet for `marble`, `mica_schist`, `quartzite` and
      the clean `sandstone` (`lithic_sandstone` has one).
- [x] **A** `granite`: quartz lacked the dark cracks around it. Contacts are now crushed seams (`crushing`).
- [ ] **B** `granite`: brown alteration stays paler than in the real section; opaque grains are too many
      and too black.
- [ ] **B** `lithic_sandstone`: the clay between grains is too regular and too bright between crossed polars.
- [x] **B** `dunite`: olivine cracks were too even and too curved; the real ones are straight, gather in
      bundles and cross grain limits (`breaks` in a recipe). Real veins also branch; ours do not.
- [ ] **B** `muscovite_schist`: most sheets now wedge out, but the widest still end squarely.
- [ ] **B** Find a polished ore photograph with a free licence.

Measured with `python examples/compare.py`. Tones: mean gap out of 255, 0 is perfect. Edges and grains:
simulated over real, 1 is perfect. One pair of views each, so read them as hints, not as proof.
The draw matters: over 12 draws of `charnockite`, tones between crossed polars go from 8 to 23.

| Rock | Tones PPL | Tones XPL | Edges PPL | Edges XPL | Grains PPL | Grains XPL |
|---|---|---|---|---|---|---|
| `basalt` | 4.1 | 10.5 | 1.45 | 1.84 | 0.56 | 0.80 |
| `charnockite` | 13.1 | 15.9 | 1.20 | 0.71 | 1.31 | 0.59 |
| `dunite` | 5.7 | 18.3 | 0.95 | 0.85 | 0.92 | 0.66 |
| `foliated_gabbro` | 3.6 | 5.2 | 0.91 | 1.17 | 0.86 | 0.57 |
| `gabbro` | 5.4 | 11.1 | 1.52 | 1.41 | 0.64 | 0.72 |
| `granite` | 6.4 | 5.9 | 1.24 | 1.32 | 2.16 | 0.49 |
| `lithic_sandstone` | 4.7 | 7.8 | 2.03 | 1.95 | 0.41 | 0.81 |
| `muscovite_schist` | 2.1 | 10.3 | 1.02 | 0.95 | 0.64 | 1.17 |
| `sand` | 6.1 | 9.8 | 1.24 | 1.14 | 0.85 | 0.60 |
| `tholeiitic_basalt` | 7.8 | 7.5 | 1.00 | 1.40 | 1.00 | 0.79 |

## 7. Speed

- [ ] **B** A 700 x 700 cut of `sand` takes 12 s on 4 cores; most rocks take 2 to 10 s.
      `lithic_sandstone` is the slowest: its clay is made of hundreds of thousands of tiny grains.

## Order of work

1. The blind test: only it can tell which defects matter.
2. Speed, above all for fine-grained rocks.
3. Real photographs for the four rocks without a model, and of polished ore.
