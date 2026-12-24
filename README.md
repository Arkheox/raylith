# Raylith

Virtual petrographic microscope: physically based simulation of rock thin sections, with pixel-level ground truth.
Planned as a Rust core with a Python API, running on CPU without a display.

**Status: early development.** Only the mineral catalogue exists so far (13 of 29 planned minerals). There is no simulation code yet.

- [`catalog/mineral_catalog.yml`](catalog/mineral_catalog.yml): optical data. See [`catalog/README.md`](catalog/README.md) for sources and conventions.
- `python -m pytest tests` (needs `pytest` and `pyyaml`): consistency checks on the catalogue.

Licensed under [Apache-2.0](LICENSE). An ArkheOx project.
