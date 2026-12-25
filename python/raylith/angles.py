"""Two ways to write how a crystal is turned: Euler angles and quaternions."""
from __future__ import annotations

from typing import Any

import numpy as np
import numpy.typing as npt

from ._raylith import RaylithError, _eulers, _quaternions


def _rows(values: npt.ArrayLike, width: int, names: str) -> npt.NDArray[np.float64]:
    try:
        array = np.asarray(values, dtype=np.float64)
    except (TypeError, ValueError):
        array = np.empty(0)
    if array.ndim == 0 or array.shape[-1] != width:
        raise RaylithError(f"needs {width} numbers for each crystal: {names}")
    return array


def euler_to_quaternion(euler_deg: npt.ArrayLike) -> npt.NDArray[Any]:
    """Euler angles of Bunge in degrees to quaternions w, x, y, z of length 1, w zero or more.

    Takes one crystal or an array of any shape that ends with 3, such as `ThinSection.orientation_map()`. NaN stays NaN. The
    quaternion takes the crystal to the map, as in MTEX; some programs want the opposite turn: change the sign of x, y and z.
    y is down, as in the image: see `flip_y`.
    """
    angles = _rows(euler_deg, 3, "phi1, Phi, phi2")
    return _quaternions(np.ascontiguousarray(angles.reshape(-1, 3))).reshape(*angles.shape[:-1], 4)


def quaternion_to_euler(quaternion: npt.ArrayLike) -> npt.NDArray[Any]:
    """Quaternions w, x, y, z of any length to Euler angles of Bunge in degrees, the way back of `euler_to_quaternion`."""
    turns = _rows(quaternion, 4, "w, x, y, z")
    if (np.square(turns).sum(-1) == 0).any():
        raise RaylithError("a quaternion cannot be all 0")
    return _eulers(np.ascontiguousarray(turns.reshape(-1, 4))).reshape(*turns.shape[:-1], 3)


def flip_y(quaternion: npt.ArrayLike) -> npt.NDArray[Any]:
    """The same crystals for a program that counts y the other way: Raylith has y down, as images; MTEX and EBSD maps have it up.

    Works both ways. `.ctf` files are converted by `save_ebsd` and `read_ebsd` already.
    """
    w, x, y, z = np.moveaxis(_rows(quaternion, 4, "w, x, y, z"), -1, 0)
    # Half a turn about y: with y and z reversed, a crystal is also its own mirror image.
    q = np.stack([-y, z, w, -x], -1)
    return q * np.where(q[..., :1] < 0, -1.0, 1.0)
