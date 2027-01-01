# How to change the documentation

The pages of [raylith.arkheox.com/docs](https://raylith.arkheox.com/docs) come from here. One page is one Markdown file, and it exists twice
under the same name: in `en/` and in `fr/`. The build stops if one of the two is missing.

- **Change a page**: change its file, in both languages.
- **Add a guide**: add `guides/<name>.md` in both folders, and its name in the menu, at the end of `index.md`. The search and the links follow.
- **Change what is said of a key**: in English, `examples/guide.yml`, which also holds the small rock of its images; in French, the page of the key.
- **Add a key**: add it to `examples/guide.yml`, then its heading and its `{setting}` block to a page of `yaml/`, in both languages.
- **Settings of the engine**: in English, `catalog/settings.yml`; in French, `fr/yaml/settings.yml`.
- **Keys of a simulation**: in English, the code of Raylith, completed by `en/yaml/simulation.yml`; in French, `fr/yaml/simulation.yml`.
- **Commands of the terminal**: `en/terminal.md` and `fr/terminal.md`, an option a line.

The type, the default and the limits of a key are never written: the build asks the engine for them. When the engine has no default, `:without:` says what happens without the key; the build stops if it is missing.

Each example comes with its result, then a sentence that says how to read it. In French pages, the words printed by an example are in French.

To see the result:

    pip install -r docs/requirements.txt
    python docs/build.py

## The examples are run

The build runs each example and shows what Raylith answered. It keeps the answers in `docs/_results/`, to commit with the page, and
makes them again only when the example or the version of Raylith changes. Besides ordinary Markdown, a page can hold:

| Block | What it does |
|---|---|
| `{setting} mosaic.size_um` | A key in full: its text, its card, its rock and its images. |
| `{keys}`, `{settings}`, `{functions}` | The tables of all the keys, settings and functions. |
| `{file} my_rock.yml` | A file to copy. The next examples of the page use it. `:mark:` names the line to look at. |
| `{run}` | A program in Python, what it prints, and the images that it saves (`:images:`). `:follows:` goes on from the program above. |
| `{raises}` | A mistake after that program, and the sentence of Raylith. |
| `{terminal}` | A command. `:made:` shows the files that it writes, `{images}` the images among them. |
| `{refused}` | A mistake in a file, and the sentence of Raylith. |
| `{manifest}` | The tables of all the keys of a simulation. |
| `{command} run` | The options of a command, `--name VALUE: what it does`. The build stops if one is missing. |
| `{call} Rock.cut` | A function: its line, then its parameters, `name (type): what it is`. The build stops if one is missing. |
| `{value}` in a sentence | A number of the program above, so that the text never lags behind: ``{value}`result["points"]` ``. |
| `{picture} pores` | An image drawn by a function of `_sphinx/pictures.py`. |
| `{cards}` | Links to pages, with their first sentence. |

`_sphinx/` holds the look of the pages (`theme/`), the words around them (`words.py`) and these blocks (`examples.py`).

## Put it online

The site is built from [arkheox-landing](https://github.com/Arkheox/arkheox-landing), which takes the documentation at the commit written in
its file `raylith/docs-commit.txt`. Write there the new commit of this repository, and send it to `main`.
