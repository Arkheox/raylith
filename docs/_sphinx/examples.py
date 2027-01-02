"""The examples of the pages, run for real by the build: what a page shows is what Raylith answered.

An answer is kept in `docs/_results/`, under a name drawn from the example and from the version of Raylith: it is only made
again when one of them changes. An example that fails stops the build.
"""
import contextlib
import hashlib
import inspect
import io
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import engine
import pictures
import raylith
from docutils import nodes
from docutils.parsers.rst import directives
from PIL import Image
from sphinx.util.docutils import SphinxDirective, SphinxRole
from sphinx.writers.html5 import HTML5Translator
from words import WORDS

RESULTS = Path(__file__).parents[1] / "_results"
PLACE = {**os.environ, "PATH": f"{Path(sys.executable).parent}{os.pathsep}{os.environ['PATH']}"}  # the command `raylith` of this Python
NAMES = {"python": "Python", "sh": "Terminal", "yaml": "YAML"}


def kept(make, *what):
    """What `make` returned the last time for the same example, or its answer now. `make` receives the start of the names of its images."""
    name = hashlib.sha256(json.dumps([raylith.__version__, *what], sort_keys=True).encode()).hexdigest()[:12]
    path = RESULTS / f"{name}.json"
    with (RESULTS.parent / "_build/used.txt").open("a") as used:
        used.write(f"{name}\n")
    if not path.exists():
        RESULTS.mkdir(exist_ok=True)
        path.write_text(json.dumps(make(name), ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return json.loads(path.read_text(encoding="utf-8"))


@contextlib.contextmanager
def folder(files):
    """An empty folder that holds the files of the page."""
    back = os.getcwd()
    with tempfile.TemporaryDirectory() as place:
        os.chdir(place)
        try:
            for name, text in files.items():
                Path(name).write_text(text, encoding="utf-8")
            yield
        finally:
            os.chdir(back)


def told(text, language, key=""):
    """A limit as the engine says it, in the language of the page: the sentence stays out, only the values are kept."""
    w = WORDS[language]["limits"]
    for pattern, shown in w.items():
        found = re.search(pattern, text)
        if found:
            return found.expand(shown) if "\\" in shown else shown
    names = re.findall(r"'([^']+)'", text.split("must be", 1)[-1])
    return ", ".join(f"`{n}`" for n in names) if names else w["^$"]


def flow(value):
    """A value on one line, as in the files of Raylith."""
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{k}: {flow(v)}" for k, v in value.items()) + " }"
    if isinstance(value, (list, tuple)):
        return "[" + ", ".join(flow(v) for v in value) + "]"
    return "null" if value is None else str(value).lower() if isinstance(value, bool) else f"{value:g}" if isinstance(value, float) else str(value)


def written(recipe):
    """A recipe as one writes it: a line for each part, and one for each mineral."""
    return "".join(f"{k}:\n" + "".join(f"- {flow(p)}\n" for p in v) if k == "phases" else f"{k}: {flow(v)}\n" for k, v in recipe.items())


class Example(SphinxDirective):
    has_content = True
    optional_arguments, final_argument_whitespace = 1, True

    @property
    def words(self):
        return WORDS[self.config.language]

    @property
    def files(self):
        return self.env.temp_data.setdefault("raylith files", {})

    @property
    def code(self):
        return "\n".join(self.content) + "\n"

    def box(self, text, name=None, mark=None, fold=False):
        return nodes.literal_block(text, text, name_shown=name, mark=mark, fold=fold)

    def shots(self, pictures):
        """Images side by side: (file of the results, words below)."""
        pictures = [nodes.figure("", nodes.image(uri=f"/../_results/{file}", alt="".join(w.astext() for w in words)), nodes.caption("", "", *words)) for file, words in pictures]
        return nodes.container("", *pictures, classes=["shots", f"n{len(pictures)}"])

    def text(self, written):
        return nodes.paragraph("", "", *self.parse_inline(written)[0])


class File(Example):
    """A file that the reader copies, and that the next examples of the page use. `:mark:` is the line to look at."""
    option_spec = {"mark": directives.unchanged}

    def run(self):
        self.files[self.arguments[0]] = self.code
        mark = self.options.get("mark")
        if mark:
            self.env.temp_data["raylith mark"] = (self.arguments[0], next(l for l in self.content if mark in l))
        return [self.box(self.code, self.arguments[0], mark)]


class Run(Example):
    """A program in Python, what it prints, and the images that it saves: `:images:` holds `file.png = caption`, parted by `;`.
    With `:follows:`, it goes on from the program above."""
    option_spec = {"images": directives.unchanged, "follows": directives.flag}

    def program(self):
        return (self.env.temp_data.get("raylith program", "") if "follows" in self.options else "") + self.code

    def run(self):
        program, shown = self.program(), dict(one.split("=", 1) for one in self.options.get("images", "").split(";") if one.strip())
        before = len(program) - len(self.code)

        def make(start):
            said, made = io.StringIO(), []
            with folder(self.files):
                space = {}
                with contextlib.redirect_stdout(io.StringIO()):
                    exec(program[:before], space)
                with contextlib.redirect_stdout(said):
                    exec(program[before:], space)
                for k, file in enumerate(shown):
                    with Image.open(file.strip()) as image:
                        image.convert("RGB").save(RESULTS / f"{start}-{k}.webp", quality=82, method=6)
                    made.append(f"{start}-{k}.webp")
            return {"said": said.getvalue(), "images": made}
        got = kept(make, "run", self.files, program, list(shown))
        self.env.temp_data["raylith program"] = program
        out = [self.box(self.code, "Python"), *([self.box(got["said"], self.words["prints"], fold=True)] if got["said"] else [])]
        if shown:
            out.append(self.shots((file, self.text(words.strip()).children) for file, words in zip(got["images"], shown.values())))
        return out


class Raises(Run):
    """A mistake, after the program above, and the sentence by which Raylith refuses it."""

    def run(self):
        before = self.env.temp_data.get("raylith program", "")

        def make(_):
            space = {}
            with folder(self.files), contextlib.redirect_stdout(io.StringIO()):
                exec(before, space)
                try:
                    exec(self.code, space)
                except raylith.RaylithError as error:
                    return str(error)
            raise ValueError("this example was meant to fail")
        return [self.box(self.code), self.box(kept(make, "raises", self.files, before, self.code), self.words["says"], fold=True)]


class Terminal(Example):
    """A command, run as it is written. `:made:` gives the words that come before the files it writes; `:listing:` shows in a box
    those whose name holds this word, and those of the folder itself; `:prints:` shows what it answers."""
    option_spec = {"made": directives.unchanged, "listing": directives.unchanged, "prints": directives.flag}

    def run(self):
        def make(_):
            with folder(self.files):
                subprocess.run(self.code, shell=True, check=True, capture_output=True, env=PLACE)
                return sorted(p.as_posix() for p in Path().rglob("*") if p.is_file() and p.as_posix() not in self.files)
        made = kept(make, "terminal", self.files, self.code) if "prints" not in self.options else []
        self.env.temp_data["raylith command"] = (dict(self.files), self.code)
        out = [self.box(self.code, "Terminal")]
        if "prints" in self.options:
            def says(_):
                with folder(self.files):
                    done = subprocess.run(self.code, shell=True, capture_output=True, text=True, env=PLACE)
                    return done.stdout + done.stderr
            out.append(self.box(kept(says, "printed", self.files, self.code), self.words["prints"]))
        if "made" in self.options:
            out.append(nodes.paragraph("", "", nodes.strong("", self.options["made"]), *(nodes.literal("", f) for f in made), classes=["files"]))
        if "listing" in self.options:
            out.append(self.box("\n".join(f for f in made if self.options["listing"] in f or f.count("/") == 1) + "\n", self.words["writes"]))
        return out


class Compare(Example):
    """The marked line of the file above with several values, in both lights."""
    option_spec = {"values": directives.unchanged_required, "seed": int, "pixel_um": float, "stage_deg": float}

    def run(self):
        key, values = self.arguments[0], self.options["values"].split()
        name, line = self.env.temp_data["raylith mark"]
        view = {"pixel_um": self.options.get("pixel_um", 6.0), "seed": self.options.get("seed", 2)}
        pictures = []
        for mode in ("ppl", "xpl"):
            for value in values:
                recipe = self.files[name].replace(line, re.sub(rf"\b{key}: [^,}}\s]+", f"{key}: {value}", line))

                def make(start):
                    image = raylith.Rock.from_yaml(recipe).cut(480, 360, **view).image(mode, self.options.get("stage_deg", 20))
                    Image.fromarray(image).save(RESULTS / f"{start}.webp", quality=82, method=6)
                    return f"{start}.webp"
                file = kept(make, "image", recipe, mode, view, self.options.get("stage_deg", 20))
                pictures.append((file, [nodes.literal("", f"{key}: {value}"), nodes.Text(f", {self.words[mode]}")]))
        return [self.shots(pictures)]


class Images(Example):
    """Images that the command above has written, each as `file = caption`. The command is run again for them."""

    def run(self):
        shown = dict(line.split("=", 1) for line in self.content)
        files, command = self.env.temp_data["raylith command"]

        def make(start):
            made = []
            with folder(files):
                subprocess.run(command, shell=True, check=True, capture_output=True, env=PLACE)
                for k, file in enumerate(shown):
                    with Image.open(file.strip()) as image:
                        image.convert("RGB").resize((640, 640 * image.height // image.width), Image.LANCZOS).save(RESULTS / f"{start}-{k}.webp", quality=82, method=6)
                    made.append(f"{start}-{k}.webp")
            return made
        got = kept(make, "images", files, command, list(shown))
        return [self.shots((file, self.text(words.strip()).children) for file, words in zip(got, shown.values()))]


class Refused(Example):
    """A mistake in the marked line of the file above, and the sentence by which Raylith refuses it. With the name of a file,
    the mistake is written `word -> wrong word`, and the line that holds it is shown."""

    def run(self):
        if self.arguments:
            name, (word, wrong) = self.arguments[0], self.content[0].split(" -> ")
            line = next(l for l in self.files[name].splitlines() if word in l)
            self.content = [line.replace(word, wrong)]
        else:
            name, line = self.env.temp_data["raylith mark"]
        recipe = self.files[name].replace(line, self.code.rstrip("\n"))

        def make(_):
            try:
                raylith.Rock.from_yaml(recipe).cut(20, 20, pixel_um=20)
            except raylith.RaylithError as told:
                return str(told)
            raise ValueError("this example was meant to fail")
        return [self.box(self.code), self.box(kept(make, "refused", recipe), self.words["says"], fold=True)]


class Key(Example):
    """The card of a key. Type, default, limits and need come from the engine; the rest is written in the page.
    `:without:` says what Raylith does without the key, when the engine gives no default."""
    option_spec = {**dict.fromkeys(("unit", "allowed", "where", "studio", "without"), directives.unchanged)}
    kind = "rock"

    def card(self, key):
        w, k = self.words, engine.keys(self.kind)[key]
        last = key.split(".")[-1]
        unit = self.options.get("unit") or next((u for end, u in {"_um": "µm", "_deg": "°", "_nm": "nm", "_kev": "keV"}.items() if last.endswith(end)), None)
        allowed = self.options.get("allowed") or self.limits(key, k)
        default = k["default"]
        if default in (None, "") and not k["required"] and "without" not in self.options:
            raise ValueError(f"`{key}` has no default: `:without:` must say what Raylith does without it")
        facts = {"type": ", ".join(w["types"].get(t, t) for t in k["types"]) or None, "unit": unit, "default": self.options.get("without") if default in (None, "") else f"`{flow(default)}`",
                 "allowed": allowed, "required": w["yes"] if k["required"] else None, "where": self.options.get("where"), "studio": self.options.get("studio")}
        return nodes.definition_list("", *(nodes.definition_list_item("", nodes.term("", w[name]), nodes.definition("", self.text(said))) for name, said in facts.items() if said), classes=["facts"])

    def limits(self, key, k):
        if self.kind == "rock" and key in engine.rocks()[1] and "rock" in engine.rocks()[1][key] and k["types"] != ["string"] or k["types"] == ["boolean"]:
            if "object" in k["types"] and "number" not in k["types"]:
                return None
            return told(kept(lambda _: engine.limits(key), "limits", key) if k["types"] != ["boolean"] else "true or false", self.config.language)
        if k["min"] is not None:
            return told(f"between {k['min']:g} and {k['max']:g}" if k["max"] is not None else f"must be {k['min']:g} or more", self.config.language)
        return ", ".join(f"`{c}`" for c in k["choices"] if c != "") or None

    def run(self):
        return [self.card(self.arguments[0])]


class Setting(Key):
    """A key in full: what it does, its card, the small rock that shows it and the images, from `examples/guide.yml`.
    The text comes from there too, in English; in another language, it is written here."""

    def run(self):
        key = self.arguments[0]
        book, items = engine.rocks()
        item, english = items[key], self.config.language == "en"
        if english == bool(self.content):
            raise ValueError(f"`{key}`: " + ("the English text belongs to examples/guide.yml" if english else "its text is missing"))
        kind, _, name = key.partition(".")
        place = f"views.{name}" if kind == "view" else {"cut.seed": "seed"}.get(key, key)
        self.kind = "simulation" if kind in ("cut", "view") else "rock"
        out = [*(self.parse_text_to_nodes(item["text"]) if english else self.parse_content_to_nodes()), self.card(place)]
        if "rock" not in item:
            return out
        shown, pictures = list(engine.guide.cases(book, item)), []
        last = key.split(".")[-1]
        for value, case in shown:
            def make(start):
                Image.fromarray(engine.guide.picture(case)).save(RESULTS / f"{start}.webp", quality=76, method=6)
                return f"{start}.webp"
            pictures.append((kept(make, "setting", case, engine.guide.SIDE), [nodes.literal("", f"{last}: {value}")]))
        case = shown[len(shown) // 2][1]
        if self.kind == "rock":
            text, top = written(case["recipe"]), item.get("change", item["set"]).split(".")[0]
            mark = next(l for l in text[text.index(f"{top}:"):].splitlines() if l.startswith("- ") or top != "phases")
            out.append(self.box(text, "my_rock.yml", mark))
        light = self.words["rl" if case["view"]["mode"] == "rl" else case["view"]["mode"]]
        cut = "" if last in ("mode", "pixel_um") else f"{light}, {self.words['field']} {engine.guide.SIDE * case['cut']['pixel_um'] / 1000:.1f} mm"
        out.append(self.shots(pictures))
        if cut:
            out.append(nodes.paragraph("", cut.replace(".", ",") if self.config.language == "fr" else cut, classes=["light"]))
        return out


def pages_of(folder, srcdir):
    """Where each name has its page: the headings written between accents, in the files of a folder."""
    return {name: f"{folder}/{path.stem}" + (f"#{nodes.make_id(name)}" if level == "##" else "")
            for path in sorted(Path(srcdir, folder).glob("*.md")) for level, name in re.findall(r"^(##?) `([^`]+)`", path.read_text(encoding="utf-8"), re.M)}


class Keys(Example):
    """The table of all the keys, each with a link to its page."""
    option_spec = dict.fromkeys(("kind", "without", "order"), directives.unchanged)

    def run(self):
        kind, w, out = self.options.get("kind", "rock"), self.words, []
        known, groups = pages_of(self.env.docname.split("/")[0], self.env.srcdir), {}
        for key, k in engine.keys(kind).items():
            group = key.split(".")[0]
            if group not in self.options.get("without", "").split() or key == group:
                groups.setdefault(group if "object" in k["types"] and "." not in key or "." in key or "array" in k["types"] else "", []).append((key, k))
        order = self.options.get("order", "").split()
        for group, found in sorted(groups.items(), key=lambda g: order.index(g[0]) if g[0] in order else -1 if not g[0] else len(order)):
            title = [nodes.Text(w["in"] + " "), nodes.literal("", group)] if group else [nodes.Text(w["whole"])]
            rows = []
            for key, k in found:
                link = nodes.literal("", key) if key not in known else nodes.reference("", "", nodes.literal("", key), internal=True, refuri=known[key].split("/", 1)[1])
                default = flow(k["default"]) if k["default"] is not None and not isinstance(k["default"], dict) else None
                rows.append([link, nodes.Text(", ".join(w["types"].get(t, t) for t in k["types"])), nodes.literal("", default) if default not in (None, "") else nodes.Text("—")])
            out.append(nodes.section("", nodes.title("", "", *title), self.table([w["key"], w["type"], w["default"]], rows), ids=[f"keys-{group or 'top'}"]))
        return out

    def table(self, head, rows):
        group = nodes.tgroup("", *(nodes.colspec(colwidth=1) for _ in head), cols=len(head))
        line = lambda cells: nodes.row("", *(nodes.entry("", nodes.paragraph("", "", c if isinstance(c, nodes.Node) else nodes.Text(c))) for c in cells))
        group += nodes.thead("", line(head))
        group += nodes.tbody("", *(line(r) for r in rows))
        return nodes.table("", group, classes=["colwidths-auto", "keys", *(["long"] if len(head) > 3 else [])])  # no style inside the page: the site forbids it


class Settings(Keys):
    """A group of settings of the engine: each with its default, its limits and its meaning. The meanings come from
    `catalog/settings.yml`, in English; in another language, from `settings.yml` beside the pages."""

    def run(self):
        book, w, language = engine.settings(), self.words, self.config.language
        other = {} if language == "en" else engine.yaml_of(Path(self.env.srcdir, "yaml/settings.yml"))
        out = []
        for group, holds in book.items():
            words = lambda name, text: text if language == "en" else other[f"{group}.{name}" if name else group]
            rows = []
            for name, k in holds["settings"].items():
                limit = ", ".join(f"`{c}`" for c in k["choices"]) if k.get("choices") else told(
                    f"between {k['min']:g} and {k['max']:g}" if k.get("min") is not None and k.get("max") is not None else f"must be {k['min']:g} or more" if k.get("min") is not None else "", language)
                rows.append([nodes.literal("", name), nodes.literal("", flow(k["value"])), self.text(limit), self.text(words(name, k["about"]))])
            out.append(nodes.section("", nodes.title("", "", nodes.literal("", group)), self.text(words("", holds["about"])), self.table([w["key"], w["default"], w["allowed"], w["what"]], rows), ids=[f"group-{group}"]))
        return out


class Manifest(Keys):
    """Every key of a simulation file, part by part: default, accepted values and meaning. The meanings come from the engine, in
    English; those that it lacks, and the other languages, from `simulation.yml` beside the pages. A measure leads to its function."""

    def run(self):
        w, language, out, groups = self.words, self.config.language, [], {}
        said = engine.yaml_of(Path(self.env.srcdir, "yaml/simulation.yml"))
        known = pages_of("yaml", self.env.srcdir) | {f"output.measures.{n.split('.')[1]}": f"../{at}" for n, at in pages_of("python", self.env.srcdir).items() if n.startswith("measure.")}
        for key, k in engine.keys("simulation").items():
            if not (key.startswith(("rocks.", "settings.")) or key.endswith(".between") or key.count(".") > 2):
                groups.setdefault("output.measures" if key.startswith("output.measures.") else key.split(".")[0] if "." in key else "", []).append((key, k))
        for group, holds in groups.items():
            rows = []
            for key, k in holds:
                about = said.pop(key, None) or (k["about"] if language == "en" else None)
                if not about:
                    raise ValueError(f"`{key}` has no text in {language}/yaml/simulation.yml")
                name = key.rsplit(".", 1)[-1]
                page = known.get(key) or known.get(key.replace("views.", "view.").replace("camera.", "view.")) or known.get(f"cut.{key}")
                link = nodes.reference("", "", nodes.literal("", name), internal=True, refuri=page if page.startswith("..") else page.split("/", 1)[1]) if page else nodes.literal("", name)
                default = flow(k["default"]) if k["default"] not in (None, {}, []) else None
                limit = ", ".join(f"`{c}`" for c in k["choices"]) if k["choices"] else ", ".join(w["types"].get(t, t) for t in k["types"] if t != "object" or len(k["types"]) == 1)
                rows.append([link, nodes.literal("", default) if default else nodes.Text("—"), self.text(limit), self.text(about)])
            title = [nodes.Text(w["in"] + " "), nodes.literal("", group)] if group else [nodes.Text(w["whole"])]
            out.append(nodes.section("", nodes.title("", "", *title), self.table([w["key"], w["default"], w["allowed"], w["what"]], rows), ids=[f"keys-{group.replace('.', '-') or 'top'}"]))
        if said:
            raise ValueError(f"simulation.yml speaks of keys that do not exist: {', '.join(said)}")
        return out


class Command(Keys):
    """The options of a command of the terminal, as `--name VALUE: what it does`. The names come from `raylith ... --help`, and
    the build stops if one is missing here, or no longer exists. A line `# Title` starts a group."""

    def run(self):
        told = subprocess.run(["raylith", self.arguments[0], "--help"], capture_output=True, text=True, check=True, env=PLACE).stdout
        real = {n for n in re.findall(r"^  (?:-\w, )?(--[\w-]+)", told, re.M)} - {"--help"}
        groups, seen = [("", [])], set()
        for line in filter(str.strip, self.content):
            if line.startswith("# "):
                groups.append((line[2:], []))
            else:
                name, text = line.split(": ", 1)
                seen.add(name.split()[0])
                groups[-1][1].append([nodes.literal("", name), self.text(text)])
        if real != seen:
            raise ValueError(f"raylith {self.arguments[0]}: the page and the command differ on {', '.join(sorted(real ^ seen))}")
        out = []
        for title, rows in groups:
            out += [nodes.paragraph("", "", nodes.strong("", title), classes=["group"])] if title else []
            out += [self.table([self.words["option"], self.words["what"]], rows)] if rows else []
        return out


class Function(Example):
    """A function: the line to write, then each parameter, as `name (type): what it is`. Names and defaults come from the code,
    and the build stops if a parameter is missing here."""

    def run(self):
        name, w = self.arguments[0], self.words
        line, params = engine.signature(name)
        said = dict(re.findall(r"^\*{0,2}(\w+) \(([^)]*)\): ", "\n".join(self.content), re.M))
        texts = dict(re.findall(r"^\*{0,2}(\w+) \([^)]*\): (.+)$", "\n".join(self.content), re.M))
        if set(texts) != {p["name"] for p in params}:
            raise ValueError(f"`{name}`: parameters that differ from the code: {sorted(set(texts) ^ {p['name'] for p in params})}")
        out, items = [self.box(line, w["signature"], fold=True)], []
        for p in params:
            notes = [] if p["rest"] else [f"{w['default']}{w['colon']} `{p['default']}`" if p["default"] is not None else w["needed"]] + ([w["named"]] if p["named"] else [])
            term = nodes.term("", "", nodes.literal("", p["name"]), nodes.inline("", said[p["name"]], classes=["type"]))
            items.append(nodes.definition_list_item("", term, nodes.definition("", self.text(texts[p["name"]]), *([nodes.paragraph("", "", *self.text(" · ".join(notes)).children, classes=["notes"])] if notes else []))))
        return out + ([nodes.definition_list("", *items, classes=["params"])] if items else [])


class Functions(Example):
    """Everything that Raylith gives to Python, each with a link to its page."""

    def run(self):
        known, w = pages_of("python", self.env.srcdir), self.words

        def name_of(name):
            word = nodes.literal("", name)
            return word if name not in known else nodes.reference("", "", word, internal=True, refuri=known[name].split("/", 1)[1])
        out = []
        for kind in ("class", "function", "module"):
            items = []
            for name, _, inside in [f for f in engine.functions() if f[1] == kind]:
                item = nodes.list_item("", nodes.paragraph("", "", name_of(name)))
                if inside:
                    item += nodes.bullet_list("", *(nodes.list_item("", nodes.paragraph("", "", name_of(n))) for n in inside))
                items.append(item)
            out.append(nodes.section("", nodes.title("", w[kind]), nodes.bullet_list("", *items, classes=["names"]), ids=[f"all-{kind}"]))
        return out


class Cards(Example):
    """Pages to go to, one a line: the name of a page, whose title and first sentence are read there, or `Title | words | address`."""

    def run(self):
        out = nodes.container(classes=["cards"])
        for line in self.content:
            if "|" in line:
                title, words, link = (x.strip() for x in line.split("|"))
            else:
                title, words = Path(self.env.srcdir, f"{line}.md").read_text(encoding="utf-8").split("\n\n", 2)[:2]
                title, words, link = title.removeprefix("# "), re.sub(r"\[([^]]+)\]\([^)]*\)", r"\1", words), line
            out += nodes.paragraph("", "", nodes.reference("", "", nodes.strong("", title), nodes.inline("", words), internal="://" not in link, refuri=link))
        return [out]


class Picture(Example):
    """An image drawn by a function of `pictures.py`, with its caption and, after an empty line, its legend."""

    def run(self):
        page = Path(self.env.doc2path(self.env.docname)).read_text(encoding="utf-8")
        files = {name: re.sub(r"^:mark:.*\n", "", text) for name, text in re.findall(r"^```\{file\} (\S+)\n(.*?)^```$", page, re.M | re.S)}  # all those of the page, also below
        draw, language = getattr(pictures, self.arguments[0].replace("-", "_")), self.config.language
        if "language" in inspect.signature(draw).parameters:
            def make(_):
                with folder(files):
                    return draw(language)
            shown = nodes.raw("", kept(make, "drawing", inspect.getsource(draw), files, language), format="html")
        else:
            def make(start):
                with folder(files):
                    draw().convert("RGB").save(RESULTS / f"{start}.webp", quality=82, method=6)
                return f"{start}.webp"
            shown = nodes.image(uri=f"/../_results/{kept(make, 'picture', inspect.getsource(draw), files)}", alt=self.content[0] if self.content else "")
        figure = nodes.figure("", shown, classes=["small"] if isinstance(shown, nodes.raw) else [])
        for k, words in enumerate("\n".join(self.content).split("\n\n") if self.content else []):
            figure += nodes.caption("", "", *self.text(words).children) if k == 0 else nodes.legend("", self.text(words))
        return [figure]


class Value(SphinxRole):
    """{value}`result["points"]`: a number of the program above, worked out by the build. A format may follow: `:.1%`."""

    def run(self):
        words, _, form = self.text.partition(" :")
        program, files = self.env.temp_data["raylith program"], self.env.temp_data.get("raylith files", {})

        def make(_):
            space = {}
            with folder(files), contextlib.redirect_stdout(io.StringIO()):
                exec(program, space)
            return format(eval(words, space), form)
        shown = kept(make, "value", files, program, self.text)
        if self.env.config.language == "fr":
            shown = shown.replace(".", ",").replace("%", "\u202f%")
        return [nodes.Text(shown)], []


class Color(SphinxRole):
    """{color}`#5b8def quartz`: a word of a legend, with its colour."""

    def run(self):
        code, _, word = self.text.partition(" ")
        if not re.fullmatch(r"#[0-9a-f]{6}", code):
            raise ValueError(f"not a colour: {code}")
        return [nodes.raw("", f'<svg class="color" width="11" height="11" aria-hidden="true"><rect width="11" height="11" rx="2" fill="{code}"/></svg>', format="html"), nodes.Text(word)], []


class Writer(HTML5Translator):
    """Blocks of code in the shape of the site: a name, the lines, one of them marked."""

    def visit_literal_block(self, node):
        name, mark = node.get("name_shown") or NAMES.get(node.get("language")), node.get("mark")
        lines = [self.encode(l) for l in node.astext().rstrip("\n").split("\n")]
        lines = [f'<span class="on">{l}</span>' if mark and self.encode(mark) in l else l for l in lines]
        self.body.append(f'<div class="code{" fold" if node.get("fold") else ""}">{f"<b>{self.encode(name)}</b>" if name else ""}<pre><code>' + "\n".join(lines) + "</code></pre></div>\n")
        raise nodes.SkipNode


def setup(app):
    for name, kind in {"file": File, "run": Run, "terminal": Terminal, "compare": Compare, "refused": Refused, "key": Key, "raises": Raises, "setting": Setting, "keys": Keys,
                       "settings": Settings, "manifest": Manifest, "command": Command, "call": Function, "functions": Functions, "cards": Cards, "images": Images, "picture": Picture}.items():
        app.add_directive(name, kind)
    app.add_role("color", Color())
    app.add_role("value", Value())
    app.set_translator("html", Writer)
    return {"parallel_read_safe": True, "parallel_write_safe": True}
