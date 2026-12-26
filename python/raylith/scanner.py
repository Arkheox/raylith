"""Grey images of the rock around the slide, as an X-ray scanner (micro-CT) gives them."""
from __future__ import annotations

import csv
import functools
import json
import os
import re
from collections.abc import Mapping
from pathlib import Path
from typing import Any

import numpy as np

from ._raylith import Catalog, RaylithError, ThinSection
from .files import VOIDS, _need

FORMATS = (".tif", ".npz")
#: Standard atomic weights, g/mol.
WEIGHTS = {"H": 1.008, "B": 10.81, "C": 12.011, "O": 15.999, "F": 18.998, "Na": 22.990, "Mg": 24.305, "Al": 26.982, "Si": 28.085,
           "P": 30.974, "S": 32.06, "Cl": 35.45, "K": 39.098, "Ca": 40.078, "Ti": 47.867, "V": 50.942, "Cr": 51.996, "Mn": 54.938,
           "Fe": 55.845, "Ni": 58.693, "Cu": 63.546, "Zn": 65.38, "As": 74.922, "Rb": 85.468, "Sr": 87.62, "Zr": 91.224,
           "Ag": 107.87, "Sb": 121.76, "Ba": 137.33, "Ce": 140.12, "Pb": 207.2}
#: Glass of a basalt, an estimate: it is not in the catalogue.
GLASS = {"formula": "Si8.3Al2.9Fe1.5Mg1.6Ca1.9Na0.8K0.1Ti0.2O27", "density": 2.75}
#: One gram for a mole, in a cubic angstrom.
GRAMS = 1.66053907


@functools.cache
def _table() -> dict[str, np.ndarray]:
    """Energy in keV and mass attenuation in cm2/g, for each element."""
    text = (Path(__file__).parent / "xray.csv").read_text(encoding="utf-8")
    rows: dict[str, list[tuple[float, float]]] = {}
    for row in csv.DictReader(line for line in text.splitlines() if not line.startswith("#")):
        rows.setdefault(row["element"], []).append((float(row["energy_kev"]), float(row["cm2_per_g"])))
    return {element: np.array(values).T for element, values in rows.items()}


def _atoms(formula: str) -> dict[str, float]:
    """Grams of each element in a mole of a formula without brackets, such as `Mg0.5Fe1.5SiO4`."""
    if not re.fullmatch(r"([A-Z][a-z]?(\d+(\.\d+)?)?)+", formula):
        raise RaylithError(f"formula '{formula}': write it without brackets, such as Fe3Al2Si3O12")
    out: dict[str, float] = {}
    for element, number in re.findall(r"([A-Z][a-z]?)(\d+(?:\.\d+)?)?", formula):
        if element not in WEIGHTS:
            raise RaylithError(f"formula '{formula}': '{element}' is not in the table, which holds {', '.join(WEIGHTS)}")
        out[element] = out.get(element, 0.0) + WEIGHTS[element] * float(number or 1)
    return out


def _of_formula(formula: str, density: float, energy_kev: float) -> float:
    grams = _atoms(formula)
    per_gram = 0.0
    for element, weight in grams.items():
        energy, values = _table()[element]
        per_gram += weight * float(np.exp(np.interp(np.log(energy_kev), np.log(energy), np.log(values))))
    return density * per_gram / sum(grams.values())


def density(mineral: str, composition: float | None = None, *, catalog: Catalog | None = None) -> float:
    """Density of a mineral of the catalogue, in g/cm3. It comes from its formula and its cell, or as the catalogue gives it."""
    return _matter(mineral, composition, _entry(mineral, catalog or Catalog()))[1]


def _entry(mineral: str, catalog: Catalog, changed: Mapping[str, Any] | None = None) -> dict[str, Any]:
    """What the catalogue says of a mineral, with what a recipe changes in its `minerals`."""
    own = dict((changed or {}).get(mineral) or {})
    if mineral == "glass":
        return {"chemistry": GLASS, **own}
    if mineral not in catalog.names():
        if own:
            return own
        raise RaylithError(f"unknown mineral '{mineral}'")
    # A chemistry is one thing: a new formula must not keep the old density.
    return {**catalog.entry(mineral), **own}


def _matter(mineral: str, composition: float | None, entry: Mapping[str, Any]) -> tuple[list[tuple[float, str, float]], float]:
    """(share of the volume, formula, density) of what the mineral is made of, and its own density."""
    known = entry.get("chemistry")
    if not known:
        raise RaylithError(f"the catalogue does not give the `chemistry` of '{mineral}': add it, or give attenuation_per_cm={{'{mineral}': ...}}")
    if "ends" in known:
        first, last = sorted(known["ends"], key=lambda end: end["x"])
        x = entry["solid_solution"]["default"] if composition is None else composition
        x = min(max((x - first["x"]) / (last["x"] - first["x"]), 0.0), 1.0)
        # The composition counts moles; X-rays meet volumes.
        room = [n * sum(_atoms(end["formula"]).values()) / end["density"] for n, end in ((1 - x, first), (x, last))]
        shares = [v / sum(room) for v in room]
        return ([(s, end["formula"], end["density"]) for s, end in zip(shares, (first, last))],
                sum(s * end["density"] for s, end in zip(shares, (first, last))))
    if "density" in known:
        return [(1.0, known["formula"], known["density"])], known["density"]
    a, b, c, *angles = entry["cell"]
    ca, cb, cg = np.cos(np.radians(angles))
    cell = a * b * c * np.sqrt(1 - ca * ca - cb * cb - cg * cg + 2 * ca * cb * cg)
    value = float(known["per_cell"] * sum(_atoms(known["formula"]).values()) * GRAMS / cell)
    return [(1.0, known["formula"], value)], value


def attenuation(mineral: str, energy_kev: float = 50.0, composition: float | None = None, *, catalog: Catalog | None = None) -> float:
    """Share of the X-rays that a mineral stops, per centimetre (linear attenuation coefficient), at one energy from 10 to 200 keV.

    It adds what its elements stop, from the tables of the NIST (Hubbell and Seltzer), by its density. `composition` is that of a solid
    solution, such as 0.3 for An30; without it, the usual one of the catalogue."""
    if not 10 <= energy_kev <= 200:
        raise RaylithError(f"energy_kev must be from 10 to 200, got {energy_kev}")
    if mineral in VOIDS:
        return 0.0
    return _stopped(mineral, energy_kev, composition, _entry(mineral, catalog or Catalog()))


def _stopped(mineral: str, energy_kev: float, composition: float | None, entry: Mapping[str, Any]) -> float:
    parts, _ = _matter(mineral, composition, entry)
    return sum(share * _of_formula(formula, weight, energy_kev) for share, formula, weight in parts)


def _blurred(values: np.ndarray, sigma: float) -> np.ndarray:
    """Gaussian blur along the three axes; the borders are repeated."""
    reach = int(np.ceil(3 * sigma))
    if reach < 1:
        return values
    kernel = np.exp(-0.5 * (np.arange(-reach, reach + 1) / sigma) ** 2)
    kernel = (kernel / kernel.sum()).astype(np.float32)
    for axis in range(3):
        along = np.moveaxis(np.pad(values, [(reach, reach) if a == axis else (0, 0) for a in range(3)], mode="edge"), axis, 0)
        count = along.shape[0] - 2 * reach
        out = np.zeros((count, *along.shape[1:]), np.float32)
        for k, weight in enumerate(kernel):
            out += weight * along[k : k + count]
        values = np.moveaxis(out, 0, axis)
    return values


def scan(
    section: ThinSection,
    *,
    depth_um: float | None = None,
    step_um: float | None = None,
    energy_kev: float = 50.0,
    blur: float = 0.7,
    noise: float = 0.05,
    rings: float = 0.01,
    cupping: float = 0.03,
    seed: int = 0,
    attenuation_per_cm: Mapping[str, float] | None = None,
    catalog: Catalog | None = None,
    most_cubes: int = 200_000_000,
) -> dict[str, Any]:
    """The rock around the slide as an X-ray scanner (micro-CT) sees it: grey, light where the rock stops more X-rays.

    grey: (layers, rows, columns) float32, attenuation per centimetre, from the top. mineral, grain, minerals, step_um, top_um: the
    truth for each cube, see `ThinSection.volume`, which also explains `depth_um`, `step_um` and `most_cubes`.
    attenuation_per_cm: what each mineral stops without any flaw, see `raylith.attenuation`. A solid solution takes the mean
    composition seen in the slide.

    energy_kev: one energy stands for those of the tube. The flaws are estimates, to match to your scanner; 0 takes one
    away. blur: standard deviation, in cubes. noise: standard deviation, as a share of the mean attenuation of the rock. rings:
    circles around the axis of the scanner, left by uneven detectors, in the same share. cupping: how much darker the middle is than the
    edges, as a share, since soft X-rays stop first. seed: another draw of the noise and the rings.
    `attenuation_per_cm` replaces some minerals: `{"garnet": 3.1}`."""
    for name, value in (("blur", blur), ("noise", noise), ("rings", rings), ("cupping", cupping)):
        if not (np.isfinite(value) and value >= 0):
            raise RaylithError(f"{name} must be 0 or more, got {value}")
    if blur > 20 or cupping >= 1:
        raise RaylithError("blur must be at most 20 cubes, and cupping below 1")
    given = dict(attenuation_per_cm or {})
    for name, value in given.items():
        if not (np.isfinite(value) and value >= 0):
            raise RaylithError(f"attenuation_per_cm: {name}: must be 0 or more, got {value}")
    if not 10 <= energy_kev <= 200:
        raise RaylithError(f"energy_kev must be from 10 to 200, got {energy_kev}")
    known, changed = catalog or Catalog(), section.rock.to_dict().get("minerals")
    # Told before computing, for the minerals of the slide; the others follow.
    seen, codes = section.composition_map(), section.mineral_map()
    names = section.minerals

    def stopped(name: str) -> float:
        if name in given:
            return float(given[name])
        if name in VOIDS:
            return 0.0
        parts = seen[np.isin(codes, [k for k, n in enumerate(names) if n == name])]
        parts = parts[np.isfinite(parts)]
        return _stopped(name, energy_kev, float(parts.mean()) if parts.size else None, _entry(name, known, changed))

    present = [names[k] for k in np.unique(codes)]
    for name in present:
        if name != "fracture":
            stopped(name)
    out = section.volume(depth_um=depth_um, step_um=step_um, most_cubes=most_cubes)
    held = out["mineral"]
    kinds = [k for k in np.unique(held).tolist() if k != 255]
    look = np.zeros(256, np.float32)
    for k in kinds:
        look[k] = stopped(out["minerals"][k])
    unknown = sorted(set(given) - set(names) - set(out["minerals"]))
    if unknown:
        raise RaylithError(f"attenuation_per_cm: {', '.join(unknown)}: not in this rock")
    grey = _blurred(look[held], blur)
    mean = float(look[held].mean())
    rng = np.random.default_rng(seed)
    layers, rows, columns = held.shape
    y, x = np.mgrid[:rows, :columns].astype(np.float32)
    radius = np.hypot(y - (rows - 1) / 2, x - (columns - 1) / 2)
    if cupping:
        grey *= 1 + cupping * ((radius / radius.max()) ** 2 - 0.5)
    ring = np.rint(radius).astype(int)
    for k in range(layers):
        if rings:  # each row of the detector has its own flaws
            grey[k] += (rings * mean * rng.standard_normal(ring.max() + 1).astype(np.float32))[ring]
        if noise:
            grey[k] += noise * mean * rng.standard_normal((rows, columns), np.float32)
    out["grey"] = grey
    out["attenuation_per_cm"] = {out["minerals"][k]: float(look[k]) for k in kinds}
    out["energy_kev"] = energy_kev
    return out


def window(scanned: dict[str, Any]) -> tuple[float, float]:
    """Attenuations shown black and white, to look at a scan: rare minerals that stop far more than the others are left white."""
    grey = scanned["grey"][::2, ::2, ::2]
    low, high = (float(v) for v in np.quantile(grey, (0.002, 0.97)))
    return low, high + 0.15 * (high - low)


def save_scan(path: str | os.PathLike[str], section: ThinSection, *, black: float | None = None, white: float | None = None,
              **options: Any) -> dict[str, Any]:
    """Writes the rock as an X-ray scanner sees it, and gives it back, see `raylith.scan` for the `options`. The name chooses the
    format: .tif, grey images of 16 bits for Fiji and the usual programs, one page for each layer from the top; .npz, with the
    attenuations and the truth. `black` and `white` are the attenuations per centimetre at both ends of the greys of a .tif; by default all is
    kept, and Fiji opens it with a contrast that suits the rock."""
    path = Path(path)
    if path.suffix not in FORMATS:
        raise RaylithError(f"{path.name}: the name must end with .tif or .npz")
    tifffile = _need("tifffile", "tiff") if path.suffix == ".tif" else None
    out = scan(section, **options)
    if tifffile is None:
        held: dict[str, Any] = {k: json.dumps(v) if isinstance(v, dict) else v for k, v in out.items()}
        np.savez_compressed(path, **held)
        return out
    shown = window(out)
    low = float(out["grey"].min()) if black is None else black
    high = float(out["grey"].max()) if white is None else white
    if not high > low:
        raise RaylithError(f"white must be above black, got {high:g} and {low:g}")
    values = np.clip((out["grey"] - low) / (high - low) * 65535 + 0.5, 0, 65535).astype(np.uint16)
    step = out["step_um"]
    ends = [min(max((v - low) / (high - low), 0.0), 1.0) * 65535 for v in shown]
    about = {"axes": "ZYX", "spacing": step, "unit": "um", "min": ends[0], "max": ends[1], "Info": "\n".join([
        "Made by Raylith, not by a scanner", f"0 = {low:.4g} per cm", f"65535 = {high:.4g} per cm", f"energy = {out['energy_kev']:g} keV",
        *(f"{name} = {value:.4g} per cm" for name, value in out["attenuation_per_cm"].items())])}
    tifffile.imwrite(path, values, imagej=True, resolution=(1 / step, 1 / step), metadata=about)
    return out
