# Real photographs

**Everything in this folder is a photograph of a real thin section.** Simulated images are in
`docs/images/`. The two are never mixed.

These are the models that Raylith tries to match. They are not covered by the Apache licence of the
code: they keep their own licence, and their authors must be cited.

| Folder | Section | Source | Licence |
|---|---|---|---|
| `charnockite/` | Charnockite-2: `ppl`, and `xpl1`, `xpl3`, `xpl5`, `xpl7` at different angles | [RAMS] | CC BY 4.0 |
| `dunite/` | Dunite-3: `ppl`, and `xpl` at one angle | [RAMS] | CC BY 4.0 |
| `granite/` | Granite-1, same views | [RAMS] | CC BY 4.0 |
| `muscovite_schist/` | Muscovite-Schist-2, same views | [RAMS] | CC BY 4.0 |
| `tholeiitic_basalt/` | Tholeiitic-Basalt-2, same views | [RAMS] | CC BY 4.0 |
| `gabbro/` | 345-U1415I-3R-4, thin section 18 | [IODP 345] | CC BY 4.0 |
| `foliated_gabbro/` | 345-U1415I-4R-2, thin section 20 | [IODP 345] | CC BY 4.0 |
| `basalt/` | 367-U1500B-67R-3, thin section 27 | [IODP 367] | CC BY 4.0 |
| `lithic_sandstone/` | 367-U1499B-34R-2, thin section 8 | [IODP 367] | CC BY 4.0 |
| `sand/` | 345-U1415I-3R-3, thin section 17: loose sand set in resin | [IODP 345] | CC BY 4.0 |

Changes made: central 900 x 900 crop (RAMS) or 700 x 700 crop (IODP), saved again as JPEG.

The scale of the RAMS photographs is not given by their authors: 3 um per pixel is a guess.
The scale of the IODP crops is estimated from the size of the glass slide: about 17 um per pixel for
expedition 345, 8 um for expedition 367.
The `ppl` and `xpl` photographs of one IODP section are not perfectly aligned.

The polished ore used to tune `sulfide_ore` is not here: its licence does not allow it yet.

[RAMS]: https://zenodo.org/records/21704195 "Zhu, J. and Yang, J., Registered Angular Mineral Segmentation Dataset"
[IODP 345]: https://zenodo.org/records/15556047 "Gillis, K. M., Snow, J. E., Klaus, A. et al., IODP Expedition 345 Thin section images"
[IODP 367]: https://zenodo.org/records/14179502 "Larsen, H. C., Sun, Z., Stock, J. M., Jian, Z. et al., IODP Expedition 367 Thin section images"
