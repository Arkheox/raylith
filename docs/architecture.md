# Architecture

## The goal

Raylith makes **artificial thin sections that a petrographer could take for real ones**.
Physics first: colours, extinction and relief are computed, never painted. Then the flaws that make
a real section look real: cracks, strain, twins, zoning, alteration, uneven grinding, camera noise.
A feature is worth adding when it brings the image closer to what the eyepiece shows.

The test that decides is a blind one: petrographers sorting real and simulated images. It has not
been run yet.

## From recipe to image

![Recipe, rock in 3D, slice, light, camera; and the layers of the software](images/plates/architecture.webp)

| Step | File | What it does |
|---|---|---|
| Catalogue | `catalog.rs` | Sourced optical data of the minerals |
| Crystal | `crystal.rs` | Faces, cleavages, twins, position of the optical axes |
| Rock | `rock.rs` | Builds the grains in 3D from a recipe (`rocks/*.yml`) |
| Section | `section.rs` | Follows the light through 30 um: which grains, how thick, which cracks |
| Maps | `maps.rs` | What is known exactly at each pixel |
| Measure | `measure.rs` | Grains, sizes, preferred orientation, contacts |
| Rock around | `rock/around.rs` | The crystals above, below and beside the slide |
| Layers and shells | `rock/grown.rs` | Light and dark layers of a rock; coated grains, shells and their chambers |
| Truth | `truth.rs` | Real sizes and shares, blocks in three dimensions |
| Surfaces | `mesh.rs` | Surfaces between grains, to look at and to export |
| Orientation | `lattice.rs` | How crystals are turned, pole figures, J index, symmetry |
| Fabric | `fabric.rs` | Layers, foliation and cracks: directions and lengths |
| Render | `render.rs` | Polarizers, spectrum, relief, camera |
| Settings | `catalog/settings.yml`, `src/settings.rs` | Every tunable number of the engine |
| Simulation | `python/raylith/simulation.py` | Many labelled sections from one file |
| Files | `python/raylith/files.py` | Images, maps and tables, in a folder, HDF5 or Zarr |
| 3D pages | `python/raylith/solid.py`, `solid.html` | Page to look at, glTF and VTK files |
| Command line | `python/raylith/cli.py` | The `raylith` command |

`microscope.rs` is the slow reference for a single crystal; it also makes the interference figures. The fast renderer is tested against it.

## Decision: grains are formulas, not meshes

*December 2026. Closes the "VTK go/no-go" question of the specification.*

For each point the engine asks one question: which grain is here? A formula answers it.

- **Interlocking grains**: Laguerre (weighted Voronoi) cells with wavy boundaries.
- **Crystals**: a set of planes, cut out by the crystals that grew before them.
- **Worn grains**: bumpy ellipsoids. A shell is one that is bent; an ooid or a foraminifer is one whose inside depends on
  the depth under its surface and, for the chambers, on the angle around its axis.

There are no gaps or overlaps between grains by construction, nothing to repair, and installing
Raylith needs no geometry library.

**VTK is not used and will not be.** It weighs more than 80 MB and brings nothing the formulas lack.

**If meshes are needed one day, they will go through [`manifold3d`](https://crates.io/crates/manifold3d)**,
as an optional feature that is off by default. One case would justify it: importing a grain scanned
in 3D. The engine itself stays free of meshes: those that `solid()` draws are only made to look at a rock
or to give it to other software, and no light crosses them.

## The rock around the slide

A block holds only the crystals that its slide may meet: the rest of the rock is not needed for an image. When
someone asks for real sizes, the rest grows around it, with these rules.

- **The slide never changes.** A crystal that would touch it is refused: those that do are all known.
- **Same crowding.** Each crystal met stands for the number that a larger box would hold. Crystals are thrown
  on the slide whatever their size, so that the rock holds more small ones than the slide shows.
- **Same order.** Phases that grow first take the space first, in the slide and around.
- Volumes are measured with points spread in the grain (`solid.points`), to about 2 %.

Known limits: clusters are not reproduced around the slide; far from it, the smallest crystals inside very large ones are
left out beyond `solid.crystals`; the grains inside fragments have no real size.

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

- Light travels straight: no refraction at slanted boundaries. Conoscopy is computed apart, for one crystal at a time.
- Dispersion of birefringence is known for quartz and calcite only.
- Crystal outlines keep the same waviness through the 30 um; only their overall slope changes.
- Fragments cannot hold fragments, and leave out the folds, stains and cracks of their parent rock.
- Loose grains stop being added when no free place is found: past about 45 % of the section, the
  recipe may not reach its proportions.
- Folds bend a finished rock: they do not make new minerals grow along the fold axis.
