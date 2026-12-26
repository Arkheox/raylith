"""Many thin sections described by one file."""
from __future__ import annotations

import json
import os
import random
import time
from collections.abc import Iterator
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import numpy as np

from ._raylith import Camera, RaylithError, Rock, __version__, _dump, _parse, _read_text, rocks
from . import conoscopy, measure
from .colors import check_colors
from .progress import step
from .problems import Problems, located, meant, told
from .files import NUMBERED, STORES, VOIDS, ranks, write_coco

DEFAULTS: dict[str, Any] = {
    "version": 1,
    "rocks": [],
    "count": 10,
    "seed": 0,
    "vary": 0.2,
    "settings": {},
    "cut": {"width": 1000, "height": 1000, "pixel_um": 2.0, "thickness_um": 30.0, "supersample": 2, "direction": None},
    "views": [{"mode": "ppl"}, {"mode": "xpl", "stage_deg": [0, 15, 30, 45, 60, 75, 90]}],
    "camera": {},
    "conoscopy": None,
    "output": {
        "format": "folder",
        "image": "jpg",
        "bits": 8,
        "maps": ["mineral", "grain"],
        "color": False,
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
WHOLE = {"width", "height", "supersample", "per_mineral", "size_px"}
MAPS = ("mineral", *NUMBERED, "structure", "boundary", "outline", "distance", "purity", "thickness", "birefringence",
        "retardation", "extinction", "slow", "optic_axis", "orientation", "quaternion", "misorientation", "composition", "twin",
        "intergrowth", "cleavage", "crack", "crushed", "inclusion", "alteration")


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
    #: Interference figures of `conoscopy`, with their truth; `grain` as in `maps["grain"]`.
    figures: list[conoscopy.Figure] = field(default_factory=list)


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


class Simulation:
    """Rocks, cuts, views and outputs, for one section or a million.

    `simulation[i]` computes one sample, so that a simulation can feed a model directly; `run` writes
    files. The same file always gives the same samples.
    """

    def __init__(self, data: dict[str, Any], folder: str | os.PathLike[str] = "."):
        """`folder`: where the paths of the rocks start from."""
        found = Problems()
        if not found.names("", data, DEFAULTS):
            found.tell()
        self.data = {**DEFAULTS, **data}
        for group in ("cut", "output"):
            given = self.data[group] if found.names(group, self.data[group], DEFAULTS[group]) else {}
            self.data[group] = {**DEFAULTS[group], **given}
        found.names("camera", self.data["camera"], CAMERA)
        if self.data["conoscopy"] is not None and found.names("conoscopy", self.data["conoscopy"], conoscopy.OPTIONS):
            self.data["conoscopy"] = {**conoscopy.OPTIONS, **self.data["conoscopy"]}
        self._check(found)
        self.rocks = self._read_rocks(Path(folder), found)
        self._try(found)
        self.labels = self._read_labels(found)
        if isinstance(self.data["output"]["color"], dict):
            with found.at("output.color"):
                check_colors(self.data["output"]["color"], self.labels)
        found.tell()

    @classmethod
    def open(cls, path: str | os.PathLike[str]) -> Simulation:
        """Reads a file, YAML or JSON. Paths inside start from its folder."""
        path = Path(path)
        text = _read_text(path)
        try:
            return cls(_parse(text), path.parent)
        except RaylithError as e:
            raise located(e, text, str(path)) from None

    @classmethod
    def from_yaml(cls, text: str, folder: str | os.PathLike[str] = ".") -> Simulation:
        try:
            return cls(_parse(text), folder)
        except RaylithError as e:
            raise located(e, text) from None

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
        # Each photograph has its own noise: another one for each view and for each sample.
        images = [
            section.image(**view, camera=Camera(**s["camera"], seed=s["seed"] + (k << 48)),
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
        figures: list[conoscopy.Figure] = []
        if s["conoscopy"]:
            asked = {**s["conoscopy"], "camera": s["conoscopy"]["camera"] and Camera(**s["camera"], seed=s["seed"] % 2**32)}
            figures = conoscopy.figures(section, **asked, seed=s["seed"], bits=self.data["output"]["bits"])
            figures = conoscopy.renumbered(figures, grains["grain"])
        # Every grain of the map has a row, so that the ranks are the same.
        grains["grain"] = ranks(grains["grain"])
        return Sample(s["name"], s["rock"], images, maps, grains, section.stats(), s,
                      {name: measure.run(section, name, options)
                       for name, options in self.data["output"]["measures"].items()}, figures)

    def run(self, out: str | os.PathLike[str], progress=None, *, seconds: float | None = None) -> int:
        """Writes every sample in the folder `out`; run again, it goes on where it stopped.

        `progress(done, count)` is called after each sample; `raylith.show_progress` tells more. With `seconds`, it stops after that time, once at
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
                open(manifest, "a", encoding="utf-8") as book, step("sections", len(self)) as told:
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
                    told.tick(name=f"{entry['name']} written")
                else:
                    told.skip()
                if progress:
                    progress(i + 1, len(self))
            if output["coco"]:
                lines = manifest.read_text(encoding="utf-8").splitlines()
                write_coco(out, store, [json.loads(line) for line in lines], self.labels,
                           output["coco_least_px"])
        return len(self)

    # ---- checks

    def _check(self, found: Problems) -> None:
        d, output = self.data, self.data["output"]
        if d["version"] != 1:
            found.add("version", f"must be 1, got {d['version']}", d["version"])
        for name in ("count", "seed"):
            if not isinstance(d[name], int) or isinstance(d[name], bool) or d[name] < 0:
                found.add(name, f"must be a whole number, zero or more, got {d[name]!r}", d[name])
        if not isinstance(d["rocks"], list) or not d["rocks"]:
            found.add("rocks", "must list at least one rock: a name, a file or a recipe", d["rocks"])
        if not isinstance(d["views"], list) or not d["views"]:
            found.add("views", "must list at least one view", d["views"])
        else:
            for i, view in enumerate(d["views"]):
                if found.names(f"views[{i}]", view, VIEW) and view.get("mode") not in ("ppl", "xpl", "rl"):
                    found.add(f"views[{i}].mode", f"must be 'ppl', 'xpl' or 'rl', got {view.get('mode')!r}", view.get("mode"))

        def refuse(name: str, reason: str) -> None:
            found.add(f"output.{name}", f"{reason}, got {output[name]!r}", output[name])

        for name, known in (("format", tuple(STORES)), ("image", ("jpg", "png", "tif")),
                            ("bits", (8, 16)), ("table", ("csv", "parquet"))):
            if output[name] not in known:
                refuse(name, f"must be {' or '.join(map(repr, known))}")
        if not found.wrong("output.format", "output.image", "output.bits", "output.table"):
            with found.at(""):
                STORES[output["format"]].check(output)  # tells now what is missing, not after the first sample
        for name in ("stats", "coco"):
            if not isinstance(output[name], bool):
                refuse(name, "must be true or false")
        if not isinstance(output["labels"], dict):
            refuse("labels", "must hold names and codes")
        if not isinstance(d["vary"], (int, float)) or isinstance(d["vary"], bool):
            found.add("vary", f"must be a number, got {d['vary']!r}", d["vary"])
        elif not 0 <= d["vary"] <= 1:
            hint = f"write {d['vary'] / 100:g} for {d['vary']:g} %" if 1 < d["vary"] <= 100 else None
            found.add("vary", f"must be between 0 and 1, got {d['vary']}", d["vary"], hint)
        if not isinstance(output["maps"], list):
            refuse("maps", "must be a list, such as [mineral, grain]")
        else:
            for i, name in enumerate(output["maps"]):
                if name not in MAPS:
                    found.add(f"output.maps[{i}]", f"unknown map {name!r}", name, meant(name, MAPS))
            if output["coco"] and not {"mineral", "grain"} <= set(map(str, output["maps"])):
                found.add("output.coco", "needs the maps 'mineral' and 'grain'")
        if not isinstance(output["color"], (bool, dict)):
            refuse("color", "must be true, false, or names and colours such as { quartz: '#3d6fb6' }")
        if output["color"] and output["format"] != "folder":
            refuse("color", "is for the format 'folder': a single file holds the maps as numbers")
        if not isinstance(output["measures"], dict):
            refuse("measures", "must hold names and options, such as { point_count: { points: 500 } }")
        else:
            for name, options in output["measures"].items():
                with found.at(""):
                    measure.check(name, options, "output.measures")
        for name, low, high in (("quality", 1, 100), ("coco_least_px", 1, 10**9)):
            if not isinstance(output[name], int) or isinstance(output[name], bool) or not low <= output[name] <= high:
                refuse(name, f"must be a whole number from {low} to {high}")

    def _try(self, found: Problems) -> None:
        """Cuts and lights a single pixel with the smallest and with the largest values asked, so that every wrong one is
        told now, by the engine itself, and not after the first samples."""
        d = self.data
        for end in (0, 1):
            cut: dict[str, Any] = {}
            for name in DEFAULTS["cut"]:
                with found.at(""):
                    value = _end(d["cut"][name], end, f"cut.{name}")
                    if name == "direction":  # the engine checks it
                        cut[name] = value
                        continue
                    whole = name in WHOLE
                    if not isinstance(value, int if whole else (int, float)) or isinstance(value, bool):
                        found.add(f"cut.{name}", f"must be a {'whole ' if whole else ''}number, got {d['cut'][name]!r}",
                                  d["cut"][name])
                    elif name in ("width", "height") and value < 1:
                        found.add(f"cut.{name}", f"must be at least 1, got {value}", value)
                    cut[name] = value
            # Any rock shows what is wrong in the views: one of those asked if possible.
            rocks = list(self.rocks.values()) or [Rock("marble")]
            section = None
            if not found.wrong("cut", "vary"):
                for rock in rocks:
                    with found.at(""):
                        section = told("cut", rock.vary(d["vary"], 0).cut, **{**cut, "width": 1, "height": 1})
            section = section or rocks[0].cut(1, 1, supersample=1)
            camera = Camera()
            if not found.wrong("camera"):
                with found.at(""):
                    camera = told("camera", Camera, **_end(d["camera"], end, "camera"))
            if isinstance(d["conoscopy"], dict):
                with found.at(""):
                    asked = {k: v for k, v in d["conoscopy"].items() if k in conoscopy.OPTIONS}
                    conoscopy.check(_end(asked, end, "conoscopy"), found, "conoscopy.")
            for i, view in enumerate(d["views"] if isinstance(d["views"], list) else []):
                place = f"views[{i}]"
                if found.wrong(place):
                    continue
                with found.at(""):
                    view = _end(view, end, place)
                    angles = view.pop("stage_deg", 0.0)
                    for angle in angles if isinstance(angles, list) else [angles]:
                        told(place, section.image, **view, stage_deg=angle, camera=camera)

    def _read_rocks(self, folder: Path, found: Problems) -> dict[str, Rock]:
        read: dict[str, Rock] = {}
        settings = self.data["settings"]
        with found.at(""):
            Rock("marble").replace(settings=settings)  # told once, not for each rock
        for i, source in enumerate(self.data["rocks"] if isinstance(self.data["rocks"], list) else []):
            place = f"rocks[{i}]"
            with found.at(place):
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
                if settings and not found.wrong("settings"):
                    rock = rock.replace(settings=settings)
                if rock.name in read:
                    raise RaylithError(f"two rocks are named '{rock.name}'")
                if not rock.name or Path(rock.name).name != rock.name:
                    raise RaylithError(f"the name '{rock.name}' cannot be used for files")
                read[rock.name] = rock
        return read

    def _read_labels(self, found: Problems) -> dict[str, int]:
        needed = sorted(
            {m for rock in self.rocks.values() for m in rock.cut(1, 1, supersample=1).minerals}
        )
        if isinstance(self.data["conoscopy"], dict) and not found.wrong("conoscopy.minerals", "rocks"):
            conoscopy.check_names(self.data["conoscopy"]["minerals"], needed, found, "conoscopy.")
        labels = self.data["output"]["labels"]
        if not labels or not isinstance(labels, dict):
            solid = [name for name in needed if name not in VOIDS]
            codes = {name: code for code, name in enumerate(solid, start=1)}
            return {name: codes.get(name, 0) for name in needed}
        missing = [m for m in needed if m not in labels]
        if missing:
            found.add("output.labels", f"no code for {', '.join(missing)}", labels)
        for name, code in labels.items():
            if not isinstance(code, int) or isinstance(code, bool) or not 0 <= code <= 255:
                found.add(f"output.labels.{name}", f"must be a whole number from 0 to 255, got {code!r}", code)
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
            "conoscopy": _draw(self.data["conoscopy"], "conoscopy", key),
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
