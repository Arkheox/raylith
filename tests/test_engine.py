"""The Python bridge, checked against an independent NumPy computation."""
import numpy as np
import pytest
import raylith

CATALOG = raylith.Catalog()



def test_crystal_goes_dark_four_times_per_turn():
    stage = np.arange(0, 360, 1.0)
    colors = np.array(CATALOG.colors("quartz", (0, 90, 0), stage.tolist()))
    brightness = colors.sum(axis=1)
    dark = stage[brightness < 1e-9]
    assert dark.tolist() == [0, 90, 180, 270]


def test_section_matches_numpy_eigenvalues():
    n = np.array(CATALOG.indices("olivine", 0.85))
    p1, p, p2 = np.radians([20.0, 50.0, 35.0])

    def rz(a):
        return np.array([[np.cos(a), -np.sin(a), 0], [np.sin(a), np.cos(a), 0], [0, 0, 1]])

    rx = np.array([[1, 0, 0], [0, np.cos(p), -np.sin(p)], [0, np.sin(p), np.cos(p)]])
    r = rz(p1) @ rx @ rz(p2)
    values, vectors = np.linalg.eigh((r @ np.diag(n**-2) @ r.T)[:2, :2])
    n_fast, n_slow, slow_deg = CATALOG.section("olivine", (20, 50, 35), 0.85)
    assert n_slow == pytest.approx(values[0] ** -0.5, abs=1e-12)
    assert n_fast == pytest.approx(values[1] ** -0.5, abs=1e-12)
    slow = np.array([np.cos(np.radians(slow_deg)), np.sin(np.radians(slow_deg))])
    assert abs(slow @ vectors[:, 0]) == pytest.approx(1, abs=1e-12)


def test_michel_levy_bytes():
    chart = np.frombuffer(raylith.michel_levy(200, 3, 2200), np.uint8).reshape(3, 200, 3)
    assert (chart[0] == chart[2]).all()
    assert chart[0, 0].tolist() == [0, 0, 0]


def test_errors_are_python_errors():
    for call in (
        lambda: CATALOG.colors("kryptonite", (0, 0, 0), [0.0]),
        lambda: CATALOG.colors("pyrite", (0, 0, 0), [0.0]),
        lambda: CATALOG.colors("quartz", (0, 0, 0), [0.0], mode="uv"),
        lambda: CATALOG.colors("quartz", (0, 0, 0), [0.0], thickness_um=-1),
        lambda: CATALOG.indices("plagioclase", 1.5),
    ):
        with pytest.raises(ValueError):
            call()
