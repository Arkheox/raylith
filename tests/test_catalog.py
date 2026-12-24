"""Physical consistency checks for the mineral catalogue."""
from math import atan, degrees, sqrt
from pathlib import Path

import pytest
import yaml

CATALOG = yaml.safe_load(
    (Path(__file__).parents[1] / "catalog" / "mineral_catalog.yml").read_text(encoding="utf-8")
)
MINERALS = CATALOG["minerals"]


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
        # For olivine end-members the published beta and 2V disagree: the catalogue keeps
        # the measured 2V, which moves beta by up to 0.0012.
        tol = 0.0015 if low == high and key == "beta" else 1e-9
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


@pytest.mark.parametrize("name", [k for k, m in MINERALS.items() if m["optical_class"] == "opaque"])
def test_opaque(name):
    r = MINERALS[name]["reflectance"]
    assert len(r["wavelength_nm"]) == len(r["R"])
    assert all(0 < x < 100 for x in r["R"])
