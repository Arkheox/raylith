import importlib.util
from pathlib import Path

import numpy as np
import pytest

import raylith
from raylith import Catalog, RaylithError, Rock
from raylith.cli import main


def matrices(angles):
    a, b, c = np.moveaxis(np.radians(np.asarray(angles, float)), -1, 0)

    def turn(t, i, j):
        m = np.zeros((*t.shape, 3, 3))
        m[...] = np.eye(3)
        m[..., i, i] = m[..., j, j] = np.cos(t)
        m[..., j, i], m[..., i, j] = np.sin(t), -np.sin(t)
        return m
    return turn(a, 0, 1) @ turn(b, 1, 2) @ turn(c, 0, 1)


@pytest.fixture(scope="module")
def section():
    return Rock("quartz_mylonite").cut(90, 60, pixel_um=6, seed=3)


@pytest.fixture(scope="module")
def file(section, tmp_path_factory):
    path = tmp_path_factory.mktemp("ebsd") / "rock.ctf"
    raylith.save_ebsd(path, section, every=2)
    return path


def table(path):
    lines = path.read_text(encoding="latin-1").splitlines()
    start = next(k for k, line in enumerate(lines) if line.startswith("Phase\t"))
    return lines[:start], np.array([[float(v) for v in line.split("\t")] for line in lines[start + 1:]])


def test_the_file_tells_the_same_crystals_seen_with_y_up(section, file):
    head, rows = table(file)
    assert "XCells\t45" in head and "YCells\t30" in head and "XStep\t12" in head
    assert rows.shape == (45 * 30, 11)
    ours = section.orientation_map()[::2, ::2].reshape(-1, 3)
    known = rows[:, 0] > 0
    assert known.mean() > 0.9
    # Independent of the formula: the axes of the crystal, y turned up, are the same lines, all three reversed.
    seen = matrices(ours[known]) * np.array([1, -1, 1])[:, None]
    np.testing.assert_allclose(matrices(rows[known, 5:8]), -seen, atol=1e-5)


def test_quaternions_with_y_up_are_those_of_the_file(section, file):
    _, rows = table(file)
    known = rows[:, 0] > 0
    ours = section.quaternion_map()[::2, ::2].reshape(-1, 4)[known]
    dots = (raylith.flip_y(ours) * raylith.euler_to_quaternion(rows[known, 5:8])).sum(-1)
    np.testing.assert_allclose(abs(dots), 1, atol=1e-9)
    np.testing.assert_allclose(abs((raylith.flip_y(raylith.flip_y(ours)) * ours).sum(-1)), 1, atol=1e-6)


def test_another_program_reads_the_same_axes(section, file):
    """orix, by other authors: `pip install orix`. It turns the slide into the crystal, the opposite of Raylith."""
    read = pytest.importorskip("orix.io").load(str(file))
    known = read.phase_id >= 0
    theirs = read.rotations.data.reshape(-1, 4)[known] * [1, -1, -1, -1]
    ours = raylith.flip_y(section.quaternion_map()[::2, ::2].reshape(-1, 4)[known])
    np.testing.assert_allclose(abs((theirs * ours).sum(-1)), 1, atol=1e-6)


def test_another_program_computes_the_same_angles():
    """Direction of the crystals, optic axes and angles between neighbours, by orix: see examples/orix_check.py."""
    pytest.importorskip("orix")
    path = Path(__file__).parents[1] / "examples" / "orix_check.py"
    spec = importlib.util.spec_from_file_location("orix_check", path)
    check = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(check)
    gaps = check.compare(("quartzite", "dunite"))
    assert len(gaps) == 3
    for title, found in gaps.items():
        assert len(found) > 1000 and np.median(found) < 1e-4 and found.max() < 5e-3, title


def test_phases_carry_their_cell_and_symmetry(section, file):
    head, rows = table(file)
    quartz = next(line for line in head if "\tquartz\t" in line)
    assert quartz.startswith("4.9133;4.9133;5.4053\t90;90;120\tquartz\t7")
    names = [line.split("\t")[2] for line in head[next(k for k, line in enumerate(head) if line.startswith("Phases\t")) + 1:]]
    minerals = section.mineral_map()[::2, ::2].ravel()
    for number, name in enumerate(names, 1):
        assert set(minerals[rows[:, 0] == number]) == {section.minerals.index(name)}


def test_a_file_comes_back_as_a_recipe(section, file):
    angles = raylith.read_ebsd(file, "Quartz", most=10**6)
    maps = section.orientation_map()[::2, ::2]
    quartz = maps[section.mineral_map()[::2, ::2] == section.minerals.index("quartz")]
    np.testing.assert_allclose(matrices(angles), matrices(quartz), atol=1e-3)
    few = raylith.read_ebsd(file, "quartz", most=50)
    assert len(few) == 50
    rock = Rock.from_dict({"version": 1, "name": "copy", "mosaic": {"size_um": 60}, "phases": [
        {"mineral": "quartz", "fraction": "rest", "lattice": [{"euler_deg": few, "spread_deg": 2}]}]})
    rock.cut(20, 20)


def test_what_cannot_be_read_says_why(tmp_path, file, section):
    with pytest.raises(RaylithError, match="it has .*quartz"):
        raylith.read_ebsd(file, "topaz")
    with pytest.raises(RaylithError, match="no point of phase 9"):
        raylith.read_ebsd(file, 9)
    other = tmp_path / "x.ctf"
    other.write_text("hello")
    with pytest.raises(RaylithError, match="not a .ctf file"):
        raylith.read_ebsd(other, 1)
    with pytest.raises(RaylithError, match="as .ctf"):
        raylith.save_ebsd(tmp_path / "x.ang", section)


def test_commands(tmp_path, file, capsys):
    assert main(["render", "granite", "--width", "60", "--height", "60", "--mode", "xpl", "--ebsd", "--out", str(tmp_path)]) == 0
    assert (tmp_path / "granite.ctf").exists()
    capsys.readouterr()
    assert main(["ebsd", str(file), "quartz", "--most", "5"]) == 0
    text = capsys.readouterr().out
    rock = Rock.from_yaml("version: 1\nname: x\nmosaic: {size_um: 90}\nphases:\n  - mineral: quartz\n    fraction: rest\n"
                          + "".join("    " + line + "\n" for line in text.splitlines()))
    assert len(rock.to_dict()["phases"][0]["lattice"][0]["euler_deg"]) == 5


def test_every_transparent_mineral_has_a_cell():
    catalog = Catalog()
    assert [m for m in catalog.names() if m != "usual" and "cell" not in catalog.entry(m) and "crystal_system" in catalog.entry(m)] == []
