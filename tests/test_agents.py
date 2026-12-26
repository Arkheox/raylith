"""What AI agents use: the guide, the schemas and the server."""
import asyncio
import json
import re
import sys
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

import raylith
from raylith import cli, measure
from raylith.simulation import DEFAULTS, MAPS
from raylith.skill import SKILL, TOPICS, skill_text

yaml = pytest.importorskip("yaml")


def names_in(schema):
    """Every field that a schema describes, settings of the engine left out."""
    if isinstance(schema, list):
        return set().union(*map(names_in, schema)) if schema else set()
    if not isinstance(schema, dict):
        return set()
    found = set(schema.get("properties", {})) if isinstance(schema.get("properties"), dict) else set()
    inside = [v for k, v in schema.get("properties", {}).items() if k != "settings"] if found else []
    return found | names_in(inside) | names_in([v for k, v in schema.items() if k not in ("properties", "default")])


def test_the_guide_says_everything_and_nothing_wrong():
    head = yaml.safe_load(skill_text("raylith").split("---")[1])
    assert head["name"] == SKILL.name == "raylith" and len(head["description"]) < 1024
    guide = skill_text("raylith")
    assert len(guide.splitlines()) < 200  # agents pay for each word
    # The rocks and measures it names are those that exist.
    table = guide.split("## From a request to a rock")[1].split("##")[0]
    assert set(raylith.rocks()) <= set(re.findall(r"`(\w+)`", table))
    assert all(f"`{name}`" in guide for name in measure.MEASURES)
    recipe, simulation = skill_text("recipe"), skill_text("simulation")
    assert not {n for n in names_in(raylith.schema("rock")) if not re.search(rf"\b{n}\b", recipe)}
    fields = {*DEFAULTS, *DEFAULTS["cut"], *DEFAULTS["output"], *MAPS}
    assert not {n for n in fields if not re.search(rf"\b{n}\b", simulation)}


@pytest.mark.parametrize("topic", TOPICS)
def test_the_examples_of_the_guide_are_valid(topic):
    for block in re.findall(r"```yaml\n(.*?)```", skill_text(topic), re.S):
        data = yaml.safe_load(block)
        if isinstance(data, list):
            raylith.Rock.from_dict({"name": "a", "mosaic": {"size_um": 100}, "phases": [
                *data, {"mineral": "quartz", "fraction": "rest"}]})
        elif "phases" in data:
            raylith.Rock.from_yaml(block)
        elif "rocks" in data:
            data["rocks"] = ["marble" if rock.endswith(".yml") else rock for rock in data["rocks"]]
            raylith.Simulation(data)
        elif "lattice" in data:
            raylith.Rock.from_dict({"name": "a", "mosaic": {"size_um": 100}, "phases": [
                {"mineral": "quartz", "fraction": "rest", "lattice": data["lattice"]}]})
        else:
            raise AssertionError(block)


def test_schemas_accept_what_the_engine_accepts():
    jsonschema = pytest.importorskip("jsonschema")
    kinds = {kind: jsonschema.Draft202012Validator(raylith.schema(kind)) for kind in ("rock", "simulation")}
    for kind in kinds.values():
        kind.check_schema(kind.schema)
    for name in raylith.rocks():
        rock = raylith.Rock(name)
        kinds["rock"].validate(rock.to_dict())
        kinds["simulation"].validate({"rocks": [name, rock.to_dict()]})
    kinds["simulation"].validate({**DEFAULTS, "rocks": ["granite"], "cut": {"width": {"between": [10, 20]}}})
    good = {"name": "a", "mosaic": {"size_um": 100}, "phases": [{"mineral": "quartz", "fraction": "rest"}]}
    for wrong in ({"mosaik": 1}, {"mosaic": {}}, {"settings": {"mica": {"curl": 9}}}, {"phases": [{"fraction": 2}]},
                  {"settings": {"light": {"lamp": "candle"}}}):
        assert not kinds["rock"].is_valid({**good, **wrong})
        with pytest.raises(raylith.RaylithError):
            raylith.Rock.from_dict({**good, **wrong})
    for wrong in ({"views": [{"mode": "xp"}]}, {"output": {"maps": ["gold"]}}, {"output": {"measures": {"pore": {}}}}):
        assert not kinds["simulation"].is_valid({"rocks": ["granite"], **wrong})
    with pytest.raises(raylith.RaylithError):
        raylith.schema("camera")


def test_commands_for_agents(tmp_path, capsys):
    assert cli.main(["skill"]) == 0 and capsys.readouterr().out == skill_text("raylith")
    assert cli.main(["skill", "--to", str(tmp_path)]) == 0
    assert (tmp_path / "raylith" / "references" / "recipe.md").exists()
    capsys.readouterr()
    assert cli.main(["schema", "rock"]) == 0 and json.loads(capsys.readouterr().out) == raylith.schema("rock")


class Agent:
    """Calls the tools as an application does."""

    def __init__(self, folder: Path, *options: str):
        mcp = pytest.importorskip("mcp")
        self.client = lambda: mcp.Client(mcp.StdioServerParameters(
            command=sys.executable, args=["-m", "raylith", "mcp", "--folder", str(folder), *options]))

    def __call__(self, *calls):
        async def go():
            async with self.client() as client:
                self.tools = {tool.name: tool for tool in (await client.list_tools()).tools}
                return [await client.call_tool(name, values) for name, values in calls]
        return asyncio.run(go())


def text(result):
    return result.content[0].text


def test_an_agent_makes_a_section_and_measures_it(tmp_path):
    agent = Agent(tmp_path / "work", "--preview-px", "50")
    cut = {"rock": "granite", "width": 80, "height": 60, "pixel_um": 20, "seed": 3}
    made, measured, table, solid, cubes = agent(
        ("render", {**cut, "maps": ["mineral", "pore", "crack"], "stage_deg": [0, 45], "modes": ["xpl"]}),
        ("measure", {**cut, "measures": {"point_count": {"points": 40}}}),
        ("measure", {**cut, "table": "grains", "real": True}),
        ("export_3d", {"rock": "marble", "width": 40, "height": 40, "points": 20}),
        ("export_3d", {"rock": "marble", "width": 40, "height": 40, "points": 20, "format": "npz"}))
    held = json.loads(text(cubes))
    assert np.load(held["file"])["mineral"].shape == (10, 20, 20) and held["step_um"] == 16
    assert all(tool.description for tool in agent.tools.values()) and len(agent.tools) == 7
    told = json.loads(text(made))
    assert told["files"] == ["granite_xpl_0.png", "granite_xpl_45.png", "granite_mineral.png", "granite_pore.png",
                             "granite_crack.npy"]
    assert [c.type for c in made.content] == ["text"] + ["image"] * 4
    section = raylith.Rock("granite").cut(80, 60, pixel_um=20, seed=3, supersample=1)
    codes = np.asarray(Image.open(tmp_path / "work" / "granite_mineral.png"))
    assert np.array_equal(codes, section.mineral_map())
    assert told["mineral_codes"]["0"].startswith(section.minerals[0])
    count = json.loads(text(measured))["point_count"]
    assert count["points"] == measure.point_count(section, 40)["points"]
    assert {"stats", "true_stats", "table"} == set(json.loads(text(table)))
    assert (tmp_path / "work" / "grains.csv").exists() and Path(json.loads(text(solid))["file"]).exists()


def test_an_agent_never_writes_over_a_recipe(tmp_path):
    from raylith.mcp import Tools

    tools, mine = Tools(tmp_path), tmp_path / "mine.yml"
    mine.write_text("# My notes.\n" + raylith.Rock("marble").replace(name="mine").to_yaml())
    before, cut = mine.read_text(), {"width": 20, "height": 20, "modes": []}
    changed = {"damage": {"cracks": 0.5}}
    names = [json.loads(tools.render("mine.yml", **cut, changes=c)[0])["recipe"] for c in (None, changed, changed, None)]
    assert mine.read_text() == before and names == ["mine_2.yml", "mine_3.yml", "mine_3.yml", "mine_2.yml"]
    assert raylith.Rock.open(tmp_path / "mine_3.yml").to_yaml() == raylith.Rock.open(mine).replace(**changed).to_yaml()
    # Asked for no light: numbers only.
    assert not list(tmp_path.glob("*.png")) and len(tools.render("marble", **cut)) == 1


def test_a_long_simulation_is_made_in_several_calls(tmp_path):
    agent = Agent(tmp_path, "--seconds", "0")
    asked = {"simulation": "rocks: [marble]\ncut: { width: 20, height: 20 }\nviews: [{ mode: ppl }]", "out": "set", "count": 3}
    steps = [json.loads(text(r)) for r in agent(*[("simulate", asked)] * 3)]
    assert [s["done"] for s in steps] == [1, 2, 3] and [s["finished"] for s in steps] == [False, False, True]
    assert len(list((tmp_path / "set" / "images").iterdir())) == 3


@pytest.mark.parametrize(("name", "values", "told"), [
    ("render", {"rock": "granit"}, "did you mean 'granite'"),
    ("render", {"rock": "../secret.yml"}, "outside of the folder"),
    ("render", {"rock": "granite", "width": 5000}, "pixels allowed"),
    ("render", {"rock": "granite", "maps": ["gold"]}, "unknown map 'gold'"),
    ("measure", {"rock": "granite", "table": "../../x"}, "outside of the folder"),
    ("measure", {"rock": "granite", "measures": {"pore": {}}}, "did you mean 'pores'"),
    ("simulate", {"simulation": "rocks: [/etc/x.yml]", "out": "a"}, "outside of the folder"),
    ("simulate", {"simulation": "rocks: [granite]", "out": "."}, "sub-folder"),
    ("simulate", {"simulation": "rocks: [granite]\ncut: { width: 9000 }", "out": "a"}, "pixels allowed"),
    ("check", {"text": "name: a"}, "phases is missing"),
    ("library", {"kind": "minerals", "name": "gold"}, "no 'gold'"),
])
def test_tools_refuse_with_a_reason(tmp_path, name, values, told):
    from raylith.mcp import Tools

    tools = Tools(tmp_path / "work", most_pixels=1_100_000)
    with pytest.raises(raylith.RaylithError, match=told):
        getattr(tools, name)(**{"height": 400, **values} if name in ("render", "measure") else values)
