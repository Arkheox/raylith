"""Labelled thin sections for machine learning.

    python -m raylith.dataset out --rocks granite gabbro --count 100

Each sample gives:

    image/<name>_1.jpg        plane-polarized light
    image/<name>_2.jpg ...    crossed polars, one image per stage angle, pixel-aligned
    mask/<name>.png           mineral of each pixel (codes in labels.json)
    grains/<name>.png         grain of each pixel, 16 bits, numbered from 1
    manifest.jsonl            rock, seed and settings of each sample
    coco.json                 one instance per grain and mineral, with --coco
"""
from __future__ import annotations

import argparse
import json
import random
from pathlib import Path

import numpy as np
from PIL import Image

from . import Rock, __version__, rocks

XPL_ANGLES = (0, 15, 30, 45, 60, 75, 90)


def _rle(mask: np.ndarray) -> dict:
    """Uncompressed COCO run-length encoding (column by column, starting with zeros)."""
    flat = mask.flatten(order="F")
    edges = np.flatnonzero(np.diff(flat)) + 1
    bounds = np.concatenate([[0], edges, [flat.size]])
    counts = np.diff(bounds).tolist()
    if flat[0]:
        counts.insert(0, 0)
    return {"size": list(mask.shape), "counts": counts}


def _instances(grains: np.ndarray, mask: np.ndarray, min_pixels: int):
    # A grain eaten by another mineral gives one instance for each of the two.
    pairs = grains.astype(np.int64) * 256 + mask
    for pair in np.unique(pairs):
        inside = pairs == pair
        area = int(inside.sum())
        if area < min_pixels:
            continue
        rows, columns = np.flatnonzero(inside.any(1)), np.flatnonzero(inside.any(0))
        x, y = int(columns[0]), int(rows[0])
        yield {
            "category_id": int(pair % 256),
            "area": area,
            "bbox": [x, y, int(columns[-1]) - x + 1, int(rows[-1]) - y + 1],
            "segmentation": _rle(inside),
            "iscrowd": 0,
        }


def write(
    out: str | Path,
    rock_names: list[str] | None = None,
    count: int = 10,
    *,
    size: tuple[int, int] = (1000, 1000),
    pixel_um: tuple[float, float] = (2.0, 4.0),
    xpl_angles: tuple[float, ...] = XPL_ANGLES,
    variation: float = 0.2,
    supersample: int = 2,
    seed: int = 0,
    labels: dict[str, int] | None = None,
    coco: bool = False,
) -> None:
    """Writes `count` samples, going through the rocks in turn.

    size: (width, height). pixel_um: range in which the magnification is drawn.
    supersample: samples per pixel along each axis; 1 is about four times faster, with harder edges.
    labels: code of each mineral in the masks; by default they are numbered from 1.
    The same arguments always give the same files.
    """
    names = rock_names or rocks()
    unknown = sorted(set(names) - set(rocks()))
    if unknown:
        raise ValueError(f"unknown rocks: {', '.join(unknown)}")
    if labels is None:
        minerals = {m for n in names for m in Rock(n).cut(1, 1, supersample=1).minerals}
        labels = {m: i for i, m in enumerate(sorted(minerals), start=1)}
    out = Path(out)
    for folder in ("image", "mask", "grains"):
        (out / folder).mkdir(parents=True, exist_ok=True)
    (out / "labels.json").write_text(json.dumps(labels, indent=2) + "\n")
    book = {
        "images": [],
        "annotations": [],
        "categories": [{"id": code, "name": name} for name, code in labels.items()],
    }
    with open(out / "manifest.jsonl", "w") as manifest:
        for i in range(count):
            rng = random.Random(f"{seed}-{i}")
            rock_name = names[i % len(names)]
            name = f"{rock_name}_{seed}_{i:05d}"
            sample = {
                "name": name,
                "rock": rock_name,
                "seed": rng.getrandbits(48),
                "pixel_um": round(rng.uniform(*pixel_um), 3),
                "variation": variation,
                "size": list(size),
                "supersample": supersample,
                "xpl_angles": list(xpl_angles),
                "raylith": __version__,
            }
            rock = Rock(rock_name).vary(variation, sample["seed"])
            section = rock.cut(*size, pixel_um=sample["pixel_um"], seed=sample["seed"],
                               supersample=supersample)
            missing = sorted(set(section.minerals) - set(labels))
            if missing:
                raise ValueError(f"no label for: {', '.join(missing)}")
            # One microscope per sample: the same settings for all its images.
            optics = {
                "blur_um": rng.uniform(0.4, 1.4),
                "noise": rng.uniform(0.003, 0.012),
                "vignetting": rng.uniform(0.0, 0.25),
                "defocus_um": rng.uniform(3.0, 8.0),
            }
            light = rng.uniform(0.85, 1.15)
            views = [("ppl", 0.0, 0.68 * light)] + [("xpl", a, 1.1 * light) for a in xpl_angles]
            for k, (mode, angle, exposure) in enumerate(views, start=1):
                image = section.image(mode, angle, exposure=exposure, camera_seed=k, **optics)
                Image.fromarray(image).save(out / "image" / f"{name}_{k}.jpg", quality=95)
            codes = np.array([labels[m] for m in section.minerals], np.uint8)
            mask = codes[section.mineral_map()]
            Image.fromarray(mask).save(out / "mask" / f"{name}.png")
            _, grains = np.unique(section.grain_map(), return_inverse=True)
            grains = grains.reshape(mask.shape) + 1
            if grains.max() > 65535:
                raise ValueError(f"{name}: too many grains for a 16-bit mask, use smaller images")
            Image.fromarray(grains.astype(np.uint16)).save(out / "grains" / f"{name}.png")
            manifest.write(json.dumps(sample | {"optics": optics, "light": light}) + "\n")
            if coco:
                width, height = size
                book["images"].append(
                    {"id": i, "file_name": f"image/{name}_1.jpg", "width": width, "height": height}
                )
                for instance in _instances(grains, mask, min_pixels=16):
                    instance |= {"id": len(book["annotations"]) + 1, "image_id": i}
                    book["annotations"].append(instance)
    if coco:
        (out / "coco.json").write_text(json.dumps(book))


def main() -> None:
    parser = argparse.ArgumentParser(prog="python -m raylith.dataset", description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("out")
    parser.add_argument("--rocks", nargs="+", choices=rocks(), metavar="ROCK")
    parser.add_argument("--count", type=int, default=10)
    parser.add_argument("--size", type=int, nargs=2, default=(1000, 1000), metavar=("W", "H"))
    parser.add_argument("--pixel-um", type=float, nargs=2, default=(2.0, 4.0), metavar=("MIN", "MAX"))
    parser.add_argument("--variation", type=float, default=0.2)
    parser.add_argument("--supersample", type=int, default=2)
    parser.add_argument("--seed", type=int, default=0)
    parser.add_argument("--labels", type=Path, help="JSON file: mineral name -> code")
    parser.add_argument("--coco", action="store_true")
    a = parser.parse_args()
    labels = json.loads(a.labels.read_text()) if a.labels else None
    write(a.out, a.rocks, a.count, size=tuple(a.size), pixel_um=tuple(a.pixel_um),
          variation=a.variation, supersample=a.supersample, seed=a.seed, labels=labels, coco=a.coco)


if __name__ == "__main__":
    main()
