"""The rock around the slide in small cubes, as a scanner gives it, for Python, Fiji and ParaView."""
from __future__ import annotations

import base64
import os
import struct
import zlib
from pathlib import Path
from typing import Any, Literal
from xml.sax.saxutils import escape

import numpy as np

from ._raylith import RaylithError, ThinSection
from .files import _need, ranks

FORMATS = (".npz", ".tif", ".vti")


def _vti(volume: dict[str, Any]) -> bytes:
    """VTK image, in micrometres and in the frame of the `.vtp` files: z upwards, the slide between 0 and its thickness."""
    layers, rows, columns = volume["mineral"].shape
    step = volume["step_um"]

    def array(values: np.ndarray, kind: str, label: str) -> str:
        data = values[::-1].astype(values.dtype.newbyteorder("<")).tobytes()
        size = 1 << 20
        blocks = [zlib.compress(data[i : i + size], 6) for i in range(0, len(data), size)]
        head = struct.pack(f"<{3 + len(blocks)}Q", len(blocks), size, len(data) % size, *map(len, blocks))
        text = (base64.b64encode(head) + base64.b64encode(b"".join(blocks))).decode()
        return f'<DataArray type="{kind}" Name="{label}" format="binary">{text}</DataArray>'

    legend = " ".join(f"{k}={m}" for k, m in enumerate(volume["minerals"])).replace("--", "- -")
    extent = f"0 {columns} 0 {rows} 0 {layers}"
    return "\n".join([
        '<?xml version="1.0"?>',
        f"<!-- {escape(legend)} -->",
        '<VTKFile type="ImageData" version="1.0" byte_order="LittleEndian" header_type="UInt64" '
        'compressor="vtkZLibDataCompressor">',
        f'<ImageData WholeExtent="{extent}" Origin="0 0 {volume["top_um"] - layers * step!r}" Spacing="{step!r} {step!r} {step!r}">',
        f'<Piece Extent="{extent}"><CellData Scalars="mineral">',
        array(volume["mineral"], "UInt8", "mineral"),
        array(volume["grain"], "UInt32", "grain"),
        "</CellData></Piece></ImageData></VTKFile>",
    ]).encode()


def save_volume(
    path: str | os.PathLike[str],
    section: ThinSection,
    *,
    kind: Literal["mineral", "grain"] = "mineral",
    depth_um: float | None = None,
    step_um: float | None = None,
    particles: bool = False,
    most_cubes: int = 500_000_000,
) -> dict[str, Any]:
    """Writes the rock around a section in small cubes, and gives them back. The name chooses the format: .npz for Python,
    with all that `ThinSection.volume` gives; .vti for ParaView, with the minerals and the grains; .tif for Fiji and other programs of
    images, one page for each layer from the top, which holds the minerals or the grains, as `kind` says. In a
    .tif, grains are numbered again without gaps when there are too many for 16 bits. See `ThinSection.volume` for the other values."""
    path = Path(path)
    if path.suffix not in FORMATS:
        raise RaylithError(f"{path.name}: the name must end with .npz, .tif or .vti")
    if kind not in ("mineral", "grain"):
        raise RaylithError(f"kind must be 'mineral' or 'grain', got {kind!r}")
    tifffile = _need("tifffile", "tiff") if path.suffix == ".tif" else None
    volume = section.volume(depth_um=depth_um, step_um=step_um, particles=particles, most_cubes=most_cubes)
    if path.suffix == ".npz":
        np.savez_compressed(path, **volume)
    elif path.suffix == ".vti":
        path.write_bytes(_vti(volume))
    else:
        values = volume[kind]
        if kind == "grain":
            values = values if values.max(initial=0) <= 65535 else ranks(values)
            if values.max(initial=0) > 65535:
                raise RaylithError(f"{path.name}: too many grains for a .tif, choose .npz or .vti")
            values = values.astype(np.uint16)
        step = volume["step_um"]
        about = {"axes": "ZYX", "spacing": step, "unit": "um"}
        if kind == "mineral":
            about["Info"] = "\n".join(f"{code} = {name}" for code, name in enumerate(volume["minerals"]))
        assert tifffile is not None
        tifffile.imwrite(path, values, imagej=True, resolution=(1 / step, 1 / step), metadata=about)
    return volume
