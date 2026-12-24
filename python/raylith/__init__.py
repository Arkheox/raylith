"""Raylith: artificial thin sections computed from the physics of light."""
from . import measure
from ._raylith import (
    Camera,
    Catalog,
    RaylithError,
    Rock,
    ThinSection,
    __version__,
    michel_levy,
    minerals,
    rocks,
    set_threads,
    settings,
)
from .schema import schema
from .simulation import Sample, Simulation
from .solid import save_solid

__all__ = [
    "Camera",
    "Catalog",
    "RaylithError",
    "Rock",
    "Sample",
    "Simulation",
    "ThinSection",
    "__version__",
    "measure",
    "michel_levy",
    "minerals",
    "rocks",
    "save_solid",
    "schema",
    "set_threads",
    "settings",
]
