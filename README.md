# Raylith

Virtual petrographic microscope: physically based simulation of rock thin sections.
Rust core, Python API, runs on CPU without a display.

![Michel-Levy chart computed by Raylith](docs/images/michel_levy.png)

**Status: early development.** Raylith computes the optics of a **single crystal**. It does not build rocks yet.

## What works

- **29 minerals** with sourced optical data ([catalogue](catalog/README.md)), including solid solutions for plagioclase, olivine and orthopyroxene.
- **Any crystal orientation**: indices, birefringence and vibration directions from the index ellipsoid.
- **Microscope**: plane- and cross-polarized light, rotating stage, uncrossed analyzer, accessory plate.
- **Colour**: 81 wavelengths, CIE 1931 observer, D65 light, sRGB output. Reflected-light colour of 8 ore minerals.

| Rotating stage, crossed polars, 30 um | Ores in reflected light |
|---|---|
| ![](docs/images/rotating_stage.png) | ![](docs/images/ores_reflected.png) |

## Use it

Needs Rust 1.85+ and Python 3.10+.

```bash
pip install -e ".[dev]"
python examples/phase1.py
```

```python
import raylith

catalog = raylith.Catalog()
catalog.indices("olivine", composition=0.85)          # principal indices of Fo85
catalog.colors("quartz", (0, 90, 0), [0, 15, 30, 45])  # sRGB at four stage angles
```

## Known limits

- Pleochroism: only a grey estimate for biotite. Other coloured minerals are colourless for now.
- Dispersion of the indices: quartz and calcite only.
- Very saturated interference colours fall outside sRGB and are clipped, which shows as sharp edges on the chart.
- Euler angles turn the optical axes X, Y, Z, not yet the crystal axes a, b, c.
- No relief, Becke lines, cleavage, twinning, conoscopy or surface reflections.

## Roadmap

1. Single-crystal optics: **done**
2. Polycrystalline rocks and 30 um sections, computed grain by grain without meshes
3. Configuration files and dataset export
4. Microstructures and instrument realism

## Tests

```bash
cargo test -p raylith-core
python -m pytest tests
```

Licensed under [Apache-2.0](LICENSE). An ArkheOx project.
