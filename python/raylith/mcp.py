"""Server for AI applications, by the Model Context Protocol. It runs on the user's machine and needs no network.

`raylith mcp` starts it; the application does so by itself once told the command."""
from __future__ import annotations

import inspect
import io
import json
import re
import threading
from collections import OrderedDict
from collections.abc import Callable
from pathlib import Path
from typing import Any, Literal

import numpy as np
from PIL import Image

from . import measure as measures_
from ._raylith import (
    Camera,
    Catalog,
    RaylithError,
    _read_text,
    Rock,
    ThinSection,
    __version__,
    _dump,
    _parse,
    _source,
    minerals,
    rocks,
    settings,
)
from .files import NUMBERED, map_kind, ranks, save_image, save_map, save_table
from .problems import located
from .simulation import MAPS, Simulation
from .skill import TOPICS, skill_text
from .scanner import save_scan
from .solid import _colors, save_solid
from .volume import save_volume

ABOUT = """Raylith makes artificial thin sections of rocks: images as in a petrographic microscope, with the exact mineral, \
grain and orientation of every pixel. Call `guide` first if you have not read the skill 'raylith'. Then: `library` to choose \
an included rock, `render` to try it small and look at it, `measure` for numbers, `simulate` for many sections. The images are \
simulated: always say so."""

#: Sections kept, so that a measure after an image does not cut again.
KEPT = 4


class Tools:
    """What the agent can do. Each method is a tool; its text is what the agent reads."""

    def __init__(self, folder: str | Path, *, most_pixels: int = 4_000_000, seconds: float = 45, preview_px: int = 900):
        self.folder = Path(folder).resolve()
        self.most_pixels, self.seconds, self.preview_px = most_pixels, seconds, preview_px
        self._sections: OrderedDict[str, ThinSection] = OrderedDict()
        self._lock = threading.Lock()

    # ---- helpers

    def _inside(self, name: str) -> Path:
        path = (self.folder / name).resolve()
        if not path.is_relative_to(self.folder):
            raise RaylithError(f"'{name}' is outside of the folder of this server, {self.folder}")
        return path

    def _rock(self, rock: str, changes: dict[str, Any] | None = None) -> Rock:
        if "\n" in rock or ":" in rock:
            found = Rock.from_yaml(rock)
        elif Path(rock).suffix in (".yml", ".yaml", ".json"):
            found = Rock.open(self._inside(rock))
        else:
            found = Rock(rock)
        return found.replace(**changes) if changes else found

    def _write_recipe(self, base: str, text: str) -> Path:
        """Writes the recipe beside the images, under another name rather than over a file that says something else."""
        path, k = self._inside(f"{base}.yml"), 1
        while path.exists() and path.read_text(encoding="utf-8", errors="replace") != text:
            k += 1
            path = self._inside(f"{base}_{k}.yml")
        path.write_text(text, encoding="utf-8")
        return path

    def _cut(self, rock: Rock, width: int, height: int, pixel_um: float, seed: int, thickness_um: float,
             supersample: int, direction: str | list[float] | None) -> ThinSection:
        if width * height > self.most_pixels:
            raise RaylithError(f"{width} x {height} is more than the {self.most_pixels} pixels allowed here: cut smaller, "
                               "or ask the user to start the server with a higher --most-pixels")
        cut: dict[str, Any] = {"width": width, "height": height, "pixel_um": pixel_um, "seed": seed, "thickness_um": thickness_um,
               "supersample": supersample, "direction": direction}
        key = rock.to_yaml() + json.dumps(cut)
        if key not in self._sections:
            self._sections[key] = rock.cut(**cut)
            while len(self._sections) > KEPT:
                self._sections.popitem(last=False)
        self._sections.move_to_end(key)
        return self._sections[key]

    def _shown(self, image: np.ndarray, smooth: bool = True) -> bytes:
        picture = Image.fromarray(image)
        if max(picture.size) > self.preview_px:
            scale = self.preview_px / max(picture.size)
            size = (max(1, round(picture.width * scale)), max(1, round(picture.height * scale)))
            picture = picture.resize(size, Image.Resampling.LANCZOS if smooth else Image.Resampling.NEAREST)
        data = io.BytesIO()
        picture.save(data, "JPEG", quality=88)
        return data.getvalue()

    def _name(self, path: Path) -> str:
        return path.relative_to(self.folder).as_posix()

    # ---- tools

    def guide(self, topic: Literal["raylith", "recipe", "simulation"] = "raylith") -> str:
        """How to use Raylith well. `raylith`: which rock to choose, the way of working, sizes and traps; read it first.
        `recipe`: every field of a rock recipe. `simulation`: every field of a simulation file."""
        if topic not in TOPICS:
            raise RaylithError(f"topic must be one of {', '.join(TOPICS)}")
        return skill_text(topic)

    def library(self, kind: Literal["rocks", "minerals", "settings", "maps", "measures"], name: str | None = None) -> str:
        """What Raylith holds. Without `name`, a list. With it: the recipe of a rock (a good start for your own), the entry of
        a mineral, a group of settings of the engine with their meanings and limits, or the explanation of a measure."""
        known: dict[str, Callable[[], list[str]]] = {
            "rocks": rocks, "minerals": minerals, "settings": lambda: list(settings()), "maps": lambda: list(MAPS),
            "measures": lambda: list(measures_.MEASURES)}
        if kind not in known:
            raise RaylithError(f"kind must be one of {', '.join(known)}")
        names = known[kind]()
        if name is None:
            if kind == "settings":
                return "\n".join(f"{g}: {items.get('about', '')}" for g, items in settings().items())
            if kind == "rocks":
                # The first lines of a recipe tell what the rock is.
                return "\n".join(f"{n}: {_first_words(_source(n) or '')}" for n in names)
            if kind == "measures":
                return "\n".join(f"{n}: {(f.__doc__ or '').partition(chr(10))[0]}" for n, f in measures_.MEASURES.items())
            return ", ".join(names)
        if name not in names:
            raise RaylithError(f"no '{name}' among the {kind}: {', '.join(names)}")
        if kind == "rocks":
            return _source(name) or ""
        if kind == "minerals":
            return _dump({name: Catalog().entry(name)})
        if kind == "settings":
            return _dump({name: settings()[name]})
        if kind == "measures":
            f = measures_.MEASURES[name]
            return f"{name}{inspect.signature(f)}\n\n{inspect.getdoc(f)}"
        return inspect.getdoc(getattr(ThinSection, f"{name}_map")) or ""

    def check(self, text: str) -> str:
        """Checks a rock recipe or a simulation, written in YAML or JSON, without computing images. Tells every mistake,
        with its line and often what to write instead."""
        data = _parse(text)
        if isinstance(data, dict) and "rocks" in data:
            return f"Valid: {self._simulation(data, text)}"
        return f"Valid: {Rock.from_yaml(text)}"

    def render(
        self,
        rock: str,
        changes: dict[str, Any] | None = None,
        modes: list[Literal["ppl", "xpl", "rl"]] | None = None,
        stage_deg: list[float] | None = None,
        maps: list[str] | None = None,
        width: int = 400,
        height: int = 400,
        pixel_um: float = 5.0,
        seed: int = 0,
        thickness_um: float = 30.0,
        supersample: int = 1,
        direction: str | list[float] | None = None,
        plate_nm: float | None = None,
        name: str | None = None,
    ) -> list[Any]:
        """Cuts a rock and shows it. Gives the images, writes them in the folder at full size, and tells the shares of the
        minerals.

        `rock`: an included name, a recipe in YAML, or a recipe file of the folder. `changes`: what differs, such as
        {"damage": {"weathering": 1}} or {"settings": {"light": {"lamp": "halogen"}}}; `phases` are replaced as a whole.
        `modes`: "ppl" plane-polarized light, "xpl" crossed polars, "rl" reflected light for ores; ppl and xpl by default, [] for none.
        `stage_deg`: turns of the stage, one image each. `maps`: exact maps to write too, such as "mineral" and "grain" (see
        `library`); mineral and grain are also shown in colours. The field is `width` x `pixel_um`; `seed` gives another sample; `supersample` 2 is
        softer and slower, for the final images. `direction`: "front" or "side" cuts another face of the rock, or [tilt, toward] in
        degrees; a foliation lies flat in "front". `plate_nm`: 530 for the red plate. `name` of the files, that of the rock
        by default."""
        recipe = self._rock(rock, changes)
        for asked in maps or []:
            if asked not in MAPS:
                raise RaylithError(f"unknown map '{asked}': choose among {', '.join(MAPS)}")
        base = _file_name(name or recipe.name)
        section = self._cut(recipe, width, height, pixel_um, seed, thickness_um, supersample, direction)
        self.folder.mkdir(parents=True, exist_ok=True)
        shown: list[Any] = []
        files = []
        lights: list[Literal["ppl", "xpl", "rl"]] = ["ppl", "xpl"] if modes is None else modes
        for mode in lights:
            for angle in stage_deg or [0.0]:
                image = section.image(mode, angle, plate_nm=plate_nm, camera=Camera(seed=seed))
                path = self._inside(f"{base}_{mode}_{angle:g}.png")
                save_image(path, image)
                files.append(self._name(path))
                shown.append(self._shown(image))
        legend = {}
        for asked in maps or []:
            values = getattr(section, f"{asked}_map")()
            if asked == "mineral":
                names = section.minerals
                colors = _colors(names, {"pore": "#ffffff", "air": "#ffffff"})
                legend = {str(k): f"{mineral}, {colors[k]}" for k, mineral in enumerate(names)}
                table = np.array([[int(c[i:i + 2], 16) for i in (1, 3, 5)] for c in colors], np.uint8)
                shown.append(self._shown(table[values], smooth=False))
            if asked in NUMBERED:
                values = ranks(values)
                if asked != "mineral":
                    table = np.random.default_rng(0).integers(60, 235, (int(values.max()) + 1, 3)).astype(np.uint8)
                    table[0] = 255
                    shown.append(self._shown(table[values], smooth=False))
            path = self._inside(f"{base}_{asked}.{map_kind(asked)}")
            save_map(path, asked, values)
            files.append(self._name(path))
        path = self._write_recipe(base, recipe.to_yaml())
        stats = section.stats()
        told = {
            "folder": str(self.folder), "files": files, "recipe": self._name(path),
            "field_um": [width * pixel_um, height * pixel_um], "seed": seed,
            "shares": {n: round(m["share"], 4) for n, m in stats["minerals"].items()},
            "grains": stats["all"]["grains"], "whole_grains": stats["all"]["whole"],
            "simulated": True,
        }
        if legend:
            told["mineral_codes"] = legend
        return [json.dumps(told), *shown]

    def measure(
        self,
        rock: str,
        changes: dict[str, Any] | None = None,
        measures: dict[str, dict[str, Any] | None] | None = None,
        width: int = 600,
        height: int = 600,
        pixel_um: float = 5.0,
        seed: int = 0,
        thickness_um: float = 30.0,
        supersample: int = 1,
        direction: str | list[float] | None = None,
        real: bool = False,
        table: str | None = None,
    ) -> str:
        """Measures a section: the same arguments as in `render` give the same section.

        Without `measures`, the summary: shares, sizes, sorting, fabric, layering, lattice, contacts. With it, only those named,
        with their options: {"point_count": {"points": 500}, "junctions": {}}; `library` lists and explains them. `real` adds
        the true sizes in three dimensions. `table`: name of a CSV file of the folder for one row per grain."""
        for asked, options in (measures or {}).items():
            measures_.check(asked, options, "measures")
        section = self._cut(self._rock(rock, changes), width, height, pixel_um, seed, thickness_um, supersample, direction)
        out: dict[str, Any] = {asked: measures_.run(section, asked, options) for asked, options in (measures or {}).items()}
        if not measures:
            out["stats"] = section.stats()
        if real:
            out["true_stats"] = section.true_stats()
        if table:
            grains = section.grains()
            grains["grain"] = ranks(grains["grain"])
            path = self._inside(table if table.endswith(".csv") else f"{table}.csv")
            path.parent.mkdir(parents=True, exist_ok=True)
            save_table(path, grains)
            out["table"] = str(path)
        return json.dumps(_short(out))

    def simulate(self, simulation: str, out: str, count: int | None = None) -> str:
        """Makes many sections with their maps, for a training set, in the sub-folder `out`.

        `simulation`: YAML text, or a file of the folder; `guide("simulation")` explains it. `count` replaces its number of sections:
        try 2 first and look at the images. A call works for a limited time and tells how many are done: call again with
        the same arguments to go on, until `finished` is true."""
        if "\n" in simulation or ":" in simulation:
            text = simulation
        else:
            text = _read_text(self._inside(simulation))
        data = _parse(text)
        if count is not None and isinstance(data, dict):
            data = {**data, "count": count}
        whole = self._simulation(data, text)
        place = self._inside(out)
        if place == self.folder:
            raise RaylithError("out must name a sub-folder")
        reached = whole.run(place, seconds=self.seconds)
        finished = reached == len(whole)
        told: dict[str, Any] = {"folder": str(place), "done": reached, "count": len(whole), "finished": finished}
        told["next"] = ("Look at some images before using them." if finished
                        else "Call simulate again with the same arguments to go on.")
        return json.dumps(told)

    def export_3d(
        self,
        rock: str,
        changes: dict[str, Any] | None = None,
        format: Literal["html", "glb", "vtp", "npz", "tif", "vti"] = "html",
        width: int = 300,
        height: int = 300,
        pixel_um: float = 8.0,
        seed: int = 0,
        points: int = 128,
        name: str | None = None,
        scanner: bool = False,
    ) -> str:
        """Writes the rock around the slide in three dimensions: "html" is a page to open in a browser, "glb" is for Blender and
        most 3D software, "vtp" for ParaView. In small cubes, as a scanner gives it: "npz" for Python, "tif" for Fiji (the minerals),
        "vti" for ParaView. `points` are counted along the longest side.
        With `scanner`, "npz" and "tif" hold grey images as those of an X-ray scanner (micro-CT); the "npz" keeps the truth beside."""
        if scanner and format not in ("npz", "tif"):
            raise RaylithError("with scanner, format must be 'npz' or 'tif'")
        if format not in ("html", "glb", "vtp", "npz", "tif", "vti"):
            raise RaylithError("format must be 'html', 'glb', 'vtp', 'npz', 'tif' or 'vti'")
        if format in ("npz", "tif", "vti") and not 8 <= points <= 512:
            raise RaylithError(f"points must be between 8 and 512, got {points}")
        recipe = self._rock(rock, changes)
        section = self._cut(recipe, width, height, pixel_um, seed, 30.0, 1, None)
        cubes = format in ("npz", "tif", "vti")
        path = self._inside(f"{_file_name(name or recipe.name)}_{'scan' if scanner else 'volume' if cubes else 'solid'}.{format}")
        path.parent.mkdir(parents=True, exist_ok=True)
        if scanner:
            grey = save_scan(path, section, step_um=max(width, height) * pixel_um / points, seed=seed)
            return json.dumps({"file": str(path), "attenuation_per_cm": _short(grey["attenuation_per_cm"]), "step_um": grey["step_um"]})
        if cubes:
            volume = save_volume(path, section, step_um=max(width, height) * pixel_um / points)
            return json.dumps({"file": str(path), "minerals": dict(enumerate(volume["minerals"])), "step_um": volume["step_um"]})
        save_solid(path, section, points=points)
        return json.dumps({"file": str(path)})

    def _simulation(self, data: Any, text: str) -> Simulation:
        if isinstance(data, dict):
            for source in data["rocks"] if isinstance(data.get("rocks"), list) else []:
                if isinstance(source, str) and Path(source).suffix:
                    self._inside(source)
        try:
            whole = Simulation(data, self.folder)
        except RaylithError as e:
            raise located(e, text) from None
        cut = whole.data["cut"]
        sides = [v["between"][1] if isinstance(v, dict) else v for v in (cut["width"], cut["height"])]
        if sides[0] * sides[1] > self.most_pixels:
            raise RaylithError(f"cut: {sides[0]} x {sides[1]} is more than the {self.most_pixels} pixels allowed here")
        return whole


def _file_name(name: str) -> str:
    return re.sub(r"[^\w.-]+", "_", name).strip("._") or "rock"


def _first_words(recipe: str) -> str:
    about = " ".join(line[1:].strip() for line in recipe.splitlines() if line.startswith("#"))
    if about and not about.startswith("Textures"):
        return about.split(". ")[0].rstrip(".")
    phases = _parse(recipe)["phases"]
    return "made of " + ", ".join(dict.fromkeys(p.get("mineral") or "fragments" for p in phases))


def _short(value: Any) -> Any:
    """Numbers with four digits: enough to read, and fewer words for the agent."""
    if isinstance(value, float):
        return float(f"{value:.4g}")
    if isinstance(value, dict):
        return {k: _short(v) for k, v in value.items()}
    return [_short(v) for v in value] if isinstance(value, list) else value


#: Tools offered, and whether each one only reads.
TOOLS = {"guide": True, "library": True, "check": True, "render": False, "measure": False, "simulate": False,
         "export_3d": False}


def server(tools: Tools) -> Any:
    try:
        from mcp.server.mcpserver import Image as Shown
        from mcp.server.mcpserver import MCPServer
        from mcp.server.mcpserver.exceptions import ToolError
        from mcp.types import ToolAnnotations
    except ImportError:
        raise RaylithError("the server needs the package mcp, version 2 or later: pip install 'raylith[mcp]'") from None

    app = MCPServer("raylith", title="Raylith", instructions=ABOUT, version=__version__, log_level="WARNING")

    def offered(name: str) -> Callable[..., Any]:
        method = getattr(tools, name)

        def call(*args: Any, **values: Any) -> Any:
            # One at a time: each already uses all the processor cores.
            with tools._lock:
                try:
                    out = method(*args, **values)
                except (RaylithError, OSError) as e:
                    raise ToolError(str(e)) from None
            if isinstance(out, list):
                return [Shown(data=v, format="jpeg") if isinstance(v, bytes) else v for v in out]
            return out

        call.__name__, call.__doc__ = name, inspect.getdoc(method)
        call.__signature__ = inspect.signature(method, eval_str=True)  # type: ignore[attr-defined]
        call.__annotations__ = {k: p.annotation for k, p in call.__signature__.parameters.items()}  # type: ignore[attr-defined]
        return call

    for name, only_reads in TOOLS.items():
        app.tool(annotations=ToolAnnotations(read_only_hint=only_reads, destructive_hint=False, open_world_hint=False),
                 structured_output=False)(offered(name))
    return app


def serve(folder: str | Path = "raylith", **limits: Any) -> None:
    server(Tools(folder, **limits)).run()
