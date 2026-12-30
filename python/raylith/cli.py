"""The `raylith` command."""
from __future__ import annotations

import argparse
import difflib
import json
import shutil
import sys
import time
from pathlib import Path
from typing import Any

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
    fabrics,
    minerals,
    rocks,
)
from . import conoscopy, measure
from .colors import check_colors, color_map
from .ebsd import read_ebsd, save_ebsd
from .files import NUMBERED, map_kind, ranks, save_image, save_map, save_table
from .problems import located, problem
from .progress import show_progress, step
from .schema import schema
from .simulation import MAPS, Simulation
from .skill import SKILL, skill_text
from .solid import save_solid
from .scanner import save_scan
from .turn import save_dive, save_turn
from .volume import save_volume


def _rock(name: str) -> Rock:
    return Rock.open(name) if Path(name).suffix in (".yml", ".yaml", ".json") else Rock(name)


def _way(text: str) -> str | list[float]:
    """A name, or two angles."""
    if "," not in text:
        return text
    return [float(v) for v in text.split(",")]


def _change(text: str) -> dict:
    """`damage.cracks=0.3` to {"damage": {"cracks": 0.3}}."""
    path, found, value = text.partition("=")
    if not found:
        raise RaylithError(f"--set needs NAME=VALUE, got '{text}'")
    if path.partition("[")[0].partition(".")[0] == "phases":
        raise RaylithError("--set cannot change phases: write the recipe with `raylith show ROCK > my_rock.yml` and edit it")
    change = _parse(value)
    for name in reversed(path.split(".")):
        change = {name: change}
    return change


WELCOME = """Raylith makes thin sections of rocks, computed from the physics of light.

  raylith render granite --out images    two images, in the folder images
  raylith list rocks                     the rocks that come with Raylith
  raylith show granite > my_rock.yml     its recipe, to change and to render
  raylith run my_dataset.yml --out set   thousands of images, with the answers
  raylith render --help                  all that an image can come with
"""


def _welcome(a: argparse.Namespace) -> None:
    print(WELCOME, end="")


def _list(a: argparse.Namespace) -> None:
    names = {"rocks": rocks, "minerals": minerals, "fabrics": lambda: list(fabrics())}
    print("\n".join(names[a.what]()))


def _show(a: argparse.Namespace) -> None:
    text = _source(a.name)
    if text is None and a.name in minerals():
        text = _dump({a.name: Catalog().entry(a.name)})
    if text is None and a.name in fabrics():
        text = _dump({a.name: fabrics()[a.name]})
    if text is None:
        text = _rock(a.name).to_yaml()  # its complete form, or a message with the closest name
    print(text, end="" if text.endswith("\n") else "\n")


def _check(a: argparse.Namespace) -> int:
    results, wrong = [], False
    for path in a.files:
        problems: list[dict] = []
        content = None
        try:
            text = _read_text(path)
            try:
                data = _parse(text)
            except RaylithError as e:
                raise located(e, text, path) from None
            whole = isinstance(data, dict) and "rocks" in data
            content = str(Simulation.open(path) if whole else Rock.open(path))
        except (RaylithError, OSError, UnicodeDecodeError) as e:
            problems = e.problems if isinstance(e, RaylithError) else [{**problem("", str(e)), "file": path}]
            if not a.json:
                print(f"raylith: {e}", file=sys.stderr)
        else:
            if not a.json:
                print(f"{path}: {content}")
        wrong = wrong or bool(problems)
        results.append({"file": path, "valid": not problems, "content": content, "problems": problems})
    if a.json:
        print(json.dumps(results, indent=1, ensure_ascii=False))
    return 2 if wrong else 0


def _say(a: argparse.Namespace, text: str) -> None:
    """What the command gives goes to the standard output, what it is doing to the error output."""
    with a.shown.above():
        print(f"    {text}" if a.shown.live and sys.stdout.isatty() else text)


def _show_progress(a: argparse.Namespace) -> None:
    a.made = 0
    a.shown = show_progress(verbose=a.verbose, quiet=a.quiet, log=a.log, keys=True)


def _camera(a: argparse.Namespace) -> Camera | None:
    chosen = {name: getattr(a, name) for name in ("blur_um", "noise", "vignetting") if getattr(a, name) is not None}
    if a.ideal and chosen:
        raise RaylithError(f"--{next(iter(chosen)).replace('_', '-')} is a defect of the camera, and --ideal leaves them all out: keep one")
    return None if a.ideal else Camera(seed=a.seed, aperture=a.aperture, condenser=a.condenser, **chosen)


def _render(a: argparse.Namespace) -> None:
    # Told before anything is computed.
    _camera(a)
    measures = [(name, measure.check(name, _parse(options) if options else {}, "--measure"))
                for name, _, options in (asked.partition("=") for asked in a.measure)]
    rock = _rock(a.rock)
    for change in a.set:
        rock = rock.replace(**_change(change))
    if a.vary:
        rock = rock.vary(a.vary, a.seed)
    colors = check_colors(dict(c.partition("=")[::2] for c in a.color or ()), rock.to_dict().get("minerals") or ())
    if a.color is not None and not a.maps:
        raise RaylithError("--color needs --maps: the maps to show in colours")
    cut = {name: getattr(a, name) for name in
           ("width", "height", "pixel_um", "seed", "thickness_um", "supersample", "direction")}
    if a.three and a.direction is not None:
        raise RaylithError("--three already gives the front and the side: leave --direction out")
    if a.plate_nm is not None and len(a.plate_nm) > 2:
        raise RaylithError("--plate-nm takes one value, or two for a wedge")
    plate_nm = a.plate_nm[0] if a.plate_nm and len(a.plate_nm) == 1 else a.plate_nm
    if a.three and any(v is not None for v in (a.solid, a.volume, a.scan, a.dive)):
        raise RaylithError("--solid, --volume, --scan and --dive show the whole block already: ask for them without --three")
    _show_progress(a)
    a.shown.title(f"{rock.name}, {a.width} x {a.height} pixels, {a.width * a.pixel_um / 1000:.3g} x {a.height * a.pixel_um / 1000:.3g} mm, "
                  f"seed {a.seed}")
    if a.three:
        del cut["direction"]
        for face, section in zip(("top", "front", "side"), rock.cut_three(**cut)):
            _write(a, rock, section, f"{rock.name}_{face}", {**cut, "face": face}, measures, colors, plate_nm)
    else:
        _write(a, rock, rock.cut(**cut), rock.name, cut, measures, colors, plate_nm)
    a.shown.end(_files(a.made), Path(a.out).resolve())
    if not a.maps:
        a.shown.hint("\nThe same command can give more:\n  --maps mineral --color   what each crystal is\n"
                     "  --stats                  the share and the size of each mineral\n  --turn webp              the stage that turns")


def _files(count: int) -> str:
    return f"{count} file{'s' * (count != 1)}"


def _write(a: argparse.Namespace, rock: Rock, section: ThinSection, title: str, cut: dict[str, Any],
           measures: list[tuple[str, Any]], colors: dict[str, str], plate_nm: Any) -> None:
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    recipe = rock.to_dict()

    def made(path: Path) -> None:
        a.made += 1
        _say(a, str(path))

    for mode in a.mode:
        for angle in a.stage_deg:
            view = {"mode": mode, "stage_deg": angle, "plate_nm": plate_nm,
                    "exposure": a.exposure, "defocus_um": a.defocus_um, "analyzer_offset_deg": a.analyzer_offset_deg}
            camera = _camera(a)
            # The picture carries what is needed to make it again.
            note = json.dumps({
                "raylith": __version__, "cut": cut, "view": view,
                "camera": camera and camera.to_dict(), "rock": recipe,
            })
            path = out / f"{title}_{mode}_{angle:g}.png"
            save_image(path, section.image(**view, camera=camera, bits=a.bits), note)
            made(path)
    for kind in () if a.turn is None else a.turn or ("gif",):
        for mode in a.mode:
            path = out / f"{title}_{mode}_turn.{kind}"
            save_turn(path, section, mode, step_deg=a.turn_step_deg, turn_image=not isinstance(plate_nm, list),
                      plate_nm=plate_nm, exposure=a.exposure, defocus_um=a.defocus_um,
                      analyzer_offset_deg=a.analyzer_offset_deg, camera=_camera(a))
            made(path)
    for kind in () if a.dive is None else a.dive or ("webp",):
        path = out / f"{title}_{a.dive_view}_dive.{kind}"
        light = {"plate_nm": plate_nm, "exposure": a.exposure, "defocus_um": a.defocus_um, "analyzer_offset_deg": a.analyzer_offset_deg}
        more: dict[str, Any] = {"scan": {"energy_kev": a.energy_kev, "seed": a.seed}, "mineral": {}}.get(a.dive_view, light)
        save_dive(path, section, a.dive_view, direction=a.dive_direction, length_um=a.dive_length_um, step_um=a.dive_step_um,
                  stage_deg=a.stage_deg[0], camera=_camera(a), colors=colors, **more)
        made(path)
    for column, row in a.conoscopy:
        for angle in a.stage_deg:
            path = out / f"{title}_figure_{column}_{row}_{angle:g}.png"
            save_image(path, section.interference_figure(column, row, angle, exposure=a.exposure, bits=a.bits,
                                                         camera=_camera(a) if a.figure_camera else None), "")
            made(path)
    if a.figures:
        plate = None if isinstance(plate_nm, list) else plate_nm
        truths = []
        with step("figures"):
            found = conoscopy.figures(section, pick=a.figures, stage_deg=a.stage_deg, plate_nm=plate, exposure=a.exposure,
                                     seed=a.seed, bits=a.bits, camera=_camera(a) if a.figure_camera else None)
        for k, figure in enumerate(conoscopy.renumbered(found, section.grain_map()), start=1):
            path = out / f"{title}_figure_{k}.png"
            save_image(path, figure.image)
            truths.append({"file": path.name, **figure.truth})
            made(path)
        path = out / f"{title}_figures.json"
        path.write_text(json.dumps(truths, indent=1) + "\n", encoding="utf-8")
        made(path)
    if a.ebsd:
        path = out / f"{title}.ctf"
        save_ebsd(path, section)
        made(path)
    for name in a.maps:
        values = getattr(section, f"{name}_map")()
        path = out / f"{title}_{name}.{map_kind(name)}"
        if name in NUMBERED:
            values = ranks(values)
        elif name == "mineral":
            codes_path = out / f"{title}_labels.json"
            codes = {m: k for k, m in enumerate(section.minerals)}
            codes_path.write_text(json.dumps(codes, indent=1) + "\n", encoding="utf-8")
            _say(a, "mineral: " + ", ".join(f"{k} {m}" for m, k in codes.items()))
            made(codes_path)
        save_map(path, name, values)
        made(path)
        if a.color is not None:
            path = out / f"{title}_{name}_color.png"
            save_image(path, color_map(section, name, colors=colors))
            made(path)
    if a.stats:
        with step("statistics"):
            table = section.grains()
        table["grain"] = ranks(table["grain"])
        path = out / f"{title}_grains.csv"
        save_table(path, table)
        made(path)
        stats = section.stats()
        with a.shown.above():
            _print_stats(stats)
    for name, options in measures:
        path = out / f"{title}_{name}.json"
        with step("measures"):
            told = measure.run(section, name, options)
        path.write_text(json.dumps(told, indent=1) + "\n", encoding="utf-8")
        made(path)
    for kind in () if a.solid is None else a.solid or ("html",):
        path = out / f"{title}_solid.{kind}"
        with step("solid"):
            save_solid(path, section, camera=_camera(a))
        made(path)
    for form in () if a.scan is None else a.scan or ("tif",):
        path = out / f"{title}_scan.{form}"
        with step("scan"):
            scanned = save_scan(path, section, depth_um=a.volume_depth_um, step_um=a.volume_step_um, energy_kev=a.energy_kev, seed=a.seed)
        made(path)
        _say(a, "per cm: " + ", ".join(f"{name} {value:.3g}" for name, value in scanned["attenuation_per_cm"].items()))
    for form in () if a.volume is None else a.volume or ("npz",):
        path = out / f"{title}_volume{'_mineral' if form == 'tif' else ''}.{form}"
        with step("volume"):
            volume = save_volume(path, section, depth_um=a.volume_depth_um, step_um=a.volume_step_um)
        made(path)
        if form == "tif":  # it holds one thing only
            path = out / f"{title}_volume_grain.tif"
            save_volume(path, section, kind="grain", depth_um=a.volume_depth_um, step_um=a.volume_step_um)
            made(path)
        _say(a, "mineral: " + ", ".join(f"{k} {name}" for k, name in enumerate(volume["minerals"]) if (volume["mineral"] == k).any()))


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
        print(f"shape of the grains: main direction {whole['fabric']['direction_deg']:.0f} degrees, "
              f"strength {whole['fabric']['strength']:.2f} (0 to 1)")
    turned = ", ".join(f"{name} {s['lattice']['j_index']:.1f}" for name, s in stats["minerals"].items()
                       if s["lattice"] and s["lattice"]["j_index"] is not None and s["lattice"]["grains"] >= 50)
    if turned:
        print(f"crystals turned alike (J index, 1 at random; minerals with 50 grains or more): {turned}")
    if stats["neighbors"] is not None:
        print(f"{stats['neighbors']:.1f} neighbours per grain")
    print(f"contacts {stats['contacts_mm_per_mm2']:.1f} mm per mm2")


def _schema(a: argparse.Namespace) -> None:
    print(json.dumps(schema(a.kind), indent=1))


def _skill(a: argparse.Namespace) -> None:
    if a.to is None:
        print(skill_text("raylith"), end="")
        return
    place = Path(a.to) / SKILL.name
    shutil.copytree(SKILL, place, dirs_exist_ok=True)
    print(place)


def _studio(a: argparse.Namespace) -> None:
    from .studio.server import run

    run(Path(a.folder), port=a.port, browser=not a.no_browser)


def _mcp(a: argparse.Namespace) -> None:
    from .mcp import serve

    serve(a.folder, most_pixels=a.most_pixels, seconds=a.seconds, preview_px=a.preview_px)


def _run(a: argparse.Namespace) -> None:
    simulation = Simulation.open(a.file)
    if a.count is not None:
        folder = Path(a.file).parent
        simulation = Simulation({**simulation.data, "count": a.count}, folder)

    _show_progress(a)
    count = len(simulation)
    a.shown.title(f"{Path(a.file).name}, {count} section{'s' * (count != 1)}")
    before = _kept(a.out)
    if before:
        a.shown.title(f"Going on: {before} already in {Path(a.out).resolve()}")
    simulation.run(a.out)
    a.shown.end(f"{count} section{'s' * (count != 1)}", Path(a.out).resolve())
    a.shown.hint("\nLook at some images before you use them; manifest.jsonl tells how each one was made")


def _kept(out: str) -> int:
    """Sections that a simulation has already written in this folder."""
    book = Path(out) / "manifest.jsonl"
    return book.read_text(encoding="utf-8").count("\n") if book.is_file() else 0


def _stopped(a: argparse.Namespace) -> int:
    if a.function is _run:
        a.shown.warning(f"Stopped: {_kept(a.out)} sections kept in {Path(a.out).resolve()}")
        a.shown.title("The same command goes on from there")
    else:
        a.shown.warning(f"Stopped: {_files(a.made)} kept in {Path(a.out).resolve()}")
    return 130


def _missing(e: FileNotFoundError) -> str:
    """A file that is not there, in plain words, with the names that look like it."""
    if e.filename is None:
        return str(e)
    path = Path(e.filename)
    try:
        near = sorted(p.name for p in path.absolute().parent.iterdir() if p.suffix in (".yml", ".yaml", ".json", path.suffix))
    except OSError:
        return f"there is no folder '{path.absolute().parent}'"
    like = difflib.get_close_matches(path.name, near, 1)
    more = f": did you mean '{like[0]}'?" if like else f". It holds {', '.join(near[:8])}" if near else ""
    return f"there is no file '{path.name}' in {path.absolute().parent}{more}"


def _ebsd(a: argparse.Namespace) -> None:
    phase = int(a.phase) if a.phase.isdigit() else a.phase
    angles = read_ebsd(a.file, phase, most=a.most)
    rows = ",\n        ".join(str(row) for row in angles)
    print(f"lattice:\n  - spread_deg: {a.spread_deg:g}\n    euler_deg: [\n        {rows}]")


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="raylith", description="Artificial thin sections of rocks, computed from the physics of light."
    )
    parser.add_argument("--version", action="version", version=f"raylith {__version__}")
    parser.set_defaults(function=_welcome)
    commands = parser.add_subparsers(metavar="COMMAND")

    def command(name: str, function, about: str) -> argparse.ArgumentParser:
        new = commands.add_parser(name, help=about, description=about)
        new.set_defaults(function=function)
        return new

    def speech(c: argparse.ArgumentParser) -> None:
        how = c.add_mutually_exclusive_group()
        how.add_argument("--quiet", "-q", action="store_true", help="only the files made and the errors")
        how.add_argument("--verbose", "-v", action="store_true", help="each step, also those inside a film or a simulation")
        c.add_argument("--log", metavar="FILE", help="writes each step in this file too, with its date")

    c = command("list", _list, "Names of the rocks, minerals or published orientations of crystals available.")
    c.add_argument("what", choices=("rocks", "minerals", "fabrics"))

    c = command("show", _show, "Prints a recipe, a mineral, or the settings of the engine.")
    c.add_argument("name", help="a rock, a mineral, a fabric, a recipe file, or 'settings'")

    c = command("check", _check, "Checks rock or simulation files without computing images.")
    c.add_argument("files", nargs="+", metavar="FILE")
    c.add_argument("--json", action="store_true", help="the result as JSON: every mistake with its line, place, reason and hint")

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
    c.add_argument("--direction", type=_way, metavar="WAY",
                   help="cut another face of the rock: front, side, or two angles as 60,90: how far the slide leans, and where to")
    c.add_argument("--three", action="store_true",
                   help="cut three slides at right angles in one block, and write everything for each: top, front and side")
    c.add_argument("--seed", type=int, default=0)
    c.add_argument("--vary", type=float, default=0.0, help="another sample of the same rock type: 0.2 drifts by 20 %%")
    c.add_argument("--plate-nm", type=float, nargs="+", metavar="NM",
                   help="accessory plate: 530 for the red one; two values for a wedge, from left to right")
    c.add_argument("--exposure", type=float)
    c.add_argument("--defocus-um", type=float, default=5.5)
    c.add_argument("--bits", type=int, choices=(8, 16), default=8, help="levels of the images")
    c.add_argument("--ideal", action="store_true", help="without the defects of a camera")
    c.add_argument("--blur-um", type=float, help="blur of the lens: 0.7 as a rule")
    c.add_argument("--noise", type=float, help="grain of the camera, as a share of white: 0.006 as a rule")
    c.add_argument("--vignetting", type=float, help="light lost in the corners, as a share: 0.12 as a rule")
    c.add_argument("--analyzer-offset-deg", type=float, default=0.0, metavar="ANGLE", help="polarizers not quite crossed, by this angle")
    c.add_argument("--aperture", type=float, metavar="NA",
                   help="number engraved on the objective, such as 0.10 (4x), 0.25 (10x) or 0.65 (40x)")
    c.add_argument("--condenser", type=float, metavar="NA",
                   help="aperture of the light under the slide, set by its diaphragm; by default, that of the objective")
    c.add_argument("--turn", nargs="*", choices=("mp4", "gif", "webp", "png"), metavar="FORMAT",
                   help="the stage that turns, as a moving picture: gif (default), webp, png, or mp4 (pip install \"raylith[mp4]\")")
    c.add_argument("--turn-step-deg", type=float, default=5.0)
    c.add_argument("--dive", nargs="*", choices=("mp4", "gif", "webp", "png"), metavar="FORMAT",
                   help="a film that goes through the rock, slide after slide: webp (default), gif, png or mp4")
    c.add_argument("--dive-view", choices=("ppl", "xpl", "rl", "mineral", "scan"), default="xpl",
                   help="what it shows: a light (xpl as a rule), or, much faster, the minerals in flat colours or the grey of a scanner")
    c.add_argument("--dive-direction", choices=("top", "front", "side"), default="top",
                   help="down from slide to slide (top), or through another face")
    c.add_argument("--dive-length-um", type=float, help="how far it goes, around the middle: 400 as a rule")
    c.add_argument("--dive-step-um", type=float, default=10.0, help="from one picture to the next: 10 as a rule")
    c.add_argument("--conoscopy", nargs=2, type=int, action="append", default=[], metavar=("COLUMN", "ROW"),
                   help="interference figure of the crystal at a pixel; can be repeated")
    c.add_argument("--figure-camera", action="store_true", help="interference figures with the noise, blur and dust of a camera")
    c.add_argument("--figures", nargs="?", const="random", choices=conoscopy.PICKS, metavar="PICK",
                   help="interference figure of a grain of each mineral, with its sign, 2V and optic axes in a .json: "
                        "random (as a rule), largest, or optic_axis for the most telling")
    c.add_argument("--ebsd", action="store_true", help="orientation of the crystals as a .ctf file, for MTEX")
    c.add_argument("--maps", nargs="+", choices=MAPS, default=[], help="exact maps to write, as numbers")
    c.add_argument("--color", nargs="*", metavar="NAME=COLOR",
                   help="these maps in colours too, each with its legend, to look at them; quartz=#3d6fb6 changes a colour")
    c.add_argument("--stats", action="store_true", help="measures the minerals and every grain")
    c.add_argument("--measure", nargs="+", default=[], metavar="NAME[=OPTIONS]",
                   help=f"writes a measure as JSON: {', '.join(measure.MEASURES)}. Options are those of Python, as in "
                        "'point_count={points: 500}'")
    c.add_argument("--solid", nargs="*", choices=("html", "glb", "vtp"), metavar="FORMAT",
                   help="the rock around the slide in three dimensions: html (a page to look at), glb (Blender), "
                        "vtp (ParaView)")
    c.add_argument("--volume", nargs="*", choices=("npz", "tif", "vti"), metavar="FORMAT",
                   help="the rock around the slide in small cubes, as a scanner gives it: npz (Python), tif (Fiji), vti (ParaView)")
    c.add_argument("--scan", nargs="*", choices=("tif", "npz"), metavar="FORMAT",
                   help="the same block in grey, as an X-ray scanner (micro-CT) gives it: tif (Fiji), npz (Python, with the truth)")
    c.add_argument("--energy-kev", type=float, default=50.0, help="energy of the X-rays of --scan, from 10 to 200: 50 as a rule")
    c.add_argument("--volume-depth-um", type=float, help="height of this block; by default half the shortest side of the image")
    c.add_argument("--volume-step-um", type=float, help="side of a cube; by default 1/200 of the longest side of the image")
    c.add_argument("--set", action="append", default=[], metavar="NAME=VALUE",
                   help="changes the recipe, as in settings.light.lamp=halogen; can be repeated")

    speech(c)

    c = command("run", _run, "Makes a whole simulation; run again to go on after a stop.")
    c.add_argument("file")
    c.add_argument("--out", required=True, help="folder of the results")
    c.add_argument("--count", type=int, help="number of samples, instead of the one in the file")
    speech(c)

    c = command("ebsd", _ebsd, "Turns orientations measured on a real rock (.ctf) into the `lattice` of a recipe.")
    c.add_argument("file")
    c.add_argument("phase", help="mineral, by its name or its number in the file")
    c.add_argument("--most", type=int, default=1000, help="number of orientations kept")
    c.add_argument("--spread-deg", type=float, default=3.0, help="scatter around each of them")

    c = command("schema", _schema, "Prints the JSON Schema of a kind of file, for editors and programs.")
    c.add_argument("kind", choices=("rock", "simulation"))

    c = command("skill", _skill, "Prints the guide for AI agents, or installs it.")
    c.add_argument("--to", metavar="FOLDER", help="folder of the skills of the agent, such as ~/.claude/skills")

    c = command("studio", _studio, "Opens the studio in the browser: choose a rock, set it, look at it, save it. Nothing leaves this computer.")
    c.add_argument("--folder", default="raylith", help="the only place where the studio writes recipes and images")
    c.add_argument("--port", type=int, default=0, help="port on 127.0.0.1; a free one by default")
    c.add_argument("--no-browser", action="store_true", help="prints the address without opening the browser")

    c = command("mcp", _mcp, "Lets an AI application use Raylith, by the Model Context Protocol (standard input and output).")
    c.add_argument("--folder", default="raylith", help="the only place where files are read and written")
    c.add_argument("--most-pixels", type=int, default=4_000_000, help="largest section, before supersampling")
    c.add_argument("--seconds", type=float, default=45, help="longest time spent on a simulation by one call")
    c.add_argument("--preview-px", type=int, default=900, help="longest side of the images shown to the agent")
    return parser


def main(arguments: list[str] | None = None) -> int:
    a = _parser().parse_args(arguments)
    a.shown = None
    try:
        try:
            return _done(a)
        except BaseException:
            # Ctrl+C reaches the engine at once, which gives up, and Python a little later: here at the latest.
            time.sleep(0)
            raise
    except KeyboardInterrupt:
        return _stopped(a) if a.shown else 130
    finally:
        if a.shown:
            a.shown.stop()


def _done(a: argparse.Namespace) -> int:
    def wrong(text: str) -> None:
        if a.shown:
            a.shown.error(text)
        else:
            print(f"raylith: {text}", file=sys.stderr)

    try:
        return a.function(a) or 0
    except FileNotFoundError as e:
        wrong(_missing(e))
        return 2
    except IsADirectoryError as e:
        wrong(f"'{e.filename}' is a folder, not a file" if e.filename else str(e))
        return 2
    except RaylithError as e:
        wrong(str(e))
        return 2
    except BrokenPipeError:
        # The reader closed early, as `raylith show settings | head` does.
        sys.stderr.close()
    except (OSError, RuntimeError) as e:
        wrong(str(e))
        return 1
    return 0
