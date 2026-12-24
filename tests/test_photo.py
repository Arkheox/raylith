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
    assert photo.compare(image, image) == {
        "tones": 0, "light": 0, "colors": 0, "edges": 1, "grains": 1, "spectrum": 0}


def test_each_measure_sees_its_own_defect(section):
    image = section.image("xpl")
    blurred = section.image("xpl", camera=raylith.Camera(blur_um=1.5 * section.pixel_um))
    assert photo.compare(blurred, image)["spectrum"] > 3
    # Two halves, red and green, then yellow and black: same tones in each channel.
    a, b = np.zeros((2, 40, 40, 3), np.uint8)
    a[:20, :, 0], a[20:, :, 1] = 200, 200
    b[:20, :, :2] = 200
    gap = photo.compare(a, b)
    assert gap["tones"] == 0 and gap["colors"] > 10


def test_distances_between_sets_of_features():
    rng = np.random.default_rng(0)
    a, b = rng.normal(size=(2, 4000, 3))
    assert photo.frechet_distance(a, a) == pytest.approx(0, abs=1e-6)
    # Known for normal laws: gap of the means, plus the gap of the deviations.
    assert photo.frechet_distance(a, 2 * b + 1) == pytest.approx(3 + 3, abs=0.5)
    assert abs(photo.kernel_distance(a, b)) < 0.1 < photo.kernel_distance(a, b + 1)


def test_grain_scale_follows_magnification(section):
    image = section.image("xpl")
    double = np.repeat(np.repeat(image, 2, axis=0), 2, axis=1)
    ratio = photo.grain_scale(double) / photo.grain_scale(image)
    assert 1.6 < ratio < 2.4


def test_every_option_counts(section):
    image, other = section.image("xpl"), raylith.Rock("quartzite").cut(160, 160, pixel_um=6, seed=4).image("xpl")
    usual = photo.compare(image, other)
    for option, value, name in [("trim", 0.2, "tones"), ("edge_threshold", 40, "edges"), ("grain_level", 0.6, "grains"),
                                ("scales_px", (20, 4), "spectrum"), ("rings", 8, "spectrum"), ("directions", 5, "colors")]:
        assert photo.compare(image, other, **{option: value})[name] != usual[name]
    assert photo.softness(image, far_px=6) != photo.softness(image) != photo.softness(image, quantile=0.9)
    assert photo.fit_camera(section, other, "xpl", contrasts=[1.3])["camera"].contrast == pytest.approx(1.3)
    with pytest.raises(raylith.RaylithError):
        photo.compare(image, other, trim=0.5)
