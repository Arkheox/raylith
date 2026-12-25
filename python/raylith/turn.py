"""The rotating stage, as a moving picture."""
from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path
from typing import Any, Literal

import numpy as np
from PIL import Image

from ._raylith import Camera, RaylithError, ThinSection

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
    if path.suffix not in FORMATS:
        raise RaylithError(f"a moving picture must end with {', '.join(FORMATS)}, got '{path.name}'")
    if not step_deg > 0 or not abs(turn_deg) >= step_deg or frame_ms < 1:
        raise RaylithError("step_deg and frame_ms must be above 0, and turn_deg at least one step")
    if not 1 <= quality <= 100:
        raise RaylithError(f"quality must be from 1 to 100, got {quality}")
    if turn_image and isinstance(view.get("plate_nm"), (list, tuple)):
        raise RaylithError("a wedge stays still while the rock turns: take turn_image=False, or a plate")
    program = _ffmpeg() if path.suffix == ".mp4" else ""  # told before computing
    frames = []
    for angle in np.arange(0, abs(turn_deg) - 1e-6, step_deg) * np.sign(turn_deg):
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
    if program:
        _save_mp4(path, frames, program, frame_ms, quality)
        return
    more: dict[str, Any] = {"quality": quality} if path.suffix == ".webp" else {}
    if path.suffix == ".gif":  # one palette for all, or colours would flicker
        sheet = Image.fromarray(np.hstack([np.asarray(f)[::4, ::4] for f in frames]))
        palette = sheet.quantize(256)
        frames = [f.quantize(palette=palette) for f in frames]
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=frame_ms, loop=0, **more)
