import json
from types import SimpleNamespace

import numpy as np
import pytest

import raylith
from raylith import RaylithError, cli, measure


def fake(sizes, *, real=False, side_px=2000, pixel_um=10.0):
    """A section that shows only what is asked, to compare a measure with an exact answer."""
    n = len(sizes)
    table = {"diameter_um": sizes, "matrix": np.zeros(n, bool), "mineral": np.full(n, "garnet")}
    wide = np.round(sizes / pixel_um).astype(int)
    seen = {**table, "cut": np.zeros(n, bool), "left_px": 0 * wide, "top_px": 0 * wide,
            "right_px": wide - 1, "bottom_px": wide - 1}
    return SimpleNamespace(pixel_um=pixel_um, minerals=["garnet"], grain_map=lambda: np.zeros((side_px, side_px)),
                           grains=lambda _: seen, true_grains=lambda _: {**table, "per_mm3": np.ones(n)})


def test_spheres_are_found_from_their_cuts():
    # A plane cuts more large spheres than small ones, and seldom through the middle.
    rng = np.random.default_rng(1)
    edges = [100, 150, 220, 330, 500]
    asked = np.array([400, 200, 100, 50])  # in each cubic millimetre
    cuts = []
    for low, high, density in zip(edges[:-1], edges[1:], asked):
        sizes = low * (high / low) ** rng.random(200_000)
        away = rng.uniform(0, 250, len(sizes))
        seen = np.sqrt(np.maximum(sizes**2 - 4 * away**2, 0))
        # 400 mm2 of section, all spheres within 250 um of it on both sides.
        cuts.append(seen[: int(density * 400 * 0.5)])
    seen = np.concatenate(cuts)
    # Whole cuts only: those at the edge are not there, in proportion of their size.
    kept = rng.random(len(seen)) < (1 - seen / 20_000) ** 2
    found = measure.size_distribution(fake(seen[(seen > 0) & kept]), edges_um=edges)
    np.testing.assert_allclose(found["per_mm3"], asked, rtol=0.06)
    np.testing.assert_allclose(found["per_mm4"], asked / np.diff(edges) * 1000, rtol=0.06)
    # Cuts that miss the middle look like grains smaller than any there is, unless this is undone.
    raw, undone = (measure.size_distribution(fake(seen[(seen > 0) & kept]), edges_um=[50, *edges], correction=c)
                   for c in ("none", "spheres"))
    assert raw["per_mm3"][0] > 100 > 3 * undone["per_mm3"][0]


def test_an_exponential_law_gives_a_straight_line():
    sizes = np.random.default_rng(2).exponential(200, 400_000)
    found = measure.size_distribution(fake(sizes), real=True, edges_um=np.arange(1, 1200, 50))
    # Marsh (1988): n = n0 exp(-L / 0.2 mm), and the number of crystals is n0 times 0.2 mm.
    assert found["fit"]["length_mm"] == pytest.approx(0.2, rel=0.02)
    assert found["fit"]["per_mm4_at_0"] == pytest.approx(400_000 / 0.2, rel=0.03)
    assert sum(found["grains"]) <= 400_000


@pytest.mark.parametrize("size", [40, 100])
def test_real_numbers_fill_the_volume(size):
    rock = raylith.Rock.from_dict({"name": "balls", "mosaic": {"size_um": 200}, "phases": [
        {"mineral": "garnet", "fraction": 0.1, "habit": "rounded", "size_um": size, "shape": {"size_spread": 0}},
        {"mineral": "quartz", "fraction": "rest"}]})
    held = asked = 0
    for seed in range(6):
        s = rock.cut(300, 300, pixel_um=size / 12, seed=seed, supersample=1)
        t = s.true_grains()
        garnet = t["mineral"] == "garnet"
        held += (t["per_mm3"] * t["volume_um3"])[garnet].sum() / 1e9
        asked += s.true_stats()["minerals"]["garnet"]["share"]["slide"]
    assert held / asked == pytest.approx(1, abs=0.1)


def test_pores_are_numbered_and_measured():
    s = raylith.Rock("sand").cut(200, 200, pixel_um=15, seed=2)
    pores, numbers = s.pores(), s.pore_map()
    assert np.array_equal(numbers > 0, s.structure_map() == 0)
    assert pores["pore"].tolist() == list(range(1, numbers.max() + 1))
    assert np.array_equal(pores["area_px"], np.bincount(numbers.ravel())[1:])
    for k in (0, len(pores["pore"]) - 1):
        rows, columns = np.nonzero(numbers == k + 1)
        assert [pores[f"{side}_px"][k] for side in ("left", "top", "right", "bottom")] == [
            columns.min(), rows.min(), columns.max(), rows.max()]
    found = measure.pores(s)
    assert found["share"] == pytest.approx(s.stats()["pores"])
    assert found["pores"] == len(pores["pore"]) and 0 < found["largest"] <= 1
    # A loose sand in resin: one pore goes from side to side.
    assert found["crossing_x"] == pytest.approx(found["largest"]) and found["crossing_y"] > 0.9
    assert measure.pores(s, least_px=50)["pores"] < found["pores"]
    empty = measure.pores(raylith.Rock("marble").cut(40, 40))
    assert empty["share"] == empty["pores"] == empty["largest"] == 0 and empty["diameter_um"] is None


def test_minerals_that_ignore_each_other_have_a_ratio_of_one():
    mixed = {"name": "mixed", "mosaic": {"size_um": 60}, "phases": [
        {"mineral": "quartz", "fraction": 0.5, "habit": "mosaic"},
        {"mineral": "orthoclase", "fraction": "rest", "habit": "mosaic"}]}
    s = raylith.Rock.from_dict(mixed).cut(500, 500, pixel_um=6, seed=1, supersample=1)
    found = measure.contacts(s)
    pairs = [(a, b) for a in found for b in found[a] if a <= b]
    assert len(pairs) == 3
    assert all(found[a][b]["ratio"] == pytest.approx(1, abs=0.1) for a, b in pairs)
    assert sum(found[a][b]["expected_um"] for a, b in pairs) == pytest.approx(
        sum(found[a][b]["length_um"] for a, b in pairs))
    assert found["quartz"]["orthoclase"] == found["orthoclase"]["quartz"]
    # Chlorite comes from biotite.
    granite = measure.contacts(raylith.Rock("granite").cut(300, 300, pixel_um=8, seed=2), leave_out=["quartz"])
    assert granite["biotite"]["chlorite"]["ratio"] > 3 and "quartz" not in granite


def test_points_are_counted_with_their_error():
    s = raylith.Rock("granite").cut(400, 400, pixel_um=8, seed=2)
    found = measure.point_count(s, 400, pattern="random", trials=2000)
    assert found["points"] == 400 and sum(c["points"] for c in found["counts"].values()) == 400
    truth = {name: m["share"] for name, m in s.stats()["minerals"].items()}
    for name, c in found["counts"].items():
        assert c["true_share"] == pytest.approx(truth[name], abs=1e-9)
        # At random, the law is binomial.
        assert c["real_error"] == pytest.approx(2 * (truth[name] * (1 - truth[name]) / 400) ** 0.5, rel=0.1)
    # A grid does better when its points are far apart.
    grid = measure.point_count(s, 400)
    assert grid["counts"]["quartz"]["real_error"] < found["counts"]["quartz"]["real_error"]
    assert grid["step_um"] == pytest.approx(160) and grid == measure.point_count(s, 400)
    assert set(measure.point_count(s, of="structure", trials=0)["counts"]) <= set(measure.STRUCTURES)


@pytest.mark.parametrize(("name", "options", "told"), [
    ("point_cont", {}, "did you mean 'point_count'"),
    ("point_count", {"point": 3}, "did you mean 'points'"),
    ("point_count", {"points": "many"}, "point_count.points must be a whole number, got 'many'"),
    ("point_count", {"points": True}, "whole number"),
    ("point_count", {"points": 10**7}, "ask for fewer"),
    ("point_count", {"of": "grain"}, "'mineral' or 'structure'"),
    ("size_distribution", {"edges_um": [1, "a"]}, "a list, each a number"),
    ("size_distribution", {"edges_um": [5, 1]}, "increasing"),
    ("size_distribution", {"mineral": "gold"}, "no grain of 'gold'"),
    ("contacts", {"leave_out": ["gold"]}, "no 'gold'"),
])
def test_wrong_options_are_told_plainly(name, options, told):
    with pytest.raises(RaylithError, match=told):
        measure.run(raylith.Rock("marble").cut(40, 40), name, options)


def test_files_and_the_command_line_give_the_same(tmp_path):
    asked = {"point_count": {"points": 50}, "pores": None, "contacts": {}, "size_distribution": {"mineral": "quartz"}}
    simulation = raylith.Simulation({
        "rocks": ["granite"], "count": 1, "vary": 0, "views": [{"mode": "ppl"}],
        "cut": {"width": 60, "height": 60, "pixel_um": 10}, "output": {"measures": asked, "maps": ["mineral", "pore"]}})
    simulation.run(tmp_path)
    entry = json.loads((tmp_path / "manifest.jsonl").read_text())
    assert entry["measures"] == simulation[0].measures and set(entry["measures"]) == set(asked)
    assert cli.main(["render", "granite", "--width", "60", "--height", "60", "--pixel-um", "10", "--mode", "ppl",
                     "--out", str(tmp_path), "--measure", "pores", "point_count={points: 50}"]) == 0
    s = raylith.Rock("granite").cut(60, 60, pixel_um=10)
    assert json.loads((tmp_path / "granite_point_count.json").read_text()) == measure.point_count(s, 50)
