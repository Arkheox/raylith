"""Orientations of crystals, to and from the `.ctf` files that MTEX, AZtec and the like read.

Raylith gives angles with x to the right and y down, as in the image. These files give them with x to the right, y up and the
third axis towards the eye, and positions with y down. Both functions convert.
"""
from __future__ import annotations

import os
from pathlib import Path
from typing import Any

import numpy as np

from ._raylith import Catalog, RaylithError, ThinSection, __version__

# Numbers of the Laue classes in these files.
_LAUE = {"-1": 1, "2/m": 2, "mmm": 3, "4/m": 4, "4/mmm": 5, "-3": 6, "-3m": 7, "-31m": 7, "6/m": 8, "6/mmm": 9, "m-3": 10,
         "m-3m": 11}
_USUAL = {"triclinic": "-1", "monoclinic": "2/m", "orthorhombic": "mmm", "tetragonal": "4/mmm", "trigonal": "-3m",
          "hexagonal": "6/mmm", "cubic": "m-3m"}
_COLUMNS = ("Phase", "X", "Y", "Bands", "Error", "Euler1", "Euler2", "Euler3", "MAD", "BC", "BS")


def _other_frame(angles: np.ndarray) -> np.ndarray:
    """Angles in one frame to the other, both ways: a half turn about y, as each crystal is also its own mirror image."""
    a, b, c = np.moveaxis(np.asarray(angles, float), -1, 0)
    # Ry(180) Rz(a) Rx(b) Rz(c) = Rz(-a) Rx(180 - b) Rz(180 + c)
    return np.stack([-a % 360, 180 - b, (180 + c) % 360], -1)


def save_ebsd(path: str | os.PathLike[str], section: ThinSection, *, every: int = 1, catalog: Catalog | None = None) -> None:
    """Writes the orientation of the crystals as a `.ctf` file, one point every `every` pixels.

    Pores, glass and minerals whose cell is not in the catalogue are points without a solution (phase 0). `catalog` is the one
    of the rock, if it is not the usual one.
    """
    path = Path(path)
    if path.suffix != ".ctf":
        raise RaylithError(f"orientations are written as .ctf, got '{path.name}'")
    if every < 1:
        raise RaylithError(f"every must be at least 1, got {every}")
    catalog = catalog or Catalog()
    angles = np.asarray(section.orientation_map())[::every, ::every]
    minerals = np.asarray(section.mineral_map())[::every, ::every]
    known = ~np.isnan(angles).any(-1)
    phase: np.ndarray = np.zeros(minerals.shape, int)
    phases = []
    for k, name in enumerate(section.minerals):
        entry = catalog.entry(name) if name in catalog.names() else {}
        here = known & (minerals == k)
        if "cell" not in entry or not here.any():
            continue
        laue = entry.get("laue_class") or _USUAL[entry["crystal_system"]]
        a, b, c, *cell = entry["cell"]
        phases.append(f"{a:g};{b:g};{c:g}\t{cell[0]:g};{cell[1]:g};{cell[2]:g}\t{name}\t{_LAUE[laue]}\t0\t\t\tRaylith")
        phase[here] = len(phases)
    if not phases:
        raise RaylithError("no crystal here has a cell in the catalogue: nothing to write")
    turned = np.where((phase > 0)[..., None], _other_frame(np.nan_to_num(angles)), 0.0)
    step = section.pixel_um * every
    rows, columns = phase.shape
    head = ["Channel Text File", f"Prj\t{section.rock.name}", f"Author\tRaylith {__version__}", "JobMode\tGrid",
            f"XCells\t{columns}", f"YCells\t{rows}", f"XStep\t{step:g}", f"YStep\t{step:g}", "AcqE1\t0", "AcqE2\t0", "AcqE3\t0",
            "Euler angles refer to Sample Coordinate system (CS0)!\tMag\t1\tCoverage\t100\tDevice\t0\tKV\t0\tTiltAngle\t0"
            "\tTiltAxis\t0", f"Phases\t{len(phases)}", *phases, "\t".join(_COLUMNS)]
    y, x = np.mgrid[:rows, :columns] * step
    good = (phase > 0).ravel()
    table = np.column_stack([phase.ravel(), x.ravel(), y.ravel(), good * 10, ~good * 3, turned.reshape(-1, 3), good * 0.5,
                             good * 150, good * 200])
    with path.open("w", encoding="latin-1", errors="replace", newline="\r\n") as file:
        file.write("\n".join(head) + "\n")
        np.savetxt(file, table, "%d\t%.4f\t%.4f\t%d\t%d\t%.4f\t%.4f\t%.4f\t%.4f\t%d\t%d")


def read_ebsd(path: str | os.PathLike[str], phase: str | int, *, most: int = 1000) -> list[list[float]]:
    """Orientations measured on a real rock, ready for a recipe: `lattice: [{ euler_deg: [...], spread_deg: 3 }]`.

    `phase` is the name of the mineral in the file, or its number. Of the points of this phase, at most `most` are kept, evenly
    spaced. The lineation must be along x and the foliation across y, as in a section cut for this purpose.
    """
    if most < 1:
        raise RaylithError(f"most must be at least 1, got {most}")
    lines = Path(path).read_text(encoding="latin-1").splitlines()
    start = next((k for k, line in enumerate(lines) if line.startswith("Phase\t")), None)
    count = next((k for k, line in enumerate(lines) if line.startswith("Phases\t")), None)
    if start is None or count is None:
        raise RaylithError(f"{path} is not a .ctf file: no line 'Phases' or no header 'Phase X Y ...'")
    names = [(line.split("\t") + ["", "", ""])[2].strip() for line in lines[count + 1:start]]
    if isinstance(phase, str):
        found = [k + 1 for k, name in enumerate(names) if name.lower() == phase.lower()]
        if not found:
            raise RaylithError(f"no phase '{phase}' in {path}; it has {', '.join(names)}")
        phase = found[0]
    columns = lines[start].split("\t")
    missing = {"Phase", "Euler1", "Euler2", "Euler3"} - set(columns)
    if missing:
        raise RaylithError(f"{path}: no column {', '.join(sorted(missing))}")
    wanted = [columns.index(name) for name in ("Phase", "Euler1", "Euler2", "Euler3")]
    rows: list[Any] = []
    for number, line in enumerate(lines[start + 1:], start + 2):
        if not line.strip():
            continue
        try:  # some programs write decimal commas
            cells = line.replace(",", ".").split("\t")
            row = [float(cells[k]) for k in wanted]
        except (ValueError, IndexError):
            raise RaylithError(f"{path}, line {number}: not a row of numbers") from None
        if row[0] == phase:
            rows.append(row[1:])
    if not rows:
        raise RaylithError(f"no point of phase {phase} in {path}")
    kept = np.array(rows)[np.linspace(0, len(rows) - 1, min(most, len(rows))).astype(int)]
    return np.round(_other_frame(kept), 2).tolist()
