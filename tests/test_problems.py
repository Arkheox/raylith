"""Every mistake of a file is told at once, with its line and a way out."""
import json

import pytest
import raylith
from raylith import cli

ROCK = """name: test
mosaic: { size_um: "300 um", size_spred: 0.2 }
damage:
  crack: 0.3
  weathering: 3
settings:
  halos: { radius_um: 25 }
  mount: { index: 9 }
minerals:
  biotite: { crystal: { fractures: 3 } }
phases:
  - { mineral: quarz, fraction: "0,3" }
  - mineral: biotite
    fractoin: 0.2
    habit: crystall
    clouding: 0.4
  - mineral: plagioclase
    fraction: 20
    composition: Fo50
    shape: { stretch: [1, 2] }
  - { rock: granit, fraction: rest, habit: angular }
"""
#: place: (line, part of the hint)
MISTAKES = {
    "mosaic.size_um": (2, "write 300 alone"),
    "mosaic.size_spred": (2, "'size_spread'"),
    "damage.crack": (4, "'cracks'"),
    "damage.weathering": (5, None),
    "settings.halos": (7, "'halo'"),
    "settings.mount.index": (8, None),
    "minerals.biotite": (10, None),
    "phases[0].mineral": (12, "'quartz'"),
    "phases[0].fraction": (12, "write 0.3, with a point"),
    "phases[1].fractoin": (14, "'fraction'"),
    "phases[1].habit": (15, "'crystal'"),
    "phases[1].clouding": (16, "'alteration'"),
    "phases[2].fraction": (18, "write 0.2 for 20 %"),
    "phases[2].composition": (19, "An50"),
    "phases[2].shape.stretch": (20, None),
    "phases[3].rock": (21, "'granite'"),
}


def refused(function, *given, **named):
    with pytest.raises(raylith.RaylithError) as caught:
        function(*given, **named)
    return caught.value


def check(problems, expected):
    assert {p["place"]: p["line"] for p in problems} == {place: line for place, (line, _) in expected.items()}
    assert len(problems) == len(expected)
    for p in problems:
        hint = expected[p["place"]][1]
        assert hint in (p["hint"] or "") if hint else p["hint"] is None or p["place"] == "damage.weathering", p


def test_a_recipe_tells_all_its_mistakes(tmp_path):
    e = refused(raylith.Rock.from_yaml, ROCK)
    check(e.problems, MISTAKES)
    assert str(e).startswith("16 problems\n") and "damage.crack: unknown name, did you mean 'cracks'? (line 4)" in str(e)
    (tmp_path / "a.yml").write_text(ROCK)
    e = refused(raylith.Rock.open, tmp_path / "a.yml")
    assert {p["file"] for p in e.problems} == {str(tmp_path / "a.yml")}
    assert e.problems[0]["given"] in ("300 um", "size_spred")


def test_a_mended_recipe_is_accepted():
    """What the hints say to write is enough."""
    text = ROCK
    for wrong, right in [('"300 um"', "300"), ("size_spred", "size_spread"), ("crack:", "cracks:"), ("weathering: 3", "weathering: 0.3"),
                         ("halos", "halo"), ("index: 9", "index: 1.5"), ("fractures: 3", "fractures: 0.3"), ("quarz", "quartz"),
                         ('"0,3"', "0.3"), ("fractoin", "fraction"), ("crystall\n", "crystal\n"), ("clouding: 0.4", "alteration: { clouding: 0.4 }"),
                         ("fraction: 20", "fraction: 0.2"), ("Fo50", "An50"), ("[1, 2]", "[1, 2, 1]"), ("granit,", "granite,")]:
        before = len(refused(raylith.Rock.from_yaml, text).problems)
        assert text.count(wrong) == 1, wrong
        text = text.replace(wrong, right)
        if wrong != "granit,":
            assert len(refused(raylith.Rock.from_yaml, text).problems) == before - 1, wrong
    assert raylith.Rock.from_yaml(text).name == "test"


@pytest.mark.parametrize(("change", "places"), [
    # A wrong name or value explains a missing one, or a wrong sum: these are not told.
    ("phases: [{ minerl: quartz, fraction: 1 }]", ["phases[0].minerl"]),
    ("phases: [{ mineral: quartz, fraction: 30 }, { mineral: pore, fraction: 0.4 }]", ["phases[0].fraction"]),
    ("phases: [{ mineral: quartz, fraction: 0.3 }, { mineral: pore, fraction: 0.4 }]", ["phases"]),
    ("phases: [{ mineral: quartz, fraction: 0.3, shape: { size_spread: x } }, { mineral: pore, fraction: 0.4 }]",
     ["phases", "phases[0].shape.size_spread"]),
    ("phases:", ["phases"]),
    ("damage: null\nphases: [{ mineral: quartz, fraction: 1 }]", ["damage"]),
    ("phases: [quartz]", ["phases[0]"]),
    ("phases: [{ mineral: quartz, fraction: 0,3 }]", ["phases", "phases[0].3"]),
    ("phases: [{ fraction: 1, habit: angular, rock: { name: b, mosaic: { size_um: -1 }, phases: [{ mineral: gold, "
     "fraction: 1 }], settings: { halo: { radius: 1 } } } }, { mineral: pore, fraction: 0 }]",
     ["phases", "phases[0].rock.mosaic.size_um", "phases[0].rock.phases[0].mineral", "phases[0].rock.settings.halo.radius"]),
])
def test_consequences_of_a_mistake_are_not_told(change, places):
    e = refused(raylith.Rock.from_yaml, "name: a\nmosaic: { size_um: 100 }\n" + change)
    assert sorted(p["place"] for p in e.problems) == places


def test_values_without_a_file_have_no_line():
    e = refused(raylith.Rock("granite").replace, damage={"cracks": 3, "break": 0.1})
    assert [(p["line"], p["file"]) for p in e.problems] == [(None, None)] * 2
    assert refused(raylith.Rock, "granit").problems[0]["hint"] == "did you mean 'granite'?"
    assert refused(raylith.schema, "camera").problems[0]["reason"].startswith("kind must be")


def test_a_text_that_cannot_be_read_has_a_line():
    for read in (raylith.Rock.from_yaml, raylith.Simulation.from_yaml):
        e = refused(read, "name: a\n\tmosaic: 3\n")
        assert e.problems[0]["line"] in (1, 2) and "tab" in str(e)


SIMULATION = """rocks: [granit, a.yml, marble]
count: many
cut: { width: 0, pixel_um: "2,5", heigth: 100 }
views:
  - { mode: xpp }
  - { mode: xpl, stage: 3 }
  - { mode: ppl, stage_deg: a }
camera: { noise: 7 }
output: { maps: [mineral, grian], quality: 0, measures: { pore: {}, point_count: { point: 3 } } }
"""


def test_a_simulation_tells_all_its_mistakes_and_those_of_its_rocks(tmp_path, capsys):
    (tmp_path / "a.yml").write_text(ROCK)
    (tmp_path / "all.yml").write_text(SIMULATION)
    e = refused(raylith.Simulation.open, tmp_path / "all.yml")
    own = [p for p in e.problems if p["file"] == str(tmp_path / "all.yml")]
    check(own, {
        "rocks[0]": (1, "'granite'"), "count": (2, None), "cut.width": (3, None), "cut.pixel_um": (3, "write 2.5"),
        "cut.heigth": (3, "'height'"), "views[0].mode": (5, None), "views[1].stage": (6, "'stage_deg'"),
        "views[2].stage_deg": (7, None), "camera.noise": (8, None), "output.maps[1]": (9, "'grain'"),
        "output.quality": (9, None), "output.measures.pore": (9, "'pores'"), "output.measures.point_count.point": (9, "'points'")})
    check([p for p in e.problems if p not in own], MISTAKES)

    assert cli.main(["check", "--json", str(tmp_path / "all.yml"), str(tmp_path / "none.yml")]) == 2
    told = json.loads(capsys.readouterr().out)
    assert [r["valid"] for r in told] == [False, False] and told[0]["problems"] == e.problems
    (tmp_path / "good.yml").write_text(raylith.Rock("marble").to_yaml())
    assert cli.main(["check", str(tmp_path / "a.yml"), str(tmp_path / "good.yml")]) == 2
    out = capsys.readouterr()
    assert "16 problems" in out.err and "good.yml: Rock('marble'" in out.out
    assert cli.main(["check", "--json", str(tmp_path / "good.yml")]) == 0


def test_shipped_recipes_and_their_full_form_have_no_mistake():
    for name in raylith.rocks():
        rock = raylith.Rock(name)
        assert raylith.Rock.from_dict(rock.to_dict()) == rock


@pytest.mark.parametrize(("phase", "place", "message"), [
    ({"mineral": "calcite", "placement": {"vein": True}}, "phases[0].placement.vein", "needs shape.roughness_um"),
    ({"mineral": "quartz", "lattice": "olivine_a"}, "phases[0].lattice", "measured on olivine, not on quartz"),
])
def test_settings_that_would_do_nothing_or_mislead_are_told(phase, place, message):
    with pytest.raises(raylith.RaylithError, match=message) as error:
        raylith.Rock.from_dict({"name": "t", "mosaic": {"size_um": 100}, "phases": [{"fraction": 1, **phase}]})
    assert [p["place"] for p in error.value.problems] == [place]
