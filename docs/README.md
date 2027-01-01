# How to change the documentation

The pages of [raylith.arkheox.com/docs](https://raylith.arkheox.com/docs) come from here. One page is one Markdown file, and it exists twice
under the same name: in `en/` and in `fr/`. The build stops if one of the two is missing.

- **Change a page**: change its file, in both languages.
- **Add a key**: add `yaml/<key>.md` in both folders, with a hyphen in place of the dots. The menu, the search and the links follow.
- **Add a guide**: add `guides/<name>.md` in both folders, and its name in the menu, which is in `index.md`.

To see the result:

    pip install -r docs/requirements.txt
    python docs/build.py

## The examples are run

The build runs each example and shows what Raylith answered. It keeps the answers in `docs/_results/`, to commit with the page, and
makes them again only when the example or the version of Raylith changes. Besides ordinary Markdown, a page can hold:

| Block | What it does |
|---|---|
| `{key} phases.size_um` | The card of a key. Its type, its default and whether it is required come from the engine. |
| `{file} my_rock.yml` | A file to copy. The next examples of the page use it. `:mark:` names the line to look at. |
| `{run}` | A program in Python, and what it prints. |
| `{terminal}` | A command. `:made:` shows the files that it writes. |
| `{compare} size_um` | Images of the marked line with each of the `:values:`, in both lights. |
| `{refused}` | A mistake in the marked line, and the sentence by which Raylith refuses it. |

`fr/yaml/phases-size_um.md` uses all of them. The numbers quoted in a sentence are typed by hand: read them again when an answer changes.

`_sphinx/` holds the look of the pages (`theme/`), the words around them (`words.py`) and these blocks (`examples.py`).
`images/site/point-counting.webp` is still drawn by `raylith/doc/guides.py` of the repository of the site.
