import numpy as np
import pytest
import raylith
from raylith import photo


@pytest.fixture(scope="module")
def section():
    return raylith.Rock("quartzite").cut(160, 160, pixel_um=6, seed=3)


@pytest.mark.parametrize("mode", ["ppl", "xpl"])
def test_the_camera_is_recovered(section, mode):
    target = section.image(mode, exposure=0.6,
                           camera=raylith.Camera(tint=(1.0, 0.8, 0.6), contrast=1.4))
    fitted = section.image(mode, **photo.fit_camera(section, target, mode))
    assert photo.compare(fitted, target)["tones"] < 5
    assert photo.compare(section.image(mode), target)["tones"] > 15


def test_blur_is_recovered(section):
    target = section.image("xpl", camera=raylith.Camera(blur_um=0.8 * section.pixel_um))
    sharp = section.image("xpl", camera=raylith.Camera(blur_um=0.3 * section.pixel_um))
    fitted = section.image("xpl", **photo.fit_camera(section, target, "xpl"))
    wanted = photo.softness(target)
    assert abs(photo.softness(fitted) - wanted) < 0.4 * abs(photo.softness(sharp) - wanted)


def test_an_image_matches_itself(section):
    image = section.image("xpl")
    assert photo.compare(image, image) == {"tones": 0.0, "edges": 1.0, "grains": 1.0}


def test_grain_scale_follows_magnification(section):
    image = section.image("xpl")
    double = np.repeat(np.repeat(image, 2, axis=0), 2, axis=1)
    ratio = photo.grain_scale(double) / photo.grain_scale(image)
    assert 1.6 < ratio < 2.4
