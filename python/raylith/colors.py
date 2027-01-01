"""The maps in colours, to look at them. The maps themselves are numbers: these pictures are for the eye, not for a computation."""
from __future__ import annotations

import re
from collections.abc import Iterable
from typing import Any

import numpy as np
from PIL import Image, ImageDraw, ImageFont

from ._raylith import RaylithError, ThinSection
from .files import NUMBERED, ranks
from .problems import meant

#: One colour for each mineral, the same in every rock.
MINERALS = {
    "quartz": "#3d6fb6", "plagioclase": "#4aa37a", "orthoclase": "#d98cb3", "microcline": "#c5d86d", "biotite": "#8d5a2b",
    "muscovite": "#f08a5d", "chlorite": "#7fb069", "penninite": "#2f7f6f", "olivine": "#a3a800", "augite": "#8c6bb1",
    "orthopyroxene": "#b5838d", "hornblende": "#1f6f43", "garnet": "#c1121f", "staurolite": "#ff9f1c", "andalusite": "#f4acb7",
    "kyanite": "#4361ee", "sillimanite": "#b8c0ff", "tourmaline": "#5f0f40", "epidote": "#dbe64c", "calcite": "#e9b44c",
    "apatite": "#00a6a6", "zircon": "#ff006e", "lizardite": "#94d2bd", "antigorite": "#0a9396", "iddingsite": "#bb3e03",
    "sphalerite": "#9c6644", "pyrite": "#ffd60a", "chalcopyrite": "#e09f3e", "bornite": "#9d4edd", "galena": "#8d99ae",
    "tennantite": "#577590", "ilmenite": "#6d597a", "magnetite": "#2a1420", "pore": "#5ec4d8", "air": "#ffffff",
}
#: Maps whose numbers are names, in the order of these numbers.
CLASSES = {
    "structure": {"pore": "#5ec4d8", "grain": "#e9b44c", "matrix or cement": "#7f8c8d", "crack": "#a3195b"},
    "boundary": {"grain": "#f7f5f3", "contact": "#2a1420"},
    "outline": {"grain": "#f7f5f3", "contact": "#2a1420"},
    "twin": {"the crystal": "#e9b44c", "first twin": "#a3195b", "second twin": "#4aa37a", "both, or third": "#8c6bb1"},
    "intergrowth": {"none": "#2a1420", "lamellae": "#e9b44c", "myrmekite": "#a3195b", "replaced": "#5ec4d8", "white mica": "#4aa37a", "held inside": "#f0803c"},
}
FIRE = ("#1d1147", "#a3195b", "#f0803c", "#fdf3c0")
SEA = ("#ffffff", "#3d6fb6", "#1d1147")
INK = ("#ffffff", "#c9a9b8", "#2a1420")
RUST = ("#ffffff", "#e9b44c", "#8a3a12")
#: Maps that measure: colours, first and last value (None: those of the map, its extreme hundredths left out), unit.
SCALES: dict[str, tuple[tuple[str, ...], float | None, float | None, str]] = {
    "distance": (SEA, 0, None, "um"), "purity": (FIRE, 0, 1, ""), "thickness": (FIRE, None, None, "um"),
    "birefringence": (FIRE, 0, None, ""), "retardation": (FIRE, 0, None, "nm"), "misorientation": (FIRE, 0, None, "degrees"),
    "composition": (FIRE, None, None, ""), "cleavage": (INK, 0, 0.3, ""), "crack": (INK, 0, 0.6, ""), "crushed": (INK, 0, 0.6, ""),
    "inclusion": (INK, 0, 0.15, ""), "alteration": (RUST, 0, 0.6, ""),
}
#: Maps of directions, whose colours come back to the start after a turn of so many degrees.
TURNS = {"extinction": 90, "slow": 180, "optic_axis": 360}
#: Where a map says nothing.
NOTHING = "#ebebeb"
ZERO = {"grain": "pore", "particle": "pore", "pore": "no pore", "fracture": "no crack"}
WHAT = {"grain": "one colour for each grain", "particle": "one colour for each grain or piece of rock",
        "pore": "one colour for each pore", "fracture": "one colour for each crack"}


def _rgb(code: str) -> np.ndarray:
    return np.array([int(code[i : i + 2], 16) for i in (1, 3, 5)], np.uint8)


def check_colors(colors: Any, minerals: Iterable[str]) -> dict[str, str]:
    """The colours asked, by name of a mineral or of a class of `CLASSES`, or an error that says what is wrong."""
    if not isinstance(colors, dict):
        raise RaylithError(f"colors: must hold names and colours, such as {{quartz: '#3d6fb6'}}, got {colors!r}")
    known = {*MINERALS, *minerals, *(name for names in CLASSES.values() for name in names)}
    for name, color in colors.items():
        if name not in known:
            hint = meant(str(name), sorted(known))
            raise RaylithError(f"colors: unknown name '{name}'" + (f", {hint}" if hint else ""))
        if not re.fullmatch("#[0-9a-fA-F]{6}", str(color)):
            raise RaylithError(f"colors: {name}: {color!r} is not a colour such as '#3d6fb6'")
    return colors


def _of_mineral(name: str, chosen: dict[str, str]) -> np.ndarray:
    code = {**MINERALS, **chosen}.get(name)
    if code:
        return _rgb(code)
    # A mineral of the user: a colour drawn from its name, always the same.
    return np.random.default_rng(list(name.encode())).integers(50, 230, 3).astype(np.uint8)


def _known(values: np.ndarray, known: np.ndarray, colors: np.ndarray) -> np.ndarray:
    return np.where(known[..., None], colors, _rgb(NOTHING)).astype(np.uint8)


def _ramp(t: np.ndarray, colors: tuple[str, ...]) -> np.ndarray:
    """Colours of values from 0 to 1."""
    stops = np.array([_rgb(c) for c in colors], float)
    t = np.clip(t, 0, 1) * (len(stops) - 1)
    k = np.minimum(t.astype(int), len(stops) - 2)
    return stops[k] + (stops[k + 1] - stops[k]) * (t - k)[..., None]


def _turn(values: np.ndarray, period: float) -> np.ndarray:
    angle = 2 * np.pi * values / period
    return np.stack([127 + 110 * np.cos(angle - k * 2 * np.pi / 3) for k in range(3)], -1)


def _short(value: float) -> str:
    return f"{value:.3g}"


def paint(name: str, values: np.ndarray, minerals: dict[int, str] | None = None, *, colors: dict[str, str] | None = None,
          low: float | None = None, high: float | None = None) -> tuple[np.ndarray, list[tuple[Any, str]]]:
    """A map in colours, (height, width, 3) uint8, and its legend: pairs of a colour and its name, or of a band of colours and its two ends.

    `minerals` names the codes of a map of minerals. `low` and `high`: the values that take the first and the last colour, in a map
    that measures."""
    chosen = colors or {}
    if (low is not None or high is not None) and name not in SCALES:
        raise RaylithError(f"low and high are for the maps that measure: {', '.join(SCALES)}")
    if name == "mineral":
        names = minerals or {}
        table = np.zeros((256, 3), np.uint8)
        for code, mineral in names.items():
            table[code] = _of_mineral(mineral, chosen)
        codes, count = np.unique(values, return_counts=True)
        seen = [int(c) for _, c in sorted(zip(-count, codes))]
        return table[values], [(table[c], names.get(c, str(c))) for c in seen]
    if name in CLASSES:
        classes = {n: chosen.get(n, c) for n, c in CLASSES[name].items()}
        table = np.array([_rgb(c) for c in classes.values()])
        codes = values.astype(np.uint8)
        return table[codes], [(table[c], list(classes)[c]) for c in np.unique(codes)]
    if name in NUMBERED:
        values = ranks(values)
        table = np.random.default_rng(4).integers(60, 250, (int(values.max(initial=0)) + 1, 3), dtype=np.uint8)
        table[0] = 255
        legend: list[tuple[Any, str]] = [(None, WHAT[name])]
        return table[values], legend + ([(table[0], ZERO[name])] if (values == 0).any() else [])
    values = values.astype(float)
    known = np.isfinite(values if values.ndim == 2 else values[..., 0])
    empty: list[tuple[Any, str]] = [] if known.all() else [(_rgb(NOTHING), "nothing to say")]
    if name in ("orientation", "quaternion"):
        v = np.where(known[..., None], values, 0)
        if name == "quaternion":
            out = 127 + 120 * v[..., 1:]
        else:
            out = np.stack([_turn(v[..., 0], 360)[..., 0], _ramp(v[..., 1] / 180, FIRE)[..., 0], _turn(v[..., 2], 360)[..., 1]], -1)
        return _known(values, known, out), [(None, "one colour for each direction of the crystal"), *empty]
    if name in TURNS:
        period = TURNS[name]
        v = np.where(known[..., None], values.reshape(*known.shape, -1), 0)
        out = _turn(v[..., 0], period)
        if v.shape[-1] > 1:  # the dip darkens
            out = out * (0.45 + 0.55 * np.cos(np.radians(v[..., 1:2])))
            empty = [(None, "darker: it dips more"), *empty]
        band = _turn(np.linspace(0, period, 160), period).astype(np.uint8)
        return _known(values, known, out), [(band, f"0|{period} degrees"), *empty]
    ramp, first, last, unit = SCALES[name]
    inside = values[known]
    if low is None:
        low = first if first is not None else float(np.quantile(inside, 0.01)) if inside.size else 0.0
    if high is None:
        high = last if last is not None else float(np.quantile(inside, 0.99)) if inside.size else 1.0
    if not np.isfinite([low, high]).all() or high < low:
        raise RaylithError(f"low must be below high, got {low} and {high}")
    out = _ramp((np.where(known, values, low) - low) / max(high - low, 1e-12), ramp)
    beyond = " or more" if inside.size and inside.max() > high * (1 + 1e-6) else ""
    band = _ramp(np.linspace(0, 1, 160), ramp).astype(np.uint8)
    return _known(values, known, out), [(band, f"{_short(low)}|{_short(high)}{f' {unit}' if unit else ''}{beyond}"), *empty]


def with_legend(image: np.ndarray, title: str, legend: list[tuple[Any, str]]) -> np.ndarray:
    """The same picture, with the meaning of its colours below. The map keeps its pixels, from the top left."""
    height, width = image.shape[:2]
    wide = max(width, 260)
    size = int(np.clip(wide / 32, 12, 40))
    font = ImageFont.load_default(size)
    pad, line, box = size // 2, round(size * 1.7), size
    # Where each entry goes: from left to right, on a new line when there is no room left.
    places, x, y = [], pad, pad + line
    for mark, text in legend:
        first, _, last = text.partition("|")
        long = font.getlength(first) + (font.getlength(last) + 6 * size + 2 * pad if last else 0) + (0 if mark is None or last else box + pad)
        if x > pad and x + long > wide - pad:
            x, y = pad, y + line
        places.append((x, y, mark, first, last))
        x += int(long) + 2 * size
    sheet = Image.new("RGB", (wide, height + y + line + pad // 2), "white")
    sheet.paste(Image.fromarray(image), (0, 0))
    draw = ImageDraw.Draw(sheet)
    draw.text((pad, height + pad), title, fill="#4a0d2b", font=font)
    for x, y, mark, first, last in places:
        y += height
        if last:
            draw.text((x, y), first, fill="#2a1420", font=font)
            x += int(font.getlength(first)) + pad
            band = Image.fromarray(np.broadcast_to(mark, (1, *mark.shape)).copy()).resize((6 * size, box))
            sheet.paste(band, (x, y + size // 6))
            draw.rectangle((x, y + size // 6, x + 6 * size, y + size // 6 + box), outline="#9a8a92")
            x += 6 * size + pad
            first = last
        elif mark is not None:
            draw.rectangle((x, y + size // 6, x + box, y + size // 6 + box), fill=tuple(int(c) for c in mark), outline="#9a8a92")
            x += box + pad
        draw.text((x, y), first, fill="#2a1420", font=font)
    return np.asarray(sheet)


def color_map(section: ThinSection, name: str, *, colors: dict[str, str] | None = None, low: float | None = None,
              high: float | None = None, legend: bool = True) -> np.ndarray:
    """A map in colours, to look at it: (height, width, 3) uint8.

    `name` is that of the method without `_map`: "mineral" for `section.mineral_map()`. The meaning of the colours is written below the
    map; with `legend=False`, the map alone, aligned with the images. `colors` changes some of them: `{"quartz": "#3d6fb6"}`; the usual ones
    are in `raylith.colors`. `low` and `high` fix the values of the first and last colours of a map that measures, to compare several sections:
    otherwise most maps take their own."""
    from .simulation import MAPS

    if name not in MAPS:
        hint = meant(name, MAPS)
        raise RaylithError(f"unknown map '{name}'" + (f", {hint}" if hint else ""))
    minerals = section.minerals
    image, meaning = paint(name, getattr(section, f"{name}_map")(), dict(enumerate(minerals)),
                           colors=check_colors(colors or {}, minerals), low=low, high=high)
    return with_legend(image, f"{section.rock.name}: {name}", meaning) if legend else image
