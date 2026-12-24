import json

import numpy as np
import pytest
from PIL import Image

from raylith import dataset


def make(out, **options):
    dataset.write(out, ["granite", "marble"], 3, size=(60, 40), pixel_um=(15, 25), seed=4, **options)


def test_files_line_up_and_can_be_reproduced(tmp_path):
    make(tmp_path / "a", coco=True)
    make(tmp_path / "b", coco=True)
    files = sorted(p.relative_to(tmp_path / "a") for p in (tmp_path / "a").rglob("*.*"))
    assert len(files) == 3 * (8 + 2) + 3
    for f in files:
        assert (tmp_path / "a" / f).read_bytes() == (tmp_path / "b" / f).read_bytes(), f

    labels = json.loads((tmp_path / "a/labels.json").read_text())
    samples = [json.loads(line) for line in open(tmp_path / "a/manifest.jsonl")]
    assert [s["rock"] for s in samples] == ["granite", "marble", "granite"]
    assert samples[0]["seed"] != samples[2]["seed"]
    for s in samples:
        mask = np.asarray(Image.open(tmp_path / f"a/mask/{s['name']}.png"))
        grains = np.asarray(Image.open(tmp_path / f"a/grains/{s['name']}.png"))
        assert mask.shape == grains.shape == (40, 60) and grains.min() == 1
        assert set(np.unique(mask)) <= set(labels.values())


def test_coco_masks_decode_to_the_grains(tmp_path):
    make(tmp_path, coco=True)
    book = json.loads((tmp_path / "coco.json").read_text())
    assert book["annotations"]
    for a in book["annotations"]:
        counts, (height, width) = a["segmentation"]["counts"], a["segmentation"]["size"]
        flat = np.repeat(np.arange(len(counts)) % 2, counts)
        inside = flat.reshape(height, width, order="F").astype(bool)
        x, y, w, h = a["bbox"]
        assert inside.sum() == a["area"] == inside[y : y + h, x : x + w].sum()
        name = book["images"][a["image_id"]]["file_name"][6:-6]
        assert (np.asarray(Image.open(tmp_path / f"mask/{name}.png"))[inside] == a["category_id"]).all()


def test_missing_labels_are_reported(tmp_path):
    with pytest.raises(ValueError, match="no label for"):
        make(tmp_path, labels={"quartz": 1})
    with pytest.raises(ValueError, match="unknown rocks"):
        dataset.write(tmp_path, ["cheese"], 1)
