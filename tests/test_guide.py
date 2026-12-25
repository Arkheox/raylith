"""The illustrated guide shows every setting of a recipe, as the engine reads it."""
import sys
from pathlib import Path

import numpy as np
import pytest
import raylith

ROOT = Path(__file__).parent.parent
sys.path.insert(0, str(ROOT / "examples"))
import guide  # noqa: E402

GUIDE = guide.load()
SETTINGS = [item for chapter in GUIDE["chapters"] for item in chapter["settings"]]
# Groups whose content is not a fixed list of fields, or is shown as a whole.
WHOLE = {"settings", "minerals", "phases.lattice.euler_deg", "phases.lattice.quaternions", "phases.lattice.axis", "phases.lattice.then.axis"}


def places(schema, node, prefix=""):
    """Names of all the values that a recipe can hold: `mosaic.size_um`, `phases.size_um`..."""
    for name, field in node["properties"].items():
        place = f"{prefix}{name}"
        shapes = [field, *field.get("anyOf", [])]
        shapes += [s["items"] for s in shapes if "items" in s]
        groups = [schema["$defs"][s["$ref"].split("/")[-1]] for s in shapes if "$ref" in s]
        # A composition is a number, a name such as An50, or a group.
        groups += [form for g in groups for form in g.get("anyOf", [])]
        groups = [g for g in groups if "properties" in g and "Phase" not in prefix]
        # A recipe inside a recipe has the same fields.
        if groups and place not in WHOLE and name != "rock":
            for group in groups:
                yield from places(schema, group, place + ".")
        else:
            yield place


def test_every_setting_is_in_the_guide():
    schema = raylith.schema("rock")
    shown = {guide.name_of(item) for item in SETTINGS if not item["set"].startswith(("cut.", "view."))}
    # The guide also shows `lattice` as a whole, for the published fabrics.
    assert set(places(schema, schema)) == shown - {"phases.lattice"}


@pytest.mark.parametrize("item", [i for i in SETTINGS if "rock" in i], ids=guide.name_of)
def test_each_image_shows_a_change(item, monkeypatch):
    monkeypatch.setattr(guide, "SIDE", 100)
    first, *others = [guide.picture({**case, "cut": {**case["cut"], "pixel_um": 3 * case["cut"]["pixel_um"]}})
                      for _, case in guide.cases(GUIDE, item)]
    assert others and all(not np.array_equal(first, other) for other in others)


def test_the_page_is_up_to_date():
    page = (ROOT / "docs/guide.md").read_text(encoding="utf-8")
    assert page == guide.page(GUIDE), "run: python examples/guide.py"
    kept = {p.name for p in (ROOT / "docs/images/guide").glob("*.jpg")}
    assert kept == {guide.file_of(item) for item in SETTINGS if "rock" in item}
