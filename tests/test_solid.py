"""The rock around the slide, checked against geometry known by other means."""
import json
import re

import numpy as np
import pytest
import raylith


def cut(name, pixels=250, pixel_um=6, seed=2, **more):
    return raylith.Rock(name).cut(pixels, pixels, pixel_um=pixel_um, seed=seed, **more)


def balls(spread=0.0, seed=1, size=400.0):
    """Quartz balls, so few that they seldom meet, in fine calcite."""
    return raylith.Rock.from_dict({
        "version": 1,
        "name": "balls",
        "mosaic": {"size_um": 150, "matrix": True},
        "settings": {"shape": {"bump": 0.0}},
        "phases": [
            {"mineral": "quartz", "fraction": 0.04, "habit": "rounded", "size_um": size,
             "shape": {"size_spread": spread, "roughness_um": 0}},
            {"mineral": "calcite", "fraction": 0.96},
        ],
    }).cut(600, 600, pixel_um=20, seed=seed, supersample=1)


def volumes(solid):
    """Volume inside the faces of each grain, whatever their number of points."""
    points = solid["points"].astype(float) - solid["points"].mean(0)
    a, b, c, d = np.moveaxis(points[solid["quads"]], 1, 0)
    face = sum(np.einsum("ij,ij->i", a, np.cross(v, w)) / 6 for v, w in ((b, c), (c, d)))
    count = len(solid["grain"]) + 1
    behind, ahead = (np.bincount(solid["sides"][:, k], face, count) for k in (0, 1))
    return (behind - ahead)[1:]


def test_balls_have_their_true_size():
    section = balls()
    truth = section.true_grains()
    quartz = truth["mineral"] == "quartz"
    whole = quartz & ~np.isin(truth["grain"], edge_grains(section))
    assert whole.sum() > 25
    assert np.median(truth["diameter_um"][whole]) == pytest.approx(400, rel=0.01)
    for axis in ("length_um", "breadth_um", "thickness_um"):
        assert np.median(truth[axis][whole]) == pytest.approx(400, rel=0.04)
    # Cut at random, a ball shows discs of pi / 4 of its diameter on average.
    stats = section.true_stats()["minerals"]["quartz"]
    assert stats["diameter_um"]["seen"] / 400 == pytest.approx(np.pi / 4, abs=0.07)
    assert stats["diameter_um"]["rock"] == pytest.approx(400, rel=0.02)
    # The slide holds a slice: its share follows from the disc that it shows.
    slice_um3 = np.pi / 4 * truth["seen_diameter_um"] ** 2 * 30
    wide = whole & (truth["seen_diameter_um"] > 200)
    share = slice_um3[wide] / truth["volume_um3"][wide]
    assert truth["in_slide"][wide] == pytest.approx(share, rel=0.12)
    assert np.isnan(truth["diameter_um"][truth["matrix"]]).all()


def edge_grains(section):
    m = section.grain_map()
    return np.unique(np.concatenate([m[0], m[-1], m[:, 0], m[:, -1]]))


def test_a_slide_meets_large_grains_more_often():
    """The mean over the rock must be the one of the law that makes the sizes, corrected by hand."""
    met, rock = [], []
    for seed in range(4):
        found = balls(spread=0.4, seed=seed)
        d = found.true_stats()["minerals"]["quartz"]["diameter_um"]
        met.append(d["met"])
        rock.append(d["rock"])
    size = 400 * np.exp(0.4 * np.clip(np.random.default_rng(0).normal(size=200_000), -2.5, 2.5))
    # Balls meet the slide in proportion to their height plus its thickness.
    held = 1 / ((12_000 + size) ** 2 * (30 + size))
    assert np.mean(rock) == pytest.approx((size * held).sum() / held.sum(), rel=0.06)
    assert np.mean(met) > 1.1 * np.mean(rock)


@pytest.mark.parametrize("name", ["granite", "marble", "sand"])
def test_surfaces_agree_with_the_volumes(name):
    section = cut(name)
    truth = section.true_grains(True)
    order = np.argsort(np.where(np.isnan(truth["diameter_um"]), -1, truth["seen_diameter_um"]))[::-1]
    for k in order[:3]:
        solid = section.solid(int(truth["grain"][k]), points=140)
        assert solid["grain"].tolist() == [truth["grain"][k]]
        assert volumes(solid)[0] == pytest.approx(truth["volume_um3"][k], rel=0.06)


@pytest.mark.parametrize("name", ["granite", "sandstone", "foliated_gabbro", "quartz_mylonite"])
def test_the_block_surrounds_the_very_same_slide(name):
    section = cut(name, pixels=200)
    solid = section.solid(depth_um=600, points=100)
    side = 1200
    assert solid["points"].min(0) == pytest.approx([0, 0, -285])
    assert solid["points"].max(0) == pytest.approx([side, side, 315])
    # Grains fill the block without gaps: their volumes add up to its own, pores apart.
    void = section.stats()["pores"]
    assert volumes(solid).sum() / (side * side * 600) == pytest.approx(1 - void, abs=0.02 + void)
    # The large grains of the image are there; between smaller grains, others that it does not show.
    grains, counts = np.unique(section.particle_map(), return_counts=True)
    assert set(grains[(counts > 400) & (grains > 0)]) <= set(solid["grain"].tolist())
    assert name == "foliated_gabbro" or (solid["grain"] > solid["known"]).any()


def test_the_rock_around_follows_the_recipe():
    """Grown with the crowding of the slide, the block must hold the same shares."""
    shares = {}
    for seed in range(4):
        solid = cut("granite", pixels=250, pixel_um=12, seed=seed, supersample=1).solid(depth_um=3000, points=60)
        # Shares of the minerals, as in the recipe: the granite has pores between them.
        held = volumes(solid) / volumes(solid).sum() / 4
        for name in np.unique(solid["mineral"]).tolist():
            shares[name] = shares.get(name, 0) + held[solid["mineral"] == name].sum()
    recipe = {}
    for phase in raylith.Rock("granite").to_dict()["phases"]:
        recipe[phase["mineral"]] = recipe.get(phase["mineral"], 0) + phase["fraction"]
    for name in ("quartz", "plagioclase", "orthoclase"):
        assert shares[name] == pytest.approx(recipe[name], abs=0.08), name


def test_truth_and_image_tell_the_same_shares():
    section = cut("granite")
    truth, stats = section.true_stats(), section.stats()
    for name, group in truth["minerals"].items():
        assert group["share"]["seen"] == pytest.approx(stats["minerals"].get(name, {"share": 0})["share"])
    assert sum(g["share"]["slide"] for g in truth["minerals"].values()) == pytest.approx(1)


def test_page_holds_everything(tmp_path):
    section = cut("lithic_sandstone", pixels=120)
    raylith.save_solid(tmp_path / "rock.html", section, points=48, particles=True)
    number = int(np.bincount(section.particle_map().ravel())[1:].argmax()) + 1
    raylith.save_solid(tmp_path / "grain.html", section, number, points=48)
    for name, single in (("rock", False), ("grain", True)):
        page = (tmp_path / f"{name}.html").read_text(encoding="utf-8")
        assert not re.search(r"https?://", page)
        data = json.loads(re.search(r"const DATA = (.*);\n", page)[1])
        assert data["single"] is single and data["rock"] == "lithic_sandstone"
        assert number in [g[0] for g in data["grains"]]


@pytest.mark.parametrize("single", [False, True])
def test_other_software_reads_the_same_grains(tmp_path, single):
    trimesh, vtk = pytest.importorskip("trimesh"), pytest.importorskip("pyvista")
    section = cut("granite", pixels=150)
    number = int(np.bincount(section.particle_map().ravel())[1:].argmax()) + 1 if single else None
    for kind in ("glb", "vtp"):
        raylith.save_solid(tmp_path / f"rock.{kind}", section, number, points=50)
    solid = section.solid(number, points=50)
    expected = dict(zip(solid["grain"].tolist(), volumes(solid)))
    scene = trimesh.load(tmp_path / "rock.glb")
    assert len(scene.geometry) == len(expected)
    for node in scene.graph.nodes_geometry:
        _, geometry = scene.graph[node]
        mesh = scene.geometry[geometry]
        assert mesh.volume == pytest.approx(expected[int(node.split()[-1])] / 1e9, rel=1e-3, abs=1e-9)
    faces = vtk.read(tmp_path / "rock.vtp")
    assert set(faces["grain"].tolist()) == set(expected)
    assert np.ptp(faces.points, axis=0) == pytest.approx(np.ptp(solid["points"], axis=0))
    assert abs(faces.triangulate().volume) == pytest.approx(sum(expected.values()), rel=0.01)


def test_mistakes_are_told():
    section = cut("lithic_sandstone", pixels=120)
    with pytest.raises(raylith.RaylithError, match="no grain 0"):
        section.solid(0)
    with pytest.raises(raylith.RaylithError, match="points must be"):
        section.solid(points=4)
    with pytest.raises(raylith.RaylithError, match="depth_um"):
        section.solid(depth_um=-1)
    with pytest.raises(raylith.RaylithError, match="must end with"):
        raylith.save_solid("rock.obj", section)
    with pytest.raises(raylith.RaylithError, match="too many"):
        cut("basalt").solid(depth_um=100_000)


def test_colours_and_pictures_can_be_chosen(tmp_path):
    section = cut("marble", pixels=60)
    options = {"points": 20, "colors": {"calcite": "#123456"}}
    raylith.save_solid(tmp_path / "a.html", section, picture_px=30, **options)
    raylith.save_solid(tmp_path / "b.html", section, **options)
    small, large = ((tmp_path / f"{n}.html").read_text() for n in "ab")
    assert "#123456" in small and len(small) < len(large)
    for wrong in ({"colors": {"calcite": "white"}}, {"picture_px": 0}):
        with pytest.raises(raylith.RaylithError):
            raylith.save_solid(tmp_path / "a.html", section, **wrong)


def inner_grains(section):
    """Numbers and pixels of the grains inside fragments of rock."""
    numbers, counts = np.unique(section.grain_map(), return_counts=True)
    inside = ~np.isin(numbers, section.particle_map())
    order = np.argsort(-counts[inside])
    return numbers[inside][order], counts[inside][order]


def test_grains_inside_fragments_have_their_real_size():
    section = cut("lithic_sandstone", pixels=250, pixel_um=8, seed=2)
    truth, whole = section.true_grains(), section.true_grains(True)
    numbers, _ = inner_grains(section)
    row = {int(n): k for k, n in enumerate(truth["grain"])}
    sizes = truth["volume_um3"][[row[int(n)] for n in numbers]]
    assert np.isfinite(sizes).mean() > 0.95
    # The surface is found by another way: from points inside or outside of it.
    for n in numbers[:4]:
        solid = section.solid(int(n), points=140)
        assert volumes(solid)[0] == pytest.approx(truth["volume_um3"][row[int(n)]], rel=0.06)
    # A fragment is larger than each grain that it holds.
    holders = {}
    for n in numbers[:40]:
        holders[int(n)] = int(section.particle_map()[section.grain_map() == n][0])
    large = {int(n): v for n, v in zip(whole["grain"], whole["volume_um3"])}
    assert all(truth["volume_um3"][row[n]] < 1.05 * large[f] for n, f in holders.items())


def test_the_block_shows_what_fragments_hold():
    section = cut("lithic_sandstone", pixels=150, pixel_um=8, seed=2)
    whole, opened = (section.solid(depth_um=500, points=90, particles=p) for p in (True, False))
    assert len(opened["grain"]) > 1.5 * len(whole["grain"])
    assert volumes(opened).sum() == pytest.approx(volumes(whole).sum(), rel=0.02)
    # The grains of the slide keep their numbers and their minerals.
    names = dict(zip(opened["grain"].tolist(), opened["mineral"].tolist()))
    assert len(names) == len(opened["grain"])
    numbers, counts = inner_grains(section)
    seen, minerals = section.grain_map(), section.mineral_map()
    large = numbers[counts > 60]
    assert len(large) and all(names[int(n)] == section.minerals[minerals[seen == n][0]] for n in large)


def test_slides_of_one_block_follow_each_ball():
    """Areas of the cuts of a ball, slide after slide, must give its real diameter back."""
    rock = raylith.Rock.from_yaml(
        "{name: balls, mosaic: {size_um: 300}, phases: [{mineral: garnet, fraction: 0.05, habit: rounded, size_um: 600,"
        " shape: {roughness_um: 0, size_spread: 0.2}, placement: {loose: true}}, {mineral: quartz, fraction: rest}]}"
    )
    values = dict(pixel_um=10, supersample=1, seed=3)
    slides = rock.cut_series(400, 400, slides=5, gap_um=30, **values)
    assert (slides[0].grain_map() == rock.cut(400, 400, **values).grain_map()).all()
    assert (slides[0].image("xpl") == rock.cut(400, 400, **values).image("xpl")).all()
    truth = slides[0].true_grains()
    rows = slides[0].grains()
    whole = rows["grain"][(rows["mineral"] == "garnet") & ~rows["cut"].astype(bool)]
    checked = 0
    for number in whole:
        areas = np.array([(s.grain_map() == number).sum() * 100.0 for s in slides])
        if areas.min() < 200 * 100:
            continue
        # Area over pi = R^2 - (z - c)^2, 60 um from one slide to the next. Rounded grains are balls within 10 %.
        z = -60.0 * np.arange(5)
        b, c = np.polyfit(z, areas / np.pi + z**2, 1)
        real = truth["diameter_um"][truth["grain"] == number][0]
        assert 2 * np.sqrt(c + b * b / 4) == pytest.approx(real, rel=0.04)
        checked += 1
    assert checked >= 3


@pytest.mark.parametrize("name", ["granite", "sand", "lithic_sandstone", "mica_schist", "quartz_mylonite", "dunite"])
def test_every_slide_of_a_block_is_sound(name):
    slides = raylith.Rock(name).cut_series(200, 200, slides=3, gap_um=0, pixel_um=8, supersample=1, seed=2)
    names = {}
    for above, slide in zip([None, *slides], slides):
        faults = slide.check()
        assert faults["holes"] == faults["overlaps"] == faults["broken_layers"] == 0
        grains, minerals = slide.grain_map(), slide.mineral_map()
        for number in np.unique(grains)[1:]:
            name_ = slide.minerals[np.bincount(minerals[grains == number]).argmax()]
            assert names.setdefault(int(number), name_) == name_ or (grains == number).sum() < 30
        if above is not None:
            # Two slides that touch look alike; far less would agree by chance.
            assert (above.grain_map() == grains).mean() > 0.45


def test_deeper_slides_keep_the_shares_of_the_rock():
    first, last = {}, {}
    for seed in range(5):
        slides = raylith.Rock("granite").cut_series(
            200, 200, slides=3, gap_um=600, pixel_um=30, supersample=1, seed=seed
        )
        for shares, slide in ((first, slides[0]), (last, slides[-1])):
            for name, group in slide.stats()["minerals"].items():
                shares[name] = shares.get(name, 0) + group["share"] / 5
    for name in ("quartz", "plagioclase", "orthoclase"):
        assert last[name] == pytest.approx(first[name], abs=0.07), name


def test_crystals_gather_around_the_slide_too():
    """Distance to the nearest neighbour, in a slide far below the first, against crystals thrown at random."""
    def nearest(clustering):
        rock = raylith.Rock.from_yaml(
            "{name: a, mosaic: {size_um: 300}, phases: [{mineral: garnet, fraction: 0.05, habit: rounded, size_um: 150,"
            f" shape: {{roughness_um: 0}}, placement: {{clustering: {clustering}}}}}, {{mineral: quartz, fraction: rest}}]}}"
        )
        slide = rock.cut_series(300, 300, slides=2, gap_um=500, pixel_um=10, supersample=1, seed=1)[1]
        rows = slide.grains()
        x = np.stack([rows["x_um"], rows["y_um"]], 1)[rows["mineral"] == "garnet"]
        d = np.hypot(*(x[:, None] - x[None]).transpose(2, 0, 1)) + np.eye(len(x)) * 1e9
        return d.min(1).mean() * np.sqrt(len(x) / 9e6) * 2
    assert nearest(0.9) < 0.8 * nearest(0)


def test_series_refuse_what_makes_no_sense():
    rock = raylith.Rock("granite")
    for wrong in ({"slides": 0}, {"gap_um": -1}, {"gap_um": float("nan")}):
        with pytest.raises(raylith.RaylithError):
            rock.cut_series(20, 20, **wrong)
