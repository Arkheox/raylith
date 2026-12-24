"""Measures of petrography, each beside what is really there. Results are plain numbers, lists and dicts, so that they
can be written as JSON."""
from __future__ import annotations

import difflib
from collections.abc import Callable, Sequence
from typing import Any, Literal, get_args, get_origin, get_type_hints

import numpy as np

from ._raylith import RaylithError, ThinSection

STRUCTURES = ("pores", "grains", "matrix", "cracks")


def _quantiles(values: np.ndarray) -> dict[str, float] | None:
    if not len(values):
        return None
    d10, d50, d90 = np.quantile(values, [0.1, 0.5, 0.9])
    return {"mean": float(values.mean()), "d10": float(d10), "d50": float(d50), "d90": float(d90)}


def _cuts_of_spheres(edges: np.ndarray) -> np.ndarray:
    """Cuts seen in each class of diameters, by unit of area, for one sphere by unit of volume in each class.
    Diameters are spread evenly inside a class, on a logarithmic scale."""
    inside = (np.arange(32) + 0.5) / 32
    out = np.zeros((len(edges) - 1,) * 2)
    for j, (low, high) in enumerate(zip(edges[:-1], edges[1:])):
        real = (low * (high / low) ** inside)[:, None]
        # A plane cuts a sphere of diameter D in a disc wider than d over a height of sqrt(D^2 - d^2).
        wider = np.sqrt(np.maximum(real**2 - edges**2, 0)).mean(0)
        out[:, j] = wider[:-1] - wider[1:]
    return out


def size_distribution(
    section: ThinSection,
    mineral: str | None = None,
    *,
    real: bool = False,
    correction: Literal["spheres", "none"] = "spheres",
    edges_um: Sequence[float] | None = None,
    per_decade: int = 5,
    least_grains: int = 2,
    particles: bool = False,
) -> dict[str, Any]:
    """Crystal size distribution: how many crystals of each size a cubic millimetre of rock holds.

    Without `mineral`, all the grains together. By default, only what a microscope shows is used: the diameters of the
    cuts, without the grains that touch the edge, the others counting for them. A cut is smaller than its grain, and large
    grains are cut more often: `correction="spheres"` undoes both, class by class, as Saltykov did for spheres; "none"
    only divides by the size. `real=True` takes the real diameters instead, which only a simulation knows.

    Classes have the limits `edges_um`, or are `per_decade` for each factor of ten. The result holds, for each of them,
    `low_um`, `high_um`, the number of `grains` seen, `per_mm3`, and `per_mm4`, the density of Marsh (1988): crystals by
    volume and by unit of size. `fit` is the straight line through the logarithm of `per_mm4`, weighted by the grains, over
    the classes with at least `least_grains`: `per_mm4_at_0`, `slope_per_mm`, `length_mm` (minus one over the slope), and
    `classes` used; None with fewer than two.
    """
    if correction not in ("spheres", "none"):
        raise RaylithError(f"correction must be 'spheres' or 'none', got {correction!r}")
    if per_decade < 1:
        raise RaylithError("per_decade must be at least 1")
    table = section.true_grains(particles) if real else section.grains(particles)
    kept = ~table["matrix"] & (np.isfinite(table["diameter_um"]) if real else ~table["cut"])
    if mineral is not None:
        if mineral not in section.minerals and mineral not in table["mineral"]:
            raise RaylithError(f"no grain of '{mineral}' in this section")
        kept &= table["mineral"] == mineral
    sizes = table["diameter_um"][kept]
    if edges_um is not None:
        edges = np.asarray(edges_um, float)
        if edges.ndim != 1 or len(edges) < 2 or not (np.isfinite(edges).all() and edges[0] > 0
                                                    and (np.diff(edges) > 0).all()):
            raise RaylithError("edges_um needs two limits or more, above 0 and increasing")
    elif len(sizes):
        first, last = per_decade * np.log10([sizes.min(), sizes.max()])
        edges = 10 ** (np.arange(np.floor(first), np.floor(last) + 2) / per_decade)
    else:
        edges = np.zeros(1)

    if real:
        weight = table["per_mm3"][kept]
    else:
        # Large grains touch the edge more often: each whole one counts for those that do.
        height, width = section.grain_map().shape
        places = ((width - 2 - (table["right_px"] - table["left_px"])[kept])
                  * (height - 2 - (table["bottom_px"] - table["top_px"])[kept]))
        weight = 1e6 / (places * section.pixel_um**2)  # by mm2
    count = np.histogram(sizes, edges)[0] if len(edges) > 1 else np.zeros(0, int)
    found = np.histogram(sizes, edges, weights=weight)[0] if len(edges) > 1 else np.zeros(0)
    mm = edges / 1000
    if not real and correction == "none":
        found = np.histogram(sizes, edges, weights=weight * 1000 / sizes)[0] if len(edges) > 1 else found
    elif not real:
        cuts, seen, found = _cuts_of_spheres(mm), found, np.zeros(len(found))
        # The largest cuts come from the largest grains only; what these add to smaller cuts is taken away.
        for j in range(len(found) - 1, -1, -1):
            found[j] = max(seen[j] - cuts[j, j + 1:] @ found[j + 1:], 0) / cuts[j, j]
    density = found / np.diff(mm)

    fit = None
    used = (count >= max(least_grains, 1)) & (density > 0)
    if used.sum() > 1:
        middle = 0.5 * (mm[:-1] + mm[1:])
        slope, start = np.polyfit(middle[used], np.log(density[used]), 1, w=np.sqrt(count[used]))
        fit = {"per_mm4_at_0": float(np.exp(start)), "slope_per_mm": float(slope),
               "length_mm": float(-1 / slope) if slope else None, "classes": int(used.sum())}
    return {"low_um": edges[:-1].tolist(), "high_um": edges[1:].tolist(), "grains": count.tolist(),
            "per_mm3": found.tolist(), "per_mm4": density.tolist(), "fit": fit}


def pores(section: ThinSection, *, least_px: int = 1) -> dict[str, Any]:
    """Sizes, shapes and connections of the pores, as the section shows them. `ThinSection.pores` has one row for each.

    `share` of the area, number of `pores` of at least `least_px` pixels, how many are `whole` (away from the edge), and for
    these `diameter_um`, `aspect`, `circularity` and `solidity` (mean, d10, d50, d90, every pore counting the same).
    `largest`: part of the pore area that belongs to the largest. `crossing_x`, `crossing_y`: part that belongs to pores
    that join two opposite sides of the image. In the rock, pores also meet above and below: they are more connected than
    any section shows.
    """
    table = section.pores()
    height, width = section.mineral_map().shape
    kept = table["area_px"] >= least_px
    table = {name: values[kept] for name, values in table.items()}
    area, whole = table["area_px"].astype(float), ~table["cut"]
    total = area.sum()

    def part(which: np.ndarray) -> float:
        return float(area[which].sum() / total) if total else 0.0

    return {
        "share": float(total / (width * height)),
        "pores": len(area),
        "whole": int(whole.sum()),
        **{name: _quantiles(table[name][whole]) for name in ("diameter_um", "aspect", "circularity", "solidity")},
        "largest": float(area.max() / total) if total else 0.0,
        "crossing_x": part((table["left_px"] == 0) & (table["right_px"] == width - 1)),
        "crossing_y": part((table["top_px"] == 0) & (table["bottom_px"] == height - 1)),
    }


def contacts(
    section: ThinSection, *, leave_out: Sequence[str] = (), particles: bool = False
) -> dict[str, dict[str, dict[str, float]]]:
    """Which minerals touch, against what chance would give: `contacts(section)["quartz"]["biotite"]`.

    `length_um` is what the section shows, `expected_um` what it would be if every side of a contact met any other side at
    random, each mineral keeping its own length of contacts. `ratio` of the two: above 1 they gather, below 1 they avoid
    each other. A pair is written in both orders. `leave_out` ignores some minerals, such as "pore". A ratio that rests on a
    few grains means little: look at the number of grains too.
    """
    seen = section.stats(particles)["contacts_um"]
    unknown = set(leave_out) - set(section.minerals) - set(seen)
    if unknown:
        raise RaylithError(f"leave_out: no '{sorted(unknown)[0]}' in this section")
    names = [name for name in seen if name not in leave_out]
    length = np.array([[seen[a].get(b, 0.0) for b in names] for a in names]).reshape(len(names), -1)
    # Two sides for each contact: one of a mineral with itself gives it both.
    sides = length.sum(1) + np.diag(length)
    total = sides.sum()
    out: dict[str, dict[str, dict[str, float]]] = {}
    for i, a in enumerate(names):
        for j, b in enumerate(names):
            expected = sides[i] * sides[j] / total * (0.5 if i == j else 1.0) if total else 0.0
            if expected > 0:
                out.setdefault(a, {})[b] = {"length_um": float(length[i, j]), "expected_um": float(expected),
                                            "ratio": float(length[i, j] / expected)}
    return out


def point_count(
    section: ThinSection,
    points: int = 300,
    *,
    of: Literal["mineral", "structure"] = "mineral",
    pattern: Literal["grid", "random"] = "grid",
    seed: int = 0,
    deviations: float = 2.0,
    trials: int = 200,
) -> dict[str, Any]:
    """Counts points as a petrographer does with a mechanical stage, and tells how wrong it is.

    About `points` points, on a square "grid" placed by `seed`, or at "random". `of="structure"` counts pores, grains,
    matrix and cracks instead of minerals. The result holds the number of `points` that fell in the section, `step_um`
    between them (None at random), and in `counts`, by name: `points`, `share`, `error` as usually quoted (`deviations`
    standard deviations of a binomial law, Van der Plas and Tobi, 1965), `true_share` over all the pixels, and
    `real_error`: the same number of deviations around the truth, found by counting again `trials` times elsewhere (None
    with 0). A real error above the quoted one means that the points are too close for the size of the grains. Neither
    tells how well one section stands for the rock.
    """
    if points < 1 or trials < 0 or not deviations > 0:
        raise RaylithError("point_count needs at least 1 point, no negative trials and deviations above 0")
    if of == "mineral":
        # Two entries can have one name.
        names = list(dict.fromkeys(section.minerals))
        codes = np.array([names.index(name) for name in section.minerals])[section.mineral_map()]
    elif of == "structure":
        names, codes = list(STRUCTURES), section.structure_map().astype(int)
    else:
        raise RaylithError(f"of must be 'mineral' or 'structure', got {of!r}")
    if pattern not in ("grid", "random"):
        raise RaylithError(f"pattern must be 'grid' or 'random', got {pattern!r}")
    height, width = codes.shape
    step = (width * height / points) ** 0.5
    if step < 1:
        raise RaylithError(f"{points} points for {width * height} pixels: ask for fewer")
    rng = np.random.default_rng(seed)

    def count() -> np.ndarray:
        if pattern == "random":
            rows, columns = rng.integers(0, height, points), rng.integers(0, width, points)
            return np.bincount(codes[rows, columns], minlength=len(names))
        y, x = (np.arange(rng.uniform(0, min(step, side)), side, step).astype(int) for side in (height, width))
        return np.bincount(codes[np.ix_(y, x)].ravel(), minlength=len(names))

    found = count()
    total = int(found.sum())
    share, truth = found / total, np.bincount(codes.ravel(), minlength=len(names)) / codes.size
    error = deviations * np.sqrt(share * (1 - share) / total)
    real = None
    if trials:
        others = np.array([c / c.sum() for c in (count() for _ in range(trials))])
        real = deviations * np.sqrt(((others - truth) ** 2).mean(0))
    return {
        "points": total,
        "step_um": float(step * section.pixel_um) if pattern == "grid" else None,
        "counts": {
            names[k]: {"points": int(found[k]), "share": float(share[k]), "error": float(error[k]),
                       "true_share": float(truth[k]), "real_error": None if real is None else float(real[k])}
            for k in np.argsort(-truth, kind="stable") if truth[k] > 0
        },
    }


#: Those that a simulation and the command line can ask for by name.
MEASURES: dict[str, Callable[..., dict[str, Any]]] = {
    "size_distribution": size_distribution, "pores": pores, "contacts": contacts, "point_count": point_count,
}


def _fits(value: Any, kind: Any) -> bool:
    options = get_args(kind)
    if get_origin(kind) is Literal:
        return value in options
    if get_origin(kind) is Sequence:
        return isinstance(value, (list, tuple, np.ndarray)) and all(_fits(v, options[0]) for v in value)
    if options:  # X | None
        return any(_fits(value, option) for option in options)
    if kind is type(None):
        return value is None
    if isinstance(value, (bool, np.bool_)):
        return kind is bool
    return isinstance(value, {int: (int, np.integer), float: (int, float, np.number)}.get(kind, kind))


def _told(kind: Any) -> str:
    options = get_args(kind)
    if get_origin(kind) is Literal:
        return " or ".join(map(repr, options))
    if get_origin(kind) is Sequence:
        return f"a list, each {_told(options[0])}"
    if options:
        return " or ".join(map(_told, options))
    return {int: "a whole number", float: "a number", str: "a text", bool: "true or false"}.get(kind, "null")


def check(name: str, options: Any, place: str = "") -> dict[str, Any]:
    """Checks the name of a measure and the kinds of its options before anything is computed."""
    if name not in MEASURES:
        near = difflib.get_close_matches(name, MEASURES, 1)
        hint = f"did you mean '{near[0]}'?" if near else f"choose among {', '.join(MEASURES)}"
        raise RaylithError(f"{place + ': ' if place else ''}unknown measure '{name}', {hint}")
    place = f"{place}.{name}" if place else name
    if not isinstance(options or {}, dict):
        raise RaylithError(f"{place} must hold names and values, got {options!r}")
    known = {k: v for k, v in get_type_hints(MEASURES[name]).items() if k not in ("section", "return")}
    for option, value in (options or {}).items():
        if option not in known:
            near = difflib.get_close_matches(str(option), known, 1)
            hint = f"did you mean '{near[0]}'?" if near else f"choose among {', '.join(known)}"
            raise RaylithError(f"{place}: unknown name '{option}', {hint}")
        if not _fits(value, known[option]):
            raise RaylithError(f"{place}.{option} must be {_told(known[option])}, got {value!r}")
    return dict(options or {})


def run(section: ThinSection, name: str, options: dict[str, Any] | None = None) -> dict[str, Any]:
    """The measure called `name`, with its options: what files and the command line use."""
    options = check(name, options)
    try:
        return MEASURES[name](section, **options)
    except RaylithError as e:
        raise RaylithError(f"{name}: {e}") from None
