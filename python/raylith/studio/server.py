"""The small server of the studio: it serves the pages and calls the engine, on this computer only.

Safety: it listens on 127.0.0.1 alone; it answers only requests addressed to that address and its port (another site cannot
reach it through a name of its own); the engine answers only the page that holds the key given when the studio opened,
sent in a header that other sites cannot set without the browser asking first; and it writes in the chosen folder only.
"""
from __future__ import annotations

import base64
import hashlib
import io
import json
import re
import secrets
import threading
import time
import unicodedata
import webbrowser
from dataclasses import dataclass, field
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from importlib import resources
from pathlib import Path
from typing import Any
from urllib.parse import parse_qs, urlparse

import numpy as np
from PIL import Image

from .. import __version__
from .._raylith import Catalog, RaylithError, Rock, _Meter, minerals, rocks
from ..simulation import Simulation
from .recipe import short, to_yaml

PAGE = resources.files("raylith.studio").joinpath("page")
GALLERY = resources.files("raylith.studio").joinpath("rocks")
#: Families of the rocks in the gallery, in the order of the page.
FAMILIES = {
    "plutonic": ["granite", "sound_granite", "granodiorite", "diorite", "syenite", "gabbro", "charnockite", "dunite"],
    "volcanic": ["basalt", "tholeiitic_basalt", "andesite", "trachyte", "rhyolite"],
    "metamorphic": ["quartzite", "marble", "mica_schist", "muscovite_schist", "gneiss", "amphibolite", "quartz_mylonite",
                    "foliated_gabbro"],
    "sedimentary": ["sandstone", "quartz_sandstone", "arkose", "lithic_sandstone", "siltstone", "limestone",
                    "oolitic_limestone", "sand"],
    "ore": ["sulfide_ore"],
}
TYPES = {".html": "text/html; charset=utf-8", ".js": "text/javascript; charset=utf-8", ".css": "text/css; charset=utf-8",
         ".json": "application/json; charset=utf-8", ".svg": "image/svg+xml", ".jpg": "image/jpeg", ".png": "image/png",
         ".woff2": "font/woff2"}
NAME = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_\-]{0,63}$")
MOST_BODY = 2_000_000
MOST_PIXELS = 1600 * 1000
IMAGE_NAMES = {"fr": {"ppl": "lpna", "xpl": "lpa"}, "en": {"ppl": "ppl", "xpl": "xpl"}}


class Refused(Exception):
    """A request that the studio does not serve, with its HTTP status."""

    def __init__(self, status: int, reason: str):
        super().__init__(reason)
        self.status = status


@dataclass
class Studio:
    """What the server keeps between two requests."""

    folder: Path
    key: str = field(default_factory=lambda: secrets.token_urlsafe(24))
    engine: threading.Lock = field(default_factory=threading.Lock)
    latest: int = 0
    section: Any = None
    cuts: dict[str, tuple[str, Any]] = field(default_factory=dict)
    meter: Any = None
    meter_job: int = 0
    drawing: str = ""
    quality: str = ""
    draw_seconds: dict[str, float] = field(default_factory=dict)
    thumbs: dict[str, bytes] = field(default_factory=dict)
    series: dict[str, Any] = field(default_factory=dict)

    # The rocks offered: those of the engine, the gallery of the studio, then the recipes of the folder.
    def recipe_of(self, name: str) -> Rock:
        if not NAME.match(name):
            raise Refused(400, "bad name")
        if name in rocks():
            return Rock(name)
        shipped = GALLERY.joinpath(f"{name}.yml")
        if shipped.is_file():
            return Rock.from_yaml(shipped.read_text(encoding="utf-8"))
        own = self.folder / f"{name}.yml"
        if own.is_file():
            return Rock.open(own)
        raise Refused(404, "unknown rock")

    def gallery(self) -> list[dict[str, str]]:
        known = set(rocks()) | {p.name[:-4] for p in GALLERY.iterdir() if p.name.endswith(".yml")}
        out = [{"name": n, "family": family} for family, names in FAMILIES.items() for n in names if n in known]
        placed = {r["name"] for r in out}
        out += [{"name": n, "family": "other"} for n in sorted(known - placed)]
        return out

    def recents(self) -> list[dict[str, Any]]:
        files = sorted(self.folder.glob("*.yml"), key=lambda p: p.stat().st_mtime, reverse=True)[:8]
        return [{"name": p.stem, "saved": p.stat().st_mtime,
                 "thumb": any((self.folder / f"{p.stem}_{n}.png").is_file() for n in ("lpa", "xpl"))} for p in files]


def _png(array: np.ndarray) -> str:
    buffer = io.BytesIO()
    Image.fromarray(array).save(buffer, format="PNG", compress_level=1)
    return "data:image/png;base64," + base64.b64encode(buffer.getvalue()).decode()


def _problems(error: RaylithError) -> list[dict[str, Any]]:
    found = getattr(error, "problems", None) or []
    out = [{k: (v if isinstance(v, (str, int, float, bool, type(None))) else str(v)) for k, v in p.items()} for p in found]
    return out or [{"place": None, "reason": str(error), "given": None, "hint": None}]


def _number(data: dict[str, Any], key: str, low: float, high: float, usual: float) -> float:
    value = data.get(key, usual)
    if not isinstance(value, (int, float)) or isinstance(value, bool) or not low <= value <= high:
        raise Refused(400, f"{key} must be between {low} and {high}")
    return float(value)


def _views(section: Any, stage: float) -> dict[str, str]:
    return {"ppl": _png(section.image("ppl", stage_deg=stage)), "xpl": _png(section.image("xpl", stage_deg=stage))}


#: The two images that the page shows while one sets a rock: a coarse preview first, then the working image, one ray per
#: pixel. Full quality, as the terminal and the Series compute it, is kept for saving.
QUALITIES = {"preview": 1, "work": 1}
FULL = 2
NEVER = 2**62    # the number of a calculation that no request stops: saving


def _cut(studio: Studio, rock: Rock, job: int, **cut: Any) -> Any:
    """A cut that a newer request stops at once: the engine is told to give up, and the lock is free again."""
    meter = _Meter()
    studio.meter, studio.meter_job = meter, job
    meter.watch(True)
    try:
        return rock.cut(**cut)
    finally:
        meter.watch(False)
        studio.meter = None


def render(studio: Studio, data: dict[str, Any]) -> dict[str, Any]:
    """Cuts the rock and returns its two views, the minerals under each pixel and the YAML. A newer request wins: the
    calculation that it makes useless stops at once."""
    job = data.get("job")
    if not isinstance(job, int):
        raise Refused(400, "job must be a number")
    studio.latest = max(studio.latest, job)
    if studio.meter is not None and studio.meter_job < job:
        studio.meter.cancel()
    recipe = data.get("recipe")
    if not isinstance(recipe, dict):
        raise Refused(400, "recipe must be an object")
    width = int(_number(data, "width", 16, 1600, 640))
    height = int(_number(data, "height", 16, 1000, 400))
    if width * height > MOST_PIXELS:
        raise Refused(400, "image too large")
    pixel = _number(data, "pixel_um", 0.5, 50, 4)
    seed = int(_number(data, "seed", 0, 2**31, 1))
    stage = _number(data, "stage_deg", -720, 720, 0)
    quality = data.get("quality", "work")
    if quality not in QUALITIES:
        raise Refused(400, "quality must be preview or work")
    try:
        rock = Rock.from_dict(recipe)
    except RaylithError as error:
        return {"job": job, "problems": _problems(error)}
    text = to_yaml(recipe)
    with studio.engine:
        if job < studio.latest:
            return {"job": job, "stale": True}
        # The stage and the choice of what is shown do not change the cut: only these do.
        key = hashlib.sha256(json.dumps([recipe, width, height, pixel, seed], sort_keys=True).encode()).hexdigest()
        started = time.perf_counter()
        kept = studio.cuts.get(quality)
        if not kept or kept[0] != key:
            studio.quality = quality
            try:
                section = _cut(studio, rock, job, width=width, height=height, pixel_um=pixel, seed=seed,
                               supersample=QUALITIES[quality])
            except RaylithError as error:
                studio.cuts.pop(quality, None)
                return {"job": job, "problems": _problems(error)}
            except BaseException as error:      # stopped by a newer request: the engine unwinds
                if type(error).__name__ != "PanicException" or studio.latest <= job:
                    raise
                return {"job": job, "stale": True}
            studio.cuts[quality] = (key, section)
        section = studio.cuts[quality][1]
        studio.section = section
        studio.drawing, drawn = "images", time.perf_counter()
        studio.quality = quality
        try:
            out: dict[str, Any] = {"job": job, "quality": quality, "width": width, "height": height, "yaml": text,
                                   **_views(section, stage)}
            out["minerals"] = list(section.minerals)
            out["map"] = base64.b64encode(np.ascontiguousarray(section.mineral_map(), dtype=np.uint8).tobytes()).decode()
        finally:
            studio.drawing = ""
        studio.draw_seconds[quality] = time.perf_counter() - drawn
        out["seconds"] = round(time.perf_counter() - started, 2)
    return out


def _left(seconds: float, done: int, total: int) -> float | None:
    """Seconds left in a step, from how fast it has gone so far: nothing until that is measured well enough."""
    if total <= 0 or done <= 0 or done >= total or seconds < 0.3 or done / total < 0.1:
        return None
    return seconds * (total - done) / done


def progress(studio: Studio) -> dict[str, Any]:
    """The step under way, as the engine counts it, and the seconds left when they can be measured."""
    meter = studio.meter
    running = meter.read()[1] if meter is not None else None
    if running:
        name, seconds, done, total = running
        left = _left(seconds, done, total)
        # The slide is the last step of the cut; then come the two images, as long as the last time.
        if left is not None and name == "slide":
            left += max(studio.draw_seconds.values(), default=0.0)
        return {"step": name, "done": done, "total": total, "left": None if left is None else round(left, 1),
                "quality": studio.quality}
    if studio.drawing:
        return {"step": studio.drawing, "done": 0, "total": 0, "left": None, "quality": studio.quality}
    return {}


def turn(studio: Studio, data: dict[str, Any]) -> dict[str, Any]:
    """The same section, the stage turned: no new cut. While the stage is dragged, the preview turns."""
    stage = _number(data, "stage_deg", -720, 720, 0)
    quality = data.get("quality", "work")
    with studio.engine:
        kept = studio.cuts.get(quality) or studio.cuts.get("work")
        if not kept:
            raise Refused(409, "nothing cut yet")
        studio.drawing, studio.quality = "turn", quality
        try:
            return {"stage_deg": stage, "quality": quality, **_views(kept[1], stage)}
        finally:
            studio.drawing = ""


def save(studio: Studio, data: dict[str, Any]) -> dict[str, Any]:
    """Writes the recipe and its two views, cut again at full quality as the terminal does, in the folder of the studio."""
    name = data.get("name")
    recipe = data.get("recipe")
    if not isinstance(name, str) or not NAME.match(name) or not isinstance(recipe, dict):
        raise Refused(400, "bad name")
    if name in rocks() or GALLERY.joinpath(f"{name}.yml").is_file():
        raise Refused(409, "taken by a shipped rock")
    try:
        rock = Rock.from_dict(recipe)
    except RaylithError as error:
        return {"problems": _problems(error)}
    folder = studio.folder.resolve()
    target = (folder / f"{name}.yml").resolve()
    if target.parent != folder:
        raise Refused(400, "outside the folder")
    language = str(data.get("language")) if data.get("language") in IMAGE_NAMES else "en"
    stage = _number(data, "stage_deg", -720, 720, 0)
    width = int(_number(data, "width", 16, 4000, 640))
    height = int(_number(data, "height", 16, 4000, 400))
    pixel = _number(data, "pixel_um", 0.5, 50, 4)
    seed = int(_number(data, "seed", 0, 2**31, 1))
    target.write_text(to_yaml(recipe), encoding="utf-8")
    written = [target.name]
    with studio.engine:
        studio.quality = "full"     # followed on the page; never stopped by a newer setting
        section = _cut(studio, rock, NEVER, width=width, height=height, pixel_um=pixel, seed=seed, supersample=FULL)
        words = IMAGE_NAMES[language]
        for image, view in ((folder / f"{name}_{words['ppl']}.png", section.image("ppl", stage_deg=stage)),
                            (folder / f"{name}_{words['xpl']}.png", section.image("xpl", stage_deg=stage))):
            Image.fromarray(view).save(image)
            written.append(image.name)
    return {"written": written, "folder": str(folder)}


def save_image(studio: Studio, data: dict[str, Any]) -> dict[str, Any]:
    """Writes only the two views, at full quality, under a name that is free: no recipe."""
    recipe = data.get("recipe")
    if not isinstance(recipe, dict):
        raise Refused(400, "recipe must be an object")
    base = re.sub(r"[^A-Za-z0-9_-]", "_", str(data.get("name") or "rock"))[:48] or "rock"
    try:
        rock = Rock.from_dict(recipe)
    except RaylithError as error:
        return {"problems": _problems(error)}
    folder = studio.folder.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    words = IMAGE_NAMES[str(data.get("language")) if data.get("language") in IMAGE_NAMES else "en"]
    stage = _number(data, "stage_deg", -720, 720, 0)
    width = int(_number(data, "width", 16, 4000, 640))
    height = int(_number(data, "height", 16, 4000, 400))
    pixel = _number(data, "pixel_um", 0.5, 50, 4)
    seed = int(_number(data, "seed", 0, 2**31, 1))
    number = 1
    while True:
        stem = base if number == 1 else f"{base}_{number}"
        names = [f"{stem}_{words['ppl']}.png", f"{stem}_{words['xpl']}.png"]
        if not any((folder / n).exists() for n in names):
            break
        number += 1
    with studio.engine:
        studio.quality = "full"     # followed on the page; never stopped by a newer setting
        section = _cut(studio, rock, NEVER, width=width, height=height, pixel_um=pixel, seed=seed, supersample=FULL)
        for name, mode in zip(names, ("ppl", "xpl")):
            Image.fromarray(section.image("ppl" if mode == "ppl" else "xpl", stage_deg=stage)).save(folder / name)
    return {"written": names, "folder": str(folder)}


def thumb(studio: Studio, name: str, own: bool) -> bytes:
    """A small view in crossed polars, for the gallery and the recent recipes."""
    if own:
        for word in ("lpa", "xpl"):
            path = studio.folder / f"{name}_{word}.png"
            if NAME.match(name) and path.is_file():
                image = Image.open(path).convert("RGB")
                image.thumbnail((224, 140))
                buffer = io.BytesIO()
                image.save(buffer, format="JPEG", quality=82)
                return buffer.getvalue()
        raise Refused(404, "no image")
    if name not in studio.thumbs:
        rock = studio.recipe_of(name)
        with studio.engine:
            section = rock.cut(224, 140, pixel_um=12, seed=1, supersample=1)
            buffer = io.BytesIO()
            Image.fromarray(section.image("xpl", stage_deg=20)).save(buffer, format="JPEG", quality=82)
        studio.thumbs[name] = buffer.getvalue()
    return studio.thumbs[name]


class Stopped(Exception):
    """Asked from the page: the series stops after the section under way."""


def _simulation(studio: Studio, data: dict[str, Any]) -> tuple[str, Simulation]:
    """The simulation that the page describes, its rocks written in place when the engine does not ship them."""
    name, wanted = data.get("name"), data.get("simulation")
    if not isinstance(name, str) or not NAME.match(name) or not isinstance(wanted, dict):
        raise Refused(400, "bad series")
    rocks_in = wanted.get("rocks")
    if not isinstance(rocks_in, list) or not 1 <= len(rocks_in) <= 200:
        raise Refused(400, "rocks must be a list")
    placed: list[Any] = []
    for rock in rocks_in:
        if isinstance(rock, str):
            placed.append(rock if rock in rocks() else short(studio.recipe_of(rock).to_dict()))
        elif isinstance(rock, dict):
            placed.append(rock)
        else:
            raise Refused(400, "a rock is a name or a recipe")
    count = wanted.get("count", len(placed))
    if not isinstance(count, int) or not 1 <= count <= 20000:
        raise Refused(400, "count")
    return name, Simulation({**wanted, "rocks": placed}, folder=studio.folder)


def series_yaml(studio: Studio, data: dict[str, Any]) -> dict[str, Any]:
    try:
        name, simulation = _simulation(studio, data)
    except RaylithError as error:
        return {"problems": _problems(error)}
    return {"yaml": simulation.to_yaml(), "folder": str(studio.folder / name)}


def series_start(studio: Studio, data: dict[str, Any]) -> dict[str, Any]:
    """Starts the series in a thread of its own: the Rock screen stays free."""
    if studio.series.get("running"):
        raise Refused(409, "a series is running")
    try:
        name, simulation = _simulation(studio, data)
    except RaylithError as error:
        return {"problems": _problems(error)}
    out = (studio.folder / name).resolve()
    if out.parent != studio.folder.resolve():
        raise Refused(400, "outside the folder")
    stop = threading.Event()
    state = {"running": True, "name": name, "done": 0, "total": len(simulation), "error": None, "stopped": False,
             "folder": str(out), "stop": stop}

    started: list[float] = []

    def told(done: int, total: int) -> None:
        state["done"] = done
        now = time.monotonic()
        # The time left is measured on the slides made here, once one is done; slides kept from before cost nothing.
        made = len(_made(studio))
        if not started:
            started.extend((now, made))
        elif made > started[1]:
            state["left"] = round((now - started[0]) / (made - started[1]) * (total - done), 1)
        if done < total:
            state["current"] = {"index": done + 1, "rock": simulation._settings(done)["rock"]}
        if stop.is_set():
            raise Stopped

    def work() -> None:
        meter = _Meter()
        state["meter"] = meter
        meter.watch(True)
        try:
            told(0, len(simulation))
            simulation.run(out, progress=told)
        except Stopped:
            state["stopped"] = True
        except (RaylithError, OSError) as error:
            state["error"] = _problems(error) if isinstance(error, RaylithError) else [{"place": None, "reason": str(error)}]
        finally:
            meter.watch(False)
            state["running"] = False
            state.pop("current", None)

    # The sections to make, in the order they are made, so that the page shows each of them at once.
    state["plan"] = [{"name": s["name"], "rock": s["rock"]}
                     for s in (simulation._settings(i) for i in range(min(len(simulation), 400)))]
    studio.series = state
    threading.Thread(target=work, daemon=True).start()
    return {"started": True, "total": state["total"], "folder": state["folder"]}


def _made(studio: Studio) -> list[dict[str, Any]]:
    """Sections written, from the book of the series."""
    folder = studio.series.get("folder")
    book = Path(folder) / "manifest.jsonl" if folder else None
    if not book or not book.is_file():
        return []
    out = []
    for line in book.read_text(encoding="utf-8").splitlines():
        try:
            entry = json.loads(line)
        except ValueError:
            continue
        out.append({"name": entry["name"], "rock": entry["rock"], "images": entry.get("images", []),
                    "views": [v.get("mode") for v in entry.get("views", [])]})
    return out


def series_state(studio: Studio) -> dict[str, Any]:
    state = {k: v for k, v in studio.series.items() if k not in ("stop", "meter")}
    meter = studio.series.get("meter")
    running = meter.read()[1] if meter is not None and state.get("running") else None
    if running:
        state["step"] = {"name": running[0], "done": running[2], "total": running[3]}
    return {**state, "made": [{k: v for k, v in m.items() if k != "images"} for m in _made(studio)]}


def series_image(studio: Studio, index: int, view: int) -> bytes:
    made = _made(studio)
    if not 0 <= index < len(made) or not 0 <= view < len(made[index]["images"]):
        raise Refused(404, "no image")
    folder = Path(studio.series["folder"]).resolve()
    path = (folder / made[index]["images"][view]).resolve()
    if folder not in path.parents or not path.is_file():
        raise Refused(404, "no image")
    image = Image.open(path).convert("RGB")
    image.thumbnail((320, 220))
    buffer = io.BytesIO()
    image.save(buffer, format="JPEG", quality=85)
    return buffer.getvalue()


def series_sheet(studio: Studio, data: dict[str, Any]) -> dict[str, Any]:
    """A contact sheet of the sections made, each with the name of its rock written below, in the folder of the series."""
    made = _made(studio)
    given = data.get("names")
    names: dict[str, Any] = given if isinstance(given, dict) else {}
    view = data.get("view", 0)
    if not made or not isinstance(view, int):
        raise Refused(409, "nothing made")
    from PIL import ImageDraw, ImageFont

    font: Any = None
    for name in ("DejaVuSans.ttf", "segoeui.ttf", "arial.ttf", "Arial.ttf", "Helvetica.ttc", "NotoSans-Regular.ttf"):
        try:                                       # a font of the computer, with the accents of the names
            font = ImageFont.truetype(name, 17)
            break
        except OSError:
            continue
    plain = font is None
    if plain:                                      # the font of Pillow has no accents: write the names without them
        font = ImageFont.load_default(size=17)
    cell, text_h, columns = (300, 200), 28, min(6, len(made))
    rows = -(-len(made) // columns)
    sheet = Image.new("RGB", (columns * (cell[0] + 8) + 8, rows * (cell[1] + text_h + 8) + 8), (32, 34, 39))
    draw = ImageDraw.Draw(sheet)
    folder = Path(studio.series["folder"])
    for i, item in enumerate(made):
        pick = item["images"][min(view, len(item["images"]) - 1)]
        image = Image.open(folder / pick).convert("RGB")
        image.thumbnail(cell)
        x, y = 8 + (i % columns) * (cell[0] + 8), 8 + (i // columns) * (cell[1] + text_h + 8)
        sheet.paste(image, (x, y))
        label = str(names.get(item["rock"], item["rock"]))[:40]
        if plain:
            label = "".join(c for c in unicodedata.normalize("NFKD", label) if not unicodedata.combining(c))
        draw.text((x, y + cell[1] + 5), label, fill=(230, 232, 236), font=font)
    target = folder / "planche.jpg" if data.get("language") == "fr" else folder / "contact_sheet.jpg"
    sheet.save(target, quality=90)
    return {"written": str(target)}


def info(studio: Studio) -> dict[str, Any]:
    catalog = Catalog()
    known = []
    for mineral in minerals():
        entry = catalog.entry(mineral)
        solid = entry.get("solid_solution") or {}
        known.append({"name": mineral, "category": entry.get("category"), "solid_solution": bool(solid), "varieties": sorted(entry.get("varieties") or {}),
                      "parameter": solid.get("parameter"), "usual": solid.get("default")})
    sheets = json.loads(resources.files("raylith.studio").joinpath("keys.json").read_text(encoding="utf-8"))
    return {"version": __version__, "folder": str(studio.folder), "minerals": known, "gallery": studio.gallery(),
            "recents": studio.recents(), "sheets": sheets}


class Handler(BaseHTTPRequestHandler):
    studio: Studio
    server_version = "raylith-studio"
    sys_version = ""

    def log_message(self, format: str, *args: Any) -> None:     # quiet: the terminal says only where the studio is
        pass

    # -- checks shared by every request
    def _hosts(self) -> set[str]:
        port = self.server.server_address[1]       # type: ignore[index]
        return {f"127.0.0.1:{port}", f"localhost:{port}"}

    def _check(self, api: bool) -> None:
        if self.headers.get("Host", "") not in self._hosts():
            raise Refused(421, "wrong host")
        origin = self.headers.get("Origin")
        if origin is not None and origin.removeprefix("http://") not in self._hosts():
            raise Refused(403, "another site")
        if self.headers.get("Sec-Fetch-Site", "same-origin") not in ("same-origin", "none"):
            raise Refused(403, "another site")
        if api and not secrets.compare_digest(self.headers.get("X-Raylith-Key", ""), self.studio.key):
            raise Refused(403, "no key")

    def _send(self, status: int, body: bytes, kind: str) -> None:
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.send_header("X-Frame-Options", "DENY")
        self.send_header("Referrer-Policy", "no-referrer")
        self.send_header("Content-Security-Policy", "default-src 'self'; img-src 'self' data: blob:; style-src 'self'; "
                         "script-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'")
        self.end_headers()
        try:
            self.wfile.write(body)
        except (BrokenPipeError, ConnectionAbortedError, ConnectionResetError):
            pass                                   # the page went away before the answer: nothing to tell it

    def _json(self, value: Any, status: int = 200) -> None:
        self._send(status, json.dumps(value, ensure_ascii=False).encode(), "application/json; charset=utf-8")

    def _fail(self, error: Refused) -> None:
        self._json({"refused": str(error)}, error.status)

    def do_GET(self) -> None:
        try:
            address = urlparse(self.path)
            if address.path.startswith("/api/"):
                self._check(api=True)
                query = {k: v[0] for k, v in parse_qs(address.query).items()}
                if address.path == "/api/info":
                    return self._json(info(self.studio))
                if address.path == "/api/rock":
                    rock = self.studio.recipe_of(query.get("name", ""))
                    recipe = short(rock.to_dict())
                    return self._json({"recipe": recipe, "yaml": to_yaml(recipe)})
                if address.path == "/api/thumb":
                    body = thumb(self.studio, query.get("name", ""), query.get("own") == "1")
                    return self._send(200, body, "image/jpeg")
                if address.path == "/api/progress":
                    return self._json(progress(self.studio))
                if address.path == "/api/series/state":
                    return self._json(series_state(self.studio))
                if address.path == "/api/series/image":
                    try:
                        index, view = int(query.get("i", "-1")), int(query.get("view", "0"))
                    except ValueError:
                        raise Refused(400, "numbers") from None
                    return self._send(200, series_image(self.studio, index, view), "image/jpeg")
                raise Refused(404, "unknown")
            self._check(api=False)
            name = "index.html" if address.path in ("/", "/index.html") else address.path.lstrip("/")
            if not re.fullmatch(r"[a-z0-9_\-]+(/[a-z0-9_\-]+)*\.[a-z0-9]+", name):
                raise Refused(404, "unknown")
            item = PAGE.joinpath(*name.split("/"))
            if not item.is_file() or Path(name).suffix not in TYPES:
                raise Refused(404, "unknown")
            self._send(200, item.read_bytes(), TYPES[Path(name).suffix])
        except Refused as error:
            self._fail(error)

    def do_POST(self) -> None:
        try:
            self._check(api=True)
            if not self.headers.get("Content-Type", "").startswith("application/json"):
                raise Refused(415, "json only")
            length = int(self.headers.get("Content-Length") or 0)
            if not 0 < length <= MOST_BODY:
                raise Refused(413, "too large")
            try:
                data = json.loads(self.rfile.read(length))
            except ValueError:
                raise Refused(400, "not json") from None
            if not isinstance(data, dict):
                raise Refused(400, "not an object")
            path = urlparse(self.path).path
            if path == "/api/render":
                return self._json(render(self.studio, data))
            if path == "/api/turn":
                return self._json(turn(self.studio, data))
            if path == "/api/image":
                return self._json(save_image(self.studio, data))
            if path == "/api/save":
                return self._json(save(self.studio, data))
            if path == "/api/series/yaml":
                return self._json(series_yaml(self.studio, data))
            if path == "/api/series/start":
                return self._json(series_start(self.studio, data))
            if path == "/api/series/stop":
                if self.studio.series.get("stop"):
                    self.studio.series["stop"].set()
                return self._json({"stopping": bool(self.studio.series.get("running"))})
            if path == "/api/series/sheet":
                return self._json(series_sheet(self.studio, data))
            if path == "/api/yaml":
                recipe = data.get("recipe")
                if not isinstance(recipe, dict):
                    raise Refused(400, "recipe must be an object")
                return self._json({"yaml": to_yaml(recipe)})
            if path == "/api/parse":
                text = data.get("text")
                if not isinstance(text, str):
                    raise Refused(400, "text must be a string")
                try:
                    recipe = short(Rock.from_yaml(text).to_dict())
                except RaylithError as error:
                    return self._json({"problems": _problems(error)})
                return self._json({"recipe": recipe, "yaml": to_yaml(recipe)})
            raise Refused(404, "unknown")
        except Refused as error:
            self._fail(error)

    def do_OPTIONS(self) -> None:         # never allows another site
        self._fail(Refused(403, "another site"))


def start(folder: Path, port: int = 0) -> tuple[ThreadingHTTPServer, Studio]:
    """Starts the server in a thread; returns it and its state. Port 0 takes a free one."""
    folder = Path(folder).expanduser().resolve()
    folder.mkdir(parents=True, exist_ok=True)
    studio = Studio(folder)
    handler = type("StudioHandler", (Handler,), {"studio": studio})
    # The page asks for many small images at once: Windows refuses connections beyond a short queue.
    server = type("StudioServer", (ThreadingHTTPServer,), {"request_queue_size": 128})(("127.0.0.1", port), handler)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, studio


def address(server: ThreadingHTTPServer, studio: Studio) -> str:
    """Address to open: the key travels after #, which the browser never sends to any server."""
    return f"http://127.0.0.1:{server.server_address[1]}/#{studio.key}"


def run(folder: Path, port: int = 0, browser: bool = True) -> None:
    """`raylith studio`: serves until Ctrl+C."""
    server, studio = start(folder, port)
    link = address(server, studio)
    print(f"Raylith studio: {link}", flush=True)
    print(f"Folder: {studio.folder}", flush=True)
    print("Ctrl+C to stop.", flush=True)
    if browser:
        webbrowser.open(link)
    try:
        while True:
            time.sleep(3600)
    except KeyboardInterrupt:
        pass
    finally:
        server.shutdown()
