"""The plates of the README: docs/images/plates/NAME.webp, and the rotating stage.

Usage: python examples/plates.py [name ...]     needs Chromium or Chrome: set CHROME to its path if it is not found

Every picture of rock is computed here, except the photograph of `need`, which is real and cited.
"""
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import raylith
from PIL import Image, ImageFilter

HERE = Path(__file__).parent
DOCS = HERE.parent / "docs" / "images"
OUT = DOCS / "plates"
WORK = Path(tempfile.mkdtemp(prefix="plates_"))
CHROME = os.environ.get("CHROME") or next(filter(None, map(shutil.which, (
    "chromium", "chromium-browser", "google-chrome", "chrome"))), "/opt/pw-browsers/chromium")
MINERAL_COLORS = ["#3d6fb6", "#e9b44c", "#a3195b", "#4aa37a", "#8c6bb1", "#e07b39", "#7f8c8d", "#c5d86d", "#2a1420",
                  "#5ec4d8", "#d98cb3", "#8d6e47"]


def shoot(page, target, width, height, scale=1.5, wait_ms=2000, place=""):
    picture = WORK / "shot.png"
    subprocess.run([CHROME, "--headless", "--no-sandbox", "--hide-scrollbars", "--allow-file-access-from-files",
                    "--enable-unsafe-swiftshader", f"--force-device-scale-factor={scale}",
                    f"--window-size={width},{height}", f"--virtual-time-budget={wait_ms}", f"--screenshot={picture}",
                    page.as_uri() + place], check=True, capture_output=True, timeout=100)
    Image.open(picture).convert("RGB").save(target, quality=82, method=6)


def plate(name, title, about, body, height):
    css = (HERE / "plates.css").read_text(encoding="utf-8")
    page = WORK / f"{name}.html"
    page.write_text(f"<!doctype html><meta charset=utf-8><style>{css}body{{height:{height}px}}</style>"
                    f"<h1>{title}</h1><p>{about}</p>{body}", encoding="utf-8")
    shoot(page, OUT / f"{name}.webp", 1400, height)


def pic(array, name):
    path = WORK / f"{name}.png"
    Image.fromarray(array).save(path)
    return path.as_uri()


def figure(source, title, text=""):
    return f"<figure><img src='{source}'><figcaption><b>{title}</b>{text}</figcaption></figure>"


def cut(rock, side, pixel_um, seed, **more):
    return raylith.Rock(rock).cut(side, side, pixel_um=pixel_um, seed=seed, **more)


# Colours of the maps.

def rgb(code):
    return [int(code[i : i + 2], 16) for i in (1, 3, 5)]


def classes(values):
    return np.array([rgb(c) for c in MINERAL_COLORS], np.uint8)[values % len(MINERAL_COLORS)]


def numbers(values):
    """A colour of its own for each grain."""
    draw = np.random.default_rng(4).integers(60, 250, (int(values.max()) + 1, 3), dtype=np.uint8)
    return draw[values]


def scale(values, low=None, high=None, colors=("#1d1147", "#a3195b", "#f0803c", "#fdf3c0")):
    known = np.isfinite(values)
    low = np.quantile(values[known], 0.01) if low is None else low
    high = np.quantile(values[known], 0.99) if high is None else high
    t = np.clip((np.where(known, values, low) - low) / max(high - low, 1e-9), 0, 1) * (len(colors) - 1)
    stops = np.array([rgb(c) for c in colors], float)
    k = np.minimum(t.astype(int), len(colors) - 2)
    out = stops[k] + (stops[k + 1] - stops[k]) * (t - k)[..., None]
    return np.where(known[..., None], out, 235).astype(np.uint8)


def round_scale(values, period):
    """Colours that come back to the start, for directions."""
    known = np.isfinite(values)
    turn = 2 * np.pi * np.where(known, values, 0) / period
    out = np.stack([127 + 110 * np.cos(turn - k * 2 * np.pi / 3) for k in range(3)], -1)
    return np.where(known[..., None], out, 235).astype(np.uint8)


# The plates.

def hero():
    fields = []
    for k, (rock, pixel_um, seed, about) in enumerate((
            ("mica_schist", 2.4, 7, "Garnet mica schist"), ("gabbro", 13, 8, "Gabbro"),
            ("granite", 4, 5, "Granite"), ("tholeiitic_basalt", 3.5, 3, "Basalt"))):
        section = cut(rock, 640, pixel_um, seed)
        half = section.image("ppl")
        half[:, 320:] = section.image("xpl", 20)[:, 320:]
        fields.append(f"<div><img src='{pic(half, f'hero{k}')}'><span>{about}</span></div>")
    logo = (DOCS / "logo" / "raylith-tuile.svg").as_uri()
    page = WORK / "hero.html"
    page.write_text(f"""<!doctype html><meta charset=utf-8><style>{(HERE / 'plates.css').read_text()}
body {{ height: 620px; background: #2a1420; color: #fff; padding: 46px 52px; }}
header {{ display: flex; gap: 26px; align-items: center; margin-bottom: 36px; }} header img {{ width: 104px; }}
h1 {{ color: #fff; font-size: 62px; }} header p {{ font-size: 27px; color: #ecd3df; margin: 4px 0 0; max-width: none; }}
.row {{ display: grid; grid-template-columns: repeat(4, 1fr); gap: 26px; text-align: center; }}
.row img {{ width: 100%; border-radius: 50%; border: 5px solid #f6e9ef; display: block; margin-bottom: 14px; }}
.row span {{ font-size: 21px; }} footer {{ margin-top: 20px; color: #cba9b9; font-size: 19px; text-align: center; }}
</style><header><img src='{logo}'><div><h1>Raylith</h1><p>Thin sections of rock, computed from the physics of light.</p>
</div></header><div class=row>{''.join(fields)}</div>
<footer>No photograph here. Left half of each field: plane-polarized light. Right half: crossed polars.</footer>""",
                    encoding="utf-8")
    shoot(page, OUT / "hero.webp", 1400, 620)


def need():
    real = pic(np.asarray(Image.open(HERE.parent / "references/gabbro/xpl.jpg").convert("RGB")), "need_real")
    s = cut("gabbro", 700, 17, 8)
    views = [figure(pic(s.image("xpl"), "need0"), "The image"),
             figure(pic(classes(s.mineral_map()), "need1"), "Every mineral"),
             figure(pic(numbers(s.grain_map()), "need2"), "Every grain"),
             figure(pic(round_scale(s.orientation_map()[..., 0], 360), "need3"), "Every crystal direction")]
    uses = (("Train a model", "Thousands of labelled sections, with no hand drawing and no labelling mistakes."),
            ("Test a method", "Run your segmentation or your point count on a rock whose true answer is known."),
            ("Teach", "Turn the stage, change the thickness or a mineral, and see what happens."),
            ("Try an idea", "What would this texture look like with bigger grains, or more strain? Ask before you saw."))
    body = f"""<div style="display:grid;grid-template-columns:560px 1fr;gap:30px;align-items:stretch">
<div class=card><h2>A photograph</h2><p class=small style="margin-bottom:14px">Real, but silent. Someone must draw the grains by
hand, name them, and nobody can check the result.</p><img src='{real}'>
<p class=small style="margin-top:12px">Real gabbro, crossed polars. IODP Expedition 345, CC BY 4.0.</p></div>
<div class=card><h2>A Raylith section</h2><p class=small style="margin-bottom:14px">Computed, so each pixel comes with its answer.
The maps below are not guessed from the image: the image is made from them.</p><div class='grid c4'
style="grid-template-columns:repeat(2,1fr);gap:16px 22px;width:590px;margin:auto">{''.join(views)}</div></div></div>
<div class='grid c4' style="margin-top:28px">{''.join(f'<div><h2>{a}</h2><p class=small>{b}</p></div>' for a, b in uses)}</div>"""
    plate("need", "Why artificial thin sections?",
          "Rock microscopy lacks images whose content is known for certain.", body, 1165)


def story():
    """What a morning of work by hand gives, beside what a model needs: a thin strip, without a title."""
    columns, rows, step, done = 150, 20, 6, 24
    squares = "".join(
        f"<rect x={k % columns * step} y={k // columns * step} width={step - 1.5} height={step - 1.5} "
        f"fill='{'#a3195b' if k < done else '#ddd1ca'}'/>" for k in range(columns * rows))
    css = (HERE / "plates.css").read_text(encoding="utf-8")
    page = WORK / "story.html"
    page.write_text(f"<!doctype html><meta charset=utf-8><style>{css}body{{height:210px;padding:0 52px;display:flex;align-items:center;"
                    "justify-content:space-between}b{font-size:22px}.big{font:800 64px/1 Inter;color:#a3195b}p{margin:4px 0 0}</style>"
                    f"<div><div class=big>{done}</div><b>annotations in a morning</b></div>"
                    f"<div><svg width={columns * step} height={rows * step}>{squares}</svg>"
                    f"<p>In colour: done by hand. In grey: what is left, out of {columns * rows:,}.</p></div>", encoding="utf-8")
    shoot(page, OUT / "story.webp", 1400, 210)


def solid_view(section, target, width, height, **options):
    page = WORK / "solid.html"
    raylith.save_solid(page, section, **options)
    shoot(page, target, width, height, 1, 9000)


FIRST_ROCK = """name: my_rock
mosaic: { size_um: 500 }
phases:
- { mineral: biotite, fraction: 0.12, habit: crystal, size_um: 450 }
- { mineral: plagioclase, fraction: 0.35, habit: crystal, size_um: 700 }
- { mineral: quartz, fraction: rest }
"""


def first_steps():
    """What someone does with a file of their own: the command is run here, and its files are those shown."""
    place = WORK / "my_folder"
    place.mkdir()
    (place / "my_rock.yml").write_text(FIRST_ROCK, encoding="utf-8")
    command = ["render", "my_rock.yml", "--out", "images"]
    said = subprocess.run([sys.executable, "-m", "raylith", *command], cwd=place, check=True, capture_output=True, text=True).stdout.split("\n")
    made = sorted((place / "images").iterdir())
    sheet = "<svg viewBox='0 0 40 48' width=34><path d='M3 2h23l11 11v33H3z' fill='#fff' stroke='#a3195b' stroke-width=2 /><path d='M10 22h20M10 29h20M10 36h13' stroke='#a3195b' stroke-width=2 /></svg>"
    folder = "<svg viewBox='0 0 48 40' width=40><path d='M2 6h16l5 6h23v26H2z' fill='#e9b44c' stroke='#b5832a' stroke-width=1.5 /></svg>"
    shown = re.sub(r"(?<=: )(\w[\w.]*)", r"<i>\1</i>", FIRST_ROCK).replace(", habit", ",\n    habit")
    window = "<div class=win><header>{}</header>{}</div>"
    line = "<div class=file>{}<span>{}</span></div>"
    steps = (("1. Write your rock", window.format("my_rock.yml", f"<pre>{shown}</pre>"),
              "In any text editor. The name and the folder are yours to choose."),
             ("2. Type one command", window.format("terminal, in the same folder", f"<pre><i>raylith {' '.join(command)}</i>\n\n"
                                                   + "\n".join(said).strip() + "</pre>"),
              "Raylith reads the file, builds the rock, cuts it and lights it. It takes a few seconds."),
             ("3. Open the new folder", window.format("your folder", "<div class=files>" + line.format(sheet, "my_rock.yml") + line.format(folder, "images")
              + "<div class=shots>" + "".join(f"<div><img src='{f.as_uri()}'><span>{f.name}</span></div>" for f in made) + "</div></div>"),
              "One image for each light: plain (ppl), and between crossed polarizers (xpl)."))
    body = ("<style>.win{border:1.5px solid #d9cbd2;border-radius:10px;overflow:hidden;background:#fff;height:392px;margin:10px 0 12px}"
            ".win header{background:#efe6e9;padding:8px 14px;font-size:16px;color:#5b4550}.win pre{height:354px;border-radius:0;font-size:15px;"
            "line-height:1.8;padding:18px 16px}.files{padding:16px}.file{display:flex;align-items:center;gap:12px;font-size:18px;height:54px}"
            ".shots{display:grid;grid-template-columns:1fr 1fr;gap:12px;margin:8px 0 0 26px}.shots img{width:100%;border-radius:4px;display:block}"
            ".shots span{font-size:13.5px}</style>"
            "<div class='grid c3'>" + "".join(f"<div><h2>{a}</h2>{b}<p class=small>{c}</p></div>" for a, b, c in steps) + "</div>")
    plate("first_steps", "From your file to your images", "Three steps, and no programming.", body, 705)


def architecture():
    recipe = FIRST_ROCK.strip()
    s = raylith.Rock.from_yaml(recipe).cut(420, 420, pixel_um=6, seed=1)          # one rock, from the first step to the last
    solid = WORK / "solid.png"
    solid_view(s, solid, 1200, 700)
    Image.open(solid).crop((275, 112, 1125, 662)).save(solid)
    clean = s.image("xpl", 30, camera=None)
    seen = s.image("xpl", 30, camera=raylith.Camera(blur_um=7, noise=0.05, vignetting=0.6))
    half = clean.copy()
    half[:, :210] = seen[:, :210]
    half[:, 209:211] = 255
    ring = "<svg viewBox='0 0 100 100'>{}" + "".join(f"<circle cx=23 cy=71 r=13 fill=none stroke='{c}' stroke-width={w} />"
                                                     for c, w in (("#fff", 2.6), ("#e0004d", 1.4))) + "</svg>"
    tags = "".join(f"<rect x={x} y=89 width={w} height=8 rx=2 fill='#fff'/><text x={x + w / 2} y=94.6 font-size=4.6 font-family=Inter "
                   f"text-anchor=middle fill='#2a1420'>{n}</text>" for x, w, n in ((8, 34, "as a camera"), (62, 26, "perfect")))
    colored = re.sub(r"(?<=: )([\w.]+(?: rock)?)", r"<i>\1</i>", recipe).replace(", habit", ",\n    habit")
    steps = [
        ("1. You write a recipe", f"<pre>{colored}</pre>", "Plain text: which minerals, how much, how large. This is the real one: it made all the "
         "images of this page."),
        ("2. Raylith grows the rock", f"<img src='{solid.as_uri()}'>", "In three dimensions, crystal by crystal. Here the block is open, to show "
         "where the slice comes from."),
        ("3. It cuts a thin slice", f"<img src='{pic(numbers(s.grain_map()), 'arch_grains')}'>{ring.format('')}",
         "0.03 mm thick. One colour for each crystal. Follow the circle: a mica."),
        ("4. Light goes through", f"<img src='{pic(clean, 'arch_light')}'>{ring.format('')}",
         "The same slice between two polarizers. The colours are computed, never painted."),
        ("5. The camera takes the photo", f"<img src='{pic(half, 'arch_camera')}'>{ring.format(tags)}",
         "Blur, noise, dark corners: much stronger here than by default, to show them."),
    ]
    card = "<div class=card style='padding:18px'><h2 style='font-size:23px'>{}</h2><div class=view>{}</div><p class=small style='margin:0'>{}</p></div>"
    cards = [card.format(*step) for step in steps]
    settings = sum(isinstance(v, dict) for group in raylith.settings().values() for v in group.values())
    bars = (("#a3195b", "#fff", "What you touch", "A text file, a few lines of Python, or one command.",
             "YAML · Python · command line · an AI agent if you wish (skill, MCP server)"),
            ("#4a0d2b", "#fff", "What helps you", "Images in series, measurements, files for your programs, messages that say what to correct.",
             "Python layer · PNG, TIFF, HDF5, Zarr, COCO · 3D pages"),
            ("#e8c98f", "#2a1420", "What computes", "A fast engine that needs no graphics card. The same request always gives the same image.",
             "Rust core · all processor cores · same recipe and same seed"),
            ("#dfe9ee", "#2a1420", "What it knows", f"{len(raylith.Catalog().names())} minerals with their sources, and {settings} settings, each with "
             "its meaning. All open.", "YAML files that you can read and change"))
    body = ("<style>.view{position:relative;margin:10px 0 12px}.view svg{position:absolute;inset:0;width:100%;height:100%}"
            ".top .view{height:390px;overflow:hidden;border-radius:6px}.top .view img{height:390px;object-fit:cover}"
            ".top .view pre{height:390px;font-size:19px;line-height:1.95;padding:26px 24px;margin:0;box-sizing:border-box}"
            ".bar small{display:block;font-size:15.5px;opacity:.75;margin-top:3px}</style>"
            f"<div class='grid c2 top' style='gap:18px'>{''.join(cards[:2])}</div>"
            f"<div class='grid c3' style='gap:18px;margin-top:18px'>{''.join(cards[2:])}</div>"
            "<h2 style='margin:34px 0 0'>What is behind it</h2>"
            + "".join(f"<div class=bar style='background:{a};color:{b}'><b>{c}</b><span>{d}<small>{e}</small></span></div>" for a, b, c, d, e in bars))
    plate("architecture", "From a few lines of text to an image", "One rock, followed from the first step to the last.", body, 1740)


def light():
    stage = [("Lamp", "Daylight or halogen: a whole spectrum."), ("Polarizer", "The light vibrates in one direction."),
             ("Rock slice", "Each crystal splits the light in two waves. One comes out late."),
             ("Accessory plate", "530 nm, quarter wave or quartz wedge, if you ask."),
             ("Analyser", "Crossed: only the light that was turned goes through."), ("Eye", "Spectrum to colour, CIE 1931.")]
    train = "".join(f"<div class=card style='text-align:center;padding:18px 12px'><h2 style='font-size:21px'>{a}</h2>"
                    f"<p class=small style='font-size:16.5px'>{b}</p></div>" for a, b in stage)
    laws = [
        ("How late", "<math><mi>Γ</mi><mo>=</mo><mi>d</mi><mo>·</mo><mo>(</mo><msub><mi>n</mi><mn>2</mn></msub><mo>−</mo><msub><mi>n</mi>"
                     "<mn>1</mn></msub><mo>)</mo></math>", "Thickness times the gap between the two indices that the light meets in this "
                                                           "crystal, turned this way."),
        ("How bright, crossed polars", "<math><mi>I</mi><mo>=</mo><msub><mi>I</mi><mn>0</mn></msub><mo>·</mo><msup><mi>sin</mi><mn>2</mn>"
         "</msup><mn>2</mn><mi>α</mi><mo>·</mo><msup><mi>sin</mi><mn>2</mn></msup><mfrac><mrow><mi>π</mi><mi>Γ</mi></mrow><mi>λ</mi>"
         "</mfrac></math>", "For one crystal. The first part is extinction as the stage turns, the second gives the colours of Newton."),
        ("Through several crystals", "<math><mover><mi>E</mi><mo>→</mo></mover><mo>=</mo><msub><mi>J</mi><mi>A</mi></msub><mo>·</mo>"
         "<msub><mi>J</mi><mi>plate</mi></msub><mo>·</mo><msub><mi>J</mi><mi>n</mi></msub><mo>⋯</mo><msub><mi>J</mi><mn>1</mn></msub>"
         "<mo>·</mo><msub><mover><mi>E</mi><mo>→</mo></mover><mn>0</mn></msub></math>",
         "Jones matrices, one for each crystal on the way: the slanted contacts get their coloured fringes."),
        ("Colour of the mineral", "<math><mi>I</mi><mo>=</mo><msub><mi>I</mi><mn>0</mn></msub><mo>·</mo><msup><mi>e</mi><mrow><mo>−</mo>"
         "<mi>μ</mi><mo>(</mo><mi>λ</mi><mo>)</mo><mi>d</mi></mrow></msup></math>", "Beer-Lambert, along each of the two directions: "
         "biotite goes from straw to brown as it turns."),
    ]
    rules = "".join(f"<div class=card><h2>{a}</h2><div style='height:78px;display:flex;align-items:center'>{b}</div><p class=small>{c}</p>"
                    f"</div>" for a, b, c in laws)
    chart = (DOCS / "michel_levy.png").as_uri()
    plate("light", "The light, step by step", "The same path as in a petrographic microscope.",
          f"<div class='grid c6' style='gap:12px'>{train}</div><div class='grid c2' style='margin-top:24px'>{rules}</div>"
          f"<div class=card style='margin-top:24px;display:grid;grid-template-columns:1fr 360px;gap:26px;align-items:center'>"
          f"<img src='{chart}'><div><h2>A first check</h2><p class=small>The Michel-Levy chart, known by every student of petrography, comes out of "
          f"these equations by itself. White line: 30 um, the usual thickness.</p></div></div>", 1270)


def modes():
    s = cut("mica_schist", 520, 3, 7)
    ore = cut("sulfide_ore", 520, 2.5, 7)
    cone = raylith.Catalog().interference_figure("calcite", euler_deg=(0, 0, 0), size_px=520)
    shots = [("ppl", s.image("ppl"), "Plain light (PPL, LPNA)", "own colours, relief, cleavages"),
             ("xpl", s.image("xpl"), "Crossed polars (XPL, LPA)", "interference colours"),
             ("turned", s.image("xpl", 45), "Stage turned by 45°", "each crystal darkens in turn"),
             ("plate", s.image("xpl", 45, plate_nm=530), "Accessory plate, 530 nm", "slow and fast directions"),
             ("rl", ore.image("rl"), "Reflected light", "opaque minerals: pyrite, chalcopyrite, galena"),
             ("cone", cone, "Conoscopy", "calcite seen along its axis: cross and rings")]
    plate("modes", "Every way to look at it", "The first four show one section, and overlap to the pixel.",
          "<div class='grid c3'>" + "".join(figure(pic(i, f"mode_{n}"), t, d) for n, i, t, d in shots) + "</div>", 1190)


def crystals(mineral, **phase):
    """Interlocking crystals of one mineral."""
    return raylith.Rock.from_dict({"name": mineral, "mosaic": {"size_um": 330, "size_spread": 0.4, "suture_um": 10},
                                   "phases": [{"mineral": mineral, "fraction": 1.0, **phase}]})


def recipe():
    """One text file, and what each changed line does to the rock."""
    text = Path(__file__).with_name("my_granite.yml").read_text()
    lines = [line.split("  #")[0].rstrip() for line in text.splitlines() if not line.startswith("#")]
    changes = [("The file as it is", None, None),
               ("Less biotite", "fraction: 0.20", "fraction: 0.03"),
               ("Finer quartz", "size_um: 450", "size_um: 120"),
               ("Another mineral", "mineral: biotite", "mineral: hornblende"),
               ("Crystals lined up", "size_um: 400 }", "size_um: 400, placement: { alignment: 0.95 } }"),
               ("Garnet added", "phases:", "phases:\n  - { mineral: garnet, fraction: 0.12, habit: crystal, size_um: 600 }")]
    cards = []
    for k, (title, old, new) in enumerate(changes):
        assert old is None or text.count(old) == 1, old
        s = raylith.Rock.from_yaml(text.replace(old, new) if old else text).cut(300, 300, pixel_um=8, seed=3)
        shown = new.split("\n")[-1].strip() if new else "nothing changed"
        if title in ("Less biotite", "Finer quartz", "Another mineral"):
            shown = f"{old} → {new.split(': ')[1]}"
        elif new:
            shown = f"+ {shown.removeprefix('- ').removeprefix('size_um: 400, ').replace('} }', '}')}"
        cards.append(f"<div class=card><h3>{title}</h3><code>{shown}</code><div class=two>"
                     f"<img src='{pic(s.image('ppl'), f'recipe_{k}p')}'><img src='{pic(s.image('xpl', 30), f'recipe_{k}x')}'></div></div>")
    style = """<style>.file{background:#2b0a1b;color:#fbeef3;border-radius:12px;padding:26px 32px;font:21px/1.6 monospace;white-space:pre;margin-bottom:34px}
    .cards{display:grid;grid-template-columns:repeat(3,1fr);gap:34px 30px}.card h3{font-size:24px;color:#4a0d2b;margin-bottom:8px}
    .card code{display:flex;align-items:center;height:64px;font:16px/1.4 monospace;color:#a3195b;margin-bottom:8px}
    .two{display:grid;grid-template-columns:1fr 1fr;gap:6px}.two img{width:100%;border-radius:6px;display:block}</style>"""
    plate("recipe", "Describe the rock in a text file. Get the thin section.",
          "Change one line, and the rock changes. Left: plain light. Right: crossed polars.",
          style + "<div class=file>" + "\n".join(lines) + "</div><div class=cards>" + "".join(cards) + "</div>", 1245)


def effects():
    """What the light does: one row for each effect, six views in each."""
    side, bare = 230, {"camera": None}
    rows = []

    def row(name, title, text, shots, more=""):
        cells = "".join(f"<div><img src='{pic(image, f'{name}_{k}')}'><span>{label}</span></div>" for k, (label, image) in enumerate(shots))
        rows.append(f"<div class=effect><h2>{title}</h2><p>{text}</p>{more}<div class='grid c6'>{cells}</div></div>")

    angles = range(0, 91, 18)
    s = crystals("quartz").cut(side, side, pixel_um=3, seed=4)
    grain = np.bincount(s.grain_map().ravel()).argmax()
    here = (s.grain_map() == grain) & (s.distance_map() > 30)
    y, x = np.argwhere(here).mean(0)
    ring = f"<i class=ring style='left:{100 * x / side:.1f}%;top:{100 * y / side:.1f}%'></i>"
    turning = [(a, s.image("xpl", a, **bare)) for a in range(0, 91, 3)]
    light = [(a, image[here].mean()) for a, image in turning]
    top = max(v for _, v in light)
    across = lambda a: (a / 18 + 0.5) * 1296 / 6     # above the view of that angle
    line = " ".join(f"{across(a):.0f},{100 - 84 * v / top:.1f}" for a, v in light)
    curve = (f"<svg viewBox='0 0 1296 106'><line x1=0 x2=1296 y1=100 y2=100 stroke='#d9c9cf'/><polyline points='{line}' fill=none "
             f"stroke='#a3195b' stroke-width=3 /><text x=0 y=14>brightness of the circled grain</text></svg>")
    row("dark", "Extinction", "Turn the stage between crossed polars: each grain goes dark every 90 degrees, at its own angle.",
        [(f"{a}°", dict(turning)[a]) for a in angles], curve)
    rows[-1] = rows[-1].replace("<div><img", f"<div>{ring}<img")

    schist_ = cut("mica_schist", 440, 2.2, 3)
    mica = schist_.mineral_map() == schist_.minerals.index("biotite")
    i, j = max(((i, j) for i in range(0, 211, 15) for j in range(0, 211, 15)), key=lambda p: mica[p[0]:p[0] + side, p[1]:p[1] + side].mean())
    row("pleo", "Pleochroism", "In plain light, biotite goes from straw to dark brown as it turns. Quartz does not change.",
        [(f"{a}°", schist_.image("ppl", a, **bare)[i:i + side, j:j + side]) for a in range(0, 180, 30)])
    row("thick", "Thickness", "The same quartz, ground thinner or thicker. At 30 um it is grey to white: this is how a section is checked.",
        [(f"{t} um", crystals("quartz").cut(side, side, pixel_um=3, seed=4, thickness_um=t).image("xpl", 20, **bare)) for t in (10, 20, 30, 40, 60, 80)])
    row("mix", "Composition", "Olivine from iron (Fo 0) to magnesium (Fo 100): its birefringence follows, and so do its colours.",
        [(f"Fo {x}", crystals("olivine", composition=x / 100).cut(side, side, pixel_um=3, seed=6).image("xpl", 20, **bare))
         for x in (0, 20, 40, 60, 80, 100)])
    relief = []
    for name, index in (("quartz", "1.55"), ("apatite", "1.63"), ("hornblende", "1.66"), ("epidote", "1.74"), ("garnet", "1.79"), ("zircon", "1.95")):
        recipe = {"name": name, "mosaic": {"size_um": 300}, "phases": [
            {"mineral": name, "fraction": 0.35, "habit": "crystal", "size_um": 260, "placement": {"loose": True}},
            {"mineral": "pore", "fraction": "rest"}]}
        relief.append((f"{name}, {index}", raylith.Rock.from_dict(recipe).cut(side, side, pixel_um=3, seed=5).image("ppl", **bare)))
    row("relief", "Relief", "In resin (index 1.54), a mineral stands out more as its own index is farther. A thin bright line follows its edge: the Becke line.", relief)
    style = """<style>.effect{margin-bottom:34px}.effect p{font-size:20px;color:#5b4550;margin-bottom:12px}.effect .grid>div{position:relative}
    .effect img{width:100%;display:block;border-radius:6px}.effect span{font-size:18px;font-weight:600}
    .effect svg{width:100%;font:16px Inter;fill:#5b4550;margin-bottom:8px}
    .ring{position:absolute;width:30px;height:30px;border-radius:50%;border:4px solid #e0218a;outline:2px solid #fff;transform:translate(-50%,-50%)}</style>"""
    plate("effects", "What the light does", "Nothing here is drawn: each effect comes out of the equations.", style + "".join(rows), 2030)


def instrument():
    """What the slide and the microscope add, each alone: half of each picture without it, half with the command that is written below."""
    def photo(rock, options):
        place = Path(tempfile.mkdtemp(dir=WORK))
        subprocess.run([sys.executable, "-m", "raylith", "render", rock, "--width", "420", "--height", "420", "--seed", "4", "--out", str(place),
                        *options], check=True, capture_output=True)
        return np.asarray(Image.open(next(place.glob("*.png"))).convert("RGB"))

    calm = "--blur-um 0 --noise 0 --vignetting 0 --defocus-um 0"
    flaws = (("Blur", "The lens is not perfectly sharp.", "gabbro", "--mode xpl --pixel-um 9 " + calm, "--blur-um 30"),
             ("Noise", "The camera adds grain.", "gabbro", "--mode xpl --pixel-um 9 " + calm, "--noise 0.09"),
             ("Dark corners", "The lens gives less light at its edge.", "gabbro", "--mode ppl --pixel-um 9 " + calm, "--vignetting 0.9"),
             ("Out of focus", "The slide is not at the right height: edges and cracks stand out.", "granite", "--mode ppl --pixel-um 3 " + calm, "--defocus-um 30"),
             ("Polarizers not quite crossed", "Black crystals turn grey or brown.", "gabbro", "--mode xpl --pixel-um 9 " + calm, "--analyzer-offset-deg 20"),
             ("Slide too thick", "Grey quartz turns yellow and orange.", "quartzite", "--mode xpl --pixel-um 5 " + calm, "--thickness-um 45"),
             ("Scratches", "Left by the polishing of an ore.", "sulfide_ore", "--mode rl --pixel-um 1.2 --set settings.scratch.dark=0 " + calm,
              "--mode rl --set settings.scratch.dark=0.7 --set settings.scratch.spacing_um=40"),
             ("What you get by default", "All the usual flaws, light. <code>--ideal</code> leaves them out.", "granite", "--mode xpl --pixel-um 2 --ideal", ""))
    cells = []
    for k, (title, text, rock, plain, flaw) in enumerate(flaws):
        view = photo(rock, plain.split()).copy()
        view[:, 210:] = photo(rock, (plain.replace("--ideal", "") + " " + flaw).split())[:, 210:]
        view[:, 209:211] = 255
        shown = "<br>".join(re.findall(r"--(?:(?! --).)+", flaw)) or "raylith render granite"
        cells.append(f"<figure><div class=pic><img src='{pic(view, f'flaw_{k}')}'><i style='left:9px'>without</i><i style='right:9px'>with</i></div>"
                     f"<figcaption><b>{title}</b>{text}<code class=how>{shown}</code></figcaption></figure>")
    plate("instrument", "Real photos have flaws. Raylith can add them.",
          "Same rock, same light: without the flaw, then with it, stronger than usual so that it shows. "
          "Add what is in colour to <code>raylith render my_rock.yml</code>.",
          "<style>.pic{position:relative}.pic i{position:absolute;top:9px;background:#fff;border-radius:5px;padding:0 8px;font:600 15px/1.6 Inter}"
          "code{font-family:'JetBrains Mono',monospace;font-size:.88em;color:#a3195b}.how{display:block;font-size:13.5px;margin-top:5px}</style>"
          f"<div class='grid c4'>{''.join(cells)}</div>", 1120)


# The maps: four families, every map once, each with the meaning of its colours.

FIRE = ("#1d1147", "#a3195b", "#f0803c", "#fdf3c0")
INK = ("#ffffff", "#c9a9b8", "#2a1420")
RUST = ("#ffffff", "#e9b44c", "#8a3a12")
SEA = ("#ffffff", "#3d6fb6", "#1d1147")
ANGLES = [f"rgb({','.join(str(int(127 + 110 * np.cos(2 * np.pi * (t / 8 - k / 3)))) for k in range(3))})" for t in range(9)]


def key(*pairs):
    """Legend: a square of colour, then its name."""
    return "<div class=key>" + "".join(f"<span><i style='background:{c}'></i>{n}</span>" for c, n in pairs) + "</div>"


def ramp(low, high, colors=FIRE):
    """Legend: a band of colours between two values."""
    return f"<div class=ramp>{low}<i style='background:linear-gradient(90deg,{','.join(colors)})'></i>{high}</div>"


def family(name, title, about, columns, shots, height, marks=()):
    """`marks`: a drawing laid over each image, on a square of 100 x 100."""
    css = ("<style>.key{display:flex;flex-wrap:wrap;gap:2px 14px;margin-top:6px}.key span{display:flex;align-items:center;gap:6px}"
           ".key i{width:15px;height:15px;border-radius:3px;border:1px solid #cdbfc6}.ramp{display:flex;align-items:center;gap:9px;"
           "margin-top:7px;white-space:nowrap}.ramp i{flex:1;height:13px;border-radius:3px;border:1px solid #cdbfc6}"
           ".pic{position:relative}.pic svg{position:absolute;inset:0;width:100%;height:100%}"
           "figcaption code{font:15px 'JetBrains Mono',monospace;color:#a3195b;display:block}</style>")
    over = [f"<svg viewBox='0 0 100 100'>{m}</svg>" for m in marks]
    cells = "".join(f"<figure><div class=pic><img src='{pic(image, f'{name}{k}')}'>"
                    f"{over[k] if k < len(over) else ''}</div><figcaption><b>{head}</b>{f'<code>{call}</code>' if call else ''}{text}"
                    f"{legend}</figcaption></figure>" for k, (head, call, image, text, legend) in enumerate(shots))
    plate(name, title, about, f"{css}<div class='grid c{columns}' style='gap:26px 20px'>{cells}</div>", height)


def ink(mask):
    return np.where(mask[..., None], np.uint8([42, 20, 32]), np.uint8([247, 245, 243]))


def named(section):
    """Legend of the minerals that can be seen, the most common first."""
    codes, pixels = np.unique(section.mineral_map(), return_counts=True)
    seen = [section.minerals[c] for c, n in sorted(zip(codes, pixels), key=lambda i: -i[1]) if n > 0.004 * pixels.sum()]
    return key(*((raylith.colors.MINERALS[name], "hole" if name == "pore" else name) for name in seen))


def middle(image, times=3):
    """The middle of a map, enlarged without blur."""
    n = len(image) // times
    a = (len(image) - n) // 2
    return image[a : a + n, a : a + n].repeat(times, 0).repeat(times, 1)


def maps_what():
    s = raylith.Rock.from_yaml("""
name: sandstone with pieces of lava
mosaic: { size_um: 170, size_spread: 0.5, suture_um: 5, matrix: true }
damage: { cracks: 0.3 }
phases:
  - fraction: 0.24
    habit: rounded
    size_um: 620
    shape: { size_spread: 0.25, roughness_um: 12 }
    rock:
      name: lava
      mosaic: { size_um: 110, size_spread: 0.6 }
      phases:
        - { mineral: plagioclase, fraction: 0.45, habit: crystal, size_um: 130, shape: { stretch: [2.4, 0.5, 0.8] }, composition: 0.4 }
        - { mineral: augite, fraction: rest }
  - { mineral: quartz, fraction: 0.4, habit: rounded, size_um: 330, shape: { size_spread: 0.25, roughness_um: 5 } }
  - { mineral: calcite, fraction: rest }
  - { mineral: pore, fraction: 0.13 }
""").cut(420, 420, pixel_um=4.5, seed=3)
    side = 420
    pieces, grains, pores = s.particle_map(), s.grain_map(), s.structure_map() == 0
    inner = np.setdiff1d(pieces, np.concatenate([pieces[0], pieces[-1], pieces[:, 0], pieces[:, -1], [0]]))
    lava = pieces == max(inner, key=lambda p: len(np.unique(grains[pieces == p])))   # the piece to follow: whole, with many crystals
    y, x = np.nonzero(lava)
    x, y, reach = 100 * x.mean() / side, 100 * y.mean() / side, 100 * np.sqrt(lava.sum() / np.pi) / side + 4
    ring = "".join(f"<circle cx={x:.1f} cy={y:.1f} r={reach:.1f} fill=none stroke='{c}' stroke-width={w} />"
                   for c, w in (("#fff", 3.4), ("#e0004d", 1.8)))
    crystals = len(np.unique(grains[lava]))
    # Pieces of several crystals in colour, single crystals in grey.
    several = np.isin(pieces, [p for p in np.unique(pieces[pieces > 0]) if len(np.unique(grains[pieces == p])) > 1])
    whole = np.where(several[..., None], painted(pieces), np.uint8([226, 220, 216]))
    whole[s.outline_map() & ~several] = 190
    whole[pores] = 255
    whole[lava] = rgb("#e9b44c")
    pale = 255 - (255 - s.image("ppl").mean(-1, keepdims=True)) * 0.55
    holes = np.where(pores[..., None], rgb("#0a84d6"), pale).astype(np.uint8)
    left, top, wide, high = 90, 258, 32, 16                                    # a slanted edge between two crystals
    doubt = s.purity_map()[top : top + high, left : left + wide] < 0.9
    near = np.where(doubt[..., None], rgb("#e0004d"), rgb("#e2dcd8")).astype(np.uint8).repeat(15, 0).repeat(15, 1)
    near = np.concatenate([near, np.full_like(near, 255)])
    square = "".join(f"<rect x={100 * left / side - 1:.1f} y={100 * top / side - 1:.1f} width=9.6 height=5.8 fill=none stroke='{c}' "
                     f"stroke-width={w} />" for c, w in (("#fff", 2.8), ("#2a1420", 1.4)))
    # Below, the same edge seen from the side: a drawing.
    ray = "".join(f"<path d='M{x} 97V60m-1.8 3.4l1.8 -3.6l1.8 3.6' fill=none stroke='{c}' stroke-width=1.3 />"
                  for x, c in ((16, "#7a6a72"), (50, "#e0004d"), (84, "#7a6a72")))
    side_view = ("<path d='M4 68H40L60 88H4z' fill='#9db7dd'/><path d='M40 68H96V88H60z' fill='#f0cd85'/>"
                 "<path d='M40 68L60 88' stroke='#2a1420' stroke-width=.9 />" + ray +
                 "<g font-size=5 font-family=Inter text-anchor=middle fill='#2a1420'><text x=16 y=57>one</text>"
                 "<text x=50 y=57 fill='#e0004d' font-weight=700>two crystals</text><text x=84 y=57>one</text></g>")
    family("maps_what", "One image, and the answers that come with it",
           "Follow the circle: it is the same piece of lava, in the same sandstone, each time.", 4, [
        ("What is this dark piece?", "", s.image("ppl"), "The microscope, in plain light.", ""),
        ("Still hard to tell", "", s.image("xpl", 20), "The microscope, crossed polars.", ""),
        ("Which mineral?", "mineral_map", raylith.color_map(s, "mineral", legend=False), "The piece is made of augite and plagioclase.", named(s)),
        ("Which crystal?", "grain_map", raylith.color_map(s, "grain", legend=False), f"One colour for each crystal. The piece shows {crystals}.", key(("#ffffff", "hole"))),
        ("Which piece of rock?", "particle_map", whole, "Together, these crystals are one piece.",
         key(("#e9b44c", "our piece"), ("#e2dcd8", "a crystal alone"), ("#ffffff", "hole"))),
        ("Grain, cement, hole or crack?", "structure_map", raylith.color_map(s, "structure", legend=False),
         "The piece is a grain. Cement and holes lie around it.",
         key(("#e9b44c", "grain"), ("#7f8c8d", "cement"), ("#5ec4d8", "hole"), ("#a3195b", "crack"))),
        ("Where are the holes?", "pore_map", holes, "Each hole has its number, to count and measure them.", key(("#0a84d6", "hole"))),
        ("Is the answer sure?", "purity_map", near,
         "Not where an edge slants: light crosses two crystals. Top: the small box, enlarged. Bottom: the slide, from the side.",
         key(("#e2dcd8", "sure"), ("#e0004d", "unsure")))], 1190, [ring + square] + [ring] * 6 + [side_view])


def painted(values):
    out = numbers(values)
    out[values == 0] = 255
    return out


def maps_edges():
    s = raylith.Rock("quartzite").replace(damage={"cracks": 0.7, "crushed_contacts": 0.7}).cut(420, 420, pixel_um=4, seed=6)
    angles = s.misorientation_map()
    wide = np.full(angles.shape, np.nan, np.float32)
    for y in range(-1, 2):
        for x in range(-1, 2):
            wide = np.fmax(wide, np.roll(angles, (y, x), (0, 1)))
    # The part that `middle` enlarges, framed in the image, and the same frame around what it gives.
    box = "".join(f"<rect x=33.3 y=33.3 width=33.4 height=33.4 fill=none stroke='{c}' stroke-width={w} />"
                  for c, w in (("#fff", 3.4), ("#e0004d", 1.8)))
    frame = "<rect x=.9 y=.9 width=98.2 height=98.2 rx=1 fill=none stroke='#e0004d' stroke-width=1.8 />"
    family("maps_edges", "Where grains meet, and where they break", "A cracked quartzite: almost only quartz.", 4, [
        ("The image", "", s.image("xpl", 20), "Crossed polars. The red frame is enlarged in the next two.", ""),
        ("Contacts, one pixel wide", "outline_map", middle(ink(s.outline_map())), "Inside the red frame: the line where two grains touch.", ""),
        ("Contacts, two pixels wide", "boundary_map", middle(ink(s.boundary_map())),
         "The same line, one pixel on each side: easier for a model to learn.", ""),
        ("Distance to a contact", "distance_map", scale(s.distance_map(), 0, colors=SEA), "Helps to part grains that touch.",
         ramp("on it", "far", SEA)),
        ("Misorientation", "misorientation_map", scale(wide, 0, 100), "How much the crystal turns from one grain to its neighbour. Lines drawn thicker.",
         ramp("0", "100°")),
        ("Cracks", "crack_map", scale(s.crack_map(), 0, 0.6, INK), "All that is broken, and how dark it looks.", ramp("none", "dark", INK)),
        ("Crushed contacts", "crushed_map", scale(s.crushed_map(), 0, 0.6, INK), "Only the contacts ground to powder.", ramp("none", "dark", INK)),
        ("Cracks, one by one", "fracture_map", painted(s.fracture_map()), "Each crack has its number. Crushed contacts left out.<br>One colour each.", "")],
        1120, [box, frame, frame])


def maps_light():
    s = cut("granite", 420, 5, 5)
    axes, four, axis = s.orientation_map(), s.quaternion_map(), s.optic_axis_map()
    known = np.isfinite(four[..., :1])
    turned = np.where(known, 127 + 120 * np.nan_to_num(four[..., 1:]), 235).astype(np.uint8)
    # Light does not cross an opaque mineral, but its crystal has a direction all the same.
    blind, opaque, hole = (key(("#ebebeb", name)) for name in ("hole or opaque mineral", "opaque mineral", "hole"))
    way = "<br>One colour for each direction."
    family("maps_light", "What the light meets", "A granite. These are the numbers behind the colours of the image.", 3, [
        ("The image", "", s.image("xpl", 30), "Crossed polars.", ""),
        ("Thickness", "thickness_map", scale(s.thickness_map()), "Of the slide: never quite even.",
         ramp(*(f"{np.quantile(s.thickness_map(), q):.1f}{u}" for q, u in ((0.01, ""), (0.99, " um"))))),
        ("Birefringence", "birefringence_map", scale(s.birefringence_map(), 0, 0.02), "How strongly the crystal splits light, in the direction it is cut.",
         ramp("0", "0.02 or more") + opaque),
        ("Retardation", "retardation_map", scale(s.retardation_map(), 0, 600), "How late one half of the light comes out. It makes the colour.",
         ramp("0", "600 nm or more") + opaque),
        ("Extinction angle", "extinction_map", round_scale(s.extinction_map(), 90), "How far to turn the stage until the grain goes dark.",
         ramp("0", "90°", ANGLES) + blind),
        ("Slow direction", "slow_map", round_scale(s.slow_map(), 180), "Along which line the light is slowest.", ramp("0", "180°", ANGLES) + blind),
        ("Optic axis", "optic_axis_map", np.where(np.isfinite(axis[..., :1]), round_scale(axis[..., 0], 360) * (0.45 + 0.55 * np.cos(np.radians(
            np.nan_to_num(axis[..., 1:]))) ) , 235).astype(np.uint8), "The crystal's main optical direction. In quartz, light is not split along it.",
         ramp("0", "360°", ANGLES) + "Darker: it dips more." + blind),
        ("Orientation, three angles", "orientation_map", np.stack([round_scale(axes[..., 0], 360)[..., 0], scale(axes[..., 1], 0, 180)[..., 0],
                                                      round_scale(axes[..., 2], 360)[..., 1]], -1), "How the crystal is turned, as Euler angles." + way, hole),
        ("Orientation, four numbers", "quaternion_map", turned, "The same, as quaternions: easier to compute with." + way, hole)], 2060)


def one_grain(section, grain, photo, painted):
    """A grain in the photo, then its map alone, both framed on it, with its outline in red."""
    mask = section.grain_map() == grain
    y, x = np.nonzero(mask)
    side = max(np.ptp(y), np.ptp(x)) + 24
    top, left = (int(np.clip((v.min() + v.max() - side) // 2, 0, len(mask) - side)) for v in (y, x))
    part = np.s_[top : top + side, left : left + side]
    wide = Image.fromarray(mask[part]).resize((600, 600), Image.NEAREST)
    line = (np.asarray(wide.convert("L").filter(ImageFilter.MaxFilter(7))) > 0) & ~np.asarray(wide)
    out = []
    for image, how in ((photo, Image.BICUBIC), (np.where(mask[..., None], painted, 235).astype(np.uint8), Image.NEAREST)):
        image = np.array(Image.fromarray(np.ascontiguousarray(image[part])).resize((600, 600), how))
        image[line] = rgb("#e0004d")
        out += [image, np.full((600, 12, 3), rgb("#fbf8f2"), np.uint8)]
    return np.concatenate(out[:3], 1)


def maps_inside():
    def crystals(phase, around, size_um=120):
        return raylith.Rock.from_yaml(f"name: large crystals\nmosaic: {{ size_um: {size_um}, size_spread: 0.5 }}\n"
                                      f"phases:\n  - {{ {phase} }}\n  - {{ mineral: {around}, fraction: rest }}\n")

    def look(rock, pixel_um, seed, grain, mode, name, paint, contrast=1):
        s = rock.cut(560, 560, pixel_um=pixel_um, seed=seed)
        photo = s.image(mode, 20).astype(float)
        photo = np.clip(photo.mean((0, 1)) + contrast * (photo - photo.mean((0, 1))), 0, 255).astype(np.uint8)
        return one_grain(s, grain, photo, paint(getattr(s, name)()))

    bubbles = raylith.Rock.from_yaml("name: quartz\nmosaic: { size_um: 420, size_spread: 0.4, suture_um: 10 }\n"
                                     "phases: [{ mineral: quartz, fraction: rest }]\n")
    zoned = crystals("mineral: plagioclase, fraction: 0.35, habit: crystal, size_um: 700, "
                     "composition: { mean: 0.5, zoning: 0.4 }, twins: { share: 0.3 }", "augite", 90)
    split = crystals("mineral: hornblende, fraction: 0.4, habit: crystal, size_um: 650", "plagioclase", 200)
    worn = crystals("mineral: orthoclase, fraction: 0.4, habit: crystal, size_um: 750, alteration: { clouding: 0.8 }", "quartz")
    changed = crystals("mineral: biotite, fraction: 0.4, habit: crystal, size_um: 600, "
                       "alteration: { replaced: { by: chlorite, edge_um: 40, cracks_um: 14 } }", "quartz")
    family("maps_inside", "Look inside one grain",
           "Left: the microscope. Right: Raylith's answer, for the grain outlined in red.", 2, [
        ("Did it grow in bands?", "twin_map", look(raylith.Rock("gabbro"), 3, 4, 23, "xpl", "twin_map", lambda m: classes(
            np.array([1, 2, 3, 4], np.uint8)[m])), "Yes. The red bands grew turned over: they are called twins.",
         key(("#e9b44c", "the crystal"), ("#a3195b", "turned over"))),
        ("Did it change while it grew?", "composition_map", look(zoned, 3, 8, 27, "xpl", "composition_map", lambda m: scale(m, 0.2, 0.7)),
         "Yes. Like the rings of a tree: more calcium in the middle.", ramp("20 % calcium", "70 %")),
        ("Where does it split?", "cleavage_map", look(split, 2, 3, 19, "ppl", "cleavage_map", lambda m: scale(m, 0, 0.3, INK)),
         "Along fine parallel lines, in two directions: its cleavage.", ramp("none", "dark", INK)),
        ("What is trapped in it?", "inclusion_map", look(bubbles, 1, 2, 5, "ppl", "inclusion_map", lambda m: scale(m, 0, 0.15, INK), 2.5),
         "Tiny bubbles, in rows: its inclusions. Contrast of the photo raised.", ramp("none", "dark", INK)),
        ("Is it worn?", "alteration_map", look(worn, 2.5, 1, 93, "ppl", "alteration_map", lambda m: scale(m, 0, 0.6, RUST), 2),
         "Yes. It turned cloudy and brown: its alteration. Contrast of the photo raised.", ramp("fresh", "worn", RUST)),
        ("Is there another mineral in it?", "intergrowth_map", look(changed, 2, 2, 7, "ppl", "intergrowth_map", lambda m: classes(
            np.array([11, 1, 2, 3, 9], np.uint8)[m])), "Yes. This brown mica is turning into a green mineral, chlorite.",
         key(("#8d6e47", "still mica"), ("#4aa37a", "replaced by chlorite")))], 1560)


def with_and_without(name, title, about, cases, height):
    """One rock in each picture: on the left without the detail, on the right with the line of recipe that is written below."""
    cells = []
    for k, (head, expert, text, recipe, line, absent, mode, pixel_um, seed, stage_deg) in enumerate(cases):
        both = [raylith.Rock.from_yaml("name: detail\n" + ("" if "mosaic" in recipe else "mosaic: { size_um: 300 }\n") + recipe.replace("@", part)).cut(420, 420, pixel_um=pixel_um, seed=seed)
                .image(mode, stage_deg) for part in (absent, line)]
        view = both[0].copy()
        view[:, 210:] = both[1][:, 210:]
        view[:, 208:212] = 255 if mode == "xpl" else rgb("#e0004d")
        shown = line.strip(", \n").replace("- {", "{").replace("\n", "<br>")
        cells.append(f"<figure><div class=pic><img src='{pic(view, f'{name}{k}')}'><i style='left:9px'>without</i><i style='right:9px'>with</i></div>"
                     f"<figcaption><b>{head}</b>{text}{f' <small>({expert})</small>' if expert else ''}<code>{shown}</code></figcaption></figure>")
    plate(name, title, about,
          "<style>.pic{position:relative}.pic i{position:absolute;top:9px;background:#fff;border-radius:5px;padding:0 8px;font:600 15px/1.6 Inter}"
          "figcaption code{display:block;font:13.5px/1.45 'JetBrains Mono',monospace;color:#a3195b;margin-top:5px}small{font-size:15px;color:#8a7580}</style>"
          f"<div class='grid c4'>{''.join(cells)}</div>", height)


FELDSPAR = "phases:\n- { mineral: plagioclase, fraction: 0.6, habit: crystal, size_um: 1100, @ }\n- { mineral: quartz, fraction: rest }"
MICAS = "phases:\n- { mineral: biotite, fraction: 0.35, habit: crystal, size_um: 500, @ }\n- { mineral: quartz, fraction: rest }"
GRANITE = "phases:\n- { mineral: biotite, fraction: 0.15, habit: crystal, size_um: 500 }\n- { mineral: orthoclase, fraction: 0.4 }\n- { mineral: quartz, fraction: rest }"


def details_crystal():
    with_and_without("details_crystal", "What happens inside a crystal",
        "The same rock without the detail, then with it. In colour: what to write in your file, for that mineral.", (
        ("Stripes", "twins", "The crystal grew as a pile of thin mirrored sheets.", "mosaic: { size_um: 1000 }\nphases:\n- { mineral: plagioclase, fraction: rest, @ }",
         "twins: { width_um: 70 }", "twins: { share: 0 }", "xpl", 4, 6, 20),
        ("Core and rim", "zoning", "The liquid changed while the crystal grew.",
         "phases:\n- { mineral: olivine, fraction: 0.5, habit: crystal, size_um: 1100, @ }\n- { mineral: plagioclase, fraction: rest }",
         "composition: { mean: 0.7,\n    zoning: 0.4 }", "composition: { mean: 0.7, zoning: 0 }", "xpl", 5, 3, 20),
        ("Two feldspars in one", "perthite", "On cooling, one mineral parted into two.", "mosaic: { size_um: 900 }\nphases:\n- { mineral: orthoclase, fraction: rest, @ }",
         "inside: { exsolution: 0.8 }", "inside: { exsolution: 0 }", "xpl", 3, 3, 20),
        ("Tiny worms", "myrmekite", "Quartz grew as worms in a feldspar.",
         "phases:\n- { mineral: plagioclase, fraction: 0.45, habit: crystal, size_um: 700, @ }\n- { mineral: orthoclase, fraction: rest }",
         "inside: { myrmekite: 1 }", "inside: { myrmekite: 0 }", "xpl", 1.6, 3, 20),
        ("Bent crystals", "undulose extinction", "Squeezed: blurred shadows cross them.", "mosaic: { size_um: 900 }\nphases:\n- { mineral: quartz, fraction: rest, @ }",
         "inside: { undulose_deg: 15 }", "inside: { undulose_deg: 0 }", "xpl", 5, 3, 20),
        ("A dark cross", "chiastolite", "Dust swept into the corners as it grew.",
         "phases:\n- { mineral: andalusite, fraction: 0.4, habit: crystal, size_um: 900, @ }\n- { mineral: quartz, fraction: rest }",
         "inside: { cross: 0.2 }", "inside: { cross: 0 }", "ppl", 6, 3, 20),
        ("Cracks", "", "Garnet is hard and brittle: it breaks.",
         "phases:\n- { mineral: garnet, fraction: 0.35, habit: crystal, size_um: 900, @ }\n- { mineral: quartz, fraction: rest }",
         "inside: { fractures: 1 }", "inside: { fractures: 0 }", "ppl", 7, 3, 20),
        ("Specks of mica", "sericite", "Water slowly turned the feldspar into mica.", FELDSPAR, "alteration: { sericite: 0.9 }", "alteration: { sericite: 0 }", "xpl", 3, 3, 20)), 1130)


def details_rock():
    with_and_without("details_rock", "What happens to the whole rock",
        "The same rock without the detail, then with it. In colour: what to write in your file.", (
        ("Folds", "", "The rock was squeezed, and its layers bent.", "@\n" + MICAS.replace("@", "placement: { alignment: 0.98 }"),
         "foliation: { fold: {\n    amplitude_um: 300, wavelength_um: 1500 } }", "", "ppl", 8, 2, 20),
        ("Lying flat", "foliation", "Pressed, the grains lie down in layers.", MICAS, "placement: { alignment: 1 }", "placement: { alignment: 0 }", "ppl", 8, 2, 20),
        ("Crushed bands", "shear", "The rock slid along itself and broke to powder.", "@\n" + GRANITE,
         "damage: { shear: { angle_deg: 30,\n    spacing_um: 1200, crushing: 0.6 } }", "", "xpl", 7, 3, 20),
        ("Veins", "", "Water filled a crack with a new mineral.", "phases:\n@\n- { mineral: quartz, fraction: rest }",
         "- { mineral: calcite, fraction: 0.1,\n    habit: crystal, size_um: 12000,\n    shape: { stretch: [1, 0.02, 1],\n             roughness_um: 100 },\n    placement: { vein: true } }", "", "xpl", 7, 5, 20),
        ("Pieces of other rocks", "clasts", "A rock made of the pieces of older ones.",
         "mosaic: { size_um: 120 }\nphases:\n@\n- { mineral: quartz, fraction: 0.25, habit: rounded, size_um: 500 }\n- { mineral: calcite, fraction: rest }",
         "- { rock: basalt, fraction: 0.35,\n    habit: rounded, size_um: 1300 }", "", "xpl", 7, 4, 20),
        ("Eaten by another mineral", "replacement", "Serpentine grows along the cracks of olivine.", "mosaic: { size_um: 900 }\nphases:\n- { mineral: olivine, fraction: rest, inside: { fractures: 1 }, @ }",
         "alteration: { replaced: {\n    by: lizardite, edge_um: 60, cracks_um: 40 } }", "alteration: {}", "xpl", 5, 3, 20),
        ("Stained zones", "alteration", "Water and air rot the grains whose <code style='display:inline'>clouding</code> is above 0.",
         "@\nmosaic: { size_um: 500 }\nphases:\n- { mineral: orthoclase, fraction: rest, alteration: { clouding: 1 } }",
         "damage: { patches: { size_um: 900,\n    share: 0.5, strength: 1 } }", "", "ppl", 6, 4, 20),
        ("Grains pulled apart", "open contacts", "The gaps hold resin, black here.", "@\n" + GRANITE, "damage: { open_contacts_um: 70 }", "", "xpl", 5, 3, 20)), 1200)


def crosses():
    """Crossed twins of staurolite, cut so that both crystals lie flat in the slide."""
    # Axis of the crystal that looks at the light: the one across both long axes of the cross.
    laws = ((60, 0, "[0.5803, -0.8144, 0]", 1, "Cross at 60°", "9 crosses out of 10: a slanted cross",
             "one crystal is dark, the other is not: they are not turned alike"),
            (90, 0, "a", 2, "Cross at 90°", "the other one: a cross with right angles",
             "both go dark together: a crystal goes dark every quarter turn"),
            (60, 1, "[0.5803, -0.8144, 0]", 3, "Three crystals", "rare: each one at 60° from the two others",
             "each goes dark at its own angle"))
    cells, view, pixel = [], 300, 5
    for angle, third, axis, code, title, about, dark_text in laws:
        axis = [float(v) for v in axis[1:-1].split(",")] if axis.startswith("[") else axis
        rock = schist("staurolite", 800 if third else 1000, fraction=0.06 if third else 0.1, alignment=0, twins={"share": 1, "cross_deg": angle},
                      lattice=[{"axis": axis, "along": "side", "spread_deg": 0}])
        rock["settings"] = {**rock.get("settings", {}), "twin": {"third_chance": third, "cross_size": [0.85, 1] if third else [0.5, 1]}}
        # The grain whose two crystals show best, away from the edges and from other crosses, among a few cuts.
        best, found = 0, None
        for seed in range(10 if third else 6):
            s = raylith.Rock.from_dict(rock).cut(700, 700, pixel_um=pixel, seed=seed, supersample=1)
            grains, twins, own = s.grain_map(), s.twin_map(), s.mineral_map() == s.minerals.index("staurolite")
            for g in np.unique(grains[own]):
                y, x = np.nonzero(grains == g)
                i, j = (int(v.min() + v.max()) // 2 - view // 2 for v in (y, x))
                if 0 <= i <= 700 - view and 0 <= j <= 700 - view and max(np.ptp(y), np.ptp(x)) < view - 10:
                    parts = [(twins[y, x] == t).sum() for t in ((0, 1, 3) if third else (0, code))]
                    crowd = (own & (grains != g))[i : i + view, j : j + view].sum()
                    score = min(parts) - 3 * crowd
                    if score > best:
                        best, found = score, (seed, g)
        seed, g = found
        s = raylith.Rock.from_dict(rock).cut(700, 700, pixel_um=pixel, seed=seed)
        grains, twins = s.grain_map(), s.twin_map()
        y, x = np.nonzero(grains == g)
        i, j = (int(v.min() + v.max()) // 2 - view // 2 for v in (y, x))
        window = (slice(i, i + view), slice(j, j + view))
        dark = np.unique(np.round(s.extinction_map()[window][(grains[window] == g) & (twins[window] == 0)]))
        turn = float(dark[len(dark) // 2])                          # the first crystal is dark
        both = np.full((view, view, 3), 235, np.uint8)
        both[grains[window] == g] = rgb("#e9b44c")
        both[(grains[window] == g) & (twins[window] == (1 if third else code))] = rgb("#a3195b")
        both[(grains[window] == g) & (twins[window] == 3)] = rgb("#3d6fb6")
        cells += [figure(pic(s.image("ppl", turn)[window], f"cross{code}p"), f"{title}, plain light (LPNA)", about),
                  figure(pic(s.image("xpl", turn)[window], f"cross{code}x"), "Crossed polars (LPA)", dark_text),
                  figure(pic(both, f"cross{code}m"), "What Raylith knows", "yellow: first crystal; purple: second" + ("; blue: third" if third else ""))]
    plate("crosses", "Staurolite: crystals grown through each other",
          "People call them fairy crosses. Here the slide cuts them flat. Most of the time it cuts them at a slant, and the cross is less clear.",
          f"<div class='grid c3'>{''.join(cells)}</div>", 1810)


def aperture():
    """The same place through three objectives, in focus and out of focus."""
    s = cut("mica_schist", 460, 0.8, 7)
    lenses = ((0.10, "Aperture 0.10", "a weak lens"), (0.25, "Aperture 0.25", "the usual 10x lens"), (0.65, "Aperture 0.65", "a strong 40x lens"))
    cells = []
    for defocus, where in ((0, "in focus"), (20, "20 um out of focus")):
        for value, title, lens in lenses:
            camera = raylith.Camera(aperture=value, blur_um=0, noise=0, vignetting=0)
            cells.append(figure(pic(s.image("ppl", camera=camera, defocus_um=defocus), f"na{value}{defocus}"), f"{title}, {where}", lens))
    plate("aperture", "The aperture of the lens",
          "It says how wide a cone of light the lens takes in. A wide one shows finer details, but only at the right height: "
          "move the stage a little and the image is lost. A narrow one is softer, and forgives.",
          f"<div class='grid c3'>{''.join(cells)}</div>", 1200)


def solid():
    target = WORK / "block.png"
    solid_view(cut("gabbro", 180, 30, 8), target, 1280, 760)
    plate("solid", "The rock in three dimensions",
          "A slice cuts grains at random, so they look smaller than they are. Raylith knows the rock around the slice, and gives the true sizes.",
          f"<div class=card style='padding:10px'><img src='{target.as_uri()}'></div>", 1010)


def nature():
    """What time does to a rock: each time the same rock, without and with one setting."""
    flow = {"name": "m", "mosaic": {"size_um": 70}, "phases": [
        {"mineral": "garnet", "fraction": 0.1, "habit": "rounded", "size_um": 520, "placement": {"wrapped": False}},
        {"mineral": "biotite", "fraction": 0.25, "habit": "crystal", "size_um": 220,
         "shape": {"stretch": [1.3, 1.3, 0.35]}, "placement": {"alignment": 0.97}},
        {"mineral": "quartz", "fraction": "rest"}]}
    vein = {"name": "v", "mosaic": {"size_um": 700}, "phases": [
        {"mineral": "calcite", "fraction": 0.012, "habit": "crystal", "size_um": 8000,
         "shape": {"stretch": [1, 0.008, 1], "roughness_um": 80}, "placement": {"vein": True, "branches": 0}},
        {"mineral": "olivine", "fraction": "rest"}]}
    zones = {"name": "z", "mosaic": {"size_um": 1500},
             "damage": {"breaks": 0.4, "patches": {"size_um": 800, "share": 0.25, "strength": 1, "along_cracks": 0}},
             "phases": [{"mineral": "orthoclase", "fraction": 1, "alteration": {"clouding": 1}, "inside": {"fractures": 0}}]}
    drift = {"name": "d", "mosaic": {"size_um": 1300}, "phases": [
        {"mineral": "augite", "fraction": 1, "inside": {"color_drift": 0}}]}
    rows = [(flow, ("placement", "wrapped", True), 5, 7, "ppl", "Micas lie straight", "They bend around the garnets", "placement: { wrapped: true }"),
            (vein, ("placement", "branches", 5), 8, 24, "xpl", "One vein", "It branches", "placement: { vein: true, branches: 5 }"),
            (zones, None, 8, 1, "ppl", "Altered zones anywhere", "They follow the cracks", "patches: { along_cracks: 1 }"),
            (drift, ("inside", "color_drift", 1), 5, 2, "ppl", "Pyroxene of one colour", "Its colour drifts slowly", "inside: { color_drift: 1 }")]
    cells = []
    for k, (rock, change, pixel, seed, mode, before, after, code) in enumerate(rows):
        shots = []
        for on in (False, True):
            if on and change:
                rock["phases"][0][change[0]][change[1]] = change[2]
            elif on:
                rock["damage"]["patches"]["along_cracks"] = 1
            s = raylith.Rock.from_dict(rock).cut(420, 420, pixel_um=pixel, seed=seed)
            shots.append(figure(pic(s.image(mode, 20 if mode == "xpl" else 0), f"nature{k}{on}"), after if on else before))
        cells.append(f"<div class=card style='padding:16px'><div class='grid c2' style='gap:14px'>{''.join(shots)}</div>"
                     f"<p class=small style='margin:10px 0 0'><code>{code}</code></p></div>")
    plate("nature", "What time does to a rock", "The same rock twice: without, then with one line of the recipe.",
          f"<div class='grid c2' style='gap:22px'>{''.join(cells)}</div>", 1060)


def cubes(volume, shown, colors, side=800, notch=0.0):
    """Drawing of a block of small cubes, seen from above a corner. `shown`: those to draw; `notch`: size of the corner taken out."""
    solid = np.pad(shown[::-1].transpose(2, 1, 0)[:, ::-1], 1)                  # x, y away from the reader, z upwards
    codes = np.pad(volume["mineral"][::-1].transpose(2, 1, 0)[:, ::-1], 1)
    size = np.array(solid.shape)
    if notch:
        a, _, c = (size * (1 - notch)).astype(int)
        solid[a:, : int(size[1] * notch), c:] = False
    ahead = np.array([-0.62, 0.62, -0.48])
    ahead /= np.linalg.norm(ahead)
    right = np.array([1, 1, 0]) / 2**0.5
    up = np.cross(right, ahead)
    corners = np.array([[i, j, k] for i in (0, 1) for j in (0, 1) for k in (0, 1)]) * size - size / 2
    half = 1.03 * max(abs(corners @ right).max(), abs(corners @ up).max())
    u, v = np.meshgrid(np.linspace(-half, half, side), np.linspace(half, -half, side))
    start = size / 2 + u[..., None] * right + v[..., None] * up
    colors = np.array([*colors, (0, 0, 0)], float)
    image = np.full((side * side, 3), rgb("#ffffff"), float)
    # Where each ray enters the block, then from cube to cube, by the face that comes first.
    start = start.reshape(-1, 3)
    faces = np.sort(np.stack([-start / ahead, (size - start) / ahead]), 0)
    enter, face = faces[0].max(1), faces[0].argmax(1)
    ray = np.flatnonzero(enter < faces[1].min(1) - 1e-9)
    face, at = face[ray], start[ray] + (enter[ray, None] + 1e-7) * ahead
    cell, step = np.floor(at).astype(int), np.sign(ahead).astype(int)
    ahead_of = enter[ray, None] + (cell + (step > 0) - at) / ahead
    light = np.array([0.80, 0.66, 1.0])
    while len(ray):
        inside = ((cell >= 0) & (cell < size)).all(1)
        ray, cell, ahead_of, face = ray[inside], cell[inside], ahead_of[inside], face[inside]
        hit = solid[tuple(cell.T)]
        image[ray[hit]] = colors[np.minimum(codes[tuple(cell[hit].T)], len(colors) - 1)] * light[face[hit]][:, None]
        ray, cell, ahead_of = ray[~hit], cell[~hit], ahead_of[~hit]
        face, rows = ahead_of.argmin(1), np.arange(len(ray))
        cell[rows, face] += step[face]
        ahead_of[rows, face] += 1 / abs(ahead[face])
    image = image.reshape(side, side, 3)
    return np.clip(image, 0, 255).astype(np.uint8)


def scanner():
    """A sandstone in small cubes: whole, its cement alone, its holes alone, and three of its layers."""
    s = raylith.Rock("sandstone").cut(300, 300, pixel_um=8, seed=5)
    volume = s.volume(step_um=10, depth_um=1800)
    held, code = volume["mineral"], volume["minerals"].index
    # Quartz in grey, so that the holes stand out.
    colors = {**raylith.colors.MINERALS, "pore": "#0a84d6", "quartz": "#dcd6d2"}
    paint = np.array([rgb(colors[m]) for m in volume["minerals"]], np.uint8)
    share = lambda name: f"{100 * (held == code(name)).mean():.0f} %"
    blocks = [("The whole block", "Every small cube knows its mineral and its grain. A corner is taken out.", cubes(volume, held != 255, paint, notch=0.42)),
              ("The cement alone", f"Calcite, {share('calcite')} of the rock: what glues the grains.", cubes(volume, held == code("calcite"), paint)),
              ("The holes alone", f"{share('pore')} of the rock: where water or oil can pass.", cubes(volume, held == code("pore"), paint))]
    last = len(held) - 1
    layers = [(name, about, paint[held[k]]) for name, about, k in (
        ("Top layer", "layer 1", 0), ("In the middle: the thin section", f"layer {last // 2 + 1}", last // 2), ("Bottom layer", f"layer {last + 1}", last))]
    body = "".join(figure(pic(image, f"scan{k}"), name, about) for k, (name, about, image) in enumerate(blocks + layers))
    present = [m for k, m in enumerate(volume["minerals"]) if (held == k).any()]
    plate("scanner", "Scan the whole rock",
          "Not only the slice: the volume, in ten million small cubes. A real scanner gives shades of grey; here each cube also knows its mineral.",
          "<style>.key{display:flex;gap:26px;font-size:21px}.key span{display:flex;align-items:center;gap:9px}"
          ".key i{width:19px;height:19px;border-radius:4px;border:1px solid #cdbfc6}</style>"
          f"<div class='grid c3'>{body}</div><div style='margin-top:18px'>{key(*((colors[m], 'hole' if m == 'pore' else m) for m in present))}</div>", 1290)


def block_of(faces, name, side):
    """A cube seen from a corner, from the images of its top, its front and its right side."""
    c, d = 0.866 * side, 0.5 * side
    place = ((0.866, 0.5, -0.866, 0.5, c, 0), (0.866, 0.5, 0, 1, 0, d), (0.866, -0.5, 0, 1, c, 2 * d))
    shades = (1.0, 0.94, 0.84)
    drawn = "".join(
        f"<img src='{pic(face, f'{name}{k}')}' style='position:absolute;left:0;top:0;width:{side}px;height:{side}px;border-radius:0;"
        f"transform-origin:0 0;transform:matrix({','.join(map(str, at))});filter:brightness({shade})'>"
        for k, (face, at, shade) in enumerate(zip(faces, place, shades)))
    return f"<div style='position:relative;width:{2 * c:.0f}px;height:{4 * d:.0f}px;margin:0 auto'>{drawn}</div>"


def directions():
    """One schist cut in three directions: the faces of a block, then each slide on its own."""
    side, pixel_um = 700, 4
    long = side * pixel_um
    schist = raylith.Rock("mica_schist").cut(side, side, pixel_um=pixel_um, seed=7)
    # Three slides on the faces of the block: they meet on its edges.
    middle, half = long / 2, long / 2
    faces = [schist.across(way, through_um=at) for way, at in (
        ((0, 90), (middle, middle, half)), ("front", (middle, long, 0)), ("side", (long, middle, 0)))]
    lit = [f.image("xpl", 20) for f in faces]
    plain = [f.image("ppl") for f in faces]
    texts = (("From above", "The usual slide. Micas are seen edge on: thin stripes, bent by a fold."),
             ("In front", "Cut along the layers. The same micas lie flat: wide plates, and no more stripes."),
             ("From the side", "Across the layers again, but along the fold: the stripes are straight."))
    rows = "".join(f"<div><img src='{pic(x, f'dx{k}')}'><img src='{pic(p, f'dp{k}')}'><p><b>{name}</b><br>{text}</p></div>"
                   for k, (x, p, (name, text)) in enumerate(zip(lit, plain, texts)))
    plate("directions", "One rock, three faces",
          "The same schist, cut in three directions. The crystals carry on from one face to the next: it is one block.",
          "<style>.ways{display:grid;grid-template-columns:730px 1fr;gap:44px;align-items:center;margin-top:20px}"
          ".ways .each>div{display:grid;grid-template-columns:176px 176px 1fr;gap:14px;align-items:center;margin:16px 0}.each img{width:176px;border-radius:6px;display:block}"
          ".each p{margin:0;font-size:20px;line-height:1.35}</style>"
          f"<div class=ways>{block_of(lit, 'cube', 415)}<div class=each>{rows}</div></div>", 1040)


def saw():
    """The page in three dimensions, with its saw at three places."""
    schist = raylith.Rock("mica_schist").cut(500, 400, pixel_um=6, seed=7)
    page, shots = WORK / "saw.html", []
    raylith.save_solid(page, schist, depth_um=2000)
    for k, place in enumerate(("#front,0.72", "#front,0.4", "#front,0.6,38")):
        target = WORK / f"saw{k}.png"
        shoot(page, target, 1000, 720, 1, 9000, place)
        crops = ((0, 0, 860, 560), (285, 165, 765, 525), (269, 172, 765, 544))
        Image.open(target).crop(crops[k]).save(target)
        shots.append(target.as_uri())
    texts = ("Choose a face, then move the saw with the mouse.", "Further in: other crystals.", "The saw can lean too.")
    big, *rest = (f"<figure><div class=card style='padding:8px'><img src='{shot}'></div><figcaption>{text}</figcaption></figure>"
                  for shot, text in zip(shots, texts))
    plate("saw", "Saw the rock, and look inside",
          "The page opens in any browser. The saw goes through the block, and each new face shows the crystals that it cuts.",
          f"<div style='display:grid;grid-template-columns:880px 1fr;gap:26px;align-items:center'>{big}<div style='display:grid;gap:20px'>"
          f"{''.join(rest)}</div></div>", 900)


def scan():
    """Two rocks as a scanner gives them, between the slide at the same place and the answer."""
    from raylith.scanner import window
    rows = []
    for rock, name, seed, text in (("sandstone", "Sandstone", 5, "Black: holes. Grey: grains of quartz and feldspar. White: the calcite that glues them."),
                                   ("mica_schist", "Mica schist", 7, "White: garnet and ilmenite, heavy with iron. Grey: biotite. Dark: quartz, which stops few X-rays.")):
        s = raylith.Rock(rock).cut(300, 300, pixel_um=8, seed=seed)
        scanned = raylith.scan(s, step_um=8, depth_um=200)
        low, high = window(scanned)
        at = len(scanned["grey"]) // 2
        grey = (np.clip((scanned["grey"][at] - low) / (high - low), 0, 1) * 255).astype(np.uint8)
        held = scanned["mineral"][at]
        paint = np.array([rgb(raylith.colors.MINERALS.get(m, "#0a84d6")) for m in scanned["minerals"]], np.uint8)
        present = sorted(np.unique(held).tolist(), key=lambda k: -(held == k).sum())
        legend = key(*((raylith.colors.MINERALS.get(scanned["minerals"][k], "#0a84d6"), "hole" if scanned["minerals"][k] == "pore" else scanned["minerals"][k])
                       for k in present[:5]))
        rows.append(f"<div class=name><h2>{name}</h2><p>{text}</p>{legend}</div>" + "".join(
            f"<img src='{pic(image, f'{rock}{k}')}'>" for k, image in enumerate((s.image("ppl"), grey, paint[held]))))
    plate("scan", "The grey images of a scanner",
          "A scanner (micro-CT) sends X-rays through the rock: heavy minerals come out bright. Raylith computes that grey, and knows the answer. Each image has its own contrast.",
          "<style>.scan{display:grid;grid-template-columns:270px repeat(3,1fr);gap:16px 20px;align-items:center}.scan img{width:100%;display:block;border-radius:6px}"
          ".scan b{font-size:22px;text-align:center}.name p{font-size:19px;line-height:1.35}.key{margin-top:8px}.key span{display:flex;align-items:center;gap:8px;font-size:17px}"
          ".key i{width:15px;height:15px;border-radius:3px;border:1px solid #cdbfc6}</style>"
          f"<div class=scan><span></span><b>Under the microscope</b><b>In the scanner</b><b>The answer</b>{''.join(rows)}</div>", 960)


def series():
    slides = raylith.Rock("mica_schist").cut_series(420, 420, slides=5, gap_um=150, pixel_um=10, seed=7)
    cells = []
    for k, slide in enumerate(slides):
        about = "The first slide" if k == 0 else f"{k * 180} um deeper"
        cells.append(figure(pic(slide.image("xpl", 20), f"series{k}"), about)
                     + figure(pic(classes(slide.mineral_map()), f"series_map{k}"), ""))
    target = WORK / "fragments.png"
    block = raylith.Rock("lithic_sandstone").cut(170, 170, pixel_um=12, seed=2)
    solid_view(block, target, 1280, 760, depth_um=1000, points=200)
    Image.open(target).crop((300, 60, 1000, 720)).save(target)
    body = (f"<h2>Several slides in one block</h2><div class='grid c5' style='gap:14px'>"
            f"{''.join(f'<div>{c}</div>' for c in cells)}</div>"
            f"<div style='display:grid;grid-template-columns:620px 1fr;gap:34px;align-items:center;margin-top:26px'>"
            f"<div class=card style='padding:10px'><img src='{target.as_uri()}'></div><div><h2>Pieces of rock, opened</h2>"
            f"<p>A sandstone holds pieces of older rocks. Each piece shows the grains that it is made of, with their colours and their "
            f"true sizes.</p></div></div>")
    plate("series", "Going down into the rock",
          "Follow a garnet, green on the maps, from one slide to the next: it is the same crystal, with the same number.", body, 1390)


def dataset():
    """Rocks of one simulation with their two answers, then one rock drawn again and again."""
    import yaml
    plan = yaml.safe_load((HERE / "training.yml").read_text(encoding="utf-8"))
    plan.update(cut={"width": 300, "height": 300, "pixel_um": 6}, views=[{"mode": "ppl"}, {"mode": "xpl", "stage_deg": [30]}])

    def samples(name, rocks, count, **more):
        path = WORK / f"{name}.yml"
        path.write_text(yaml.safe_dump({**plan, **more, "rocks": rocks, "count": count}), encoding="utf-8")
        simulation = raylith.Simulation.open(path)
        return [simulation[k] for k in range(count)], sorted(simulation.labels, key=simulation.labels.get)

    rows = []
    names = (("gabbro", "Gabbro"), ("mica_schist", "Mica schist"), ("tholeiitic_basalt", "Basalt"), ("sandstone", "Sandstone"))
    drawn, minerals = samples("rocks", [n for n, _ in names], 4)
    paint = {**{m: "#3a3a3a" for m in minerals}, **raylith.colors.MINERALS}
    for k, sample in enumerate(drawn):
        codes = sample.maps["mineral"]
        seen, pixels = np.unique(codes, return_counts=True)
        best = [minerals[c] for c, n in sorted(zip(seen, pixels), key=lambda i: -i[1])][:5]
        colors = np.array([rgb(paint[m]) for m in minerals], np.uint8)
        legend = key(*((paint[m], "hole" if m == "pore" else m) for m in best))
        views = [sample.images[1], colors[codes], numbers(sample.maps["grain"])]
        rows.append(f"<div class=name><h2>{names[k][1]}</h2>{legend}</div>" + "".join(f"<img src='{pic(v, f'set{k}{n}')}'>" for n, v in enumerate(views)))
    again = "".join(f"<img src='{pic(s.images[1], f'again{k}')}'>" for k, s in enumerate(samples("again", ["gabbro"], 6, vary=0.4)[0]))
    plate("dataset", "Thousands of images, each with its answers",
          "A model learns from pictures whose content is known. Raylith gives both, with nothing to draw by hand.",
          "<style>.set{display:grid;grid-template-columns:230px repeat(3,1fr);gap:14px 18px;align-items:center}.set img,.again img{width:100%;display:block;"
          "border-radius:6px}.set b{font-size:22px;text-align:center}.key{margin-top:4px}.key span{display:flex;align-items:center;gap:8px;font-size:17px}"
          ".key i{width:15px;height:15px;border-radius:3px;border:1px solid #cdbfc6}.again{display:grid;grid-template-columns:repeat(6,1fr);gap:14px;"
          "margin:12px 0 26px}pre{font-size:20px}</style>"
          f"<div class=set><span></span><b>The image</b><b>Which mineral?</b><b>Which grain?</b>{''.join(rows)}</div>"
          "<h2 style='margin-top:34px'>Never twice the same</h2><p class=small>One recipe of gabbro, drawn six times: other grains, other sizes, other shares.</p>"
          f"<div class=again>{again}</div><pre>raylith run <i>training.yml</i> --out <i>dataset</i></pre>", 2050)


def schist(mineral, size_um=600, stretch=(1, 1, 1), fraction=0.3, alignment=0.6, **rest):
    """Crystals of a mineral in a fine rock of quartz and biotite, where metamorphic minerals are met."""
    main = {"mineral": mineral, "fraction": fraction, "habit": "crystal", "size_um": size_um,
            "shape": {"stretch": list(stretch), "size_spread": 0.3, "roughness_um": 5}, "placement": {"alignment": alignment}, **rest}
    return {"name": mineral, "mosaic": {"size_um": 110, "size_spread": 0.5, "suture_um": 8}, "phases": [
        main, {"mineral": "biotite", "fraction": 0.08, "habit": "crystal", "size_um": 130, "placement": {"alignment": 0.7},
               "shape": {"stretch": [1.4, 1.4, 0.45]}}, {"mineral": "quartz", "fraction": "rest"}]}


def eaten(by, edge_um):
    """Olivine on its way to another mineral."""
    return {"name": by, "mosaic": {"size_um": 600, "suture_um": 12}, "phases": [
        {"mineral": "olivine", "fraction": 0.6, "habit": "anhedral", "size_um": 700,
         "alteration": {"replaced": {"by": by, "edge_um": edge_um}}},
        {"mineral": "plagioclase", "fraction": "rest", "composition": 0.6}]}


# Mineral: where it is shown, width of the view in um, how to know it.
CLEAR = {
    "quartz": ("quartzite", 1100, "Clear, without cleavage. Grey to white, darkens in waves when strained."),
    "plagioclase": ("gabbro", 1300, "Clear. Black and white stripes: its twins."),
    "orthoclase": ("granite", 1500, "Clear or clouded by dust. Grey, without stripes."),
    "microcline": ({"name": "m", "mosaic": {"size_um": 500, "suture_um": 14}, "phases": [
        {"mineral": "microcline", "fraction": 0.5, "habit": "anhedral", "size_um": 900}, {"mineral": "quartz", "fraction": "rest"}]},
        650, "Clear. A tartan of two crossed sets of twins."),
    "muscovite": ("mica_schist", 700, "Clear flakes. Very bright colours between crossed polars."),
    "biotite": ("mica_schist", 700, "Brown flakes. The colour changes as the stage turns."),
    "chlorite": (schist("chlorite", 420, (1.4, 1.4, 0.5)), 900, "Pale green flakes. Dull, low colours between crossed polars."),
    "penninite": (schist("penninite", 420, (1.4, 1.4, 0.5)), 900, "A chlorite. Its ink blue is on no colour chart."),
    "olivine": ("gabbro", 1500, "Clear, cracked, without cleavage. Bright colours."),
    "augite": ("gabbro", 1300, "Pale. Two cleavages that cross almost at a right angle."),
    "orthopyroxene": ("charnockite", 1800, "Pale pink to green. Low colours: grey to yellow."),
    "hornblende": (schist("hornblende", 620, (1, 1, 1.5)), 1300, "Green. Two cleavages that make a lozenge."),
    "garnet": ("mica_schist", 2000, "Pink, cracked, stands out. Always black between crossed polars."),
    "staurolite": (schist("staurolite", 700), 1300, "Honey yellow, darker or paler as the stage turns."),
    "andalusite": (schist("andalusite", 700), 1300, "Square crystals, at times with a touch of pink. Low colours."),
    "kyanite": (schist("kyanite", 600, (1.3, 0.6, 1.8)), 1300, "Clear blades that stand out, with marked cleavages."),
    "sillimanite": (schist("sillimanite", 330, (0.6, 0.6, 2.6), 0.35, 0.8), 800, "Clear slender rods, that look square when cut across."),
    "tourmaline": (schist("tourmaline", 420, (0.8, 0.8, 1.7)), 900, "Goes from pale to dark as the stage turns."),
    "epidote": (schist("epidote", 380), 900, "Pale yellow green, stands out. Patchy bright colours."),
    "calcite": ("marble", 1500, "Clear. Crossed cleavages, pale pearly colours."),
    "apatite": (schist("apatite", 240, (1, 1, 1.5), 0.15), 600, "Small clear prisms that stand out. Dark grey."),
    "zircon": ({"name": "z", "mosaic": {"size_um": 400, "suture_um": 10}, "phases": [
        {"mineral": "zircon", "fraction": 0.012, "habit": "crystal", "size_um": 60},
        {"mineral": "biotite", "fraction": "rest"}]}, 330, "Tiny, very bright. Leaves a dark halo in biotite."),
    "lizardite": (eaten("lizardite", 60), 1100, "Pale green serpentine: a net that eats olivine."),
    "antigorite": (schist("antigorite", 420, (1.5, 1.2, 0.35), 0.8, 0.2), 900, "Serpentine in blades, almost colourless. Grey."),
    "iddingsite": (eaten("iddingsite", 70), 1300, "Red-brown rim of an altered olivine."),
    "sphalerite": ({"name": "s", "mosaic": {"size_um": 420, "suture_um": 20}, "phases": [
        {"mineral": "sphalerite", "fraction": 0.45, "habit": "anhedral", "size_um": 600}, {"mineral": "quartz", "fraction": "rest"}]},
        1400, "Yellow to brown. Black between crossed polars."),
}
OPAQUE = {"pyrite": "Pale yellow, often in cubes.", "chalcopyrite": "Deeper yellow.", "bornite": "Pinkish brown.",
          "galena": "Bluish white, very bright.", "tennantite": "Grey, a little blue.",
          "ilmenite": "Grey, a little pink.", "magnetite": "Plain grey."}


def portrait(name, host, width_um, seed=3):
    """The same view of a mineral in its rock, in both lights, around one of its larger whole grains."""
    side, view = 440, 260
    rock = raylith.Rock(host) if isinstance(host, str) else raylith.Rock.from_dict(host)
    pixel = width_um / view
    s = rock.cut(side, side, pixel_um=pixel, seed=seed)
    here = s.mineral_map() == s.minerals.index(name)
    # The window that holds the most of the mineral, but not only that.
    best, place = -1.0, (0, 0)
    for i in range(0, side - view + 1, 20):
        for j in range(0, side - view + 1, 20):
            share = here[i : i + view, j : j + view].mean()
            centre = here[i + view // 3 : i + 2 * view // 3, j + view // 3 : j + 2 * view // 3].mean()
            score = centre - abs(share - 0.45)
            if score > best:
                best, place = score, (i, j)
    i, j = place
    window = (slice(i, i + view), slice(j, j + view))
    # Stage angle where the mineral is brightest between crossed polars.
    dark = s.extinction_map()[window][here[window]]
    dark = np.radians(dark[np.isfinite(dark)])
    angle = max(range(0, 90, 15), key=lambda a: (np.sin(2 * (np.radians(a) - dark)) ** 2).sum())
    # The circle goes where the mineral is alone and widest.
    alone = np.lib.stride_tricks.sliding_window_view(np.pad(here[window].astype(float), 6), (13, 13)).mean((2, 3))
    depth = np.where(here[window], alone + 1e-3 * s.distance_map()[window] / width_um, 0)
    depth[:35], depth[-35:], depth[:, :35], depth[:, -35:] = 0, 0, 0, 0
    y, x = np.unravel_index(depth.argmax(), depth.shape)
    return [pic(s.image(mode, angle)[window], f"min_{name}_{mode}") for mode in ("ppl", "xpl")], 100 * x / view, 100 * y / view


def ores():
    """The opaque minerals together in one polished ore, each marked by a number."""
    phases = [{"mineral": m, "fraction": 0.12, "habit": h, "size_um": z, "shape": {"size_spread": 0.3, "roughness_um": 8}}
              for m, h, z in (("pyrite", "crystal", 620), ("magnetite", "crystal", 520), ("ilmenite", "crystal", 560),
                              ("galena", "anhedral", 620), ("bornite", "anhedral", 700), ("tennantite", "anhedral", 600),
                              ("chalcopyrite", "anhedral", 700))]
    recipe = {"name": "ore", "mosaic": {"size_um": 400, "suture_um": 20},
              "phases": [*phases, {"mineral": "quartz", "fraction": "rest", "inside": {"pits": 0.4}}]}
    s = raylith.Rock.from_dict(recipe).cut(900, 560, pixel_um=4, seed=3)
    marks, near = "", s.distance_map()
    for k, name in enumerate(OPAQUE, 1):
        depth = np.where(s.mineral_map() == s.minerals.index(name), near, 0)
        depth[:30], depth[-30:], depth[:, :30], depth[:, -30:] = 0, 0, 0, 0
        i, j = np.unravel_index(depth.argmax(), depth.shape)
        marks += f"<i class=mark style='left:{100 * j / 900:.1f}%;top:{100 * i / 560:.1f}%'>{k}</i>"
    names = "".join(f"<p><i class=mark>{k}</i><span><b>{n.capitalize()}</b><br>{t}</span></p>" for k, (n, t) in enumerate(OPAQUE.items(), 1))
    style = """<style>.ore{display:grid;grid-template-columns:940px 1fr;gap:30px}.polished{position:relative}
    .polished img{width:100%;border-radius:6px;display:block}.mark{display:inline-flex;flex:none;width:32px;height:32px;border-radius:50%;
    background:#a3195b;color:#fff;font:600 18px Inter;align-items:center;justify-content:center;border:2px solid #fff}
    .polished .mark{position:absolute;transform:translate(-50%,-50%)}
    .names p{display:flex;gap:12px;font-size:18px;line-height:1.3;margin-bottom:23px;color:#5b4550}.names b{color:#2a1420;font-size:21px}</style>"""
    plate("ores", f"{len(OPAQUE)} minerals that stop light",
          "In a thin section they are only black. So the rock is polished and lit from above: one looks at the light that comes back, "
          "and at small differences of colour and brightness.",
          f"{style}<div class=ore><div class=polished><img src='{pic(s.image('rl'), 'ores')}'>{marks}</div><div class=names>{names}</div></div>", 820)


def minerals():
    if {*CLEAR, *OPAQUE} != set(raylith.Catalog().names()):
        raise SystemExit("CLEAR and OPAQUE must name every mineral of the catalogue")
    cells = []
    for name, (host, width_um, text) in CLEAR.items():
        (plain, crossed), x, y = portrait(name, host, width_um, 11 if name == "olivine" else 3)   # olivine is rare in the gabbro
        ring = f"<i class=ring style='left:{x:.1f}%;top:{y:.1f}%'></i>"
        cells.append(f"<div class=mineral><b>{name.capitalize()}</b><div class=pair><div><img src='{plain}'>{ring}</div>"
                     f"<div><img src='{crossed}'>{ring}</div>"
                     f"<span>plain light (LPNA)</span><span>crossed polars (LPA)</span></div><p>{text}</p></div>")
    style = """<style>.set{display:grid;grid-template-columns:repeat(3,1fr);gap:34px 34px}.mineral>b{font-size:25px}
    .pair div{position:relative}.ring{position:absolute;width:30px;height:30px;border-radius:50%;border:4px solid #e0218a;outline:2px solid #fff;transform:translate(-50%,-50%)}
    .pair{display:grid;grid-template-columns:1fr 1fr;gap:3px 6px;margin:6px 0 4px}.pair img{width:100%;border-radius:5px;display:block}
    .pair span{font-size:16px;color:#8a7480}.mineral p{font-size:19px;line-height:1.35;color:#5b4550}</style>"""
    plate("minerals", f"{len(CLEAR)} minerals that light goes through",
          "Each one in a rock, as you would meet it, circled. Twice the same view: in plain light, then between crossed polars, "
          "which give the colours used to tell minerals apart.", f"{style}<div class=set>{''.join(cells)}</div>", 3420)


def results(head, *rows):
    """Small table: what is measured, beside what is true."""
    cell = lambda tag, values: "<tr>" + "".join(f"<{tag}>{v}</{tag}>" for v in values) + "</tr>"
    return ("<style>.res{border-collapse:collapse;width:100%;margin-top:9px;font-size:17px}.res th,.res td{text-align:right;padding:4px 0;"
            "border-top:1px solid #e6dcdc}.res tr>:first-child{text-align:left}.res th{border:0;color:#7a6a72;font-weight:500}"
            ".res td:nth-child(2){color:#2b7bba;font-weight:600}.res td:nth-child(3){color:#a3195b;font-weight:600}</style>"
            f"<table class=res>{cell('th', head)}{''.join(cell('td', r) for r in rows)}</table>")


def measures_what():
    measure = raylith.measure
    blank = np.full((600, 600, 3), 255, np.uint8)
    label = "font-family=Inter font-size=4.6 fill='#2a1420'"

    # A granite with tight grains: those of the photographed one had come apart.
    s = raylith.Rock("granite").replace(damage={"weathering": 0.3, "cracks": 0.05, "crushed_contacts": 0, "open_contacts_um": 0}
                                        ).cut(900, 900, pixel_um=8, seed=4)
    minerals, count = s.mineral_map(), measure.point_count(s, 300)
    rng, step = np.random.default_rng(0), (minerals.size / 300) ** 0.5       # the same points as `point_count`
    y, x = (np.arange(rng.uniform(0, step), 900, step).astype(int) for _ in range(2))
    points = [(u, v, s.minerals[minerals[v, u]]) for v in y for u in x]
    assert sum(name == "quartz" for *_, name in points) == count["counts"]["quartz"]["points"]
    dots = "".join(f"<circle cx={u / 9:.2f} cy={v / 9:.2f} r=1 fill='{raylith.colors.MINERALS[n]}' stroke=white stroke-width=.4 />"
                   for u, v, n in points)
    common = ("quartz", "orthoclase", "plagioclase")
    counted = [(name.capitalize(), f"{100 * c['share']:.0f} ± {100 * c['error']:.0f} %", f"{100 * c['true_share']:.0f} %")
               for name in common for c in [count["counts"][name]]]

    # The rock lies at one point of the triangle, by its shares of three minerals.
    named = measure.rock_name(s)
    parts = np.array([named["shares"][k] for k in ("quartz", "alkali_feldspar", "plagioclase")])
    corners = np.array([[50, 13], [9, 84], [91, 84]])
    at = lambda q, p: np.dot([q, (1 - q) * (1 - p), (1 - q) * p], corners)
    fields = [(0.10, 0.35, "#f3e3d3"), (0.35, 0.65, "#e9b44c"), (0.65, 0.90, "#f3e3d3")]
    areas = "".join("<path d='M" + "L".join("{:.1f} {:.1f}".format(*at(q, p)) for q, p in ((0.2, low), (0.2, high), (0.6, high), (0.6, low)))
                    + f"z' fill='{c}' stroke=white stroke-width=.6 />" for low, high, c in fields)
    here = np.dot(parts / parts.sum(), corners)
    triangle = (f"<path d='M50 13L9 84L91 84z' fill='#faf6f1' stroke='#7a6a72' stroke-width=.6 />{areas}"
                f"<circle cx={here[0]:.1f} cy={here[1]:.1f} r=2.2 fill='#a3195b' stroke=white stroke-width=.8 />"
                f"<g {label} text-anchor=middle><text x=50 y=9>all quartz</text><text x=3 y=91 text-anchor=start>all potassium feldspar</text>"
                f"<text x=97 y=91 text-anchor=end>all plagioclase</text><text x=50 y={here[1] - 5:.1f} font-weight=700>{named['name']}</text></g>")

    # From the side: the slide crosses three equal grains, seldom at their widest.
    grain = "".join(f"<circle cx={cx} cy={cy} r=14 fill='#dfe7f3' stroke='#8fa6c9' stroke-width=.6 />" for cx, cy in ((18, 43), (50, 61), (82, 52)))
    chord = "".join(f"<path d='M{cx - w:.1f} 51.5H{cx + w:.1f}' stroke='#2b7bba' stroke-width=3 />"
                    for cx, cy in ((18, 43), (50, 61), (82, 52)) for w in [(14 ** 2 - (cy - 51.5) ** 2) ** 0.5])
    side = (f"{grain}<rect x=0 y=50 width=100 height=3 fill='#2a1420' opacity=.16 />{chord}"
            "<path d='M82 38V66m-1.6 -2.4l1.6 2.4l1.6 -2.4M80.4 40.4l1.6 -2.4l1.6 2.4' fill=none stroke='#a3195b' stroke-width=.9 />"
            f"<g {label} text-anchor=middle><text x=50 y=16 font-weight=700>Seen from the side</text>"
            "<text x=50 y=24>three grains of one size, cut by the slide</text><text x=50 y=84 fill='#2b7bba'>blue: the width that the slide shows</text>"
            "<text x=50 y=91 fill='#a3195b'>red: the true width</text></g>")
    sizes = s.true_stats()["minerals"]
    widths = [(name.capitalize(), f"{d['seen']:.0f} µm", f"{d['rock']:.0f} µm") for name in common for d in [sizes[name]["diameter_um"]]]

    two = raylith.Rock.from_yaml("""
name: sand of two sizes
mosaic: { size_um: 60, size_spread: 0.4, matrix: true }
phases:
  - { mineral: quartz, fraction: 0.3, habit: rounded, size_um: 600, shape: { size_spread: 0.15 } }
  - { mineral: quartz, fraction: 0.12, habit: rounded, size_um: 160, shape: { size_spread: 0.15 } }
  - { mineral: calcite, fraction: rest }
""").cut(1000, 1000, pixel_um=7, seed=3)
    # The classes that Raylith takes by itself, five each time the size grows tenfold, from 100 um up; then summed in two.
    edges = [100, 158, 251, 398, 631, 1000]
    worked_out, real = ([sum(d["per_mm3"][:2]), sum(d["per_mm3"][2:])] for d in (
        measure.size_distribution(two, "quartz", edges_um=edges, real=r) for r in (False, True)))
    table = two.grains()
    kind = np.zeros(int(two.grain_map().max()) + 1, int)
    kind[table["grain"]] = [(1 if d < 251 else 2) if m == "quartz" else 0 for m, d in zip(table["mineral"], table["diameter_um"])]
    sorted_out = np.array([rgb(c) for c in ("#ebe6e2", "#e9b44c", "#3d6fb6")], np.uint8)[kind[two.grain_map()]]
    both = [(name, f"{worked_out[k]:.{d}f}", f"{real[k]:.{d}f}")
            for k, (name, d) in enumerate((("Small, per mm³", 0), ("Large, per mm³", 1)))]

    sand = raylith.Rock("sandstone").cut(600, 600, pixel_um=5, seed=2)
    holes = measure.pores(sand, depth_um=1500, points=160)
    blue = np.where((sand.structure_map() == 0)[..., None], rgb("#0b84d8"), sand.image("ppl")).astype(np.uint8)

    worn = s.alteration_map() > 0.05
    plain = s.image("ppl").astype(float)
    painted = np.where(worn[..., None], 0.45 * plain + 0.55 * np.array(rgb("#e07b39")), plain).astype(np.uint8)
    inside = measure.inside(s)

    family("measures_what", "What is it made of?",
           "Six measurements. Blue: what you measure on the slide. Red: the truth, which a real rock never tells.", 3, [
        ("How much of each mineral?", "point_count", s.image("xpl", 30), f"Drop {count['points']} points, name the mineral under each, count.",
         key(*((raylith.colors.MINERALS[n], n) for n in common)) + results(("", "counted", "true"), *counted)),
        ("What is this rock called?", "rock_name", blank, "Its shares of three minerals place it in a triangle. Each area has a name.",
         results(("", "", "true share"), *((n, "", f"{100 * v:.0f} %") for n, v in zip(("Quartz", "Potassium feldspar", "Plagioclase"), parts / parts.sum())))),
        ("How large are the grains?", "real_sizes", blank, "Larger than they look: the slide seldom cuts a grain at its widest.",
         results(("Mean width, granite", "seen", "true"), *widths)),
        ("Small grains, or large ones?", "size_distribution", sorted_out, "Here, both. The usual method takes grains for balls, and works out how many the rock holds.",
         key(("#e9b44c", "small"), ("#3d6fb6", "large"), ("#ebe6e2", "cement")) + results(("", "worked out", "true"), *both)),
        ("How much is empty?", "pores", blue, "In the slide the holes look apart. In the rock, most of them join, from side to side.",
         results(("", "slide", "rock"), ("Holes", f"{100 * holes['share']:.0f} %", f"{100 * holes['volume']['share']:.0f} %"),
                 ("Joined in one network", f"{100 * holes['largest']:.0f} %", f"about {100 * holes['volume']['largest']:.0f} %"))),
        ("How worn is it?", "inside", painted, "Share of each mineral that has turned cloudy or brown, in orange here.",
         results(("", "", "truly worn"), *((n.capitalize(), "", f"{100 * inside[n]['altered']:.0f} %") for n in common)))],
        1590, [dots, triangle, side])


def meeting(section, reach=16):
    """Corner of the pixels where three grains meet near the middle, away from others, and the directions of the three contacts."""
    grains = section.grain_map().astype(int)
    around = np.sort(np.stack([grains[:-1, :-1], grains[:-1, 1:], grains[1:, :-1], grains[1:, 1:]]), 0)
    found = np.argwhere((np.diff(around, axis=0) != 0).sum(0) == 2) + 1
    half = len(grains) / 2
    for y, x in found[np.argsort(np.hypot(*(found - half).T))]:
        if np.sort(np.hypot(*(found - (y, x)).T))[1] < 3 * reach:
            continue
        part = grains[y - reach : y + reach, x - reach : x + reach]
        sides = [(k - reach + 1, j - reach + 0.5, part[j, k], part[j, k + 1]) for j, k in np.argwhere(part[:, 1:] != part[:, :-1])]
        sides += [(k - reach + 0.5, j - reach + 1, part[j, k], part[j + 1, k]) for j, k in np.argwhere(part[1:] != part[:-1])]
        contacts = {}
        for u, v, a, b in sides:
            if 0 < np.hypot(u, v) <= reach:
                contacts.setdefault((min(a, b), max(a, b)), []).append((u, v))
        if len(contacts) == 3 and min(map(len, contacts.values())) > reach / 2:
            return y, x, np.sort([np.degrees(np.arctan2(*np.sum(c, 0)[::-1])) % 360 for c in contacts.values()])
    raise ValueError("no clear meeting of three grains")


def pointing(section, x, y, radius, dot):
    """Drawing: one dot for the optic axis of each quartz crystal, 150 at most, seen from above."""
    table, axis = section.grains(), section.optic_axis_map().reshape(-1, 2)
    ids, first = np.unique(section.grain_map(), return_index=True)
    whole = np.isin(ids, table["grain"][(table["mineral"] == "quartz") & (table["area_px"] > 60)])
    way, dip = np.radians(axis[np.random.default_rng(1).permutation(first[whole])[:150]]).T
    far = radius * np.sqrt(2) * np.sin((np.pi / 2 - dip) / 2)                 # equal areas, lower half
    return (f"<circle cx={x} cy={y} r={radius} fill='#f6f1ec' stroke='#7a6a72' stroke-width=.5 />"
            + "".join(f"<circle cx={x + r * np.cos(w):.1f} cy={y + r * np.sin(w):.1f} r={dot} fill='#2b7bba' opacity=.75 />"
                      for r, w in zip(far, way) if np.isfinite(r)))


def measures_how():
    measure = raylith.measure
    label = "font-family=Inter font-size=4.6 fill='#2a1420'"

    rim = raylith.Rock.from_yaml("""
name: pyroxene changed at its edge
mosaic: { size_um: 420, size_spread: 0.4 }
phases:
  - { mineral: augite, fraction: 0.22, habit: anhedral, size_um: 800, alteration: { replaced: { by: hornblende, edge_um: 70 } } }
  - { mineral: plagioclase, fraction: rest }
""").cut(500, 500, pixel_um=8, seed=3)
    touch = measure.contacts(rim)
    chance = [(f"{a.capitalize()} and {b}", f"{c['ratio']:.1f} ± {2 * c['error']:.1f}" if c["ratio"] >= 0.1 else "under 0.1", "1") for a, b in (
        ("augite", "hornblende"), ("augite", "plagioclase")) for c in [touch[a][b]]]

    marble = raylith.Rock("marble").cut(1100, 1100, pixel_um=3.5, seed=2)
    angles = measure.junctions(marble, reach_um=48)
    y, x, ways = meeting(marble)
    corner = marble.image("xpl", 25)[y - 40 : y + 40, x - 40 : x + 40].repeat(8, 0).repeat(8, 1)
    lines = "".join(f"<path d='M50 50l{20 * np.cos(np.radians(w)):.1f} {20 * np.sin(np.radians(w)):.1f}' stroke='{c}' stroke-width={s} />"
                    for c, s in (("#fff", 2.4), ("#e0004d", 1.2)) for w in ways)
    for start, wide in zip(ways, np.diff([*ways, ways[0] + 360])):
        u, v = (50 + 30 * f(np.radians(start + wide / 2)) for f in (np.cos, np.sin))
        lines += (f"<rect x={u - 9:.1f} y={v - 4.6:.1f} width=18 height=8.6 rx=2 fill=white /><text x={u:.1f} y={v + 1.9:.1f} text-anchor=middle "
                  f"{label.replace('4.6', '6')} font-weight=700>{wide:.0f}°</text>")
    spread = [("Smallest", *(f"{angles[k]['d10']:.0f}°" for k in ("angle_deg", "balance_deg"))),
              ("Largest", *(f"{angles[k]['d90']:.0f}°" for k in ("angle_deg", "balance_deg")))]

    halves, shapes = [], []
    for name, habit in (("Worn round", "rounded"), ("Fresh, angular", "crystal")):
        sand = raylith.Rock.from_yaml("name: sand\nmosaic: { size_um: 90, size_spread: 0.4, matrix: true }\nphases:\n  - { mineral: quartz, "
                                      f"fraction: 0.35, habit: {habit}, size_um: 420, shape: {{ size_spread: 0.2 }} }}\n"
                                      "  - { mineral: calcite, fraction: rest }\n").cut(600, 600, pixel_um=6, seed=3)
        quartz = sand.mineral_map() == sand.minerals.index("quartz")
        halves.append(np.where(quartz[..., None], rgb("#3d6fb6"), rgb("#ebe6e2")).astype(np.uint8)[:, 150:446])
        shapes.append((name, f"{measure.roundness(sand)['all']['roundness']['mean']:.2f}", "1"))
    halves.insert(1, np.full((600, 8, 3), 255, np.uint8))

    broken = raylith.Rock("quartzite").replace(damage={"cracks": 0.7}).cut(420, 420, pixel_um=4, seed=6)
    found = measure.cracks(broken, least_um=40)
    number, grains = broken.fracture_map().astype(int), broken.grain_map()
    kinds = {"inside": "#2b7bba", "through": "#e0004d", "along": "#e9b44c"}
    shown = (0.4 * broken.image("ppl") + 0.6 * 250).astype(np.uint8)
    shown[broken.boundary_map()] = 185
    drawn = dict.fromkeys(kinds, 0)
    for k in range(1, number.max() + 1):
        at = number == k                                                     # sorted as `measure.cracks` does
        if max(broken._fractures()[1][k - 1], at.sum() ** 0.5 * 4) < 40:
            continue
        held = np.unique(grains[at], return_counts=True)[1]
        kind = ("along" if (broken.distance_map()[at] <= 6).mean() >= 0.5 else "through" if (held >= 0.1 * at.sum()).sum() > 1 else "inside")
        drawn[kind] += 1
        shown[at] = rgb(kinds[kind])
    assert all(drawn[k] == found[k]["cracks"] for k in kinds), (drawn, found)

    dots, lined = "", []
    for k, (rock, title) in enumerate((("quartzite", "quartzite"), ("quartz_mylonite", "sheared quartz"))):
        s = raylith.Rock(rock).cut(700, 700, pixel_um=5, seed=2)
        dots += (pointing(s, 26 + 48 * k, 50, 22, 0.9)
                 + f"<text x={26 + 48 * k} y=22 text-anchor=middle {label} font-weight=700>{title}</text>")
        lined.append((title.capitalize(), f"{measure.lattice(s)['quartz']['m_index']:.2f}", "0"))
    dots += (f"<text x=50 y=84 text-anchor=middle {label}>each dot: where one crystal points</text>")

    split = raylith.Rock.from_yaml("""
name: quartz in pieces
mosaic: { size_um: 330, size_spread: 0.4 }
phases: [{ mineral: quartz, fraction: rest, placement: { domain_um: 900 } }]
""").cut(420, 420, pixel_um=8, seed=3)
    alike, turn = measure.misorientation(split, "quartz")["quartz"], split.misorientation_map()
    thick = [np.asarray(Image.fromarray(m).convert("L").filter(ImageFilter.MaxFilter(3))) > 0 for m in (np.nan_to_num(turn, nan=-1) >= 15,
                                                                                                        np.nan_to_num(turn, nan=99) < 15)]
    pieces = split.image("xpl", 20).copy()
    for mask, color in zip(thick, ("#2a1420", "#e0004d")):
        pieces[mask] = rgb(color)
    pairs = np.array(alike["pairs_share"])[:3].sum()

    family("measures_how", "How is it put together?",
           "Six more measurements. Blue: what the slide gives. Red: what to compare it with.", 3, [
        ("Who touches whom?", "contacts", raylith.color_map(rim, "mineral", legend=False, colors={"plagioclase": "#e3dbd4"}),
         "Hornblende grew around the augite. So augite hardly ever touches the plagioclase.",
         key(("#e3dbd4", "plagioclase"), *((raylith.colors.MINERALS[n], n) for n in ("hornblende", "augite"))) + results(("Contact", "seen", "by&nbsp;chance"), *chance)),
        ("How do three grains meet?", "junctions", corner, "In a rock that had time to settle, angles come near 120°. This marble did not finish.",
         results(("8 angles in 10", "this marble", "settled rock"), *spread)),
        ("Round grains, or angular?", "roundness", np.concatenate(halves, 1), "Water and wind wear the corners of sand: round grains often travelled far.",
         results(("Roundness", "measured", "perfect disc"), *shapes)),
        ("Where did it crack?", "cracks", shown, "Each crack is followed and sorted. Those shorter than 40 µm are left out.",
         results(("", "cracks", ""), *((f"<span style='color:{kinds[k]}'>■</span> {n}", found[k]["cracks"], "") for k, n in (
             ("inside", "inside one grain"), ("through", "through several"), ("along", "between grains"))))),
        ("Are the crystals lined up?", "lattice", np.full((600, 600, 3), 255, np.uint8), "The eye cannot tell. 0: they point everywhere. 1: all the same way.",
         results(("Lined up (M-index)", "measured", "everywhere"), *lined)),
        ("Are two neighbours alike?", "misorientation", pieces, "In red, contacts between crystals turned by less than 15°: pieces of one former grain.",
         results(("Turned by less than 15°", "neighbours", "any two"), ("Quartz", f"{100 * alike['low_share']:.0f} %", f"{100 * pairs:.0f} %")))],
        1560, ["", lines, "", "", dots])


def blue_resin():
    clear = cut("sandstone", 500, 3, 1)
    blue = raylith.Rock("sandstone").replace(settings={"mount": {"absorption_per_mm": [2, 12, 60]}}).cut(500, 500, pixel_um=3, seed=1)
    holes = 100 * clear.stats()["pores"]
    shots = (("Clear resin", clear, "Holes and grains look the same."),
             ("Blue resin", blue, f"The holes stand out: {holes:.0f} % of this rock."))
    plate("blue_resin", "Where are the holes?", "The same slice of sandstone. Before cutting it, the laboratory fills its holes with resin.",
          f"<div class='grid c2'>{''.join(figure(pic(s.image('ppl'), f'resin{k}'), head, text) for k, (head, s, text) in enumerate(shots))}</div>", 910)


def turning():
    """One slide turned between the polarizers, with one crystal outlined."""
    s = raylith.Rock("gabbro").cut(800, 800, pixel_um=8, seed=7)
    part = np.s_[170:570, 400:800]
    grains = s.grain_map()
    chosen = grains == grains[380, 640]
    grown = np.asarray(Image.fromarray(chosen).convert("L").filter(ImageFilter.MaxFilter(7))) > 0
    line = (grown & ~chosen)[part]
    cells = []
    for angle, text in ((0, "The outlined crystal is blue."), (45, "Still blue."), (70, "It goes black."), (90, "Light comes back.")):
        view = s.image("xpl", angle)[part].copy()
        view[line] = rgb("#e0004d")
        cells.append(figure(pic(view, f"turn{angle}"), f"Turned by {angle}°", text))
    plate("turning", "Turn the slide: crystals go dark, then bright",
          "The same place between two crossed polarizers. Each crystal goes black at its own angle, four times in a full turn.",
          f"<div class='grid c4'>{''.join(cells)}</div>", 600)


def lined_up():
    """The same grains, their crystals turned at random and then lined up."""
    oriented = raylith.Rock("quartz_mylonite").to_dict()
    random = {**oriented, "phases": [{k: v for k, v in p.items() if k != "lattice"} for p in oriented["phases"]]}
    cells = []
    for name, rock, text in (("Pointing everywhere", random, "The dots are spread over the disc."),
                             ("Many point the same way", oriented, "The dots gather, as in a rock that was sheared.")):
        s = raylith.Rock.from_dict(rock).cut(700, 700, pixel_um=2.2, seed=7)
        found = raylith.measure.lattice(s)["quartz"]
        cells.append(f"<div class=card><h2>{name}</h2><div style='display:grid;grid-template-columns:1fr 1fr;gap:18px;margin:10px 0 12px'>"
                     f"<img src='{pic(s.image('xpl', 45), 'lined' + name[-3:])}'><svg viewBox='0 0 100 100'>{pointing(s, 50, 50, 48, 1.5)}</svg></div>"
                     f"<p class=small>{text}</p><p class=small>Lined up, from 0 to 1: <b style='color:#2b7bba'>{found['m_index']:.2f}</b> "
                     f"<span style='font-size:15px'>(M-index; J-index {found['j_index']:.1f})</span></p></div>")
    plate("lined_up", "Do the crystals point the same way?",
          "The same grains of quartz twice. By eye, it is hard to tell. On each disc, one dot shows where one crystal points.",
          f"<div class='grid c2'>{''.join(cells)}</div>", 690)


def fingerprint():
    """Interference figures of four minerals, ideal and as a camera takes them."""
    catalog, cells = raylith.Catalog(), []
    for k, (mineral, turn, stage_deg, text, experts) in enumerate((
            ("quartz", (0, 0, 0), 0, "A cross: one special direction.", "uniaxial, positive"),
            ("calcite", (0, 0, 0), 0, "A cross and many rings: it splits light far more than quartz.", "uniaxial, negative"),
            ("muscovite", (0, 90, 90), 45, "Two curves: two special directions, close together.", "biaxial, negative, 2V 38°"),
            ("olivine", (0, 45, 90), 45, "One straight bar: two directions so far apart that only one is in view.", "biaxial, positive, 2V 87°"))):
        views = [catalog.interference_figure(mineral, turn, stage_deg, size_px=400, camera=camera)
                 for camera in (None, raylith.Camera(noise=0.03, blur_um=3, seed=k))]
        cells.append("<figure>" + "".join(f"<img src='{pic(v, f'finger{k}{n}')}' style='border-radius:50%;margin-bottom:14px'>" for n, v in enumerate(views))
                     + f"<figcaption><b>{mineral.capitalize()}</b>{text}<br><span style='font-size:15px'>{experts}</span></figcaption></figure>")
    side = "".join(f"<div style='height:283px;margin-bottom:14px;display:flex;align-items:center'><b>{n}</b></div>" for n in ("Perfect", "As a camera<br>takes it"))
    plate("fingerprint", "The fingerprint of a crystal",
          "Here the microscope no longer shows the rock, but one crystal crossed by light in many directions at once. "
          "Minerals that look alike can be told apart by their figure.",
          f"<div style='display:grid;grid-template-columns:120px repeat(4,1fr);gap:20px'><div>{side}</div>{''.join(cells)}</div>", 960)


def stage():
    """Turning stage, as a moving picture."""
    s = cut("mica_schist", 340, 3.6, 7)
    camera = raylith.Camera(noise=0)
    frames = []
    for angle in range(0, 180, 6):
        both = [s.image(m, angle, camera=camera) for m in ("ppl", "xpl")]
        frames.append(Image.fromarray(np.concatenate([both[0], np.full((340, 8, 3), 255, np.uint8), both[1]], 1)))
    frames[0].save(OUT / "stage.webp", save_all=True, append_images=frames[1:], duration=110, loop=0, quality=72, method=6)


def dive():
    """Going down through a schist: under the microscope, its minerals, and in a scanner."""
    s = cut("mica_schist", 280, 6, 7)
    films = []
    for mode, more in (("xpl", {"stage_deg": 20, "camera": raylith.Camera(noise=0)}), ("mineral", {}), ("scan", {"noise": 0.02})):
        path = WORK / f"dive_{mode}.png"
        raylith.save_dive(path, s, mode, length_um=280, step_um=10, back=False, **more)
        with Image.open(path) as film:
            frames = []
            for k in range(film.n_frames):
                film.seek(k)
                frames.append(np.asarray(film.convert("RGB")))
        films.append(frames)
    gap = np.full((280, 8, 3), 255, np.uint8)
    frames = [Image.fromarray(np.concatenate([a, gap, b, gap, c], 1)) for a, b, c in zip(*films)]
    frames += frames[-2:0:-1]
    frames[0].save(OUT / "dive.webp", save_all=True, append_images=frames[1:], duration=110, loop=0, quality=40, method=4)


PLATES = {f.__name__: f for f in (hero, need, story, first_steps, architecture, light, modes, recipe, effects, instrument, maps_what, maps_edges, maps_light, maps_inside, details_crystal, details_rock, crosses, aperture, solid, saw, directions, dive, scanner, scan, series, nature, dataset, measures_what, measures_how, lined_up, fingerprint, blue_resin, turning, minerals, ores, stage)}

if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for chosen in sys.argv[1:] or PLATES:
        PLATES[chosen]()
        print(chosen, flush=True)
    shutil.rmtree(WORK)
