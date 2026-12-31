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


@pytest.mark.parametrize(("rock", "least"), [("granite", 5), ("gabbro", 3), ("mica_schist", 3)])
def test_grains_go_dark_at_their_extinction_angle(sections, rock, least):
    # The folds bend the small grains of the schist: it takes a larger slide to find some that stayed straight.
    s = raylith.Rock(rock).cut(500, 500, pixel_um=5, seed=2) if rock == "mica_schist" else sections[rock]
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
        # Twins overlap where their slanted contact crosses the slide: stay two pixels away from the other twin.
        twin = (s.grain_map() == grain) & (abs((angles - angle + 45) % 90 - 45) > 5)
        for axis in (0, 1):
            twin = np.any([np.roll(twin, k, axis) for k in range(-2, 3)], axis=0)
        here &= ~twin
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
    # One pixel wide: each contact once.
    thin = np.zeros(grains.shape, bool)
    thin[:, :-1] |= across
    thin[:-1] |= down
    assert (s.outline_map() == thin).all()
    alone = raylith.Rock("marble").cut(1, 1)
    assert np.isinf(alone.distance_map()).all()


def test_slow_direction_lies_along_the_c_axis_of_quartz(sections):
    s = sections["granite"]
    here = s.mineral_map() == s.minerals.index("quartz")
    axis = matrices(s.orientation_map()[here])[:, :, 2]
    angles = s.slow_map()[here]
    tilted = axis[:, 2] ** 2 < 0.98
    apart = (np.degrees(np.arctan2(axis[:, 1], axis[:, 0])) - angles)[tilted] % 180
    assert np.minimum(apart, 180 - apart).max() < 0.01
    assert angles.min() >= 0 and angles.max() < 180


@pytest.fixture(scope="module")
def sandstone():
    return raylith.Rock("sandstone").cut(160, 160, pixel_um=8, seed=3)


def test_structure_tells_pores_grains_matrix_and_cracks(sandstone):
    s, structure = sandstone, sandstone.structure_map()
    names = np.array(s.minerals)[s.mineral_map()]
    assert ((structure == 0) == (names == "pore")).all()
    assert ((s.grain_map() == 0) == (names == "pore")).all()
    # The cement is the only calcite of this rock.
    solid = structure != 3
    assert ((structure == 2) == (names == "calcite"))[solid].all() and (structure == 2).any()
    # No contact inside the pore space, whatever cells it is made of.
    inside = (names[:, 1:] == "pore") & (names[:, :-1] == "pore")
    assert not s.outline_map()[:, :-1][inside & (names[:, :-1] == "pore") & _same_below(names)].any()
    stats = s.stats()
    for code, name in ((0, "pores"), (2, "matrix"), (3, "cracks")):
        assert stats[name] == pytest.approx((structure == code).mean())
    # The recipe decides what a matrix is, without changing the image.
    plain = s.rock.replace(mosaic={"matrix": False}).cut(160, 160, pixel_um=8, seed=3)
    assert not (plain.structure_map() == 2).any()
    assert (plain.image("xpl") == s.image("xpl")).all()


def _same_below(names):
    below = np.ones(names.shape, bool)
    below[:-1] = names[1:] == names[:-1]
    return below[:, :-1]


def test_cracks_follow_the_damage_of_the_rock():
    rock = raylith.Rock("marble")
    share = [
        rock.replace(damage={"cracks": c}).cut(120, 120, pixel_um=5, seed=2).stats()["cracks"]
        for c in (0, 0.5, 1)
    ]
    assert share[0] < 0.02 and share[0] < share[1] < share[2] < 0.6


def test_a_section_has_no_hole_and_no_overlap(sections, sandstone):
    for s in [*sections.values(), sandstone]:
        faults = s.check()
        assert faults["holes"] == faults["overlaps"] == faults["broken_layers"] == 0
        assert faults["single_pixel_grains"] == (s.grains()["area_px"] == 1).sum()


def test_grain_measures(sections):
    for s in sections.values():
        table, grains, minerals = s.grains(), s.grain_map(), s.mineral_map()
        assert len({len(column) for column in table.values()}) == 1
        assert table["area_px"].sum() == (grains > 0).sum()
        assert set(table["grain"]) == set(np.unique(grains)) - {0}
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


def test_shapes_of_grains(sandstone):
    s = sandstone
    table, grains, minerals = s.grains(), s.grain_map(), s.mineral_map()
    names = np.array(s.minerals)[minerals]
    for k in range(0, len(table["grain"]), 5):
        here = (grains == table["grain"][k]) & (names == table["mineral"][k])
        wide = np.pad(here, 1)
        # Crossings of the outline in 8 directions.
        turns = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)]
        out = [(wide & ~np.roll(wide, t, (0, 1))).sum() for t in turns]
        length = np.pi / 8 * s.pixel_um * (sum(out[:4]) + sum(out[4:]) / np.sqrt(2))
        assert table["perimeter_um"][k] == pytest.approx(length)
        assert table["circularity"][k] == pytest.approx(
            min(1, 4 * np.pi * table["area_um2"][k] / length**2))
        assert table["solidity"][k] == pytest.approx(here.sum() / hull_area(here))
        around = np.zeros_like(wide)
        for t in turns[:4]:
            around |= np.roll(wide, t, (0, 1))
        touched = set(np.unique(grains[(around & ~wide)[1:-1, 1:-1]])) - {0, table["grain"][k]}
        assert table["neighbors"][k] == len(touched)


def hull_area(here):
    """Andrew's monotone chain on the corners of the pixels."""
    y, x = np.nonzero(here)
    corners = sorted({(i + a, j + b) for i, j in zip(x.tolist(), y.tolist()) for a in (0, 1) for b in (0, 1)})

    def chain(points):
        kept = []
        for p in points:
            while len(kept) > 1 and (
                (kept[-1][0] - kept[-2][0]) * (p[1] - kept[-2][1])
                <= (kept[-1][1] - kept[-2][1]) * (p[0] - kept[-2][0])
            ):
                kept.pop()
            kept.append(p)
        return kept[:-1]

    ring = np.array(chain(corners) + chain(corners[::-1]))
    x, y = ring.T
    return abs(x @ np.roll(y, 1) - y @ np.roll(x, 1)) / 2


def test_stats_summarize_the_grains(sections, sandstone):
    for s in (sections["granite"], sandstone):
        table, stats = s.grains(), s.stats()
        names = np.array(s.minerals)[s.mineral_map()]
        shares = [m["share"] for m in stats["minerals"].values()]
        assert sum(shares) == pytest.approx(1) and shares == sorted(shares, reverse=True)
        assert stats["all"]["share"] + stats["pores"] == pytest.approx(1)
        for name, m in [*stats["minerals"].items(), (None, stats["all"])]:
            here = ~table["matrix"] & ((table["mineral"] == name) | (name is None))
            whole = here & ~table["cut"]
            if name:
                assert m["share"] == pytest.approx((names == name).mean())
            assert (m["grains"], m["whole"]) == (here.sum(), whole.sum())
            if not whole.any():
                assert m["diameter_um"] is None
                continue
            d, sizes = table["diameter_um"][whole], m["diameter_um"]
            assert [sizes["d10"], sizes["d50"], sizes["d90"]] == pytest.approx(np.percentile(d, [10, 50, 90]))
            assert (sizes["mean"], sizes["std"]) == pytest.approx((d.mean(), d.std()))
            assert sizes["area_d10"] <= sizes["area_d50"] <= sizes["area_d90"]
            long = whole & (table["aspect"] >= 1.2)
            if long.any():
                mean = np.exp(2j * np.radians(table["direction_deg"][long])).mean()
                assert m["fabric"]["strength"] == pytest.approx(abs(mean))
                assert m["fabric"]["grains"] == long.sum()
        whole = ~table["matrix"] & ~table["cut"]
        assert stats["neighbors"] == pytest.approx(table["neighbors"][whole].mean())


def test_contacts_add_up(sandstone):
    stats, area = sandstone.stats(), (160 * 8 / 1000) ** 2
    lengths = stats["contacts_um"]
    total = sum(v for a in lengths for b, v in lengths[a].items() if a <= b)
    assert total / 1000 / area == pytest.approx(stats["contacts_mm_per_mm2"])
    assert all(lengths[b][a] == pytest.approx(v) for a in lengths for b, v in lengths[a].items())
    assert "pore" not in lengths["pore"]


def test_fabric_finds_the_foliation_of_the_recipe():
    stats = raylith.Rock("muscovite_schist").cut(300, 300, pixel_um=6, seed=4).stats()
    fabric = stats["minerals"]["muscovite"]["fabric"]
    assert fabric["strength"] > 0.8 and abs(fabric["direction_deg"] - (180 - 76)) < 6
    stats = raylith.Rock("tholeiitic_basalt").cut(300, 300, pixel_um=6, seed=4).stats()
    assert stats["all"]["fabric"]["strength"] < 0.25


def test_layers_and_cracks_of_the_section():
    schist = raylith.Rock("muscovite_schist").cut(300, 300, pixel_um=6, seed=4).stats()
    layers = schist["minerals"]["muscovite"]["layering"]
    assert layers["anisotropy"] > 2 and abs(layers["direction_deg"] - 104) < 6
    basalt = raylith.Rock("tholeiitic_basalt").cut(300, 300, pixel_um=6, seed=4).stats()
    assert basalt["all"]["layering"]["anisotropy"] < 1.2
    # Two directions are the same in a turned rock.
    turned = raylith.Rock("muscovite_schist").replace(foliation={"tilt_deg": 0})
    layers = turned.cut(300, 300, pixel_um=6, seed=4).stats()["minerals"]["muscovite"]["layering"]
    assert min(layers["direction_deg"], 180 - layers["direction_deg"]) < 6
    dunite = raylith.Rock("dunite").cut(300, 300, pixel_um=6, seed=4)
    cracks, share = dunite.stats()["fractures"], dunite.stats()["cracks"]
    assert sum(cracks["rose"]) == pytest.approx(1) and len(cracks["rose"]) == 18
    assert cracks["length_mm_per_mm2"] * cracks["width_um"] / 1000 == pytest.approx(share)


def test_purity_is_low_on_contacts_only():
    s = raylith.Rock("granite").cut(150, 150, pixel_um=6, seed=2, supersample=4)
    purity = s.purity_map()
    assert purity.min() > 0 and purity.max() == 1
    assert (purity[s.distance_map() > 60] == 1).mean() > 0.9
    assert purity[s.boundary_map()].mean() < 0.85 < 0.95 < purity[~s.boundary_map()].mean()
    # By hand: a pixel made of 3 x 3 samples, against a section three times finer.
    options = {"pixel_um": 6, "seed": 2}
    coarse = raylith.Rock("marble").cut(60, 60, supersample=3, **options)
    fine = raylith.Rock("marble").cut(180, 180, pixel_um=2, seed=2, supersample=1)
    same = fine.grain_map() == np.kron(coarse.grain_map(), np.ones((3, 3), int))
    share = np.where(same, fine.purity_map(), 1 - fine.purity_map())
    share = share.reshape(60, 3, 60, 3).mean((1, 3))
    assert np.median(abs(share - coarse.purity_map())) < 1e-3
    assert abs(share - coarse.purity_map()).mean() < 0.03


def test_fragments_can_be_measured_whole():
    s = raylith.Rock("sand").cut(150, 150, pixel_um=20, seed=1)
    grains, particles = s.grains(), s.grains(particles=True)
    assert set(particles["grain"]) == set(np.unique(s.particle_map())) - {0}
    assert {"gabbro", "dark_lava"} & set(particles["mineral"]) and len(particles["grain"]) < len(grains["grain"])
    assert "gabbro" not in grains["mineral"]
    assert sum(m["share"] for m in s.stats(particles=True)["minerals"].values()) == pytest.approx(1)


def test_optic_axes_and_misorientations():
    s = raylith.Rock("quartzite").cut(120, 120, pixel_um=8, seed=1, supersample=1)
    quartz = s.mineral_map() == s.minerals.index("quartz")
    axis, turn = s.optic_axis_map(), np.radians(s.orientation_map())
    assert axis.shape == (120, 120, 2) and np.nanmax(axis[..., 1]) <= 90
    way, dip = np.radians(axis[..., 0]), np.radians(axis[..., 1])
    seen = np.stack([np.cos(way) * np.cos(dip), np.sin(way) * np.cos(dip), -np.sin(dip)], -1)
    c = np.stack([np.sin(turn[..., 0]) * np.sin(turn[..., 1]), -np.cos(turn[..., 0]) * np.sin(turn[..., 1]),
                  np.cos(turn[..., 1])], -1)
    assert np.abs((seen * c).sum(-1))[quartz].min() > 0.9999
    # The more the axis lies in the slide, the stronger the birefringence.
    assert np.corrcoef(s.birefringence_map()[quartz], np.cos(dip[quartz]) ** 2)[0, 1] > 0.999
    angles, edge = s.misorientation_map(), s.boundary_map()
    known = np.isfinite(angles)
    assert not known[~edge].any() and known[edge].mean() > 0.5
    assert 0 < np.nanmin(angles) and np.nanmax(angles) < 104.6  # the most that quartz allows
    marble = raylith.Rock("marble").cut(60, 60, pixel_um=8, seed=1, supersample=1)
    calcite = marble.mineral_map() == marble.minerals.index("calcite")
    dip = np.radians(marble.optic_axis_map()[calcite][:, 1])
    assert np.corrcoef(marble.birefringence_map()[calcite], np.cos(dip) ** 2)[0, 1] > 0.99


def test_blue_resin_shows_the_pores():
    rock = raylith.Rock("sandstone").replace(settings={"mount": {"absorption_per_mm": [2, 12, 60]}})
    s = rock.cut(120, 120, pixel_um=8, seed=1)
    image, pores = s.image("ppl", camera=None).astype(float), s.structure_map() == 0
    blue = image[..., 2] - image[..., 0]
    assert blue[pores].mean() > 80 and abs(blue[~pores].mean()) < 20


def test_every_map_has_colours_and_a_legend(sections):
    from raylith.simulation import MAPS

    for s in (sections["granite"], sections["marble"]):
        for name in MAPS:
            alone = raylith.color_map(s, name, legend=False)
            assert alone.shape == (SIZE, SIZE, 3) and alone.dtype == np.uint8
            whole = raylith.color_map(s, name)
            assert whole.shape[0] > SIZE and np.array_equal(whole[:SIZE, :SIZE], alone), name


def test_colours_tell_the_minerals_and_the_grains_apart(sections):
    s = sections["granite"]
    image, codes = raylith.color_map(s, "mineral", legend=False), s.mineral_map()
    for code in np.unique(codes):
        color = raylith.colors.MINERALS[s.minerals[code]]
        assert (image[codes == code] == [int(color[i : i + 2], 16) for i in (1, 3, 5)]).all()
    image, grains = raylith.color_map(s, "grain", legend=False).reshape(-1, 3), s.grain_map().ravel()
    pairs = np.unique(np.column_stack([grains, image]), axis=0)
    assert len(pairs) == len(np.unique(grains)) == len(np.unique(image, axis=0))


def test_scales_follow_the_values_and_can_be_fixed(sections):
    s = sections["granite"]
    values = s.birefringence_map()
    known = np.isfinite(values)
    first, last = [29, 17, 71], [253, 243, 192]
    image = raylith.color_map(s, "birefringence", low=0.004, high=0.006, legend=False)
    assert (image[known & (values <= 0.004)] == first).all() and (image[known & (values >= 0.006)] == last).all()
    assert (image[~known] == 235).all()
    red = image[known][:, 0][np.argsort(values[known])].astype(int)
    assert (np.diff(red) >= 0).all()  # lighter as the value grows


@pytest.mark.parametrize(("name", "options", "told"), [
    ("minral", {}, "did you mean 'mineral'"), ("mineral", {"colors": {"quarz": "#ffffff"}}, "did you mean 'quartz'"),
    ("mineral", {"colors": {"quartz": "blue"}}, "not a colour"), ("grain", {"low": 1}, "maps that measure"),
    ("purity", {"low": 1, "high": 0}, "low must be below high"),
])
def test_wrong_colours_are_told(sections, name, options, told):
    with pytest.raises(raylith.RaylithError, match=told):
        raylith.color_map(sections["marble"], name, **options)


def test_a_mineral_of_the_user_has_a_colour_of_its_own():
    from raylith.colors import paint

    image, legend = paint("mineral", np.uint8([[0, 1]]), {0: "quartz", 1: "my_mineral"})
    again, _ = paint("mineral", np.uint8([[0, 1]]), {0: "quartz", 1: "my_mineral"}, colors={"quartz": "#010203"})
    assert (image[0, 1] == again[0, 1]).all() and (again[0, 0] == [1, 2, 3]).all()
    assert [name for _, name in legend] == ["quartz", "my_mineral"]
