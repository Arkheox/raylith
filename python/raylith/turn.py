"""Moving pictures: the rotating stage, and a dive through the rock."""
from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path
from typing import Any, Literal

import numpy as np
from PIL import Image

from ._raylith import Camera, RaylithError, ThinSection
from .colors import check_colors, paint
from .progress import step
from .scanner import scan, window

#: Slides of a dive computed together.
BATCH = 6
FORMATS = (".mp4", ".gif", ".webp", ".png")


def _ffmpeg() -> str:
    """The program that writes films: the one of the package `imageio-ffmpeg`, or the one of the computer."""
    try:
        from imageio_ffmpeg import get_ffmpeg_exe
        return get_ffmpeg_exe()
    except (ImportError, RuntimeError):
        found = shutil.which("ffmpeg")
    if not found:
        raise RaylithError("films in .mp4 need a package: pip install \"raylith[mp4]\". Without it, choose .webp or .gif")
    return found


def _save_mp4(path: Path, frames: list[Image.Image], program: str, frame_ms: int, quality: int) -> None:
    """H.264 in a file that every player and slide show opens."""
    width, height = frames[0].size
    command = [program, "-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24", "-s", f"{width}x{height}",
               "-r", f"1000/{frame_ms}", "-i", "-",
               # Players want even sides, and colours told in the usual way for films.
               "-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2,scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
               "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv",
               "-c:v", "libx264", "-crf", str(round(51 - 0.39 * quality)), "-movflags", "+faststart", "-f", "mp4"]
    # Written aside first: a failure leaves no broken film, nor takes the place of a good one.
    part = path.with_name(path.name + ".part")
    try:
        done = subprocess.run([*command, str(part.absolute())], input=b"".join(f.tobytes() for f in frames), capture_output=True)
        if done.returncode:
            raise RaylithError(f"the film could not be written: {done.stderr.decode(errors='replace').strip()}")
        part.replace(path)
    finally:
        part.unlink(missing_ok=True)


def _program(path: Path) -> str:
    """Checks the name of a moving picture. What writes films is found before anything is computed."""
    if path.suffix not in FORMATS:
        raise RaylithError(f"a moving picture must end with {', '.join(FORMATS)}, got '{path.name}'")
    return _ffmpeg() if path.suffix == ".mp4" else ""


def _save_frames(path: Path, frames: list[Image.Image], program: str, frame_ms: int, quality: int) -> None:
    with step("film"):
        _write_frames(path, frames, program, frame_ms, quality)


def _write_frames(path: Path, frames: list[Image.Image], program: str, frame_ms: int, quality: int) -> None:
    if program:
        _save_mp4(path, frames, program, frame_ms, quality)
        return
    more: dict[str, Any] = {"quality": quality} if path.suffix == ".webp" else {}
    if path.suffix == ".gif":  # one palette for all, or colours would flicker
        sheet = Image.fromarray(np.hstack([np.asarray(f)[::4, ::4] for f in frames]))
        palette = sheet.quantize(256)
        frames = [f.quantize(palette=palette) for f in frames]
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=frame_ms, loop=0, **more)


def save_turn(
    path: str | os.PathLike[str],
    section: ThinSection,
    mode: Literal["ppl", "xpl", "rl"] = "xpl",
    *,
    step_deg: float = 5.0,
    turn_deg: float = 360.0,
    frame_ms: int = 80,
    turn_image: bool = True,
    camera: Camera | None = Camera(),
    quality: int = 85,
    **view: Any,
) -> None:
    """Turns the stage and writes what the eyepiece shows: `.mp4` (a film, for slides and phones; needs
    `pip install "raylith[mp4]"`), `.webp` (light, full colours), `.gif` (opens everywhere, 256
    colours) or `.png` (animated, exact, heavy).

    One picture every `step_deg`, over `turn_deg`, each shown `frame_ms`. With `turn_image`, the rock turns in a round field, as
    under the microscope; without it the rock stays still and only its colours change, which compares better. `view` takes the
    other arguments of `ThinSection.image`: `plate_nm`, `exposure`, `defocus_um`, `analyzer_offset_deg`.
    """
    path = Path(path)
    program = _program(path)
    if not step_deg > 0 or not abs(turn_deg) >= step_deg or frame_ms < 1:
        raise RaylithError("step_deg and frame_ms must be above 0, and turn_deg at least one step")
    if not 1 <= quality <= 100:
        raise RaylithError(f"quality must be from 1 to 100, got {quality}")
    if turn_image and isinstance(view.get("plate_nm"), (list, tuple)):
        raise RaylithError("a wedge stays still while the rock turns: take turn_image=False, or a plate")
    frames = []
    angles = np.arange(0, abs(turn_deg) - 1e-6, step_deg) * np.sign(turn_deg)
    with step("turn", len(angles)) as told:
        for angle in angles:
            frame = Image.fromarray(section.image(mode, float(angle), camera=camera, **view))
            if turn_image:
                side = min(frame.size)
                # Angles go from x to y, down in the image: clockwise for the eye.
                frame = frame.rotate(-angle, Image.Resampling.BICUBIC)
                left, top = (frame.width - side) // 2, (frame.height - side) // 2
                field = np.array(frame.crop((left, top, left + side, top + side)))
                y, x = np.mgrid[:side, :side] - (side - 1) / 2
                field[np.hypot(x, y) > side / 2] = 0
                frame = Image.fromarray(field)
            frames.append(frame)
            told.tick()
    _save_frames(path, frames, program, frame_ms, quality)


def _through_cubes(section: ThinSection, mode: str, axis: int, places: np.ndarray, depth_um: float, colors: dict[str, str] | None,
                   view: dict[str, Any]) -> list[Image.Image]:
    """Pictures of a dive, taken from the rock in small cubes: of the size of a pixel, or larger if they would be too many."""
    height, width = section.grain_map().shape
    pixels = width * height * depth_um / section.pixel_um
    step = section.pixel_um * max(1.0, (pixels / 150e6) ** (1 / 3))
    if mode == "scan":
        block = scan(section, **{"depth_um": depth_um, "step_um": step, **view})
        low, high = window(block)
        shown = np.clip((block["grey"] - low) / max(high - low, 1e-9) * 255, 0, 255).astype(np.uint8)
    else:
        if view:
            raise RaylithError(f"mode 'mineral' does not take {', '.join(view)}")
        block = section.volume(depth_um=depth_um, step_um=step)
        shown = block["mineral"]
    if axis == 2:
        places = 0.5 * depth_um - places
    ranks = np.clip((places / block["step_um"]).astype(int), 0, shown.shape[(2, 1, 0)[axis]] - 1)
    names = dict(enumerate(block["minerals"]))
    chosen = check_colors(colors or {}, block["minerals"])
    frames = []
    for k in ranks:
        # Seen as the slides cut there are: the side looks from the right.
        layer = shown[k] if axis == 2 else shown[:, k] if axis == 1 else shown[:, ::-1, k]
        picture = np.ascontiguousarray(layer) if mode == "scan" else paint("mineral", layer, names, colors=chosen)[0]
        frames.append(Image.fromarray(picture).convert("RGB"))
    return frames


def save_dive(
    path: str | os.PathLike[str],
    section: ThinSection,
    mode: Literal["ppl", "xpl", "rl", "mineral", "scan"] = "xpl",
    *,
    direction: Literal["top", "front", "side"] = "top",
    length_um: float | None = None,
    step_um: float = 10.0,
    depth_um: float | None = None,
    frame_ms: int = 70,
    back: bool = True,
    stage_deg: float = 0.0,
    camera: Camera | None = Camera(),
    colors: dict[str, str] | None = None,
    quality: int = 85,
    **view: Any,
) -> None:
    """Goes through the rock, slide after slide, and writes the film: `.mp4` (needs `pip install "raylith[mp4]"`), `.webp`, `.gif`
    or `.png`, as `save_turn`. Grains come in, grow, shrink and go.

    Each picture is a true thin section of the same rock, `step_um` further than the one before, over `length_um` (400 by default,
    or all the rock if there is less) around the middle. `direction`: "top" goes down from slide to slide; "front" and "side" cut
    the other faces of the block, see `ThinSection.across`, and `depth_um` is how deep this block is: `length_um` for "top", the
    height of the image otherwise. With `back`, the film returns to its start, to play without a jump.

    `mode` "ppl", "xpl" and "rl" take as long as so many images, and `view` holds the other arguments of `ThinSection.image`. Two more
    come from the rock in small cubes, several times faster: "mineral", in flat colours, those of `raylith.colors` or your `colors`; and "scan", in
    the grey of an X-ray scanner, where `view` holds those of `raylith.scan`.
    """
    path = Path(path)
    program = _program(path)
    if mode not in ("ppl", "xpl", "rl", "mineral", "scan"):
        raise RaylithError(f"mode must be 'ppl', 'xpl', 'rl', 'mineral' or 'scan', got {mode!r}")
    if direction not in ("top", "front", "side"):
        raise RaylithError(f"direction must be 'top', 'front' or 'side', got {direction!r}")
    if not step_um > 0 or frame_ms < 1 or (length_um is not None and not length_um >= step_um):
        raise RaylithError("step_um and frame_ms must be above 0, and length_um at least one step")
    if not 1 <= quality <= 100:
        raise RaylithError(f"quality must be from 1 to 100, got {quality}")
    height, width = section.grain_map().shape
    sides = [width * section.pixel_um, height * section.pixel_um]
    if direction == "top":
        length = 400.0 if length_um is None else length_um
        depth = length if depth_um is None else depth_um
        room, axis = depth, 2
    else:
        axis = 1 if direction == "front" else 0
        room = sides[axis]
        length = min(400.0, room) if length_um is None else length_um
        depth = sides[1] if depth_um is None else depth_um
    if length > room * (1 + 1e-9):
        raise RaylithError(f"the block is {room:g} um long that way: length_um is {length:g}")
    middle = np.array([sides[0] / 2, sides[1] / 2, 0.0])
    count = int(length / step_um + 1e-6) + 1
    points = np.tile(middle, (count, 1))
    points[:, axis] += (np.arange(count) - (count - 1) / 2) * step_um * (-1 if axis == 2 else 1)
    if mode in ("mineral", "scan"):
        with step("dive"):
            frames = _through_cubes(section, mode, axis, points[:, axis], depth, colors, view)
        _save_frames(path, frames + frames[-2:0:-1] if back else frames, program, frame_ms, quality)
        return
    way: Any = (0, 90) if direction == "top" else direction
    frames = []
    with step("dive", count) as told:
        for start in range(0, count, BATCH):  # a few at a time, to spare the memory
            for slide in section.across(way, through_um=points[start : start + BATCH].tolist(), depth_um=depth):
                frames.append(Image.fromarray(slide.image(mode, stage_deg, camera=camera, **view)))
                told.tick()
    if back:
        frames += frames[-2:0:-1]
    _save_frames(path, frames, program, frame_ms, quality)
