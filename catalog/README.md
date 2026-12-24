# Mineral catalogue

Every number carries its origin:

| Tag | Meaning |
|---|---|
| `hom` | Published value, *Handbook of Mineralogy* |
| `hom_midpoint` | Middle of the range published in the *Handbook of Mineralogy* |
| `ghosh1999` | Measured dispersion formula (quartz, calcite) |
| `spec` | Value from the project specification, checked to lie inside the Handbook range |
| `derived` | Computed from the other values of the entry |
| `quality: estimate` | Not a measurement; to be replaced |

`reported` keeps the published range. `todo` lists what is still missing for a mineral.

**Beta and 2V.** With three-decimal indices, an error of 0.001 on beta moves 2V by many degrees. The catalogue
therefore keeps the measured 2V and derives beta from alpha, gamma and 2V. For the olivine end-members this moves
beta by up to 0.0012 from the published value. Forsterite, fayalite: read through search extracts of the sheets.

**Corrected against the specification:** biotite beta (1.630 to 1.6343, 2V was too large) and tourmaline
(1.655 / 1.630 to 1.6655 / 1.6425, both indices were outside the published ranges).

**Angles** such as `Z_to_c` use the Handbook sign convention: negative values lie in the obtuse angle beta.

**Known gaps:** no spectral absorption, optical orientation missing for plagioclase, dispersion known only for quartz and calcite.

**Not yet included:** orthoclase, microcline, orthopyroxene, hornblende, garnet, kyanite, sillimanite, andalusite,
staurolite, chlorite, apatite, magnetite, ilmenite, chalcopyrite, galena, sphalerite.

Handbook sheets are copyrighted: cite them, never commit them.
