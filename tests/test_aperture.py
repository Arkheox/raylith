"""The aperture of the objective: finest detail, depth of focus and light lost on the edges."""
import numpy as np
import pytest

import raylith
from raylith import Camera, RaylithError, Rock

CLEAN = {"noise": 0, "vignetting": 0, "tint": (1, 1, 1)}


def linear(image):
    v = image / 65535
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def spread(section, defocus_um=0, **camera):
    """Standard deviation of the blur, from how much the middle of a sharp edge slopes."""
    def edge(lens):
        # Tones far from the soft end of the curve, where light and image are in proportion.
        image = section.image("rl", camera=lens, bits=16, exposure=0.5, defocus_um=defocus_um)
        return linear(image)[..., 1]
    sharp, soft = edge(Camera(blur_um=0, **CLEAN)), edge(Camera(**{"blur_um": 0, **CLEAN, **camera}))
    # A Gaussian blur of variance v turns each wave k into exp(-k^2 v / 2).
    window = np.outer(*[np.hanning(n) for n in sharp.shape])
    waves = [np.fft.fft2((v - v.mean()) * window) for v in (sharp, soft)]
    ky, kx = (2 * np.pi * np.fft.fftfreq(n, section.pixel_um) for n in sharp.shape)
    k2 = kx**2 + ky[:, None] ** 2
    kept = (k2 > 0.02) & (k2 < 1.0)
    ratio = (waves[1] * waves[0].conj()).real[kept], (abs(waves[0]) ** 2)[kept]
    tries = np.linspace(0, 4, 801)
    return tries[np.argmin([np.square(ratio[0] - ratio[1] * np.exp(-k2[kept] * v / 2)).sum() for v in tries])] ** 0.5


@pytest.fixture(scope="module")
def ore():
    return Rock("sulfide_ore").cut(256, 256, pixel_um=0.4, seed=1, supersample=1)


@pytest.mark.parametrize("aperture", [0.1, 0.15, 0.25])
def test_the_finest_detail_follows_the_aperture(ore, aperture):
    expected = np.sqrt(2) * 0.55 / (2 * np.pi * aperture)
    assert spread(ore, aperture=aperture) == pytest.approx(expected, rel=0.08)
    # The faults of the lens come on top.
    assert spread(ore, aperture=aperture, blur_um=0.6) == pytest.approx(np.hypot(expected, 0.6), rel=0.08)


def sharpness(section, aperture, defocus_um):
    image = section.image("xpl", 30, camera=Camera(aperture=aperture, blur_um=0, **CLEAN), defocus_um=defocus_um)
    return np.abs(np.diff(image.astype(float), axis=1)).mean()


def test_a_wide_aperture_has_a_shallow_focus():
    s = Rock("quartzite").cut(200, 200, pixel_um=0.5, seed=2, supersample=1)
    # In focus the wide lens shows more; far from focus, the narrow one.
    assert sharpness(s, 0.65, 0) > 1.05 * sharpness(s, 0.1, 0)
    assert sharpness(s, 0.65, 15) < 0.8 * sharpness(s, 0.1, 15)


def test_a_narrow_aperture_loses_light_on_steep_edges():
    s = Rock("dunite").cut(200, 200, pixel_um=1, seed=2, supersample=1)
    light = [linear(s.image("ppl", camera=Camera(aperture=a, blur_um=0, **CLEAN), defocus_um=0, exposure=0.4, bits=16)).mean()
             for a in (0.1, 0.25, 0.65)]
    assert light[0] < light[1] < light[2]


def test_without_aperture_nothing_changes():
    s = Rock("granite").cut(60, 60, pixel_um=4, seed=2)
    assert Camera().aperture is None and Camera().to_dict()["aperture"] is None
    np.testing.assert_array_equal(s.image("xpl"), s.image("xpl", camera=Camera(aperture=None)))
    assert Camera(aperture=0.25).replace(noise=0).aperture == 0.25


def test_wrong_apertures_are_told():
    for wrong in (0, 1.25, float("nan")):
        with pytest.raises(RaylithError, match="aperture must be between"):
            Camera(aperture=wrong)
    simulation = {"version": 1, "rocks": ["granite"], "views": [{"mode": "ppl"}], "camera": {"aperture": {"between": [0.1, 3]}}}
    with pytest.raises(RaylithError, match="aperture"):
        raylith.Simulation(simulation)


def brightness(section, mode="ppl", exposure=0.1, **camera):
    lens = Camera(blur_um=0, **CLEAN, **camera)
    return linear(section.image(mode, camera=lens, defocus_um=0, exposure=exposure, bits=16)).mean()


def test_light_grows_as_the_square_of_the_aperture():
    s = Rock("quartzite").cut(60, 60, pixel_um=4, seed=2, supersample=1)
    # The exposure is set again for every lens, unless it is said for which one it was made.
    usual = brightness(s, aperture=0.25)
    assert brightness(s, aperture=0.25, exposed_for=0.25) == pytest.approx(usual, rel=1e-4)
    assert brightness(s, aperture=0.5, exposed_for=0.25) == pytest.approx(4 * brightness(s, aperture=0.5), rel=1e-3)
    # The diaphragm of the condenser holds the light back; opened wider than the lens, it adds nothing.
    closed = brightness(s, aperture=0.5, condenser=0.25, exposed_for=0.25)
    assert closed == pytest.approx(brightness(s, aperture=0.5), rel=1e-3)
    assert brightness(s, aperture=0.5, condenser=0.9, exposed_for=0.5) == brightness(s, aperture=0.5)
    # Light reflected by the slide comes through the objective.
    assert brightness(s, "rl", aperture=0.5, condenser=0.1, exposed_for=0.5) == brightness(s, "rl", aperture=0.5)


def test_a_closed_condenser_deepens_the_focus_and_loses_detail():
    s = Rock("quartzite").cut(200, 200, pixel_um=0.5, seed=2, supersample=1)

    def seen(condenser, defocus_um):
        lens = Camera(aperture=0.65, condenser=condenser, blur_um=0, **CLEAN)
        # Plain light: between crossed polars, an open condenser also fades the colours.
        return np.abs(np.diff(s.image("ppl", 30, camera=lens, defocus_um=defocus_um).astype(float), axis=1)).mean()
    assert seen(0.1, 0) < seen(None, 0)
    assert seen(0.1, 15) > 1.2 * seen(None, 15)


def test_condenser_needs_a_lens():
    for name in ("condenser", "exposed_for"):
        with pytest.raises(RaylithError, match=f"{name} does nothing without the aperture"):
            Camera(**{name: 0.2})
        with pytest.raises(RaylithError, match=f"{name} must be between"):
            Camera(aperture=0.2, **{name: 2})
