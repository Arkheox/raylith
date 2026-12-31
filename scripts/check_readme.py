"""Links of README.md and docs/manual.md, then their Python examples in a temporary directory.

Usage: python scripts/check_readme.py [--links]
"""
import os
import re
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PAGES = [ROOT / "README.md", ROOT / "docs" / "manual.md"]
text = "\n".join(p.read_text() for p in PAGES)


def heads(page):
    return {re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-") for h in re.findall(r"^#+ (.+)$", page.read_text(), re.M)}


def missing(page, link):
    path, _, head = link.partition("#")
    aim = page.parent / path if path else page
    return not aim.exists() or bool(head and aim.suffix == ".md" and head not in heads(aim))


bad = [f"{page.name}: {link}" for page in PAGES for link in re.findall(r"\]\(([^)]+)\)", page.read_text())
       if not link.startswith("http") and missing(page, link)]
if bad:
    sys.exit(f"broken links: {bad}")
print("links ok")
if "--links" not in sys.argv:
    os.chdir(tempfile.mkdtemp())
    for name in ("examples", "references"):
        os.symlink(ROOT / name, name)
    names = {}
    for block in re.findall(r"```python\n(.*?)```", text, re.S):
        start = time.time()
        exec(block, names)
        print(f"ok {time.time() - start:.1f} s  {block.splitlines()[0]}", flush=True)
