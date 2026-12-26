"""JSON Schemas of the two kinds of files, for editors, programs and AI agents that write them. The engine stays the judge:
some limits depend on several values, and only `raylith check` knows them."""
from __future__ import annotations

from collections.abc import Sequence
from typing import Any, Literal, get_args, get_origin, get_type_hints

from . import conoscopy, measure
from ._raylith import RaylithError, _rock_schema
from .files import STORES
from .simulation import DEFAULTS, MAPS


def _drawn(about: str, kind: str = "number", **limits: Any) -> dict[str, Any]:
    """A value, or two ends between which each section draws its own."""
    value = {"type": kind, **limits}
    between = {"type": "object", "additionalProperties": False, "required": ["between"], "properties": {
        "between": {"type": "array", "items": value, "minItems": 2, "maxItems": 2}}}
    return {"description": about, "anyOf": [value, between]}


def _group(properties: dict[str, Any], about: str = "", required: tuple[str, ...] = ()) -> dict[str, Any]:
    out = {"type": "object", "additionalProperties": False, "properties": properties}
    return out | ({"description": about} if about else {}) | ({"required": list(required)} if required else {})


def _hint(kind: Any) -> dict[str, Any]:
    """Schema of an argument of a measure, from its type."""
    options = get_args(kind)
    if get_origin(kind) is Literal:
        return {"enum": list(options)}
    if get_origin(kind) is Sequence:
        return {"type": "array", "items": _hint(options[0])}
    if options:
        return {"anyOf": [_hint(option) for option in options]}
    return {"type": {int: "integer", float: "number", str: "string", bool: "boolean"}.get(kind, "null")}


def _moved(schema: Any) -> Any:
    """The schema of a rock names itself "#", which is something else inside another schema."""
    if isinstance(schema, dict):
        return {k: "#/$defs/Rock" if k == "$ref" and v == "#" else _moved(v) for k, v in schema.items()}
    return [_moved(v) for v in schema] if isinstance(schema, list) else schema


def _simulation() -> dict[str, Any]:
    rock = _moved(_rock_schema())
    kinds = rock.pop("$defs", {})
    kinds["Rock"] = {k: v for k, v in rock.items() if k != "$schema"}
    measures = {name: {"anyOf": [{"type": "null"}, _group({
        k: _hint(v) for k, v in get_type_hints(function).items() if k not in ("section", "return")})],
        "description": (function.__doc__ or "").partition("\n")[0]} for name, function in measure.MEASURES.items()}
    angle = _drawn("Turn of the stage, or a list: one image for each.")
    properties = {
        "version": {"const": 1},
        "rocks": {"type": "array", "minItems": 1, "description":
                  "Included rocks by name, recipe files (paths start from this file), or recipes written in place.",
                  "items": {"anyOf": [{"type": "string"}, {"$ref": "#/$defs/Rock"}]}},
        "count": {"type": "integer", "minimum": 0, "description": "Number of sections, going through the rocks in turn."},
        "seed": {"type": "integer", "minimum": 0, "description": "The same seed gives the same sections."},
        "vary": {"type": "number", "description": "How much each section drifts from its recipe: 0.2 for 20 %."},
        "settings": rock["properties"]["settings"],
        "cut": _group({
            "width": _drawn("Pixels.", "integer", minimum=1), "height": _drawn("Pixels.", "integer", minimum=1),
            "pixel_um": _drawn("Size of a pixel."), "thickness_um": _drawn("Of the slide, 30 as a rule."),
            "supersample": _drawn("Rays along each side of a pixel: 1 is faster, with harder edges.", "integer", minimum=1),
            "direction": {"anyOf": [{"type": "null"}, {"enum": ["front", "side"]},
                                    {"type": "array", "items": _drawn("Tilt, 0 to 180, then toward."), "minItems": 2, "maxItems": 2}],
                          "description": "Where the slide is cut: the usual face, two others of the block, or [tilt, toward] in degrees."},
        }),
        "views": {"type": "array", "minItems": 1, "description": "Images of each section, all aligned.", "items": _group({
            "mode": {"enum": ["ppl", "xpl", "rl"], "description":
                     "Plane-polarized light, crossed polars, or reflected light."},
            "stage_deg": {"anyOf": [angle, {"type": "array", "items": {"type": "number"}}]},
            "plate_nm": {"anyOf": [
                _drawn("Accessory plate: 530 for the red tint."), {"type": "null"},
                {"type": "array", "items": {"type": "number", "minimum": 0}, "minItems": 2, "maxItems": 2,
                 "description": "A wedge, from the left of the image to its right."}]},
            "analyzer_offset_deg": _drawn("0 when the polars are exactly crossed."),
            "exposure": {"anyOf": [_drawn("Brightness."), {"type": "null"}]},
            "defocus_um": _drawn("Shows relief and Becke lines."),
        }, required=("mode",))},
        "camera": _group({
            "blur_um": _drawn("Blur of the lens."), "noise": _drawn("Noise of the sensor."),
            "vignetting": _drawn("Darkening of the corners."), "contrast": _drawn("1 as it is."),
            "aperture": {"anyOf": [_drawn("Number engraved on the objective, such as 0.25 on a 10x.",
                                          minimum=0.01, maximum=0.95), {"type": "null"}]},
            "condenser": {"anyOf": [_drawn("Aperture of the light under the slide, set by its diaphragm. Without it, that of the objective.",
                                           minimum=0.01, maximum=0.95), {"type": "null"}]},
            "exposed_for": {"anyOf": [_drawn("Aperture for which the exposure was set: beyond it, the image is brighter.",
                                             minimum=0.01, maximum=0.95), {"type": "null"}]},
            "tint": {"type": "array", "items": _drawn("Red, green, blue."), "minItems": 3, "maxItems": 3},
        }),
        "conoscopy": {"anyOf": [{"type": "null"}, _group({
            "per_mineral": _drawn("Grains of each mineral, in each section.", "integer", minimum=0),
            "minerals": {"type": "array", "items": {"type": "string"}, "description":
                         "Only these; without any, all but the opaque and isotropic ones."},
            "pick": {"enum": list(conoscopy.PICKS), "description":
                     "Which grains: by chance, those with the most room, or those with an optic axis closest to the light."},
            "least_um": _drawn("Grains where a disc of this width does not fit are left out.", minimum=0),
            "least_purity": _drawn("Share of the thickness that belongs to the grain, at least.", minimum=0, maximum=1),
            "stage_deg": {"anyOf": [angle, {"type": "array", "items": {"type": "number"}}]},
            "plate_nm": {"anyOf": [_drawn("Accessory plate: 530 for the red tint."), {"type": "null"}]},
            "aperture": _drawn("Of the objective, seen at the edge of the disc.", exclusiveMinimum=0, maximum=1),
            "size_px": _drawn("Side of the image.", "integer", minimum=1, maximum=8192),
            "exposure": {"anyOf": [_drawn("Brightness."), {"type": "null"}]},
            "camera": {"type": "boolean", "description": "Taken by the camera of the simulation, with noise, blur and dust. Ideal otherwise."},
        })], "description": "Interference figures of some grains, with their optic class, sign, 2V and axes in the manifest."},
        "output": _group({
            "format": {"enum": list(STORES)}, "image": {"enum": ["jpg", "png", "tif"]}, "bits": {"enum": [8, 16]},
            "quality": {"type": "integer", "minimum": 1, "maximum": 100, "description": "Of the jpg images."},
            "maps": {"type": "array", "items": {"enum": list(MAPS)}, "description": "Exact maps, aligned with the images."},
            "color": {"anyOf": [{"type": "boolean"}, {"type": "object", "additionalProperties": {"type": "string", "pattern": "^#[0-9a-fA-F]{6}$"}}],
                      "description": "These maps in colours too, with a legend, to look at them; names and colours change some. Format folder only."},
            "stats": {"type": "boolean", "description": "A summary, and one table of grains for each section."},
            "table": {"enum": ["csv", "parquet"]},
            "coco": {"type": "boolean", "description": "Instances for object detection. Needs the maps mineral and grain."},
            "coco_least_px": {"type": "integer", "minimum": 1, "description": "Smaller grains are left out of it."},
            "labels": {"type": "object", "additionalProperties": {"type": "integer", "minimum": 0, "maximum": 255},
                       "description": "Code of each mineral in the map. By default, numbered from 1 by name."},
            "measures": _group(measures, "Measures written in the manifest, with their options."),
        }),
    }
    for name, value in conoscopy.OPTIONS.items():
        properties["conoscopy"]["anyOf"][1]["properties"][name]["default"] = value
    for name, value in DEFAULTS.items():
        if isinstance(value, dict) and value:
            for inside, usual in value.items():
                properties[name]["properties"][inside]["default"] = usual
        elif name != "rocks":
            properties[name]["default"] = value
    return {"$schema": "https://json-schema.org/draft/2020-12/schema", "title": "Raylith simulation",
            **_group(properties, required=("rocks",)), "$defs": kinds}


def schema(kind: Literal["rock", "simulation"] = "rock") -> dict[str, Any]:
    """JSON Schema of a rock recipe or of a simulation file, as a dict."""
    if kind == "rock":
        return {**_rock_schema(), "title": "Raylith rock"}
    if kind == "simulation":
        return _simulation()
    raise RaylithError(f"kind must be 'rock' or 'simulation', got {kind!r}")
