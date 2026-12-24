import csv
import json
import subprocess
import sys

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
        assert minerals.shape == grains.shape == (40, 60) and grains.min() == 1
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
        ({"rock": []}, "unknown name 'rock', did you mean 'rocks'"),
        ({"rocks": ["cheese"]}, r"rocks\[0\]: unknown rock 'cheese'"),
        ({"rocks": ["none.yml"]}, r"rocks\[0\]: .*none.yml"),
        ({"rocks": ["marble", "marble"]}, "two rocks are named 'marble'"),
        ({"views": [{"mode": "xpl", "stage": 3}]}, r"views\[0\]: unknown name 'stage'"),
        ({"cut": {"pixel_um": {"between": [4, 2]}}}, r"cut.pixel_um: 'between' needs"),
        ({"camera": {"noise": 7}}, "noise must be between 0 and 1"),
        ({"settings": {"light": {"lamp": "candle"}}}, "settings.light.lamp must be one of"),
        ({"output": {"labels": {"quartz": 1}}}, "no code for"),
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
