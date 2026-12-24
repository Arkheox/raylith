"""Many thin sections described by one file."""
from __future__ import annotations

import csv
import difflib
import json
import os
import random
from collections.abc import Iterator
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image

from ._raylith import Camera, RaylithError, Rock, __version__, _dump, _parse, rocks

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
        "maps": ["mineral", "grain"],
        "stats": False,
        "table": "csv",
        "coco": False,
        "labels": {},
    },
}
VIEW = {"mode", "stage_deg", "plate_nm", "analyzer_offset_deg", "exposure", "defocus_um"}
CAMERA = set(Camera().to_dict()) - {"seed"}
WHOLE = {"width", "height", "supersample"}
NUMBERED = ("grain", "particle")
MAPS = ("mineral", *NUMBERED, "structure", "boundary", "outline", "distance", "thickness", "birefringence",
        "retardation", "extinction", "slow", "orientation")
#: Minerals that are not matter: code 0 unless `output.labels` says otherwise.
VOIDS = ("pore", "air")
#: Grains smaller than this many pixels are left out of the COCO file.
MIN_PIXELS = 16


@dataclass(frozen=True)
class Sample:
    """One thin section of a simulation."""

    name: str
    rock: str
    #: One per view, in the order of `settings["views"]`: (height, width, 3) bytes.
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
        # A first draw finds the mistakes that depend on values.
        self._settings(0)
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
            section.image(**view, camera=Camera(**s["camera"], seed=k))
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
                    maps[name] = _ranks(maps[name])
        grains = section.grains()
        # Every grain of the map has a row, so that the ranks are the same.
        grains["grain"] = _ranks(grains["grain"])
        return Sample(s["name"], s["rock"], images, maps, grains, section.stats(), s)

    def run(self, out: str | os.PathLike[str], progress=None) -> None:
        """Writes every sample in the folder `out`; run again, it goes on where it stopped.

        `progress(done, count)` is called after each sample.
        """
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
        with open(manifest, "a", encoding="utf-8") as book:
            for i in range(len(self)):
                if self._settings(i)["name"] not in done:
                    files = self._write(out, self[i])
                    book.write(json.dumps(files) + "\n")
                    book.flush()
                if progress:
                    progress(i + 1, len(self))
        if self.data["output"]["coco"]:
            _write_coco(out, self.labels)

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
        if output["format"] != "folder":
            raise RaylithError("output.format must be 'folder'; hdf5 and zarr are not ready yet")
        if output["image"] not in ("jpg", "png"):
            raise RaylithError(f"output.image must be 'jpg' or 'png', got {output['image']!r}")
        if output["table"] not in ("csv", "parquet"):
            raise RaylithError(f"output.table must be 'csv' or 'parquet', got {output['table']!r}")
        if output["stats"] and output["table"] == "parquet":
            _parquet()  # tells now, not after the first sample
        for name in output["maps"]:
            if name not in MAPS:
                raise RaylithError(f"output.maps: {name!r} is not one of {', '.join(MAPS)}")
        if output["coco"] and not {"mineral", "grain"} <= set(output["maps"]):
            raise RaylithError("output.coco needs the maps 'mineral' and 'grain'")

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

    def _write(self, out: Path, sample: Sample) -> dict[str, Any]:
        kind = self.data["output"]["image"]
        images, maps = [], {}
        (out / "images").mkdir(exist_ok=True)
        for k, image in enumerate(sample.images, start=1):
            images.append(f"images/{sample.name}_{k}.{kind}")
            # PNG ignores the quality.
            Image.fromarray(image).save(out / images[-1], quality=95)
        for name, values in sample.maps.items():
            (out / name).mkdir(exist_ok=True)
            maps[name] = f"{name}/{sample.name}.{_kind(name)}"
            _save_map(out / maps[name], name, values)
        files = {**sample.settings, "raylith": __version__, "images": images, "maps": maps}
        if self.data["output"]["stats"]:
            (out / "grains").mkdir(exist_ok=True)
            files["grains"] = f"grains/{sample.name}.{self.data['output']['table']}"
            _save_table(out / files["grains"], sample.grains)
            files["stats"] = sample.stats
        return files


def _kind(name: str) -> str:
    """Whole numbers fit in a PNG; measures need NumPy files."""
    return "png" if name in ("mineral", "structure", "boundary", "outline", *NUMBERED) else "npy"


def _ranks(numbers: np.ndarray) -> np.ndarray:
    """Grain numbers without gaps, from 1; 0 stays 0."""
    kept = np.unique(numbers[numbers > 0])
    return np.where(numbers > 0, np.searchsorted(kept, numbers) + 1, 0).astype(np.uint32)


def _save_map(path: Path, name: str, values: np.ndarray) -> None:
    if _kind(name) == "npy":
        np.save(path, values)
        return
    if name in NUMBERED:
        if values.max(initial=0) > 65535:
            raise RaylithError(f"{path.stem}: too many grains for a 16-bit map, cut smaller sections")
        values = values.astype(np.uint16)
    Image.fromarray(values).save(path)


def _parquet():
    try:
        from pyarrow import parquet, table  # type: ignore[import-untyped]
    except ImportError:
        raise RaylithError("Parquet tables need pyarrow: pip install 'raylith[parquet]'") from None
    return parquet, table


def _save_table(path: Path, table: dict[str, np.ndarray]) -> None:
    if path.suffix == ".parquet":
        parquet, new = _parquet()
        parquet.write_table(new(table), path)
        return
    with open(path, "w", newline="", encoding="utf-8") as file:
        rows = csv.writer(file, lineterminator="\n")
        rows.writerow(table)
        columns = [v.round(3) if v.dtype.kind == "f" else v for v in table.values()]
        rows.writerows(zip(*(c.tolist() for c in columns)))


def _rle(mask: np.ndarray) -> dict[str, Any]:
    """Uncompressed COCO run-length encoding (column by column, starting with zeros)."""
    flat = mask.flatten(order="F")
    edges = np.flatnonzero(np.diff(flat)) + 1
    counts = np.diff(np.concatenate([[0], edges, [flat.size]])).tolist()
    if flat[0]:
        counts.insert(0, 0)
    return {"size": list(mask.shape), "counts": counts}


def _instances(grains: np.ndarray, minerals: np.ndarray) -> Iterator[dict[str, Any]]:
    # A grain eaten by another mineral gives one instance for each of the two.
    pairs = grains.astype(np.int64) * 256 + minerals
    for pair, area in zip(*np.unique(pairs, return_counts=True)):
        if area < MIN_PIXELS or pair < 256:  # too small, or a pore
            continue
        inside = pairs == pair
        rows, columns = np.flatnonzero(inside.any(1)), np.flatnonzero(inside.any(0))
        x, y = int(columns[0]), int(rows[0])
        yield {
            "category_id": int(pair % 256),
            "area": int(area),
            "bbox": [x, y, int(columns[-1]) - x + 1, int(rows[-1]) - y + 1],
            "segmentation": _rle(inside),
            "iscrowd": 0,
        }


def _write_coco(out: Path, labels: dict[str, int]) -> None:
    book: dict[str, list] = {
        "images": [],
        "annotations": [],
        "categories": [
            {"id": code, "name": name} for name, code in labels.items() if name not in VOIDS
        ],
    }
    lines = (out / "manifest.jsonl").read_text(encoding="utf-8").splitlines()
    for i, sample in enumerate(json.loads(line) for line in lines):
        grains, minerals = (
            np.asarray(Image.open(out / sample["maps"][name])) for name in ("grain", "mineral")
        )
        height, width = grains.shape
        book["images"].append(
            {"id": i, "file_name": sample["images"][0], "width": width, "height": height}
        )
        for instance in _instances(grains, minerals):
            instance |= {"id": len(book["annotations"]) + 1, "image_id": i}
            book["annotations"].append(instance)
    (out / "coco.json").write_text(json.dumps(book), encoding="utf-8")
