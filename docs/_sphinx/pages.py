"""What the frame of the pages needs: first sentence, parts of the page, other language, words to search."""
import json
import textwrap
from pathlib import Path

import raylith
from docutils import nodes
from sphinx import addnodes
from words import WORDS

SITE = "https://raylith.arkheox.com"


def address(language, name):
    place = "/docs" if language == "en" else f"/{language}/docs"
    return place if name == "index" else f"{place}/{name.removesuffix('/index')}"


def neighbours(app, name):
    """The other guides, in the order of the menu."""
    menu = app.env.get_doctree("index")
    return [(title or app.env.titles[ref].astext(), ref if "://" in ref else address(app.config.language, ref)) for t in menu.findall(addnodes.toctree)
            for title, ref in t["entries"] if "guides/" in ref and ref != name]


def frame(app, name, template, context, page):
    language = app.config.language
    title = next(page.findall(nodes.title)) if page else None
    lead = next(page.findall(nodes.paragraph), None) if page else None
    parts = [(s["ids"][0], s.next_node(nodes.title).astext()) for s in page.findall(nodes.section) if s.parent.parent is page] if page else []
    near = neighbours(app, name) if name.startswith("guides/") else []
    if near:
        parts.append(("see", WORDS[language]["see"]))
    context.update(
        site=SITE, here=address(language, name), root=address(language, "index"), lead=lead.astext() if lead else "", parts=parts,
        near=near, languages={code: address(code, name) for code in WORDS},
        w={k: v.format(version=raylith.__version__) if k == "made" else v for k, v in WORDS[language].items()},
    )
    for part in page.findall(nodes.section) if page else []:  # each key of a page is found by its own name
        head = part.next_node(nodes.title)
        if part.parent.parent is page and isinstance(head[0], nodes.literal) and not any(c in part["ids"][0] for c in ("group-", "keys-")):
            said = part.next_node(nodes.paragraph)
            app.pages_found.append({"n": head.astext(), "d": textwrap.shorten(said.astext() if said else "", 110, placeholder="…"), "u": f"{context['here']}#{part['ids'][0]}", "k": ""})
    if title:
        app.pages_found.append({"n": title.astext(), "d": textwrap.shorten(context["lead"], 110, placeholder="…"), "u": context["here"], "k": " ".join(p.astext() for p in page.findall(nodes.Text) if not isinstance(p.parent, nodes.raw))})


def own_search(app):
    app.builder.search = False  # the search is ours: one small file, read by `static/doc.js`


def search(app, failed):
    if not failed:
        Path(app.outdir, "_static/search.json").write_text(json.dumps(app.pages_found, ensure_ascii=False), encoding="utf-8")


def both_languages(app, env):
    """A page that exists in one language only stops the build."""
    here = Path(app.srcdir)
    for other in WORDS:
        for name in env.found_docs:
            if not (here.parent / other / f"{name}.md").exists():
                raise SystemExit(f"missing page: {other}/{name}.md")


def setup(app):
    app.pages_found = []
    app.connect("builder-inited", own_search)
    app.connect("env-updated", both_languages)
    app.connect("html-page-context", frame)
    app.connect("build-finished", search)
    return {"parallel_read_safe": True, "parallel_write_safe": False}
