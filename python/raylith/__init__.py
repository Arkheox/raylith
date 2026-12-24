"""Raylith: artificial thin sections computed from the physics of light."""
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
from .simulation import Sample, Simulation

__all__ = [
    "Camera",
    "Catalog",
    "RaylithError",
    "Rock",
    "Sample",
    "Simulation",
    "ThinSection",
    "__version__",
    "michel_levy",
    "minerals",
    "rocks",
    "set_threads",
    "settings",
]
