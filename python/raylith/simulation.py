"""Many thin sections described by one file."""
from __future__ import annotations

import difflib
import json
import os
import random
import time
from collections.abc import Iterator
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np

from ._raylith import Camera, RaylithError, Rock, __version__, _dump, _parse, rocks
from . import measure
from .files import NUMBERED, STORES, VOIDS, ranks, write_coco

DEFAULTS: dict[str, Any] = {
    "version": 1,
    "rocks": [],
    "count": 10,
    "seed": 0,
    "vary": 0.2,
    "settings": {},
    "cut": {"width": 1000, "height": 1000, "pixel_um": 2.0, "thickness_um": 30.0, "supersample": 2},
    "views": [{"mode": "ppl"}, {"mode": "xpl", "stage_deg": [0, 15, 30, 45, 60, 75, 90]}],
    "camera": {},
    "output": {
        "format": "folder",
        "image": "jpg",
        "bits": 8,
        "maps": ["mineral", "grain"],
        "stats": False,
        "table": "csv",
        "coco": False,
        "coco_least_px": 16,
        "quality": 95,
        "measures": {},
        "labels": {},
    },
}
VIEW = {"mode", "stage_deg", "plate_nm", "analyzer_offset_deg", "exposure", "defocus_um"}
CAMERA = set(Camera().to_dict()) - {"seed"}
WHOLE = {"width", "height", "supersample"}
MAPS = ("mineral", *NUMBERED, "structure", "boundary", "outline", "distance", "purity", "thickness", "birefringence",
        "retardation", "extinction", "slow", "optic_axis", "orientation", "misorientation", "composition", "twin",
        "intergrowth", "cleavage", "crack", "inclusion", "alteration")


@dataclass(frozen=True)
class Sample:
    """One thin section of a simulation."""

    name: str
    rock: str
    #: One per view, in the order of `settings["views"]`: (height, width, 3), 8 or 16 bits.
    images: list[np.ndarray]
    #: `mineral` holds the codes of `Simulation.labels`; `grain` and `particle` count from 1, 0 in pores;
    #: the others are those of `ThinSection`.
    maps: dict[str, np.ndarray]
    #: One row per grain, see `ThinSection.grains`, numbered as in `maps["grain"]`.
    grains: dict[str, np.ndarray]
    #: See `ThinSection.stats`.
    stats: dict[str, Any]
    #: Everything needed to compute it again.
    settings: dict[str, Any]
    #: Results of `output.measures`, by name. See `raylith.measure`.
    measures: dict[str, Any] = field(default_factory=dict)


def _names(place: str, given: Any, known) -> None:
    if not isinstance(given, dict):
        raise RaylithError(f"{place or 'a simulation'} must hold names and values")
    for name in given:
        if name not in known:
            near = difflib.get_close_matches(str(name), known, 1)
            hint = f", did you mean '{near[0]}'?" if near else ""
            where = f"{place}: " if place else ""
            raise RaylithError(f"{where}unknown name '{name}'{hint}")


def _draw(value: Any, place: str, key: str) -> Any:
    """Replaces every `between: [low, high]` by a number. Each place has its own draw, so that adding
    a view does not change the others."""
    if isinstance(value, dict) and "between" in value:
        ends = value["between"]
        numbers = isinstance(ends, list) and all(
            isinstance(v, (int, float)) and not isinstance(v, bool) for v in ends
        )
        if len(value) > 1 or not numbers or len(ends) != 2 or ends[0] > ends[1]:
            raise RaylithError(f"{place}: 'between' needs [low, high]")
        rng = random.Random(f"{key} {place}")
        if place.rpartition(".")[2] in WHOLE:
            return rng.randint(*ends)
        return round(rng.uniform(*ends), 6)
    if isinstance(value, dict):
        return {k: _draw(v, f"{place}.{k}", key) for k, v in value.items()}
    if isinstance(value, list):
        return [_draw(v, f"{place}[{i}]", key) for i, v in enumerate(value)]
    return value


def _end(value: Any, end: int, place: str) -> Any:
    """The smallest or largest value that a file allows."""
    if isinstance(value, dict) and "between" in value:
        _draw(value, place, "")
        return value["between"][end]
    if isinstance(value, dict):
        return {k: _end(v, end, f"{place}.{k}") for k, v in value.items()}
    return [_end(v, end, f"{place}[{i}]") for i, v in enumerate(value)] if isinstance(value, list) else value


def _told(place: str, function, **values: Any) -> Any:
    """Calls the engine; its errors say where the wrong value is."""
    try:
        return function(**values)
    except RaylithError as e:
        raise RaylithError(f"{place}: {e}") from None
    except (TypeError, ValueError, OverflowError) as e:
        # The engine notes which argument it was reading.
        notes = " ".join(getattr(e, "__notes__", []))
        name = next((n for n in values if f"'{n}'" in f"{notes} {e}"), None)
        given = f", got {values[name]!r}" if name else ""
        raise RaylithError(f"{place}{f'.{name}' if name else ''}: {e}{given}") from None


class Simulation:
    """Rocks, cuts, views and outputs, for one section or a million.

    `simulation[i]` computes one sample, so that a simulation can feed a model directly; `run` writes
    files. The same file always gives the same samples.
    """

    def __init__(self, data: dict[str, Any], folder: str | os.PathLike[str] = "."):
        """`folder`: where the paths of the rocks start from."""
        _names("", data, DEFAULTS)
        self.data = {**DEFAULTS, **data}
        for group in ("cut", "output"):
            _names(group, self.data[group], DEFAULTS[group])
            self.data[group] = {**DEFAULTS[group], **self.data[group]}
        _names("camera", self.data["camera"], CAMERA)
        self._check()
        self.rocks = self._read_rocks(Path(folder))
        self._try()
        self.labels = self._read_labels()

    @classmethod
    def open(cls, path: str | os.PathLike[str]) -> Simulation:
        """Reads a file, YAML or JSON. Paths inside start from its folder."""
        path = Path(path)
        text = path.read_text(encoding="utf-8")
        try:
            return cls(_parse(text), path.parent)
        except RaylithError as e:
            raise RaylithError(f"{path}: {e}") from None

    @classmethod
    def from_yaml(cls, text: str, folder: str | os.PathLike[str] = ".") -> Simulation:
        return cls(_parse(text), folder)

    def to_yaml(self) -> str:
        return _dump(self.data)

    def __repr__(self) -> str:
        return f"Simulation({len(self)} samples of {', '.join(self.rocks)})"

    def __len__(self) -> int:
        return self.data["count"]

    def __iter__(self) -> Iterator[Sample]:
        return (self[i] for i in range(len(self)))

    def __getitem__(self, index: int) -> Sample:
        if index < 0:
            index += len(self)
        if not 0 <= index < len(self):
            raise IndexError(f"sample {index} of {len(self)}")
        s = self._settings(index)
        rock = self.rocks[s["rock"]].vary(self.data["vary"], s["seed"])
        section = rock.cut(**s["cut"], seed=s["seed"])
        # Each photograph has its own noise.
        images = [
            section.image(**view, camera=Camera(**s["camera"], seed=k),
                          bits=self.data["output"]["bits"])
            for k, view in enumerate(s["views"], start=1)
        ]
        maps: dict[str, np.ndarray] = {}
        for name in self.data["output"]["maps"]:
            if name == "mineral":
                codes = np.array([self.labels[m] for m in section.minerals], np.uint8)
                maps[name] = codes[section.mineral_map()]
            else:
                maps[name] = getattr(section, f"{name}_map")()
                if name in NUMBERED:
                    maps[name] = ranks(maps[name])
        grains = section.grains()
        # Every grain of the map has a row, so that the ranks are the same.
        grains["grain"] = ranks(grains["grain"])
        return Sample(s["name"], s["rock"], images, maps, grains, section.stats(), s,
                      {name: measure.run(section, name, options)
                       for name, options in self.data["output"]["measures"].items()})

    def run(self, out: str | os.PathLike[str], progress=None, *, seconds: float | None = None) -> int:
        """Writes every sample in the folder `out`; run again, it goes on where it stopped.

        `progress(done, count)` is called after each sample. With `seconds`, it stops after that time, once at
        least one sample is made. Gives the number of samples done: all of them when it is that of the simulation.
        """
        start = time.monotonic()
        out = Path(out)
        out.mkdir(parents=True, exist_ok=True)
        self._claim(out)
        kept, done = [], set()
        manifest = out / "manifest.jsonl"
        if manifest.exists():
            for line in manifest.read_text(encoding="utf-8").splitlines():
                try:
                    done.add(json.loads(line)["name"])
                    kept.append(line)
                except ValueError:
                    pass  # cut short by the stop; computed again
        manifest.write_text("".join(line + "\n" for line in kept), encoding="utf-8")
        output = self.data["output"]
        with STORES[output["format"]](out, output, self.labels) as store, \
                open(manifest, "a", encoding="utf-8") as book:
            made = 0
            for i in range(len(self)):
                if self._settings(i)["name"] not in done:
                    if made and seconds is not None and time.monotonic() - start > seconds:
                        return i
                    made += 1
                    sample = self[i]
                    entry = {**sample.settings, "raylith": __version__, **store.write(sample)}
                    if output["stats"]:
                        entry["stats"] = sample.stats
                    if sample.measures:
                        entry["measures"] = sample.measures
                    book.write(json.dumps(entry) + "\n")
                    book.flush()
                if progress:
                    progress(i + 1, len(self))
            if output["coco"]:
                lines = manifest.read_text(encoding="utf-8").splitlines()
                write_coco(out, store, [json.loads(line) for line in lines], self.labels,
                           output["coco_least_px"])
        return len(self)

    # ---- checks

    def _check(self) -> None:
        d, output = self.data, self.data["output"]
        if d["version"] != 1:
            raise RaylithError(f"version must be 1, got {d['version']}")
        for name in ("count", "seed"):
            if not isinstance(d[name], int) or isinstance(d[name], bool) or d[name] < 0:
                raise RaylithError(f"{name} must be a whole number, zero or more, got {d[name]}")
        if not isinstance(d["rocks"], list) or not d["rocks"]:
            raise RaylithError("rocks must list at least one rock: a name, a file or a recipe")
        if not isinstance(d["views"], list) or not d["views"]:
            raise RaylithError("views must list at least one view")
        for i, view in enumerate(d["views"]):
            _names(f"views[{i}]", view, VIEW)
            if view.get("mode") not in ("ppl", "xpl", "rl"):
                raise RaylithError(f"views[{i}].mode must be 'ppl', 'xpl' or 'rl'")
        for name, known in (("format", tuple(STORES)), ("image", ("jpg", "png", "tif")),
                            ("bits", (8, 16)), ("table", ("csv", "parquet"))):
            if output[name] not in known:
                raise RaylithError(
                    f"output.{name} must be {' or '.join(map(repr, known))}, got {output[name]!r}")
        STORES[output["format"]].check(output)  # tells now what is missing, not after the first sample
        for name in ("stats", "coco"):
            if not isinstance(output[name], bool):
                raise RaylithError(f"output.{name} must be true or false, got {output[name]!r}")
        if not isinstance(output["maps"], list):
            raise RaylithError(f"output.maps must be a list, such as [mineral, grain], got {output['maps']!r}")
        if not isinstance(output["labels"], dict):
            raise RaylithError(f"output.labels must hold names and codes, got {output['labels']!r}")
        if not isinstance(d["vary"], (int, float)) or isinstance(d["vary"], bool):
            raise RaylithError(f"vary must be a number, got {d['vary']!r}")
        for name in output["maps"]:
            if name not in MAPS:
                raise RaylithError(f"output.maps: {name!r} is not one of {', '.join(MAPS)}")
        if not isinstance(output["measures"], dict):
            raise RaylithError("output.measures must hold names and options, such as { point_count: { points: 500 } }")
        for name, options in output["measures"].items():
            measure.check(name, options, "output.measures")
        for name, low, high in (("quality", 1, 100), ("coco_least_px", 1, 10**9)):
            if not isinstance(output[name], int) or not low <= output[name] <= high:
                raise RaylithError(f"output.{name} must be a whole number from {low} to {high}, got {output[name]!r}")
        if output["coco"] and not {"mineral", "grain"} <= set(output["maps"]):
            raise RaylithError("output.coco needs the maps 'mineral' and 'grain'")

    def _try(self) -> None:
        """Cuts and lights a single pixel with the smallest and with the largest values asked, so that every wrong one is
        told now, by the engine itself, and not after the first samples."""
        for end in (0, 1):
            cut = _end(self.data["cut"], end, "cut")
            for name in cut:
                whole = name in WHOLE
                if not isinstance(cut[name], int if whole else (int, float)) or isinstance(cut[name], bool):
                    raise RaylithError(
                        f"cut.{name} must be a {'whole ' if whole else ''}number, got {self.data['cut'][name]!r}")
                if name in ("width", "height") and cut[name] < 1:
                    raise RaylithError(f"cut.{name} must be at least 1, got {cut[name]}")
            for rock in self.rocks.values():
                section = _told("cut", rock.vary(self.data["vary"], 0).cut, **{**cut, "width": 1, "height": 1})
            camera = _told("camera", Camera, **_end(self.data["camera"], end, "camera"))
            for i, view in enumerate(self.data["views"]):
                view = _end(view, end, f"views[{i}]")
                angles = view.pop("stage_deg", 0.0)
                for angle in angles if isinstance(angles, list) else [angles]:
                    _told(f"views[{i}]", section.image, **view, stage_deg=angle, camera=camera)
        self._settings(0)

    def _read_rocks(self, folder: Path) -> dict[str, Rock]:
        found: dict[str, Rock] = {}
        for i, source in enumerate(self.data["rocks"]):
            place = f"rocks[{i}]"
            try:
                if isinstance(source, dict):
                    rock = Rock.from_dict(source)
                elif isinstance(source, str) and source in rocks():
                    rock = Rock(source)
                elif isinstance(source, str) and Path(source).suffix in (".yml", ".yaml", ".json"):
                    rock = Rock.open(folder / source)
                elif isinstance(source, str):
                    rock = Rock(source)  # tells which name is close
                else:
                    raise RaylithError("must be a name, a file or a recipe")
                if self.data["settings"]:
                    rock = rock.replace(settings=self.data["settings"])
            except (RaylithError, FileNotFoundError) as e:
                raise RaylithError(f"{place}: {e}") from None
            if rock.name in found:
                raise RaylithError(f"{place}: two rocks are named '{rock.name}'")
            if not rock.name or Path(rock.name).name != rock.name:
                raise RaylithError(f"{place}: the name '{rock.name}' cannot be used for files")
            found[rock.name] = rock
        return found

    def _read_labels(self) -> dict[str, int]:
        needed = sorted(
            {m for rock in self.rocks.values() for m in rock.cut(1, 1, supersample=1).minerals}
        )
        labels = self.data["output"]["labels"]
        if not labels:
            solid = [name for name in needed if name not in VOIDS]
            codes = {name: code for code, name in enumerate(solid, start=1)}
            return {name: codes.get(name, 0) for name in needed}
        missing = [m for m in needed if m not in labels]
        if missing:
            raise RaylithError(f"output.labels: no code for {', '.join(missing)}")
        if any(not isinstance(v, int) or not 0 <= v <= 255 for v in labels.values()):
            raise RaylithError("output.labels: codes must be whole numbers from 0 to 255")
        return dict(labels)

    def _settings(self, index: int) -> dict[str, Any]:
        names = list(self.rocks)
        rock, seed = names[index % len(names)], self.data["seed"]
        key = f"{seed}-{index}"
        views = []
        for i, view in enumerate(self.data["views"]):
            view = _draw(view, f"views[{i}]", key)
            angles = view.get("stage_deg", 0.0)
            for angle in angles if isinstance(angles, list) else [angles]:
                views.append({**view, "stage_deg": angle})
        camera = _draw(self.data["camera"], "camera", key)
        Camera(**camera)
        return {
            "name": f"{rock}_{seed}_{index:06d}",
            "rock": rock,
            "seed": random.Random(key).getrandbits(48),
            "vary": self.data["vary"],
            "cut": _draw(self.data["cut"], "cut", key),
            "views": views,
            "camera": camera,
        }

    # ---- files

    def _claim(self, out: Path) -> None:
        """Keeps the simulation with its results, and refuses to mix two of them."""
        # `count` can grow: the first samples stay the same.
        same = {k: v for k, v in self.data.items() if k != "count"}
        texts = {
            "simulation.yml": f"# Raylith {__version__}\n" + _dump(same),
            "labels.json": json.dumps(self.labels, indent=2) + "\n",
            **{f"rocks/{name}.yml": rock.to_yaml() for name, rock in self.rocks.items()},
        }
        (out / "rocks").mkdir(exist_ok=True)
        for name, text in texts.items():
            path = out / name
            if path.exists() and path.read_text(encoding="utf-8") != text:
                raise RaylithError(
                    f"{out} holds another simulation or another version ({name} differs): "
                    "choose an empty folder"
                )
        for name, text in texts.items():
            (out / name).write_text(text, encoding="utf-8")
