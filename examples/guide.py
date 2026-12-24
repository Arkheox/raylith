"""The illustrated guide: docs/guide.md and an image for each setting of a recipe, from guide.yml.

Usage: python examples/guide.py [setting ...]     only the images of these settings, and the page
"""
import copy
import sys
from pathlib import Path

import numpy as np
import raylith
import yaml
from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).parent
DOCS = HERE.parent / "docs"
SIDE, GAP, TOP = 300, 8, 30
HEAD = """# Every setting of a recipe, in images

Each row changes one setting of a small rock, with the same seed. Settings that act on the number or the kind of grains draw other
grains; the others leave them in place. Everything here is computed by Raylith.
The file [`examples/guide.yml`](../examples/guide.yml) holds the rocks of this page, and `python examples/guide.py` makes it
again. The rules of a recipe in one page: `raylith schema rock`, or the
[reference](../python/raylith/skills/raylith/references/recipe.md).
"""


def load():
    return yaml.safe_load((HERE / "guide.yml").read_text(encoding="utf-8"))


def put(tree, place, value):
    """Sets the value at a place such as `phases.0.size_um`, making the groups on the way."""
    *way, last = [int(k) if k.isdigit() else k for k in place.split(".")]
    for key in way:
        if isinstance(tree, dict) and tree.get(key) is None:
            tree[key] = {}
        tree = tree[key]
    tree[last] = value


def cases(guide, item):
    """What each image of a setting is made from: its label, the recipe, and the arguments of the cut and the view."""
    base = guide["rocks"][item["rock"]]
    place = item.get("change", item["set"])
    for label, value in zip(item["values"], item.get("items", item["values"])):
        case = {"cut": {"seed": 1, **base["cut"], **item.get("cut", {})}, "view": {**base["view"], **item.get("view", {})},
                "recipe": copy.deepcopy(base["recipe"])}
        for name in item.get("without", []):
            del case["recipe"]["phases"][0][name.rsplit(".")[-1]]
        for name, other in {**item.get("with", {}), place: value}.items():
            put(case if name.startswith(("cut.", "view.")) else case["recipe"], name, copy.deepcopy(other))
        if isinstance(value, str) and value.startswith("["):
            put(case["recipe"], place, yaml.safe_load(value))
        yield ("none" if label is None else str(label).lower() if isinstance(label, bool) else str(label)), case


def picture(case):
    section = raylith.Rock.from_dict(case["recipe"]).cut(SIDE, SIDE, **case["cut"])
    return section.image(**case["view"])


def name_of(item):
    return item["set"].replace(".0.", ".")


def file_of(item):
    return name_of(item).replace("phases.", "phase.").replace(".", "_") + ".jpg"


def draw(guide, item):
    font = ImageFont.load_default(18)
    shown = list(cases(guide, item))
    sheet = Image.new("RGB", (len(shown) * (SIDE + GAP) - GAP, TOP + SIDE), "white")
    for k, (label, case) in enumerate(shown):
        sheet.paste(Image.fromarray(np.asarray(picture(case))), (k * (SIDE + GAP), TOP))
        ImageDraw.Draw(sheet).text((k * (SIDE + GAP) + 4, 4), label, fill="black", font=font)
    sheet.save(DOCS / "images/guide" / file_of(item), quality=85)


def page(guide):
    lines = [HEAD]
    for chapter in guide["chapters"]:
        lines.append(f"\n## {chapter['title']}\n")
        if "about" in chapter:
            lines.append(chapter["about"].strip() + "\n")
        for item in chapter["settings"]:
            lines.append(f"\n### `{name_of(item)}`\n\n{item['text']}\n")
            if "rock" in item:
                values = ", ".join(label for label, _ in cases(guide, item))
                lines.append(f"![{name_of(item)}: {values}](images/guide/{file_of(item)})\n")
    return "\n".join(lines).replace("\n\n\n", "\n\n")


def main():
    guide = load()
    (DOCS / "images/guide").mkdir(parents=True, exist_ok=True)
    for chapter in guide["chapters"]:
        for item in chapter["settings"]:
            if "rock" in item and (not sys.argv[1:] or name_of(item) in sys.argv[1:] or item["set"] in sys.argv[1:]):
                try:
                    draw(guide, item)
                except raylith.RaylithError as error:
                    sys.exit(f"{item['set']}: {error}")
    (DOCS / "guide.md").write_text(page(guide), encoding="utf-8")


if __name__ == "__main__":
    main()
