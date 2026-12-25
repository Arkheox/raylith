import csv
import json
import subprocess
import sys
import zlib

import numpy as np
import pytest
import raylith
from PIL import Image
from raylith.cli import main

DATA = {
    "rocks": ["granite", "marble"],
    "count": 3,
    "seed": 4,
    "cut": {"width": 60, "height": 40, "pixel_um": {"between": [15, 25]}},
    "views": [{"mode": "ppl"}, {"mode": "xpl", "stage_deg": [0, 45]}],
    "camera": {"blur_um": {"between": [0.4, 1.4]}},
    "output": {"coco": True},
}


def files(folder):
    return {str(p.relative_to(folder)): p.read_bytes() for p in folder.rglob("*.*")}


def test_files_line_up_and_can_be_reproduced(tmp_path):
    simulation = raylith.Simulation(DATA)
    simulation.run(tmp_path / "a")
    raylith.Simulation.from_yaml(simulation.to_yaml()).run(tmp_path / "b")
    assert files(tmp_path / "a") == files(tmp_path / "b")

    samples = [json.loads(line) for line in open(tmp_path / "a/manifest.jsonl")]
    assert [s["rock"] for s in samples] == ["granite", "marble", "granite"]
    assert len({s["seed"] for s in samples}) == len({s["cut"]["pixel_um"] for s in samples}) == 3
    for s in samples:
        assert len(s["images"]) == 3 and all((tmp_path / "a" / f).exists() for f in s["images"])
        minerals, grains = (
            np.asarray(Image.open(tmp_path / "a" / s["maps"][m])) for m in ("mineral", "grain")
        )
        assert minerals.shape == grains.shape == (40, 60) and grains.max() > 1
        assert set(np.unique(minerals)) <= set(simulation.labels.values())


def test_measures_are_written_next_to_the_images(tmp_path):
    maps = list(raylith.simulation.MAPS)
    simulation = raylith.Simulation({**DATA, "count": 1, "output": {"maps": maps, "stats": True}})
    simulation.run(tmp_path)
    sample, line = simulation[0], json.loads((tmp_path / "manifest.jsonl").read_text())
    for name, file in line["maps"].items():
        path = tmp_path / file
        read = np.load(path) if path.suffix == ".npy" else np.asarray(Image.open(path))
        assert np.array_equal(read, sample.maps[name], equal_nan=read.dtype.kind == "f"), name
    assert line["stats"] == sample.stats
    with open(tmp_path / line["grains"], newline="") as file:
        rows = list(csv.DictReader(file))
    assert {int(r["grain"]) for r in rows} == set(np.unique(sample.maps["grain"])) - {0}
    pixel = sample.settings["cut"]["pixel_um"]
    first = (sample.maps["grain"] == 1).sum() * pixel**2
    assert sum(float(r["area_um2"]) for r in rows if r["grain"] == "1") == pytest.approx(first, abs=0.01)


def test_pores_are_zero_and_tables_can_be_parquet(tmp_path):
    parquet = pytest.importorskip("pyarrow.parquet")
    output = {"maps": ["mineral", "grain", "structure"], "stats": True, "table": "parquet", "coco": True}
    simulation = raylith.Simulation({**DATA, "rocks": ["sandstone"], "count": 1, "output": output,
                                     "cut": {"width": 90, "height": 90, "pixel_um": 15}})
    assert simulation.labels["pore"] == 0 and min(v for k, v in simulation.labels.items() if k != "pore") == 1
    simulation.run(tmp_path)
    line = json.loads((tmp_path / "manifest.jsonl").read_text())
    pores = [np.asarray(Image.open(tmp_path / line["maps"][m])) == 0 for m in output["maps"]]
    assert pores[0].any() and (pores[0] == pores[1]).all() and (pores[0] == pores[2]).all()
    table = parquet.read_table(tmp_path / line["grains"]).to_pydict()
    sample = simulation[0]
    assert all(np.array_equal(table[name], values) for name, values in sample.grains.items())
    book = json.loads((tmp_path / "coco.json").read_text())
    assert "pore" not in {c["name"] for c in book["categories"]}
    assert all(a["category_id"] > 0 for a in book["annotations"])


@pytest.mark.parametrize("kind", ["png", "tif"])
def test_images_of_16_bits_are_read_back(tmp_path, kind):
    tifffile = pytest.importorskip("tifffile")
    simulation = raylith.Simulation({**DATA, "count": 1, "output": {"image": kind, "bits": 16}})
    simulation.run(tmp_path)
    sample = simulation[0]
    line = json.loads((tmp_path / "manifest.jsonl").read_text())
    for image, file in zip(sample.images, line["images"]):
        assert image.dtype == np.uint16 and len(np.unique(image)) > 256
        path = tmp_path / file
        read = tifffile.imread(path) if kind == "tif" else read_png16(path)
        assert (read == image).all()
        if kind == "png":  # another reader, which keeps the high byte
            assert (np.asarray(Image.open(path).convert("RGB")) == image >> 8).all()


def read_png16(path):
    """Checks the sums of the file and undoes the filter."""
    data, at, body = path.read_bytes(), 8, b""
    while at < len(data):
        size = int.from_bytes(data[at : at + 4], "big")
        part = data[at + 4 : at + 8 + size]
        assert zlib.crc32(part) == int.from_bytes(data[at + 8 + size : at + 12 + size], "big")
        if part[:4] == b"IHDR":
            width, height = (int.from_bytes(part[k : k + 4], "big") for k in (4, 8))
        body += part[4:] if part[:4] == b"IDAT" else b""
        at += 12 + size
    rows = np.frombuffer(zlib.decompress(body), np.uint8).reshape(height, -1)
    assert (rows[:, 0] == 2).all()
    values = np.cumsum(rows[:, 1:], 0, dtype=np.uint8)
    return values.copy().view(">u2").reshape(height, width, 3)


def open_tree(kind, path):
    if kind == "hdf5":
        return pytest.importorskip("h5py").File(path / "samples.h5", "r")
    return pytest.importorskip("zarr").open_group(path / "samples.zarr", mode="r")


@pytest.mark.parametrize("kind", ["hdf5", "zarr"])
def test_one_file_holds_the_same_samples(tmp_path, kind):
    pytest.importorskip({"hdf5": "h5py", "zarr": "zarr"}[kind])
    output = {"format": kind, "bits": 16, "stats": True, "coco": True, "maps": ["mineral", "grain", "slow"]}
    data = {**DATA, "rocks": ["granite", "sandstone"], "output": output}
    raylith.Simulation({**data, "count": 1}).run(tmp_path)
    # A sample cut short by a stop is computed again.
    text = (tmp_path / "manifest.jsonl").read_text()
    (tmp_path / "manifest.jsonl").write_text(text[:-30])
    simulation = raylith.Simulation(data)
    simulation.run(tmp_path)
    lines = [json.loads(line) for line in open(tmp_path / "manifest.jsonl")]
    assert len(lines) == len(simulation)
    root = open_tree(kind, tmp_path)
    labels = json.loads(root.attrs["labels"])
    assert labels == simulation.labels
    for sample, line in zip(simulation, lines):
        group = root[sample.name]
        assert group["images"].dtype == np.uint16
        assert (root[line["images"]][...] == np.stack(sample.images)).all()
        for name, values in sample.maps.items():
            assert np.array_equal(root[line["maps"][name]][...], values, equal_nan=values.dtype.kind == "f")
        assert json.loads(group.attrs["settings"]) == sample.settings
        assert json.loads(group.attrs["stats"]) == sample.stats == line["stats"]
        table = group["grains"]
        assert (table["area_px"][...] == sample.grains["area_px"]).all()
        assert (table["mineral"][...] == [labels[m] for m in sample.grains["mineral"]]).all()
    assert json.loads((tmp_path / "coco.json").read_text())["annotations"]


def test_a_missing_package_is_named(monkeypatch):
    monkeypatch.setitem(sys.modules, "h5py", None)
    with pytest.raises(raylith.RaylithError, match=r"pip install 'raylith\[hdf5\]'"):
        raylith.Simulation({**DATA, "output": {"format": "hdf5"}})


def test_a_stopped_run_goes_on(tmp_path):
    raylith.Simulation(DATA).run(tmp_path / "whole")
    part = tmp_path / "part"
    raylith.Simulation({**DATA, "count": 2}).run(part)
    text = (part / "manifest.jsonl").read_text()
    (part / "manifest.jsonl").write_text(text[:-40])  # stopped while writing
    raylith.Simulation(DATA).run(part)
    assert files(part) == files(tmp_path / "whole")
    with pytest.raises(raylith.RaylithError, match="holds another simulation"):
        raylith.Simulation({**DATA, "seed": 5}).run(part)


def test_samples_without_files_and_views_that_do_not_disturb_each_other():
    simulation = raylith.Simulation(DATA)
    sample = simulation[1]
    assert len(simulation) == 3 and sample.rock == "marble" and len(sample.images) == 3
    assert sample.maps["mineral"].shape == (40, 60)
    fewer = raylith.Simulation({**DATA, "views": DATA["views"][:1]})[1]
    assert (fewer.images[0] == sample.images[0]).all()
    assert (simulation[-2].images[0] == sample.images[0]).all()
    with pytest.raises(IndexError):
        simulation[3]


def test_coco_masks_decode_to_the_grains(tmp_path):
    raylith.Simulation(DATA).run(tmp_path)
    book = json.loads((tmp_path / "coco.json").read_text())
    samples = [json.loads(line) for line in open(tmp_path / "manifest.jsonl")]
    assert book["annotations"]
    for a in book["annotations"]:
        counts, (height, width) = a["segmentation"]["counts"], a["segmentation"]["size"]
        flat = np.repeat(np.arange(len(counts)) % 2, counts)
        inside = flat.reshape(height, width, order="F").astype(bool)
        x, y, w, h = a["bbox"]
        assert inside.sum() == a["area"] == inside[y : y + h, x : x + w].sum()
        minerals = np.asarray(Image.open(tmp_path / samples[a["image_id"]]["maps"]["mineral"]))
        assert (minerals[inside] == a["category_id"]).all()


@pytest.mark.parametrize(
    ("change", "message"),
    [
        ({"rock": []}, "rock: unknown name, did you mean 'rocks'"),
        ({"rocks": ["cheese"]}, r"rocks\[0\]: unknown rock 'cheese'"),
        ({"rocks": ["none.yml"]}, r"rocks\[0\]: .*none.yml"),
        ({"rocks": ["marble", "marble"]}, "two rocks are named 'marble'"),
        ({"views": [{"mode": "xpl", "stage": 3}]}, r"views\[0\].stage: unknown name"),
        ({"cut": {"pixel_um": {"between": [4, 2]}}}, r"cut.pixel_um: 'between' needs"),
        ({"camera": {"noise": 7}}, "noise must be between 0 and 1"),
        ({"settings": {"light": {"lamp": "candle"}}}, "settings.light.lamp must be one of"),
        ({"output": {"labels": {"quartz": 1}}}, "no code for"),
        ({"output": {"image": "jpg", "bits": 16}}, "holds 8 bits only"),
        ({"output": {"format": "hdf4"}}, "must be 'folder' or 'hdf5' or 'zarr'"),
        ({"output": {"maps": ["mineral"], "coco": True}}, "needs the maps"),
    ],
)
def test_mistakes_are_located(change, message):
    with pytest.raises(raylith.RaylithError, match=message):
        raylith.Simulation({**DATA, **change})


def test_command_line(tmp_path, capsys):
    recipe = tmp_path / "mine.yml"
    assert main(["list", "rocks"]) == 0 and "granite" in capsys.readouterr().out
    for name in ("quartz", "settings", "marble"):
        assert main(["show", name]) == 0
    capsys.readouterr()
    main(["show", "marble"])
    recipe.write_text(capsys.readouterr().out)
    (tmp_path / "all.yml").write_text(json.dumps({**DATA, "rocks": ["mine.yml"], "count": 1}))
    assert main(["check", str(recipe), str(tmp_path / "all.yml")]) == 0
    assert "Rock('marble'" in capsys.readouterr().out

    small = ["--width", "40", "--height", "30", "--seed", "2", "--out", str(tmp_path / "images")]
    change = ["--set", "settings.light.lamp=halogen"]
    assert main(["render", str(recipe), "--mode", "ppl", "--stage-deg", "0", "30", *small, *change]) == 0
    picture = Image.open(tmp_path / "images/marble_ppl_30.png")
    made = json.loads(picture.info["raylith"])
    again = raylith.Rock.from_dict(made["rock"]).cut(**made["cut"])
    camera = raylith.Camera(**made["camera"])
    assert (again.image(**made["view"], camera=camera) == np.asarray(picture)).all()

    assert main(["render", "marble", *small, "--maps", "mineral", "distance", "--stats"]) == 0
    assert main(["render", "marble", *small, "--mode", "ppl", "--solid", "html", "glb"]) == 0
    assert (tmp_path / "images/marble_solid.glb").read_bytes()[:4] == b"glTF"
    assert (tmp_path / "images/marble_solid.html").exists()
    assert main(["render", "marble", *small, "--mode", "ppl", "--bits", "16"]) == 0
    deep = tmp_path / "images/marble_ppl_0.png"
    assert read_png16(deep).shape == (30, 40, 3) and "rock" in json.loads(Image.open(deep).info["raylith"])
    printed = capsys.readouterr().out
    assert "calcite" in printed and "contacts" in printed
    assert np.load(tmp_path / "images/marble_distance.npy").shape == (30, 40)

    assert main(["run", str(tmp_path / "all.yml"), "--out", str(tmp_path / "out")]) == 0
    assert (tmp_path / "out/coco.json").exists()
    capsys.readouterr()
    assert main(["show", "granit"]) == 2
    assert "did you mean 'granite'?" in capsys.readouterr().err


def test_module_can_be_run():
    done = subprocess.run([sys.executable, "-m", "raylith", "--version"], capture_output=True, text=True)
    assert done.stdout.strip() == f"raylith {raylith.__version__}"


@pytest.mark.parametrize(("change", "told"), [
    ({"cut": {"width": "big"}}, "cut.width must be a whole number, got 'big'"),
    ({"cut": {"width": 0}}, "cut.width must be at least 1"),
    ({"cut": {"pixel_um": {"between": [-1, 3]}}}, "pixel_um"),
    ({"cut": {"pixel_um": {"between": ["a", 3]}}}, "cut.pixel_um: 'between' needs"),
    ({"camera": {"blur_um": {"between": [0, 5000]}}}, "camera.blur_um must be between"),
    ({"camera": {"tint": [1, 2]}}, "camera.tint: .* got \\[1, 2\\]"),
    ({"views": [{"mode": "ppl", "stage_deg": "a"}]}, "views\\[0\\].stage_deg must be a number, got 'a'"),
    ({"vary": "x"}, "vary must be a number"),
    ({"output": {"maps": "mineral"}}, "output.maps must be a list"),
    ({"output": {"labels": 3}}, "output.labels must hold"),
    ({"output": {"quality": 0}}, "output.quality"),
    ({"output": {"stats": "yes"}}, "output.stats must be true or false"),
    ({"output": {"measures": {"pore": {}}}}, "output.measures.pore: unknown measure, did you mean 'pores'"),
    ({"output": {"measures": ["pores"]}}, "output.measures must hold"),
])
def test_wrong_values_are_told_before_computing(change, told):
    with pytest.raises(raylith.RaylithError, match=told):
        raylith.Simulation({"rocks": ["marble"], **change})


CONOSCOPY = {"per_mineral": 2, "pick": "optic_axis", "least_um": {"between": [30, 60]}, "stage_deg": [0, 45], "size_px": 41}


@pytest.mark.parametrize("kind", ["folder", "hdf5", "zarr"])
def test_interference_figures_are_written_with_their_truth(tmp_path, kind):
    if kind != "folder":
        pytest.importorskip({"hdf5": "h5py", "zarr": "zarr"}[kind])
    output = {"format": kind, "image": "png", "bits": 16}
    simulation = raylith.Simulation({**DATA, "count": 2, "conoscopy": CONOSCOPY, "output": output})
    simulation.run(tmp_path)
    for sample, line in zip(simulation, map(json.loads, open(tmp_path / "manifest.jsonl"))):
        assert len(sample.figures) == len(line["figures"]) >= 2 and 30 <= line["conoscopy"]["least_um"] <= 60
        codes, grains = sample.maps["mineral"], sample.maps["grain"]
        for figure, entry in zip(sample.figures, line["figures"]):
            at = entry["row"], entry["column"]
            assert codes[at] == simulation.labels[entry["mineral"]] and grains[at] == entry["grain"]
            assert {k: entry[k] for k in figure.truth} == json.loads(json.dumps(figure.truth))
            if kind == "folder":
                read = read_png16(tmp_path / entry["file"])
            else:
                read = open_tree(kind, tmp_path)[entry["file"]][entry["index"]]
            assert (read == figure.image).all() and read.shape == (41, 41, 3)
    # The images and the maps are those of the same simulation without figures.
    plain = raylith.Simulation({**DATA, "count": 2, "output": output})[1]
    assert (plain.images[0] == simulation[1].images[0]).all() and plain.figures == []


def test_mistakes_of_conoscopy_are_told_before_computing():
    wrong = {"per_mineral": 1.5, "pick": "best", "minerals": ["quarz"], "aperture": {"between": [0.5, 1.2]}, "size": 3,
             "plate_nm": "a"}
    with pytest.raises(raylith.RaylithError) as e:
        raylith.Simulation({**DATA, "conoscopy": wrong})
    assert {p["place"] for p in e.value.problems} == {f"conoscopy.{n}" for n in ({*wrong} - {"minerals"} | {"minerals[0]"})}
    with pytest.raises(raylith.RaylithError, match=r"conoscopy.minerals\[0\]: no mineral named 'quarz'.*did you mean 'quartz'"):
        raylith.Simulation({**DATA, "conoscopy": {"minerals": ["quarz"]}})
    assert len(raylith.Simulation({**DATA, "conoscopy": {}})[0].figures) >= 2


def test_maps_in_colours_are_written_next_to_the_numbers(tmp_path):
    text = """
rocks: [sandstone]
count: 1
cut: { width: 60, height: 50, pixel_um: 8, supersample: 1 }
views: [{ mode: ppl }]
output: { image: png, maps: [mineral, grain, purity], color: { quartz: "#010203" } }
"""
    raylith.Simulation.from_yaml(text).run(tmp_path)
    line = json.loads((tmp_path / "manifest.jsonl").read_text())
    assert set(line["colors"]) == {"mineral", "grain", "purity"}
    labels = json.loads((tmp_path / "labels.json").read_text())
    codes = np.asarray(Image.open(tmp_path / line["maps"]["mineral"]))
    shown = np.asarray(Image.open(tmp_path / line["colors"]["mineral"]))[:50, :60]
    assert (shown[codes == labels["quartz"]] == [1, 2, 3]).all() and (codes == labels["quartz"]).any()


@pytest.mark.parametrize(("output", "told"), [
    ("{ color: { quarz: '#ffffff' } }", "did you mean 'quartz'"), ("{ color: 3 }", "true, false"),
    ("{ color: true, format: hdf5 }", "format 'folder'"),
])
def test_wrong_colours_of_a_simulation_are_told(output, told):
    with pytest.raises(raylith.RaylithError, match=told):
        raylith.Simulation.from_yaml(f"rocks: [granite]\noutput: {output}\n")
