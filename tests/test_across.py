"""Slides cut across another one: the same rock, seen from another side."""
import json

import numpy as np
import pytest
import raylith
from raylith.cli import main

# Right, down and towards the light in each new image, in the frame of the first slide.
FRAMES = {"front": np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]]).T, "side": np.array([[0, -1, 0], [0, 0, -1], [1, 0, 0]]).T}
N, PIXEL = 120, 10


def block(name, seed=3, ways=("front", "side"), **more):
    top = raylith.Rock(name).cut(N, N, pixel_um=PIXEL, seed=seed, supersample=1)
    return top, *top.across(list(ways), **more)


def matrices(q):
    """Quaternions to matrices, by the usual formula."""
    w, x, y, z = np.moveaxis(q.astype(float), -1, 0)
    return np.stack([1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y),
                     2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x),
                     2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)], -1).reshape(*w.shape, 3, 3)


def degrees(a, b):
    """Angle between matrices."""
    return np.degrees(np.arccos(np.clip((np.einsum("...ij,...ij", a, b) - 1) / 2, -1, 1)))


# Straight, folded, flowed around hard grains, and porous.
@pytest.mark.parametrize("name", ["granite", "mica_schist", "quartz_mylonite", "sandstone"])
def test_the_new_slides_show_the_planes_of_the_volume(name):
    top, front, side = block(name)
    cubes = top.volume(depth_um=N * PIXEL, step_um=PIXEL)
    names = np.array([*cubes["minerals"], "nothing"])
    for slide, plane in ((front, np.s_[:, N // 2, :]), (side, np.s_[:, ::-1, N // 2])):
        there = names[np.minimum(cubes["mineral"][plane], len(names) - 1)]
        seen = np.array(slide.minerals)[slide.mineral_map()]
        # Where the contacts stand upright: elsewhere the slide mixes what the plane separates.
        sure = slide.purity_map() > 0.999
        # The purity is that of the grain: small crystals held inside have the number of their host, and edges of their own.
        held = slide.intergrowth_map() == 5
        for axis in (0, 1):
            sure &= (held == np.roll(held, 1, axis)) & (held == np.roll(held, -1, axis))
        assert sure.mean() > (0.05 if name == "quartz_mylonite" else 0.3)  # enough to judge: a fine mylonite has few
        assert (seen == there)[sure].mean() > 0.998


@pytest.mark.parametrize("name", ["granite", "marble", "mica_schist", "quartz_mylonite"])
def test_slides_cross_on_one_line(name):
    """There, the same grains have the same numbers and the same crystal directions, once turned back."""
    middle = N // 2
    common, gaps = {"front": [], "side": []}, {"front": [], "side": []}
    for seed in (1, 3, 4, 5) if name == "quartz_mylonite" else (3,):  # so fine that one line alone is a matter of luck
        top, *others = block(name, seed)
        for slide, face, line in zip(others, common, (np.s_[middle, :], np.s_[::-1, middle])):
            same = top.grain_map()[line] == slide.grain_map()[middle]
            a, b = matrices(top.quaternion_map()[line]), matrices(slide.quaternion_map()[middle])
            gap = degrees(FRAMES[face].T @ a, b)
            common[face].append(same.mean())
            gaps[face].extend(gap[same & np.isfinite(gap)])
    for face in common:
        assert np.mean(common[face]) > 0.75  # both slides have a thickness
        # Twins aside, and the small bends of the crystals, a few degrees, which each slide draws about its own light.
        assert np.median(gaps[face]) < 3.5


def test_a_slide_that_does_not_lean_is_the_first_one():
    top = raylith.Rock("mica_schist").cut(N, N, pixel_um=PIXEL, seed=3, supersample=1)
    flat = top.across((0, 90), depth_um=200)
    assert flat.grain_map().shape == (N, N)
    assert (flat.grain_map() == top.grain_map()).mean() > 0.99
    gap = degrees(matrices(top.quaternion_map()), matrices(flat.quaternion_map()))
    assert np.nanpercentile(gap, 90) < 0.1


def test_a_schist_shows_its_plates_lying_flat():
    """The foliation is upright in the usual slide and from the side, and lies flat in front."""
    recipe = """
name: plates
mosaic: { size_um: 200 }
phases:
  - { mineral: quartz, fraction: rest }
  - { mineral: biotite, fraction: 0.15, habit: crystal, size_um: 300, placement: { alignment: 1 } }
"""
    slides = raylith.Rock.from_yaml(recipe).cut_three(300, 300, pixel_um=10, seed=2, supersample=1)
    long = []
    for slide in slides:
        g = slide.grains()
        mine = (np.array(g["mineral"]) == "biotite") & ~np.array(g["cut"]) & (np.array(g["area_um2"]) > 5000)
        long.append(np.median(np.array(g["aspect"])[mine]))
    assert long[0] > 2.5 and long[2] > 2.5 and long[1] < 1.8, long


def test_shares_stay():
    """The rock around holds as much of each mineral as the first slide."""
    held = {}
    for seed in range(6):
        for face, slide in enumerate(raylith.Rock("mica_schist").cut_three(N, N, pixel_um=15, seed=seed, supersample=1)):
            for mineral, m in slide.stats()["minerals"].items():
                held.setdefault(mineral, [[], [], []])[face].append(m["share"])
    for mineral, wide in (("quartz", 0.05), ("muscovite", 0.05), ("biotite", 0.06)):
        top, front, side = np.mean(held[mineral], axis=1)
        assert front == pytest.approx(top, abs=wide) and side == pytest.approx(top, abs=wide), (mineral, top, front, side)


def test_two_calls_cut_one_block():
    top, front, _ = block("granite")
    again = top.across("front")
    assert np.array_equal(front.mineral_map(), again.mineral_map())
    assert np.array_equal(front.image(), again.image())
    # A slanted slide through the same line.
    slanted = top.across((45, 90))
    row = slanted.grain_map()[slanted.grain_map().shape[0] // 2]
    skip = (N - len(row)) // 2
    assert (row == top.grain_map()[N // 2, skip:skip + len(row)]).mean() > 0.8


def test_everything_works_on_them():
    front = raylith.Rock("lithic_sandstone").cut(100, 80, pixel_um=8, seed=1, direction="front")
    assert front.grain_map().shape == (80, 100)
    assert front.check()["holes"] == front.check()["overlaps"] == 0
    for mode in ("ppl", "xpl", "rl"):
        assert front.image(mode).std() > 0
    assert len(front.grains()["grain"]) > 5 and front.stats()["all"]["grains"] > 5
    for ask in (front.true_stats, front.volume, front.across):
        with pytest.raises(raylith.RaylithError, match="cut across another one"):
            ask()


def test_directions_and_places():
    top = raylith.Rock("marble").cut(60, 40, pixel_um=10, seed=1, supersample=1)
    assert top.across().grain_map().shape == (40, 60)
    assert top.across("side").grain_map().shape == (40, 40)
    assert top.across("front", depth_um=200).grain_map().shape == (20, 60)
    assert top.across("front", width=20, height=10).grain_map().shape == (10, 20)
    back, fore = (top.across("front", through_um=(300, y, 0)) for y in (100, 300))
    assert (back.mineral_map().shape == fore.mineral_map().shape) and not np.array_equal(back.grain_map(), fore.grain_map())
    assert np.array_equal(top.across([90, 90]).grain_map(), top.across("front").grain_map())
    for wrong, told in (("up", "direction must be"), ((200, 0), "tilt from 0 to 180"), (5, "direction must be"), (["front", "up"], "'up'")):
        with pytest.raises(raylith.RaylithError, match=told):
            top.across(wrong)
    with pytest.raises(raylith.RaylithError, match="leaves the block"):
        top.across("front", height=100)
    with pytest.raises(raylith.RaylithError, match="out of the block"):
        top.across("front", through_um=(300, 900, 0))


def test_command_line_and_simulation(tmp_path, capsys):
    cut = ["--width", "60", "--height", "50", "--pixel-um", "10", "--supersample", "1", "--mode", "xpl", "--out", str(tmp_path)]
    assert main(["render", "marble", *cut, "--three", "--maps", "grain"]) == 0
    assert {f"marble_{face}_{what}.png" for face in ("top", "front", "side") for what in ("xpl_0", "grain")} \
        == {p.name for p in tmp_path.glob("*.png")}
    assert main(["render", "marble", *cut, "--direction", "60,30"]) == 0
    assert (tmp_path / "marble_xpl_0.png").exists()
    assert main(["render", "marble", *cut, "--direction", "up"]) == 2
    assert main(["render", "marble", *cut, "--three", "--volume"]) == 2
    capsys.readouterr()

    text = "rocks: [marble]\ncount: 2\ncut: {{ width: 40, height: 30, pixel_um: 10, supersample: 1, direction: {} }}\nviews: [{{ mode: xpl }}]"
    sample = raylith.Simulation.from_yaml(text.format("[{ between: [20, 80] }, 45]"))[0]
    assert sample.images[0].shape == (30, 40, 3)
    assert 20 < json.loads(json.dumps(sample.settings))["cut"]["direction"][0] < 80
    with pytest.raises(raylith.RaylithError, match="direction must be"):
        raylith.Simulation.from_yaml(text.format("up"))
