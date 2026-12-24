# Architecture

## The goal

Raylith makes **artificial thin sections that a petrographer could take for real ones**.
Physics first: colours, extinction and relief are computed, never painted. Then the flaws that make
a real section look real: cracks, strain, twins, zoning, alteration, uneven grinding, camera noise.
A feature is worth adding when it brings the image closer to what the eyepiece shows.

The test that decides is a blind one: petrographers sorting real and simulated images. It has not
been run yet.

## From recipe to image

| Step | File | What it does |
|---|---|---|
| Catalogue | `catalog.rs` | Sourced optical data of the minerals |
| Crystal | `crystal.rs` | Faces, cleavages, twins, position of the optical axes |
| Rock | `rock.rs` | Builds the grains in 3D from a recipe (`rocks/*.yml`) |
| Section | `section.rs` | Follows the light through 30 um: which grains, how thick, which cracks |
| Maps | `maps.rs` | What is known exactly at each pixel |
| Measure | `measure.rs` | Grains, sizes, preferred orientation, contacts |
| Fabric | `fabric.rs` | Layers, foliation and cracks: directions and lengths |
| Render | `render.rs` | Polarizers, spectrum, relief, camera |
| Settings | `catalog/settings.yml`, `src/settings.rs` | Every tunable number of the engine |
| Simulation | `python/raylith/simulation.py` | Many labelled sections from one file |
| Files | `python/raylith/files.py` | Images, maps and tables, in a folder, HDF5 or Zarr |
| Command line | `python/raylith/cli.py` | The `raylith` command |

`microscope.rs` is the slow reference for a single crystal; it also makes the interference figures. The fast renderer is tested against it.

## Decision: grains are formulas, not meshes

*December 2026. Closes the "VTK go/no-go" question of the specification.*

For each point the engine asks one question: which grain is here? A formula answers it.

- **Interlocking grains**: Laguerre (weighted Voronoi) cells with wavy boundaries.
- **Crystals**: a set of planes, cut out by the crystals that grew before them.
- **Worn grains**: bumpy ellipsoids.

There are no gaps or overlaps between grains by construction, nothing to repair, and installing
Raylith needs no geometry library.

**VTK is not used and will not be.** It weighs more than 80 MB and brings nothing the formulas lack.

**If meshes are needed one day, they will go through [`manifold3d`](https://crates.io/crates/manifold3d)**,
as an optional feature that is off by default. Two cases would justify it: importing a grain scanned
in 3D, and exporting a rock to other software. The engine itself stays free of meshes.

## How realism is improved

Take a photograph of a real section, write a recipe for the same rock, and compare them side by side.
Each visible difference becomes a change in the engine, not a retouch of the image.
The photographs are in `references/`, and the differences that remain in [`TODO.md`](../TODO.md).
Compared so far, by eye and by measure: ten rocks, listed with their sources in
[`references/`](../references/README.md).

## What is measured, what is estimated

- **Measured**: refractive indices, optic angles, reflectance (see the [catalogue](../catalog/README.md)).
- **Derived from published angles**: crystal faces, cleavages, position of the optical axes.
- **Estimated**, and marked as such in the code or the catalogue: colours of pleochroic minerals,
  plagioclase axes as a function of composition, epidote axes, and every texture setting (crack
  density, strain, alteration, roughness).

## Known gaps

- Light travels straight: no refraction at slanted boundaries, no light cone, no conoscopy.
- Dispersion of birefringence is known for quartz and calcite only.
- Crystal outlines keep the same waviness through the 30 um; only their overall slope changes.
- Fragments cannot hold fragments, and leave out the folds, stains and cracks of their parent rock.
- Loose grains stop being added when no free place is found: past about 45 % of the section, the
  recipe may not reach its proportions.
- Folds bend a finished rock: they do not make new minerals grow along the fold axis.
