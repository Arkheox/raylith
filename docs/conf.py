"""Documentation of Raylith: one page is one Markdown file, in `en/` and in `fr/`. How to change it: `docs/README.md`."""
import sys
from pathlib import Path

HERE = Path(__file__).parent
sys.path.insert(0, str(HERE / "_sphinx"))

project, author = "Raylith", "ArkheOx"
extensions = ["myst_parser", "pages", "examples"]
myst_enable_extensions = ["colon_fence", "attrs_inline"]
myst_links_external_new_tab = False
html_theme_path, html_theme = [str(HERE / "_sphinx")], "theme"
html_permalinks, html_copy_source, html_link_suffix = False, False, ""
highlight_language = "none"  # one colour only, as in the rest of the site
html_use_index, html_domain_indices = False, False
