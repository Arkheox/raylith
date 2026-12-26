"""What Raylith is doing, while it does it: in the terminal, in a file, or told to a function of yours.

The engine notes its steps and how far each one is; ten times a second, a thread reads these notes. Messages go through loguru, and
a bar moves under them. Nothing here is loaded, nor costs anything, until somebody asks to see the progress.
"""
from __future__ import annotations

import os
import shutil
import signal
import socket
import sys
import threading
import time
from collections.abc import Callable, Iterator
from contextlib import contextmanager
from pathlib import Path
from types import TracebackType
from typing import IO, Any, Literal, TypedDict

from ._raylith import RaylithError, __version__, _Meter

#: Each step: what is said while it runs, once it is over, and what it counts.
STEPS: dict[str, tuple[str, str, str]] = {
    "crystals": ("Placing the crystals", "Crystals placed", "crystal"),
    "fragments": ("Making the rocks of the fragments", "Fragments of rock made", "fragment"),
    "block": ("Preparing the block of rock", "Block of rock ready", ""),
    "slide": ("Cutting the slide", "Slide cut", ""),
    "plain_light": ("Computing the plain light", "Plain light computed", ""),
    "crossed_polars": ("Computing the crossed polars", "Crossed polars computed", ""),
    "reflected_light": ("Computing the reflected light", "Reflected light computed", ""),
    "cubes": ("Reading the rock cube by cube", "Rock read cube by cube", ""),
    "inside": ("Reading the inside for the saw", "Inside read for the saw", ""),
    "sections": ("Making the sections", "Sections made", "section"),
    "turn": ("Filming the turning stage", "Turning stage filmed", "picture"),
    "dive": ("Filming the dive", "Dive filmed", "picture"),
    "film": ("Writing the film", "Film written", ""),
    "solid": ("Building the rock in 3D", "Rock built in 3D", ""),
    "scan": ("Computing the X-ray scan", "X-ray scan computed", ""),
    "volume": ("Building the volume", "Volume built", ""),
    "figures": ("Computing the interference figures", "Interference figures computed", ""),
    "statistics": ("Measuring every grain", "Every grain measured", ""),
    "measures": ("Measuring", "Measures done", "measure"),
}


class Event(TypedDict):
    """What a function given to `show_progress` receives."""

    step: str
    """Name of the step, one of `STEPS`; "message" for a sentence."""
    text: str
    """The same in plain words."""
    state: Literal["running", "done", "message"]
    done: int
    total: int
    """How far it is, 0 when nobody can tell."""
    count: int
    """What a step that is over has made, such as crystals; 0 when there is nothing to count."""
    seconds: float
    seconds_left: float | None
    inside: str | None
    """The step of the engine under way inside this one, such as the slide of a section."""


def _time(seconds: float) -> str:
    if seconds < 0.05:
        return "at once"
    if seconds < 60:
        return f"{seconds:.1f} s"
    if seconds < 3600:
        return f"{int(seconds) // 60} min {int(seconds) % 60:02} s"
    return f"{int(seconds) // 3600} h {int(seconds) // 60 % 60:02} min"


def _left(seconds: float) -> str:
    if seconds < 1.5:
        return "almost done"
    if seconds < 100:
        return f"about {seconds:.0f} s left"
    if seconds < 5400:
        return f"about {seconds / 60:.0f} min left"
    return f"about {int(seconds / 3600)} h {int(seconds / 60) % 60:02} min left"


class Step:
    """A step made of several calculations, such as a film: `tick` after each of its parts."""

    def __init__(self, name: str, total: int = 0):
        self.name, self.total, self.done, self.before = name, total, 0, 0
        self.start = time.monotonic()
        self.shown: Progress | None = None

    def tick(self, more: int = 1, name: str = "") -> None:
        """So many parts are done; `name` of the last one, for who wants the details."""
        self.done += more
        if name and self.shown is not None:
            self.shown._read()
            self.shown._told_inside()
            self.shown.detail(name)

    def skip(self, more: int = 1) -> None:
        """Parts that an earlier run made: they say nothing of the time left."""
        self.done += more
        self.before += more


class Progress:
    """The progress shown; `show_progress` makes it. It ends with `stop`, or with the `with` that holds it."""

    def __init__(self, to: Callable[[Event], Any] | None = None, *, verbose: bool = False, quiet: bool = False,
                 log: str | os.PathLike[str] | None = None, stream: IO[str] | None = None, keys: bool = False):
        self._to, self._stream = to, sys.stderr if stream is None else stream
        self._meter = _Meter()
        # Two locks, the first always before the second: loguru, between them, has its own.
        self._reading, self._lock = threading.RLock(), threading.RLock()
        self._running: tuple[str, float, int, int] | None = None
        self._outer: list[Step] = []
        self._inside: tuple[str, float, int, int] | None = None  # a step of the engine, and how many times in a row
        self._thread, self._ended = threading.Thread(target=self._follow, name="raylith-progress", daemon=True), threading.Event()
        self._owner = threading.get_ident()
        self._bar, self._turn, self._told_at = False, 0, time.monotonic()
        self._failure: BaseException | None = None
        self._sinks: list[int] = []
        self._took_over = False
        self._start = time.monotonic()
        self._log: Any = None
        self.asked = 0  # how many times Ctrl+C was pressed
        self.live = to is None and not quiet and self._stream.isatty() and os.environ.get("TERM") != "dumb"
        self._color = self.live and not os.environ.get("NO_COLOR")
        try:
            "✓█░━⠹·".encode(getattr(self._stream, "encoding", None) or "ascii")
            self._signs = "✓", "█", "░", "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏", "·"
        except (UnicodeEncodeError, LookupError):
            self._signs = "+", "#", "-", "|/-\\", "-"
        if to is None:
            self._open(10 if verbose else 30 if quiet else 20, log)
        elif log is not None:
            raise RaylithError("log goes with the messages of the terminal: a function writes what it wants")
        self._keys = self._listen() if keys else None
        self._thread.start()

    # ---- messages, by loguru

    def _open(self, least: int, log: str | os.PathLike[str] | None) -> None:
        from loguru import logger

        self._log = logger
        try:
            logger.remove(_usual)  # the usual output of loguru would say everything twice, across the bar
            self._took_over = True
        except ValueError:
            pass  # the program that uses Raylith has chosen its own outputs: they stay
        if self._color and sys.platform == "win32":
            import colorama

            colorama.just_fix_windows_console()

        def wanted(record: Any) -> bool:
            return record["level"].no >= least if "raylith" in record["extra"] else self._took_over

        self._sinks.append(logger.add(self._write, level=0, colorize=self._color, format=self._style, filter=wanted, diagnose=False))
        if log is not None:
            Path(log).parent.mkdir(parents=True, exist_ok=True)
            self._sinks.append(logger.add(
                log, level="DEBUG", encoding="utf-8", filter=lambda record: "raylith" in record["extra"], diagnose=False,
                format="{time:YYYY-MM-DD HH:mm:ss} | {level: <7} | {message}"))

    def _style(self, record: Any) -> str:
        kind = record["extra"].get("raylith")
        if not self.live and kind is not None:
            return ("raylith: {message}" if kind in ("error", "warning") else "{time:HH:mm:ss} | {message}") + "\n{exception}"
        tick = self._signs[0]
        return {
            None: "<dim>{time:HH:mm:ss}</dim> <level>{level: <8}</level> {message}",
            "title": "<bold><cyan>{message}</cyan></bold>",
            "step": f"  <green>{tick}</green> " + "{extra[text]: <32}<dim>{extra[made]: <20}{extra[time]: >12}</dim>",
            "end": f"<bold><green>{tick} " + "{message}</green></bold>",
            "hint": "<dim>{message}</dim>",
            "detail": "    <dim>{message}</dim>",
            "warning": "  <yellow>! {message}</yellow>",
            "error": "<bold><red>raylith:</red></bold> {message}",
        }[kind] + "\n{exception}"

    def _write(self, message: str) -> None:
        with self._lock:
            self._wipe()
            self._stream.write(message)
            self._stream.flush()

    def _say(self, level: str, kind: str, message: str, **more: Any) -> None:
        if self._log is not None and self._sinks:
            self._log.bind(raylith=kind, **more).log(level, message)
        elif self._to is not None:
            self._give({"step": "message", "text": message, "state": "message", "done": 0, "total": 0, "count": 0,
                        "seconds": round(time.monotonic() - self._start, 3), "seconds_left": None, "inside": None})

    def title(self, text: str) -> None:
        self._say("INFO", "title", text)

    def detail(self, text: str) -> None:
        self._say("DEBUG", "detail", text)

    def warning(self, text: str) -> None:
        self._say("WARNING", "warning", text)

    def error(self, text: str) -> None:
        self._read()
        self._say("ERROR", "error", text)

    def hint(self, text: str) -> None:
        if self.live:
            self._say("INFO", "hint", text)

    def end(self, text: str, place: Path) -> None:
        """The last word, with the time spent."""
        self._read()
        self._say("SUCCESS", "end", f"{text} in {_time(time.monotonic() - self._start)}, in {place}")

    @contextmanager
    def above(self) -> Iterator[None]:
        """To print something else while the bar is there."""
        self._read()
        with self._lock:
            self._wipe()
            yield
            sys.stdout.flush()

    # ---- steps

    def _finished(self, name: str, seconds: float, count: int, inner: bool, times: int = 1) -> None:
        _, text, unit = STEPS[name]
        made = f"{count:,} {unit}{'s' * (count > 1)}" if count and unit else ""
        if self._to is not None:
            if not inner:
                self._give({"step": name, "text": text, "state": "done", "done": count, "total": count, "count": count,
                            "seconds": round(seconds, 3), "seconds_left": 0.0, "inside": None})
            return
        dot = f" {self._signs[4]} "
        self._say("DEBUG" if inner else "SUCCESS", "detail" if inner else "step",
                  dot.join(v for v in (text, f"{times} times" * (times > 1), made, _time(seconds)) if v), text=text, made=made, time=_time(seconds))

    def _read(self) -> None:
        """Tells the steps that ended, and notes the one under way."""
        with self._reading:
            finished, self._running = self._meter.read()
            for name, seconds, count in finished:
                if not self._outer:
                    self._finished(name, seconds, count, False)
                    continue
                # The same step many times, such as the pictures of a film, is told once.
                if self._inside is not None and self._inside[0] != name:
                    self._told_inside()
                _, spent, made, times = self._inside or (name, 0.0, 0, 0)
                self._inside = name, spent + seconds, made + count, times + 1

    def _told_inside(self) -> None:
        with self._reading:
            if self._inside is not None:
                name, seconds, count, times = self._inside
                self._inside = None
                self._finished(name, seconds, count, True, times)

    def _event(self) -> Event | None:
        """The step under way: the whole film, rather than one of its pictures."""
        inner = self._running
        if self._outer:
            step = self._outer[0]
            seconds, done, total, before = time.monotonic() - step.start, step.done, step.total, step.before
            name = step.name
        elif inner is not None:
            (name, seconds, done, total), before = inner, 0
        else:
            return None
        left = None
        if total and done > before and seconds > 1:
            left = seconds * (total - done) / (done - before)
        return {"step": name, "text": STEPS[name][0], "state": "running", "done": done, "total": total, "count": 0,
                "seconds": round(seconds, 3), "seconds_left": left,
                "inside": STEPS[inner[0]][0] if self._outer and inner is not None else None}

    def _give(self, event: Event) -> None:
        if self._to is None or self._failure is not None:
            return
        try:
            self._to(event)
        except BaseException as e:  # told where the work is, not lost in this thread
            self._failure = e

    # ---- the bar

    def _wipe(self) -> None:
        if self._bar:
            self._stream.write("\r\x1b[K")
            self._bar = False

    def _draw(self, event: Event) -> None:
        _, full, empty, wheel, dot = self._signs
        self._turn += 1
        # One line only: a longer one could not be wiped. The bar gives way first, then the step inside.
        room = max(shutil.get_terminal_size().columns - 5, 10)
        bar: tuple[int, int, int] | None = None  # where it starts, how far it goes, where it ends
        if event["total"]:
            after = f" {100 * event['done'] // event['total']:3} %"
            if event["step"] in ("sections", "turn", "dive"):
                after += f"  {event['done']} of {event['total']}"
        else:
            after = _time(event["seconds"])
        if event["seconds_left"] is not None:
            after += f"  {_left(event['seconds_left'])}"
        text = f"{event['text']: <32}"
        if event["total"]:
            width = min(max(room - len(text) - len(after), 8), 20)
            cells = width * event["done"] // event["total"]
            text += full * cells + empty * (width - cells)
            bar = len(text) - width, len(text) - width + cells, len(text)
        line = text + after
        if event["inside"] and len(line) + len(event["inside"]) + 5 <= room:
            line += f"  {dot} {event['inside'].lower()}"
        line = line[:room]
        turning = wheel[self._turn % len(wheel)]
        if self._color:
            turning = f"\x1b[36m{turning}\x1b[0m"
            start, reached, end = bar or (len(event["text"]),) * 3
            if bar and full == "█":  # one thin line, in two colours
                line = line[:start] + "━" * (end - start) + line[end:]
            line = f"{line[:start]}\x1b[36m{line[start:reached]}\x1b[0;2m{line[reached:]}\x1b[0m"
        self._stream.write(f"\r  {turning} {line}\x1b[K")
        self._stream.flush()
        self._bar = True

    def _follow(self) -> None:
        while not self._ended.is_set():
            if self._keys is None:
                self._ended.wait(0.1)
            else:
                self._heard(self._keys)
            with self._reading:
                if self._ended.is_set():
                    return
                self._read()
                event = self._event()
                if self.live:
                    with self._lock:
                        if event is None:
                            self._wipe()
                        else:
                            self._draw(event)
                elif event is None:
                    pass
                elif self._to is not None:
                    self._give(event)
                elif event["total"] and time.monotonic() - self._told_at > 10:
                    # No bar in a file: a line now and then.
                    self._told_at = time.monotonic()
                    told = f"{event['text']}: {event['done'] * 100 // event['total']} %"
                    if event["seconds_left"] is not None:
                        told += f", {_left(event['seconds_left'])}"
                    self._say("INFO", "detail", told)

    # ---- Ctrl+C: heard at once, even while the engine works

    def _listen(self) -> tuple[socket.socket, socket.socket] | None:
        if threading.current_thread() is not threading.main_thread():
            return None
        ears = socket.socketpair()
        for ear in ears:
            ear.setblocking(False)
        self._before = signal.set_wakeup_fd(ears[1].fileno(), warn_on_full_buffer=False)
        return ears

    def _heard(self, ears: tuple[socket.socket, socket.socket]) -> None:
        ears[0].settimeout(0.1)
        try:
            signs = ears[0].recv(64)
        except (TimeoutError, OSError):
            return
        for sign in signs:
            if sign != signal.SIGINT:
                continue
            self.asked += 1
            if self.asked > 1:
                with self._lock:
                    self._wipe()
                    self._stream.write("raylith: stopped at once; the file under way may be cut short\n")
                    self._stream.flush()
                os._exit(130)
            self._meter.cancel()
            self.warning("Stopping. Ctrl+C again if it takes too long.")

    # ---- the end

    def stop(self) -> None:
        """No longer shows anything, and gives loguru back as it was."""
        global _shown, _usual
        if self._ended.is_set():
            return
        self._read()
        self._ended.set()
        if self._keys is not None:
            signal.set_wakeup_fd(self._before)
        if threading.current_thread() is not self._thread:
            self._thread.join()
        if self._keys is not None:
            for ear in self._keys:
                ear.close()
        with self._lock:
            self._wipe()
        if threading.get_ident() == self._owner:
            self._meter.watch(False)
        for sink in self._sinks:
            self._log.remove(sink)
        self._sinks = []
        if self._took_over:
            _usual = self._log.add(sys.stderr)
        if _shown is self:
            _shown = None
        if self._failure is not None:
            raise self._failure

    def __enter__(self) -> Progress:
        return self

    def __exit__(self, kind: type[BaseException] | None, error: BaseException | None, trace: TracebackType | None) -> None:
        self.stop()


_shown: Progress | None = None
#: Number, in loguru, of the output that it has before a program chooses its own.
_usual = 0


def show_progress(to: Callable[[Event], Any] | None = None, *, verbose: bool = False, quiet: bool = False,
                  log: str | os.PathLike[str] | None = None, **more: Any) -> Progress:
    """Shows what Raylith is doing, from now on: each step as it ends, and a bar for the one under way.

    `with raylith.show_progress():` shows it for a while, and `.stop()` ends it. Steps go to the error output, through loguru;
    `verbose` tells more, `quiet` nothing on the screen, and `log` writes everything in a file, with dates.

    `to`: a function that takes the place of the screen. It receives an `Event`, a dict: `step`, `text`, `state` ("running", about ten times
    a second, "done", or "message"), `done` and `total`, `count`, `seconds`, `seconds_left` (None when nobody can tell) and `inside`. It is
    called from another thread and must be quick; if it fails, the error comes out of `stop`.

    Only the calculations started by the thread that calls are followed. A new call takes the place of the one before.
    """
    global _shown
    if _shown is not None:
        _shown.stop()
    _shown = Progress(to, verbose=verbose, quiet=quiet, log=log, **more)
    _shown._meter.watch(True)
    _shown.detail(f"raylith {__version__}, {os.cpu_count()} processor cores")
    return _shown


@contextmanager
def step(name: str, total: int = 0) -> Iterator[Step]:
    """A step made of several calculations, told as one. Costs nothing when nobody watches."""
    made = Step(name, total)
    shown = _shown
    if shown is None or shown._owner != threading.get_ident():
        yield made
        return
    shown._read()
    with shown._reading:
        shown._outer.append(made)
    made.shown = shown
    try:
        yield made
        shown._read()
        shown._told_inside()
    finally:
        with shown._reading:
            shown._outer.remove(made)
    shown._finished(name, time.monotonic() - made.start, made.done if STEPS[name][2] else 0, bool(shown._outer))
