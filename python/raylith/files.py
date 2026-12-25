"""Where the samples of a simulation are written: a folder of files, or one HDF5 or Zarr file."""
from __future__ import annotations

import csv
import importlib
import json
import struct
import zlib
from collections.abc import Iterator
from pathlib import Path
from typing import Any

import numpy as np
from PIL import Image
from PIL.PngImagePlugin import PngInfo

from ._raylith import RaylithError
from .problems import Problems

NUMBERED = ("grain", "particle", "pore", "fracture")
#: Minerals that are not matter: code 0 unless `output.labels` says otherwise.
VOIDS = ("pore", "air")


def ranks(numbers: np.ndarray) -> np.ndarray:
    """Grain numbers without gaps, from 1; 0 stays 0."""
    kept = np.unique(numbers[numbers > 0])
    return np.where(numbers > 0, np.searchsorted(kept, numbers) + 1, 0).astype(np.uint32)


def _need(module: str, extra: str) -> Any:
    try:
        return importlib.import_module(module)
    except ImportError:
        package = module.partition(".")[0]
        raise RaylithError(f"this output needs {package}: pip install 'raylith[{extra}]'") from None


# ---- single files


def save_image(path: Path, image: np.ndarray, note: str = "", quality: int = 95) -> None:
    """8 or 16-bit colours, in the format of the name: .jpg (8 bits only), .png or .tif. A PNG can carry
    a `note`, read again by `PIL.Image.open(path).info["raylith"]`."""
    if path.suffix == ".tif":
        tifffile = _need("tifffile", "tiff")
        tifffile.imwrite(path, image, photometric="rgb", compression="zlib", predictor=True)
    elif image.dtype == np.uint16:
        _save_png16(path, image, note)
    elif path.suffix == ".png":
        info = PngInfo()
        if note:
            info.add_itxt("raylith", note)
        Image.fromarray(image).save(path, pnginfo=info)
    else:
        Image.fromarray(image).save(path, quality=quality)


def _save_png16(path: Path, image: np.ndarray, note: str) -> None:
    """Pillow cannot write 16-bit colours."""
    height, width, _ = image.shape
    rows = image.astype(">u2").view(np.uint8).reshape(height, -1)
    # Each row holds its difference with the row above (filter 2), which compresses better.
    above = np.vstack([np.zeros_like(rows[:1]), rows[:-1]])
    data = np.hstack([np.full((height, 1), 2, np.uint8), rows - above]).tobytes()

    def part(kind: bytes, content: bytes) -> bytes:
        return struct.pack(">I", len(content)) + kind + content + struct.pack(">I", zlib.crc32(kind + content))

    # 16 bits, colour type 2 (RGB); the sRGB part names the colour space.
    header = struct.pack(">IIBBBBB", width, height, 16, 2, 0, 0, 0)
    text = part(b"iTXt", b"raylith\0\0\0\0\0" + note.encode()) if note else b""
    path.write_bytes(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", header) + part(b"sRGB", b"\0")
                     + text + part(b"IDAT", zlib.compress(data, 6)) + part(b"IEND", b""))


def map_kind(name: str) -> str:
    """Whole numbers fit in a PNG; measures need NumPy files."""
    return "png" if name in ("mineral", "structure", "boundary", "outline", "twin", "intergrowth", *NUMBERED) else "npy"


def save_map(path: Path, name: str, values: np.ndarray) -> None:
    if map_kind(name) == "npy":
        np.save(path, values)
        return
    if name in NUMBERED:
        if values.max(initial=0) > 65535:
            raise RaylithError(f"{path.stem}: too many grains for a 16-bit map, cut smaller sections")
        values = values.astype(np.uint16)
    Image.fromarray(values).save(path)


def save_table(path: Path, table: dict[str, np.ndarray]) -> None:
    if path.suffix == ".parquet":
        rows = _need("pyarrow", "parquet").table(table)
        _need("pyarrow.parquet", "parquet").write_table(rows, path)
        return
    with open(path, "w", newline="", encoding="utf-8") as file:
        lines = csv.writer(file, lineterminator="\n")
        lines.writerow(table)
        columns = [v.round(3) if v.dtype.kind == "f" else v for v in table.values()]
        lines.writerows(zip(*(c.tolist() for c in columns)))


# ---- simulations


class Folder:
    """One file for each image, map and table."""

    def __init__(self, out: Path, output: dict[str, Any], labels: dict[str, int]):
        self.out, self.output = out, output
        self.colors = output["color"] if isinstance(output["color"], dict) else {}
        # Several minerals can share a code.
        self.names: dict[int, str] = {}
        for name, code in labels.items():
            self.names[code] = f"{self.names[code]}, {name}" if code in self.names else name

    @staticmethod
    def check(output: dict[str, Any]) -> None:
        if output["image"] == "jpg" and output["bits"] == 16:
            found = Problems()
            found.add("output.image", "'jpg' holds 8 bits only", "jpg", "choose 'png' or 'tif'")
            found.tell()
        if output["image"] == "tif":
            _need("tifffile", "tiff")
        if output["stats"] and output["table"] == "parquet":
            _need("pyarrow", "parquet")

    def __enter__(self) -> Folder:
        return self

    def __exit__(self, *_) -> None:
        pass

    def _place(self, group: str, name: str) -> tuple[Path, str]:
        (self.out / group).mkdir(exist_ok=True)
        return self.out / group / name, f"{group}/{name}"

    def write(self, sample) -> dict[str, Any]:
        """Gives the names of the files."""
        from .colors import paint, with_legend

        files: dict[str, Any] = {"images": [], "maps": {}}
        for k, image in enumerate(sample.images, start=1):
            path, name = self._place("images", f"{sample.name}_{k}.{self.output['image']}")
            save_image(path, image, quality=self.output["quality"])
            files["images"].append(name)
        if sample.figures:
            files["figures"] = []
        for k, figure in enumerate(sample.figures, start=1):
            path, name = self._place("figures", f"{sample.name}_{k}.{self.output['image']}")
            save_image(path, figure.image, quality=self.output["quality"])
            files["figures"].append({"file": name, **figure.truth})
        for kind, values in sample.maps.items():
            path, files["maps"][kind] = self._place(kind, f"{sample.name}.{map_kind(kind)}")
            save_map(path, kind, values)
            if self.output["color"]:
                files.setdefault("colors", {})
                path, files["colors"][kind] = self._place(f"{kind}_color", f"{sample.name}.png")
                image, legend = paint(kind, values, self.names, colors=self.colors)
                save_image(path, with_legend(image, f"{sample.name}: {kind}", legend))
        if self.output["stats"]:
            path, files["grains"] = self._place("grains", f"{sample.name}.{self.output['table']}")
            save_table(path, sample.grains)
        return files

    def map(self, line: dict[str, Any], name: str) -> np.ndarray:
        return np.asarray(Image.open(self.out / line["maps"][name]))


class _Tree:
    """One file with a group for each sample: `images` (views, height, width, 3), `figures` (number, size, size, 3) with
    their truth in JSON as an attribute of the group, `maps/<name>`, and `grains/<column>`, where the minerals are the codes of the attribute `labels` of the file. The
    attribute `settings` of a group, in JSON, tells how to compute it again."""

    file: str

    def __init__(self, out: Path, output: dict[str, Any], labels: dict[str, int]):
        self.output, self.labels = output, labels
        self.root = self._open(out / self.file)
        self.root.attrs["labels"] = json.dumps(labels)

    @classmethod
    def check(cls, output: dict[str, Any]) -> None:
        raise NotImplementedError

    def _open(self, path: Path) -> Any:
        raise NotImplementedError

    def _add(self, group: Any, name: str, values: np.ndarray, chunks: tuple[int, ...]) -> None:
        raise NotImplementedError

    def close(self) -> None:
        pass

    def __enter__(self) -> _Tree:
        return self

    def __exit__(self, *_) -> None:
        self.close()

    def write(self, sample) -> dict[str, Any]:
        """Gives the names of the arrays."""
        name = sample.name
        if name in self.root:
            del self.root[name]  # cut short by a stop
        group = self.root.create_group(name)
        group.attrs["settings"] = json.dumps(sample.settings)
        images = np.stack(sample.images)
        # One view is read at a time.
        self._add(group, "images", images, (1, *images.shape[1:]))
        maps = group.create_group("maps")
        for kind, values in sample.maps.items():
            self._add(maps, kind, values, values.shape)
        files = {"images": f"{name}/images", "maps": {k: f"{name}/maps/{k}" for k in sample.maps}}
        if sample.figures:
            drawn = np.stack([figure.image for figure in sample.figures])
            self._add(group, "figures", drawn, (1, *drawn.shape[1:]))
            files["figures"] = [{"file": f"{name}/figures", "index": k, **figure.truth}
                                for k, figure in enumerate(sample.figures)]
            group.attrs["figures"] = json.dumps([figure.truth for figure in sample.figures])
        if self.output["stats"]:
            group.attrs["stats"] = json.dumps(sample.stats)
            table = group.create_group("grains")
            for column, values in sample.grains.items():
                if column == "mineral":
                    values = np.array([self.labels[m] for m in values], np.uint8)
                self._add(table, column, values, (max(len(values), 1),))
            files["grains"] = f"{name}/grains"
        self._flush()
        return files

    def _flush(self) -> None:
        pass

    def map(self, line: dict[str, Any], name: str) -> np.ndarray:
        return self.root[line["maps"][name]][...]


class Hdf5(_Tree):
    file = "samples.h5"

    @classmethod
    def check(cls, output: dict[str, Any]) -> None:
        _need("h5py", "hdf5")

    def _open(self, path: Path) -> Any:
        try:
            return _need("h5py", "hdf5").File(path, "a")
        except OSError as e:
            raise RaylithError(f"{path} cannot be opened, it was damaged or is in use: {e}") from None

    def _add(self, group: Any, name: str, values: np.ndarray, chunks: tuple[int, ...]) -> None:
        if values.size:
            group.create_dataset(name, data=values, chunks=chunks, compression="gzip",
                                 compression_opts=4, shuffle=True)
        else:
            group.create_dataset(name, data=values)

    def _flush(self) -> None:
        self.root.flush()

    def close(self) -> None:
        self.root.close()


class Zarr(_Tree):
    file = "samples.zarr"

    @classmethod
    def check(cls, output: dict[str, Any]) -> None:
        if int(_need("zarr", "zarr").__version__.partition(".")[0]) < 3:
            raise RaylithError("this output needs zarr 3 or later")

    def _open(self, path: Path) -> Any:
        return _need("zarr", "zarr").open_group(path, mode="a")

    def _add(self, group: Any, name: str, values: np.ndarray, chunks: tuple[int, ...]) -> None:
        group.create_array(name, data=values, chunks=chunks)


STORES: dict[str, Any] = {"folder": Folder, "hdf5": Hdf5, "zarr": Zarr}


# ---- COCO


def _rle(mask: np.ndarray) -> dict[str, Any]:
    """Uncompressed COCO run-length encoding (column by column, starting with zeros)."""
    flat = mask.flatten(order="F")
    edges = np.flatnonzero(np.diff(flat)) + 1
    counts = np.diff(np.concatenate([[0], edges, [flat.size]])).tolist()
    if flat[0]:
        counts.insert(0, 0)
    return {"size": list(mask.shape), "counts": counts}


def _instances(grains: np.ndarray, minerals: np.ndarray, least_px: int) -> Iterator[dict[str, Any]]:
    # A grain eaten by another mineral gives one instance for each of the two.
    pairs = grains.astype(np.int64) * 256 + minerals
    for pair, area in zip(*np.unique(pairs, return_counts=True)):
        if area < least_px or pair < 256:  # too small, or a pore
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


def write_coco(out: Path, store: Any, samples: list[dict[str, Any]], labels: dict[str, int],
               least_px: int = 16) -> None:
    """Grains of fewer than `least_px` pixels are left out."""
    book: dict[str, list] = {
        "images": [],
        "annotations": [],
        "categories": [
            {"id": code, "name": name} for name, code in labels.items() if name not in VOIDS
        ],
    }
    for i, sample in enumerate(samples):
        grains, minerals = (store.map(sample, name) for name in ("grain", "mineral"))
        height, width = grains.shape
        # Views are aligned: the first one stands for all. In HDF5 and Zarr they share one array.
        first = sample["images"][0] if isinstance(sample["images"], list) else sample["images"]
        book["images"].append({"id": i, "file_name": first, "width": width, "height": height})
        for instance in _instances(grains, minerals, least_px):
            instance |= {"id": len(book["annotations"]) + 1, "image_id": i}
            book["annotations"].append(instance)
    (out / "coco.json").write_text(json.dumps(book), encoding="utf-8")
