# Mineral catalogue

Every number carries its origin:

| Tag | Meaning |
|---|---|
| `hom` | Published value, *Handbook of Mineralogy* |
| `hom_midpoint` | Middle of the range published in the *Handbook of Mineralogy* |
| `hom_low` | Lowest value of the published range, taken as the magnesium-rich end (orthopyroxene) |
| `hom_interpolated` | Straight line between two published ends |
| `ghosh1999` | Measured dispersion formula (quartz, calcite) |
| `spec` | Value from the project specification, checked to lie inside the Handbook range |
| `textbook` | Usual value of textbooks, not read from a sheet (cells of quartz, calcite and olivine) |
| `derived` | Computed from the other values of the entry |
| `quality: estimate` | Not a measurement; to be replaced |

`reported` keeps the published range. `todo` lists what is still missing for a mineral.

**Chemistry.** `chemistry` holds an ideal formula, or a mean one marked `quality: estimate`. The density is not copied: it follows from the
formula, the number of formulas in the cell and the cell, and `tests/test_scan.py` compares it with textbooks. Only the ends of solid solutions and
iddingsite, which has no cell, give a density (`textbook`).

**Beta and 2V.** With three-decimal indices, an error of 0.001 on beta moves 2V by many degrees. The catalogue
therefore keeps the measured 2V and derives beta from alpha, gamma and 2V. When that moves beta outside the published
value, the entry says by how much (`beta_tolerance`): olivine end-members, enstatite, andalusite, antigorite.
The olivine values were read through search extracts of the sheets, all others from the sheets themselves.

**Corrected against the specification**

| Mineral | Specification | Catalogue |
|---|---|---|
| Tourmaline, omega / epsilon | 1.655 / 1.630 | 1.6655 / 1.6425 (both were outside the published ranges) |
| Garnet (almandine), n | 1.790 | 1.830 |
| Biotite, beta | 1.630 | 1.6343 (2V was 34, published 0-25) |
| Hornblende, alpha / gamma | 1.650 / 1.673 | 1.640 / 1.666 (measured magnesio-hornblende) |
| Orthopyroxene En70, alpha / gamma | 1.678 / 1.692 | 1.6847 / 1.6963 |
| Olivine Fo85, alpha / gamma | 1.654 / 1.689 | 1.6638 / 1.7014 (linear model of the specification) |

**Angles.** Signed as in the Handbook. For `Z_to_c` and `Y_to_c`, negative lies in the obtuse angle beta; for
`X_to_a`, positive lies in the obtuse angle beta. A pair of numbers is a published range.

**Crystals.** The `crystal` section of a mineral says what the microscope shows besides the indices: position of the
optical axes, faces, cleavages, twins, fractures, strain. A mineral without it gets a plain crystal without cleavage.
`hardness` (Mohs) says how much polishing scratches it. The keys are explained in `crates/raylith-core/src/crystal.rs`.

`cell` gives the unit cell (a, b, c in angstroms, then the angles). `fabrics.yml` holds the published orientations of crystals.

`settings.yml` holds the settings of the engine, which belong to no mineral.

**Known gaps**

- Spectral absorption: colours are described in words only. Biotite has a rough estimate from the specification.
- Optical orientation: partial for microcline, epidote and kyanite.
- Dispersion of the indices, except quartz and calcite. `penninite`, the chlorite with "Berlin blue"
  colours, has a dispersion set to give them: an estimate, not a measurement.
- Iron-rich orthopyroxene (below En70): the ferrosilite sheet prints a negative sign that its own highest indices contradict.
- Cleavage of olivine and calcite.

Handbook sheets are copyrighted: cite them, never commit them.

The entry `usual` is not a mineral: it gives what the others do not say, such as how fractured a crystal is. It can be
changed like any entry, in a catalogue or under `minerals:` in a recipe.
