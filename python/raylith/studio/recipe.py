"""Recipes as the studio keeps them: the short form that a person would write, and its YAML text.

The engine stays the only judge. The short form is the complete recipe of the engine without the values that it would give
by itself, so that reading it again gives the same rock.
"""
from __future__ import annotations

import json
import math
import re
from typing import Any

from .._raylith import Rock

_PLAIN = re.compile(r"^[A-Za-z_][A-Za-z0-9_.\-]*$")
_WORDS = {"true", "false", "null", "yes", "no", "on", "off", "y", "n", "~"}
_WIDTH = 120


def _skeleton(full: dict[str, Any]) -> dict[str, Any]:
    """The least recipe that names the same minerals: what the engine adds to it is what the short form leaves out."""
    phases = []
    for phase in full["phases"]:
        if phase.get("rock") is not None:
            phases.append({key: value for key, value in phase.items() if value is not None and key != "mineral"})
        else:
            phases.append({key: phase[key] for key in ("mineral", "fraction", "habit", "size_um") if key in phase})
    out = {"version": 1, "name": full["name"], "phases": phases}
    if full.get("minerals"):
        out["minerals"] = full["minerals"]
    if "mosaic" in full:
        out["mosaic"] = {"size_um": full["mosaic"]["size_um"]}
    return out


def _without(value: Any, usual: Any) -> Any:
    """What `value` has that `usual` has not; None when nothing."""
    if isinstance(value, dict) and isinstance(usual, dict):
        out = {}
        for key, inside in value.items():
            if key not in usual:
                if inside is not None:
                    out[key] = inside
                continue
            kept = _without(inside, usual[key])
            if kept is not None:
                out[key] = kept
        return out or None
    return None if value == usual else value


def short(full: dict[str, Any]) -> dict[str, Any]:
    """The short form of a complete recipe, as `Rock.to_dict()` gives it."""
    usual = Rock.from_dict(_skeleton(full)).to_dict()
    out: dict[str, Any] = {"version": 1, "name": full["name"]}
    for group in ("mosaic", "foliation", "damage", "settings", "minerals"):
        if group == "mosaic" and "mosaic" in full:
            out["mosaic"] = {"size_um": full["mosaic"]["size_um"], **(_without(full["mosaic"], usual["mosaic"]) or {})}
            continue
        if group in ("settings", "minerals"):          # only what the recipe changed, already
            kept = full.get(group) or None
        else:
            kept = _without(full.get(group), usual.get(group)) if group in usual else full.get(group) or None
        if kept:
            out[group] = kept
    phases = []
    for phase, base in zip(full["phases"], usual["phases"]):
        if phase.get("rock") is not None:
            phases.append({key: value for key, value in phase.items() if value is not None and key != "mineral"})
            continue
        kept = {key: phase[key] for key in ("mineral", "fraction", "habit", "size_um") if key in phase}
        if kept.get("habit") == "mosaic":
            kept.pop("size_um", None)        # the mosaic takes the size of `mosaic`
        kept.update(_without({k: v for k, v in phase.items() if k not in kept and k != "size_um"}, base) or {})
        phases.append(kept)
    out["phases"] = phases
    for phase in phases:                     # shares written as the engine sums them, so that they still add up to 1
        if isinstance(phase.get("fraction"), float):
            phase["fraction"] = float(f"{phase['fraction']:.6g}")
    if phases:
        phases[-1]["fraction"] = "rest"
    return out


def _scalar(value: Any) -> str:
    if value is None:
        return "null"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, int):
        return str(value)
    if isinstance(value, float):
        if not math.isfinite(value):
            raise ValueError("a recipe holds finite numbers only")
        text = f"{value:.10g}"
        return text if any(c in text for c in ".e") else text + ".0"
    text = str(value)
    if _PLAIN.match(text) and text.lower() not in _WORDS:
        return text
    return json.dumps(text, ensure_ascii=False)


def _flow(value: Any) -> str:
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{_scalar(k)}: {_flow(v)}" for k, v in value.items()) + " }" if value else "{}"
    if isinstance(value, (list, tuple)):
        return "[" + ", ".join(_flow(v) for v in value) + "]"
    return _scalar(value)


def _block(value: dict[str, Any], indent: int) -> list[str]:
    """A mapping one key per line, each value in flow form unless it is too long."""
    pad = " " * indent
    lines = []
    for key, inside in value.items():
        flow = _flow(inside)
        if isinstance(inside, dict) and inside and len(pad) + len(str(key)) + 2 + len(flow) > _WIDTH:
            lines.append(f"{pad}{_scalar(key)}:")
            lines.extend(_block(inside, indent + 2))
        else:
            lines.append(f"{pad}{_scalar(key)}: {flow}")
    return lines


def to_yaml(recipe: dict[str, Any]) -> str:
    """YAML text of a recipe, laid out as the files of Raylith."""
    lines = []
    for key, value in recipe.items():
        if key == "phases":
            lines.append("phases:")
            for phase in value:
                flow = _flow(phase)
                if len(flow) + 4 <= _WIDTH:
                    lines.append(f"  - {flow}")
                else:
                    inner = _block(phase, 4)
                    lines.append("  - " + inner[0].lstrip())
                    lines.extend(inner[1:])
        elif isinstance(value, dict) and value and len(key) + 2 + len(_flow(value)) > _WIDTH:
            lines.append(f"{key}:")
            lines.extend(_block(value, 2))
        else:
            lines.append(f"{key}: {_flow(value)}")
    return "\n".join(lines) + "\n"
