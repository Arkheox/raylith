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
from .ebsd import read_ebsd, save_ebsd
from .schema import schema
from .simulation import Sample, Simulation
from .solid import save_solid
from .turn import save_turn

__all__ = [
    "Camera",
    "Catalog",
    "RaylithError",
    "Rock",
    "Sample",
    "Simulation",
    "ThinSection",
    "__version__",
    "conoscopy",
    "fabrics",
    "measure",
    "michel_levy",
    "minerals",
    "read_ebsd",
    "rocks",
    "save_ebsd",
    "save_solid",
    "save_turn",
    "schema",
    "set_threads",
    "settings",
]
