"""The engine, compiled from Rust."""
import os
from typing import Any, Literal

import numpy as np
import numpy.typing as npt

__version__: str

Mode = Literal["ppl", "xpl", "rl"]
Path = str | os.PathLike[str]

class RaylithError(ValueError):
    """A recipe, a setting or an argument that Raylith cannot use. The message says where and why."""

class Camera:
    """What the instrument adds to the ideal image.

    blur_um: blur of the objective. noise: of the sensor, relative to full scale. vignetting:
    darkening of the corners. tint: colour of an empty field. contrast: above 1, shadows deepen.
    """

    def __new__(
        cls,
        *,
        blur_um: float = 0.7,
        noise: float = 0.006,
        vignetting: float = 0.12,
        tint: tuple[float, float, float] | list[float] = (1.0, 0.985, 0.95),
        contrast: float = 1.0,
        seed: int = 0,
    ) -> Camera: ...
    @property
    def blur_um(self) -> float: ...
    @property
    def noise(self) -> float: ...
    @property
    def vignetting(self) -> float: ...
    @property
    def tint(self) -> tuple[float, float, float]: ...
    @property
    def contrast(self) -> float: ...
    @property
    def seed(self) -> int: ...
    def replace(self, **changes: Any) -> Camera:
        """The same camera with some values changed."""
    def to_dict(self) -> dict[str, Any]: ...

class Catalog:
    """Mineral catalogue. Without argument, the one shipped with Raylith.

    `changes` gives only what differs: `{"biotite": {"crystal": {"fractures": 0.2}}}`.
    """

    def __new__(
        cls, path: Path | None = None, *, changes: dict[str, Any] | None = None
    ) -> Catalog: ...
    def names(self) -> list[str]: ...
    def entry(self, mineral: str) -> dict[str, Any]:
        """Everything the catalogue holds about a mineral."""
    def indices(
        self, mineral: str, composition: float | None = None, wavelength_nm: float = 589.3
    ) -> list[float]:
        """Principal indices (X, Y, Z) at a wavelength."""
    def section(
        self,
        mineral: str,
        euler_deg: tuple[float, float, float],
        composition: float | None = None,
        wavelength_nm: float = 589.3,
    ) -> tuple[float, float, float]:
        """(n_fast, n_slow, angle of the slow direction in degrees) of an oriented section."""
    def colors(
        self,
        mineral: str,
        euler_deg: tuple[float, float, float],
        stage_deg: list[float],
        *,
        thickness_um: float = 30.0,
        mode: Literal["ppl", "xpl"] = "xpl",
        composition: float | None = None,
        plate_nm: float | None = None,
        analyzer_offset_deg: float = 0.0,
    ) -> list[list[float]]:
        """sRGB colours (0..1) of a crystal, one per stage angle."""
    def reflected_color(self, mineral: str) -> list[float]:
        """sRGB colour (0..1) of a mineral in reflected light."""

class Rock:
    """A rock recipe: minerals, proportions, sizes and textures."""

    def __new__(cls, name: str, *, catalog: Catalog | None = None) -> Rock: ...
    @staticmethod
    def open(path: Path, *, catalog: Catalog | None = None) -> Rock:
        """Recipe in a file, YAML or JSON."""
    @staticmethod
    def from_yaml(text: str, *, catalog: Catalog | None = None) -> Rock: ...
    @staticmethod
    def from_dict(data: dict[str, Any], *, catalog: Catalog | None = None) -> Rock: ...
    @property
    def name(self) -> str: ...
    @property
    def settings(self) -> dict[str, dict[str, Any]]:
        """Every setting of the engine for this rock, defaults included."""
    def to_dict(self) -> dict[str, Any]:
        """The complete recipe, defaults included."""
    def to_yaml(self) -> str:
        """The complete recipe, defaults included."""
    def replace(self, **changes: Any) -> Rock:
        """The same rock with some sections changed: `rock.replace(damage={"cracks": 0.3})`. Groups are
        merged, lists such as `phases` are replaced whole."""
    def vary(self, amount: float = 0.2, seed: int = 0) -> Rock:
        """Another sample of the same rock type: proportions, sizes and alteration drift by about
        `amount` (0.2 = 20 %)."""
    def cut(
        self,
        width: int = 1000,
        height: int = 1000,
        *,
        pixel_um: float = 2.0,
        seed: int = 0,
        thickness_um: float = 30.0,
        supersample: int = 2,
    ) -> ThinSection:
        """Builds the grains and cuts a thin section. The same seed always gives the same one."""

class ThinSection:
    """A thin section on the stage of the microscope."""

    def image(
        self,
        mode: Mode = "xpl",
        stage_deg: float = 0.0,
        *,
        plate_nm: float | None = None,
        analyzer_offset_deg: float = 0.0,
        exposure: float | None = None,
        defocus_um: float = 5.5,
        camera: Camera | None = ...,
    ) -> npt.NDArray[np.uint8]:
        """Image as a (height, width, 3) array. It stays fixed while the polarizers turn, so that views
        at several stage angles overlap exactly.

        mode: "ppl", "xpl" or "rl". exposure: None takes a usual setting for the mode.
        camera: `Camera()` by default; None gives the ideal optical image.
        """
    @property
    def pixel_um(self) -> float:
        """Side of a pixel, in micrometres of rock."""
    @property
    def seed(self) -> int: ...
    @property
    def rock(self) -> Rock:
        """The recipe it was cut from."""
    @property
    def minerals(self) -> list[str]:
        """Mineral names, in the order of the recipe and without repetition."""
    def mineral_map(self) -> npt.NDArray[np.uint8]:
        """Index in `minerals` of each pixel."""
    def grain_map(self) -> npt.NDArray[np.uint32]:
        """Exact grain number of each pixel."""
    def particle_map(self) -> npt.NDArray[np.uint32]:
        """Like `grain_map`, with each fragment of rock counted as a single particle."""

def rocks() -> list[str]:
    """Names of the rock recipes shipped with Raylith."""

def minerals() -> list[str]:
    """Names of the minerals of the catalogue."""

def settings() -> dict[str, dict[str, Any]]:
    """Settings of the engine: name, value, limits and meaning of each, by group."""

def set_threads(count: int) -> None:
    """Limits the processor cores used. Call it before the first calculation."""

def michel_levy(width: int, height: int, max_retardation_nm: float = 2200.0) -> bytes:
    """Michel-Levy chart as RGB bytes, row by row: retardation grows to the right."""

def _parse(text: str) -> Any: ...
def _dump(data: Any) -> str: ...
def _source(name: str) -> str | None: ...
