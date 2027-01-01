"""Crosses of staurolite: two whole crystals grown through each other, at the angles that the cell gives."""
import numpy as np
import pytest

import raylith
from raylith import RaylithError, Rock

# a, b, c in angstroms, from the catalogue, and the planes of the two laws.
CELL = np.array([7.87, 16.57, 5.65])
LAWS = {60: ([2, 3, 1], 1), 90: ([0, 3, 1], 2)}


def schist(twins, **more):
    phase = {"mineral": "staurolite", "fraction": 0.3, "habit": "crystal", "size_um": 700, "twins": twins,
             # Straight crystals: a bend would turn one arm more than the other.
             "inside": {"undulose_deg": 0}, **more}
    # Groups of three have their own tests, in test_realism.py.
    return {"name": "t", "mosaic": {"size_um": 100}, "settings": {"twin": {"third_chance": 0}}, "phases": [phase, {"mineral": "quartz", "fraction": "rest"}]}


def cut(twins, **more):
    return Rock.from_dict(schist(twins, **more)).cut(250, 250, pixel_um=10, seed=3, supersample=1)


def c_axis(q):
    w, x, y, z = np.moveaxis(q.astype(float), -1, 0)
    return np.stack([2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)], -1)


@pytest.mark.parametrize("angle", [60, 90])
def test_the_two_crystals_make_the_angle_of_their_law(angle):
    plane, code = LAWS[angle]
    # Half a turn about the pole of the plane: the c axes end up twice as far apart as c is from that pole.
    pole = np.array(plane) / CELL
    expected = 2 * np.degrees(np.arccos(pole[2] / np.linalg.norm(pole)))
    expected = min(expected, 180 - expected)
    assert expected == pytest.approx(angle, abs=1.5)
    s = cut({"share": 1, "cross_deg": angle})
    grains, twins, axes = s.grain_map(), s.twin_map(), c_axis(s.quaternion_map())
    staurolite = s.mineral_map() == s.minerals.index("staurolite")
    assert set(np.unique(twins[staurolite])) == {0, code} and not twins[~staurolite].any()
    crossed = 0
    for g in np.unique(grains[staurolite]):
        own, other = (axes[(grains == g) & staurolite & (twins == t)] for t in (0, code))
        if len(own) and len(other):  # both are in the same grain
            between = np.degrees(np.arccos(min(abs(own[0] @ other[0]), 1)))
            assert between == pytest.approx(expected, abs=0.1)
            crossed += 1
    assert crossed > 5


def test_the_share_of_crosses_is_the_one_asked():
    def crossed(share):
        s = cut({"share": share}, size_um=300)
        twins, grains, own = s.twin_map(), s.grain_map(), s.mineral_map() == s.minerals.index("staurolite")
        numbers = np.unique(grains[own])
        return np.mean([twins[grains == g].any() for g in numbers])
    assert crossed(0) == 0
    # The slide misses the second crystal of some of them.
    assert 0.2 < crossed(0.5) < 0.55 < crossed(1)


def halves(size, angle=90, **more):
    """Share of the second crystal in the crosses."""
    rock = {**schist({"share": 1, "cross_deg": angle}, size_um=300, **more), "settings": {"twin": {"cross_size": size, "third_chance": 0}}}
    s = Rock.from_dict(rock).cut(250, 250, pixel_um=10, seed=3, supersample=1)
    twins, own = s.twin_map(), s.mineral_map() == s.minerals.index("staurolite")
    return (twins > 0).sum() / own.sum(), own.mean()


def test_the_second_crystal_has_the_size_asked():
    for angle in LAWS:
        # Alike, each fills half of the cross.
        assert halves([1, 1], angle)[0] == pytest.approx(0.5, abs=0.08)
    shares = [halves([size, size])[0] for size in (0.3, 0.6, 1)]
    assert 0 < shares[0] < 0.05 < shares[1] < 0.3 < shares[2]
    # Whatever it is, the recipe keeps its shares.
    for size in ([0.3, 0.3], [0.5, 1]):
        assert halves(size)[1] == pytest.approx(0.3, abs=0.04)


def test_the_slanted_cross_is_the_most_frequent():
    # 9 for 1 in the catalogue, after Hurst, Donnay and Donnay (1956).
    s = Rock.from_dict(schist({"share": 1}, size_um=150)).cut(400, 400, pixel_um=10, seed=5, supersample=1)
    grains, twins = s.grain_map(), s.twin_map()
    slanted, right = (len(np.unique(grains[twins == code])) for code in (1, 2))
    assert slanted + right > 300
    assert slanted / (slanted + right) == pytest.approx(0.9, abs=0.05)


@pytest.mark.parametrize(("change", "message"), [
    ({"twins": {"cross_deg": 45}}, "at 60 or 90 degrees"),
    ({"twins": {"share": 2}}, "between 0 and 1"),
    ({"mineral": "garnet", "twins": {"share": 0.5}}, "'garnet' has no twins"),
    ({"mineral": "microcline", "twins": {"cross_deg": 60}}, "does not grow in crosses"),
    ({"habit": "rounded", "twins": {"share": 0.5}}, "need whole crystals"),
])
def test_wrong_twins_are_told(change, message):
    recipe = schist({})
    recipe["phases"][0].update(change)
    with pytest.raises(RaylithError, match=message):
        Rock.from_dict(recipe)


def test_the_share_works_for_the_other_twins():
    for mineral in ("plagioclase", "orthoclase", "microcline", "calcite", "clinopyroxene"):
        rock = {"name": "t", "mosaic": {"size_um": 200}, "phases": [
            {"mineral": mineral, "fraction": 1, "twins": {"share": 0}}]}
        if mineral in raylith.minerals():
            assert not Rock.from_dict(rock).cut(80, 80, pixel_um=10).twin_map().any(), mineral
            rock["phases"][0]["twins"]["share"] = 1
            assert Rock.from_dict(rock).cut(80, 80, pixel_um=10).twin_map().any(), mineral
