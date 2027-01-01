"""Measures of petrography, each beside what is really there. Results are plain numbers, lists and dicts, so that they
can be written as JSON."""
from __future__ import annotations

from collections.abc import Callable, Sequence
from functools import cache
from typing import Any, Literal, get_args, get_origin, get_type_hints

import numpy as np

from ._raylith import RaylithError, ThinSection
from .problems import Problems, meant
from .files import VOIDS

ALKALI = ("orthoclase", "microcline")
STRUCTURES = ("pores", "grains", "matrix", "cracks")


def _quantiles(values: np.ndarray) -> dict[str, float] | None:
    if not len(values):
        return None
    d10, d50, d90 = np.quantile(values, [0.1, 0.5, 0.9])
    return {"mean": float(values.mean()), "d10": float(d10), "d50": float(d50), "d90": float(d90)}


def _in_class(low: float, high: float, tilt: float) -> tuple[np.ndarray, np.ndarray]:
    """Sizes inside a class, and the part of each: number by unit of logarithm growing as size ** tilt."""
    sizes = low * (high / low) ** ((np.arange(32) + 0.5) / 32)
    part = (sizes / low) ** tilt
    return sizes, part / part.sum()


def _tilts(edges: np.ndarray, found: np.ndarray, count: np.ndarray) -> np.ndarray:
    """How fast the numbers change inside each class: slope of the parabola through their logarithms, which is exact for a
    lognormal law. A few grains say little of a slope: it stays between -8 and 8."""
    held = (count > 0) & (found > 1e-9 * found.max(initial=0))
    if held.sum() < 2:
        return np.zeros(len(found))
    logs = np.log(edges)
    middle = 0.5 * (logs[:-1] + logs[1:])
    law = np.polyfit(middle[held], np.log(found[held] / np.diff(logs)[held]), min(2, int(held.sum()) - 1), w=count[held] ** 0.5)
    return np.clip(np.polyval(np.polyder(law), middle), -8, 8)


def _cuts_of_spheres(edges: np.ndarray, tilts: np.ndarray | None = None) -> np.ndarray:
    """Cuts seen in each class of diameters, by unit of area, for one sphere by unit of volume in each class.
    Diameters are spread evenly inside a class, on a logarithmic scale, or as `_tilts` says."""
    out = np.zeros((len(edges) - 1,) * 2)
    for j, (low, high) in enumerate(zip(edges[:-1], edges[1:])):
        real, part = _in_class(low, high, 0.0 if tilts is None else tilts[j])
        # A plane cuts a sphere of diameter D in a disc wider than d over a height of sqrt(D^2 - d^2).
        wider = part @ np.sqrt(np.maximum(real[:, None] ** 2 - edges**2, 0))
        out[:, j] = wider[:-1] - wider[1:]
    return out


@cache
def _heights_of_blocks(sides: Sequence[float], planes: int = 4000) -> tuple[np.ndarray, np.ndarray]:
    """Widths of the cuts of a block of size 1 turned at random, and the height over which a plane cuts it wider than each."""
    box = np.asarray(sides, float)
    box = box / (np.prod(box) * 6 / np.pi) ** (1 / 3)  # for a size of 1
    # Directions evenly spread on the sphere (Fibonacci).
    k = np.arange(planes) + 0.5
    z, turn = 1 - 2 * k / planes, np.pi * (1 + 5**0.5) * k
    r = np.sqrt(1 - z**2)
    a = np.maximum(np.abs(np.stack([r * np.cos(turn), r * np.sin(turn), z], 1)) * box, 1e-6)
    # Areas of the cuts across each direction: the density of the sum of three even draws, times the volume.
    high = 0.5 * a.sum(1)
    steps = (np.arange(200) + 0.5) / 200
    h = steps[None] * high[:, None]
    signs = np.array(np.meshgrid(*[[-1, 1]] * 3)).reshape(3, -1).T
    corners = 0.5 * a @ signs.T
    area = (signs.prod(1) * np.maximum(h[..., None] + corners[:, None], 0) ** 2).sum(-1) * 0.5
    area *= (np.prod(box) / np.prod(a, 1))[:, None]
    cut = np.sqrt(np.maximum(area, 0) * 4 / np.pi).ravel()
    order = np.argsort(cut)
    weight = np.broadcast_to(2 * high[:, None] / (200 * planes), h.shape).ravel()[order]
    return cut[order], np.concatenate([np.cumsum(weight[::-1])[::-1], [0.0]])


def _cuts_of_blocks(edges: np.ndarray, sides: Sequence[float], tilts: np.ndarray | None = None) -> np.ndarray:
    """The same for blocks turned at random, of the proportions `sides`. A size is the diameter of the ball of the same volume,
    that of a cut the diameter of the disc of the same area."""
    cut, above = _heights_of_blocks(tuple(sides))
    out = np.zeros((len(edges) - 1,) * 2)
    for j, (low, last) in enumerate(zip(edges[:-1], edges[1:])):
        real, part = _in_class(low, last, 0.0 if tilts is None else tilts[j])
        wider = part @ (real[:, None] * above[np.searchsorted(cut, edges / real[:, None])])
        out[:, j] = wider[:-1] - wider[1:]
    return out


def _by_volume(seen: np.ndarray, count: np.ndarray, mm: np.ndarray, shape: Sequence[float] | None) -> np.ndarray:
    """Grains of each class by unit of volume, from the cuts by unit of area: one case in each column of `seen`.
    The first answer tells the law of sizes, which says how they spread inside each class: this makes the next answer better."""
    cases = seen.shape[1]

    def cuts_of(found: np.ndarray | None) -> np.ndarray:
        tilts = np.zeros(seen.shape) if found is None else np.stack([_tilts(mm, column, count) for column in found.T], 1)
        one = [_cuts_of_spheres(mm, t) if shape is None else _cuts_of_blocks(mm, shape, t) for t in tilts.T]
        return np.stack(one)

    found = None
    for _ in range(5):
        cuts = cuts_of(found)
        if shape is None:
            found = np.zeros(seen.shape)
            # The largest cuts come from the largest grains only; what these add to smaller cuts is taken away.
            for j in range(len(seen) - 1, -1, -1):
                more = (cuts[:, j, j + 1:] * found[j + 1:].T).sum(1)
                found[j] = np.maximum(seen[j] - more, 0) / cuts[:, j, j]
            continue
        # Flat blocks give cuts wider than themselves: no class comes first. The most likely densities (Richardson, Lucy), never negative.
        total = np.maximum(cuts.sum(1), 1e-300).T
        if found is None:
            found = np.broadcast_to(seen.sum(0) / total.mean(0) / len(seen), seen.shape)
        back = cuts.transpose(0, 2, 1)
        for _ in range(800):
            hoped = np.matmul(cuts, found.T[..., None])[..., 0].T
            part = np.divide(seen, hoped, out=np.zeros((len(seen), cases)), where=hoped > 0)
            found = found * np.matmul(back, part.T[..., None])[..., 0].T / total
    assert found is not None
    return found


def size_distribution(
    section: ThinSection,
    mineral: str | None = None,
    *,
    real: bool = False,
    correction: Literal["spheres", "blocks", "none"] = "spheres",
    shape: Sequence[float] | None = None,
    edges_um: Sequence[float] | None = None,
    per_decade: int = 5,
    least_grains: int = 2,
    particles: bool = False,
) -> dict[str, Any]:
    """Crystal size distribution: how many crystals of each size a cubic millimetre of rock holds.

    Without `mineral`, all the grains together. By default, only what a microscope shows is used: the diameters of the
    cuts, without the grains that touch the edge, the others counting for them. A cut is smaller than its grain, and large
    grains are cut more often: `correction="spheres"` undoes both, class by class, as Saltykov did for spheres; the sizes inside a class follow the law
    that the classes draw together. "blocks" does it
    for blocks turned at random, as Higgins (2000) for laths and sheets, of the proportions `shape`, such as `[1, 4, 5]`. "none"
    only divides by the size. A size is always the diameter of the ball of the same volume. `real=True` takes the real diameters instead, which only a simulation knows.

    Classes have the limits `edges_um`, or are `per_decade` for each factor of ten. The result holds, for each of them,
    `low_um`, `high_um`, the number of `grains` seen, `per_mm3` with its `per_mm3_error`, and `per_mm4`, the density of Marsh (1988): crystals by
    volume and by unit of size. `fit` is the straight line through the logarithm of `per_mm4`, weighted by the grains, over
    the classes with at least `least_grains`: `per_mm4_at_0`, `slope_per_mm`, `length_mm` (minus one over the slope) with
    `length_error_mm`, and `classes` used; None with fewer than two. Errors are one standard deviation of the counts, grains
    falling at random; they ignore what the correction supposes of the shape. On balls and on garnets of known sizes, the
    numbers fall within 10 % of the real ones in every class that holds a few hundred cuts, but the smallest.
    """
    if correction not in ("spheres", "blocks", "none"):
        raise RaylithError(f"correction must be 'spheres', 'blocks' or 'none', got {correction!r}")
    if (shape is not None) != (correction == "blocks"):
        raise RaylithError("correction='blocks' and shape=[short, middle, long] go together")
    if shape is not None and (len(shape) != 3 or not all(np.isfinite(v) and v > 0 for v in shape)):
        raise RaylithError("shape needs three lengths above 0, such as [1, 4, 5]")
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
        weight = weight * 1000 / sizes
        found = np.histogram(sizes, edges, weights=weight)[0] if len(edges) > 1 else found
    spread = np.histogram(sizes, edges, weights=weight**2)[0] if len(edges) > 1 else np.zeros(0)
    moved = np.diag(np.sqrt(spread))  # of each class, when the count of each is one deviation away
    if not real and correction != "none" and len(found):
        # Then again with each class one deviation above and below, to know how far the result can move.
        away = np.minimum(moved, found)
        every = _by_volume(np.hstack([found[:, None], found[:, None] + away, found[:, None] - away]), count, mm, shape)
        above, below = np.split(every[:, 1:], 2, axis=1)
        found, moved = every[:, 0], 0.5 * (above - below)
    density, error = found / np.diff(mm), np.sqrt((moved**2).sum(1))

    fit = None
    used = (count >= max(least_grains, 1)) & (found > 1e-9 * found.max(initial=0))
    if used.sum() > 1:
        middle = 0.5 * (mm[:-1] + mm[1:])
        slope, start = np.polyfit(middle[used], np.log(density[used]), 1, w=np.sqrt(count[used]))
        away = middle[used] - np.average(middle[used], weights=count[used])
        part = count[used] * away / (count[used] * away**2).sum()  # what each class weighs in the slope
        slope_error = np.sqrt(((part / found[used] @ moved[used]) ** 2).sum())
        fit = {"per_mm4_at_0": float(np.exp(start)), "slope_per_mm": float(slope),
               "length_mm": float(-1 / slope) if slope else None,
               "length_error_mm": float(slope_error / slope**2) if slope else None, "classes": int(used.sum())}
    return {"low_um": edges[:-1].tolist(), "high_um": edges[1:].tolist(), "grains": count.tolist(),
            "per_mm3": found.tolist(), "per_mm3_error": error.tolist(), "per_mm4": density.tolist(), "fit": fit}


def pores(
    section: ThinSection, *, least_px: int = 10, depth_um: float | None = None, points: int = 128
) -> dict[str, Any]:
    """Sizes, shapes and connections of the pores, as the section shows them. `ThinSection.pores` has one row for each.

    `share` of the area, all pores included. Then, for the pores of at least `least_px` pixels, since many are bits of one or
    two pixels: their number `pores`, how many are `whole` (away from the edge), and for these `diameter_um`, `aspect`, `circularity` and `solidity` (mean, d10, d50, d90, every pore counting the same).
    `largest`: part of the pore area that belongs to the largest. `crossing_x`, `crossing_y`: part that belongs to pores
    that join two opposite sides of the image. In the rock, pores also meet above and below: they are more connected than
    any section shows.

    With `depth_um`, `volume` tells how much more: the rock is known over this depth, the slide being in the middle, by voxels,
    `points` along the longest side. It holds `share`, `pores`, `largest`, `crossing_x`, `crossing_y` and `crossing_z` (from top to
    bottom), all by volume, `seen`, the pores of the plane in the middle, and `seen_joined`, those that are one pore with another
    of them elsewhere in the rock. Necks thinner than a voxel, `step_um`, are lost.
    """
    table = section.pores()
    height, width = section.mineral_map().shape
    share = float(table["area_px"].sum() / (width * height))
    kept = table["area_px"] >= least_px
    table = {name: values[kept] for name, values in table.items()}
    area, whole = table["area_px"].astype(float), ~table["cut"]
    total = area.sum()

    def part(which: np.ndarray) -> float:
        return float(area[which].sum() / total) if total else 0.0

    return {
        "share": share,
        "pores": len(area),
        "whole": int(whole.sum()),
        **{name: _quantiles(table[name][whole]) for name in ("diameter_um", "aspect", "circularity", "solidity")},
        "largest": float(area.max() / total) if total else 0.0,
        "crossing_x": part((table["left_px"] == 0) & (table["right_px"] == width - 1)),
        "crossing_y": part((table["top_px"] == 0) & (table["bottom_px"] == height - 1)),
        **({} if depth_um is None else {"volume": section._pore_network(depth_um, points)}),
    }


def contacts(
    section: ThinSection, *, leave_out: Sequence[str] = (), particles: bool = False
) -> dict[str, dict[str, dict[str, float | None]]]:
    """Which minerals touch, against what chance would give: `contacts(section)["quartz"]["biotite"]`.

    `length_um` is what the section shows, `expected_um` what it would be if every side of a contact met any other side at
    random, each mineral keeping its own length of contacts. `ratio` of the two: above 1 they gather, below 1 they avoid
    each other. A pair is written in both orders. `leave_out` ignores some minerals, such as "pore".

    `error` is the standard deviation to expect of the ratio from one section to the next: the section is divided into
    16 tiles, and each is left out in turn (block jackknife). None when a contact shows in fewer than 4 tiles: too few to
    tell. On five rocks cut 30 times, it was 0.7 to 1.3 times the real one. A ratio closer to 1 than two errors says nothing.
    """
    seen = section.stats(particles)["contacts_um"]
    unknown = set(leave_out) - set(section.minerals) - set(seen)
    if unknown:
        raise RaylithError(f"leave_out: no '{sorted(unknown)[0]}' in this section")
    names = [name for name in seen if name not in leave_out]
    length = np.array([[seen[a].get(b, 0.0) for b in names] for a in names]).reshape(len(names), -1)

    def ratios(length: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        # Two sides for each contact: one of a mineral with itself gives it both.
        sides = length.sum(-1) + np.diagonal(length, axis1=-2, axis2=-1)
        expected = sides[..., None] * sides[..., None, :] / np.maximum(sides.sum(-1), 1e-300)[..., None, None]
        expected = expected * np.where(np.eye(len(names), dtype=bool), 0.5, 1.0)
        return expected, np.divide(length, expected, out=np.zeros_like(length), where=expected > 0)

    rank = {name: k for k, name in enumerate(names)}
    kinds = np.array([rank.get(name, -1) for name in section.minerals])[section.mineral_map()]
    numbers = section.particle_map() if particles else section.grain_map()
    if particles:  # a fragment has one kind, whatever its minerals
        table = section.grains(True)
        for number, name in zip(table["grain"].tolist(), table["mineral"].tolist()):
            if name not in section.minerals:
                kinds[numbers == number] = rank.get(name, -1)
    # Sides of pixels between two grains in each tile, written in both orders.
    size, side = len(names), 4
    height, width = numbers.shape
    tile = (np.arange(height) * side // height)[:, None] * side + np.arange(width) * side // width
    parts = np.zeros((side**2, size, size))
    for one, two in ((np.s_[:, :-1], np.s_[:, 1:]), (np.s_[:-1], np.s_[1:])):
        a, b = kinds[one], kinds[two]
        met = ((numbers[one] != numbers[two]) | (a != b)) & (a >= 0) & (b >= 0)
        a, b, place = a[met], b[met], tile[one][met]
        np.add.at(parts, (place, a, b), 1)
        apart = a != b
        np.add.at(parts, (place[apart], b[apart], a[apart]), 1)
    without = ratios(parts.sum(0) - parts)[1]
    n = len(parts)
    error = np.sqrt((n - 1) / n * ((without - without.mean(0)) ** 2).sum(0))
    enough = (parts > 0).sum(0) >= 4
    expected, ratio = ratios(length)
    return {a: {b: {"length_um": float(length[i, j]), "expected_um": float(expected[i, j]), "ratio": float(ratio[i, j]),
                    "error": float(error[i, j]) if enough[i, j] else None}
                for j, b in enumerate(names) if expected[i, j] > 0}
            for i, a in enumerate(names) if (expected[i] > 0).any()}


def point_count(
    section: ThinSection,
    points: int = 300,
    *,
    of: Literal["mineral", "structure"] = "mineral",
    pattern: Literal["grid", "random"] = "grid",
    seed: int = 0,
    deviations: float = 2.0,
    trials: int = 200,
    sections: int = 0,
) -> dict[str, Any]:
    """Counts points as a petrographer does with a mechanical stage, and tells how wrong it is.

    About `points` points, on a square "grid" placed by `seed`, or at "random". `of="structure"` counts pores, grains,
    matrix and cracks instead of minerals. The result holds the number of `points` that fell in the section, `step_um`
    between them (None at random), and in `counts`, by name: `points`, `share`, `error` as usually quoted (`deviations`
    standard deviations of a binomial law, Van der Plas and Tobi, 1965), `true_share` over all the pixels, and
    `real_error`: the same number of deviations around the truth, found by counting again `trials` times elsewhere (None
    with 0). A real error above the quoted one means that the points are too close for the size of the grains. Neither
    tells how well one section stands for the rock: with `sections`, as many others are cut from the same rock, and `section_error`
    is that number of deviations between their true shares. A coarse rock needs a larger section, not more points.
    """
    if sections == 1 or sections < 0:
        raise RaylithError("sections must be 0, or at least 2 to compare them")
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

    def shares(other: ThinSection) -> np.ndarray:
        if of == "structure":
            return np.bincount(other.structure_map().ravel(), minlength=len(names)) / codes.size
        seen = np.bincount(other.mineral_map().ravel(), minlength=len(other.minerals)) / codes.size
        return np.array([sum(s for s, n in zip(seen, other.minerals) if n == name) for name in names])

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
    between = None
    if sections:
        between = deviations * np.std([shares(section.rock.cut(
            width, height, pixel_um=section.pixel_um, seed=section.seed + 1 + k, thickness_um=section.thickness_um,
            supersample=1)) for k in range(sections)], axis=0, ddof=1)
    return {
        "points": total,
        "step_um": float(step * section.pixel_um) if pattern == "grid" else None,
        "counts": {
            names[k]: {"points": int(found[k]), "share": float(share[k]), "error": float(error[k]),
                       "true_share": float(truth[k]), "real_error": None if real is None else float(real[k]),
                       "section_error": None if between is None else float(between[k])}
            for k in np.argsort(-truth, kind="stable") if truth[k] > 0
        },
    }


def _lines(numbers: np.ndarray, centre: tuple[int, int], reach: int) -> dict[tuple[int, int], np.ndarray] | None:
    """Middles of the pixel sides between each pair of grains around a corner, from that corner, within `reach`."""
    row, column = centre
    part = numbers[row - reach:row + reach, column - reach:column + reach]
    out: dict[tuple[int, int], list[np.ndarray]] = {}
    for first, second, shift in ((part[:, :-1], part[:, 1:], (0.5, 1.0)), (part[:-1], part[1:], (1.0, 0.5))):
        rows, columns = np.nonzero(first != second)
        places = np.stack([columns + shift[1], rows + shift[0]], 1) - reach
        near = (places**2).sum(1) <= reach**2
        for place, a, b in zip(places[near], first[rows, columns][near], second[rows, columns][near]):
            out.setdefault((min(a, b), max(a, b)), []).append(place)
    return {pair: np.array(places) for pair, places in out.items()} if len(out) == 3 else None


@cache
def _seen_angles(real_deg: float, turns: int = 360, slants: int = 400) -> dict[str, float]:
    """Angles between two planes `real_deg` apart as slides cut at random show them. A slide meets the edge where they join
    as often as the cosine of its slant."""
    # Even steps of cos^2 of the slant give each cut the right weight.
    cos = np.sqrt((np.arange(slants) + 0.5) / slants)[:, None]
    turn = 2 * np.pi * (np.arange(turns) + 0.5) / turns
    first, second = (np.arctan2(np.sin(a) * cos, np.cos(a)) for a in (turn, turn + np.radians(real_deg)))
    # Seen along the slide, a direction is drawn out down the slope.
    seen = np.degrees(second - first) % 360
    return {**(_quantiles(seen.ravel()) or {}), "std": float(seen.std())}


def junctions(
    section: ThinSection, *, reach_um: float | None = None, least_points: int = 6, particles: bool = False
) -> dict[str, Any]:
    """Points where three grains meet, and the angles between their contacts, for the balance of a rock at high
    temperature: 120 degrees between grains of one mineral, something else against another.

    A straight line is laid on each of the three contacts within `reach_um` of the point (8 pixels by default), over at
    least `least_points` sides of pixels. Points where a fourth grain comes nearer, or close to the edge, are left out.
    `junctions` is the number of points measured, `found` that of all of them, `per_mm2` counts all. `angle_deg` sums up the
    angles (mean, always 120, `std`, d10, d50, d90), and `histogram` counts them by steps of 10 degrees from 0 to 360. `by` has
    one entry for each `mineral` and the two `others` in front of it, the most frequent first, with the same summary of
    the angle inside that mineral.

    A slide cuts contacts at a slant: angles that are all 120 in the rock spread around 120 in the section. `balance_deg` gives
    what a slide shows in that case (Harker and Parker, 1945): 10 % of the angles below 95.4 and 10 % above 145.6, `std` 22. Pixels
    add some 3 degrees, more on small grains. A wider spread tells of a rock out of balance. When angles are not all alike, the
    middle one (d50) stays close to the real angle, the mean of many too.
    """
    numbers = (section.particle_map() if particles else section.grain_map()).astype(np.int64)
    height, width = numbers.shape
    reach = 8 if reach_um is None else round(reach_um / section.pixel_um)
    if reach < 3:
        raise RaylithError(f"reach_um must be at least 3 pixels, {3 * section.pixel_um:g} um here")
    table = section.grains(particles)
    # The first name of each grain: one that is partly replaced has two.
    kinds = dict(zip(table["grain"][::-1].tolist(), table["mineral"][::-1].tolist()))
    around = np.stack([numbers[:-1, :-1], numbers[:-1, 1:], numbers[1:, :-1], numbers[1:, 1:]])
    around.sort(0)
    many = (np.diff(around, axis=0) > 0).sum(0) >= 2
    found: dict[tuple[int, ...], list[tuple[int, int]]] = {}
    for row, column in (np.argwhere(many & (around[0] > 0)) + 1).tolist():
        three = tuple(np.unique(around[:, row - 1, column - 1]).tolist())
        places = found.setdefault(three, [])
        # Neighbouring corners show the same point.
        if all((row - r) ** 2 + (column - c) ** 2 > reach**2 for r, c in places):
            places.append((row, column))
    angles: list[tuple[str, tuple[str, ...], float]] = []
    measured = 0
    for three, places in found.items():
        for row, column in places:
            if len(three) != 3 or not (reach <= row <= height - reach and reach <= column <= width - reach):
                continue
            lines = _lines(numbers, (row, column), reach)
            if lines is None or min(map(len, lines.values())) < least_points:
                continue
            ways = []
            for pair, points in lines.items():
                middle = points.mean(0)
                along = np.linalg.eigh((points - middle).T @ (points - middle))[1][:, 1]
                along = along if along @ middle >= 0 else -along
                ways.append((np.degrees(np.arctan2(along[1], along[0])) % 360, pair))
            ways.sort()
            measured += 1
            for (a, first), (b, second) in zip(ways, ways[1:] + ways[:1]):
                inside = (set(first) & set(second)).pop()
                others = tuple(sorted(kinds.get(int(n), "") for n in set(three) - {inside}))
                angles.append((kinds.get(int(inside), ""), others, float((b - a) % 360)))

    def summary(values: list[float]) -> dict[str, float] | None:
        out = _quantiles(np.array(values))
        return out and {**out, "std": float(np.std(values))}

    groups: dict[tuple[str, tuple[str, ...]], list[float]] = {}
    for mineral, others, angle in angles:
        groups.setdefault((mineral, others), []).append(angle)
    everything = [a for _, _, a in angles]
    total = sum(map(len, found.values()))
    return {
        "found": total,
        "junctions": measured,
        "per_mm2": total / (width * height * section.pixel_um**2) * 1e6,
        "angle_deg": summary(everything),
        "balance_deg": _seen_angles(120),
        "histogram": np.histogram(everything, np.arange(0, 361, 10))[0].tolist(),
        "by": [{"mineral": mineral, "others": list(others), "junctions": len(values), "angle_deg": summary(values)}
               for (mineral, others), values in sorted(groups.items(), key=lambda g: (-len(g[1]), g[0]))],
    }


def misorientation(
    section: ThinSection, mineral: str | None = None, *, step_deg: float = 5, low_deg: float = 15, most_pairs: int = 100_000
) -> dict[str, Any]:
    """Angles between the crystals of one mineral that touch, against those of all its crystals, by mineral.

    The angle is the smallest turn that brings one crystal on the other, symmetry taken into account and twins left aside.
    For each mineral with contacts of its own (or `mineral` alone): `contacts`, their `length_um`; `angle_deg` for
    `neighbors`, weighted by the length, and for all `pairs` (at most `most_pairs`, drawn at random): mean, d10, d50, d90;
    `low_share`, part of the length below `low_deg`, where one crystal is broken into subgrains; `histogram_deg`, limits of the
    classes of `step_deg`, with the share of the `neighbors` and of the `pairs` in each. Neighbours more alike than pairs tell of
    recrystallization or of clusters.
    """
    if step_deg <= 0 or most_pairs < 1:
        raise RaylithError("step_deg must be above 0 and most_pairs at least 1")
    if mineral is not None and mineral not in section.minerals:
        raise RaylithError(f"no '{mineral}' in this section")
    out = {}
    for name in [mineral] if mineral else section.minerals:
        found = section._misorientations(name, most_pairs)
        if found is None or not found[0]:
            continue
        lengths, near = np.array(found[0]).T
        pairs = np.array(found[1])
        # The largest angle that a crystal allows is below 180.
        edges = np.arange(0, max(near.max(), pairs.max(initial=0)) + step_deg, step_deg)
        order = np.argsort(near)
        middle = (np.cumsum(lengths[order]) - 0.5 * lengths[order]) / lengths.sum()
        d10, d50, d90 = np.interp([0.1, 0.5, 0.9], middle, near[order])
        out[name] = {
            "contacts": len(near),
            "length_um": float(lengths.sum()),
            "low_share": float(lengths[near < low_deg].sum() / lengths.sum()),
            "neighbors": {"mean": float(np.average(near, weights=lengths)), "d10": float(d10), "d50": float(d50),
                          "d90": float(d90)},
            "pairs": _quantiles(pairs),
            "histogram_deg": edges.tolist(),
            "neighbors_share": (np.histogram(near, edges, weights=lengths)[0] / lengths.sum()).tolist(),
            "pairs_share": (np.histogram(pairs, edges)[0] / max(len(pairs), 1)).tolist(),
        }
    return out


def lattice(section: ThinSection, mineral: str | None = None) -> dict[str, Any]:
    """How the crystals of each mineral are turned: the entry `lattice` of `stats`, by mineral.

    `j_index` is 1 at random and grows as they line up; with fewer than some 50 `grains`, chance alone moves it far above or below 1.
    `m_index` goes from 0 at random to 1.
    `axes` tell which axis gathers, where, and how: `point`, `girdle` and `random` add up to 1. In a folded rock the crystals follow
    the fold, so that the section as a whole looks less lined up than each limb.
    """
    found = {name: s["lattice"] for name, s in section.stats()["minerals"].items() if s["lattice"]}
    if mineral is not None and mineral not in found:
        raise RaylithError(f"no crystal of '{mineral}' in this section")
    return found if mineral is None else {mineral: found[mineral]}


def cracks(section: ThinSection, *, near_um: float | None = None, least_um: float = 0.0) -> dict[str, Any]:
    """Cracks one by one, and the grains that they break.

    A crack is what `fracture_map` numbers: where some meet, each goes on along the straightest way, if it turns by less than
    the setting `measure.crack_turn_deg`. `networks` counts those that touch as one. Each is `along` the contacts if at
    least half of it lies within `near_um` of one (1.5 pixels by default), else `through` several grains if two or more hold a
    tenth of it each, else `inside` one grain. For each kind and for `all`: `cracks`, `length_mm`, `share` of the length,
    `length_um` of one crack (mean, d10, d50, d90). Those shorter than `least_um` are left out. `broken`, by mineral: number of
    `grains` outside the matrix, share of them with a crack, and share weighted by their area. `crushed`: contacts turned to
    powder, which are none of these cracks: their `length_mm` and `share` of all contacts.
    """
    numbers, lengths_ = section._fractures()
    lengths = np.array(lengths_)
    grains = section.grain_map().astype(np.int64)
    at = numbers > 0
    label = numbers[at].astype(np.int64) - 1
    count = len(lengths)
    pixels = np.bincount(label, minlength=count)
    # A dot has no length of its own once thinned.
    lengths = np.maximum(lengths, np.sqrt(pixels) * section.pixel_um)
    close = section.distance_map()[at] <= (1.5 * section.pixel_um if near_um is None else near_um)
    along = np.bincount(label, close, minlength=count) >= 0.5 * pixels
    held = np.unique(np.stack([label, grains[at]]), axis=1, return_counts=True)
    much = (held[0][1] > 0) & (held[1] >= 0.1 * pixels[held[0][0]])
    through = np.bincount(held[0][0][much], minlength=count) >= 2
    kept = lengths >= least_um
    kinds = {"all": kept, "inside": kept & ~along & ~through, "through": kept & ~along & through, "along": kept & along}
    whole = lengths[kept].sum()
    out: dict[str, Any] = {
        kind: {"cracks": int(chosen.sum()), "length_mm": float(lengths[chosen].sum() / 1000),
               "share": float(lengths[chosen].sum() / whole) if whole else 0.0, "length_um": _quantiles(lengths[chosen])}
        for kind, chosen in kinds.items()}
    table = section.grains()
    broken = np.isin(table["grain"], np.unique(grains[at][kept[label]]))
    out["networks"] = int(section.fracture_map(networks=True).max(initial=0))
    contact = section.boundary_map()
    powder = section.crushed_map()[contact] > section.rock.settings["measure"]["crack_level"]
    share = float(powder.mean()) if powder.size else 0.0
    stats = section.stats()["contacts_mm_per_mm2"] * grains.size * section.pixel_um**2 / 1e6
    out["crushed"] = {"length_mm": share * stats, "share": share}
    out["broken"] = {}
    for name in sorted(set(table["mineral"].tolist())):
        mine = (table["mineral"] == name) & ~table["matrix"]
        if mine.any():
            area = table["area_um2"]
            out["broken"][name] = {"grains": int(mine.sum()), "share": float(broken[mine].mean()),
                                   "area_share": float(area[mine & broken].sum() / area[mine].sum())}
    return out


def inside(section: ThinSection, *, level: float = 0.05) -> dict[str, dict[str, float]]:
    """What the crystals hold, by mineral, in shares of its area: `twinned`, `lamellae`, `myrmekite` and `replaced` (counted with
    the mineral that has grown there), `mica` flakes, `held` small crystals of `phases.inclusions`, and where the density added by alteration, cleavages, cracks and
    inclusions passes `level`: `altered`, `cleaved`, `cracked`, `included`."""
    if level <= 0:
        raise RaylithError("level must be above 0")
    kinds, intergrowth = section.mineral_map(), section.intergrowth_map()
    masks = {
        "twinned": section.twin_map() > 0,
        **{name: intergrowth == code for code, name in enumerate(("lamellae", "myrmekite", "replaced", "mica", "held"), 1)},
        "altered": section.alteration_map() > level, "cleaved": section.cleavage_map() > level,
        "cracked": section.crack_map() > level, "included": section.inclusion_map() > level,
    }
    area = np.bincount(kinds.ravel(), minlength=len(section.minerals))
    counts = {name: np.bincount(kinds[mask], minlength=len(area)) for name, mask in masks.items()}
    return {mineral: {name: float(count[k] / area[k]) for name, count in counts.items()}
            for k, mineral in enumerate(section.minerals) if area[k] and mineral not in VOIDS}


def _gabbroic(plagioclase: float, ortho: float, clino: float, olivine: float, hornblende: float) -> str:
    """Name of a gabbro in the wide sense (Streckeisen, 1976), by its parts of any sum. Less than 5 % of a mineral does not count."""
    total = plagioclase + ortho + clino + olivine + hornblende
    if not total or plagioclase < 0.1 * total:
        return "gabbro"
    ortho, clino, olivine, hornblende = (v if v >= 0.05 * total else 0.0 for v in (ortho, clino, olivine, hornblende))
    if hornblende > ortho + clino + olivine:
        return "hornblende gabbro"
    if olivine and not ortho + clino:
        return "troctolite"
    kind = "gabbro" if not ortho else "norite" if not clino else "gabbronorite"
    return f"olivine {kind}" if olivine else kind


def _granitic(q: float, p: float, dark: float, anorthite: float, volcanic: bool) -> str:
    """Name in the upper half of the QAPF diagram (Streckeisen, 1976, 1979): shares of quartz and of plagioclase among feldspars."""
    basic = "gabbro" if anorthite > 0.5 else "diorite"
    if q > 0.6:
        return "quartzolite" if q > 0.9 else "quartz-rich granitoid"
    if volcanic:
        if q > 0.2:
            return "alkali feldspar rhyolite" if p < 0.1 else "rhyolite" if p < 0.65 else "dacite"
        name = ("alkali feldspar trachyte" if p < 0.1 else "trachyte" if p < 0.35 else "latite" if p < 0.65 else
                "basalt or andesite")
        return name if q < 0.05 or p >= 0.65 else f"quartz {name}"
    if q > 0.2:
        return ("alkali feldspar granite" if p < 0.1 else "syenogranite" if p < 0.35 else "monzogranite" if p < 0.65 else
                "granodiorite" if p < 0.9 else "tonalite")
    if p >= 0.9 and dark < 0.1:
        return "anorthosite" if q < 0.05 else "quartz anorthosite"
    name = ("alkali feldspar syenite" if p < 0.1 else "syenite" if p < 0.35 else "monzonite" if p < 0.65 else
            f"monzo{basic}" if p < 0.9 else basic)
    return name if q < 0.05 else f"quartz {name}"


def _ultramafic(olivine: float, ortho: float, clino: float) -> str:
    """Name of a rock made of olivine and pyroxenes (Streckeisen, 1976)."""
    if olivine > 0.9:
        return "dunite"
    if olivine > 0.4:
        return "harzburgite" if clino < 0.05 else "wehrlite" if ortho < 0.05 else "lherzolite"
    kind = ("orthopyroxenite" if ortho > 0.9 * (ortho + clino) else "clinopyroxenite" if clino > 0.9 * (ortho + clino) else
            "websterite")
    return kind if olivine < 0.05 else f"olivine {kind}"


def real_sizes(section: ThinSection, *, particles: bool = False) -> dict[str, Any]:
    """What no microscope tells: real shares and sizes in the rock, beside those seen. The same as `ThinSection.true_stats`."""
    return section.true_stats(particles)


def rock_name(
    section: ThinSection, *, scheme: Literal["qapf", "volcanic", "folk"] = "qapf", least_albite: float = 0.05,
    least_share: float = 0.25,
) -> dict[str, Any]:
    """Name that the shares of the minerals give, by the usual diagrams. Which diagram fits is for you to say.

    `qapf`: plutonic rocks (Streckeisen, 1976), with those of the gabbros (norite, troctolite) and, above 90 % of dark minerals, of
    the ultramafic rocks. `volcanic`: the
    same for lavas (1979), crystals only. `folk`: sandstones, by quartz, feldspars and fragments of rock (1980), each
    fragment being counted whole, matrix and cement left out, even of the same mineral as the grains; None when they fill less than `least_share` of the section. Plagioclase with less anorthite than `least_albite` counts as an alkali
    feldspar, as do the lamellae of a perthite. The result holds the `name` (None when nothing counts) and the `shares` used.
    It is the name of this section: a coarse rock needs several.
    """
    if scheme not in ("qapf", "volcanic", "folk"):
        raise RaylithError(f"scheme must be 'qapf', 'volcanic' or 'folk', got {scheme!r}")
    kinds = section.mineral_map()
    masks = {name: kinds == code for code, name in enumerate(section.minerals) if name not in VOIDS}

    def area(*names: str) -> float:
        return float(sum(int(masks[n].sum()) for n in names if n in masks))

    if scheme == "folk":
        table = section.grains(particles=True)
        kept = ~table["matrix"]
        kept &= ~np.array(section._mosaic(table["grain"].tolist()), dtype=bool)
        known = np.isin(table["mineral"], section.minerals)
        mineral = {n: float(table["area_px"][kept & (table["mineral"] == n)].sum()) for n in section.minerals}
        q = mineral.get("quartz", 0.0)
        f = sum(mineral.get(n, 0.0) for n in ("plagioclase", *ALKALI))
        r = float(table["area_px"][kept & ~known].sum())
        total = q + f + r
        if total <= least_share * kinds.size:
            return {"name": None, "shares": {}}
        q, f, r = q / total, f / total, r / total
        if q >= 0.95:
            name = "quartzarenite"
        elif q >= 0.75:
            name = "subarkose" if f >= r else "sublitharenite"
        else:
            name = ("arkose" if f > 3 * r else "lithic arkose" if f >= r else "feldspathic litharenite" if 3 * f > r else
                    "litharenite")
        return {"name": name, "shares": {"quartz": q, "feldspars": f, "fragments": r}}
    whole = area(*masks)
    if not whole:
        return {"name": None, "shares": {}}
    composition = section.composition_map()
    plagioclase = masks.get("plagioclase", np.zeros(kinds.shape, bool))
    albite = (plagioclase & (composition < least_albite)) | (plagioclase & (section.intergrowth_map() == 1))
    p = float((plagioclase & ~albite).sum())
    a = area(*ALKALI) + float(albite.sum())
    q = area("quartz")
    dark = 1 - (q + a + p + area("muscovite", "apatite")) / whole
    shares = {"dark": dark}
    if dark > 0.9:
        olivine, ortho, clino = area("olivine", "lizardite", "antigorite"), area("orthopyroxene"), area("augite")
        total, hornblende = olivine + ortho + clino, area("hornblende")
        if total + hornblende < 0.5 * whole:
            return {"name": None, "shares": shares}
        if hornblende > 0.05 * (total + hornblende):
            shares |= {name: v / (total + hornblende) for name, v in
                       (("olivine", olivine), ("pyroxenes", ortho + clino), ("hornblende", hornblende))}
            o, h = shares["olivine"], shares["hornblende"]
            if o > 0.4:
                return {"name": "dunite" if o > 0.9 else "hornblende peridotite", "shares": shares}
            kind = "hornblendite" if h > 0.9 else "pyroxene hornblendite" if h > 0.5 else "hornblende pyroxenite"
            return {"name": kind if o < 0.05 else f"olivine {kind}", "shares": shares}
        shares |= {"olivine": olivine / total, "orthopyroxene": ortho / total, "clinopyroxene": clino / total}
        return {"name": _ultramafic(olivine / total, ortho / total, clino / total), "shares": shares}
    q, a, p = q / (q + a + p), a / (q + a + p), p / (q + a + p)
    mean = composition[plagioclase & ~albite]
    anorthite = float(np.nanmean(mean)) if np.isfinite(mean).any() else 0.0
    shares |= {"quartz": q, "alkali_feldspar": a, "plagioclase": p, "anorthite": anorthite}
    name = _granitic(q, p / (a + p) if a + p else 0.0, dark, anorthite, scheme == "volcanic")
    if name in ("gabbro", "quartz gabbro"):
        parts = [area(m) for m in ("orthopyroxene", "augite", "olivine", "hornblende")]
        name = name.replace("gabbro", _gabbroic(float((plagioclase & ~albite).sum()), *parts))
    return {"name": name, "shares": shares}


def _outline(inside: np.ndarray) -> np.ndarray:
    """Outer contour of a grain, clockwise in the image: middles of the sides of its pixels, as x + iy."""
    padded = np.pad(inside, 1)
    ways: dict[tuple[int, int], list[tuple[int, int]]] = {}
    # Sides with the grain on their right.
    for (dy, dx), start, end in (((-1, 0), (0, 0), (0, 1)), ((0, 1), (0, 1), (1, 1)),
                                 ((1, 0), (1, 1), (1, 0)), ((0, -1), (1, 0), (0, 0))):
        rows, columns = np.nonzero(padded & ~np.roll(padded, (-dy, -dx), (0, 1)))
        for y, x in zip(rows.tolist(), columns.tolist()):
            ways.setdefault((y + start[0], x + start[1]), []).append((y + end[0], x + end[1]))
    longest: list[tuple[int, int]] = []
    while ways:
        first = at = next(iter(ways))
        loop, came = [], (0, 0)
        while True:
            # Where two pixels touch by a corner, the contour stays on its own side.
            options = ways[at]
            right = (at[0] + came[1], at[1] - came[0])
            following = options.pop(options.index(right) if right in options else 0)
            if not options:
                del ways[at]
            loop.append(at)
            came, at = (following[0] - at[0], following[1] - at[1]), following
            if at == first:
                break
        longest = max(longest, loop, key=len)
    corners = np.array([x + 1j * y for y, x in longest])
    return 0.5 * (corners + np.roll(corners, -1))


def _round_circle(points: np.ndarray) -> float:
    """Radius of the smallest circle around some points."""
    centre, step = points.mean(), 1.0
    for k in range(400):  # Badoiu and Clarkson (2003): goes to the farthest point by smaller and smaller steps
        step = 1 / (k + 2)
        centre += step * (points[np.abs(points - centre).argmax()] - centre)
    return float(np.abs(points - centre).max())


def _rounded(inside: np.ndarray, smoothing: float) -> tuple[float, float, float]:
    """Roundness, sphericity, and radius in pixels of the largest circle inside."""
    outline = _outline(inside)
    rows, columns = np.nonzero(inside)
    pixels = columns + 1.5 + 1j * (rows + 1.5)
    pixels = pixels[:: max(1, len(pixels) // 1500)]
    inner = max(float(np.abs(part[:, None] - outline).min(1).max()) for part in np.array_split(pixels, 8))
    # Even steps along the contour, then a Gaussian that wipes the steps of the pixels.
    lengths = np.abs(np.diff(outline, append=outline[:1]))
    at = np.concatenate([[0], np.cumsum(lengths)])
    count = 256
    even = np.linspace(0, at[-1], count, endpoint=False)
    contour = np.interp(even, at, np.append(outline, outline[0]))
    waves = np.fft.fftfreq(count, 1 / count) * 2 * np.pi
    width = smoothing * inner / (at[-1] / count) / count
    spectrum = np.fft.fft(contour) * np.exp(-0.5 * (waves * width) ** 2)
    first, second = np.fft.ifft(1j * waves * spectrum), np.fft.ifft(-(waves**2) * spectrum)
    bend = (first.conj() * second).imag / np.abs(first) ** 3
    # Corners: tops of the curvature that bend more than the inner circle.
    top = (bend >= np.roll(bend, 1)) & (bend > np.roll(bend, -1)) & (bend * inner > 1)
    round_ = float(np.minimum(1 / (bend[top] * inner), 1).mean()) if top.any() else 1.0
    return round_, min((inner / _round_circle(outline)) ** 0.5, 1.0), inner


@cache
def _steps(inner: int, smoothing: float) -> float:
    """How much the steps of the pixels alone bend the outline of a disc of this radius in pixels, as 1 / roundness - 1."""
    y, x = np.mgrid[-inner - 2:inner + 3, -inner - 2:inner + 3]
    places = ((0.0, 0.0), (0.5, 0.5), (0.5, 0.0), (0.25, 0.1), (0.4, 0.2))
    return float(np.mean([1 / _rounded(np.hypot(x - a, y - b) <= inner, smoothing)[0] - 1 for a, b in places]))


def _without_steps(round_: float, inner: float, smoothing: float) -> float:
    """Roundness without what a disc of the same size loses to its pixels: the two unevennesses add like independent errors."""
    bend = 1 / round_ - 1
    return 1 / (1 + max(bend**2 - _steps(max(round(inner), 3), smoothing) ** 2, 0) ** 0.5)


def roundness(
    section: ThinSection,
    mineral: str | None = None,
    *,
    least_px: int = 30,
    smoothing: float = 0.15,
    particles: bool = True,
) -> dict[str, Any]:
    """Roundness and sphericity of the outlines of the grains, for sands and sandstones.

    `roundness` follows Wadell (1932): mean radius of the corners over that of the largest circle inside, 1 without corners.
    `sphericity` is the square root of the largest circle inside over the smallest around (Riley, 1941): 1 for a disc.
    Grains that touch the edge, belong to the matrix, or whose disc of equal area is less than `least_px` pixels wide are
    left out. Contours are first smoothed over `smoothing` times the inner circle, to wipe the steps of the pixels: a
    perfect corner then counts for about as much and not for 0. What the steps still add is measured on a disc of the same size
    and taken away. On known outlines, the result is then right within 0.08 on average from 30 pixels across; below, sharp corners look
    rounder than they are, and `too_small` says how many grains were left out for this reason: use smaller pixels, not a smaller
    `least_px`. Compare only results with the same values.

    `all`, and `minerals` by name, hold the number of `grains` and the two measures (mean, d10, d50, d90). With `particles`,
    a fragment of rock counts as one grain.
    """
    if least_px < 20 or not 0.03 <= smoothing <= 0.5:
        raise RaylithError("least_px must be at least 20, and smoothing between 0.03 and 0.5")
    table = section.grains(particles)
    numbers = section.particle_map() if particles else section.grain_map()
    whole = ~table["cut"] & ~table["matrix"]
    if mineral is not None:
        if mineral not in table["mineral"]:
            raise RaylithError(f"no grain of '{mineral}' in this section")
        whole &= table["mineral"] == mineral
    kept = whole & (table["area_px"] >= np.pi / 4 * least_px**2)
    rows = []
    done = set()
    for k in np.flatnonzero(kept):
        number = int(table["grain"][k])
        if number in done:  # partly replaced: one outline for its two minerals
            continue
        done.add(number)
        left, top, right, bottom = (int(table[f"{side}_px"][k]) for side in ("left", "top", "right", "bottom"))
        round_, sphere, inner = _rounded(numbers[top:bottom + 1, left:right + 1] == number, smoothing)
        rows.append((str(table["mineral"][k]), _without_steps(round_, inner, smoothing), sphere))

    def summary(chosen: list[tuple[str, float, float]]) -> dict[str, Any]:
        return {"grains": len(chosen), "roundness": _quantiles(np.array([r[1] for r in chosen])),
                "sphericity": _quantiles(np.array([r[2] for r in chosen]))}

    return {"all": summary(rows), "too_small": len(set(table["grain"][whole & ~kept].tolist()) - done),
            "minerals": {name: summary([r for r in rows if r[0] == name]) for name in sorted({r[0] for r in rows})}}


#: Those that a simulation and the command line can ask for by name.
MEASURES: dict[str, Callable[..., dict[str, Any]]] = {
    "size_distribution": size_distribution, "pores": pores, "contacts": contacts, "point_count": point_count,
    "junctions": junctions, "lattice": lattice, "misorientation": misorientation,
    "cracks": cracks, "inside": inside, "roundness": roundness, "rock_name": rock_name,
    "real_sizes": real_sizes,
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
    found = Problems()
    if name not in MEASURES:
        found.add(f"{place}.{name}" if place else name, "unknown measure", name, meant(name, MEASURES))
        found.tell()
    place = f"{place}.{name}" if place else name
    known = {k: v for k, v in get_type_hints(MEASURES[name]).items() if k not in ("section", "return")}
    if found.names(place, options or {}, known):
        for option, value in (options or {}).items():
            if option in known and not _fits(value, known[option]):
                found.add(f"{place}.{option}", f"must be {_told(known[option])}, got {value!r}", value)
    found.tell()
    return dict(options or {})


def run(section: ThinSection, name: str, options: dict[str, Any] | None = None) -> dict[str, Any]:
    """The measure called `name`, with its options: what files and the command line use."""
    options = check(name, options)
    try:
        return MEASURES[name](section, **options)
    except RaylithError as e:
        raise RaylithError(f"{name}: {e}") from None
