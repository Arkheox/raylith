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


@pytest.mark.parametrize("law", ["lognormal", "exponential"])
def test_spheres_are_found_from_their_cuts(law):
    # A plane cuts more large spheres than small ones, and seldom through the middle.
    rng = np.random.default_rng(1)
    count = 400_000
    sizes = 150 * np.exp(0.35 * rng.normal(size=count)) if law == "lognormal" else 40 + rng.exponential(70, count)
    away = rng.uniform(0, 500, count)
    seen = np.sqrt(np.maximum(sizes**2 - 4 * away**2, 0))
    # 400 mm2 of section, all spheres within 500 um of it on both sides. Whole cuts only: those at the edge are not there.
    seen = seen[(seen > 0) & (rng.random(count) < (1 - seen / 20_000) ** 2)]
    edges = [40, 63, 100, 158, 251, 398]
    asked = np.histogram(sizes, edges)[0] / 400
    raw, found = (measure.size_distribution(fake(seen), edges_um=[*edges, 630, 1000], correction=c) for c in ("none", "spheres"))
    np.testing.assert_allclose(found["per_mm3"][1:5], asked[1:], rtol=0.07)
    np.testing.assert_allclose(found["per_mm4"][1:5], asked[1:] / np.diff(edges)[1:] * 1000, rtol=0.07)
    # Cuts that miss the middle look like grains smaller than they are, unless this is undone.
    assert abs(np.array(raw["per_mm3"][1:5]) / asked[1:] - 1).max() > 0.2


def test_blocks_are_found_from_their_cuts():
    # Areas counted by points on planes that cut blocks turned at random: another way than that of the measure.
    rng = np.random.default_rng(5)
    shape = np.array([1, 3, 4.0])
    box = shape / (shape.prod() * 6 / np.pi) ** (1 / 3)
    turn = np.linalg.qr(rng.normal(size=(6000, 3, 3)))[0]
    reach = np.linalg.norm(box) / 2
    line = (np.arange(48) + 0.5) / 48 * 2 * reach - reach
    away = rng.uniform(-reach, reach, 6000)
    x, y = (v.ravel() for v in np.meshgrid(line, line))
    points = np.stack([np.broadcast_to(x, (6000, x.size)), np.broadcast_to(y, (6000, y.size)),
                       np.broadcast_to(away[:, None], (6000, x.size))], -1)
    held = (abs(points @ turn) < box / 2).all(-1).sum(1)
    cut = np.sqrt(held * (2 * reach / 48) ** 2 * 4 / np.pi)  # for a size of 1; 2 reach blocks by plane and unit of volume
    edges = np.array([40, 70, 120, 200, 340, 580])
    sizes = 150 * np.exp(0.5 * rng.normal(size=400_000))
    asked = np.histogram(sizes, edges)[0] / 400
    # 1000 blocks by mm3, 400 mm2 of section; a block is met in proportion of its size.
    met = sizes[rng.random(len(sizes)) < sizes / sizes.max()]
    number = round(1000 * 400 * 2 * reach * sizes.mean() / 1000)
    seen = rng.choice(met, number) * rng.choice(cut, number)
    seen = seen[(seen > 0) & (rng.random(len(seen)) < np.maximum(1 - seen / 20_000, 0) ** 2)]
    limits = [20, *edges, 1000]
    found = measure.size_distribution(fake(seen), edges_um=limits, correction="blocks", shape=shape)
    np.testing.assert_allclose(found["per_mm3"][1:-1], asked, rtol=0.12)
    balls = measure.size_distribution(fake(seen), edges_um=limits)
    assert abs(np.array(balls["per_mm3"][1:-1]) / asked - 1).max() > 0.3
    # All its cuts together: the mean width of a box is half the sum of its sides.
    all_cuts = measure._cuts_of_blocks(np.array([1e-4, 1, 1.0001, 5]), shape).sum(0)
    assert all_cuts[1] == pytest.approx(box.sum() / 2, rel=2e-3)


@pytest.mark.parametrize("correction", [{}, {"correction": "none"}, {"correction": "blocks", "shape": [1, 2, 3]}])
def test_errors_of_a_size_distribution_cover_what_happens(correction):
    rng = np.random.default_rng(3)
    edges = [100, 150, 220, 330, 500]
    drawn = []
    shape = correction.get("shape")
    cuts = measure._cuts_of_spheres(np.array(edges)) if shape is None else measure._cuts_of_blocks(np.array(edges), shape)
    hoped = cuts @ [6, 4, 2, 1.0]
    for _ in range(80 if shape else 150):
        numbers = rng.poisson(1200 * hoped / hoped.sum())
        sizes = np.concatenate([low * (high / low) ** rng.random(n) for low, high, n in zip(edges[:-1], edges[1:], numbers)])
        drawn.append(measure.size_distribution(fake(sizes), edges_um=edges, **correction))
    real = np.std([d["per_mm3"] for d in drawn], axis=0)
    told = np.mean([d["per_mm3_error"] for d in drawn], axis=0)
    np.testing.assert_allclose(told, real, rtol=0.35)
    lengths = np.std([1 / d["fit"]["length_mm"] for d in drawn])
    assert np.mean([d["fit"]["length_error_mm"] / d["fit"]["length_mm"] ** 2 for d in drawn]) == pytest.approx(lengths, rel=0.5)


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
    assert found["pores"] == (pores["area_px"] >= 10).sum() and 0 < found["largest"] <= 1
    # A loose sand in resin: one pore goes from side to side.
    assert found["crossing_x"] == pytest.approx(found["largest"]) and found["crossing_y"] > 0.9
    assert measure.pores(s, least_px=50)["pores"] < found["pores"]
    empty = measure.pores(raylith.Rock("marble").cut(40, 40))
    assert empty["share"] == empty["pores"] == empty["largest"] == 0 and empty["diameter_um"] is None


def test_pores_meet_out_of_the_slide():
    rock = raylith.Rock.from_dict({"name": "sieve", "mosaic": {"size_um": 100}, "phases": [
        {"mineral": "pore", "fraction": 0.22}, {"mineral": "quartz", "fraction": "rest"}]})
    s = rock.cut(150, 150, pixel_um=8, seed=1, supersample=1)
    flat = measure.pores(s)
    assert "volume" not in flat
    volume = measure.pores(s, depth_um=800, points=64)["volume"]
    assert volume["share"] == pytest.approx(0.22, abs=0.03)
    assert volume["largest"] > 2 * flat["largest"] and volume["crossing_z"] > 0.5
    assert volume["seen_joined"] > 0.5 * volume["seen"]
    with pytest.raises(RaylithError, match="points must"):
        measure.pores(s, depth_um=800, points=3)


def test_sections_of_a_coarse_rock_differ_more_than_the_count_says():
    s = raylith.Rock("granite").cut(150, 150, pixel_um=8, seed=2, supersample=1)
    counts = measure.point_count(s, 400, sections=8)["counts"]
    assert counts["quartz"]["section_error"] > 1.5 * counts["quartz"]["real_error"]
    assert measure.point_count(s, 400)["counts"]["quartz"]["section_error"] is None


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
    altered = {"name": "altered", "mosaic": {"size_um": 200}, "phases": [
        {"mineral": "biotite", "fraction": 0.1, "habit": "crystal", "size_um": 400,
         "alteration": {"replaced": {"by": "chlorite", "edge_um": 30}}},
        {"mineral": "orthoclase", "fraction": 0.5}, {"mineral": "quartz", "fraction": "rest"}]}
    granite = measure.contacts(
        raylith.Rock.from_dict(altered).cut(300, 300, pixel_um=8, seed=2), leave_out=["quartz"])
    assert granite["biotite"]["chlorite"]["ratio"] > 3 and "quartz" not in granite


def test_points_are_counted_with_their_error():
    s = raylith.Rock("granite").cut(400, 400, pixel_um=8, seed=2)
    found = measure.point_count(s, 400, pattern="random", trials=2000)
    assert found["points"] == 400 and sum(c["points"] for c in found["counts"].values()) == 400
    truth = {name: m["share"] for name, m in s.stats()["minerals"].items()}
    for name, c in found["counts"].items():
        assert c["true_share"] == pytest.approx(truth[name], abs=1e-9)
        if truth[name] < 0.001:
            continue  # met too seldom to know its error within 10 %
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
    ("size_distribution", {"correction": "blocks"}, "go together"),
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


def test_angles_of_a_triple_junction():
    y, x = np.mgrid[0:61, 0:61] - 30.0
    kinds = {"grain": np.array([1, 2, 3]), "mineral": np.array(["quartz", "quartz", "biotite"])}
    for first, second in [(120, 120), (60, 150), (90, 180)]:
        gaps = []
        for turn in range(0, 360, 24):
            angle = (np.degrees(np.arctan2(y + 0.2, x - 0.3)) - turn) % 360
            image = np.where(angle < first, 1, np.where(angle < first + second, 2, 3))
            s = SimpleNamespace(pixel_um=1.0, grain_map=lambda image=image: image, grains=lambda _: kinds)
            found = measure.junctions(s)
            assert found["found"] == found["junctions"] == 1 and sum(found["histogram"]) == 3
            assert found["angle_deg"]["mean"] == pytest.approx(120)
            biotite = next(g for g in found["by"] if g["mineral"] == "biotite")
            assert biotite["others"] == ["quartz", "quartz"]
            gaps.append(biotite["angle_deg"]["mean"] - (360 - first - second))
        assert abs(np.mean(gaps)) < 1.5 and np.std(gaps) < 5
    # Three planes at 120 degrees, cut by random slides: another way to the angles that a slide shows.
    rng = np.random.default_rng(1)
    slide = np.linalg.qr(rng.normal(size=(20000, 3, 3)))[0]
    normal, seen = slide[:, :, 2], []
    for way in np.radians([0, 120, 240]):
        along = np.stack([np.full(20000, np.cos(way)), np.full(20000, np.sin(way)),
                          -(np.cos(way) * normal[:, 0] + np.sin(way) * normal[:, 1]) / normal[:, 2]], 1)
        seen.append(np.degrees(np.arctan2(*(np.einsum("ij,ij->i", along, slide[:, :, k]) for k in (1, 0)))) % 360)
    seen = np.sort(seen, axis=0)
    seen = np.diff(seen, axis=0, append=seen[:1] + 360)
    told, weights = measure._seen_angles(120), np.abs(normal[:, 2])
    assert np.average((seen - 120) ** 2, weights=np.tile(weights, (3, 1))) ** 0.5 == pytest.approx(told["std"], abs=0.4)
    assert np.average(seen < told["d10"], weights=np.tile(weights, (3, 1))) == pytest.approx(0.1, abs=0.005)
    assert told["mean"] == pytest.approx(120, abs=0.1) and measure._seen_angles(90)["d50"] == pytest.approx(90, abs=1)
    marble = measure.junctions(raylith.Rock("marble").cut(300, 300, pixel_um=5, seed=1))
    assert 110 < marble["angle_deg"]["d50"] < 130 and marble["found"] >= marble["junctions"] > 10


def test_roundness_of_known_outlines():
    y, x = np.mgrid[0:130, 0:130] - 64.7

    def square(corner):  # half side 40
        away = np.maximum(np.abs(np.stack([x, y])) - 40 + corner, 0)
        return np.hypot(*away) <= corner

    for inside, round_, sphericity in [
        (np.hypot(x, y) <= 50, 1, 1), (square(20), 0.5, None), (square(30), 0.75, None), (square(0.01), 0.13, 0.84),
        (np.hypot(x, 2 * y) <= 60, 0.5, 0.71),
    ]:
        found = measure._rounded(inside, 0.15)
        assert measure._without_steps(found[0], found[2], 0.15) == pytest.approx(round_, abs=0.11)
        assert found[0] == pytest.approx(round_, abs=0.1)
        assert sphericity is None or found[1] == pytest.approx(sphericity, abs=0.03)


@pytest.mark.parametrize("across", [30, 40, 60, 120])
def test_roundness_does_not_depend_on_the_pixels(across):
    half = across / 2
    for corner in (0.25, 0.5, 0.75, 1):
        found = []
        for turn in np.radians([3, 20, 34, 41]):
            y, x = np.mgrid[0:2 * across, 0:2 * across] - across + 0.3
            x, y = x * np.cos(turn) + y * np.sin(turn), y * np.cos(turn) - x * np.sin(turn)
            away = np.maximum(np.abs(np.stack([x, y])) - half + corner * half, 0)
            round_, _, inner = measure._rounded(np.hypot(*away) <= corner * half, 0.15)
            found.append(measure._without_steps(round_, inner, 0.15))
        assert np.mean(found) == pytest.approx(corner, abs=0.08)


def test_worn_grains_are_rounder_than_broken_ones():
    def sand(habit):
        rock = {"name": habit, "mosaic": {"size_um": 100}, "phases": [
            {"mineral": "quartz", "fraction": 0.3, "habit": habit, "size_um": 400, "placement": {"loose": True}},
            {"mineral": "pore", "fraction": "rest", "habit": "mosaic"}]}
        return measure.roundness(raylith.Rock.from_dict(rock).cut(700, 700, pixel_um=5, seed=1, supersample=1), "quartz")
    worn, broken = sand("rounded"), sand("angular")
    assert min(worn["all"]["grains"], broken["all"]["grains"]) > 5 and set(worn["minerals"]) == {"quartz"}
    assert worn["all"]["roundness"]["mean"] > broken["all"]["roundness"]["mean"] + 0.05


def test_names_of_rocks():
    def name(rock, scheme="qapf", pixel_um=10):
        return measure.rock_name(raylith.Rock(rock).cut(250, 250, pixel_um=pixel_um, seed=1, supersample=1), scheme=scheme)

    assert name("dunite")["name"] == "dunite"
    gabbro = name("gabbro")
    assert gabbro["name"] in ("gabbro", "gabbronorite")  # as this small piece holds enough orthopyroxene or not
    granite = name("granite")
    assert granite["name"].endswith("granite")
    assert sum(granite["shares"][k] for k in ("quartz", "alkali_feldspar", "plagioclase")) == pytest.approx(1)
    assert name("basalt", "volcanic")["name"] == "basalt or andesite"
    assert name("lithic_sandstone", "folk")["name"] == "feldspathic litharenite"  # 24 % of quartz, 15 of feldspars, 22 of fragments
    assert name("marble", "folk")["name"] is None and name("marble")["name"] is None
    # Corners of the diagrams.
    for q, p, dark, an, volcanic, told in [
        (0.3, 0.05, 0.05, 0.1, False, "alkali feldspar granite"), (0.3, 0.8, 0.1, 0.3, False, "granodiorite"),
        (0.3, 0.95, 0.1, 0.3, False, "tonalite"), (0.1, 0.5, 0.1, 0.3, False, "quartz monzonite"),
        (0.0, 0.8, 0.4, 0.6, False, "monzogabbro"), (0.0, 1.0, 0.4, 0.3, False, "diorite"),
        (0.0, 1.0, 0.05, 0.6, False, "anorthosite"), (0.3, 0.7, 0.1, 0.3, True, "dacite"),
        (0.1, 0.2, 0.1, 0.1, True, "quartz trachyte"), (0.95, 0, 0, 0, False, "quartzolite"),
    ]:
        assert measure._granitic(q, p, dark, an, volcanic) == told
    for shares, told in [((0.7, 0.3, 0), "harzburgite"), ((0.7, 0, 0.3), "wehrlite"), ((0.6, 0.2, 0.2), "lherzolite"),
                         ((0, 0.5, 0.5), "websterite"), ((0.2, 0, 0.8), "olivine clinopyroxenite")]:
        assert measure._ultramafic(*shares) == told
    # Plagioclase, orthopyroxene, clinopyroxene, olivine, hornblende.
    for parts, told in [((60, 0, 40, 0, 0), "gabbro"), ((60, 38, 2, 0, 0), "norite"), ((60, 0, 1, 39, 0), "troctolite"),
                        ((60, 20, 20, 0, 0), "gabbronorite"), ((60, 0, 25, 15, 0), "olivine gabbro"),
                        ((60, 0, 10, 0, 30), "hornblende gabbro")]:
        assert measure._gabbroic(*parts) == told
    dark = {"version": 1, "name": "x", "mosaic": {"size_um": 60}, "phases": [
        {"mineral": "augite", "fraction": 0.2}, {"mineral": "hornblende", "fraction": "rest"}]}
    assert measure.rock_name(raylith.Rock.from_dict(dark).cut(100, 100, pixel_um=10))["name"] == "pyroxene hornblendite"


def test_misorientations_agree_everywhere():
    s = raylith.Rock("quartz_mylonite").cut(200, 200, pixel_um=5, seed=2, supersample=1)
    found = measure.misorientation(s)["quartz"]
    lattice = measure.lattice(s, "quartz")["quartz"]
    assert found["neighbors"]["mean"] == pytest.approx(lattice["misorientation"]["neighbors_deg"], rel=1e-6)
    assert found["pairs"]["mean"] == pytest.approx(lattice["misorientation"]["pairs_deg"], rel=0.01)
    assert sum(found["neighbors_share"]) == pytest.approx(1) and sum(found["pairs_share"]) == pytest.approx(1)
    few = measure.misorientation(s, "quartz", most_pairs=2000)["quartz"]
    assert few["pairs"]["mean"] == pytest.approx(found["pairs"]["mean"], rel=0.05)
    with pytest.raises(raylith.RaylithError, match="gold"):
        measure.misorientation(s, "gold")


def test_cracks_one_by_one():
    s = raylith.Rock("dunite").cut(200, 200, pixel_um=8, seed=1, supersample=1)
    found = measure.cracks(s)
    whole = s.stats()["fractures"]["length_mm_per_mm2"] * 1.6**2
    assert found["all"]["length_mm"] == pytest.approx(whole, rel=0.1)
    kinds = [found[k] for k in ("inside", "through", "along")]
    assert sum(k["cracks"] for k in kinds) == found["all"]["cracks"] == s.fracture_map().max()
    assert sum(k["share"] for k in kinds) == pytest.approx(1)
    assert 0.5 < found["broken"]["olivine"]["share"] <= 1
    assert measure.cracks(s, least_um=100)["all"]["cracks"] < found["all"]["cracks"]
    assert 0 < found["networks"] < found["all"]["cracks"] and found["crushed"]["share"] == 0
    assert s.fracture_map(networks=True).max() == found["networks"]
    none = measure.cracks(raylith.Rock("quartzite").replace(settings={"measure": {"crack_level": 100}})
                          .cut(50, 50, pixel_um=8))
    crushed = [raylith.Rock("granite").replace(damage={"cracks": 0, "crushed_contacts": v}).cut(
        200, 200, pixel_um=8, seed=2, supersample=1) for v in (0, 0.4, 0.8)]
    seams = [measure.cracks(s) for s in crushed]
    assert seams[0]["crushed"]["share"] == 0 < seams[1]["crushed"]["share"] < seams[2]["crushed"]["share"] < 1
    assert seams[0]["all"] == seams[2]["all"]  # seams are not cracks
    assert (crushed[2].crushed_map() <= crushed[2].crack_map() + 1e-6).all()
    assert none["all"] == {"cracks": 0, "length_mm": 0, "share": 0, "length_um": None}


def test_shares_of_what_crystals_hold():
    s = raylith.Rock("granite").cut(150, 150, pixel_um=10, seed=1, supersample=1)
    found, kinds = measure.inside(s), s.mineral_map()
    twinned = (s.twin_map() > 0)[kinds == s.minerals.index("plagioclase")].mean()
    assert found["plagioclase"]["twinned"] == pytest.approx(twinned) and found["quartz"]["twinned"] == 0
    assert found["chlorite"]["replaced"] == 1


def test_the_error_of_a_contact_covers_what_happens():
    for rock, pair in (("granite", ("quartz", "plagioclase")), ("sandstone", ("quartz", "calcite"))):
        found = [measure.contacts(raylith.Rock(rock).cut(200, 200, pixel_um=15, seed=seed, supersample=1))[pair[0]][pair[1]]
                 for seed in range(16)]
        ratios, errors = [f["ratio"] for f in found], [f["error"] for f in found]
        assert 0.6 < np.mean(errors) / np.std(ratios, ddof=1) < 1.6


def test_quartz_that_cements_is_not_sand():
    rock = {"name": "cemented", "mosaic": {"size_um": 80}, "phases": [
        {"mineral": "quartz", "fraction": 0.3, "habit": "rounded", "size_um": 250},
        {"mineral": "orthoclase", "fraction": 0.3, "habit": "rounded", "size_um": 250},
        {"mineral": "quartz", "fraction": "rest"}]}
    s = raylith.Rock.from_dict(rock).cut(250, 250, pixel_um=10, seed=1, supersample=1)
    found = measure.rock_name(s, scheme="folk")
    assert found["shares"]["quartz"] == pytest.approx(0.5, abs=0.08) and found["name"] == "arkose"
    assert measure.rock_name(s)["shares"]["quartz"] > 0.6  # all of it, as the other diagrams want


def test_shares_asked_hold_what_the_fragments_bring():
    rock = raylith.Rock("lithic_sandstone")
    section = rock.cut(60, 60, pixel_um=25, supersample=1)
    asked, whole = ({name: m["share"]["recipe"] for name, m in section.true_stats(particles)["minerals"].items()}
                    for particles in (False, True))
    assert sum(asked.values()) == pytest.approx(1) == sum(whole.values())
    # Quartz of its own, then that of the lava and of the schist: 28 % and 47 % of them.
    assert whole["quartz"] == pytest.approx(0.24) and "fine_lava" in whole and "fine_lava" not in asked
    assert asked["quartz"] == pytest.approx(0.24 + 0.28 * whole["fine_lava"] + 0.47 * whole["fine_schist"])


def test_pores_agree_with_scipy():
    ndimage = pytest.importorskip("scipy.ndimage")
    section = raylith.Rock("sandstone").cut(200, 160, pixel_um=10, seed=2, supersample=1)
    pore = section.mineral_map() == section.minerals.index("pore")
    labels, count = ndimage.label(pore)
    area = np.bincount(labels.ravel())[1:]
    across = np.setdiff1d(np.intersect1d(labels[:, 0], labels[:, -1]), 0)
    found = measure.pores(section, least_px=1)
    assert found["pores"] == count and found["share"] == pytest.approx(pore.mean())
    assert found["largest"] == pytest.approx(area.max() / area.sum())
    assert found["crossing_x"] == pytest.approx(area[across - 1].sum() / area.sum())
