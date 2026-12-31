"""Links of README.md, then its Python examples in a temporary directory.

Usage: python scripts/check_readme.py [--links]
"""
import os
import re
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
text = (ROOT / "README.md").read_text()
heads = {re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-") for h in re.findall(r"^#+ (.+)$", text, re.M)}
bad = [link for link in re.findall(r"\]\(([^)]+)\)", text) if not link.startswith("http")
       and not (link[1:] in heads if link[0] == "#" else (ROOT / link).exists())]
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
