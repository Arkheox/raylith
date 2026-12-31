"""The recipes of examples/twenty_rocks hold what their name says."""
from pathlib import Path

import pytest
import raylith

FOLDER = Path(__file__).parent.parent / "examples/twenty_rocks"
#: Name that the shares of its minerals must give, and the diagram that says it.
NAMES = {
    "sound_granite": ("qapf", "monzogranite"), "granodiorite": ("qapf", "granodiorite"), "diorite": ("qapf", "diorite"),
    "syenite": ("qapf", "syenite"), "andesite": ("volcanic", "basalt or andesite"), "trachyte": ("volcanic", "trachyte"),
    "rhyolite": ("volcanic", "rhyolite"), "arkose": ("folk", "arkose"), "quartz_sandstone": ("folk", "quartzarenite"),
}


def test_the_file_makes_twenty_rocks_and_uses_every_recipe():
    whole = raylith.Simulation.open(FOLDER / "twenty.yml")
    assert len(whole) == 20 == len(whole.data["rocks"])
    text = (FOLDER / "twenty.yml").read_text(encoding="utf-8")
    recipes = {p.name for p in FOLDER.glob("*.yml")} - {"twenty.yml"}
    assert recipes == {line.split()[1] for line in text.splitlines() if line.startswith("  - ") and line.endswith(".yml")}
    assert all(raylith.Rock.open(FOLDER / name).name == name[:-4] for name in recipes)


@pytest.mark.parametrize("name", NAMES)
def test_the_shares_give_the_name(name):
    scheme, expected = NAMES[name]
    section = raylith.Rock.open(FOLDER / f"{name}.yml").cut(400, 400, pixel_um=20, seed=1, supersample=1)
    assert raylith.measure.rock_name(section, scheme=scheme)["name"] == expected
