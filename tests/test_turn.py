import sys

import numpy as np
import pytest
from PIL import Image

import raylith
from raylith import Catalog, RaylithError, Rock
from raylith.cli import main

CATALOG = Catalog()


@pytest.fixture(scope="module")
def section():
    return Rock("granite").cut(80, 60, pixel_um=8, seed=2)


@pytest.mark.parametrize("kind", ["gif", "webp", "png"])
def test_one_picture_for_each_angle(section, tmp_path, kind):
    path = tmp_path / f"turn.{kind}"
    raylith.save_turn(path, section, step_deg=45, camera=None)
    with Image.open(path) as film:
        assert film.n_frames == 8 and film.size == (60, 60)


def test_a_still_rock_shows_the_images_themselves(section, tmp_path):
    path = tmp_path / "turn.png"
    raylith.save_turn(path, section, step_deg=30, turn_deg=90, turn_image=False, camera=None)
    with Image.open(path) as film:
        for k in range(film.n_frames):
            film.seek(k)
            np.testing.assert_array_equal(np.asarray(film.convert("RGB")), section.image("xpl", 30.0 * k, camera=None))
    assert k == 2


def test_the_rock_turns_with_the_stage(section, tmp_path):
    # After a quarter turn nothing changes between crossed polars, but the place of things.
    path = tmp_path / "turn.png"
    raylith.save_turn(path, section, step_deg=90, turn_deg=180, camera=None)
    with Image.open(path) as film:
        first = np.asarray(film.convert("RGB")).astype(int)
        film.seek(1)
        second = np.asarray(film.convert("RGB")).astype(int)
    assert abs(np.rot90(first, -1) - second).mean() < 3 < abs(first - second).mean()


def test_a_film_shows_the_images(section, tmp_path):
    ffmpeg = pytest.importorskip("imageio_ffmpeg")
    path = tmp_path / "turn.mp4"
    clean = {"turn_image": False, "camera": None, "quality": 100}
    # 81 x 61: films want even sides, a black line fills them.
    odd = Rock("granite").cut(81, 61, pixel_um=8, seed=2)
    raylith.save_turn(path, odd, step_deg=30, turn_deg=90, frame_ms=100, **clean)
    film = ffmpeg.read_frames(str(path))
    about = next(film)
    assert about["size"] == (82, 62) and about["fps"] == 10 and "h264" in about["codec"] and "yuv420p" in about["pix_fmt"]
    frames = [np.frombuffer(f, np.uint8).reshape(62, 82, 3) for f in film]
    assert len(frames) == 3
    for k, frame in enumerate(frames):
        wanted = odd.image("xpl", 30.0 * k, camera=None).astype(int)
        # Films keep one colour for four pixels: tones are compared, not each pixel.
        assert abs(frame[:61, :81].mean((0, 1)) - wanted.mean((0, 1))).max() < 3
        assert abs(frame[:61, :81].mean(2) - wanted.mean(2)).mean() < 6
        assert frame[61].max() < 40
    assert [p.name for p in tmp_path.iterdir()] == ["turn.mp4"]


def test_without_the_package_a_film_says_what_to_install(section, tmp_path, monkeypatch):
    monkeypatch.setitem(sys.modules, "imageio_ffmpeg", None)
    monkeypatch.setenv("PATH", "")
    with pytest.raises(RaylithError, match=r"raylith\[mp4\]"):
        raylith.save_turn(tmp_path / "a.mp4", section)


def test_wrong_films_are_refused(section, tmp_path):
    for name, more, message in [("a.avi", {}, "must end with"), ("a.gif", {"step_deg": 0}, "above 0"),
                                ("a.gif", {"plate_nm": [0, 900]}, "wedge")]:
        with pytest.raises(RaylithError, match=message):
            raylith.save_turn(tmp_path / name, section, **more)


def test_a_wedge_is_a_plate_that_grows(section):
    wedge = section.image("xpl", plate_nm=[0, 1600], camera=None)
    for column in (0, 33, 79):
        plate = section.image("xpl", plate_nm=1600 * (column + 0.5) / 80, camera=None)
        assert abs(wedge[:, column].astype(int) - plate[:, column]).mean() < 2
    for wrong in ([1], [0, 1, 2], [0, float("nan")]):
        with pytest.raises(RaylithError, match="plate_nm"):
            section.image("xpl", plate_nm=wrong)


def test_penninite_is_blue_and_usual_chlorite_grey():
    def color(mineral):
        return np.asarray(CATALOG.colors(mineral, (0, 90, 0), [45.0]))[0]
    blue, grey = color("penninite"), color("chlorite")
    assert blue[2] > 1.25 * blue[1] and blue[2] > 2.5 * blue[0]
    assert grey[2] < 1.6 * min(grey[0], grey[1])


def test_commands(tmp_path):
    asked = ["render", "granite", "--width", "50", "--height", "50", "--pixel-um", "8", "--mode", "xpl", "--out", str(tmp_path)]
    assert main([*asked, "--turn", "--turn-step-deg", "90", "--conoscopy", "20", "20", "--conoscopy", "5", "9"]) == 0
    assert main([*asked, "--turn", "webp", "--turn-step-deg", "90", "--plate-nm", "0", "1600"]) == 0
    assert {"granite_xpl_turn.gif", "granite_xpl_turn.webp", "granite_figure_20_20_0.png",
            "granite_figure_5_9_0.png"} <= {p.name for p in tmp_path.iterdir()}
    assert main([*asked, "--plate-nm", "1", "2", "3"]) != 0
