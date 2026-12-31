"""Mistakes told all at once: a message for people, a list for programs."""
from __future__ import annotations

import difflib
import inspect
import sys
from collections.abc import Callable, Iterable, Iterator
from contextlib import contextmanager
from typing import Any

from ._raylith import RaylithError, _line, _number_hint, _refusal

#: Longest list of names told in full.
FEW = 14


def _problems(error: RaylithError) -> list[dict[str, Any]]:
    """What is wrong, one dict each: `file`, `line`, `place` (such as `phases[2].size_um`), `reason`, `given`, `hint`. What is
    not known is None."""
    return error.__dict__.get("_problems") or [problem("", str(error))]


setattr(RaylithError, "problems", property(_problems))  # the class is made in Rust


def problem(place: str, reason: str, given: Any = None, hint: str | None = None) -> dict[str, Any]:
    return {"file": None, "line": None, "place": place, "reason": reason, "given": given, "hint": hint}


def meant(name: Any, known: Iterable[str]) -> str:
    """The name that was meant, or those that exist."""
    known = list(known)
    near = difflib.get_close_matches(str(name), known, 1)
    if near:
        return f"did you mean '{near[0]}'?"
    return f"choose among {', '.join(known)}"


class Problems:
    """Collects mistakes instead of stopping at the first."""

    def __init__(self) -> None:
        self.found: list[dict[str, Any]] = []

    def add(self, place: str, reason: str, given: Any = None, hint: str | None = None) -> None:
        # The same place is often checked with several values.
        if not any((p["file"], p["place"]) == (None, place) for p in self.found):
            if hint is None and isinstance(given, str) and "number" in reason:
                hint = _number_hint(given)
            self.found.append(problem(place, reason, given, hint))

    def names(self, place: str, given: Any, known: Iterable[str]) -> bool:
        """Checks that `given` holds known names; tells whether it holds names at all."""
        if not isinstance(given, dict):
            self.add(place, "must hold names and values" if place else "a simulation must hold names and values", given)
            return False
        for name in given:
            if name not in known:
                self.add(f"{place}.{name}" if place else str(name), "unknown name", name, meant(name, known))
        return True

    @contextmanager
    def at(self, place: str) -> Iterator[None]:
        """Goes on after an error met inside, told as being at this place."""
        try:
            yield
        except RaylithError as e:
            for p in e.problems:
                if p["file"]:  # it has a place of its own in there
                    self.found.append(p)
                else:
                    inside = p["place"]
                    where = place + ("." if place and inside and not inside.startswith("[") else "") + inside
                    self.add(where, p["reason"], p["given"], p["hint"])
        except OSError as e:
            self.add(place, str(e))

    def wrong(self, *places: str) -> bool:
        """Whether something is wrong at one of these places or inside."""
        return any(p["place"] == place or p["place"].startswith((f"{place}.", f"{place}["))
                   for p in self.found for place in places)

    def tell(self) -> None:
        if self.found:
            raise _refusal(self.found)


def _join(place: str, name: str) -> str:
    return f"{place}.{name}" if place and name else place or name


def _refused(function: Callable[..., Any], values: dict[str, Any], error: Exception) -> str:
    """The argument that the engine could not read. It reads them in the order of its signature and stops at the first wrong one:
    something that nobody can read, put in the place of a later one, changes nothing."""
    last = ""
    for name in inspect.signature(function).parameters:
        if name in values:
            try:
                function(**{**values, name: object()})
            except Exception as other:
                if (type(other), str(other)) == (type(error), str(error)):
                    continue
            last = name
    return last


def told(place: str, function: Callable[..., Any], **values: Any) -> Any:
    """Calls the engine; its errors say where the wrong value is."""
    found = Problems()
    try:
        return function(**values)
    except RaylithError as e:
        name, _, reason = str(e).partition(" ")
        with found.at(_join(place, name) if name in values else place):
            raise RaylithError(reason) if name in values else e
    except (TypeError, ValueError, OverflowError) as e:
        # The engine notes which argument it was reading.
        notes = " ".join(getattr(e, "__notes__", []))
        name = next((n for n in values if f"'{n}'" in f"{notes} {e}"), "")
        if not name and sys.version_info < (3, 11):  # errors carry no note yet
            name = _refused(function, values, e)
        reason = str(e).replace("must be real number, not str", "must be a number")
        found.add(_join(place, name), f"{reason}, got {values[name]!r}" if name else reason,
                  values.get(name))
    return found.tell()


def located(error: RaylithError, text: str, file: str | None = None) -> RaylithError:
    """The same error with the file and the lines."""
    found = [p if p["file"] else {**p, "file": file, "line": p["line"] or _line(text, p["place"])} for p in error.problems]
    found.sort(key=lambda p: (p["file"] != file, p["line"] or 0))
    return _refusal(found)
