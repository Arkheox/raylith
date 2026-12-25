"""The flaws of the photograph, asked on the command line: the same images as in Python."""
import numpy as np
from PIL import Image

from raylith import Camera, Rock
from raylith.cli import main

SIZE = ["--width", "60", "--height", "50", "--mode", "xpl"]


def test_each_flaw_gives_the_image_of_python(tmp_path):
    section = Rock("granite").cut(60, 50, pixel_um=2.0)
    asked = [(["--blur-um", "6"], {"camera": Camera(blur_um=6)}), (["--noise", "0.05"], {"camera": Camera(noise=0.05)}),
             (["--vignetting", "0.8"], {"camera": Camera(vignetting=0.8)}), (["--analyzer-offset-deg", "20"], {"analyzer_offset_deg": 20}),
             (["--ideal"], {"camera": None})]
    usual = section.image("xpl")
    for k, (options, view) in enumerate(asked):
        assert main(["render", "granite", *SIZE, *options, "--out", str(tmp_path / str(k))]) == 0
        made = np.asarray(Image.open(tmp_path / str(k) / "granite_xpl_0.png"))
        assert np.array_equal(made, section.image("xpl", **view)), options
        assert not np.array_equal(made, usual), options


def test_a_flaw_and_the_perfect_image_do_not_go_together(tmp_path, capsys):
    assert main(["render", "granite", *SIZE, "--ideal", "--blur-um", "3", "--out", str(tmp_path / "no")]) != 0
    assert "--blur-um" in capsys.readouterr().err and not (tmp_path / "no").exists()
