"""What the engine says of itself: its keys with their type, default and limits, and its functions in Python. Nothing here is copied by hand."""
import copy
import functools
import importlib.util
import inspect
import re
from pathlib import Path

import raylith

HERE = Path(__file__).parents[2]
spec = importlib.util.spec_from_file_location("raylith_guide", HERE / "examples/guide.py")
guide = importlib.util.module_from_spec(spec)
spec.loader.exec_module(guide)  # the small rock of each key, with the values to compare: `examples/guide.yml`


@functools.cache
def rocks():
    """The entries of `examples/guide.yml`, by key."""
    book = guide.load()
    return book, {guide.name_of(item): item for chapter in book["chapters"] for item in chapter["settings"]}


@functools.cache
def keys(kind="rock"):
    """Every key of a kind of file, by name: types, default, choices, and whether it is required."""
    schema, out = raylith.schema(kind), {}

    def forms(node):
        if node.get("$ref") == "#":  # a whole rock, written in place
            return
        if "$ref" in node:
            node = {**schema["$defs"][node["$ref"].split("/")[-1]], **{k: v for k, v in node.items() if k != "$ref"}}
        yield node
        for group in ("anyOf", "oneOf", "allOf"):
            for one in node.get(group, []):
                yield from forms(one)

    def walk(node, path, seen):
        for form in forms(node):
            for name, value in form.get("properties", {}).items():
                here, every = f"{path}{name}", list(forms(value))
                if here in out or path.count(f"{name}.") > 1:
                    continue
                types = [t for f in every for t in ([f["type"]] if isinstance(f.get("type"), str) else f.get("type", []))]
                out[here] = {
                    "types": [t for t in dict.fromkeys(types) if t != "null"] or ["string"], "default": next((f["default"] for f in every if f.get("default") is not None), None),
                    "required": name in form.get("required", []), "choices": list(dict.fromkeys(c for f in every for c in [*f.get("enum", []), *([f["const"]] if "const" in f else [])])),
                    "min": next((f["minimum"] for f in every if "minimum" in f), None), "max": next((f["maximum"] for f in every if "maximum" in f), None),
                    "about": next((f["description"] for f in every if f.get("description")), ""),
                }
                name_of = str(value)
                if name_of not in seen:
                    walk(value, f"{here}.", (*seen, name_of))
                    for f in every:
                        if isinstance(f.get("items"), dict):
                            walk(f["items"], f"{here}.", (*seen, name_of))

    walk(schema, "", ())
    return out


def answer(recipe, place, value):
    """The sentence by which the engine refuses a value, or nothing."""
    tried = copy.deepcopy(recipe)
    guide.put(tried, place, value)
    try:
        raylith.Rock.from_dict(tried)
    except raylith.RaylithError as told:
        return str(told)
    return ""


def limits(key):
    """The values that the engine accepts for a key, asked to the engine: what it answers to numbers far too small and far too large."""
    book, items = rocks()
    item = items[key]
    recipe, place = list(guide.cases(book, item))[-1][1]["recipe"], item["set"]
    last = place.split(".")[-1]
    told = [line for value in (-1e9, 1e9) for line in answer(recipe, place, value).splitlines() if re.search(rf"\b{last}\b", line)]
    return told[0] if told else ""


def call(name):
    """A function or a class of `raylith`, from its name."""
    value = raylith
    for step in name.split("."):
        value = getattr(value, step)
    return value


def signature(name):
    """The line to write, and its parameters: name, default, and whether it is given by name only."""
    sign = inspect.signature(call(name))
    shown, params, star = [], [], False
    for p in sign.parameters.values():
        if p.name in ("self", "cls"):
            continue
        default = None if p.default is p.empty else "..." if p.default is ... else repr(p.default)
        if p.kind is p.KEYWORD_ONLY and not star:
            shown, star = [*shown, "*"], True
        mark = {p.VAR_POSITIONAL: "*", p.VAR_KEYWORD: "**"}.get(p.kind, "")
        star = star or p.kind is p.VAR_POSITIONAL
        shown.append(f"{mark}{p.name}" + (f"={default}" if default is not None else ""))
        params.append({"name": p.name, "default": default, "named": p.kind is p.KEYWORD_ONLY, "rest": bool(mark)})
    return f"{name}({', '.join(shown)})", params


def functions():
    """Everything that `raylith` gives to Python: (name, kind, names of its methods)."""
    out = []
    for name in raylith.__all__:
        value = getattr(raylith, name)
        if inspect.isclass(value):
            out.append((name, "class", [f"{name}.{n}" for n, v in vars(value).items() if not n.startswith("_") and callable(getattr(value, n))]))
        elif inspect.ismodule(value):
            out.append((name, "module", [f"{name}.{n}" for n, v in vars(value).items() if not n.startswith("_") and inspect.isfunction(v) and v.__module__ == value.__name__]))
        elif callable(value):
            out.append((name, "function", []))
    return out


@functools.cache
def settings():
    """The settings of the engine, by group: what the group is about, and its settings."""
    return {group: {"about": holds["about"], "settings": {n: k for n, k in holds.items() if n != "about"}} for group, holds in raylith.settings().items()}


@functools.cache
def yaml_of(path):
    return guide.yaml.safe_load(path.read_text(encoding="utf-8"))
