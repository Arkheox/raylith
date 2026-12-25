"""Euler angles and quaternions say the same thing."""
import numpy as np
import pytest

import raylith
from raylith import RaylithError, Rock, euler_to_quaternion, quaternion_to_euler

RNG = np.random.default_rng(1)


def times(p, q):
    """Hamilton product, written from its definition."""
    (a, b, c, d), (e, f, g, h) = np.moveaxis(p, -1, 0), np.moveaxis(q, -1, 0)
    return np.stack([a * e - b * f - c * g - d * h, a * f + b * e + c * h - d * g,
                     a * g - b * h + c * e + d * f, a * h + b * g - c * f + d * e], -1)


def test_three_turns_make_the_quaternion():
    angles = RNG.uniform([0, 0, 0], [360, 180, 360], (200, 3))
    half = np.radians(angles) / 2
    zero = np.zeros(200)
    first, tilt, last = (np.stack(v, -1) for v in (
        (np.cos(half[:, 0]), zero, zero, np.sin(half[:, 0])), (np.cos(half[:, 1]), np.sin(half[:, 1]), zero, zero),
        (np.cos(half[:, 2]), zero, zero, np.sin(half[:, 2]))))
    expected = times(times(first, tilt), last)
    expected *= np.where(expected[:, :1] < 0, -1, 1)
    np.testing.assert_allclose(euler_to_quaternion(angles), expected, atol=1e-12)


def test_there_and_back():
    turns = RNG.normal(size=(4, 50, 4))
    unit = turns / np.linalg.norm(turns, axis=-1, keepdims=True) * np.where(turns[..., :1] < 0, -1, 1)
    np.testing.assert_allclose(euler_to_quaternion(quaternion_to_euler(turns)), unit, atol=1e-9)
    # Flat and upside down, where two of the angles turn about one line.
    for angles in ([30, 0, 20], [30, 180, 20], [0, 0, 0], [180, 0, 0]):
        q = euler_to_quaternion(angles)
        np.testing.assert_allclose(euler_to_quaternion(quaternion_to_euler(q)), q, atol=1e-9)


def test_the_map_holds_the_same_orientations():
    s = Rock("granite").cut(60, 60, pixel_um=10, seed=2)
    turns, angles = s.quaternion_map(), s.orientation_map()
    assert turns.shape == (60, 60, 4) and turns.dtype == np.float32
    seen = np.isfinite(angles).all(-1)
    assert seen.any()
    dots = (turns[seen] * euler_to_quaternion(angles[seen])).sum(-1)
    np.testing.assert_allclose(abs(dots), 1, atol=1e-6)
    assert np.isnan(turns[~seen]).all()


def test_a_recipe_takes_either():
    angles = [[40, 60, 25], [100, 20, 0]]
    def cut(family):
        return Rock.from_dict({"name": "t", "mosaic": {"size_um": 60}, "phases": [
            {"mineral": "quartz", "fraction": 1, "lattice": [{**family, "spread_deg": 5}]}]}).cut(80, 80, seed=4)
    # Their length does not matter, nor their sign.
    turns = (euler_to_quaternion(angles) * [[3], [-0.5]]).tolist()
    given, meant = cut({"quaternions": turns}), cut({"euler_deg": angles})
    np.testing.assert_allclose(given.quaternion_map(), meant.quaternion_map(), atol=1e-6)


def test_wrong_quaternions_are_told():
    def rock(**family):
        return Rock.from_dict({"name": "t", "phases": [{"mineral": "quartz", "fraction": 1, "lattice": [family]}]})
    for family, message in [
        ({"quaternions": [[0, 0, 0, 0]]}, "not all 0"),
        ({"quaternions": [[1, 0, 0, 0]], "euler_deg": [[0, 0, 0]]}, "two families"),
        ({"quaternions": [[1, 0, 0, 0]], "axis": "c", "along": "pole"}, "alone"),
        ({"quaternions": [[1, 0, 0]]}, "lattice"),
    ]:
        with pytest.raises(RaylithError, match=message):
            rock(**family)
    for wrong in ([1, 2, 3], "abc", 5):
        with pytest.raises(RaylithError, match="4 numbers"):
            raylith.quaternion_to_euler(wrong)
    with pytest.raises(RaylithError, match="all 0"):
        raylith.quaternion_to_euler([0, 0, 0, 0])
