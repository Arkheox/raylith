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

- [ ] **A** Settle the names used in Python, on the command line and in the files, before anything is published:
      proposal in [`docs/interface.md`](docs/interface.md).
- [ ] **A** Ready-made packages for Linux, Windows and macOS, so that `pip install raylith` needs no Rust.
- [ ] **A** Automatic tests on each change; none run on GitHub yet.
- [ ] **B** Speed: most 700 x 700 cuts take 2 to 10 s on 4 cores, `sand` 12 s, and fine-grained rocks such as
      `lithic_sandstone` more. Large datasets need better.
- [ ] **B** A user guide: every setting of a recipe, with an image of its effect.
- [ ] **C** A published schema of the recipes, so that editors can check them while typing.

## 3. Asked by the specification, not done

- [ ] **B** Maps for each pixel: birefringence, crystal orientation, extinction angle, thickness, grain
      boundaries and distance to them. Only minerals, grains and particles are given today.
- [ ] **B** Statistics of a section: measured proportions and grain sizes.
- [ ] **B** A whole simulation in one file (rock, microscope, angles, outputs); a recipe describes the rock only.
- [ ] **B** 16-bit images; HDF5 and Zarr output. Video of the turning stage and Parquet are less urgent.
- [ ] **B** Conoscopy (interference figures).
- [ ] **B** Anomalous colours of chlorite (Berlin blue): dispersion is known for quartz and calcite only.
- [ ] **B** Crystal orientations chosen by the user or drawn from a measured fabric; only `alignment` exists.
- [ ] **B** Mylonite: large worn crystals between ribbons of quartz.
- [ ] **C** Chiastolite cross in andalusite, crossed twins of staurolite.
- [ ] **C** Choice of the lamp (halogen, D65), quartz wedge, numerical aperture of the lens.

## 4. Realism: minerals and grains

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

## 5. Realism: light and camera

- [ ] **B** Thickness is set by hand for each photograph; it should be fitted like the camera.
- [ ] **C** Air bubbles lack their bright centre.
- [ ] **C** Scratches show in reflected light only.

## Where we stand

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

## Order of work

1. The interface, then packages and automatic tests, so that others can try Raylith.
2. The blind test: only it can tell which defects matter.
3. Maps for each pixel and faster cuts, then the training proof.
4. The rest of the specification, then the details.
