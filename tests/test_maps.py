"""The maps, checked against the images and against an independent calculation."""
import numpy as np
import pytest
import raylith

SIZE = 90


@pytest.fixture(scope="module")
def sections():
    return {
        name: raylith.Rock(name).cut(SIZE, SIZE, pixel_um=15, seed=3)
        for name in ("granite", "gabbro", "mica_schist", "marble")
    }


def matrices(euler_deg):
    a, b, c = np.moveaxis(np.radians(euler_deg.astype(float)), -1, 0)
    zero, one = np.zeros_like(a), np.ones_like(a)

    def rz(t):
        return np.array([[np.cos(t), -np.sin(t), zero], [np.sin(t), np.cos(t), zero], [zero, zero, one]])

    rx = np.array([[one, zero, zero], [zero, np.cos(b), -np.sin(b)], [zero, np.sin(b), np.cos(b)]])
    return np.einsum("ij...,jk...,kl...->...il", rz(a), rx, rz(c))


@pytest.mark.parametrize(("rock", "mineral"), [("granite", "quartz"), ("marble", "calcite")])
def test_uniaxial_crystals_follow_their_c_axis(sections, rock, mineral):
    s = sections[rock]
    here = s.mineral_map() == s.minerals.index(mineral)
    axis = matrices(s.orientation_map()[here])[:, :, 2]
    low, _, high = sorted(raylith.Catalog().indices(mineral))
    o, e = (low, high) if mineral == "quartz" else (high, low)
    cos2 = axis[:, 2] ** 2
    seen = 1 / np.sqrt(cos2 / o**2 + (1 - cos2) / e**2)
    assert np.allclose(s.birefringence_map()[here], abs(seen - o), atol=3e-5)
    # Dark when the axis lies along a polarizer.
    apart = (np.degrees(np.arctan2(axis[:, 1], axis[:, 0])) + s.extinction_map()[here]) % 90
    tilted = cos2 < 0.98
    assert np.minimum(apart, 90 - apart)[tilted].max() < 0.01


@pytest.mark.parametrize(("rock", "least"), [("granite", 8), ("gabbro", 3), ("mica_schist", 1)])
def test_grains_go_dark_at_their_extinction_angle(sections, rock, least):
    s = sections[rock]
    angles = s.extinction_map()
    # Far from contacts and bright elsewhere, so that nothing else hides the effect.
    inside = (s.distance_map() > 45) & (s.retardation_map() > 100) & np.isfinite(angles)
    # The crossed twins of microcline lie on top of each other: it never goes fully dark.
    inside &= np.array([m != "microcline" for m in s.minerals])[s.mineral_map()]
    checked = 0
    for grain in np.unique(s.grain_map()[inside]):
        here = inside & (s.grain_map() == grain)
        angle = np.median(angles[here])
        here &= abs(angles - angle) < 1
        if here.sum() < 20:
            continue
        dark, bright = (
            np.median(s.image("xpl", angle + turn, camera=None)[here].sum(1)) for turn in (0, 45)
        )
        assert dark < 0.35 * bright
        checked += 1
    assert checked >= least


def test_retardation_is_birefringence_times_thickness(sections):
    s = sections["granite"]
    quartz = s.mineral_map() == s.minerals.index("quartz")
    inside = quartz & (s.distance_map() > 60)
    whole = 1000 * s.birefringence_map() * s.thickness_map()
    assert np.median(abs(s.retardation_map() - whole)[inside]) < 1
    assert 25 < s.thickness_map().mean() < 35


def test_opaque_minerals_and_resin_have_no_measure():
    s = raylith.Rock("sand").cut(SIZE, SIZE, pixel_um=20, seed=1)
    pore = s.mineral_map() == s.minerals.index("pore")
    assert pore.any() and np.isnan(s.orientation_map()[pore]).all()
    assert (s.birefringence_map()[pore] == 0).all() and np.isnan(s.extinction_map()[pore]).all()
    s = raylith.Rock("sulfide_ore").cut(SIZE, SIZE, pixel_um=5, seed=1)
    pyrite = s.mineral_map() == s.minerals.index("pyrite")
    assert pyrite.any() and np.isnan(s.birefringence_map()[pyrite]).all()
    assert np.isfinite(s.orientation_map()[pyrite]).all()


def test_boundaries_and_distances(sections):
    s = sections["granite"]
    grains = s.grain_map()
    edge = np.zeros(grains.shape, bool)
    across, down = grains[:, 1:] != grains[:, :-1], grains[1:] != grains[:-1]
    for part, contact in ((np.s_[:, 1:], across), (np.s_[:, :-1], across), (np.s_[1:], down), (np.s_[:-1], down)):
        edge[part] |= contact
    assert (s.boundary_map() == edge).all()
    y, x = np.nonzero(edge)
    for j, i in np.random.default_rng(0).integers(0, SIZE, (200, 2)):
        nearest = np.hypot(y - j, x - i).min()
        assert s.distance_map()[j, i] == pytest.approx((nearest + 0.5) * s.pixel_um, rel=1e-5)
    alone = raylith.Rock("marble").cut(1, 1)
    assert np.isinf(alone.distance_map()).all()


def test_grain_measures(sections):
    for s in sections.values():
        table, grains, minerals = s.grains(), s.grain_map(), s.mineral_map()
        assert len({len(column) for column in table.values()}) == 1
        assert table["area_um2"].sum() == pytest.approx((SIZE * s.pixel_um) ** 2)
        assert set(table["grain"]) == set(np.unique(grains))
        names = np.array(s.minerals)[minerals]
        for k in range(0, len(table["grain"]), 7):
            here = (grains == table["grain"][k]) & (names == table["mineral"][k])
            y, x = np.nonzero(here)
            assert table["area_um2"][k] == pytest.approx(here.sum() * s.pixel_um**2)
            assert table["x_um"][k] == pytest.approx((x.mean() + 0.5) * s.pixel_um)
            assert table["y_um"][k] == pytest.approx((y.mean() + 0.5) * s.pixel_um)
            touches = min(x.min(), y.min()) == 0 or max(x.max(), y.max()) == SIZE - 1
            assert table["cut"][k] == touches
            spread = np.cov(np.array([x, y]), bias=True) + np.eye(2) / 12
            values, axes = np.linalg.eigh(spread)
            assert table["aspect"][k] == pytest.approx(np.sqrt(values[1] / values[0]))
            if table["aspect"][k] > 1.1:
                apart = (table["direction_deg"][k] - np.degrees(np.arctan2(*axes[::-1, 1]))) % 180
                assert min(apart, 180 - apart) < 1e-4


def test_stats_summarize_the_grains(sections):
    s = sections["granite"]
    table, stats = s.grains(), s.stats()
    assert sum(m["share"] for m in stats.values()) == pytest.approx(1)
    assert [m["share"] for m in stats.values()] == sorted((m["share"] for m in stats.values()), reverse=True)
    for name, m in stats.items():
        here = table["mineral"] == name
        whole = table["diameter_um"][here & ~table["cut"]]
        assert m["share"] == pytest.approx((np.array(s.minerals)[s.mineral_map()] == name).mean())
        assert (m["grains"], m["whole"]) == (here.sum(), len(whole))
        if len(whole):
            assert m["diameter_um"] == pytest.approx(np.percentile(whole, [10, 50, 90]))
        else:
            assert m["diameter_um"] is None
