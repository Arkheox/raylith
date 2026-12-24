"""Interference figures, checked against the geometry of the optic axes."""
import numpy as np
import pytest
import raylith

CATALOG = raylith.Catalog()
SIZE, APERTURE = 201, 0.85


def light(mineral, euler_deg, stage_deg=0.0, **more):
    image = CATALOG.interference_figure(mineral, euler_deg, stage_deg, size_px=SIZE, bits=16, **more)
    return image.astype(float).sum(2)


def test_quartz_along_its_axis_shows_a_cross_that_does_not_turn():
    figure = light("quartz", (0, 0, 0))
    middle = SIZE // 2
    assert figure[middle].max() == figure[:, middle].max() == 0
    assert figure[middle - 60, middle + 60] > 5000
    assert np.allclose(figure, light("quartz", (0, 0, 0), 30), atol=6)


def test_isochromes_of_calcite_are_where_the_path_difference_says():
    # Along a diagonal, dark in red where the difference is a whole number of waves: check the count.
    figure = CATALOG.interference_figure("calcite", (0, 0, 0), size_px=801, bits=16)[..., 0].astype(float)
    radius = np.arange(1, 280)
    seen = figure[400 + radius, 400 + radius] / 65535
    o, _, e = CATALOG.indices("calcite")
    sine = radius * np.sqrt(2) * 2 / 801 * APERTURE / o
    across = 1 / np.sqrt((1 - sine**2) / o**2 + sine**2 / e**2)
    path_nm = 30_000 * (o - across) / np.sqrt(1 - sine**2)
    dark = [r for r in range(1, len(seen) - 1) if seen[r] < seen[r - 1] and seen[r] <= seen[r + 1]]
    waves = path_nm[dark] / 610
    assert len(waves) >= 2 and np.allclose(waves, np.round(waves), atol=0.12)


@pytest.mark.parametrize("stage_deg", [0, 20, 45])
def test_melatopes_of_muscovite_lie_at_its_optic_axes(stage_deg):
    # X, the acute bisectrix, along the light; Z ends up along y.
    a, b, c = CATALOG.indices("muscovite")
    sine = np.sqrt((b**-2 - c**-2) / (a**-2 - c**-2))  # of the angle between an optic axis and X
    figure = light("muscovite", (0, 90, 90), stage_deg)
    out = b * sine / APERTURE  # seen in air
    assert 0.2 < out < 1
    j, i = np.mgrid[:SIZE, :SIZE]
    x, y = (2 * i + 1) / SIZE - 1, (2 * j + 1) / SIZE - 1

    def darkest(angle_deg):
        t = np.radians(angle_deg)
        return max(figure[np.hypot(x - s * out * np.cos(t), y - s * out * np.sin(t)) < 0.02].min()
                   for s in (-1, 1))

    assert darkest(90 + stage_deg) < 900
    if stage_deg == 45:  # nothing special on the other line
        assert darkest(stage_deg) > 5000


def test_figures_of_a_section_agree_with_its_maps():
    s = raylith.Rock("granite").cut(80, 80, pixel_um=15, seed=3)
    names = np.array(s.minerals)[s.mineral_map()]
    good = (names == "quartz") & (s.distance_map() > 45) & np.isfinite(s.extinction_map())
    good &= s.birefringence_map() > 0.004
    rows, columns = np.nonzero(good)
    assert len(rows)
    for k in range(0, len(rows), max(1, len(rows) // 6)):
        j, i = int(rows[k]), int(columns[k])
        angle = float(s.extinction_map()[j, i])
        # Nearly parallel light: the grain goes dark at its extinction angle, bright 45 degrees away.
        dark, bright = (s.interference_figure(i, j, angle + turn, aperture=0.01, size_px=21)[10, 10].sum()
                        for turn in (0, 45))
        assert dark <= 6 < 60 < bright


def test_mistakes_are_told():
    with pytest.raises(raylith.RaylithError, match="aperture"):
        CATALOG.interference_figure("quartz", (0, 0, 0), aperture=1.5)
    with pytest.raises(raylith.RaylithError, match="bits"):
        CATALOG.interference_figure("quartz", (0, 0, 0), bits=12)
    s = raylith.Rock("sulfide_ore").cut(30, 30, pixel_um=5, seed=1)
    pyrite = np.argwhere(s.mineral_map() == s.minerals.index("pyrite"))
    with pytest.raises(raylith.RaylithError, match="no transparent crystal"):
        s.interference_figure(int(pyrite[0][1]), int(pyrite[0][0]))
    with pytest.raises(raylith.RaylithError, match="outside"):
        s.interference_figure(30, 0)
