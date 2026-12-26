"""Real and simulated views, shuffled, to submit to petrographers.

Usage: python examples/blind_test.py [output_dir] [views_per_rock]

Writes numbered images, an empty `answers.csv` to fill in, and `key.csv`: keep that one to yourself.
"""
import csv
import random
import sys
from pathlib import Path

import numpy as np
import raylith
from compare import REAL, SETTINGS, middle
from PIL import Image
from raylith import photo

SIDE = 300


def views(image, count, rng):
    """Square views without the masked corners, all saved the same way."""
    image = middle(image)
    n = image.shape[0] - SIDE
    for _ in range(count):
        i, j = rng.randint(0, n), rng.randint(0, n)
        yield Image.fromarray(image[i : i + SIDE, j : j + SIDE]).resize((600, 600), Image.LANCZOS)


def main(out, count):
    rng = random.Random(1)
    kept = []
    for k, (name, (pixel_um, thickness_um, crossed)) in enumerate(SETTINGS.items()):
        real = {
            mode: np.asarray(Image.open(REAL / name / f"{f}.jpg").convert("RGB"))
            for mode, f in (("ppl", "ppl"), ("xpl", crossed))
        }
        n = 3 * SIDE // 2 + 30
        section = raylith.Rock(name).cut(
            n, n, pixel_um=pixel_um, seed=100 + k, thickness_um=thickness_um
        )
        for mode, picture in real.items():
            made = section.image(mode, **photo.fit_camera(section, middle(picture), mode, vignetting=0))
            for source, image in (("real", picture), ("simulated", made)):
                kept += [(v, name, mode, source) for v in views(image, count, rng)]
    rng.shuffle(kept)
    out.mkdir(parents=True, exist_ok=True)
    with open(out / "key.csv", "w", newline="") as key, open(out / "answers.csv", "w", newline="") as answers:
        key, answers = csv.writer(key), csv.writer(answers)
        key.writerow(["image", "rock", "light", "source"])
        answers.writerow(["image", "real or simulated", "what gave it away"])
        for i, (view, *truth) in enumerate(kept, start=1):
            view.save(out / f"{i:03}.jpg", quality=92)
            key.writerow([f"{i:03}", *truth])
            answers.writerow([f"{i:03}", "", ""])
    print(f"{len(kept)} images in {out}")


if __name__ == "__main__":
    main(
        Path(sys.argv[1] if len(sys.argv) > 1 else "blind_test"),
        int(sys.argv[2]) if len(sys.argv) > 2 else 1,
    )
