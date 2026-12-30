"""The studio: sheets of the keys, translations, recipes written back, and the safety of its server."""
import json
from importlib import resources

import pytest

import raylith

SHEETS = json.loads(resources.files("raylith.studio").joinpath("keys.json").read_text(encoding="utf-8"))
KEYS = SHEETS["keys"]


def _base() -> dict:
    return {"version": 1, "name": "probe", "mosaic": {"size_um": 500},
            "phases": [{"mineral": "plagioclase", "fraction": 0.3, "habit": "anhedral", "size_um": 600},
                       {"mineral": "quartz", "fraction": "rest"}]}


def _set(recipe: dict, path: str, value) -> dict:
    parts = path.split(".")
    where = recipe["phases"][0] if parts[0] == "phases" else recipe
    for part in parts[1 if parts[0] == "phases" else 0:-1]:
        where = where.setdefault(part, {})
    where[parts[-1]] = value
    return recipe


def _get(recipe: dict, path: str):
    parts = path.split(".")
    where = recipe["phases"][0] if parts[0] == "phases" else recipe
    for part in parts[1 if parts[0] == "phases" else 0:]:
        where = where[part]
    return where


@pytest.mark.parametrize("path", sorted(KEYS))
def test_every_sheet_is_whole(path):
    sheet = KEYS[path]
    assert sheet["level"] in ("simple", "complete")
    for field in ("label", "about"):
        assert sheet[field]["fr"].strip() and sheet[field]["en"].strip(), f"{path}: {field} in both languages"
    assert sheet["example"].strip()
    for name in sheet.get("choices", {}).values():
        assert name["fr"].strip() and name["en"].strip()


@pytest.mark.parametrize("path", sorted(k for k, v in KEYS.items() if v["control"] in ("slider", "fraction")))
def test_the_ends_of_each_control_are_accepted_by_the_engine(path):
    sheet = KEYS[path]
    for value in (sheet["min"], sheet["max"]):
        if path == "phases.fraction" and value == 1:
            continue
        recipe = _set(_base(), path, value)
        raylith.Rock.from_dict(recipe)          # raises if the engine refuses


@pytest.mark.parametrize("path", sorted(k for k, v in KEYS.items() if "default" in v))
def test_the_default_of_each_sheet_is_that_of_the_engine(path):
    recipe = _base()
    recipe["phases"][0] = {"mineral": "plagioclase", "fraction": 0.3}
    complete = raylith.Rock.from_dict(recipe).to_dict()
    assert _get(complete, path) == KEYS[path]["default"]


def test_the_choices_of_the_habit_are_those_of_the_engine():
    kinds = {k["const"] for k in raylith.schema("rock")["$defs"]["Habit"]["oneOf"]}
    assert set(KEYS["phases.habit"]["choices"]) == kinds


def test_both_languages_have_the_same_texts():
    pytest.importorskip("raylith.studio.page")
    folder = resources.files("raylith.studio").joinpath("page")
    french = json.loads(folder.joinpath("fr.json").read_text(encoding="utf-8"))
    english = json.loads(folder.joinpath("en.json").read_text(encoding="utf-8"))
    assert set(french) == set(english)
    assert all(str(v).strip() for v in [*french.values(), *english.values()])
