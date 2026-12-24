"""The `raylith` command."""
from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

from ._raylith import (
    Camera,
    Catalog,
    RaylithError,
    Rock,
    __version__,
    _dump,
    _parse,
    _source,
    minerals,
    rocks,
)
from . import measure
from .files import NUMBERED, map_kind, ranks, save_image, save_map, save_table
from .simulation import MAPS, Simulation
from .solid import save_solid


def _rock(name: str) -> Rock:
    return Rock.open(name) if Path(name).suffix in (".yml", ".yaml", ".json") else Rock(name)


def _change(text: str) -> dict:
    """`damage.cracks=0.3` to {"damage": {"cracks": 0.3}}."""
    path, found, value = text.partition("=")
    if not found:
        raise RaylithError(f"--set needs NAME=VALUE, got '{text}'")
    change = _parse(value)
    for name in reversed(path.split(".")):
        change = {name: change}
    return change


def _list(a: argparse.Namespace) -> None:
    print("\n".join(rocks() if a.what == "rocks" else minerals()))


def _show(a: argparse.Namespace) -> None:
    text = _source(a.name)
    if text is None and a.name in minerals():
        text = _dump({a.name: Catalog().entry(a.name)})
    if text is None:
        text = _rock(a.name).to_yaml()  # its complete form, or a message with the closest name
    print(text, end="" if text.endswith("\n") else "\n")


def _check(a: argparse.Namespace) -> None:
    for path in a.files:
        text = Path(path).read_text(encoding="utf-8")
        try:
            data = _parse(text)
        except RaylithError as e:
            raise RaylithError(f"{path}: {e}") from None
        whole = isinstance(data, dict) and "rocks" in data
        print(f"{path}: {Simulation.open(path) if whole else Rock.open(path)}")


def _render(a: argparse.Namespace) -> None:
    rock = _rock(a.rock)
    for change in a.set:
        rock = rock.replace(**_change(change))
    if a.vary:
        rock = rock.vary(a.vary, a.seed)
    cut = {name: getattr(a, name) for name in
           ("width", "height", "pixel_um", "seed", "thickness_um", "supersample")}
    section = rock.cut(**cut)
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    recipe = rock.to_dict()
    for mode in a.mode:
        for angle in a.stage_deg:
            view = {"mode": mode, "stage_deg": angle, "plate_nm": a.plate_nm,
                    "exposure": a.exposure, "defocus_um": a.defocus_um}
            camera = None if a.ideal else Camera(seed=a.seed)
            # The picture carries what is needed to make it again.
            note = json.dumps({
                "raylith": __version__, "cut": cut, "view": view,
                "camera": camera and camera.to_dict(), "rock": recipe,
            })
            path = out / f"{rock.name}_{mode}_{angle:g}.png"
            save_image(path, section.image(**view, camera=camera, bits=a.bits), note)
            print(path)
    for name in a.maps:
        values = getattr(section, f"{name}_map")()
        path = out / f"{rock.name}_{name}.{map_kind(name)}"
        if name in NUMBERED:
            values = ranks(values)
        elif name == "mineral":
            print("mineral:", ", ".join(f"{k} {m}" for k, m in enumerate(section.minerals)))
        save_map(path, name, values)
        print(path)
    if a.stats:
        table = section.grains()
        table["grain"] = ranks(table["grain"])
        path = out / f"{rock.name}_grains.csv"
        save_table(path, table)
        print(path)
        _print_stats(section.stats())
    for asked in a.measure:
        name, _, options = asked.partition("=")
        path = out / f"{rock.name}_{name}.json"
        path.write_text(json.dumps(measure.run(section, name, _parse(options) if options else {}), indent=1) + "\n",
                        encoding="utf-8")
        print(path)
    for kind in () if a.solid is None else a.solid or ("html",):
        path = out / f"{rock.name}_solid.{kind}"
        save_solid(path, section, camera=None if a.ideal else Camera(seed=a.seed))
        print(path)


def _print_stats(stats: dict) -> None:
    print(f"{'':20}{'share':>8}{'grains':>8}   diameter in um (10, 50, 90 %)")
    for name, s in [*stats["minerals"].items(), ("all grains", stats["all"])]:
        d = s["diameter_um"]
        sizes = "  ".join(f"{d[k]:.0f}" for k in ("d10", "d50", "d90")) if d else ""
        print(f"{name:20}{s['share']:8.1%}{s['grains']:8}   {sizes}")
    print(", ".join(f"{name} {stats[name]:.1%}" for name in ("pores", "matrix", "cracks")))
    whole = stats["all"]
    if whole["diameter_um"]:
        print(f"sorting {whole['diameter_um']['sorting']:.2f} phi")
    if whole["fabric"]:
        print(f"main direction {whole['fabric']['direction_deg']:.0f} degrees, "
              f"strength {whole['fabric']['strength']:.2f} (0 to 1)")
    if stats["neighbors"] is not None:
        print(f"{stats['neighbors']:.1f} neighbours per grain")
    print(f"contacts {stats['contacts_mm_per_mm2']:.1f} mm per mm2")


def _run(a: argparse.Namespace) -> None:
    simulation = Simulation.open(a.file)
    if a.count is not None:
        folder = Path(a.file).parent
        simulation = Simulation({**simulation.data, "count": a.count}, folder)

    def progress(done: int, count: int) -> None:
        if sys.stderr.isatty() or done == count:
            print(f"\r{done} / {count}", end="\n" if done == count else "", file=sys.stderr)

    simulation.run(a.out, progress)


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="raylith", description="Artificial thin sections of rocks, computed from the physics of light."
    )
    parser.add_argument("--version", action="version", version=f"raylith {__version__}")
    commands = parser.add_subparsers(required=True, metavar="COMMAND")

    def command(name: str, function, about: str) -> argparse.ArgumentParser:
        new = commands.add_parser(name, help=about, description=about)
        new.set_defaults(function=function)
        return new

    c = command("list", _list, "Names of the rocks or minerals available.")
    c.add_argument("what", choices=("rocks", "minerals"))

    c = command("show", _show, "Prints a recipe, a mineral, or the settings of the engine.")
    c.add_argument("name", help="a rock, a mineral, a recipe file, or 'settings'")

    c = command("check", _check, "Checks rock or simulation files without computing images.")
    c.add_argument("files", nargs="+", metavar="FILE")

    c = command("render", _render, "Makes a few images of one rock.")
    c.add_argument("rock", help="a rock or a recipe file")
    c.add_argument("--mode", nargs="+", choices=("ppl", "xpl", "rl"), default=["ppl", "xpl"])
    c.add_argument("--stage-deg", nargs="+", type=float, default=[0.0], metavar="ANGLE")
    c.add_argument("--out", default=".", help="folder of the images")
    c.add_argument("--width", type=int, default=1000)
    c.add_argument("--height", type=int, default=1000)
    c.add_argument("--pixel-um", type=float, default=2.0)
    c.add_argument("--thickness-um", type=float, default=30.0)
    c.add_argument("--supersample", type=int, default=2)
    c.add_argument("--seed", type=int, default=0)
    c.add_argument("--vary", type=float, default=0.0, help="another sample of the same rock type: 0.2 drifts by 20 %%")
    c.add_argument("--plate-nm", type=float)
    c.add_argument("--exposure", type=float)
    c.add_argument("--defocus-um", type=float, default=5.5)
    c.add_argument("--bits", type=int, choices=(8, 16), default=8, help="levels of the images")
    c.add_argument("--ideal", action="store_true", help="without the defects of a camera")
    c.add_argument("--maps", nargs="+", choices=MAPS, default=[], help="exact maps to write")
    c.add_argument("--stats", action="store_true", help="measures the minerals and every grain")
    c.add_argument("--measure", nargs="+", default=[], metavar="NAME[=OPTIONS]",
                   help=f"writes a measure as JSON: {', '.join(measure.MEASURES)}. Options are those of Python, as in "
                        "'point_count={points: 500}'")
    c.add_argument("--solid", nargs="*", choices=("html", "glb", "vtp"), metavar="FORMAT",
                   help="the rock around the slide in three dimensions: html (a page to look at), glb (Blender), "
                        "vtp (ParaView)")
    c.add_argument("--set", action="append", default=[], metavar="NAME=VALUE",
                   help="changes the recipe, as in settings.light.lamp=halogen; can be repeated")

    c = command("run", _run, "Makes a whole simulation; run again to go on after a stop.")
    c.add_argument("file")
    c.add_argument("--out", required=True, help="folder of the results")
    c.add_argument("--count", type=int, help="number of samples, instead of the one in the file")
    return parser


def main(arguments: list[str] | None = None) -> int:
    a = _parser().parse_args(arguments)
    try:
        a.function(a)
    except (RaylithError, FileNotFoundError, IsADirectoryError) as e:
        print(f"raylith: {e}", file=sys.stderr)
        return 2
    except BrokenPipeError:
        # The reader closed early, as `raylith show settings | head` does.
        sys.stderr.close()
    except (OSError, RuntimeError) as e:
        print(f"raylith: {e}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        return 130
    return 0
