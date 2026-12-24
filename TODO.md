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

- [ ] **A** Some plagioclase is still too rectangular. Neighbours that grow together should share
      irregular boundaries.
- [x] **A** `charnockite` pyroxenes are too blocky. Real ones are ragged and enclose rounded quartz.
- [x] **B** Outlines show the same roughness everywhere; real ones alternate straight and jagged parts.
- [x] **B** Broken grains (`angular`) are a little too round and compact. Real sand also has splinters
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
- [ ] **A** `granite`: quartz lacks the dark cracks around it. Brown alteration now gathers in patches and
      along contacts, but stays paler than in the real section.
- [x] **B** `dunite`: olivine cracks were too even and too curved; the real ones are straight, gather in
      bundles and cross grain limits (`breaks` in a recipe). Real veins also branch; ours do not.
- [ ] **B** `muscovite_schist`: sheets are now shorter and thinner at their ends, but many still end bluntly.
- [ ] **B** Find a polished ore photograph with a free licence.

Measured with `python examples/compare.py`. Tones: mean gap out of 255, 0 is perfect. Edges and grains:
simulated over real, 1 is perfect. One pair of views each, so read them as hints, not as proof.

| Rock | Tones PPL | Tones XPL | Edges PPL | Edges XPL | Grains PPL | Grains XPL |
|---|---|---|---|---|---|---|
| `charnockite` | 11.7 | 6.9 | 2.61 | 1.11 | 0.77 | 0.78 |
| `dunite` | 7.5 | 18.4 | 1.13 | 1.14 | 0.58 | 0.62 |
| `foliated_gabbro` | 4.4 | 5.6 | 0.97 | 1.37 | 0.57 | 0.39 |
| `gabbro` | 3.9 | 11.7 | 2.10 | 1.27 | 0.56 | 0.89 |
| `granite` | 6.7 | 14.1 | 1.91 | 1.78 | 2.37 | 0.78 |
| `muscovite_schist` | 2.5 | 10.7 | 1.66 | 0.98 | 0.27 | 0.83 |
| `sand` | 7.4 | 16.8 | 1.41 | 1.16 | 0.77 | 0.47 |
| `tholeiitic_basalt` | 7.9 | 5.3 | 1.08 | 1.16 | 0.93 | 1.00 |

## 7. Speed

- [ ] **B** A 700 x 700 cut of `sand` takes 12 s on 4 cores; most rocks take 2 to 10 s.

## Order of work

1. The blind test: only it can tell which defects matter.
2. `granite`: dark cracks around quartz.
3. `gabbro`: plagioclase that shares irregular boundaries.
4. Real photographs for the five rocks without a model.
