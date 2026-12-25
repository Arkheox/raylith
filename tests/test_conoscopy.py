"""Interference figures, checked against the geometry of the optic axes."""
import json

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


@pytest.fixture(scope="module")
def granite():
    return raylith.Rock("granite").cut(150, 150, pixel_um=15, seed=3)


def test_the_class_the_sign_and_the_axes_of_crystals():
    # Published values: quartz and calcite are uniaxial, + and -; muscovite is biaxial negative, 2V 30 to 47.
    for mineral, kind, sign, least, most in [("quartz", "uniaxial", "positive", 0, 0), ("calcite", "uniaxial", "negative", 0, 0),
                                             ("muscovite", "biaxial", "negative", 28, 47), ("garnet", "isotropic", None, 0, 0)]:
        rock = raylith.Rock.from_dict({"name": "a", "mosaic": {"size_um": 200}, "phases": [{"mineral": mineral, "fraction": 1}]})
        section = rock.cut(20, 20, pixel_um=20, seed=1)
        axis = section.optic_axis_map()
        for j, i in [(3, 4), (15, 9), (10, 18)]:
            crystal = section.crystal(i, j)
            assert (crystal["optic_class"], crystal["optic_sign"]) == (kind, sign)
            assert crystal["indices"] == pytest.approx(CATALOG.indices(mineral, crystal["composition"]))
            lines = [np.array([np.cos(b) * np.cos(a), np.cos(b) * np.sin(a), -np.sin(b)])
                     for a, b in np.radians(crystal["optic_axes_deg"]).reshape(-1, 2)]
            assert len(lines) == {"isotropic": 0, "uniaxial": 1, "biaxial": 2}[kind]
            if lines:
                a, b = np.radians(axis[j, i])
                middle = np.array([np.cos(b) * np.cos(a), np.cos(b) * np.sin(a), -np.sin(b)])
                turn = [np.degrees(np.arccos(min(1, abs(line @ middle)))) for line in lines]
                assert turn == pytest.approx([(crystal["two_v_deg"] or 0) / 2] * len(lines), abs=0.1)
                assert least <= (crystal["two_v_deg"] or 0) <= most
                # Quartz has the slow direction along its axis when positive.
                n = sorted(crystal["indices"])
                assert (n[1] - n[0] < n[2] - n[1]) == (sign == "positive")


@pytest.mark.parametrize("pick", ["random", "largest", "optic_axis"])
def test_figures_of_chosen_grains(granite, pick):
    made = raylith.conoscopy.figures(granite, 3, pick=pick, least_um=80, least_purity=0.95, stage_deg=[0, 45], size_px=61, seed=5)
    names, grains = np.array(granite.minerals)[granite.mineral_map()], granite.grain_map()
    clear, pure = granite.distance_map(), granite.purity_map()
    assert len({f.truth["mineral"] for f in made}) >= 3 and len(made) % 2 == 0
    for f in made:
        t = f.truth
        at = t["row"], t["column"]
        assert f.image.shape == (61, 61, 3) and names[at] == t["mineral"] and grains[at] == t["grain"]
        assert clear[at] >= 40 and pure[at] >= 0.95 and t["optic_axes_deg"]
        assert (f.image == granite.interference_figure(at[1], at[0], t["stage_deg"], size_px=61)).all()
    json.dumps([f.truth for f in made], allow_nan=False)
    per = [t["mineral"] for t in (f.truth for f in made) if t["stage_deg"] == 0]
    assert max(per.count(m) for m in per) <= 3
    assert len({(f.truth["grain"], f.truth["stage_deg"]) for f in made}) == len(made)
    again = raylith.conoscopy.figures(granite, 3, pick=pick, least_um=80, least_purity=0.95, stage_deg=[0, 45], size_px=61, seed=5)
    assert [f.truth for f in made] == [f.truth for f in again]


def test_axes_come_out_where_the_truth_says(granite):
    """On an optic axis there is no path difference: dark at every angle of the stage."""
    seen = 0
    for f in raylith.conoscopy.figures(granite, 4, pick="optic_axis", stage_deg=[0, 20, 45, 70], size_px=201, bits=16):
        for place in f.truth["optic_axes_px"]:
            if place is None or np.hypot(*(np.array(place) - 100)) > 90:
                continue
            i, j = np.round(place).astype(int)
            assert f.image[j, i].max() < 0.12 * 65535, f.truth
            seen += 1
    assert seen >= 12


def test_the_best_grains_are_the_ones_picked(granite):
    def dips(pick):
        return {f.truth["mineral"]: max(dip for _, dip in f.truth["optic_axes_deg"])
                for f in raylith.conoscopy.figures(granite, pick=pick, size_px=1)}

    best, other = dips("optic_axis"), dips("random")
    assert all(best[m] >= other[m] for m in best) and best["quartz"] > 60
    rooms = [f.truth["clear_um"] for f in raylith.conoscopy.figures(granite, 5, ["quartz"], "largest", size_px=1)]
    assert rooms == sorted(rooms, reverse=True) and len(rooms) > 1


def test_isotropic_minerals_are_dark_and_only_when_named():
    rock = raylith.Rock.from_dict({"name": "a", "mosaic": {"size_um": 300}, "phases": [
        {"mineral": "garnet", "fraction": 0.5}, {"mineral": "pyrite", "fraction": 0.5}]})
    section = rock.cut(60, 60, pixel_um=15, seed=1)
    assert raylith.conoscopy.figures(section) == []
    only, = raylith.conoscopy.figures(section, minerals=["garnet", "pyrite"], size_px=21)
    assert only.image.max() <= 6 and only.truth["optic_axes_deg"] == only.truth["optic_axes_px"] == []


def test_wrong_options_are_told_together(granite):
    with pytest.raises(raylith.RaylithError) as e:
        raylith.conoscopy.figures(granite, -1, ["quarz"], "best", least_purity=2, aperture=3, stage_deg="a")
    assert {p["place"] for p in e.value.problems} == {"per_mineral", "minerals[0]", "pick", "least_purity", "aperture", "stage_deg"}


def test_a_camera_adds_its_defects_to_a_figure():
    def calcite(camera, **more):
        return raylith.Catalog().interference_figure("calcite", (0, 8, 0), size_px=201, bits=16, camera=camera, **more).astype(float)

    clean = raylith.Camera(noise=0, vignetting=0, tint=(1, 1, 1))
    ideal, taken = calcite(None), calcite(clean)
    # Without the defects of the sensor, only blur and dust are left: the figure is the same, a little softer.
    assert np.corrcoef(ideal.ravel(), taken.ravel())[0, 1] > 0.97
    assert np.abs(np.diff(taken, axis=1)).max() < 0.7 * np.abs(np.diff(ideal, axis=1)).max()
    noisy = calcite(clean.replace(noise=0.02))
    assert 0.002 < np.std((noisy - taken)[60:140, 60:140]) / 65535 < 0.05
    tinted = calcite(clean.replace(tint=(1, 0.5, 1)))
    assert tinted[..., 1].mean() < 0.85 * taken[..., 1].mean() and np.allclose(tinted[..., 0], taken[..., 0], rtol=0.2, atol=3000)
    # Dust follows the seed, and the figure can be made again.
    assert (calcite(clean) == taken).all() and (calcite(clean.replace(seed=5)) != taken).any()


def test_figures_of_a_section_can_be_photographed(granite):
    ideal, taken = (raylith.conoscopy.figures(granite, 2, size_px=61, seed=1, camera=c) for c in (False, raylith.Camera(noise=0.02)))
    assert [f.truth for f in ideal] == [f.truth for f in taken]
    assert all((a.image != b.image).any() for a, b in zip(ideal, taken))
    # Each has its own noise: outside the disc, only noise is left.
    assert (taken[0].image[:8, :8] != taken[1].image[:8, :8]).any()
    with pytest.raises(raylith.RaylithError, match="true or false"):
        raylith.Simulation.from_yaml("rocks: [granite]\nconoscopy: { camera: 3 }")
