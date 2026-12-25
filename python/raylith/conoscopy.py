"""Interference figures of the grains of a section, chosen as at the microscope, with what they should show."""
from __future__ import annotations

import math
import random
from collections.abc import Sequence
from dataclasses import dataclass
from typing import Any, Literal

import numpy as np

from ._raylith import Camera, Catalog, RaylithError, ThinSection, _check_figure
from .problems import Problems, meant, told

#: Options of a simulation, which are those of `figures`.
OPTIONS: dict[str, Any] = {"per_mineral": 1, "minerals": [], "pick": "random", "least_um": 50.0, "least_purity": 0.9,
                           "stage_deg": 0.0, "plate_nm": None, "aperture": 0.85, "size_px": 200, "exposure": None, "camera": False}
PICKS = ("random", "largest", "optic_axis")


@dataclass(frozen=True)
class Figure:
    """What the objective shows in convergent light, for one grain and one angle of the stage."""

    #: (size_px, size_px, 3), 8 or 16 bits.
    image: np.ndarray
    #: `mineral`, `grain` (number in the grain map), `column` and `row` of the spot, `clear_um` (distance from the spot to
    #: the nearest contact, None without any), `composition`, `thickness_um`, `indices` (X, Y, Z), `optic_class`,
    #: `optic_sign`, `two_v_deg`, `optic_axes_deg` as given by `ThinSection.crystal`; `stage_deg`; and `optic_axes_px`, column and
    #: row in the image where each optic axis comes out, None when it is outside the disc.
    truth: dict[str, Any]


def figures(section: ThinSection, per_mineral: int = 1, minerals: Sequence[str] = (),
            pick: Literal["random", "largest", "optic_axis"] = "random", *, least_um: float = 50.0,
            least_purity: float = 0.9, stage_deg: float | Sequence[float] = 0.0, plate_nm: float | None = None,
            aperture: float = 0.85, size_px: int = 200, exposure: float | None = None, camera: Camera | bool | None = None, seed: int = 0,
            bits: Literal[8, 16] = 8) -> list[Figure]:
    """Interference figures of up to `per_mineral` grains of each mineral, one for each angle of `stage_deg`.

    Each figure is taken at the spot of the grain farthest from its contacts, where `purity_map` is at least
    `least_purity`. Grains where a disc `least_um` wide does not fit are left out. `pick`: `random`; `largest`, the most room
    first; `optic_axis`, an optic axis closest to the light first, those that a petrographer looks for. Without `minerals`,
    all but the opaque and isotropic ones; an isotropic mineral gives its dark figure when it is named. A mineral without
    a suitable grain gives none. `camera`: without it, or with False, figures are ideal; a `Camera`, or True for the usual one,
    adds noise, tint, blur and dust, other ones for each figure."""
    options: dict[str, Any] = dict(per_mineral=per_mineral, minerals=list(minerals), pick=pick, least_um=least_um, least_purity=least_purity,
                   stage_deg=stage_deg if isinstance(stage_deg, (int, float)) else list(stage_deg), plate_nm=plate_nm,
                   aperture=aperture, size_px=size_px, exposure=exposure, camera=bool(camera))
    found = Problems()
    check(options, found)
    check_names(options["minerals"], section.minerals, found)
    found.tell()
    view: dict[str, Any] = dict(plate_nm=plate_nm, aperture=aperture, size_px=size_px, exposure=exposure, bits=bits)
    angles = [stage_deg] if isinstance(stage_deg, (int, float)) else stage_deg
    taken = Camera() if camera is True else camera or None
    shots = [(spot, angle) for spot in _spots(section, options, seed) for angle in angles]
    return [Figure(section.interference_figure(spot["column"], spot["row"], angle, **view,
                                               camera=taken and taken.replace(seed=taken.to_dict()["seed"] + k)),
                   {**spot, "stage_deg": float(angle), "optic_axes_px": _places(spot, angle, aperture, size_px)})
            for k, (spot, angle) in enumerate(shots)]


def renumbered(made: list[Figure], numbers: np.ndarray) -> list[Figure]:
    """The same with the grains numbered as in the maps that are written: `numbers` holds those of the section, from 1 without
    gaps in the files."""
    kept = np.unique(numbers[numbers > 0])
    return [Figure(f.image, {**f.truth, "grain": int(np.searchsorted(kept, f.truth["grain"])) + 1}) for f in made]


def _spots(section: ThinSection, options: dict[str, Any], seed: int) -> list[dict[str, Any]]:
    grains, codes, clear = (m.ravel() for m in (section.grain_map(), section.mineral_map(), section.distance_map()))
    good = np.flatnonzero((grains > 0) & (2 * clear >= options["least_um"])
                          & (section.purity_map().ravel() >= options["least_purity"]))
    width = section.mineral_map().shape[1]
    out = []
    for code, mineral in enumerate(section.minerals):
        if options["minerals"] and mineral not in options["minerals"]:
            continue
        at = good[codes[good] == code]
        # The best spot of each grain.
        at = at[np.lexsort((at, -clear[at], grains[at]))]
        at = at[np.unique(grains[at], return_index=True)[1]]
        if options["pick"] == "largest":
            at = at[np.argsort(-clear[at], kind="stable")]
        elif options["pick"] == "random":
            at = np.array(random.Random(f"{seed} figures {mineral}").sample(at.tolist(), len(at)), int)
        kept: list[dict[str, Any]] = []
        for k in at.tolist():
            if options["pick"] != "optic_axis" and len(kept) == options["per_mineral"]:
                break
            crystal = section.crystal(k % width, k // width)
            if crystal and (crystal["optic_axes_deg"] or options["minerals"]):
                room = float(clear[k])
                kept.append({"mineral": mineral, "grain": int(grains[k]), "column": k % width, "row": k // width,
                             "clear_um": round(room, 2) if math.isfinite(room) else None,
                             **{name: _short(value) for name, value in crystal.items()}})
        if options["pick"] == "optic_axis":
            kept.sort(key=lambda spot: -max((dip for _, dip in spot["optic_axes_deg"]), default=0))
        out += kept[:options["per_mineral"]]
    return out


def _short(value: Any) -> Any:
    """Without the digits that mean nothing."""
    return [_short(v) for v in value] if isinstance(value, list) else round(value, 5) if isinstance(value, float) else value


def _places(spot: dict[str, Any], stage_deg: float, aperture: float, size_px: int) -> list[list[float] | None]:
    """Where the optic axes come out in the image."""
    out: list[list[float] | None] = []
    for direction, dip in spot["optic_axes_deg"]:
        # Rays bend when they leave the crystal. The end that goes up, towards the eye, is the one seen.
        radius = spot["indices"][1] * math.cos(math.radians(dip)) / aperture
        angle = math.radians(direction + 180 + stage_deg)
        out.append([round((1 + radius * v) * size_px / 2 - 0.5, 2) for v in (math.cos(angle), math.sin(angle))]
                   if radius <= 1 else None)
    return out


def check_names(minerals: Sequence[str], known: Sequence[str], found: Problems, place: str = "") -> None:
    for i, name in enumerate(minerals):
        if name not in known:
            found.add(f"{place}minerals[{i}]", f"no mineral named {name!r} in the rock", name, meant(name, known))


def check(options: dict[str, Any], found: Problems, place: str = "") -> None:
    """Tells what is wrong in the options. `place` goes before their names."""
    o = {**OPTIONS, **options}

    def number(name: str, low: float, high: float = math.inf, whole: bool = False) -> None:
        value = o[name]
        if isinstance(value, bool) or not isinstance(value, int if whole else (int, float)):
            found.add(place + name, f"must be a {'whole ' if whole else ''}number, got {value!r}", value)
        elif not low <= value <= high:
            limits = f"between {low:g} and {high:g}" if high < math.inf else f"at least {low:g}"
            found.add(place + name, f"must be {limits}, got {value}", value)

    number("per_mineral", 0, whole=True)
    number("least_um", 0)
    number("least_purity", 0, 1)
    if o["pick"] not in PICKS:
        found.add(place + "pick", f"must be {' or '.join(map(repr, PICKS))}, got {o['pick']!r}", o["pick"])
    if not isinstance(o["camera"], bool):
        found.add(place + "camera", f"must be true or false, got {o['camera']!r}", o["camera"])
    if not isinstance(o["minerals"], list):
        found.add(place + "minerals", "must be a list, such as [quartz, biotite]", o["minerals"])
    with found.at(place.rstrip(".")):
        told("", _check_figure, aperture=o["aperture"], size_px=o["size_px"], exposure=o["exposure"], bits=8)
    for angle in o["stage_deg"] if isinstance(o["stage_deg"], list) else [o["stage_deg"]]:
        with found.at(place.rstrip(".")):
            told("", _probe, stage_deg=angle, plate_nm=o["plate_nm"])


def _probe(stage_deg: float, plate_nm: float | None) -> None:
    """One point of a figure, so that the engine itself judges."""
    if isinstance(stage_deg, float) and not math.isfinite(stage_deg):
        raise RaylithError("stage_deg must be a number")
    Catalog().interference_figure("quartz", (0, 0, 0), stage_deg, plate_nm=plate_nm, size_px=1)
