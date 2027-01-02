"""Rocks that flowed around their hard grains, veins that branch, colours that drift, alteration along the cracks."""
import copy

import numpy as np
import pytest
from raylith import RaylithError, Rock

ndimage = pytest.importorskip("scipy.ndimage")


def mylonite(wrapped, tilt=0):
    return Rock.from_dict({
        "name": "t", "mosaic": {"size_um": 90}, "foliation": {"tilt_deg": tilt},
        "phases": [
            {"mineral": "garnet", "fraction": 0.1, "habit": "rounded", "size_um": 500, "shape": {"size_spread": 0.1},
             "placement": {"wrapped": wrapped}},
            {"mineral": "biotite", "fraction": 0.15, "habit": "crystal", "size_um": 120, "inside": {"undulose_deg": 0},
             "shape": {"stretch": [1.4, 1.4, 0.4], "size_spread": 0.2}, "placement": {"alignment": 1}},
            {"mineral": "quartz", "fraction": "rest"}]})


def line_gap(a, b):
    return (np.asarray(a) - b + 90) % 180 - 90


def micas(s):
    """For each sheet of biotite: where it is, the way its pixels are drawn out, and the way of its cleavage."""
    grains, own = s.grain_map().astype(int), s.mineral_map() == s.minerals.index("biotite")
    w, x, y, z = np.moveaxis(s.quaternion_map().astype(float), -1, 0)
    c = np.stack([2 * (x * z + w * y), 2 * (y * z - w * x)])
    out = []
    for g, box in enumerate(ndimage.find_objects(np.where(own, grains, -1) + 1)):
        if box is None:
            continue
        there = (grains[box] == g) & own[box]
        if there.sum() < 40:
            continue
        i, j = np.nonzero(there)
        values, axes = np.linalg.eigh(np.cov(np.stack([j, i])))
        if values[1] < 9 * values[0]:
            continue
        cx, cy = c[0][box][there].mean(), c[1][box][there].mean()
        out.append((box[1].start + j.mean(), box[0].start + i.mean(),
                    np.degrees(np.arctan2(axes[1, 1], axes[0, 1])), np.degrees(np.arctan2(cx, -cy))))
    return np.array(out).T


def near_and_far(s):
    """Sheets beside a garnet or not, and the way of the contact that faces them."""
    hard = s.mineral_map() == s.minerals.index("garnet")
    away, (i0, j0) = ndimage.distance_transform_edt(~hard, return_indices=True)
    x, y, drawn, cleaved = micas(s)
    i, j = np.round(y).astype(int), np.round(x).astype(int)
    contact = np.degrees(np.arctan2(x - j0[i, j], -(y - i0[i, j])))
    return away[i, j] * s.pixel_um, contact, drawn, cleaved


@pytest.mark.parametrize("tilt", [0, 35])
def test_micas_bend_around_hard_grains(tilt):
    bent, straight = (mylonite(w, tilt).cut(700, 700, pixel_um=4, seed=4) for w in (True, False))
    assert not any(bent.check()[k] for k in ("holes", "overlaps", "broken_layers"))
    away, contact, drawn, cleaved = near_and_far(bent)
    _, _, before, _ = near_and_far(straight)
    # Without garnets that push, all sheets follow the foliation. With them, far sheets still do.
    assert np.median(np.abs(line_gap(before, tilt))) < 7
    assert np.median(np.abs(line_gap(drawn[away > 400], tilt))) < 8
    # Beside a garnet, they turn, and towards its contact.
    beside = away < 100
    turned = np.abs(line_gap(drawn[beside], tilt))
    assert beside.sum() > 15 and np.percentile(turned, 75) > 12
    along, lying = [], []
    for other in (near_and_far(mylonite(True, tilt).cut(700, 700, pixel_um=4, seed=k)) for k in (4, 5)):  # one rock has few
        close = other[0] < 100
        along.extend(np.abs(line_gap(other[2][close], other[1][close])))
        lying.extend(np.abs(line_gap(tilt, other[1][close])))
    assert np.median(along) < 0.75 * np.median(lying)
    # The crystal turns with its outline: its cleavage stays along the sheet.
    assert np.median(np.abs(line_gap(drawn, cleaved))) < 4
    assert np.median(np.abs(line_gap(drawn[beside], cleaved[beside]))) < 7


def test_wrapped_rocks_keep_their_shares():
    for wrapped in (True, False):
        found = [mylonite(wrapped).cut(500, 500, pixel_um=8, seed=k, supersample=1).stats()["minerals"] for k in range(4)]
        assert np.mean([f["garnet"]["share"] for f in found]) == pytest.approx(0.1, abs=0.03)
        assert np.mean([f["biotite"]["share"] for f in found]) == pytest.approx(0.15, abs=0.03)


def vein(**placement):
    return Rock.from_dict({
        "name": "t", "mosaic": {"size_um": 400},
        "phases": [{"mineral": "calcite", "fraction": 0.012, "habit": "crystal", "size_um": 9000,
                    "shape": {"stretch": [1, 0.01, 1], "roughness_um": 60}, "placement": {"vein": True, **placement}},
                   {"mineral": "quartz", "fraction": "rest"}]})


def test_branches_leave_their_vein():
    alone, more = 0, 0
    for seed in range(8):
        plain, branched = (vein(**p).cut(400, 400, pixel_um=10, seed=seed, supersample=1)
                           for p in ({}, {"branches": 5}))
        own = [s.mineral_map() == s.minerals.index("calcite") for s in (plain, branched)]
        # A sheet that lies almost flat in the slide has no branch.
        if len(np.unique(branched.grain_map()[own[1]])) < 4:
            continue
        # Two pixels closed: steps of the walls can hide a neck.
        pieces, n = ndimage.label(ndimage.binary_dilation(own[1], np.ones((3, 3)), 2), np.ones((3, 3)))
        sizes = np.bincount(pieces[own[1]])[1:]
        alone += sizes.max()
        more += sizes.sum()
    assert more > 0 and alone / more > 0.85


def test_colour_drifts_inside_a_crystal_and_nothing_else_changes():
    def cut(drift):
        # Without its cleavages, whose lines blend into shades at this scale: only the colour is wanted.
        return Rock.from_dict({"name": "t", "mosaic": {"size_um": 1500}, "minerals": {"augite": {"crystal": {"cleavages": []}}}, "phases": [
            {"mineral": "augite", "fraction": 1, "inside": {"fractures": 0, "color_drift": drift}}]}).cut(
                300, 300, pixel_um=8, seed=2, supersample=1)
    plain, drifted = cut(0), cut(1)
    grains = plain.grain_map()
    assert np.array_equal(grains, drifted.grain_map())
    assert np.array_equal(plain.birefringence_map(), drifted.birefringence_map())
    big = np.bincount(grains.ravel()).argmax()
    inside = ndimage.binary_erosion(grains == big, iterations=8)

    def spread(s):
        view = ndimage.median_filter(s.image("ppl", camera=None).astype(float), (9, 9, 1))[inside]
        return np.ptp(np.percentile(view, [5, 95], axis=0), axis=0)
    # Blue is absorbed most.
    assert (spread(drifted) > 2 * spread(plain)).all()
    assert spread(drifted)[2] > spread(drifted)[0]


def test_alteration_follows_the_cracks():
    def cut(along, share=0.25):
        return Rock.from_dict({
            "name": "t", "mosaic": {"size_um": 900},
            "damage": {"breaks": 0.3, "patches": {"size_um": 700, "share": share, "strength": 1, "along_cracks": along}},
            "phases": [{"mineral": "orthoclase", "fraction": 1, "alteration": {"clouding": 1, "sericite": 0},
                        "inside": {"fractures": 0}}]}).cut(500, 500, pixel_um=8, seed=2, supersample=1)
    # Dust that is there without any zone.
    dust = cut(0, share=0).alteration_map().astype(float)
    found = []
    for along in (0, 0.5, 1):
        s = cut(along)
        cracks = s.crack_map() > 0.1
        away = ndimage.distance_transform_edt(~cracks) * s.pixel_um
        # The zones, without their threads.
        altered = np.abs(ndimage.uniform_filter(s.alteration_map() - dust, 9))
        found.append((np.average(away, weights=altered), altered.mean()))
    distance, amount = np.array(found).T
    assert distance[0] > 1.8 * distance[1] and distance[1] > 1.1 * distance[2]
    assert amount == pytest.approx(amount.mean(), rel=0.35)


def crosses(third, seed=3):
    s = Rock.from_dict({
        "name": "t", "mosaic": {"size_um": 100}, "settings": {"twin": {"third_chance": third, "cross_size": [0.8, 1]}},
        "phases": [{"mineral": "staurolite", "fraction": 0.3, "habit": "crystal", "size_um": 700,
                    "twins": {"share": 1, "cross_deg": 60}, "inside": {"undulose_deg": 0}},
                   {"mineral": "quartz", "fraction": "rest"}]}).cut(250, 250, pixel_um=10, seed=seed, supersample=1)
    return s, s.grain_map(), s.twin_map(), s.mineral_map() == s.minerals.index("staurolite")


def test_three_crystals_cross_at_60_degrees():
    s, grains, twins, own = crosses(1)
    w, x, y, z = np.moveaxis(s.quaternion_map().astype(float), -1, 0)
    axes = np.stack([2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)], -1)
    assert set(np.unique(twins[own])) == {0, 1, 3}
    whole = 0
    for g in np.unique(grains[own]):
        c = [axes[(grains == g) & own & (twins == t)] for t in (0, 1, 3)]
        if all(map(len, c)):
            whole += 1
            for a, b in ((0, 1), (0, 2), (1, 2)):
                between = np.degrees(np.arccos(min(abs(c[a][0] @ c[b][0]), 1)))
                assert between == pytest.approx(60, abs=2)
    assert whole > 5


def test_a_third_crystal_moves_nothing_else():
    none, few = crosses(0), crosses(0.3)
    assert not (none[2] == 3).any()
    with_third = np.unique(few[1][few[2] == 3])
    crossed = np.unique(few[1][few[2] > 0])
    assert 0.1 < len(with_third) / len(crossed) < 0.6
    quiet = ~np.isin(few[1], with_third) & ~few[3] & ~none[3]
    assert np.array_equal(none[0].mineral_map()[quiet], few[0].mineral_map()[quiet])


@pytest.mark.parametrize(("change", "message"), [
    ({"placement": {"branches": 3}}, "only a vein has branches"),
    ({"placement": {"vein": True, "branches": 90}}, "at most 50"),
    ({"habit": "mosaic", "placement": {"wrapped": True}}, "separate grains"),
    ({"inside": {"color_drift": 2}}, "color_drift"),
])
def test_mistakes_are_told(change, message):
    rock = {"name": "t", "mosaic": {"size_um": 300}, "phases": [
        {"mineral": "augite", "fraction": 0.1, "habit": "crystal", "size_um": 300}, {"mineral": "quartz", "fraction": "rest"}]}
    bad = copy.deepcopy(rock)
    bad["phases"][0].update(change)
    if change.get("habit") == "mosaic":
        del bad["phases"][0]["size_um"]
    with pytest.raises(RaylithError, match=message):
        Rock.from_dict(bad)
    bad = {**rock, "damage": {"patches": {"size_um": 300, "share": 0.2, "strength": 1, "along_cracks": 1}}}
    with pytest.raises(RaylithError, match="no crack to follow"):
        Rock.from_dict(bad)


def test_a_cone_of_light_takes_the_bright_colours_of_calcite_away():
    # Three real marbles and limestones are grey to cream between crossed polars, where a parallel beam gives pinks and greens.
    def colour(mineral, cone, mode="xpl"):
        rock = Rock.from_dict({"version": 1, "name": "one", "settings": {"light": {"cone": cone}},
                               "mosaic": {"size_um": 400}, "phases": [{"mineral": mineral, "fraction": 1}]})
        image = rock.cut(250, 250, pixel_um=6, seed=3).image(mode).astype(float)
        return (image.max(-1) - image.min(-1)).mean()
    assert colour("calcite", 0.12) < 0.55 * colour("calcite", 0)
    # A mineral that delays the light little keeps its colours, and plain light knows nothing of the analyzer.
    assert colour("quartz", 0.12) == colour("quartz", 0)
    assert colour("olivine", 0.12) > 0.85 * colour("olivine", 0)
    assert colour("calcite", 0.12, "ppl") == colour("calcite", 0, "ppl")
