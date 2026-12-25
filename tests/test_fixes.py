"""Errors that were found once, and must not come back."""
import numpy as np
import pytest

import raylith

ROCK = """version: 1
name: balls
mosaic: { size_um: 60 }
phases:
  - { mineral: garnet, fraction: 0.1, habit: rounded, size_um: 500, shape: { size_spread: 0.0 } }
  - { mineral: quartz, fraction: rest }
"""


def test_large_crystals_are_not_too_many_in_small_images():
    rock = raylith.Rock.from_yaml(ROCK)
    shares = []
    for seed in range(400):
        section = rock.cut(25, 25, pixel_um=20, seed=seed, supersample=1)
        shares.append((section.mineral_map() == section.minerals.index("garnet")).mean())
    error = np.std(shares) / len(shares) ** 0.5
    assert error < 0.015
    assert abs(np.mean(shares) - 0.1) < 3 * error


def test_each_sample_and_each_view_has_its_own_noise():
    text = ("rocks: [marble]\ncount: 2\ncut: { width: 120, height: 120, pixel_um: 4 }\n"
            "views: [{ mode: ppl }, { mode: ppl }]\ncamera: { noise: 0.03 }")
    noises = []
    for sample in raylith.Simulation.from_yaml(text):
        s = sample.settings
        section = raylith.Rock("marble").vary(s["vary"], s["seed"]).cut(**s["cut"], seed=s["seed"])
        clean = section.image("ppl", camera=raylith.Camera(**{**s["camera"], "noise": 0}))
        noises += [(image.astype(float) - clean).ravel() for image in sample.images]
    assert np.std(noises[0]) > 1
    alike = np.corrcoef(noises) - np.eye(4)
    assert np.abs(alike).max() < 0.05


@pytest.mark.parametrize("encoding", ["utf-8", "utf-8-sig", "utf-16"])
def test_files_of_windows_are_read(tmp_path, encoding):
    path = tmp_path / "rock.yml"
    path.write_text("# é\n" + ROCK.replace("\n", "\r\n"), encoding=encoding, newline="")
    assert raylith.Rock.open(path).name == "balls"
    plan = tmp_path / "plan.yml"
    plan.write_text("rocks: [rock.yml]\ncount: 1\n", encoding=encoding)
    assert list(raylith.Simulation.open(plan).rocks) == ["balls"]


def test_other_encodings_are_told_plainly(tmp_path):
    path = tmp_path / "rock.yml"
    path.write_text("# é\n" + ROCK, encoding="latin-1")
    with pytest.raises(raylith.RaylithError, match="save it again from your editor, with the encoding UTF-8"):
        raylith.Rock.open(path)
