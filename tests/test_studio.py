"""The studio: sheets of the keys, translations, recipes written back, and the safety of its server."""
import json
from importlib import resources

import pytest

import numpy as np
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
        recipe = _base()
        for other, usual in sheet.get("needs", {}).items():
            _set(recipe, other, usual)
        recipe = _set(recipe, path, value)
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
    folder = resources.files("raylith.studio").joinpath("page")
    if not folder.joinpath("fr.json").is_file():
        pytest.skip("no page yet")
    french = json.loads(folder.joinpath("fr.json").read_text(encoding="utf-8"))
    english = json.loads(folder.joinpath("en.json").read_text(encoding="utf-8"))
    assert set(french) == set(english)
    assert all(str(v).strip() for v in [*french.values(), *english.values()])


# --- Recipes kept by the studio

GALLERY = resources.files("raylith.studio").joinpath("rocks")


def _every_rock():
    yield from raylith.rocks()
    yield from sorted(p.name for p in GALLERY.iterdir() if p.name.endswith(".yml"))


def _round(value):
    return json.loads(json.dumps(value), parse_float=lambda x: round(float(x), 5))


@pytest.mark.parametrize("name", list(_every_rock()))
def test_the_short_form_gives_the_same_rock(name):
    from raylith.studio.recipe import short, to_yaml

    rock = raylith.Rock.from_yaml(GALLERY.joinpath(name).read_text(encoding="utf-8")) if name.endswith(".yml") else raylith.Rock(name)
    full = rock.to_dict()
    again = raylith.Rock.from_yaml(to_yaml(short(full))).to_dict()
    assert _round(again) == _round(full)


def test_the_gallery_holds_the_example_recipes_unchanged():
    from pathlib import Path

    examples = Path(__file__).parent.parent / "examples"
    for item in GALLERY.iterdir():
        if item.name.endswith(".yml"):
            source = examples / "twenty_rocks" / item.name
            source = source if source.exists() else examples / item.name
            assert item.read_text(encoding="utf-8") == source.read_text(encoding="utf-8"), item.name


# --- The server

@pytest.fixture(scope="module")
def studio(tmp_path_factory):
    from raylith.studio.server import start

    server, state = start(tmp_path_factory.mktemp("studio"))
    yield server, state
    server.shutdown()


def _ask(studio, method, path, body=None, headers=None, key=True):
    import http.client

    server, state = studio
    port = server.server_address[1]
    connection = http.client.HTTPConnection("127.0.0.1", port, timeout=60)
    sent = {"Host": f"127.0.0.1:{port}"}
    if key:
        sent["X-Raylith-Key"] = state.key
    if body is not None:
        sent["Content-Type"] = "application/json"
        body = json.dumps(body).encode()
    sent.update(headers or {})
    connection.request(method, path, body=body, headers=sent)
    answer = connection.getresponse()
    data = answer.read()
    kind = answer.getheader("Content-Type", "")
    return answer.status, (json.loads(data) if kind.startswith("application/json") else data)


def test_many_requests_at_once_are_all_answered(studio):
    from concurrent.futures import ThreadPoolExecutor

    with ThreadPoolExecutor(40) as pool:
        answers = list(pool.map(lambda _: _ask(studio, "GET", "/api/progress")[0], range(120)))
    assert answers == [200] * 120


def test_the_page_is_served_without_the_key(studio):
    status, body = _ask(studio, "GET", "/", key=False)
    assert status == 200 and b"<!DOCTYPE html>" in body


def test_the_engine_answers_only_with_the_key(studio):
    assert _ask(studio, "GET", "/api/info", key=False)[0] == 403
    assert _ask(studio, "GET", "/api/info", headers={"X-Raylith-Key": "guess"})[0] == 403
    status, body = _ask(studio, "GET", "/api/info")
    assert status == 200 and {"minerals", "gallery", "sheets"} <= set(body)
    assert len(body["gallery"]) >= 29


def test_another_site_is_refused(studio):
    assert _ask(studio, "GET", "/api/info", headers={"Host": "evil.example:80"})[0] == 421       # a name pointed at this computer
    assert _ask(studio, "GET", "/", headers={"Host": "evil.example"}, key=False)[0] == 421
    assert _ask(studio, "POST", "/api/yaml", {"recipe": {}}, headers={"Origin": "https://evil.example"})[0] == 403
    assert _ask(studio, "GET", "/api/info", headers={"Sec-Fetch-Site": "cross-site"})[0] == 403
    assert _ask(studio, "OPTIONS", "/api/render")[0] == 403


def test_only_json_and_known_files(studio):
    import http.client

    server, state = studio
    connection = http.client.HTTPConnection("127.0.0.1", server.server_address[1], timeout=10)
    connection.request("POST", "/api/render", body=b"job=1", headers={
        "Host": f"127.0.0.1:{server.server_address[1]}", "X-Raylith-Key": state.key, "Content-Type": "text/plain"})
    assert connection.getresponse().status == 415
    for path in ("/../keys.json", "/%2e%2e/recipe.py", "/recipe.py", "/missing.js"):
        assert _ask(studio, "GET", path, key=False)[0] == 404


def test_a_rock_is_cut_shown_and_turned(studio):
    status, body = _ask(studio, "GET", "/api/rock?name=granite")
    assert status == 200 and body["recipe"]["name"] == "granite"
    status, cut = _ask(studio, "POST", "/api/render", {"job": 1, "recipe": body["recipe"], "width": 120, "height": 80, "pixel_um": 10})
    assert status == 200 and cut["ppl"].startswith("data:image/png;base64,") and cut["xpl"]
    import base64
    assert len(base64.b64decode(cut["map"])) == 120 * 80 and "quartz" in cut["minerals"]
    assert "phases:" in cut["yaml"]
    status, turned = _ask(studio, "POST", "/api/turn", {"stage_deg": 45})
    assert status == 200 and turned["xpl"] != cut["xpl"]


def test_a_wrong_recipe_tells_its_problems_and_an_old_request_gives_way(studio):
    wrong = {"version": 1, "name": "x", "mosaic": {"size_um": 300}, "phases": [{"mineral": "quartzz", "fraction": "rest"}]}
    status, body = _ask(studio, "POST", "/api/render", {"job": 5, "recipe": wrong})
    assert status == 200 and body["problems"][0]["place"] == "phases[0].mineral"
    status, body = _ask(studio, "POST", "/api/render", {"job": 2, "recipe": _base(), "width": 50, "height": 50})
    assert body.get("stale") is True
    status, body = _ask(studio, "POST", "/api/render", {"job": 1, "recipe": _base(), "width": 99999, "height": 50})
    assert status == 400


def test_saving_writes_in_the_folder_only(studio):
    server, state = studio
    for name in ("../out", "a/b", "", "granite", "x" * 80):
        assert _ask(studio, "POST", "/api/save", {"name": name, "recipe": _base()})[0] in (400, 409), name
    _ask(studio, "POST", "/api/render", {"job": 10, "recipe": _base(), "width": 60, "height": 40})
    status, body = _ask(studio, "POST", "/api/save", {"name": "my_rock", "recipe": _base(), "language": "fr"})
    assert status == 200 and body["written"] == ["my_rock.yml", "my_rock_lpna.png", "my_rock_lpa.png"]
    assert sorted(p.name for p in state.folder.iterdir()) == sorted(body["written"])
    assert raylith.Rock.open(state.folder / "my_rock.yml").to_dict() == raylith.Rock.from_dict(_base()).to_dict()
    status, body = _ask(studio, "GET", "/api/info")
    assert body["recents"][0]["name"] == "my_rock" and body["recents"][0]["thumb"]
    assert _ask(studio, "GET", "/api/thumb?name=my_rock&own=1")[0] == 200


def test_saved_images_are_the_full_quality_cut_of_the_terminal(studio):
    """The working image is lighter, but a saved image is the same, pixel for pixel, as the cut of the terminal."""
    from PIL import Image
    server, state = studio
    granite = _ask(studio, "GET", "/api/rock?name=granite")[1]["recipe"]
    cut = {"width": 90, "height": 60, "pixel_um": 8, "seed": 7}
    status, work = _ask(studio, "POST", "/api/render", {"job": 20, "recipe": granite, "quality": "work", **cut})
    assert status == 200 and work["quality"] == "work"
    status, body = _ask(studio, "POST", "/api/save", {"name": "same", "recipe": granite, "language": "en", "stage_deg": 30, **cut})
    assert status == 200
    section = raylith.Rock.from_dict(granite).cut(90, 60, pixel_um=8, seed=7, supersample=2)
    for mode in ("ppl", "xpl"):
        saved = np.asarray(Image.open(state.folder / f"same_{mode}.png"))
        assert np.array_equal(saved, section.image(mode, stage_deg=30)), mode
    assert _ask(studio, "POST", "/api/render", {"job": 21, "recipe": granite, "quality": "best"})[0] == 400


def test_a_newer_request_stops_the_calculation_it_makes_useless(studio):
    import threading
    import time
    granite = _ask(studio, "GET", "/api/rock?name=granite")[1]["recipe"]
    answers = {}

    def slow():
        answers["old"] = _ask(studio, "POST", "/api/render", {"job": 30, "recipe": granite, "width": 1200, "height": 800,
                                                             "pixel_um": 3, "quality": "work"})[1]
    worker = threading.Thread(target=slow)
    worker.start()
    time.sleep(0.4)
    started = time.perf_counter()
    status, new = _ask(studio, "POST", "/api/render", {"job": 31, "recipe": granite, "width": 60, "height": 40,
                                                       "quality": "preview"})
    worker.join()
    assert status == 200 and new["quality"] == "preview" and new["ppl"]
    assert answers["old"].get("stale") is True
    assert time.perf_counter() - started < 3
    status, turned = _ask(studio, "POST", "/api/turn", {"stage_deg": 10, "quality": "preview"})
    assert status == 200 and turned["quality"] == "preview"


def test_text_from_a_file_is_read_or_refused(studio):
    status, body = _ask(studio, "POST", "/api/parse", {"text": "version: 1\nname: t\nmosaic: { size_um: 400 }\nphases:\n  - { mineral: quartz, fraction: rest }\n"})
    assert status == 200 and body["recipe"]["phases"][0]["mineral"] == "quartz"
    status, body = _ask(studio, "POST", "/api/parse", {"text": "version: 1\nname: [\n"})
    assert status == 200 and body["problems"]


# --- The Series screen

SERIES = SHEETS["series"]


def _series_defaults():
    from raylith.simulation import DEFAULTS

    return DEFAULTS


@pytest.mark.parametrize("path", sorted(SERIES))
def test_every_sheet_of_the_series_is_whole_and_holds_the_defaults_of_the_engine(path):
    sheet = SERIES[path]
    assert sheet["label"]["fr"].strip() and sheet["label"]["en"].strip() and sheet["about"]["fr"].strip() and sheet["about"]["en"].strip()
    usual = _series_defaults()
    if path in ("vary", "seed") or path.startswith("cut."):
        where = usual
        for part in path.split("."):
            where = where[part]
        assert where == sheet["default"]
    if path == "views.xpl":
        assert next(v for v in usual["views"] if v["mode"] == "xpl")["stage_deg"] == sheet["default"]
        assert ",".join(str(a) for a in sheet["default"]) in sheet["choices"]
    if path == "output.image":
        assert usual["output"]["image"] == sheet["default"]
    if path == "output.stats":
        assert usual["output"]["stats"] == sheet["default"]
    if path == "output.mineral_map":
        assert ("mineral" in usual["output"]["maps"]) == sheet["default"]


@pytest.mark.parametrize("path", sorted(k for k, v in SERIES.items() if v["control"] == "slider" and k != "count"))
def test_the_ends_of_each_control_of_the_series_are_accepted(path):
    for value in (SERIES[path]["min"], SERIES[path]["max"]):
        data = {"version": 1, "rocks": ["granite"], "count": 1}
        where = data
        parts = path.split(".")
        for part in parts[:-1]:
            where = where.setdefault(part, {})
        where[parts[-1]] = value
        raylith.Simulation(data)


def test_a_series_is_made_stopped_and_shown(studio):
    import time

    server, state = studio
    wanted = {"version": 1, "rocks": ["granite", "diorite"], "count": 2, "cut": {"width": 64, "height": 48, "pixel_um": 12},
              "views": [{"mode": "ppl"}, {"mode": "xpl", "stage_deg": [0]}], "output": {"maps": ["mineral"]}}
    assert _ask(studio, "POST", "/api/series/start", {"name": "../x", "simulation": wanted})[0] == 400
    status, body = _ask(studio, "POST", "/api/series/yaml", {"name": "lot", "simulation": wanted})
    assert status == 200 and "diorite" in body["yaml"]
    status, body = _ask(studio, "POST", "/api/series/start", {"name": "lot", "simulation": wanted})
    assert status == 200 and body["total"] == 2
    for _ in range(300):
        status, now = _ask(studio, "GET", "/api/series/state")
        if not now["running"]:
            break
        time.sleep(0.1)
    assert now["done"] == 2 and [m["rock"] for m in now["made"]] == ["granite", "diorite"] and not now["error"]
    status, image = _ask(studio, "GET", "/api/series/image?i=1&view=1")
    assert status == 200 and image[:2] == b"\xff\xd8"
    assert _ask(studio, "GET", "/api/series/image?i=9&view=0")[0] == 404
    status, body = _ask(studio, "POST", "/api/series/sheet", {"names": {"granite": "Granite"}, "language": "fr", "view": 1})
    assert status == 200 and (state.folder / "lot" / "planche.jpg").is_file()
    wrong = {**wanted, "rocks": ["granite"], "cut": {"width": -5}}
    status, body = _ask(studio, "POST", "/api/series/yaml", {"name": "lot2", "simulation": wrong})
    assert body["problems"]


def test_a_series_stops_when_asked(studio):
    import time

    wanted = {"version": 1, "rocks": ["granite"], "count": 40, "cut": {"width": 64, "height": 48, "pixel_um": 12}, "views": [{"mode": "xpl"}]}
    assert _ask(studio, "POST", "/api/series/start", {"name": "long", "simulation": wanted})[0] == 200
    assert _ask(studio, "POST", "/api/series/start", {"name": "other", "simulation": wanted})[0] == 409
    _ask(studio, "POST", "/api/series/stop", {})
    for _ in range(300):
        now = _ask(studio, "GET", "/api/series/state")[1]
        if not now["running"]:
            break
        time.sleep(0.1)
    assert now["stopped"] and now["done"] < 40


def test_every_name_shown_fits_its_place_on_the_panel():
    """The panel is 340 pixels wide and gives 45 % to the name: measured with DejaVu Sans, wider than the fonts of Windows and macOS,
    and with room for the bold of a changed value. A box to tick takes the whole line."""
    from pathlib import Path

    font_file = next((p for p in Path("/usr/share/fonts").rglob("DejaVuSans.ttf")), None) if Path("/usr/share/fonts").exists() else None
    if font_file is None:
        pytest.skip("DejaVu Sans is not on this computer")
    from PIL import ImageFont

    font = ImageFont.truetype(str(font_file), 12)
    room = 0.45 * (340 - 16) / 1.1
    for part in ("keys", "series"):
        for path, sheet in SHEETS[part].items():
            if sheet["control"] == "check":
                continue
            for language in ("fr", "en"):
                name = (sheet.get("short") or sheet["label"])[language]
                assert font.getlength(name) <= room, f"{path} ({language}): '{name}' is too long, give it a short name"


def test_the_waiting_shows_the_real_step_and_a_measured_time_left(studio):
    import threading
    import time

    from raylith.studio.server import _left
    assert _left(1.0, 0, 100) is None and _left(1.0, 5, 100) is None and _left(0.1, 50, 100) is None
    assert _left(2.0, 50, 100) == 2.0
    assert _ask(studio, "GET", "/api/progress")[1] == {}
    granite = _ask(studio, "GET", "/api/rock?name=granite")[1]["recipe"]
    seen = []
    worker = threading.Thread(target=lambda: _ask(studio, "POST", "/api/render", {
        "job": 40, "recipe": granite, "width": 700, "height": 500, "pixel_um": 4, "quality": "work"}))
    worker.start()
    while worker.is_alive():
        answer = _ask(studio, "GET", "/api/progress")[1]
        if answer:
            seen.append(answer)
        time.sleep(0.05)
    steps = {a["step"] for a in seen}
    assert "slide" in steps and all(a["quality"] == "work" for a in seen)
    assert all(0 <= a["done"] <= a["total"] for a in seen if a["total"])


def test_saving_the_image_alone_writes_two_images_under_a_free_name(studio):
    server, state = studio
    cut = {"width": 50, "height": 40, "pixel_um": 10, "seed": 3}
    status, first = _ask(studio, "POST", "/api/image", {"name": "granite", "recipe": _base(), "language": "fr", **cut})
    assert status == 200 and first["written"] == ["granite_lpna.png", "granite_lpa.png"]
    status, second = _ask(studio, "POST", "/api/image", {"name": "../granite", "recipe": _base(), "language": "fr", **cut})
    assert second["written"] == ["___granite_lpna.png", "___granite_lpa.png"]
    status, third = _ask(studio, "POST", "/api/image", {"name": "granite", "recipe": _base(), "language": "en", **cut})
    assert third["written"] == ["granite_ppl.png", "granite_xpl.png"]
    assert not list(state.folder.glob("granite*.yml")) and not list(state.folder.glob("___granite*.yml"))
    assert (state.folder / "granite_lpa.png").is_file() and (state.folder / "___granite_lpa.png").is_file()


def test_a_series_tells_its_plan_at_once(studio):
    wanted = {"version": 1, "rocks": ["granite", "diorite"], "count": 4, "cut": {"width": 48, "height": 32, "pixel_um": 12}, "views": [{"mode": "xpl"}]}
    status, body = _ask(studio, "POST", "/api/series/start", {"name": "plan", "simulation": wanted})
    assert status == 200
    plan = _ask(studio, "GET", "/api/series/state")[1]["plan"]
    assert len(plan) == 4 and {p["rock"] for p in plan} == {"granite", "diorite"}
    _ask(studio, "POST", "/api/series/stop", {})
