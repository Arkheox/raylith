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

- [x] **B** Exposure, tint and thickness are set by hand for each photograph. They should be fitted.
      Done for exposure, tint and contrast (`raylith.photo.fit_camera`). Thickness is still set by hand.
- [x] **C** Highlights saturate more softly in a real camera.

## 6. Proof

- [x] **A** Resemblance is judged by eye only. Measure it: colours, grain sizes, edge density.
      Done (`raylith.photo.compare`), see the table below.
- [ ] **A** The blind test with petrographers has not been run. The kit is ready: `examples/blind_test.py`.
- [ ] **B** Eight real sections are compared. No real model yet for `basalt`, `marble`, `mica_schist`,
      `quartzite` and `sandstone`.
- [ ] **A** `granite`: edges are too many, and quartz lacks the dark cracks around it.
- [ ] **B** `dunite`: olivine cracks are too even; the real ones are denser, finer and cross grain limits.
- [ ] **B** `muscovite_schist`: mica ends are too bristly, and sheets too straight.
- [ ] **B** Find a polished ore photograph with a free licence.

Measured with `python examples/compare.py`. Tones: mean gap out of 255, 0 is perfect. Edges and grains:
simulated over real, 1 is perfect. One pair of views each, so read them as hints, not as proof.

| Rock | Tones PPL | Tones XPL | Edges PPL | Edges XPL | Grains PPL | Grains XPL |
|---|---|---|---|---|---|---|
| `charnockite` | 15.8 | 21.0 | 1.93 | 1.03 | 1.20 | 0.68 |
| `dunite` | 10.3 | 18.4 | 1.05 | 1.29 | 0.42 | 0.89 |
| `foliated_gabbro` | 5.6 | 4.7 | 0.95 | 1.43 | 0.93 | 0.43 |
| `gabbro` | 3.5 | 8.8 | 2.53 | 1.80 | 0.44 | 0.61 |
| `granite` | 6.5 | 17.9 | 1.03 | 2.15 | 3.00 | 0.81 |
| `muscovite_schist` | 2.4 | 9.5 | 1.61 | 0.89 | 0.36 | 0.93 |
| `sand` | 7.9 | 16.0 | 1.31 | 1.10 | 0.77 | 0.53 |
| `tholeiitic_basalt` | 8.5 | 5.4 | 1.06 | 1.16 | 1.00 | 1.00 |

## 7. Speed

- [ ] **B** A 700 x 700 cut of `sand` takes 12 s on 4 cores; most rocks take 2 to 10 s.

## Order of work

1. `gabbro` and `granite`: fewer, larger crystals and fewer fine edges.
2. `charnockite`: darker, denser pyroxene cracks, enclosed quartz.
3. `dunite`: crack network of olivine.
4. The blind test.
