"""The rock in small cubes: the same rock as the slide, its surfaces and its recipe."""
import numpy as np
import pytest

import raylith


def cut(name, side=150, pixel_um=6, seed=3):
    return raylith.Rock(name).cut(side, side, pixel_um=pixel_um, seed=seed, supersample=1)


@pytest.mark.parametrize("name", ["granite", "lithic_sandstone", "mica_schist", "quartz_mylonite"])
@pytest.mark.parametrize("particles", [False, True])
def test_the_slide_lies_in_the_middle(name, particles):
    s = cut(name)
    v = s.volume(depth_um=30, step_um=6, particles=particles)
    assert v["mineral"].shape == v["grain"].shape == (5, 150, 150) and v["top_um"] == pytest.approx(30)
    sure = s.purity_map() == 1
    seen = s.particle_map() if particles else s.grain_map()
    for layer in v["grain"]:
        # The light leaves out slivers thinner than its steps, where two grains meet.
        assert (layer == seen)[sure].mean() > 0.998
    # One crystal is of one mineral, and holes have no number.
    assert not particles or name != "lithic_sandstone" or len(np.unique(v["grain"])) < len(np.unique(s.grain_map()))
    holes = [k for k, m in enumerate(v["minerals"]) if m in ("pore", "air")]
    assert particles or np.array_equal(v["grain"] == 0, np.isin(v["mineral"], holes))


def test_minerals_are_those_of_the_image():
    s = cut("marble")
    v = s.volume(depth_um=30, step_um=6)
    sure = s.purity_map() == 1
    assert v["minerals"] == s.minerals
    assert (v["mineral"][2] == s.mineral_map())[sure].mean() > 0.999


def test_cubes_and_surfaces_hold_as_much():
    s = cut("gabbro", pixel_um=20)
    v, solid = s.volume(step_um=20, depth_um=1500), s.solid(points=150, depth_um=1500)
    p, faces, sides = solid["points"].astype(float), solid["quads"], solid["sides"]
    a, b, c, d = (p[faces[:, k]] for k in range(4))
    part = (np.einsum("ij,ij->i", a, np.cross(b, c)) + np.einsum("ij,ij->i", a, np.cross(c, d))) / 6
    held = np.bincount(sides[:, 0], part, len(solid["grain"]) + 1) - np.bincount(sides[:, 1], part, len(solid["grain"]) + 1)
    numbers, count = np.unique(v["grain"], return_counts=True)
    cubes = dict(zip(numbers.tolist(), (count * 20.0**3).tolist()))
    large = np.argsort(-abs(held[1:]))[:10]
    for k in large:
        assert cubes[int(solid["grain"][k])] == pytest.approx(abs(held[k + 1]), rel=0.03)


def test_the_block_is_as_high_as_asked():
    s = raylith.Rock("mica_schist").cut(150, 150, pixel_um=6, seed=3, supersample=1)
    v = s.volume(depth_um=600, step_um=6)
    assert v["mineral"].shape == (100, 150, 150) and v["top_um"] == pytest.approx(315)
    garnet = v["mineral"] == v["minerals"].index("garnet")
    # Large crystals go on from one layer to the next.
    assert (garnet[1:] == garnet[:-1]).mean() > 0.97


def test_other_programs_read_the_same_cubes(tmp_path):
    tifffile, pyvista = pytest.importorskip("tifffile"), pytest.importorskip("pyvista")
    s = cut("sandstone", side=60)
    v = raylith.save_volume(tmp_path / "rock.npz", s, depth_um=120, step_um=6)
    back = np.load(tmp_path / "rock.npz")
    assert np.array_equal(back["mineral"], v["mineral"]) and back["minerals"].tolist() == v["minerals"] and back["step_um"] == 6
    for kind in ("mineral", "grain"):
        raylith.save_volume(tmp_path / f"{kind}.tif", s, kind=kind, depth_um=120, step_um=6)
        with tifffile.TiffFile(tmp_path / f"{kind}.tif") as file:
            assert np.array_equal(file.asarray(), v[kind]) and len(file.pages) == 20
            assert file.imagej_metadata["spacing"] == 6 and file.imagej_metadata["unit"] in ("um", "µm")
            assert kind == "grain" or "0 = quartz" in file.imagej_metadata["Info"]
    raylith.save_volume(tmp_path / "rock.vti", s, depth_um=120, step_um=6)
    raylith.save_solid(tmp_path / "rock.vtp", s, depth_um=120, points=60)
    grid, surface = pyvista.read(tmp_path / "rock.vti"), pyvista.read(tmp_path / "rock.vtp")
    assert np.array_equal(np.asarray(grid.cell_data["grain"]).reshape(20, 60, 60)[::-1], v["grain"])
    # Both lie at the same place.
    assert grid.bounds == pytest.approx(surface.bounds, abs=0.01)


def test_mistakes_are_told(tmp_path):
    s = cut("marble", side=40)
    for wrong, words in (({"depth_um": 0}, "depth_um"), ({"step_um": -1}, "step_um"), ({"step_um": 1e5}, "wider"),
                         ({"step_um": 1, "most_cubes": 1000}, "make step_um larger")):
        with pytest.raises(raylith.RaylithError, match=words):
            s.volume(**wrong)
    with pytest.raises(raylith.RaylithError, match=".npz, .tif or .vti"):
        raylith.save_volume(tmp_path / "rock.stl", s)
    with pytest.raises(raylith.RaylithError, match="kind"):
        raylith.save_volume(tmp_path / "rock.tif", s, kind="pore")


def test_the_command_line_writes_them(tmp_path, capsys):
    pytest.importorskip("tifffile")
    from raylith import cli
    cli.main(["render", "marble", "--width", "40", "--height", "40", "--out", str(tmp_path), "--volume", "npz", "tif", "vti",
              "--volume-step-um", "4", "--volume-depth-um", "40"])
    names = {p.name for p in tmp_path.iterdir()}
    assert {"marble_volume.npz", "marble_volume_mineral.tif", "marble_volume_grain.tif", "marble_volume.vti"} <= names
    assert np.load(tmp_path / "marble_volume.npz")["mineral"].shape == (10, 20, 20)
    assert "mineral: 2 calcite" in capsys.readouterr().out
