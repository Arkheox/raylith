"""Raylith: artificial thin sections computed from the physics of light."""
from . import conoscopy, measure
from ._raylith import (
    Camera,
    Catalog,
    RaylithError,
    Rock,
    ThinSection,
    __version__,
    fabrics,
    michel_levy,
    minerals,
    rocks,
    set_threads,
    settings,
)
from .angles import euler_to_quaternion, flip_y, quaternion_to_euler
from .colors import color_map
from .ebsd import read_ebsd, save_ebsd
from .schema import schema
from .simulation import Sample, Simulation
from .solid import save_solid
from .turn import save_turn
from .volume import save_volume

__all__ = [
    "Camera",
    "Catalog",
    "RaylithError",
    "Rock",
    "Sample",
    "Simulation",
    "ThinSection",
    "__version__",
    "color_map",
    "conoscopy",
    "euler_to_quaternion",
    "flip_y",
    "fabrics",
    "measure",
    "michel_levy",
    "minerals",
    "quaternion_to_euler",
    "read_ebsd",
    "rocks",
    "save_ebsd",
    "save_solid",
    "save_turn",
    "save_volume",
    "schema",
    "set_threads",
    "settings",
]
