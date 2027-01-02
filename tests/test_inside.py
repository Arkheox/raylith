"""The maps of what lies inside the grains, checked by taking each thing away from the rock."""
import numpy as np
import pytest

import raylith

IDEAL = {"camera": None, "defocus_um": 0, "bits": 16}


def green(section):
    """Light that goes through, in the green band."""
    v = section.image("ppl", **IDEAL)[..., 1] / 65535
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def without(rock, mineral=None, **crystal):
    recipe = raylith.Rock(rock).to_dict()
    if mineral:
        recipe.setdefault("minerals", {}).setdefault(mineral, {})["crystal"] = crystal
        return recipe
    recipe["damage"]["weathering"] = 0
    for phase in recipe["phases"]:
        alteration = phase.setdefault("alteration", {})
        alteration["sericite"] = alteration.get("sericite", alteration.get("clouding", 0))
        alteration["clouding"] = 0
    return recipe


@pytest.mark.parametrize(("rock", "name", "change"), [
    ("marble", "cleavage", {"mineral": "calcite", "cleavages": []}),
    ("marble", "crack", {"mineral": "calcite", "fractures": 0}),
    ("granite", "inclusion", {"mineral": "quartz", "fluid_inclusions": 0}),
    ("dunite", "inclusion", {"mineral": "olivine", "dashes": None}),
    ("granite", "alteration", {}),
])
def test_each_map_tells_how_much_darker_the_image_is(rock, name, change):
    recipes = raylith.Rock(rock).to_dict(), without(rock, **change)
    full, bare = (raylith.Rock.from_dict(r).cut(200, 200, pixel_um=2, seed=3, supersample=1) for r in recipes)
    assert np.array_equal(full.grain_map(), bare.grain_map())
    light, more = green(full), green(bare)
    # Weathering stains the contacts too, which the maps leave out: up to 65 um away in the granite.
    seen = (light > 0.02) & (full.distance_map() > 75)
    gained = getattr(full, f"{name}_map")() - getattr(bare, f"{name}_map")()
    assert gained.min() >= 0 and gained.max() > 0.1 and seen.sum() > 1000
    assert np.abs(np.log(more[seen] / light[seen]) - gained[seen]).max() < 0.01


def test_densities_are_means_over_the_pixel():
    fine = raylith.Rock("marble").cut(120, 120, pixel_um=2, seed=1, supersample=1).cleavage_map()
    coarse = raylith.Rock("marble").cut(40, 40, pixel_um=6, seed=1, supersample=3).cleavage_map()
    np.testing.assert_allclose(coarse, fine.reshape(40, 3, 40, 3).mean((1, 3)), atol=1e-5)


def test_composition_sets_the_birefringence():
    phase = {"mineral": "plagioclase", "fraction": 1, "inside": {"undulose_deg": 0},
             "composition": {"mean": 0.5, "spread": 0.1, "zoning": 0.3}}
    rock = {"name": "zoned", "mosaic": {"size_um": 300}, "phases": [phase]}
    s = raylith.Rock.from_dict(rock).cut(120, 120, pixel_um=8, seed=2, supersample=1)
    found, seen, twins = s.composition_map(), s.birefringence_map(), s.twin_map()
    assert np.isfinite(found).all() and found.min() < 0.4 and found.max() > 0.6
    # In one twin of one grain, only composition changes the crystal: one value each.
    grain = np.bincount(s.grain_map().ravel()).argmax()
    here = (s.grain_map() == grain) & (twins == 0)
    assert len(np.unique(found[here])) > 10
    for value in np.unique(found[here]):
        assert np.ptp(seen[here & (found == value)]) < 1e-6
    assert np.ptp(seen[here]) > 1e-5
    # Without zoning nor spread, the recipe gives the value everywhere.
    phase["composition"] = "An35"
    flat = raylith.Rock.from_dict(rock).cut(40, 40, pixel_um=8, seed=2)
    assert np.allclose(flat.composition_map(), 0.35)
    assert np.isnan(raylith.Rock("marble").cut(30, 30, pixel_um=8).composition_map()).all()


def test_twins_turn_the_crystal():
    s = raylith.Rock("marble").cut(200, 200, pixel_um=4, seed=3)
    twins = s.twin_map()
    assert set(np.unique(twins)) <= {0, 1, 2} and (twins == 1).any()
    calcite = s.minerals.index("calcite")
    assert (s.mineral_map()[twins > 0] == calcite).all()
    # Two orientations in a grain, and one for each twin.
    grain = np.bincount(s.grain_map()[twins == 1]).argmax()
    here = s.grain_map() == grain
    angles = s.orientation_map()
    spread = [np.ptp(np.cos(np.radians(angles[here & (twins == t)][:, 1]))) for t in (0, 1)]
    assert max(spread) < 0.01
    first, second = (np.median(angles[here & (twins == t)], axis=0) for t in (0, 1))
    assert abs(first - second).max() > 5


def test_intergrowths_are_told_apart():
    found = set()
    for name in ("charnockite", "gabbro"):
        s = raylith.Rock(name).cut(300, 300, pixel_um=4, seed=2)
        codes, minerals = s.intergrowth_map(), np.array(s.minerals)[s.mineral_map()]
        found |= set(np.unique(codes))
        assert set(minerals[codes == 2]) <= {"plagioclase"}
        assert set(minerals[codes == 4]) <= {"plagioclase", "orthoclase", "microcline"}
        replacing = {p["alteration"]["replaced"]["by"] for p in s.rock.to_dict()["phases"]
                     if p.get("alteration", {}).get("replaced")}
        assert set(minerals[codes == 3]) <= replacing
        assert np.isnan(s.composition_map()[(codes == 1) | (codes == 2)]).all()
    assert found == {0, 1, 2, 3, 4}


@pytest.mark.parametrize(("rock", "setting", "value"), [
    ("sand", "shape.size_limit", 0.5), ("sand", "shape.clearance", 1.0),
    ("lithic_sandstone", "shape.chip_corner", 3), ("charnockite", "shape.domain_bend", 1.5),
    ("dunite", "vein.jog_slant", 3.0), ("mica_schist", "fold.drift_height", 1.5),
    ("shear", "shear.ragged", 2.0), ("granite", "seam.powder", 3.0),
    ("dunite", "contact.broken", [0.0, 0.0]), ("marble", "twin.strain_place", 0.1),
    ("dunite", "flaw.dash_patch_limits", [-1.0, -0.5]), ("coarse", "cleavage.calm_limits", [0.6, 0.9]),
    ("mica_schist", "measure.edge_blur_px", 0.6),
    ("muscovite_schist", "mica.curl_limit", 0.2), ("muscovite_schist", "mica.thin_edge", 0.6),
    ("dunite", "vein.jog_place", 0.1),
    ("dunite", "replacement.crack_width", 1.5), ("dunite", "breaks.least_open", 1.5),
    ("dunite", "flaw.magnetite_core_um", 2.0), ("olivine", "flaw.dash_taper", 0.1),
    ("basalt", "flaw.break_width_range", [2.0, 2.0]), ("granite", "seam.least_knot", 1.5),
    ("dunite", "contact.grit_level", 2.0), ("sulfide_ore", "scratch.place", [0.4, 0.1]),
    ("sulfide_ore", "scratch.least_light", 0.99), ("sulfide_ore", "reflected.glow_dark_limit", 0.9),
])
def test_settings_have_an_effect(rock, setting, value):
    if rock == "shear":
        recipe = raylith.Rock("marble").replace(damage={"shear": {"spacing_um": 300, "crushing": 1}, "cracks": 0.5})
    elif rock == "olivine":
        recipe = raylith.Rock("dunite")
    elif rock == "coarse":
        recipe = raylith.Rock("gabbro")
    else:
        recipe = raylith.Rock(rock)
    group, name = setting.split(".")
    if rock == "sulfide_ore":
        before, after = (r.cut(180, 180, pixel_um=3, seed=3, supersample=1).image("rl", camera=None)
                         for r in (recipe, recipe.replace(settings={group: {name: value}})))
        assert not np.array_equal(before, after)
        return
    # Coarse rocks need a wide view, and the vein of the dunite must be in it.
    pixel_um = {"sand": 20, "dunite": 15, "coarse": 15, "lithic_sandstone": 12, "charnockite": 12}.get(rock, 5)
    before, after = (r.cut(180, 180, pixel_um=pixel_um, seed=5, supersample=1)
                     for r in (recipe, recipe.replace(settings={group: {name: value}})))
    if group == "measure":
        assert before.stats()["all"]["layering"] != after.stats()["all"]["layering"]
        assert np.array_equal(before.image("ppl"), after.image("ppl"))
    else:
        assert not np.array_equal(before.image("ppl", 0, camera=None), after.image("ppl", 0, camera=None)) \
            or not np.array_equal(before.image("xpl", 30, camera=None), after.image("xpl", 30, camera=None))


def test_what_a_mineral_does_not_say_comes_from_the_usual_one():
    # Calcite does not give the width of its fractures.
    recipe = raylith.Rock("marble").replace(minerals={"usual": {"crystal": {"fracture_width_um": 6.0}}})
    before, after = (r.cut(150, 150, pixel_um=4, seed=3).crack_map() for r in (raylith.Rock("marble"), recipe))
    assert after.sum() > 1.5 * before.sum()
    assert "usual" not in raylith.minerals()
    with pytest.raises(raylith.RaylithError, match="usual"):
        raylith.Rock("marble").replace(minerals={"usual": {"crystal": {"fracture": 1}}}).cut(10, 10)


def test_chiastolite_has_its_cross():
    def cut(cross):
        rock = raylith.Rock.from_dict({"version": 1, "name": "x", "mosaic": {"size_um": 60}, "phases": [
            {"mineral": "andalusite", "fraction": 0.3, "habit": "crystal", "size_um": 900, "inside": {"cross": cross},
             "lattice": [{"axis": "c", "along": "side", "spread_deg": 1}]}, {"mineral": "quartz", "fraction": "rest"}]})
        return rock.cut(200, 200, pixel_um=8, seed=1, supersample=1)
    plain, crossed = cut(0), cut(0.15)
    np.testing.assert_array_equal(plain.grain_map(), crossed.grain_map())
    added = crossed.inclusion_map() - plain.inclusion_map()
    inside = crossed.mineral_map() == crossed.minerals.index("andalusite")
    # Outside, only where a crystal passes under the edge of its neighbour.
    alone = ~inside & (crossed.purity_map() > 0.999)
    assert added[alone].max() < 0.05 and (added[~inside] > 0.05).mean() < 0.03
    assert 0.1 < (added[inside] > 0.05).mean() < 0.5
    # On the crystals, seen along c, the dust lies towards the corners: the middle of each side stays clear.
    grains = crossed.grains()
    k = max((k for k in range(len(grains["grain"])) if grains["mineral"][k] == "andalusite" and not grains["cut"][k]),
            key=lambda k: grains["area_px"][k])
    mask = crossed.grain_map() == grains["grain"][k]
    y, x = np.nonzero(mask)
    reach = np.hypot(x - x.mean(), y - y.mean())
    far = reach > 0.85 * reach.max()
    near_side = (reach > 0.5 * reach.max()) & ~far
    assert (added[y, x][far] > 0.05).mean() > 1.5 * (added[y, x][near_side] > 0.05).mean()


def test_iddingsite_reddens_olivine():
    rock = raylith.Rock.from_dict({"version": 1, "name": "x", "mosaic": {"size_um": 300}, "phases": [
        {"mineral": "olivine", "fraction": "rest", "composition": "Fo80",
         "alteration": {"replaced": {"by": "iddingsite", "edge_um": 60}}}]})
    s = rock.cut(150, 150, pixel_um=5, seed=1, supersample=1)
    red = s.intergrowth_map() == 3
    image = s.image("ppl", camera=None).astype(float)
    assert 0.2 < red.mean() < 0.95
    assert (image[red, 0] / image[red, 2]).mean() > 2 > 1.3 > (image[~red, 0] / image[~red, 2]).mean()


def test_contacts_that_came_apart_hold_resin():
    text = """
name: t
mosaic: {{ size_um: 200 }}
damage: {{ open_contacts_um: {} }}
phases:
  - {{ mineral: zircon, fraction: 0.002, habit: crystal, size_um: 25 }}
  - {{ mineral: garnet, fraction: 0.2, habit: crystal, size_um: 250 }}
  - {{ mineral: quartz, fraction: rest }}
"""
    cuts = [raylith.Rock.from_yaml(text.format(w)).cut(200, 200, pixel_um=5, seed=2) for w in (0, 20, 40, 80)]
    resin = [float(np.mean(s.pore_map() > 0)) for s in cuts]
    assert resin[0] == 0 and all(a < b for a, b in zip(resin, resin[1:]))
    wide = cuts[2]
    # Resin is dark between crossed polars, except over the slanted side of a grain; it is no grain to measure.
    assert np.median(wide.image("xpl", camera=None)[wide.pore_map() > 0]) <= 3
    assert "pore" not in wide.true_grains()["mineral"]
    # Small crystals stay held in their host.
    around = raylith.Rock.from_yaml(text.format(40)).replace(settings={"gap": {"least_size": 0}})
    assert np.mean(around.cut(200, 200, pixel_um=5, seed=2).pore_map() > 0) >= resin[2]
    with pytest.raises(ValueError, match="open_contacts_um"):
        raylith.Rock.from_yaml(text.format(-1))


def test_a_mass_of_tiny_crystals_has_no_orientation():
    def cut(size_um, **settings):
        inside = {} if size_um is None else {"aggregate_um": size_um}
        rock = {"name": "chert", "mosaic": {"size_um": 300}, "settings": {"aggregate": {"coarse": 0, **settings}},
                "phases": [{"mineral": "quartz", "fraction": 1, "inside": inside}]}
        return raylith.Rock.from_dict(rock).cut(150, 150, pixel_um=4, seed=1, supersample=2)

    def light(section, stage=0.0):
        return section.image("xpl", stage, camera=None, exposure=1).mean((1, 2)).mean()

    plain, chert = cut(None), cut(2)
    assert np.array_equal(plain.grain_map(), chert.grain_map())
    assert np.array_equal(plain.mineral_map(), chert.mineral_map())
    np.testing.assert_allclose(plain.thickness_map(), chert.thickness_map(), rtol=1e-4)
    for name in ("orientation", "birefringence", "retardation", "extinction", "optic_axis", "misorientation"):
        assert np.isnan(getattr(chert, f"{name}_map")()).all(), name
    # No grain goes dark as the stage turns.
    grain = chert.grain_map() == np.bincount(chert.grain_map().ravel()).argmax()
    turns = [np.mean(chert.image("xpl", a, camera=None)[grain]) for a in (0, 15, 30, 45, 60, 75)]
    assert np.ptp(turns) < 0.15 * np.mean(turns)
    # Path differences add up as a random walk, so that light goes as the size of the crystals, and following fewer of
    # them through the slide does not change it.
    assert light(cut(1)) < light(chert) < light(cut(6)) < light(plain)
    assert light(cut(2, most_layers=30)) == pytest.approx(light(cut(2, most_layers=6)), rel=0.1)
    for wrong in ({"mineral": "pyrite"}, {"mineral": "pore"}, {"rock": "granite", "habit": "rounded"}):
        phase = {**wrong, "fraction": 1, "inside": {"aggregate_um": 2}}
        with pytest.raises(raylith.RaylithError, match="aggregate_um works on transparent"):
            raylith.Rock.from_dict({"name": "a", "mosaic": {"size_um": 300}, "phases": [phase]}).cut(9, 9, pixel_um=9)


def test_zones_of_alteration():
    """They cover the share asked for, darken the minerals that suffer, and leave the others and the labels alone."""
    phases = [{"mineral": "orthoclase", "fraction": "rest", "alteration": {"clouding": 1.0}},
              {"mineral": "quartz", "fraction": 0.4}]
    rock = raylith.Rock.from_dict({"name": "t", "mosaic": {"size_um": 300}, "phases": phases})

    def cut(**patches):
        zones = {"size_um": 150, "share": 0.3, "strength": 1.0} | patches
        return rock.replace(damage={"patches": zones}).cut(300, 300, pixel_um=8, seed=2, supersample=1)

    plain = rock.cut(300, 300, pixel_um=8, seed=2, supersample=1)
    feldspar = plain.mineral_map() == plain.minerals.index("orthoclase")
    covered = []
    for share in (0.0, 0.3, 0.7):
        zoned = cut(share=share)
        assert (zoned.mineral_map() == plain.mineral_map()).all()
        assert abs(zoned.thickness_map() - plain.thickness_map()).max() < 1e-3
        added = zoned.alteration_map() - plain.alteration_map()
        # Along slanted contacts, a feldspar lies under the quartz.
        assert abs(added[~feldspar & (plain.purity_map() > 0.999)]).max() < 1e-6
        covered.append((added[feldspar] > 0.02).mean())
        inside = feldspar & (plain.distance_map() > 40)
        assert np.abs(np.log(green(plain)[inside] / green(zoned)[inside]) - added[inside]).max() < 0.01
    assert covered[0] == 0
    assert covered[1] == pytest.approx(0.3, abs=0.15) and covered[2] == pytest.approx(0.7, abs=0.15)
    assert cut(strength=0.3).image("ppl").mean() > cut().image("ppl").mean()
    with pytest.raises(ValueError, match="damage.patches.share"):
        cut(share=1.5)


def riddled(**held):
    """A large garnet rock whose crystals hold small quartz, or not."""
    garnet = {"mineral": "garnet", "fraction": 0.5, "habit": "crystal", "size_um": 900, **({"inclusions": held} if held else {})}
    return raylith.Rock.from_dict({"name": "riddled", "mosaic": {"size_um": 150}, "phases": [garnet, {"mineral": "biotite", "fraction": "rest"}]})


@pytest.mark.parametrize("share", [0.05, 0.15, 0.3])
def test_small_crystals_take_the_share_asked(share):
    s = riddled(mineral="quartz", share=share, size_um=60).cut(900, 900, pixel_um=5, seed=3, supersample=1)
    names = np.array(s.minerals)[s.mineral_map()]
    held = s.intergrowth_map() == 5
    assert set(np.unique(names[held])) == {"quartz"} and not (names[~held] == "quartz").any()
    # They overlap a little, and their sizes vary: about the share, not exactly.
    assert held.sum() / (held | (names == "garnet")).sum() == pytest.approx(share, rel=0.3)


def test_small_crystals_leave_the_grains_where_they_are_and_can_keep_to_the_core():
    plain, core = (riddled(**held).cut(500, 500, pixel_um=6, seed=3, supersample=1) for held in ({}, {"mineral": "quartz", "core": 0.5}))
    whole = riddled(mineral="quartz").cut(500, 500, pixel_um=6, seed=3, supersample=1)
    garnet, held = np.array(plain.minerals)[plain.mineral_map()] == "garnet", whole.intergrowth_map() == 5
    assert (garnet | ~held).all()
    assert 0 < (core.intergrowth_map() == 5).sum() < 0.5 * held.sum()


def test_small_crystals_need_a_grain_of_their_own():
    recipe = {"name": "x", "mosaic": {"size_um": 100}, "phases": [{"mineral": "quartz", "fraction": 1, "inclusions": {"mineral": "garnet"}}]}
    with pytest.raises(raylith.RaylithError, match="separate grains"):
        raylith.Rock.from_dict(recipe)


def test_what_would_fill_the_memory_is_refused():
    with pytest.raises(raylith.RaylithError, match="million grains"):
        raylith.Rock("granite").cut(300, 300, pixel_um=1e9)
    with pytest.raises(raylith.RaylithError, match="at most 2 times"):
        raylith.Rock.from_dict({"name": "x", "mosaic": {"size_um": 100, "suture_um": 1e9}, "phases": [{"mineral": "quartz", "fraction": 1}]})
