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


@pytest.mark.parametrize("mode", ["ppl", "xpl"])
def test_nothing_is_left_when_the_photograph_is_its_own_section(section, mode):
    """Dark corners, noise and blur of the photograph are not taken for its tones, nor for one another."""
    for blur_px, noise, vignetting in [(0.5, 0.006, 0.12), (2, 0.01, 0.12), (0.8, 0.0, 0.4)]:
        camera = raylith.Camera(blur_um=blur_px * section.pixel_um, noise=noise, vignetting=vignetting, tint=(1, 0.8, 0.6),
                                contrast=1.4, seed=5)
        target = section.image(mode, exposure=0.7, camera=camera)
        fitted = photo.fit_camera(section, target, mode, most_blur_px=4, vignetting=vignetting)
        found, image = fitted["camera"], section.image(mode, **fitted)
        assert found.blur_um / section.pixel_um == pytest.approx(blur_px, abs=0.2)
        assert found.noise == pytest.approx(noise, abs=0.002) and found.contrast == pytest.approx(1.4, abs=0.11)
        assert image.mean() == pytest.approx(target.mean(), abs=0.5) and photo.compare(image, target)["tones"] < 0.5


def test_blur_is_recovered(section):
    # Other grains than those of the photograph, and noise that hides the softness of its edges.
    # One small section has more edges than another: the middle value of three counts.
    others = [raylith.Rock("quartzite").cut(160, 160, pixel_um=6, seed=seed) for seed in (5, 7, 9)]
    for blur_px, noise in [(0.5, 0.0), (0.8, 0.03), (2, 0.03)]:
        target = section.image("xpl", camera=raylith.Camera(blur_um=blur_px * section.pixel_um, noise=noise, seed=5))
        found = [photo.fit_camera(other, target, "xpl", most_blur_px=4)["camera"] for other in others]
        assert np.median([c.blur_um for c in found]) / section.pixel_um == pytest.approx(blur_px, abs=0.25)
        # A camera of more contrast makes noise stronger: neither is known better than the other.
        assert np.median([c.noise for c in found]) == pytest.approx(noise, abs=0.012)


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


FINE = raylith.Rock.from_dict({"name": "t", "mosaic": {"size_um": 90}, "phases": [
    {"mineral": "plagioclase", "fraction": 0.4, "habit": "crystal", "size_um": 140},
    {"mineral": "augite", "fraction": 0.2, "habit": "crystal", "size_um": 120}, {"mineral": "quartz", "fraction": "rest"}]})


@pytest.mark.parametrize("thickness", [24, 36])
def test_thickness_is_found_again(thickness):
    """Slides of known thickness, other grains than those of the search, and a camera that it does not know."""
    camera = raylith.Camera(blur_um=2, tint=(0.95, 0.9, 0.8), contrast=1.2, noise=0.01)
    slide = FINE.cut(200, 200, pixel_um=14, seed=50, thickness_um=thickness)
    crossed, plain = slide.image("xpl", exposure=1.6, camera=camera), slide.image("ppl", exposure=0.9, camera=camera)
    found = photo.fit_thickness(FINE, crossed, plain, pixel_um=14, draws=2, thicknesses_um=(18, 24, 30, 36, 42))
    assert found["thickness_um"] == pytest.approx(thickness, abs=2.5)
    assert found["range_um"][0] <= found["thickness_um"] - found["error_um"] < found["thickness_um"] < found["range_um"][1]
    assert found["error_um"] < 3 and min(found["gaps"].values()) < 3 * found["expected_gap"]


def test_thickness_refuses_what_makes_no_sense():
    image = np.zeros((160, 160, 3), np.uint8)
    for wrong, message in [({"thicknesses_um": [20, 30]}, "five different"), ({"draws": 1}, "at least 2"), ({"contrasts": []}, "at least one")]:
        with pytest.raises(raylith.RaylithError, match=message):
            photo.fit_thickness(FINE, image, pixel_um=5, **wrong)
    with pytest.raises(raylith.RaylithError, match="8-bit colours"):
        photo.fit_thickness(FINE, image[..., 0], pixel_um=5)
    with pytest.raises(raylith.RaylithError, match="too small"):
        photo.fit_thickness(FINE, image[:20], pixel_um=5)
