"""Preferred orientation of the crystals: what a recipe asks is what the section shows."""
import numpy as np
import pytest

import raylith


def quartz(lattice, **more):
    phase = {"mineral": "quartz", "fraction": 1, "lattice": lattice, "inside": {"undulose_deg": 0}}
    rock = {"name": "test", "mosaic": {"size_um": 60}, "phases": [phase], **more}
    return raylith.Rock.from_dict(rock).cut(300, 300, pixel_um=5, seed=4, supersample=1)


def measured(section):
    return section.stats()["minerals"]["quartz"]["lattice"]


def axes(section):
    """c axes from the Euler angles of the table of grains."""
    g = section.grains()
    a, b = np.radians(g["phi1_deg"]), np.radians(g["phi_deg"])
    return np.stack([np.sin(a) * np.sin(b), -np.cos(a) * np.sin(b), np.cos(b)], 1)


def test_random_without_lattice():
    found = measured(quartz([]))
    assert found["grains"] > 400
    assert found["j_index"] == pytest.approx(1, abs=0.05)
    assert found["axes"]["c"]["random"] > 0.8
    angles = found["misorientation"]
    assert angles["neighbors_deg"] == pytest.approx(angles["pairs_deg"], abs=3)


def test_the_share_and_the_scatter_are_those_asked():
    family = {"axis": "c", "along": "lineation", "spread_deg": 10}
    c = axes(quartz([family]))
    # Mean of the second degree of the Gaussian law.
    order = 1.5 * (c[:, 0] ** 2).mean() - 0.5
    assert order == pytest.approx(np.exp(-3 * np.radians(10) ** 2), abs=0.02)
    half = axes(quartz([{**family, "share": 0.5}]))
    assert 1.5 * (half[:, 0] ** 2).mean() - 0.5 == pytest.approx(order / 2, abs=0.07)


def test_directions_follow_the_foliation():
    family = [{"axis": "c", "along": "lineation", "spread_deg": 3}]
    for foliation, direction, plunge in [
        ({}, 0, 0), ({"tilt_deg": 30}, 30, 0), ({"lineation_deg": 90}, None, 90),
        ({"lineation_deg": 40}, 180, 40),
    ]:
        c = measured(quartz(family, foliation=foliation))["axes"]["c"]
        assert c["point"] > 0.95 and c["plunge_deg"] == pytest.approx(plunge, abs=1.5)
        if direction is not None:
            assert abs((c["direction_deg"] - direction + 90) % 180 - 90) < 1.5
    # Seen along the c axes, the whole section stays dark.
    lit, dark = (quartz(family, foliation={"lineation_deg": a}).image("xpl", 45, camera=None).mean()
                 for a in (0, 90))
    assert dark < 0.15 * lit


def test_folds_turn_the_crystals():
    fold = {"fold": {"wavelength_um": 1500, "amplitude_um": 200}}
    c = axes(quartz([{"axis": "c", "along": "lineation", "spread_deg": 1}], foliation=fold))
    angles = np.degrees(np.arctan2(c[:, 1] * np.sign(c[:, 0]), abs(c[:, 0])))
    assert angles.min() < -20 and angles.max() > 20


def test_measured_orientations_come_back():
    section = quartz([{"euler_deg": [[40, 60, 25], [100, 20, 0]], "spread_deg": 0}])
    g = section.grains()
    found = np.unique(np.round(np.stack([g[k] for k in ("phi1_deg", "phi_deg", "phi2_deg")], 1)) % 360, axis=0)
    assert found.tolist() == [[40, 60, 25], [100, 20, 0]]


def test_pole_figure():
    section = quartz([{"axis": "c", "along": [1, 0, 1], "spread_deg": 5}])
    figure = section.pole_figure("quartz", size_px=101)
    assert figure.shape == (101, 101) and figure.dtype == np.float32
    assert np.isnan(figure[0, 0]) and np.nanmean(figure) == pytest.approx(1, abs=0.02)
    row, column = np.unravel_index(np.nanargmax(figure), figure.shape)
    # 45 degrees from the light, on the left for the lower ends.
    assert row == pytest.approx(50, abs=2)
    assert column == pytest.approx(50 - 50.5 * np.sqrt(2) * np.sin(np.pi / 8), abs=2)
    upper = section.pole_figure("quartz", size_px=101, lower=False)
    np.testing.assert_allclose(upper, figure[::-1, ::-1], rtol=1e-3, atol=1e-3)
    assert np.nanmax(section.pole_figure("quartz", halfwidth_deg=30)) < np.nanmax(figure) / 3
    assert not np.array_equal(section.pole_figure("quartz", by="area", size_px=101), figure, equal_nan=True)
    # The three a axes lie across c.
    a = section.pole_figure("quartz", "a", size_px=101)
    assert a[row, column] < 0.1 < 1 < np.nanmax(a)
    for wrong in [("olivine",), ("quartz", "d"), ("quartz", [0, 0, 0])]:
        with pytest.raises(raylith.RaylithError):
            section.pole_figure(*wrong)


@pytest.mark.parametrize("family, message", [
    ({"axis": "c"}, r"phases\[0\].lattice\[0\] needs an axis"),
    ({"axis": "c", "along": "up"}, "lineation, pole, side"),
    ({"axis": "c", "along": "pole", "share": 0.7}, "shares add up to more than 1"),
    ({"axis": "c", "along": "pole", "spread_deg": -2}, "spread_deg must be"),
])
def test_mistakes_are_told(family, message):
    with pytest.raises(raylith.RaylithError, match=message):
        quartz([family, family])


def test_shipped_mylonite():
    section = raylith.Rock("quartz_mylonite").cut(500, 500, pixel_um=3, seed=1, supersample=1)
    c = measured(section)["axes"]["c"]
    assert c["point"] > 0.25 and c["plunge_deg"] > 65
    assert measured(section)["j_index"] > 1.5
