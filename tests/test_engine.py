"""The Python bridge, checked against an independent NumPy computation."""
import numpy as np
import pytest
import raylith

CATALOG = raylith.Catalog()



def test_crystal_goes_dark_four_times_per_turn():
    stage = np.arange(0, 360, 1.0)
    colors = np.array(CATALOG.colors("quartz", (0, 90, 0), stage.tolist()))
    brightness = colors.sum(axis=1)
    dark = stage[brightness < 1e-9]
    assert dark.tolist() == [0, 90, 180, 270]


def test_section_matches_numpy_eigenvalues():
    n = np.array(CATALOG.indices("olivine", 0.85))
    p1, p, p2 = np.radians([20.0, 50.0, 35.0])

    def rz(a):
        return np.array([[np.cos(a), -np.sin(a), 0], [np.sin(a), np.cos(a), 0], [0, 0, 1]])

    rx = np.array([[1, 0, 0], [0, np.cos(p), -np.sin(p)], [0, np.sin(p), np.cos(p)]])
    r = rz(p1) @ rx @ rz(p2)
    values, vectors = np.linalg.eigh((r @ np.diag(n**-2) @ r.T)[:2, :2])
    n_fast, n_slow, slow_deg = CATALOG.section("olivine", (20, 50, 35), 0.85)
    assert n_slow == pytest.approx(values[0] ** -0.5, abs=1e-12)
    assert n_fast == pytest.approx(values[1] ** -0.5, abs=1e-12)
    slow = np.array([np.cos(np.radians(slow_deg)), np.sin(np.radians(slow_deg))])
    assert abs(slow @ vectors[:, 0]) == pytest.approx(1, abs=1e-12)


def test_michel_levy_bytes():
    chart = np.frombuffer(raylith.michel_levy(200, 3, 2200), np.uint8).reshape(3, 200, 3)
    assert (chart[0] == chart[2]).all()
    assert chart[0, 0].tolist() == [0, 0, 0]


def test_errors_are_python_errors():
    for call in (
        lambda: CATALOG.colors("kryptonite", (0, 0, 0), [0.0]),
        lambda: CATALOG.colors("pyrite", (0, 0, 0), [0.0]),
        lambda: CATALOG.colors("quartz", (0, 0, 0), [0.0], mode="uv"),
        lambda: CATALOG.colors("quartz", (0, 0, 0), [0.0], thickness_um=-1),
        lambda: CATALOG.indices("plagioclase", 1.5),
    ):
        with pytest.raises(ValueError):
            call()


RECIPE = """
name: test
mosaic: { size_um: 150, suture_um: 5 }
phases:
  - { mineral: garnet, fraction: 0.2, habit: crystal, size_um: 200 }
  - { mineral: quartz, fraction: 0.8 }
"""


def test_section_images_and_masks_line_up():
    section = raylith.Rock.from_yaml(RECIPE).cut(200, 120, pixel_um=5, seed=1)
    image = section.image("xpl", 45)
    minerals, grains = section.mineral_map(), section.grain_map()
    assert image.shape == (120, 200, 3) and image.dtype == np.uint8
    assert minerals.shape == grains.shape == (120, 200)
    assert section.minerals == ["garnet", "quartz"]
    garnet = minerals == 0
    assert 0.1 < garnet.mean() < 0.3
    # Garnet is dark between crossed polars; most of the quartz is not.
    assert image[garnet].mean() < 0.4 * image[~garnet].mean()
    # A grain is made of a single mineral.
    for g in np.unique(grains):
        assert len(np.unique(minerals[grains == g])) == 1


def test_every_shipped_rock_can_be_cut():
    for name in raylith.rocks():
        section = raylith.Rock(name).cut(40, 40, pixel_um=20, seed=0, supersample=1)
        for mode in ("ppl", "xpl", "rl"):
            assert section.image(mode).std() > 0, (name, mode)


def test_rock_errors_are_python_errors():
    for call in (
        lambda: raylith.Rock("cheese"),
        lambda: raylith.Rock.from_yaml("name: x"),
        lambda: raylith.Rock("granite").cut(0, 10),
        lambda: raylith.Rock("granite").cut(10, 10, pixel_um=-1),
        lambda: raylith.Rock("granite").cut(10, 10).image("uv"),
    ):
        with pytest.raises(ValueError):
            call()


def test_folding_keeps_proportions_and_turns_the_crystals():
    text = """
name: slate
mosaic: {{ size_um: 60 }}
{fold}
phases:
  - {{ mineral: muscovite, fraction: 0.4, habit: crystal, size_um: 200, placement: {{ alignment: 1.0 }} }}
  - {{ mineral: garnet, fraction: 0.6 }}
"""
    flat = raylith.Rock.from_yaml(text.format(fold=""))
    fold = "foliation: { fold: { wavelength_um: 1000, amplitude_um: 150 } }"
    folded = raylith.Rock.from_yaml(text.format(fold=fold))
    bright = []
    for rock in (flat, folded):
        section = rock.cut(200, 200, pixel_um=8, seed=2, supersample=1)
        mica = section.mineral_map() == 0
        assert abs(mica.mean() - 0.4) < 0.08
        bright.append(section.image("xpl", 0, exposure=1.0)[mica].mean())
    # Flat sheets are all extinct along the polarizer; on the limbs of the folds they are not.
    assert bright[1] > 2 * bright[0]


def test_cracking_darkens_the_section_without_moving_the_grains():
    text = "name: r\nmosaic: {{ size_um: 300 }}\ndamage: {{ cracks: {} }}\nphases: [{{ mineral: quartz, fraction: 1 }}]"
    sections = [
        raylith.Rock.from_yaml(text.format(c)).cut(150, 150, pixel_um=15, seed=4, supersample=1)
        for c in (0, 1)
    ]
    assert (sections[0].grain_map() == sections[1].grain_map()).all()
    plain, cracked = (s.image("ppl", exposure=0.4, camera=None).mean() for s in sections)
    assert cracked < plain - 2


def test_twin_width_is_checked():
    text = (
        "name: r\nmosaic: { size_um: 300 }\n"
        "phases: [{ mineral: plagioclase, fraction: 1, twins: { width_um: -5 } }]"
    )
    with pytest.raises(ValueError, match="twins.width_um"):
        raylith.Rock.from_yaml(text)


SAND = """
name: sand
mosaic: {{ size_um: 900 }}
phases:
  - {{ rock: {rock}, fraction: 0.3, habit: angular, size_um: 700, placement: {{ loose: true }} }}
  - {{ mineral: pore, fraction: 0.7 }}
"""


def test_fragments_hold_the_grains_of_their_parent_rock():
    section = raylith.Rock.from_yaml(SAND.format(rock="granite")).cut(250, 250, pixel_um=20, seed=3)
    assert "quartz" in section.minerals and "fragment" not in section.minerals
    resin = section.mineral_map() == section.minerals.index("pore")
    assert abs(resin.mean() - 0.7) < 0.1
    grains, particles = section.grain_map(), section.particle_map()
    assert len(np.unique(grains[~resin])) > len(np.unique(particles[~resin]))
    # One grain belongs to one fragment only.
    solid = grains > 0
    pairs = np.unique(np.stack([grains[solid], particles[solid]], 1), axis=0)
    assert len(pairs) == len(np.unique(grains[solid]))


def test_loose_grains_do_not_touch():
    section = raylith.Rock.from_yaml(SAND.format(rock="granite")).cut(300, 300, pixel_um=15, seed=8)
    solid = section.mineral_map() != section.minerals.index("pore")
    p = section.particle_map()
    contacts = solid[:, 1:] & solid[:, :-1] & (p[:, 1:] != p[:, :-1])
    assert contacts.sum() < 0.002 * solid.sum()


def test_fragments_keep_the_proportions_of_their_parent_whatever_is_built():
    """Building only the rock that is seen changes neither the minerals nor the number of grains."""
    sand = raylith.Rock("sand")
    found = {}
    for crystals in (12.0, 1000.0):
        rock = sand.replace(settings={"precision": {"fragment_crystals": crystals}})
        shares, grains = [], []
        for seed in range(8):
            section = rock.cut(150, 150, pixel_um=10, seed=seed, supersample=1)
            inside = section.particle_map() != section.grain_map()
            plagioclase = section.minerals.index("plagioclase")
            shares.append((inside & (section.mineral_map() == plagioclase)).mean())
            grains.append(len(np.unique(section.grain_map()[inside])))
        found[crystals] = np.mean(shares), np.mean(grains)
    (share, grains), (wide_share, wide_grains) = found[12.0], found[1000.0]
    assert share == pytest.approx(wide_share, abs=0.04)
    assert grains == pytest.approx(wide_grains, rel=0.1)


def test_optics_turn_with_the_fragments():
    """Mica sheets are extinct along the polarizer, in a plain rock and in turned fragments."""
    slate = (
        "{ name: slate, mosaic: { size_um: 60 }, phases: ["
        "{ mineral: muscovite, fraction: 0.3, habit: crystal, size_um: 220, placement: { alignment: ALIGNED } },"
        "{ mineral: quartz, fraction: 0.7 }] }"
    )
    plain = raylith.Rock.from_yaml(slate.replace("ALIGNED", "0.0"))
    turned = raylith.Rock.from_yaml(SAND.format(rock=slate.replace("ALIGNED", "1.0")))
    for rock in (plain, turned):
        section = rock.cut(500, 500, pixel_um=6, seed=5, supersample=1)
        grains = section.grain_map()
        mica = section.mineral_map() == section.minerals.index("muscovite")
        image = section.image("xpl", 22.5, camera=None, exposure=1.0).mean(axis=2)
        angles, light = [], []
        for g in np.unique(grains[mica]):
            y, x = np.nonzero(grains == g)
            if len(x) < 60:
                continue
            (xx, xy), (_, yy) = np.cov(x, y)
            long = np.hypot(xx - yy, 2 * xy)
            if xx + yy - long < 0.08 * (xx + yy + long):
                angles.append(0.5 * np.arctan2(2 * xy, xx - yy))
                light.append(image[y, x].mean())
        assert len(angles) > 15
        angles = np.array(angles)
        expected = np.sin(2 * (angles + np.radians(22.5))) ** 2
        mirrored = np.sin(2 * (angles - np.radians(22.5))) ** 2
        fit = [np.corrcoef(e, light)[0, 1] for e in (expected, mirrored)]
        assert fit[0] > 0.6 and fit[0] > fit[1] + 0.3, fit


@pytest.mark.parametrize(
    ("phase", "message"),
    [
        ("{ fraction: 0.5 }", "either a mineral or a rock"),
        ("{ mineral: quartz, rock: granite, fraction: 0.5 }", "either a mineral or a rock"),
        ("{ rock: granite, fraction: 0.5 }", "habit"),
        ("{ rock: nowhere, fraction: 0.5, habit: angular }", "unknown rock"),
        ("{ rock: sand, fraction: 0.5, habit: angular }", "cannot hold fragments"),
    ],
)
def test_bad_fragments_are_refused(phase, message):
    with pytest.raises(ValueError, match=message):
        raylith.Rock.from_yaml(
            "{ name: r, mosaic: { size_um: 300 }, phases: ["
            + phase
            + ", { mineral: pore, fraction: 0.5 }] }"
        )


def mineral_share(phases, mineral, size_um=300, **options):
    recipe = f"{{ name: r, mosaic: {{ size_um: {size_um} }}, phases: [{phases}] }}"
    section = raylith.Rock.from_yaml(recipe).cut(200, 200, pixel_um=5, seed=4, **options)
    names = np.array(section.minerals)
    return (names[section.mineral_map()] == mineral).mean(), section


@pytest.mark.parametrize("host", ["augite, fraction: 1.0", "magnetite, fraction: 1.0"])
def test_a_rim_replaces_the_edges_and_is_labelled(host):
    def rim(edge):
        return mineral_share(
            f"{{ mineral: {host}, alteration: {{ replaced: {{ by: hornblende, edge_um: {edge} }} }} }}", "hornblende"
        )[0]

    assert rim(0) == 0
    assert 0.02 < rim(12) < rim(40) < 0.9


def test_domains_share_one_orientation():
    def spread(domain):
        phase = f"{{ mineral: olivine, fraction: 1.0{domain} }}"
        _, section = mineral_share(phase, "olivine", size_um=120)
        image = section.image("xpl", camera=None).astype(float)
        labels = section.grain_map().ravel()
        colors = [image.reshape(-1, 3)[labels == g].mean(0) for g in np.unique(labels)]
        return np.std(colors, axis=0).mean()

    assert spread(", placement: { domain_um: 100000 }") < 0.4 * spread("")


def test_veins_are_left_out_of_fragments():
    vein = (
        "{ placement: { vein: true }, fraction: 0.2, habit: crystal, size_um: 300, "
        "shape: { roughness_um: 5 }, rock: { name: v, "
        "mosaic: { size_um: 50 }, phases: [{ mineral: calcite, fraction: 1.0 }] } }"
    )
    rock = f"{vein}, {{ mineral: quartz, fraction: 0.8 }}"
    share, _ = mineral_share(rock, "calcite")
    assert 0.05 < share < 0.4
    piece = f"{{ name: p, mosaic: {{ size_um: 60 }}, phases: [{rock}] }}"
    phases = (
        f"{{ rock: {piece}, fraction: 0.5, habit: angular, size_um: 300 }}, "
        "{ mineral: pore, fraction: 0.5 }"
    )
    _, section = mineral_share(phases, "calcite")
    assert "calcite" not in section.minerals and "quartz" in section.minerals


def test_shear_darkens_bands():
    section = raylith.Rock.from_yaml(
        "{ name: r, mosaic: { size_um: 300 }, damage: { cracks: 1.0, "
        "shear: { spacing_um: 900, crushing: 0.6 } }, "
        "phases: [{ mineral: quartz, fraction: 1.0 }] }"
    ).cut(400, 400, pixel_um=20, seed=2)
    blocks = section.image("ppl", camera=None).reshape(40, 10, 40, -1).mean((1, 3))
    # Bands lie flat when no angle is given: brightness changes faster down than across.
    down, across = np.abs(blocks[3:] - blocks[:-3]), np.abs(blocks[:, 3:] - blocks[:, :-3])
    assert down.mean() > 1.3 * across.mean()


def test_bireflectance_turns_with_the_stage():
    def change(mineral):
        _, section = mineral_share(f"{{ mineral: {mineral}, fraction: 1.0 }}", mineral)
        a, b = (section.image("rl", angle, camera=None).astype(float) for angle in (0, 90))
        return np.abs(a - b).max()

    assert change("ilmenite") >= 2
    assert change("pyrite") == 0


@pytest.mark.parametrize(
    "text",
    [
        "damage: { shear: { spacing_um: 0, crushing: 0.5 } }",
        "damage: { shear: { spacing_um: 100, crushing: 2 } }",
        "foliation: { tilt_deg: .nan }",
    ],
)
def test_bad_textures_are_refused(text):
    with pytest.raises(ValueError):
        raylith.Rock.from_yaml(
            f"{{ name: r, mosaic: {{ size_um: 300 }}, {text}, "
            "phases: [{ mineral: quartz, fraction: 1.0 }] }"
        )


def test_glass_is_brown_and_black_between_crossed_polars():
    _, section = mineral_share("{ mineral: glass, fraction: 1.0 }", "glass")
    plain, crossed = (section.image(m, camera=None).mean((0, 1)) for m in ("ppl", "xpl"))
    assert 30 < plain[2] < plain[1] < plain[0] < 200
    assert crossed.max() < 3


def test_breaks_cross_the_grains_and_only_darken():
    text = "{{ name: r, mosaic: {{ size_um: 600 }}, damage: {{ breaks: {} }}, phases: [{{ mineral: olivine, fraction: 1 }}] }}"
    whole, broken = (
        raylith.Rock.from_yaml(text.format(b)).cut(250, 250, pixel_um=6, seed=4)
        for b in (0, 0.9)
    )
    assert (whole.grain_map() == broken.grain_map()).all()
    a, b = (s.image("ppl", camera=None).astype(float).mean(2) for s in (whole, broken))
    dark = b < 0.7 * a
    assert 0.02 < dark.mean() < 0.5
    # Inside the grains too, not only along their edges.
    labels = whole.grain_map()
    inner = (labels[2:-2, 2:-2] == labels[4:, 2:-2]) & (
        labels[2:-2, 2:-2] == labels[2:-2, 4:]
    )
    assert dark[2:-2, 2:-2][inner].mean() > 0.01
    with pytest.raises(ValueError):
        raylith.Rock.from_yaml(text.format(1.5))


def test_crushing_darkens_the_contacts_only():
    text = "{{ name: r, mosaic: {{ size_um: 500 }}, damage: {{ crushed_contacts: {} }}, phases: [{{ mineral: quartz, fraction: 1 }}] }}"
    whole, crushed = (
        raylith.Rock.from_yaml(text.format(c)).cut(300, 300, pixel_um=4, seed=4) for c in (0, 1.0)
    )
    labels = whole.grain_map()
    assert (labels == crushed.grain_map()).all()
    a, b = (s.image("ppl", camera=None).astype(float).mean(2) for s in (whole, crushed))
    contact = np.zeros(labels.shape, bool)
    contact[:, 1:] |= labels[:, 1:] != labels[:, :-1]
    contact[1:] |= labels[1:] != labels[:-1]
    near, wide = contact.copy(), contact.copy()
    for k in range(1, 30):
        for axis in (0, 1):
            for step in (-k, k):
                wide |= np.roll(contact, step, axis)
                if k < 6:
                    near |= np.roll(contact, step, axis)
    dark = a - b
    assert dark[near].mean() > 5 * max(dark[~wide].mean(), 0.1)
    with pytest.raises(ValueError):
        raylith.Rock.from_yaml(text.format(1.5))


SMALL = """
name: small
mosaic: { size_um: 200 }
phases:
  - { mineral: biotite, fraction: 0.4, habit: crystal, size_um: 300 }
  - { mineral: quartz, fraction: rest }
"""


def small(extra="", mode="ppl"):
    rock = raylith.Rock.from_yaml(SMALL + extra)
    return rock.cut(120, 120, pixel_um=4, seed=3).image(mode, 20)


@pytest.mark.parametrize(
    "extra",
    [
        "settings: { light: { lamp: halogen } }",
        "settings: { mount: { index: 1.62 } }",
        "minerals: { biotite: { crystal: { cleavages: [] } } }",
        "minerals: { biotite: { thin_section_color: { X: [0.5, 0.9, 0.5] } } }",
    ],
)
def test_a_recipe_can_change_the_engine_and_the_catalogue(extra):
    assert (small(extra) != small()).any()


def test_finer_bands_only_refine_the_colours():
    gap = np.abs(small("settings: { precision: { bands: 81 } }", "xpl").astype(int) - small("", "xpl"))
    assert 0 < gap.max() and gap.mean() < 1


@pytest.mark.parametrize(
    ("extra", "message"),
    [
        ("settings: { halos: {} }", "did you mean 'halo'"),
        ("settings: { mount: { index: 9 } }", "settings.mount.index must be at most 3"),
        ("minerals: { biotite: { crystal: { fractures: 3 } } }", "minerals.biotite: crystal: fractures"),
        ("minerals: { biotite: { crystal: { cleavage: [] } } }", "unknown field `cleavage`"),
    ],
)
def test_wrong_settings_are_refused(extra, message):
    with pytest.raises(ValueError, match=message):
        small(extra)


def test_a_rock_survives_a_round_trip(tmp_path):
    rock = raylith.Rock("granite").replace(damage={"cracks": 0.3}, settings={"halo": {"radius_um": 25}})
    assert rock.to_dict()["damage"]["cracks"] == 0.3 and rock.to_dict()["damage"]["weathering"] == 0.5
    assert rock.settings["halo"]["radius_um"] == 25 and rock != raylith.Rock("granite")
    assert raylith.Rock.from_dict(rock.to_dict()) == raylith.Rock.from_yaml(rock.to_yaml()) == rock
    (tmp_path / "a.yml").write_text(rock.to_yaml())
    assert raylith.Rock.open(tmp_path / "a.yml") == rock
    with pytest.raises(FileNotFoundError, match="b.yml"):
        raylith.Rock.open(tmp_path / "b.yml")
    (tmp_path / "c.yml").write_text("name: c")
    with pytest.raises(raylith.RaylithError, match="c.yml: 2 problems\n.*mosaic is missing\n.*phases is missing"):
        raylith.Rock.open(tmp_path / "c.yml")


def test_numpy_values_and_other_catalogues_are_accepted():
    data = raylith.Rock("marble").to_dict()
    data["mosaic"]["size_um"] = np.float32(500)
    data["phases"][0]["mineral"] = "chalk"
    catalog = raylith.Catalog(changes={"chalk": raylith.Catalog().entry("calcite")})
    rock = raylith.Rock.from_dict(data, catalog=catalog)
    section = rock.vary(0.1).cut(30, 30)
    assert "chalk" in section.minerals and section.rock.name == "marble"
    with pytest.raises(raylith.RaylithError, match="chalk"):
        raylith.Rock.from_dict(data)


def test_camera_values_are_checked():
    camera = raylith.Camera(noise=0.0)
    assert camera.replace(seed=3) == raylith.Camera(noise=0.0, seed=3) != camera
    for wrong in ({"vignetting": 9}, {"tint": (-1, 0, 0)}, {"noise": float("nan")}):
        with pytest.raises(raylith.RaylithError):
            raylith.Camera(**wrong)


def test_editors_see_the_same_names_as_python():
    import ast
    import inspect
    from pathlib import Path

    from raylith import _raylith

    tree = ast.parse(Path(raylith.__file__).with_name("_raylith.pyi").read_text())
    written = {}
    for node in tree.body:
        if isinstance(node, ast.FunctionDef):
            written[node.name] = node
        elif isinstance(node, ast.ClassDef):
            written |= {f"{node.name}.{n.name}": n for n in node.body if isinstance(n, ast.FunctionDef)}
    real = {}
    for name, value in vars(_raylith).items():
        if inspect.isclass(value) and value is not raylith.RaylithError:
            real |= {f"{name}.{k}": v for k, v in vars(value).items()
                     if not k.startswith("__") or k == "__new__"}
        elif inspect.isbuiltin(value):
            real[name] = value
    real["RaylithError.problems"] = raylith.RaylithError.problems
    assert set(written) == set(real)
    for name, node in written.items():
        if callable(real[name]) and not name.endswith("__new__"):
            a = node.args
            names = [x.arg for x in a.args + a.kwonlyargs + [y for y in (a.kwarg,) if y]]
            assert list(inspect.signature(real[name]).parameters)[-len(names):] == names or not names, name


def test_a_fragment_keeps_its_own_settings_and_minerals():
    parent = {"name": "parent", "mosaic": {"size_um": 400}, "phases": [
        {"mineral": "biotite", "fraction": 0.5}, {"mineral": "quartz", "fraction": 0.5}]}
    clear = {"X": [1, 1, 1], "Y": [1, 1, 1], "Z": [1, 1, 1], "quality": "estimate"}
    own = {**parent, "minerals": {"biotite": {"thin_section_color": clear}},
           "settings": {"line": {"contrast": [0, 0]}}}

    def cut(rock):
        phases = [{"rock": rock, "fraction": 0.6, "habit": "angular", "size_um": 600},
                  {"mineral": "biotite", "fraction": 0.4}]
        whole = {"name": "sand", "mosaic": {"size_um": 200}, "phases": phases}
        return raylith.Rock.from_dict(whole).cut(120, 120, pixel_um=10, seed=4, supersample=1)

    plain, changed = cut(parent), cut(own)
    assert np.array_equal(plain.grain_map(), changed.grain_map())
    a, b = (s.image("ppl", camera=None, defocus_um=0).astype(int).sum(-1) for s in (plain, changed))
    # The biotite of the fragments has no colour left, that of the main rock keeps its own.
    away = plain.distance_map() > 30
    grains = away & (plain.particle_map() != plain.grain_map())
    biotite = plain.mineral_map() == plain.minerals.index("biotite")
    assert (b[grains] >= a[grains] - 2).all() and np.mean(b[grains] - a[grains]) > 50
    # Save where a fragment lies deeper under it.
    assert np.mean((a == b)[biotite & away & ~grains]) > 0.95
