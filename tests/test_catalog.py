"""Physical consistency checks for the mineral catalogue."""
from math import atan, degrees, sqrt
from pathlib import Path

import pytest
import yaml

CATALOG = yaml.safe_load(
    (Path(__file__).parents[1] / "catalog" / "mineral_catalog.yml").read_text(encoding="utf-8")
)
MINERALS = {name: m for name, m in CATALOG["minerals"].items() if name != "usual"}


def biaxial_records():
    for name, m in MINERALS.items():
        if m["optical_class"] != "biaxial":
            continue
        for rec in m.get("solid_solution", {}).get("nodes", [m]):
            yield pytest.param(rec, m, id=f"{name}/{rec.get('name', '')}")


def two_v_z(alpha, beta, gamma):
    return 2 * degrees(atan(sqrt((alpha**-2 - beta**-2) / (beta**-2 - gamma**-2))))


@pytest.mark.parametrize("rec,mineral", list(biaxial_records()))
def test_biaxial(rec, mineral):
    n = rec["indices"]
    assert n["alpha"] < n["beta"] <= n["gamma"]
    # beta is stored with 4 decimals, which moves 2V by a few degrees at most.
    assert two_v_z(**n) == pytest.approx(rec["two_v_z"], abs=3)
    for key, value in {**n, "two_v_z": rec["two_v_z"]}.items():
        low, high = rec["reported"][key]
        # Where published beta and 2V disagree, the entry declares how far beta moves.
        tol = rec.get("beta_tolerance", 0) + 1e-9 if key == "beta" else 1e-9
        assert low - tol <= value <= high + tol, key
    if "optical_sign" in mineral:
        assert (rec["two_v_z"] < 90) == (mineral["optical_sign"] == "+")


@pytest.mark.parametrize("name", [k for k, m in MINERALS.items() if m["optical_class"] == "uniaxial"])
def test_uniaxial(name):
    m = MINERALS[name]
    n = m["indices"]
    assert (n["epsilon"] > n["omega"]) == (m["optical_sign"] == "+")
    for key, (low, high) in m.get("reported", {}).items():
        assert low <= n[key] <= high
    for ray in ("omega", "epsilon") if "dispersion" in m else ():
        a, b, c, d, e = m["dispersion"][ray]
        l2 = 0.5893**2
        assert sqrt(1 + a + b * l2 / (l2 - c) + d * l2 / (l2 - e)) == pytest.approx(n[ray], abs=1e-4)


@pytest.mark.parametrize("name", [k for k, m in MINERALS.items() if "reflectance" in m])
def test_reflectance(name):
    r = MINERALS[name]["reflectance"]
    curves = [r[k] for k in ("R", "R1", "R2") if k in r]
    assert curves
    for curve in curves:
        assert len(r["wavelength_nm"]) == len(curve)
        assert all(0 < x < 100 for x in curve)
        # A misread digit shows up as a jump between neighbouring 20 nm steps.
        assert all(abs(x - y) < 6 for x, y in zip(curve, curve[1:]))
    if "R1" in r:
        assert all(x < y for x, y in zip(r["R1"], r["R2"]))


def test_all_classes_have_data():
    needed = {"isotropic": "n", "uniaxial": "indices", "opaque": "reflectance"}
    for name, m in MINERALS.items():
        if m["optical_class"] in needed:
            assert needed[m["optical_class"]] in m, name
