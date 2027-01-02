"""Each mineral against published values: where its colours, faces and cleavages lie. Sources in `docs/registre-mineraux.md`."""
from math import cos, radians, sin, sqrt

import numpy as np
import pytest
import raylith

CATALOG = raylith.Catalog()
SHEETS = ["chlorite", "penninite", "lizardite", "iddingsite", "biotite"]


def slide(name, axis, along, second, then, size=140, pixel_um=12):
    """Loose crystals in resin, `axis` and `second` turned as asked: the slide and where the mineral is, its cut edges left out."""
    lattice = [{"axis": axis, "along": along, "then": {"axis": second, "along": then}, "spread_deg": 0}]
    phase = {"mineral": name, "fraction": 0.2, "habit": "crystal", "size_um": 460, "lattice": lattice, "shape": {"size_spread": 0},
             "placement": {"loose": True}}
    rock = raylith.Rock.from_dict({"name": name, "mosaic": {"size_um": 300}, "phases": [phase, {"mineral": "pore", "fraction": "rest"}]})
    s = rock.cut(size, size, pixel_um=pixel_um, seed=2)
    return s, s.mineral_map() == s.minerals.index(name)


def whole(s, own):
    """Heights, widths and share of their frame filled, for the crystals that the edge does not cut and that show in full."""
    grains, found = s.grain_map(), []
    for g in np.unique(grains[own]):
        i, j = np.nonzero((grains == g) & own)
        if min(i.min(), j.min()) > 0 and max(i.max(), j.max()) < own.shape[0] - 1:
            height, width = int(np.ptp(i)) + 1, int(np.ptp(j)) + 1
            found.append((height, width, len(i) / (height * width)))
    area = max(h * w for h, w, _ in found)
    return np.array([f for f in found if f[0] * f[1] > 0.8 * area])


@pytest.mark.parametrize("name", SHEETS)
def test_sheets_absorb_along_their_plane(name):
    s, own = slide(name, "c*", "pole", "b", "side")             # on edge, the cleavage along the polarizer, then across
    along, across = (s.image("ppl", stage, camera=None)[own].mean() for stage in (0, 90))
    assert along < across - 2
    if name == "biotite":                                       # its two colours in the sheets are published as close, not equal
        return
    s, own = slide(name, "c*", "side", "b", "lineation")        # flat: the colour does not turn with the stage
    along, across = (s.image("ppl", stage, camera=None)[own].mean(0) for stage in (0, 90))
    assert np.abs(along - across).max() < 1.5


@pytest.mark.parametrize("name", ["lizardite", "iddingsite"])
def test_one_optic_axis_gives_one_colour_across_it(name):
    colour = CATALOG.entry(name)["thin_section_color"]
    assert colour["X"] == colour["Y"] != colour["Z"]


def test_blue_chlorite_is_negative_and_slow_along_its_sheets():
    low, mid, high = CATALOG.indices("penninite")
    assert high - mid < mid - low and CATALOG.entry("penninite")["crystal"]["optics"]["X"] == "c*"
    low, mid, high = CATALOG.indices("chlorite")
    assert high - mid > mid - low and CATALOG.entry("chlorite")["crystal"]["optics"]["Z"] == "c*"


@pytest.mark.parametrize("name", ["andalusite", "sillimanite"])
def test_prisms_seen_from_their_end_are_diamonds(name):
    s, own = slide(name, "c", "side", "b", "lineation")
    height, width, filled = whole(s, own).mean(0)
    assert height == pytest.approx(width, rel=0.12) and filled < 0.62           # 0.5 for a diamond, 1 for a square on its side
    dark, bright = (s.image("xpl", stage, camera=None)[own].mean() for stage in (0, 45))
    assert dark < 0.2 * bright                                                  # extinct along the diagonals


def test_epidote_is_long_along_b_with_six_sides():
    s, own = slide("epidote", "b", "lineation", "c", "side")
    height, width, _ = whole(s, own).mean(0)
    assert width > 2 * height
    assert s.image("xpl", 0, camera=None)[own].mean() < 0.2 * s.image("xpl", 45, camera=None)[own].mean()
    s, own = slide("epidote", "b", "side", "c", "lineation")
    assert 0.65 < whole(s, own)[:, 2].mean() < 0.85                             # 0.75 for a hexagon


def test_kyanite_is_a_blade_that_goes_dark_at_30_degrees():
    faces = [f["distance"] for f in CATALOG.entry("kyanite")["crystal"]["faces"]]
    assert faces[0] < 0.5 * faces[1] < 0.5 * faces[2]
    s, own = slide("kyanite", "c", "lineation", "a*", "side")                   # lying on {100}
    light = {t: s.image("xpl", t, camera=None)[own].mean() for t in range(-90, 90, 10)}
    darkest = min(light, key=light.get)
    assert min(abs(darkest) % 90, 90 - abs(darkest) % 90) == 30


def test_quartz_and_calcite_are_no_cubes():
    s, own = slide("quartz", "c", "side", "b", "lineation")
    assert 0.65 < whole(s, own)[:, 2].mean() < 0.85                             # a hexagon seen from its end
    s, own = slide("quartz", "c", "lineation", "b", "side")
    assert whole(s, own)[:, 2].mean() < 0.8                                     # its points on both sides
    s, own = slide("calcite", "c", "lineation", "b", "side")
    assert whole(s, own)[:, 2].mean() < 0.8


def poles(planes, beta):
    """The poles of an entry of `faces` or `cleavages`, x along a*, z along c."""
    if isinstance(planes, dict) and "prism_deg" in planes:
        t = radians(planes["prism_deg"])
        return [[cos(t), sin(t), 0], [cos(t), -sin(t), 0]]
    if isinstance(planes, str):
        return [{"a": [sin(beta), 0, cos(beta)], "a*": [1, 0, 0], "b": [0, 1, 0], "c": [0, 0, 1], "c*": [-cos(beta), 0, sin(beta)]}[planes]]
    return [planes] if isinstance(planes, list) else []


@pytest.mark.parametrize("name", ["epidote", "kyanite", "sillimanite", "andalusite", "chlorite", "biotite", "muscovite"])
def test_published_cleavages_are_drawn(name):
    m = CATALOG.entry(name)
    a, b, c, *angles = m["cell"]
    ca, cb, cg = (cos(radians(v)) for v in angles)
    y = sqrt(1 - ca * ca)
    ay = (cg - ca * cb) / y
    cell = np.array([[a * sqrt(1 - cb * cb - ay * ay), a * ay, a * cb], [0, b * y, b * ca], [0, 0, c]])
    drawn = [p for k in m["crystal"]["cleavages"] for p in poles(k["on"], radians(m["crystal"].get("beta_deg", 90)))]
    for published in m["cleavage"]:
        if published["quality"] == "poor":
            continue
        pole = np.linalg.solve(cell, published["plane"])
        assert max(abs(np.dot(pole, p)) / np.linalg.norm(pole) / np.linalg.norm(p) for p in drawn) > cos(radians(1)), published


def mud(mineral, size_um, supersample=1, **aggregate):
    rock = raylith.Rock.from_dict({
        "name": "mud", "mosaic": {"size_um": 60, "matrix": True}, "settings": {"aggregate": aggregate},
        "phases": [{"mineral": mineral, "fraction": 1, "inside": {"aggregate_um": size_um}}]})
    return rock.cut(120, 120, pixel_um=6, supersample=supersample, seed=3).image("xpl", camera=None).astype(float)


def test_mud_of_calcite_is_even_and_keeps_its_mean_light():
    even, dotted = mud("calcite", 2), mud("calcite", 2, mixed_nm=1e9, uneven=0)
    colour = lambda image: np.ptp(image, axis=2).mean()
    assert colour(even) < 0.35 * colour(dotted)
    assert even.std() < 0.35 * dotted.std()
    # The mean is that of countless draws, computed here by drawing them: compared in linear light.
    linear = lambda image: ((image / 255 + 0.055) / 1.055) ** 2.4
    assert linear(even).mean((0, 1)) == pytest.approx(linear(dotted).mean((0, 1)), rel=0.05)


def test_fine_crystals_of_calcite_lose_their_colours_not_their_light():
    """Crystals of 8 um end on slopes inside the slide: neighbouring rays are not delayed alike."""
    faded, full = mud("calcite", 8, mixed_nm=1e9), mud("calcite", 8, mixed_nm=1e9, uneven=0)
    assert np.ptp(faded, axis=2).mean() < 0.3 * np.ptp(full, axis=2).mean()
    linear = lambda image: ((image / 255 + 0.055) / 1.055) ** 2.4
    assert linear(faded).mean() == pytest.approx(linear(full).mean(), rel=0.05)
    # Quartz delays light too little for it to show.
    assert np.abs(mud("quartz", 8) - mud("quartz", 8, uneven=0)).mean() < 3


def test_mud_of_weak_minerals_keeps_its_dots():
    assert np.array_equal(mud("muscovite", 2), mud("muscovite", 2, mixed_nm=1e9))
    assert np.array_equal(mud("quartz", 3), mud("quartz", 3, mixed_nm=1e9))


# Largest extinction angle of the albite twins, cut across (010), against anorthite: the curve of Michel-Levy.
MICHEL_LEVY = {0: 20, 10: 12.5, 20: 1, 30: 13, 40: 21, 50: 27.5, 60: 33, 70: 39}


@pytest.mark.parametrize("anorthite, published", MICHEL_LEVY.items())
def test_plagioclase_goes_dark_where_michel_levy_says(anorthite, published):
    angles = []
    for turn in range(0, 180, 15):                              # every section across (010), its trace across the image
        t = radians(turn)
        lattice = [{"axis": "b", "along": "pole", "then": {"axis": [cos(t), 0, sin(t)], "along": "side"}, "spread_deg": 0}]
        rock = raylith.Rock.from_dict({"name": "x", "mosaic": {"size_um": 300}, "phases": [
            {"mineral": "plagioclase", "fraction": 1, "lattice": lattice, "composition": {"mean": anorthite / 100, "spread": 0}}]})
        dark = np.nanmedian(rock.cut(24, 24, pixel_um=20, seed=1).extinction_map())
        angles.append(min(dark, 90 - dark))
    assert max(angles) == pytest.approx(published, abs=4)


def alone(phase, size=300, pixel_um=3, **rock):
    return raylith.Rock.from_dict({"name": "x", "mosaic": {"size_um": 6000}, "phases": [{"fraction": 1, **phase}], **rock}).cut(
        size, size, pixel_um=pixel_um, seed=3)


def test_microcline_shows_one_set_of_twins_here_and_the_other_there():
    on_001 = [{"axis": "c*", "along": "side", "then": {"axis": "b", "along": "pole"}, "spread_deg": 0}]
    twins = alone({"mineral": "microcline", "lattice": on_001}).twin_map() > 0
    assert 0.3 < twins.mean() < 0.7
    down, across = (np.diff(twins, axis=k)[:299, :299].reshape(299, 299) for k in (0, 1))
    blocks = [(slice(i, i + 50), slice(j, j + 50)) for i in range(0, 299, 50) for j in range(0, 299, 50)]
    share = np.array([down[b].sum() / max(1, down[b].sum() + across[b].sum()) for b in blocks])
    assert 0.3 < share.mean() < 0.7 and share.max() > 0.75 and share.min() < 0.25


def test_dust_of_feldspar_leaves_clear_places():
    s = alone({"mineral": "orthoclase", "alteration": {"clouding": 1.0}}, size=400, pixel_um=4)
    light = s.image("ppl", 0, camera=None).mean(-1)
    blocks = light.reshape(20, 20, 20, 20).mean((1, 3))       # 80 um each
    assert np.percentile(blocks, 90) - np.percentile(blocks, 10) > 10


@pytest.mark.parametrize("name, angle", [("augite", 87.2), ("orthopyroxene", 88.2)])
def test_pyroxenes_have_two_thin_cleavages_near_a_right_angle(name, angle):
    crystal = CATALOG.entry(name)["crystal"]
    best = max(crystal["cleavages"], key=lambda c: c["quality"])
    assert 2 * best["on"]["prism_deg"] == pytest.approx(180 - angle, abs=4) and best.get("width_um", 0) < 2


def test_tourmaline_is_a_rounded_triangle_with_bands_of_colour():
    s, own = slide("tourmaline", "c", "side", "b", "lineation", size=400, pixel_um=4)
    grains = s.grain_map()
    ids, areas = np.unique(grains[own], return_counts=True)
    i, j = np.nonzero(grains == ids[areas.argmax()])
    around = np.arctan2(i - i.mean(), j - j.mean())
    away = np.hypot(i - i.mean(), j - j.mean())
    reach = np.array([away[np.abs(around - t) < 0.08].max() for t in np.linspace(-3, 3, 60)])
    waves = np.abs(np.fft.rfft(reach))
    assert waves[3] == waves[2:8].max()                         # three sides, not six
    colours = s.image("ppl", 0, camera=None)[own].astype(float)
    assert (colours[:, 0] - colours[:, 2]).std() > 8


def test_sphalerite_splits_along_six_planes():
    planes = {tuple(sorted(abs(v) for v in c["on"])) for c in CATALOG.entry("sphalerite")["crystal"]["cleavages"]}
    assert planes == {(0, 1, 1)} and len(CATALOG.entry("sphalerite")["crystal"]["cleavages"]) == 6


def test_melt_eats_gulfs_in_the_quartz_of_lavas():
    shares = []
    for gulfs in (0.0, 1.0):
        rock = raylith.Rock.from_dict({"name": "x", "mosaic": {"size_um": 30, "matrix": True}, "minerals": {"quartz": {"crystal": {"gulfs": gulfs}}},
            "phases": [{"mineral": "quartz", "fraction": 0.1, "habit": "crystal", "size_um": 900, "shape": {"size_spread": 0}, "placement": {"loose": True}},
                       {"mineral": "orthoclase", "fraction": "rest"}]})
        s = rock.cut(400, 400, pixel_um=10, seed=1)
        shares.append(np.mean([f[2] for f in whole(s, s.mineral_map() == s.minerals.index("quartz"))]))
    assert shares[1] < shares[0] - 0.03


def test_ooid_shows_a_dark_cross_without_coloured_dots():
    rock = raylith.Rock.from_dict({"name": "x", "mosaic": {"size_um": 300}, "phases": [
        {"mineral": "calcite", "fraction": 0.3, "habit": "rounded", "size_um": 700, "shape": {"size_spread": 0, "roughness_um": 0},
         "placement": {"loose": True}, "inside": {"aggregate_um": 4, "fibres": "across", "growth_um": 22}}, {"mineral": "pore", "fraction": "rest"}]})
    s = rock.cut(300, 300, pixel_um=8, seed=1)
    light, grains = s.image("xpl", 0, camera=None).astype(float), s.grain_map()
    own = s.mineral_map() == s.minerals.index("calcite")
    ids, areas = np.unique(grains[own], return_counts=True)
    i, j = np.nonzero(grains == ids[areas.argmax()])
    turn = np.degrees(np.arctan2(i - i.mean(), j - j.mean())) % 90
    away = np.hypot(i - i.mean(), j - j.mean())
    ring = (away > 0.5 * away.max()) & (away < 0.85 * away.max())
    values = light[i, j]
    along, between = ring & (np.minimum(turn, 90 - turn) < 8), ring & (np.abs(turn - 45) < 8)
    assert values[along].mean() < 0.45 * values[between].mean()
    assert np.ptp(values[between], axis=1).mean() < 40


# Laboratory of applied microscopy, Madrid (link in the register): samples of other places than those of the Handbook, 400 to 700 nm by 50.
@pytest.mark.parametrize("name, measured", [
    ("pyrite", [38.9, 45.4, 50.9, 53.5, 54.4, 55.1, 55.4]), ("chalcopyrite", [16.9, 30.5, 41.1, 46.3, 47.5, 47.4, 47.0]),
    ("bornite", [19.7, 18.2, 19.8, 23.2, 26.2, 29.3, 32.5]), ("galena", [50.1, 46.8, 44.4, 43.0, 42.4, 42.3, 42.1]),
    ("tennantite", [30.9, 30.8, 30.8, 31.2, 30.8, 29.6, 28.4]), ("magnetite", [21.6, 20.7, 20.4, 20.5, 20.6, 20.7, 20.3]),
    ("ilmenite", [22.2, 20.3, 19.3, 19.0, 18.9, 18.9, 18.9]), ("sphalerite", [19.5, 18.2, 17.6, 17.2, 16.8, 16.6, 16.4])])
def test_ores_reflect_what_another_laboratory_measured(name, measured):
    sheet = CATALOG.entry(name)["reflectance"]
    ours = np.mean([sheet[k] for k in ("R", "R1", "R2") if k in sheet], axis=0)
    assert np.abs(np.interp(np.arange(400, 701, 50), sheet["wavelength_nm"], ours) - measured).max() < 3.1


@pytest.mark.parametrize("name, sides", [("pyrite", 1), ("galena", 1), ("tennantite", 0.5)])
def test_ores_show_their_published_forms(name, sides):
    """Seen along c, a cube fills its frame; a tetrahedron cut anywhere but its middle fills far less."""
    s, own = slide(name, "c", "side", "b", "lineation")
    shapes = whole(s, own)[:, 2]
    assert shapes.max() > 0.95 if sides == 1 else np.median(shapes) < 0.93


def ore(name, lattice, seed=4):
    """Share of dark holes on a polished surface of a single mineral, in reflected light."""
    phase = {"mineral": name, "fraction": 1, "habit": "mosaic", **({"lattice": lattice} if lattice else {})}
    rock = raylith.Rock.from_dict({"name": name, "mosaic": {"size_um": 1500}, "phases": [phase]})
    image = rock.cut(400, 400, pixel_um=2, seed=seed).image("rl", camera=None).mean(-1)
    return float((image < 0.5 * np.median(image)).mean())


def test_galena_loses_triangles_when_it_is_cut_across_its_cleavages():
    flat = ore("galena", [{"axis": "c", "along": "side", "then": {"axis": "b", "along": "lineation"}, "spread_deg": 0}])
    assert np.mean([ore("galena", None, seed) for seed in range(1, 5)]) > 0.004 + 2 * flat


def test_cleavages_under_a_polished_surface_do_not_show():
    assert max(ore("sphalerite", None, seed) for seed in range(1, 4)) < 0.02


def test_a_mineral_can_take_another_usual_colour():
    def grains(**color):
        phases = [{"mineral": "biotite", "fraction": 1, **({"color": color} if color else {})}]
        rock = raylith.Rock.from_dict({"name": "micas", "mosaic": {"size_um": 90}, "phases": phases})
        return rock.cut(150, 150, pixel_um=4, seed=1).image("ppl", camera=None).astype(float)
    usual, red, deep = grains(), grains(variety="red"), grains(depth=2)
    assert (red[..., 0] / red[..., 1]).mean() > 1.15 * (usual[..., 0] / usual[..., 1]).mean()
    assert deep.mean() < 0.8 * usual.mean()
    assert grains(depth=0).std() < 0.4 * usual.std()
    with pytest.raises(raylith.RaylithError, match="green, red"):
        grains(variety="blue")
    with pytest.raises(raylith.RaylithError, match="only one colour"):
        raylith.Rock.from_dict({"name": "q", "mosaic": {"size_um": 90}, "phases": [{"mineral": "quartz", "fraction": 1, "color": {"variety": "red"}}]})


def test_samples_of_a_rock_differ_in_colour():
    rock = raylith.Rock("mica_schist")
    colours = [next(p for p in rock.vary(0.3, seed).to_dict()["phases"] if p["mineral"] == "biotite")["color"] for seed in range(40)]
    assert len({round(c["depth"], 6) for c in colours}) == 40
    assert {c["variety"] for c in colours} == {None, "red", "green"}
    assert rock.vary(0.0, 1).to_dict()["phases"][0]["color"] == {"variety": None, "depth": 1.0}


def test_every_variety_of_the_catalogue_can_be_drawn():
    catalog = raylith.Catalog()
    found = {(name, kind) for name in catalog.names() for kind in catalog.entry(name).get("varieties", {})}
    assert ("chlorite", "brown") in found and len(found) >= 8
    for name, kind in found:
        raylith.Rock.from_dict({"name": name, "mosaic": {"size_um": 90}, "phases": [{"mineral": name, "fraction": 1, "color": {"variety": kind}}]}).cut(20, 20, pixel_um=8)


def test_chlorite_can_be_brown_between_crossed_polars():
    def light(**color):
        phases = [{"mineral": "chlorite", "fraction": 1, "color": color}]
        rock = raylith.Rock.from_dict({"name": "chlorite", "mosaic": {"size_um": 120}, "phases": phases})
        return rock.cut(150, 150, pixel_um=5, seed=2).image("xpl", 45).astype(float).mean((0, 1))
    usual, brown = light(), light(variety="brown")
    assert brown[0] > 1.5 * brown[2] and usual[0] < 1.2 * usual[2]


def light_of(name, thickness_um, size_um=700, crystal=None):
    """Median light of a mineral without breaks, in the light of the quartz beside it."""
    bare = {"cleavages": [], "fractures": 0, **(crystal or {})}
    phases = [{"mineral": name, "fraction": 0.4, "habit": "anhedral", "size_um": size_um}, {"mineral": "quartz", "fraction": "rest"}]
    rock = raylith.Rock.from_dict({"name": name, "mosaic": {"size_um": 260}, "minerals": {name: {"crystal": bare}}, "phases": phases})
    s = rock.cut(200, 200, pixel_um=8, seed=3, thickness_um=thickness_um)
    seen = s.image("ppl") / 255.0
    light = np.where(seen <= 0.04045, seen / 12.92, ((seen + 0.055) / 1.055) ** 2.4)[..., 1]
    here = s.mineral_map()
    return np.median(light[here == s.minerals.index(name)]) / np.median(light[here == s.minerals.index("quartz")])


@pytest.mark.parametrize("name", ["augite", "hornblende"])
def test_light_lost_follows_the_thickness_not_the_size_of_the_grains(name):
    thin, usual = light_of(name, 15), light_of(name, 30)
    # one ray dims as an exponential of its path; the two rays of a crystal that absorb differently, added, a little less steeply
    assert 0.95 * thin**2 < usual < thin**1.5
    assert light_of(name, 30, size_um=1400) == pytest.approx(usual, rel=0.25)


def test_what_the_recipe_says_of_a_cleavage_wins():
    def dark(width_um):
        cleavages = [{"on": {"prism_deg": 28}, "spacing_um": 40, "quality": 0.9, "width_um": width_um}]
        phases = [{"mineral": "hornblende", "fraction": 1}]
        rock = raylith.Rock.from_dict({"name": "h", "mosaic": {"size_um": 900}, "phases": phases,
                                       "minerals": {"hornblende": {"crystal": {"cleavages": cleavages, "fractures": 0}}}})
        light = rock.cut(200, 200, pixel_um=4, seed=3).image("ppl").mean(2)
        return float((light < 0.6 * np.percentile(light, 75)).mean())

    assert dark(4.0) > 1.5 * dark(1.0)
