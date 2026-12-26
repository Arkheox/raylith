"""What Raylith says while it works: on the screen, in a file, to a function; and how it stops."""
import io
import os
import re
import select
import signal
import subprocess
import sys
import threading
import time

import numpy as np
import pytest
import raylith
from loguru import logger
from raylith.cli import main
from raylith.progress import STEPS, step

RENDER = ["render", "marble", "--width", "120", "--height", "100", "--mode", "xpl"]


class Screen(io.StringIO):
    encoding = "utf-8"

    def isatty(self):
        return True


def test_a_function_receives_every_step():
    events = []
    with raylith.show_progress(events.append):
        section = raylith.Rock("lithic_sandstone").cut(300, 200)
        section.image("ppl")
        section.solid(points=20)
    done = [e for e in events if e["state"] == "done"]
    assert [e["step"] for e in done] == ["crystals", "fragments", "slide", "plain_light", "cubes", "inside"]
    assert done[0]["count"] > 0 and done[1]["count"] > 0 and all(e["seconds"] >= 0 for e in done)
    running = [e for e in events if e["state"] == "running" and e["step"] == "slide"]
    assert running and all(0 <= e["done"] <= e["total"] for e in running)
    assert [e["done"] for e in running] == sorted(e["done"] for e in running)
    count = len(events)
    section.image("xpl")
    assert len(events) == count  # nobody watches any more


def test_the_image_is_the_same_when_somebody_watches():
    def image():
        return raylith.Rock("granite").cut(120, 100, seed=3).image("xpl", 20)

    alone = image()
    with raylith.show_progress(lambda event: None):
        assert np.array_equal(image(), alone)


def test_every_step_of_the_engine_has_words():
    core = os.path.join(os.path.dirname(__file__), "..", "crates", "raylith-core", "src")
    names = set()
    for name in os.listdir(core):
        if name.endswith(".rs") and name != "progress.rs":
            text = open(os.path.join(core, name), encoding="utf-8").read()
            names |= set(re.findall(r'Step::new\(\s*"(\w+)"', text)) | set(re.findall(r'Mode::\w+ => "(\w+_\w+)"', text))
    assert {"crystals", "fragments", "block", "slide", "crossed_polars", "cubes", "inside"} <= names <= set(STEPS)


def test_a_step_that_holds_others_is_told_as_one():
    events = []
    section = raylith.Rock("marble").cut(100, 80)
    with raylith.show_progress(events.append), step("turn", 5) as told:
        told.skip(2)
        for _ in range(3):
            section.image("xpl")
            told.tick()
    assert [(e["step"], e["count"]) for e in events if e["state"] == "done"] == [("turn", 5)]


def test_only_the_thread_that_asked_is_followed():
    events = []
    with raylith.show_progress(events.append):
        other = threading.Thread(target=lambda: raylith.Rock("marble").cut(100, 80))
        other.start()
        other.join()
    assert not [e for e in events if e["state"] == "done"]


def test_a_function_that_fails_is_told_and_the_next_one_works():
    def bad(event):
        raise ValueError("mine")

    with pytest.raises(ValueError, match="mine"), raylith.show_progress(bad):
        raylith.Rock("marble").cut(100, 80)
    events = []
    with raylith.show_progress(events.append):
        raylith.Rock("marble").cut(100, 80)
    assert events


def test_the_bar_on_a_screen_and_the_messages_of_the_program(monkeypatch):
    monkeypatch.setenv("TERM", "xterm")
    monkeypatch.setenv("COLUMNS", "80")
    monkeypatch.delenv("NO_COLOR", raising=False)
    own, screen = io.StringIO(), Screen()
    mine = logger.add(own, format="{message}")
    try:
        with raylith.show_progress(stream=screen):
            with step("sections", 4) as told:
                told.tick()
                time.sleep(1.3)
            logger.info("hello from the program")
        logger.info("later")
    finally:
        logger.remove(mine)
    text = screen.getvalue()
    assert "\x1b[36m━━━\x1b[0;2m━━━" in text and "25 %" in text and "1 of 4" in text and "s left" in text
    assert max(len(re.sub(r"\x1b\[[0-9;]*[mK]", "", line)) for line in re.split("[\r\n]", text)) < 80
    assert "\x1b[32m✓" in text and text.endswith("\n")
    assert "hello from the program" in own.getvalue() and "later" in own.getvalue()
    assert own.getvalue().count("Sections made") == 1
    monkeypatch.setenv("NO_COLOR", "1")
    screen = Screen()
    with raylith.show_progress(stream=screen):
        raylith.Rock("marble").cut(100, 80)
    assert "✓ Crystals placed" in screen.getvalue() and "\x1b[3" not in screen.getvalue()
    screen = Screen()
    with raylith.show_progress(stream=screen), step("sections", 4) as told:
        told.tick()
        time.sleep(0.3)
    assert "██░░░" in screen.getvalue()


def test_nothing_is_said_twice_the_second_time():
    code = ("import raylith\nfrom loguru import logger\nfor _ in range(3):\n    with raylith.show_progress():\n"
            "        raylith.Rock('marble').cut(60, 60)\n    logger.info('outside')")
    told = subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, encoding="utf-8", check=True).stderr
    assert told.count("Slide cut") == 3 and told.count("outside") == 3


def test_a_command_in_a_script(tmp_path, capsys):
    out = str(tmp_path / "images")
    assert main([*RENDER, "--out", out]) == 0
    told = capsys.readouterr()
    assert told.out == f"{os.path.join(out, 'marble_xpl_0.png')}\n"  # the files, and nothing else
    lines = told.err.splitlines()
    assert "marble, 120 x 100 pixels" in lines[0] and "Crystals placed" in told.err and "1 file in" in lines[-1]
    assert "\r" not in told.err and "\x1b" not in told.err and "The same command" not in told.err
    assert main([*RENDER, "--out", out, "--quiet"]) == 0
    told = capsys.readouterr()
    assert told.out.count("\n") == 1 and told.err == ""
    book = tmp_path / "logs" / "log.txt"
    assert main([*RENDER, "--out", out, "-q", "--log", str(book)]) == 0
    assert "SUCCESS | Slide cut" in book.read_text(encoding="utf-8") and capsys.readouterr().err == ""


def test_a_simulation_tells_its_sections(tmp_path, capsys):
    file = tmp_path / "small.yml"
    file.write_text("version: 1\ncount: 2\nrocks: [marble]\ncut: {width: 100, height: 80}\n", encoding="utf-8")
    out = str(tmp_path / "set")
    assert main(["run", str(file), "--out", out, "--verbose"]) == 0
    told = capsys.readouterr()
    assert told.out == "" and "small.yml, 2 sections" in told.err and "Sections made · 2 sections" in told.err
    assert told.err.count(" written") == 2
    assert main(["run", str(file), "--out", out]) == 0 and "Going on: 2 already" in capsys.readouterr().err


def test_the_command_alone_welcomes(capsys):
    assert main([]) == 0
    told = capsys.readouterr().out
    commands = re.findall(r"^  raylith (\w+)", told, re.M)
    assert commands == ["render", "list", "show", "run", "render"] and all(len(line) < 80 for line in told.splitlines())


def test_a_file_that_is_not_there(tmp_path, capsys):
    (tmp_path / "ma_roche.yml").write_text("{}", encoding="utf-8")
    assert main(["render", str(tmp_path / "ma_rohce.yml")]) == 2
    told = capsys.readouterr().err
    assert told == f"raylith: there is no file 'ma_rohce.yml' in {tmp_path}: did you mean 'ma_roche.yml'?\n"
    assert main(["render", str(tmp_path / "no" / "a.yml")]) == 2
    assert "there is no folder" in capsys.readouterr().err
    (tmp_path / "folder.yml").mkdir()
    assert main(["render", str(tmp_path / "folder.yml")]) == 2
    assert "is a folder, not a file" in capsys.readouterr().err


@pytest.mark.skipif(sys.platform == "win32", reason="signals are sent another way")
def test_ctrl_c_stops_the_engine_at_once(tmp_path):
    # Far longer than the test if it went to its end.
    command = [sys.executable, "-m", "raylith", "render", "granite", "--width", "4000", "--height", "4000", "--out", str(tmp_path)]
    work = subprocess.Popen(command, stderr=subprocess.PIPE, stdout=subprocess.PIPE)
    told = b""
    while b"Crystals placed" not in told:
        assert select.select([work.stderr], [], [], 60)[0]
        told += os.read(work.stderr.fileno(), 4096)
    time.sleep(0.5)
    asked = time.monotonic()
    work.send_signal(signal.SIGINT)
    _, rest = work.communicate(timeout=60)
    assert work.returncode == 130 and time.monotonic() - asked < 10
    assert b"Stopped: 0 files kept" in rest and b"Traceback" not in rest and b"panick" not in rest
