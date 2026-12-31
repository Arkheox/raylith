"""Light and dark layers of a rock, coated grains, shells and their chambers."""
import numpy as np
import pytest
import raylith

BIOTITE = {"mineral": "biotite", "fraction": 0.2, "habit": "crystal", "size_um": 150}


def gneiss(tilt=0, micas=1.0, feldspar=-1.0, layers={"spacing_um": 500, "share": 0.4}):
    return raylith.Rock.from_dict({
        "name": "gneiss", "mosaic": {"size_um": 90}, "foliation": {"tilt_deg": tilt, "layers": layers},
        "phases": [{**BIOTITE, "placement": {"alignment": 0.9, "layering": micas}},
                   {"mineral": "quartz", "fraction": 0.4},
                   {"mineral": "orthoclase", "fraction": "rest", "placement": {"layering": feldspar}}]})


def calcite(size_um=700, stretch=(1, 1, 1), bow=0.0, **inside):
    """Rounded grains of calcite between small grains of quartz."""
    return raylith.Rock.from_dict({
        "name": "limestone", "mosaic": {"size_um": 60, "matrix": True}, "settings": {"shape": {"bump": 0}},
        "phases": [{"mineral": "calcite", "fraction": 0.4, "habit": "rounded", "size_um": size_um, "placement": {"loose": True},
                    "shape": {"stretch": list(stretch), "size_spread": 0, "bow": bow}, "inside": inside},
                   {"mineral": "quartz", "fraction": "rest"}]})


def across(section, name, axis):
    """Share of a mineral line by line, along an axis of the image, over 100 um."""
    share = (section.mineral_map() == section.minerals.index(name)).mean(axis)
    return np.convolve(share, np.ones(10) / 10, "valid")


def largest(section):
    """The largest grain that the edges of the image do not cut: its mask and its centre."""
    grains = section.grain_map()
    edges = {*grains[0], *grains[-1], *grains[:, 0], *grains[:, -1]}
    sizes = np.bincount(grains.ravel())
    sizes[list(edges)] = 0
    mask = grains == sizes.argmax()
    return mask, [round(float(v.mean())) for v in np.nonzero(mask)]


def test_minerals_keep_to_their_layers():
    cut = {"pixel_um": 10, "seed": 3, "supersample": 1}
    section = gneiss().cut(200, 200, **cut)
    mica, feldspar = (across(section, name, 1) for name in ("biotite", "orthoclase"))
    assert mica.min() < 0.05 and mica.max() > 0.4
    assert np.corrcoef(mica, feldspar)[0, 1] < -0.5
    # The layers follow the foliation, and the shares of the rock stay.
    turned = gneiss(tilt=90).cut(200, 200, **cut)
    assert np.std(across(turned, "biotite", 0)) > 2 * np.std(across(turned, "biotite", 1))
    shares = [(gneiss().cut(200, 200, pixel_um=10, seed=s, supersample=1).mineral_map() == 0).mean() for s in range(4)]
    assert np.mean(shares) == pytest.approx(0.2, abs=0.04)
    # Preferring the other layers swaps them; the same seed draws the same layers.
    other = across(gneiss(micas=-1, feldspar=1).cut(200, 200, **cut), "biotite", 1)
    assert np.corrcoef(mica, other)[0, 1] < -0.4


def test_an_ooid_has_a_cross_that_stays_and_keeps_its_labels():
    cut = {"pixel_um": 4, "seed": 4, "supersample": 1}
    ooids, plain = (calcite(aggregate_um=4, **inside).cut(300, 300, **cut) for inside in ({"fibres": "across"}, {}))
    # Same grains, but for a pixel or two shared equally by two of them.
    assert (ooids.grain_map() != plain.grain_map()).mean() < 1e-4 > (ooids.mineral_map() != plain.mineral_map()).mean()
    mask, (y, x) = largest(ooids)
    radius = np.sqrt(mask.sum() / np.pi)
    rows, columns = np.nonzero(mask)
    away = np.hypot(rows - y, columns - x)
    ring = (away > 0.3 * radius) & (away < 0.8 * radius)
    angles = np.degrees(np.arctan2(rows - y, columns - x))[ring] % 90

    def by_angle(section, stage):
        grey = section.image("xpl", stage, camera=None).mean(-1)[mask][ring]
        return np.array([grey[(angles // 10) == k].mean() for k in range(9)])

    assert np.isnan(ooids.orientation_map()[mask]).all()
    for stage in (0, 30):
        shades = by_angle(ooids, stage)
        assert shades.min() < 0.8 * shades.max(), stage
    # One arm along each polarizer; no cross without order.
    assert by_angle(ooids, 0).argmin() in (0, 8)
    shades = by_angle(plain, 0)
    assert shades.min() > 0.95 * shades.max()
    laid = calcite(aggregate_um=4, fibres="along").cut(300, 300, **cut)
    assert not np.array_equal(laid.image("xpl"), ooids.image("xpl"))


def test_growth_layers_cores_and_mud_are_darker():
    def grey(**inside):
        section = calcite(aggregate_um=4, **inside).cut(200, 200, pixel_um=5, seed=4, supersample=1)
        mask, _ = largest(section)
        return section.image("ppl", camera=None).mean(-1)[mask].mean()

    clear, layered, cored = grey(fibres="across"), grey(fibres="across", growth_um=25), grey(fibres="across", core=1)
    assert layered < clear and cored < clear
    walls = {"wall_um": 20, "turns": 4, "per_turn": 12}
    assert grey(chambers=walls) < grey(chambers={**walls, "cement_um": 80})
    # Thicker walls leave less room for clear crystals.
    assert grey(chambers={**walls, "wall_um": 60, "cement_um": 80}) < grey(chambers={**walls, "cement_um": 80})


def test_a_bent_shell_keeps_its_share():
    def cut(bow, seed):
        return calcite(300, (1, 0.2, 1), bow).cut(250, 250, pixel_um=8, seed=seed, supersample=1)

    assert not np.array_equal(cut(0, 2).grain_map(), cut(1, 2).grain_map())
    # The bend moves matter along the short axis: the volume stays.
    for bow in (0, 1):
        assert np.mean([(cut(bow, seed).mineral_map() == 0).mean() for seed in range(4)]) == pytest.approx(0.4, abs=0.05), bow


@pytest.mark.parametrize("direction", ["front", "side"])
def test_layers_and_shells_go_on_in_the_other_directions(direction):
    shells = calcite(400, (1, 0.4, 1), aggregate_um=8, fibres="across", chambers={"wall_um": 15, "turns": 3, "per_turn": 10})
    for rock in (gneiss(), shells):
        section = rock.cut(120, 120, pixel_um=10, seed=1, supersample=1, direction=direction)
        assert np.isfinite(section.image("xpl")).all() and len(np.unique(section.grain_map())) > 5


@pytest.mark.parametrize(("inside", "message"), [
    ({"fibres": "across"}, "needs inside.aggregate_um"),
    ({"aggregate_um": 5, "core": 0.3}, "nothing around it"),
    ({"aggregate_um": 5, "growth_um": 0}, "growth_um"),
    ({"aggregate_um": 5, "chambers": {"wall_um": 5, "per_turn": 10}}, "partitions follow a spiral"),
    ({"aggregate_um": 5, "chambers": {"wall_um": 0}}, "wall_um"),
])
def test_wrong_structures_are_refused(inside, message):
    with pytest.raises(raylith.RaylithError, match=message):
        calcite(**inside).cut(9, 9, pixel_um=9)


def test_wrong_layers_are_refused():
    with pytest.raises(raylith.RaylithError, match="add foliation.layers"):
        gneiss(layers=None).cut(9, 9, pixel_um=9)
    with pytest.raises(raylith.RaylithError, match="layers.share"):
        gneiss(layers={"spacing_um": 500, "share": 1.5}).cut(9, 9, pixel_um=9)
    crystal = {**BIOTITE, "shape": {"bow": 0.5}, "inside": {"aggregate_um": 5, "fibres": "along"}}
    with pytest.raises(raylith.RaylithError, match="is for rounded grains"):
        raylith.Rock.from_dict({"name": "a", "mosaic": {"size_um": 90}, "phases": [crystal, {"mineral": "quartz", "fraction": "rest"}]})
