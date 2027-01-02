"""Builds the documentation, in every language.

    python docs/build.py [folder]         writes /docs and /fr/docs there (docs/_build without a folder)
"""
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent
OUT = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else HERE / "_build"
used = HERE / "_build/used.txt"  # the answers of `_results` that the pages show
used.parent.mkdir(exist_ok=True)
used.write_text("")
for language, place in {"en": "docs", "fr": "fr/docs"}.items():
    subprocess.run([sys.executable, "-m", "sphinx", "-q", "-W", "-E", "-c", HERE, "-d", HERE / "_build/.cache" / language,
                    "-D", f"language={language}", HERE / language, OUT / place], check=True)
names = set(used.read_text().split())
for old in (HERE / "_results").iterdir():
    if old.stem.split("-")[0] not in names:
        old.unlink()
print(OUT)
