"""Compares Raylith with orix, a program by other authors that reads the orientation of crystals: `pip install orix`, then
python examples/orix_check.py

orix opens the `.ctf` files that Raylith writes, and computes the same quantities on its own."""
import tempfile
import warnings
from pathlib import Path

import numpy as np
import raylith
from orix import io
from orix.quaternion import Orientation, Rotation, symmetry
from orix.vector import Vector3d

ROCKS = ("quartzite", "marble", "dunite", "granite", "gabbro", "quartz_mylonite", "mica_schist")
# Minerals without twins in these rocks, whose contacts are compared, with the turns that leave their crystal the same.
# Raylith draws x along a* and y along b, which is a two-fold axis of quartz.
CONTACTS = {"quartz": symmetry.D3y, "olivine": symmetry.D2}
UNIAXIAL = ("quartz", "calcite")


def angle(a, b):
    """Degrees between two sets of unit quaternions, exact for the smallest angles too."""
    near = np.minimum(np.linalg.norm(a - b, axis=-1), np.linalg.norm(a + b, axis=-1))
    return np.degrees(4 * np.arcsin(near / 2))


def contacts(section, mineral, turns, seen):
    """Angle between the crystals of two pixels, by Raylith and by orix, at each contact of a mineral with itself."""
    ours = section.misorientation_map()
    grains, minerals = section.grain_map(), section.mineral_map()
    own = minerals == section.minerals.index(mineral)
    pairs, inner = [], np.argwhere(own & np.isfinite(ours))
    height, width = ours.shape
    for y, x in inner:
        for v, u in ((y, x - 1), (y, x + 1), (y - 1, x), (y + 1, x)):
            if 0 <= v < height and 0 <= u < width and own[v, u] and grains[v, u] != grains[y, x]:
                pairs.append((y, x, v, u))
                break
    y, x, v, u = np.array(pairs, int).reshape(-1, 4).T
    one, other = (Orientation(seen[a], symmetry=turns) for a in ((y, x), (v, u)))
    return ours[y, x], one.angle_with(other, degrees=True)


def compare(rocks=ROCKS):
    """Gaps in degrees, by quantity."""
    directions, axes, angles = [], [], []
    for name in rocks:
        section = raylith.Rock(name).cut(300, 300, pixel_um=5, seed=1)
        with tempfile.TemporaryDirectory() as folder, warnings.catch_warnings():
            warnings.simplefilter("ignore")
            raylith.save_ebsd(Path(folder) / "rock.ctf", section)
            read = io.load(str(Path(folder) / "rock.ctf"))
        known = (read.phase_id >= 0).reshape(300, 300)
        # orix turns the slide into the crystal, Raylith the crystal onto the slide.
        theirs = read.rotations.data.reshape(300, 300, 4)
        back = theirs * [1, -1, -1, -1]
        ours = raylith.flip_y(section.quaternion_map().reshape(-1, 4)).reshape(300, 300, 4)
        directions.append(angle(back[known], ours[known]))

        minerals = section.mineral_map()
        for mineral in set(UNIAXIAL) & set(section.minerals):
            here = known & (minerals == section.minerals.index(mineral)) & np.isfinite(section.optic_axis_map()[..., 0])
            c = (Rotation(back[here]) * Vector3d.zvector()).data
            way, dip = np.radians(section.optic_axis_map()[here].astype(float)).T
            # Lower end of the axis, with y down; here z and y go up.
            axis = np.stack([np.cos(dip) * np.cos(way), -np.cos(dip) * np.sin(way), -np.sin(dip)], -1)
            c /= np.linalg.norm(c, axis=-1, keepdims=True)
            axes.append(np.degrees(np.arcsin(np.linalg.norm(np.cross(c, axis), axis=-1).clip(0, 1))))
        for mineral in set(CONTACTS) & set(section.minerals):
            angles.append(np.subtract(*contacts(section, mineral, CONTACTS[mineral], theirs)))
    found = {"direction of the crystals": directions, "optic axes": axes, "angle between neighbours": angles}
    return {title: np.abs(np.concatenate(parts)) for title, parts in found.items()}


def main():
    for title, gaps in compare().items():
        print(f"{title}: {len(gaps)} compared, gap {np.median(gaps):.6f} degrees in the middle, {gaps.max():.6f} at most")


if __name__ == "__main__":
    main()
