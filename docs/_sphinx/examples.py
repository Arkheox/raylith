"""The examples of the pages, run for real by the build: what a page shows is what Raylith answered.

An answer is kept in `docs/_results/`, under a name drawn from the example and from the version of Raylith: it is only made
again when one of them changes. An example that fails stops the build.
"""
import contextlib
import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

import raylith
from docutils import nodes
from docutils.parsers.rst import directives
from PIL import Image
from sphinx.util.docutils import SphinxDirective, SphinxRole
from sphinx.writers.html5 import HTML5Translator
from words import WORDS

RESULTS = Path(__file__).parents[1] / "_results"
NAMES = {"python": "Python", "sh": "Terminal", "yaml": "YAML"}


def kept(make, *what):
    """What `make` returned the last time for the same example, or its answer now. `make` receives the start of the names of its images."""
    name = hashlib.sha256(json.dumps([raylith.__version__, *what], sort_keys=True).encode()).hexdigest()[:12]
    path = RESULTS / f"{name}.json"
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


def find(key, kind="rock"):
    """What the engine itself says of a key: type, default, limits."""
    schema = raylith.schema(kind)

    def forms(node):
        if "$ref" in node:
            node = {**schema["$defs"][node["$ref"].split("/")[-1]], **{k: v for k, v in node.items() if k != "$ref"}}
        yield node
        for group in ("anyOf", "oneOf", "allOf"):
            for one in node.get(group, []):
                yield from forms(one)
        if isinstance(node.get("items"), dict):
            yield from forms(node["items"])

    node = schema
    for step in key.split("."):
        owner = next((f for f in forms(node) if step in f.get("properties", {})), None)
        if not owner:
            raise ValueError(f"Raylith has no key `{key}`")
        node = owner["properties"][step]
    first = next(forms(node))
    return {"types": [first["type"]] if isinstance(first.get("type"), str) else first.get("type", []), "default": first.get("default"), "required": step in owner.get("required", [])}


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
    """A program in Python, and what it prints."""

    def run(self):
        def make(_):
            said = io.StringIO()
            with folder(self.files), contextlib.redirect_stdout(said):
                exec(self.code, {})
            return said.getvalue()
        said = kept(make, "run", self.files, self.code)
        return [self.box(self.code, "Python"), *([self.box(said, self.words["prints"])] if said else [])]


class Terminal(Example):
    """A command, run as it is written. `:made:` gives the words that come before the files it writes."""
    option_spec = {"made": directives.unchanged}

    def run(self):
        def make(_):
            where = {**os.environ, "PATH": f"{Path(sys.executable).parent}{os.pathsep}{os.environ['PATH']}"}  # the command of this Python
            with folder(self.files):
                subprocess.run(self.code, shell=True, check=True, capture_output=True, env=where)
                return sorted(p.as_posix() for p in Path().rglob("*") if p.is_file() and p.as_posix() not in self.files)
        made = kept(make, "terminal", self.files, self.code)
        out = [self.box(self.code, "Terminal")]
        if "made" in self.options:
            out.append(nodes.paragraph("", "", nodes.strong("", self.options["made"]), *(nodes.literal("", f) for f in made), classes=["files"]))
        return out


class Compare(Example):
    """The marked line of the file above with several values, in both lights."""
    option_spec = {"values": directives.unchanged_required, "seed": int, "pixel_um": float, "stage_deg": float}

    def run(self):
        key, values = self.arguments[0], self.options["values"].split()
        name, line = self.env.temp_data["raylith mark"]
        view = {"pixel_um": self.options.get("pixel_um", 6.0), "seed": self.options.get("seed", 2)}
        out = nodes.container(classes=["shots", "n6"])
        for mode in ("ppl", "xpl"):
            for value in values:
                recipe = self.files[name].replace(line, re.sub(rf"\b{key}: [^,}}\s]+", f"{key}: {value}", line))

                def make(start):
                    image = raylith.Rock.from_yaml(recipe).cut(480, 360, **view).image(mode, self.options.get("stage_deg", 20))
                    Image.fromarray(image).save(RESULTS / f"{start}.webp", quality=82, method=6)
                    return f"{start}.webp"
                file = kept(make, "image", recipe, mode, view, self.options.get("stage_deg", 20))
                caption = nodes.caption("", "", nodes.literal("", f"{key}: {value}"), nodes.Text(f", {self.words[mode]}"))
                out += nodes.figure("", nodes.image(uri=f"/../_results/{file}", alt=f"{key}: {value}, {self.words[mode]}"), caption)
        return [out]


class Refused(Example):
    """A mistake in the marked line of the file above, and the sentence by which Raylith refuses it."""

    def run(self):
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
    """The card of a key. Type, default and need come from the engine; the rest is written in the page."""
    option_spec = dict.fromkeys(("unit", "allowed", "where", "studio"), directives.unchanged)

    def run(self):
        w, k = self.words, find(self.arguments[0])
        default = "—" if k["default"] is None else f"`{k['default']:g}`" if isinstance(k["default"], float) else f"`{json.dumps(k['default'])}`"
        facts = {"type": ", ".join(w["types"].get(t, t) for t in k["types"]), "unit": self.options.get("unit"), "default": default,
                 "allowed": self.options.get("allowed"), "required": w["yes" if k["required"] else "no"], "where": self.options.get("where"), "studio": self.options.get("studio")}
        return [nodes.definition_list("", *(nodes.definition_list_item("", nodes.term("", w[name]), nodes.definition("", self.text(said))) for name, said in facts.items() if said), classes=["facts"])]


class Color(SphinxRole):
    """{color}`#5b8def quartz`: a word of a legend, with its colour."""

    def run(self):
        code, _, word = self.text.partition(" ")
        if not re.fullmatch(r"#[0-9a-f]{6}", code):
            raise ValueError(f"not a colour: {code}")
        return [nodes.raw("", f'<i class="color" style="background:{code}"></i>', format="html"), nodes.Text(word)], []


class Writer(HTML5Translator):
    """Blocks of code in the shape of the site: a name, the lines, one of them marked."""

    def visit_literal_block(self, node):
        name, mark = node.get("name_shown") or NAMES.get(node.get("language")), node.get("mark")
        lines = [self.encode(l) for l in node.astext().rstrip("\n").split("\n")]
        lines = [f'<span class="on">{l}</span>' if mark and self.encode(mark) in l else l for l in lines]
        self.body.append(f'<div class="code{" fold" if node.get("fold") else ""}">{f"<b>{self.encode(name)}</b>" if name else ""}<pre><code>' + "\n".join(lines) + "</code></pre></div>\n")
        raise nodes.SkipNode


def setup(app):
    for name, kind in {"file": File, "run": Run, "terminal": Terminal, "compare": Compare, "refused": Refused, "key": Key}.items():
        app.add_directive(name, kind)
    app.add_role("color", Color())
    app.set_translator("html", Writer)
    return {"parallel_read_safe": True, "parallel_write_safe": True}
