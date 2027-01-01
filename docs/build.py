"""Builds the documentation, in every language.

    python docs/build.py [folder]         writes /docs and /fr/docs there (docs/_build without a folder)
"""
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "_build"
for language, place in {"en": "docs", "fr": "fr/docs"}.items():
    subprocess.run([sys.executable, "-m", "sphinx", "-q", "-W", "-E", "-c", HERE, "-d", HERE / "_build/.cache" / language,
                    "-D", f"language={language}", HERE / language, OUT / place], check=True)
print(OUT)
