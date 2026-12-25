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


def turned(q, v):
    """A quaternion times a direction, from its definition."""
    q, back = np.asarray(q, float), np.array([1, -1, -1, -1]) * q
    return times(times(q, np.array([0, *v], float)), back)[1:]


def test_same_convention_as_mtex():
    """Numbers printed by MTEX itself in its documentation."""
    # https://mtex-toolbox.github.io/MTEXvsBungeConvention.html: ori.matrix, from the crystal to the specimen.
    matrix = np.array([[0.8872, -0.4417, 0.1330], [0.3797, 0.5355, -0.7544], [0.2620, 0.7198, 0.6428]])
    q = euler_to_quaternion([10, 50, 20])
    np.testing.assert_allclose(np.transpose([turned(q, v) for v in np.eye(3)]), matrix, atol=6e-5)
    # https://mtex-toolbox.github.io/DefinitionAsCoordinateTransform.html: ori * [100] in aluminium, a = 4.04958.
    np.testing.assert_allclose(turned(euler_to_quaternion([10, 20, 30]), [4.04958, 0, 0]), [3.12, 2.48, 0.693], atol=5e-3)
    # The way back, inv(ori).
    np.testing.assert_allclose(quaternion_to_euler(q * [1, -1, -1, -1]), [160, 50, 170], atol=1e-9)


def test_the_section_follows_it_too():
    # The c axis of a crystal given by the angles of MTEX, seen through the quaternion of the map and the pole figure.
    s = Rock.from_dict({"name": "t", "mosaic": {"size_um": 5000}, "phases": [{"mineral": "quartz", "fraction": 1, "inside": {
        "undulose_deg": 0}, "lattice": [{"euler_deg": [[10, 50, 20]], "spread_deg": 0}]}]}).cut(20, 20, seed=1)
    np.testing.assert_allclose(turned(s.quaternion_map()[10, 10], [0, 0, 1]), [0.1330, -0.7544, 0.6428], atol=1e-4)
