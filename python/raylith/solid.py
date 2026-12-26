"""The rock in three dimensions, in a page that any browser opens without a network."""
from __future__ import annotations

import base64
import io
import json
import os
import re
import struct
import zlib
from pathlib import Path
from typing import Any
from xml.sax.saxutils import escape

import numpy as np
from PIL import Image

from ._raylith import Camera, RaylithError, ThinSection

#: Colours of the minerals in a hand sample.
COLORS = {
    "quartz": "#c9ccd1", "orthoclase": "#d9a08c", "microcline": "#d58f78", "plagioclase": "#efece2",
    "calcite": "#f1e9d6", "muscovite": "#d9cfa4", "biotite": "#3a2a20", "hornblende": "#27382c",
    "augite": "#3f4f38", "orthopyroxene": "#6b5638", "olivine": "#93a53c", "garnet": "#8e2333",
    "epidote": "#8fa23a", "chlorite": "#4d7455", "penninite": "#4f7a62", "lizardite": "#5f8f6c", "antigorite": "#4c7f5e",
    "kyanite": "#6f95c4", "sillimanite": "#d8d4c4", "andalusite": "#c69a94", "staurolite": "#7a4a2b",
    "iddingsite": "#9a4a1c", "tourmaline": "#1f2430", "apatite": "#8fc0ae", "zircon": "#b5714a", "pyrite": "#cdb35a",
    "chalcopyrite": "#c99a3a", "bornite": "#8a5a7a", "tennantite": "#7d8287", "magnetite": "#33363b",
    "ilmenite": "#3d3a40", "galena": "#8d95a0", "sphalerite": "#7a5230", "glass": "#4a4038",
}
#: For a fragment of rock, or a mineral of the user's own.
OTHER = ["#8c8276", "#a5907a", "#76868c", "#9a8aa0", "#8a9a78", "#b09a6a"]


def _packed(values: np.ndarray) -> str:
    little = values.astype(values.dtype.newbyteorder("<"))
    return base64.b64encode(zlib.compress(little.tobytes(), 6)).decode()


def _picture(image: np.ndarray, side: int, quality: int) -> str:
    picture = Image.fromarray(image)
    picture.thumbnail((side, side), Image.Resampling.LANCZOS)
    data = io.BytesIO()
    picture.save(data, "JPEG", quality=quality)
    return base64.b64encode(data.getvalue()).decode()


def _colors(minerals: list[str], chosen: dict[str, str]) -> list[str]:
    known = {**COLORS, **chosen}
    others = [name for name in minerals if name not in known]
    return [known.get(m) or OTHER[others.index(m) % len(OTHER)] for m in minerals]


def _closed(solid: dict[str, Any]) -> tuple[np.ndarray, np.ndarray]:
    """Quads of every grain, so that each has a closed surface of its own, and their labels in
    increasing order. They turn counter-clockwise seen from outside, and start at the same corner on
    both sides, so that neighbours are cut along the same diagonal."""
    quads, sides = solid["quads"], solid["sides"]
    faces = np.concatenate([quads, quads[:, [0, 3, 2, 1]]])
    labels = np.concatenate([sides[:, 0], sides[:, 1]])
    order = np.argsort(labels, kind="stable")
    order = order[labels[order] > 0]
    return faces[order], labels[order]


def _glb(solid: dict[str, Any], name: str, colors: dict[str, str]) -> bytes:
    """Binary glTF: one object for each grain, one material for each mineral. A unit is a millimetre."""
    faces, labels = _closed(solid)
    names = solid["mineral"].tolist()
    minerals = sorted(set(names))
    chunks: list[bytes] = []
    views: list[dict[str, Any]] = []
    accessors: list[dict[str, Any]] = []
    meshes: list[dict[str, Any]] = []
    nodes: list[dict[str, Any]] = []

    def add(values: np.ndarray, target: int, kind: int, shape: str, **more: Any) -> int:
        data = values.astype(values.dtype.newbyteorder("<")).tobytes()
        views.append({"buffer": 0, "byteOffset": sum(v["byteLength"] for v in views),
                      "byteLength": len(data), "target": target})
        chunks.append(data)
        accessors.append({"bufferView": len(views) - 1, "componentType": kind, "count": len(values),
                          "type": shape, **more})
        return len(accessors) - 1

    ends = np.searchsorted(labels, np.arange(1, len(names) + 2))
    for k, mineral in enumerate(names):
        used, own = np.unique(faces[ends[k] : ends[k + 1]], return_inverse=True)
        if not len(used):
            continue
        # The third axis points upwards, and y towards the reader: a mirror, which turns the faces.
        places = solid["points"][used][:, [0, 2, 1]] / np.float32(1000)
        own = own.reshape(-1, 4)[:, [0, 3, 2, 1]].astype(np.uint32)
        triangles = own[:, [0, 1, 2, 0, 2, 3]].reshape(-1)
        at = add(places, 34962, 5126, "VEC3", min=places.min(0).tolist(), max=places.max(0).tolist())
        of = add(triangles, 34963, 5125, "SCALAR")
        meshes.append({"primitives": [{"attributes": {"POSITION": at}, "indices": of,
                                       "material": minerals.index(mineral)}]})
        number = int(solid["grain"][k])
        nodes.append({"mesh": len(meshes) - 1, "name": f"{mineral} {number}",
                      "extras": {"grain": number, "mineral": mineral}})

    def linear(color: str) -> list[float]:
        v = [int(color[i : i + 2], 16) / 255 for i in (1, 3, 5)]
        return [round(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4, 5) for c in v] + [1.0]

    data = b"".join(chunks)
    text = json.dumps({
        "asset": {"version": "2.0", "generator": "Raylith"},
        "scene": 0,
        "scenes": [{"name": name, "nodes": list(range(len(nodes)))}],
        "nodes": nodes, "meshes": meshes, "accessors": accessors, "bufferViews": views,
        "buffers": [{"byteLength": len(data)}],
        "materials": [{"name": m, "pbrMetallicRoughness": {
            "baseColorFactor": linear(c), "metallicFactor": 0, "roughnessFactor": 0.7}}
            for m, c in zip(minerals, _colors(minerals, colors))],
    }, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    size = 28 + len(text) + len(data)
    return (struct.pack("<4sII", b"glTF", 2, size) + struct.pack("<I4s", len(text), b"JSON") + text
            + struct.pack("<I4s", len(data), b"BIN\0") + data)


def _vtp(solid: dict[str, Any]) -> bytes:
    """VTK polygons, in micrometres and in the frame of the section. Each face knows its grain and its
    mineral, whose codes are listed at the top of the file."""
    faces, labels = _closed(solid)
    minerals = sorted(set(solid["mineral"].tolist()))
    codes = np.searchsorted(minerals, solid["mineral"])

    def array(values: np.ndarray, kind: str, label: str, parts: int = 1) -> str:
        data = values.astype(values.dtype.newbyteorder("<")).tobytes()
        text = base64.b64encode(struct.pack("<Q", len(data)) + data).decode()
        return (f'<DataArray type="{kind}" Name="{label}" NumberOfComponents="{parts}" format="binary">'
                f"{text}</DataArray>")

    legend = " ".join(f"{k}={m}" for k, m in enumerate(minerals)).replace("--", "- -")
    parts = [
        '<?xml version="1.0"?>',
        f"<!-- {escape(legend)} -->",
        '<VTKFile type="PolyData" version="1.0" byte_order="LittleEndian" header_type="UInt64"><PolyData>',
        f'<Piece NumberOfPoints="{len(solid["points"])}" NumberOfPolys="{len(faces)}">',
        "<Points>", array(solid["points"], "Float32", "Points", 3), "</Points>",
        '<CellData Scalars="mineral">',
        array(codes[labels - 1].astype(np.int32), "Int32", "mineral"),
        array(solid["grain"][labels - 1].astype(np.int32), "Int32", "grain"),
        "</CellData><Polys>",
        array(faces.astype(np.int64), "Int64", "connectivity"),
        array(np.arange(4, 4 * len(faces) + 1, 4, dtype=np.int64), "Int64", "offsets"),
        "</Polys></Piece></PolyData></VTKFile>",
    ]
    return "\n".join(parts).encode()


def save_solid(
    path: str | os.PathLike[str],
    section: ThinSection,
    grain: int | None = None,
    *,
    depth_um: float | None = None,
    points: int = 128,
    particles: bool = False,
    saw_points: int = 200,
    camera: Camera | None = None,
    colors: dict[str, str] | None = None,
    picture_px: int = 1400,
    picture_quality: int = 90,
) -> None:
    """Writes the rock around a section in three dimensions, or one whole `grain`, by its number in
    `grain_map` or `particle_map`. A fragment of rock shows the grains that it holds, or is one grain with `particles`. The name chooses the format: .html, a page to look at, where the slide lies where
    the saw has cut; .glb for Blender and most 3D software; .vtp for ParaView, with the number and the
    mineral of each grain. See `ThinSection.solid` for the other values; `saw_points`: how fine the inside is under the saw of the page, 256 at most, 0 for a lighter page without it; `camera` and
    `picture_px`, the longest side of the pictures of the slide, and their JPEG `picture_quality` are for the page. `colors` changes those of some
    minerals: `{"quartz": "#c9ccd1"}`; the usual ones are in `raylith.solid.COLORS`."""
    colors = colors or {}
    for name, color in colors.items():
        if not re.fullmatch("#[0-9a-fA-F]{6}", str(color)):
            raise RaylithError(f"colors: {name}: {color!r} is not a colour such as '#c9ccd1'")
    if picture_px < 1:
        raise RaylithError("picture_px must be at least 1")
    path = Path(path)
    if path.suffix not in (".html", ".glb", ".vtp"):
        raise RaylithError(f"{path.name}: the name must end with .html, .glb or .vtp")
    if not 0 <= saw_points <= 256:  # what every graphics card takes
        raise RaylithError(f"saw_points must be between 0 and 256, got {saw_points}")
    page_of_rock = path.suffix == ".html" and grain is None
    solid = section.solid(grain, depth_um=depth_um, points=points, particles=particles, cubes=saw_points if page_of_rock else 0)
    if path.suffix != ".html":
        path.write_bytes(_glb(solid, section.rock.name, colors) if path.suffix == ".glb" else _vtp(solid))
        return
    places, labels = solid["points"], solid["grain"]
    low, high = places.min(0), places.max(0)
    steps = np.round((places - low) / np.maximum(high - low, 1e-9) * 65535).astype(np.uint16)

    # Label of each pixel of the slide, to paint the cut and to know what is clicked.
    numbers = section.particle_map()
    if grain is not None:
        particles = bool((numbers == grain).any())
    if not particles:
        numbers = section.grain_map()
    height, width = numbers.shape
    skip = max(1, -(-max(height, width) // picture_px))
    ranks = np.zeros(max(int(numbers.max()), int(labels.max())) + 1, np.uint32)
    ranks[labels] = np.arange(1, len(labels) + 1)
    seen = ranks[numbers[skip // 2 :: skip, skip // 2 :: skip]]

    # The most abundant first.
    area = np.bincount(seen.ravel(), minlength=len(labels) + 1)[1:]
    names = solid["mineral"]
    minerals = sorted(set(names.tolist()), key=lambda name: -area[names == name].sum())
    truth = section.true_grains(particles)
    row = {int(n): k for k, n in enumerate(truth["grain"])}

    def told(number: int) -> list[float | None] | None:
        if number not in row:
            return None
        values = (float(truth[name][row[number]]) for name in
                  ("seen_diameter_um", "diameter_um", "in_slide", "length_um", "breadth_um", "thickness_um"))
        return [None if np.isnan(v) else round(v, 4) for v in values]

    data: dict[str, Any] = {
        "rock": section.rock.name,
        "single": grain is not None,
        "low": low.tolist(),
        "high": high.tolist(),
        "width": width * section.pixel_um,
        "height": height * section.pixel_um,
        "thickness": section.thickness_um,
        "minerals": [list(pair) for pair in zip(minerals, _colors(minerals, colors))],
        "grains": [[int(n), minerals.index(m), told(int(n))]
                   for n, m in zip(labels, solid["mineral"].tolist())],
        "points": _packed(steps),
        "quads": _packed(solid["quads"]),
        "sides": _packed(solid["sides"]),
        "seen": _packed(seen),
        "cubes": _packed(solid["cubes"]) if "cubes" in solid else "",
        "cubes_size": list(solid["cubes"].shape[::-1]) if "cubes" in solid else [],
        "seen_size": [seen.shape[1], seen.shape[0]],
        "xpl": _picture(section.image("xpl", camera=camera), picture_px, picture_quality),
        "ppl": _picture(section.image("ppl", camera=camera), picture_px, picture_quality),
    }
    page = (Path(__file__).parent / "solid.html").read_text(encoding="utf-8")
    text = json.dumps(data, separators=(",", ":")).replace("<", "\\u003c")
    path.write_text(page.replace("/*DATA*/null", text), encoding="utf-8")
