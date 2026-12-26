"""The grey images of a scanner, the film that goes through the rock, and the saw of the 3D page."""
import json
import math

import numpy as np
import pytest
import raylith
from PIL import Image
from raylith import cli

# g/cm3, usual values of textbooks (middle of the range).
KNOWN = {"quartz": 2.65, "calcite": 2.71, "orthoclase": 2.56, "microcline": 2.56, "muscovite": 2.82, "biotite": 3.05, "garnet": 4.32,
         "kyanite": 3.62, "andalusite": 3.15, "sillimanite": 3.24, "staurolite": 3.76, "zircon": 4.67, "apatite": 3.19, "magnetite": 5.18,
         "ilmenite": 4.75, "pyrite": 5.01, "chalcopyrite": 4.2, "galena": 7.58, "sphalerite": 4.05, "bornite": 5.07, "tennantite": 4.65,
         "epidote": 3.45, "augite": 3.4, "hornblende": 3.2, "tourmaline": 3.24, "chlorite": 2.8, "lizardite": 2.57, "antigorite": 2.6}


@pytest.fixture(scope="module")
def sandstone():
    return raylith.Rock("sandstone").cut(60, 50, pixel_um=20, seed=5, supersample=1)


def test_densities_follow_from_the_formula_and_the_cell():
    for name, value in KNOWN.items():
        assert raylith.density(name) == pytest.approx(value, rel=0.04), name
    assert [round(raylith.density("plagioclase", x), 2) for x in (0, 1)] == [2.62, 2.76]
    assert raylith.density("olivine", 0.0) > raylith.density("olivine", 0.5) > raylith.density("olivine", 1.0)
    for name in raylith.minerals():
        assert 2.5 < raylith.density(name) < 8


def test_attenuation_adds_the_elements():
    # Tables of the NIST at 50 keV: silicon 0.4385, oxygen 0.2132 cm2/g.
    silica = (28.085 * 0.4385 + 2 * 15.999 * 0.2132) / 60.083
    assert raylith.attenuation("quartz", 50) == pytest.approx(silica * raylith.density("quartz"), rel=1e-3)
    # Between two lines of the table, on a power law; and on both sides of the edge of lead, at 88 keV.
    middle = raylith.attenuation("quartz", math.sqrt(50 * 60))
    assert middle == pytest.approx(math.sqrt(raylith.attenuation("quartz", 50) * raylith.attenuation("quartz", 60)), rel=0.01)
    assert raylith.attenuation("galena", 88.1) > 3 * raylith.attenuation("galena", 87.9)
    order = [raylith.attenuation(m) for m in ("pore", "quartz", "calcite", "garnet", "pyrite", "zircon", "galena")]
    assert order == sorted(order) and order[0] == 0
    assert raylith.attenuation("olivine", composition=0.0) > 2 * raylith.attenuation("olivine", composition=1.0)
    assert raylith.attenuation("glass") > raylith.attenuation("quartz")
    for wrong in (lambda: raylith.attenuation("quartz", 5), lambda: raylith.attenuation("unobtainium")):
        with pytest.raises((raylith.RaylithError, KeyError)):
            wrong()


def test_scan_without_flaws_is_the_truth(sandstone):
    clean = dict(blur=0, noise=0, rings=0, cupping=0, step_um=20, depth_um=300)
    out = raylith.scan(sandstone, **clean)
    volume = sandstone.volume(step_um=20, depth_um=300)
    assert (out["mineral"] == volume["mineral"]).all() and (out["grain"] == volume["grain"]).all()
    for name, value in out["attenuation_per_cm"].items():
        assert out["grey"][out["mineral"] == out["minerals"].index(name)] == pytest.approx(value)
    assert out["attenuation_per_cm"]["pore"] == 0
    given = raylith.scan(sandstone, **clean, attenuation_per_cm={"quartz": 7.0})
    assert given["grey"].max() == 7


def test_scan_follows_the_minerals_of_the_recipe():
    recipe = """name: own
mosaic: { size_um: 300 }
phases:
- { mineral: my_mineral, fraction: 0.4, habit: crystal, size_um: 300 }
- { mineral: calcite, fraction: rest }
minerals:
  my_mineral: { optical_class: isotropic, n: 1.7@ }
  calcite: { chemistry: { formula: CaCO3, density: 5.42 } }
"""
    clean = dict(blur=0, noise=0, step_um=40)
    s = raylith.Rock.from_yaml(recipe.replace("@", ", chemistry: { formula: SiO2, density: 2.2 }")).cut(40, 40, pixel_um=20)
    found = raylith.scan(s, **clean)["attenuation_per_cm"]
    assert found["my_mineral"] == pytest.approx(raylith.attenuation("quartz") * 2.2 / raylith.density("quartz"))
    assert found["calcite"] == pytest.approx(raylith.attenuation("calcite") * 5.42 / raylith.density("calcite"))
    s = raylith.Rock.from_yaml(recipe.replace("@", "")).cut(40, 40, pixel_um=20)
    with pytest.raises(raylith.RaylithError, match="chemistry"):
        raylith.scan(s, **clean)
    assert raylith.scan(s, **clean, attenuation_per_cm={"my_mineral": 3})["attenuation_per_cm"]["my_mineral"] == 3


def test_flaws_have_the_size_asked(sandstone):
    base = dict(step_um=20, depth_um=600)
    none = dict(blur=0, noise=0, rings=0, cupping=0)
    clean = raylith.scan(sandstone, **base, **none)["grey"]
    mean = clean.mean()
    noisy = raylith.scan(sandstone, **base, **{**none, "noise": 0.1})["grey"] - clean
    assert noisy.std() == pytest.approx(0.1 * mean, rel=0.03) and abs(noisy.mean()) < 0.002 * mean
    soft = raylith.scan(sandstone, **base, **{**none, "blur": 1.0})["grey"]
    assert soft.std() < 0.95 * clean.std() and soft.mean() == pytest.approx(mean, rel=0.02)
    rings = raylith.scan(sandstone, **base, **{**none, "rings": 0.1})["grey"] - clean
    y, x = np.mgrid[:50, :60]
    ring = np.rint(np.hypot(y - 24.5, x - 29.5))
    assert np.ptp(rings[0][ring == 12]) < 1e-5 and rings.std() > 0.05 * mean
    cup = raylith.scan(sandstone, **base, **{**none, "cupping": 0.4})["grey"]
    ratio = cup[clean > 0] / clean[clean > 0]
    assert ratio.min() == pytest.approx(0.8, abs=0.01) and ratio.max() == pytest.approx(1.2, abs=0.01)
    one, same, other = (raylith.scan(sandstone, **base, seed=s)["grey"] for s in (1, 1, 2))
    assert (one == same).all() and (one != other).any()


def test_scan_files(sandstone, tmp_path):
    tifffile = pytest.importorskip("tifffile")
    out = raylith.save_scan(tmp_path / "a.tif", sandstone, step_um=20, depth_um=200, black=0, white=2)
    with tifffile.TiffFile(tmp_path / "a.tif") as f:
        grey, about = f.asarray(), f.imagej_metadata
    assert grey.dtype == np.uint16 and grey.shape == out["grey"].shape
    assert grey / 65535 * 2 == pytest.approx(np.clip(out["grey"], 0, 2), abs=1e-4)
    assert about["spacing"] == 20 and "not by a scanner" in about["Info"] and "quartz = " in about["Info"]
    raylith.save_scan(tmp_path / "a.npz", sandstone, step_um=20, depth_um=200)
    with np.load(tmp_path / "a.npz") as f:
        assert f["grey"].shape == f["mineral"].shape and json.loads(str(f["attenuation_per_cm"]))["quartz"] > 0.8
    for wrong in (dict(noise=-1), dict(cupping=1), dict(energy_kev=500), dict(attenuation_per_cm={"gold": 1}), dict(blur=float("nan"))):
        with pytest.raises(raylith.RaylithError):
            raylith.scan(sandstone, step_um=40, **wrong)
    with pytest.raises(raylith.RaylithError):
        raylith.save_scan(tmp_path / "a.png", sandstone)
    with pytest.raises(raylith.RaylithError):
        raylith.save_scan(tmp_path / "b.tif", sandstone, step_um=40, black=2, white=1)


def frames(path):
    with Image.open(path) as film:
        for k in range(film.n_frames):
            film.seek(k)
            yield np.asarray(film.convert("RGB"))


def test_dive_shows_the_slides_one_after_the_other(tmp_path):
    s = raylith.Rock("marble").cut(50, 40, pixel_um=20, seed=3, supersample=1)
    raylith.save_dive(tmp_path / "a.png", s, "ppl", length_um=60, step_um=30, camera=None)
    shown = list(frames(tmp_path / "a.png"))
    assert len(shown) == 4  # three slides, then back through the middle one
    slides = s.across((0, 90), through_um=[[500, 400, z] for z in (30, 0, -30)], depth_um=60)
    for picture, slide in zip(shown, slides):
        assert (picture == slide.image("ppl", camera=None)).all()
    assert (shown[3] == shown[1]).all() and (shown[0] != shown[1]).any()


@pytest.mark.parametrize("way", ["top", "front", "side"])
def test_quick_dive_agrees_with_the_slides(tmp_path, way):
    s = raylith.Rock("sandstone").cut(50, 40, pixel_um=20, seed=3, supersample=1)
    raylith.save_dive(tmp_path / "a.png", s, "mineral", direction=way, length_um=100, step_um=100, depth_um=800, back=False)
    first, last = frames(tmp_path / "a.png")
    move = {"top": (0, 0, 50), "front": (0, -50, 0), "side": (-50, 0, 0)}[way]
    places = [[500 + s * move[0], 400 + s * move[1], s * move[2]] for s in (1, -1)]
    slides = s.across((0, 90) if way == "top" else way, through_um=places, depth_um=800)
    for shown, slide in zip((first, last), slides):
        truth = raylith.color_map(slide, "mineral", legend=False)
        assert shown.shape == truth.shape
        # A cube is read 10 um away from the slide at most: only the contacts differ.
        assert (shown == truth).all(-1).mean() > 0.85
        assert (shown[:, ::-1] == truth).all(-1).mean() < 0.8


def test_dive_refuses(tmp_path, sandstone):
    for wrong in (dict(mode="infrared"), dict(direction="back"), dict(length_um=5), dict(direction="front", length_um=5000), dict(step_um=0),
                  dict(mode="mineral", exposure=2)):
        with pytest.raises(raylith.RaylithError):
            raylith.save_dive(tmp_path / "a.webp", sandstone, **wrong)
    with pytest.raises(raylith.RaylithError):
        raylith.save_dive(tmp_path / "a.avi", sandstone)
    for wrong in ([], [[1, 2]], [[0, 0, float("inf")]]):
        with pytest.raises(raylith.RaylithError):
            sandstone.across(through_um=wrong)
    with pytest.raises(raylith.RaylithError):
        sandstone.across(["front", "side"], through_um=[[600, 500, 0]] * 3)


def test_cubes_of_the_saw_hold_the_grains_of_the_volume(tmp_path, sandstone):
    solid = sandstone.solid(depth_um=600, points=40, cubes=60)
    cubes, volume = solid["cubes"], sandstone.volume(depth_um=600, step_um=20)
    assert cubes.shape == volume["grain"].shape == (30, 50, 60)
    numbers = np.append(0, solid["grain"])[cubes[::-1]]
    known = (volume["grain"] <= solid["known"]) & (volume["mineral"] != volume["minerals"].index("pore"))
    assert (numbers == volume["grain"])[known].all()
    raylith.save_solid(tmp_path / "saw.html", sandstone, points=30, saw_points=20)
    raylith.save_solid(tmp_path / "light.html", sandstone, points=30, saw_points=0)
    assert '"cubes_size":[20,17,8]' in (tmp_path / "saw.html").read_text(encoding="utf-8")
    assert '"cubes":""' in (tmp_path / "light.html").read_text(encoding="utf-8")
    with pytest.raises(raylith.RaylithError):
        raylith.save_solid(tmp_path / "saw.html", sandstone, saw_points=1000)


def test_command_line(tmp_path, capsys):
    pytest.importorskip("tifffile")
    small = ["render", "marble", "--width", "40", "--height", "40", "--out", str(tmp_path)]
    assert cli.main([*small, "--scan", "tif", "npz", "--volume-step-um", "4", "--volume-depth-um", "40", "--energy-kev", "60",
                     "--dive", "gif", "--dive-view", "scan", "--dive-length-um", "40"]) == 0
    assert "calcite 1." in capsys.readouterr().out
    assert {"marble_scan.tif", "marble_scan.npz", "marble_scan_dive.gif"} <= {p.name for p in tmp_path.iterdir()}
    assert cli.main([*small, "--three", "--scan"]) == 2
