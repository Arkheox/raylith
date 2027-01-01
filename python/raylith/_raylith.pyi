"""The engine, compiled from Rust."""
import os
from collections.abc import Sequence
from typing import Any, Literal, overload

import numpy as np
import numpy.typing as npt

__version__: str

Mode = Literal["ppl", "xpl", "rl"]
Direction = Literal["front", "side"] | tuple[float, float] | list[float]
Path = str | os.PathLike[str]

class RaylithError(ValueError):
    """A recipe, a setting or an argument that Raylith cannot use. The message says where and why, for every mistake found."""

    @property
    def problems(self) -> list[dict[str, Any]]:
        """What is wrong, one dict each: `file`, `line`, `place` (such as `phases[2].size_um`), `reason`, `given`, `hint`. What
        is not known is None."""

class Camera:
    """What the instrument adds to the ideal image.

    blur_um: blur of the objective. noise: of the sensor, relative to full scale. vignetting:
    darkening of the corners. tint: colour of an empty field. contrast: above 1, shadows deepen.
    aperture: number engraved on the objective, such as 0.25 on a 10x. It sets the finest detail, the blur of what is out of
    focus and the light lost on steep edges; `blur_um` then adds the faults of the lens.
    condenser: aperture of the light under the slide, set by its diaphragm; None fills the objective. Closed, it deepens the focus
    and loses detail. exposed_for: aperture for which the exposure was set, the image growing brighter beyond it, as its square;
    None sets the exposure again for every lens, as automatic cameras do.
    """

    def __new__(
        cls,
        *,
        blur_um: float = 0.7,
        noise: float = 0.006,
        vignetting: float = 0.12,
        tint: tuple[float, float, float] | list[float] = (1.0, 0.985, 0.95),
        contrast: float = 1.0,
        aperture: float | None = None,
        condenser: float | None = None,
        exposed_for: float | None = None,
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
    def aperture(self) -> float | None: ...
    @property
    def condenser(self) -> float | None: ...
    @property
    def exposed_for(self) -> float | None: ...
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
        """(n_fast, n_slow, angle of the slow direction in degrees) of an oriented section. `euler_deg` turns the axes of the
        indices, X (least), Y and Z (greatest), as `Rz(first) * Rx(second) * Rz(third)`: not the axes a, b and c of the
        crystal."""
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
        """sRGB colours (0..1) of a crystal, one per stage angle. `euler_deg` turns the axes of the indices X, Y and Z, not
        those of the crystal: see `section`."""
    def interference_figure(
        self,
        mineral: str,
        euler_deg: tuple[float, float, float],
        stage_deg: float = 0.0,
        *,
        thickness_um: float = 30.0,
        composition: float | None = None,
        plate_nm: float | None = None,
        aperture: float = 0.85,
        size_px: int = 400,
        exposure: float | None = None,
        camera: Camera | None = None,
        bits: Literal[8, 16] = 8,
    ) -> npt.NDArray[Any]:
        """Conoscopy: the interference figure of a crystal, between crossed polars in convergent light. Each point of the
        disc is one direction, from the light path at the centre to `aperture` (sine of the angle in air) at the edge.
        (size_px, size_px, 3) array. camera: None gives the ideal figure; a Camera adds its tint, noise, contrast and dark
        corners, and the blur and the dust of the settings `figure`."""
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
        direction: Direction | None = None,
    ) -> ThinSection:
        """Builds the grains and cuts a thin section. The same seed always gives the same one.

        direction: None for the usual slide; "front" and "side" for the two other faces of the block; or (tilt, toward) in
        degrees, see `ThinSection.across`. The included rocks have their foliation upright in the usual slide, as
        petrographers cut them: it crosses "side" too, and lies flat in "front".
        """
    def cut_three(
        self,
        width: int = 1000,
        height: int = 1000,
        *,
        depth_um: float | None = None,
        pixel_um: float = 2.0,
        seed: int = 0,
        thickness_um: float = 30.0,
        supersample: int = 2,
    ) -> list[ThinSection]:
        """Three slides cut in one block, at right angles: [top, front, side]. The first is what `cut` gives with the same
        values; see `ThinSection.across`, with its depth, for the others."""
    def cut_series(
        self,
        width: int = 1000,
        height: int = 1000,
        *,
        slides: int = 5,
        gap_um: float = 100.0,
        pixel_um: float = 2.0,
        seed: int = 0,
        thickness_um: float = 30.0,
        supersample: int = 2,
    ) -> list[ThinSection]:
        """Several parallel slides cut in one block, as in serial sections: `gap_um` of rock is lost between two of them.
        The first is what `cut` gives with the same values, the next ones lie deeper. A crystal keeps its number in
        `grain_map` from one slide to the next. The other values are those of `cut`."""

class ThinSection:
    """A thin section on the stage of the microscope."""

    def image(
        self,
        mode: Mode = "xpl",
        stage_deg: float = 0.0,
        *,
        plate_nm: float | Sequence[float] | None = None,
        analyzer_offset_deg: float = 0.0,
        exposure: float | None = None,
        defocus_um: float = 5.5,
        camera: Camera | None = ...,
        bits: Literal[8, 16] = 8,
    ) -> npt.NDArray[Any]:
        """Image as a (height, width, 3) array, uint8 or uint16. It stays fixed while the polarizers turn, so that views
        at several stage angles overlap exactly.

        mode: "ppl", "xpl" or "rl". exposure: None takes a usual setting for the mode.
        camera: `Camera()` by default; None gives the ideal optical image.
        """
    @property
    def pixel_um(self) -> float:
        """Side of a pixel, in micrometres of rock."""
    @property
    def thickness_um(self) -> float:
        """Thickness of the slide, in micrometres."""
    @property
    def seed(self) -> int: ...
    @property
    def rock(self) -> Rock:
        """The recipe it was cut from."""
    @property
    def minerals(self) -> list[str]:
        """Mineral names, in the order of the recipe and without repetition."""
    def crystal(self, column: int, row: int) -> dict[str, Any] | None:
        """The transparent crystal at a pixel; None in pores, glass, opaque minerals and masses of tiny crystals.

        composition: molar fraction of a solid solution, None when it is fixed. thickness_um: of this crystal, under the
        pixel. indices: refractive indices X, Y and Z, for sodium light. optic_class: isotropic, uniaxial or biaxial.
        optic_sign: positive or negative, None when isotropic. two_v_deg: acute angle between the optic axes, None unless
        biaxial. optic_axes_deg: none, one or two pairs, direction of the lower end from x towards y, 0 to 360, and dip
        under the plane of the slide, 0 to 90."""
    def interference_figure(
        self,
        column: int,
        row: int,
        stage_deg: float = 0.0,
        *,
        plate_nm: float | None = None,
        aperture: float = 0.85,
        size_px: int = 400,
        exposure: float | None = None,
        camera: Camera | None = None,
        bits: Literal[8, 16] = 8,
    ) -> npt.NDArray[Any]:
        """Conoscopy: the interference figure of the grain at a pixel, between crossed polars in convergent light. Each point of the
        disc is one direction, from the light path at the centre to `aperture` (sine of the angle in air) at the edge.
        (size_px, size_px, 3) array. camera: None gives the ideal figure; a Camera adds its tint, noise, contrast and dark
        corners, and the blur and the dust of the settings `figure`. It uses the mean
        composition of the grain. An error tells when there is no transparent crystal."""
    def mineral_map(self) -> npt.NDArray[np.uint8]:
        """Index in `minerals` of each pixel."""
    def grain_map(self) -> npt.NDArray[np.uint32]:
        """Exact grain number of each pixel, 0 in pores and bubbles."""
    def particle_map(self) -> npt.NDArray[np.uint32]:
        """Like `grain_map`, with each fragment of rock counted as a single particle."""
    def thickness_map(self) -> npt.NDArray[np.float32]:
        """Thickness of the slide in micrometres, resin included."""
    def birefringence_map(self) -> npt.NDArray[np.float32]:
        """Difference between the two indices of the crystal as it is cut, at 589 nm. NaN when opaque."""
    def retardation_map(self) -> npt.NDArray[np.float32]:
        """Path difference in nanometres gained in the grain at 589 nm, its twins added up. NaN when
        opaque."""
    def extinction_map(self) -> npt.NDArray[np.float32]:
        """Stage angle, 0 to 90 degrees, at which the crystal goes dark between crossed polars. NaN when
        it is dark at every angle."""
    def orientation_map(self) -> npt.NDArray[np.float32]:
        """Orientation of the crystals, (height, width, 3): Euler angles in degrees that take the crystal
        (x along a*, y along b, z along c) to the map (x right, y down, z along the light),
        `Rz(first) * Rx(second) * Rz(third)`. Each twin has its own. NaN in resin and glass."""
    def quaternion_map(self) -> npt.NDArray[np.float32]:
        """The same orientations as quaternions, (height, width, 4) float32: w, x, y, z, of length 1 with w zero or more. They
        take the crystal to the map, as in MTEX; some programs want the opposite turn, which changes the sign of x, y and z.
        y is down, as in the image; `raylith.flip_y` gives them with y up, for MTEX."""
    def boundary_map(self) -> npt.NDArray[np.bool_]:
        """Pixels that touch another grain, on both sides of each contact."""
    def distance_map(self) -> npt.NDArray[np.float32]:
        """Distance in micrometres to the nearest contact between grains. Infinite when there is none;
        the edge of the image is not a contact."""
    def twin_map(self) -> npt.NDArray[np.uint8]:
        """Twins, (height, width) uint8: 0 the crystal itself, 1 and 2 its two families of twins, 3 both at once.
        Plagioclase: 1 albite and pericline, 2 Carlsbad. Staurolite: the second crystal of a cross, 1 at 60 degrees, 2 at 90.
        Always 0 in minerals without twins."""

    def intergrowth_map(self) -> npt.NDArray[np.uint8]:
        """Other minerals grown inside the grains, (height, width) uint8: 0 none, 1 lamellae that separated on
        cooling (perthite, augite in orthopyroxene), 2 quartz of myrmekite, 3 replaced by the mineral of
        `mineral_map`, 4 small flakes of white mica in altered feldspar, 5 small crystals of `phases.inclusions`."""

    def composition_map(self) -> npt.NDArray[np.float32]:
        """Composition of solid solutions with its zoning, (height, width) float32: molar fraction as in a
        recipe, 0.35 for An35 or 0.9 for Fo90. NaN in the other minerals, in lamellae and in myrmekite."""

    def cleavage_map(self) -> npt.NDArray[np.float32]:
        """Cleavages, (height, width) float32: optical density that they add in green light, 0 without any. A
        mask is `cleavage_map() > 0.05`; fainter lines hardly show."""

    def crack_map(self) -> npt.NDArray[np.float32]:
        """Fractures of the crystals and of the rock, (height, width) float32, as in `cleavage_map`.
        Crushed contacts are among them, contacts opened between two grains are not."""

    def crushed_map(self) -> npt.NDArray[np.float32]:
        """The part of `crack_map` that comes from crushed contacts (`damage.crushed_contacts`)."""

    def inclusion_map(self) -> npt.NDArray[np.float32]:
        """Bubbles, fine flat inclusions and strings of magnetite, (height, width) float32, as in
        `cleavage_map`. Crystals included in larger ones are grains, in `grain_map`."""

    def alteration_map(self) -> npt.NDArray[np.float32]:
        """Clouds in altered crystals and brown stains, (height, width) float32, as in `cleavage_map`. New
        minerals are in `intergrowth_map`. Stains on the contacts themselves are left out."""

    def purity_map(self) -> npt.NDArray[np.float32]:
        """Share of the matter behind each pixel that belongs to its grain in `grain_map`, 0 to 1, (height,
        width) float32. Where it is low, no single answer is right: a contact crosses the pixel, or
        slopes under it. Finer with a larger `supersample`."""

    def outline_map(self) -> npt.NDArray[np.bool_]:
        """Pixels where a grain ends, (height, width) bool: `boundary_map` one pixel wide, on the left of
        or above each contact.
        """
    def slow_map(self) -> npt.NDArray[np.float32]:
        """Direction of the slow vibration of the crystals, 0 to 180 degrees from x towards y, (height,
        width) float32. NaN where there is none.
        """
    def optic_axis_map(self) -> npt.NDArray[np.float32]:
        """Optic axis (acute bisectrix if biaxial), (height, width, 2): direction of its lower end, 0 to 360, and dip, degrees."""
    def misorientation_map(self) -> npt.NDArray[np.float32]:
        """Angle between the crystals at the contacts of one mineral with itself, degrees; NaN elsewhere."""
    def fracture_map(self, networks: bool = False) -> npt.NDArray[np.uint32]:
        """Number of the crack of each pixel, from 1; 0 where there is none. Crushed contacts are left out.

        Where cracks meet, each goes on along the straightest way; with `networks`, all those that touch are one."""
    def _mosaic(self, grains: list[int]) -> list[bool]: ...
    def _fractures(self) -> tuple[npt.NDArray[np.uint32], list[float]]: ...
    def _misorientations(self, mineral: str, most: int) -> tuple[list[list[float]], list[float]] | None: ...
    def structure_map(self) -> npt.NDArray[np.uint8]:
        """What the rock is made of, (height, width) uint8: 0 pores and bubbles, 1 grains, 2 matrix or
        cement, 3 cracks. The matrix is the mosaic of the recipes that say `matrix: true`; cracks are
        fractures, not cleavages.
        """
    def grains(self, particles: bool = False) -> dict[str, npt.NDArray[Any]]:
        """Measurements of every grain, as a dict of arrays of equal length, ready for a data frame. Pores
        are left out; a grain eaten by another mineral gives two rows. With `particles`, each fragment
        of rock is one grain.

        grain: number in `grain_map` or `particle_map`. mineral: name. matrix: belongs to the matrix.
        area_px, area_um2, diameter_um (disc of the same area), perimeter_um, x_um, y_um (centre),
        aspect (length over width), direction_deg (of the length, from x towards y), circularity
        (4 pi area / perimeter^2, 1 for a disc), solidity (area over that of the convex hull),
        neighbors (grains that it touches), cut (touches the edge of the image). phi1_deg, phi_deg,
        phi2_deg (mean orientation of its crystal, Euler angles as in `orientation_map`; NaN for a mineral
        that has replaced another and for glass). left_px, top_px, right_px, bottom_px: first and last column
        and row that it holds.
        """
    def pore_map(self) -> npt.NDArray[np.uint32]:
        """Number of the pore of each pixel, (height, width) uint32: from 1, 0 in the grains. Bubbles count as
        pores; pixels that touch by a side belong to the same one.
        """
    def pores(self) -> dict[str, npt.NDArray[Any]]:
        """Measurements of every pore, as in `grains`, by number in `pore_map`. `raylith.measure.pores` sums
        them up.
        """
    def stats(self, particles: bool = False) -> dict[str, Any]:
        """Summary of the section. Shares are parts of its area.

        minerals: one entry each, the most abundant first, pores included; their shares add up to 1.
        all: the same for all minerals together. An entry holds `share`, the number of `grains` outside
        the matrix, how many are `whole` (not cut by the edge), and for the whole ones `diameter_um`
        (mean, std, d10, d50, d90 by number, area_d10, area_d50, area_d90 by area, sorting of Folk and
        Ward in phi) and `fabric` (main direction_deg, strength from 0 to 1, number of long grains).
        Both are None without grains.
        layering tells how the edges line up (ASTM E1268): direction_deg, anisotropy (1 without layers),
        orientation (0 to 1), spacing_um between two layers of the mineral; for `all`, thickness of the
        grains across the layers.
        lattice tells how the crystals of a mineral are turned (None for `all`): grains, j_index (1 when random, far above or below with few grains), m_index (0 when random),
        misorientation (mean angle between `neighbors_deg` of the mineral and between all `pairs_deg`), and for each
        of the axes a, b, c that symmetry does not repeat: eigenvalues, point, girdle, random (shares of
        Vollmer), direction_deg and plunge_deg where they gather, pole_direction_deg and pole_plunge_deg where they
        are the fewest. Directions go from x towards y, 0 to 360, for the end that goes down.
        fractures: cracks as lines, None without cracks: length_mm_per_mm2, width_um, direction_deg,
        strength (0 to 1) and rose, share of the length by steps of 10 degrees.
        pores, matrix, cracks: shares in `structure_map`. neighbors: mean number for the whole grains.
        contacts_mm_per_mm2: length of the contacts, pores included, per area. contacts_um: length of
        the contacts between each pair of minerals.

        Sizes are those of the section, as a petrographer measures them: a cut seldom passes through
        the middle of a grain, so they are smaller than the grains themselves.
        """
    def pole_figure(
        self,
        mineral: str,
        axis: str | Sequence[float] | dict[str, float] = "c",
        *,
        size_px: int = 201,
        by: Literal["grain", "area"] = "grain",
        halfwidth_deg: float | None = None,
        lower: bool = True,
    ) -> npt.NDArray[np.float32]:
        """Pole figure: density of an axis of the crystals of a mineral in every direction, in multiples of a random
        fabric. (size_px, size_px) float32, NaN outside the disc.

        The disc is an equal-area projection, with the directions of the image; the light path is at the
        centre. `lower` shows the ends of the axes that go down, as geologists do; otherwise those that go up.
        `axis` is a direction of the crystal, written as in a recipe: "a", "c*", [x, y, z]...
        Each grain outside the matrix counts once, or by its area with
        `by="area"`. `halfwidth_deg` smooths it, `measure.texture_halfwidth_deg` by default.
        """
    def true_grains(self, particles: bool = False) -> dict[str, npt.NDArray[Any]]:
        """Real size of every grain visible in the section, which no microscope can give: the rock is known
        above and below the slide. One array per column, one row per grain, by number in `grain_map`, or
        in `particle_map` with `particles`.

        grain, mineral (before alteration), matrix, volume_um3, diameter_um (ball of the same volume),
        length_um, breadth_um, thickness_um (axes of the ellipsoid that spreads the same way),
        seen_diameter_um (disc of the same area as its cut), in_slide (share of its volume that the
        slide holds), per_mm3 (grains of the rock that this one stands for, in each cubic millimetre: large
        ones are met more often, so they stand for fewer). NaN for the matrix, for the grains inside a fragment, and for veins, whose end is
        unknown.
        """
    def true_stats(self, particles: bool = False) -> dict[str, Any]:
        """Real sizes and shares beside those that the section shows, to test the corrections from two to
        three dimensions.

        minerals: one entry each, the most abundant first. `share` holds what the area shows (`seen`),
        the volume in the `slide`, and what the `recipe` asks before alteration, that of the fragments of rock included. `diameter_um` holds
        mean diameters: of the cuts (`seen`) and of the same grains in reality (`met`), without those that
        the edge of the image cuts; then that of all the grains of the `rock`, which holds more small ones
        than a slide meets. It is None without grains outside the matrix. all_diameter_um: the same for all
        minerals together.
        """
    def solid(
        self, grain: int | None = None, *, depth_um: float | None = None, points: int = 128, particles: bool = False,
        cubes: int = 0
    ) -> dict[str, Any]:
        """Surfaces of the grains in three dimensions: one whole `grain`, by its number in `grain_map` or `particle_map`,
        or without it a block of the rock around the slide, `depth_um` deep (half the shortest side of
        the section by default). `points` are counted along the longest side: more shows finer details.

        points: (n, 3) micrometres; x and y as in the image, z upwards, the slide between 0 and its
        thickness. quads: (m, 4) ranks of points. sides: (m, 2) labels of the grains on both sides, 0
        for void. grain, mineral: number and mineral of the labels from 1. Numbers above `known` are
        grains that the slide misses. A fragment of rock shows the grains that it holds, or is one grain with
        `particles`.

        With `cubes`, the inside too: (layers, rows, columns) of labels in small cubes, that many along the longest side,
        from the bottom of the block to its top. Some grains show there only, too small for the surfaces.
        """
    @overload
    def across(
        self, directions: Direction = "front", *, through_um: Sequence[float] | None = None, depth_um: float | None = None,
        width: int | None = None, height: int | None = None
    ) -> ThinSection: ...
    @overload
    def across(
        self, directions: Direction = "front", *, through_um: Sequence[Sequence[float]], depth_um: float | None = None,
        width: int | None = None, height: int | None = None
    ) -> list[ThinSection]: ...
    @overload
    def across(
        self, directions: list[Literal["front", "side"] | tuple[float, float]], *,
        through_um: Sequence[float] | Sequence[Sequence[float]] | None = None, depth_um: float | None = None,
        width: int | None = None, height: int | None = None
    ) -> list[ThinSection]:
        """The same rock cut in another direction, as a geologist cuts one sample three times. The grains are those of this
        slide, and those that grew around it, under the same numbers.

        directions: "front" and "side", the faces of the block that this slide is the top of; or (tilt, toward) in degrees:
        how far the new slide leans from this one, and where to, from x towards y. "front" is (90, 90), "side" is
        (90, 0). A list gives one slide for each. through_um: a point the slide passes through: x and y from the
        corner of the image, and height above the middle of this slide; by default the middle. A list of points gives a
        slide for each: with one direction for all, or as many. depth_um: how deep the
        block is, half above and half below; by default the height of the image. Two calls with the same depth cut the
        same block. width, height: of the image, in pixels; by default the largest that stays in the block.
        """
    def volume(
        self, *, depth_um: float | None = None, step_um: float | None = None, particles: bool = False,
        most_cubes: int = 500_000_000
    ) -> dict[str, Any]:
        """The rock around the slide in small cubes, as a scanner gives it, with the slide in the middle.

        `depth_um`: height of the block, half the shortest side of the section by default. `step_um`: side of a
        cube, 1/200 of the longest side by default. With `particles`, a fragment of rock keeps one number.
        More than `most_cubes` is refused, to spare the memory: a cube takes 5 bytes.

        mineral: (layers, rows, columns) uint8, index in `minerals`, before alteration; 255 where nothing is.
        grain: same shape, uint32, numbers of `grain_map`, 0 for a hole. The first layer is the top one, and each
        is seen as the image is. step_um: side of a cube. top_um: height of the top above the bottom of the
        slide.
        """
    def _pore_network(self, depth_um: float, points: int) -> dict[str, Any]: ...
    def check(self) -> dict[str, int]:
        """Checks that the grains fill the slide exactly along every ray. Gives the number of samples with
        `holes` or `overlaps`, of `broken_layers`, all three 0 in a sound section, and the number of
        `single_pixel_grains`, real but too small to learn from.
        """

def rocks() -> list[str]:
    """Names of the rock recipes shipped with Raylith."""

def minerals() -> list[str]:
    """Names of the minerals of the catalogue."""

def fabrics() -> dict[str, dict[str, Any]]:
    """Published orientations of crystals that a recipe can name, `lattice: olivine_a`: mineral, meaning, source, families."""

def settings() -> dict[str, dict[str, Any]]:
    """Settings of the engine: name, value, limits and meaning of each, by group."""

def set_threads(count: int) -> None:
    """Limits the processor cores used. Call it before the first calculation."""

def michel_levy(width: int, height: int, max_retardation_nm: float = 2200.0) -> bytes:
    """Michel-Levy chart as RGB bytes, row by row: retardation grows to the right."""

class _Meter:
    def __new__(cls) -> _Meter: ...
    def watch(self, on: bool) -> None: ...
    def cancel(self) -> None: ...
    def read(self) -> tuple[list[tuple[str, float, int]], tuple[str, float, int, int] | None]: ...

def _quaternions(euler_deg: npt.NDArray[np.float64]) -> npt.NDArray[np.float64]: ...
def _eulers(quaternions: npt.NDArray[np.float64]) -> npt.NDArray[np.float64]: ...
def _parse(text: str) -> Any: ...
def _read_text(path: Path) -> str: ...
def _refusal(problems: list[dict[str, Any]]) -> RaylithError: ...
def _number_hint(text: str) -> str | None: ...
def _check_figure(aperture: float, size_px: int, exposure: float | None, bits: int) -> None: ...
def _line(text: str, place: str) -> int | None: ...
def _dump(data: Any) -> str: ...
def _source(name: str) -> str | None: ...
def _rock_schema() -> dict[str, Any]: ...
