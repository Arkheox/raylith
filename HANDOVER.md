# Handover

For whoever (person or agent) takes over the work. Read this, then `CONTRIBUTING.md` (the rules) and `TODO.md` (what is
missing). Remove this file before the repository becomes public.

## The project

Raylith is an open-source virtual petrographic microscope: Rust engine, Python API, Apache 2.0. Goal: thin sections so
convincing that they amaze, with the exact truth of each pixel. It must work fully without AI, on an ordinary computer and
without a network: many of its users cannot pay for language models.

The specification is `Arkheox_Lorex_Cahier_des_Charges-v2.pdf`, in the founder's Google Drive ("Lorex" was the first name).

## Working with the founder

- Speak French, in plain words, without jargon: the founder is not a petrographer. Messages are often dictated: words may be
  mistyped.
- An image must be understood at a glance, with labels on it, without reading a text.
- Say plainly what is not done or not checked.

## Decisions already made

- All commits are in the name of the founder (PerfectWin7777), without any line that credits a tool or an AI.
- Work on `dev`. GitHub runs no test there. `second` does not exist yet: create it only when the founder has approved `dev`; its
  tests must pass before `main`. No pull request unless asked.
- The repository stays private and nothing goes to PyPI until the founder agrees.
- No separate web site. Later, when asked, a page in the existing ArkheOx site.
- No Pydantic: the engine is the only judge of the inputs. No VTK: grains are formulas, meshes serve for display and export.
- The tool that scores a model against the truth waits until the very end.
- The sheets of the Handbook of Mineralogy are under copyright: cite them, never commit them.
- Every new value is exposed in `catalog/settings.yml` (433 today; the number is written in `README.md`, `docs/interface.md`,
  `examples/guide.yml` and `TODO.md`).
- Every finished step writes its limits in `TODO.md`.

## State

The engine, the interface and the documentation are done. The founder is reading `README.md` and gives, one at a time, the
points that are unclear; each is mended and pushed to `dev`. Already gone over: the plate of minerals, "Real or
simulated?", the names PPL/LPNA and XPL/LPA, the list of features, the use of one YAML file.

## Next

The founder set this order:

1. The next unclear points of the README. The four features missing from the specification (crosses of staurolite, aperture of the lens,
   MP4, quaternions) are done; their limits are in `TODO.md`.
2. A search for mistakes in the whole framework: design, calculation, engine, outputs, rendering. On the way, bring the 3D forward and
   push it quite far.
3. How researchers and users can use it easily, seen from their side.
4. The link with the ArkheOx organisation (repositories `arkheox-docs`, perhaps `landing`).

Then the rest of `TODO.md`, by priority.

Needs other people: the blind test with petrographers, the proof that training on Raylith helps, free photographs of five
rocks, a `.ctf` file opened in MTEX itself (orix reads it right), and a petrographer to read the sentences on the plate of minerals.

## Commands

| | |
|---|---|
| Build and install, in a virtual environment | `pip install maturin ruff mypy`, then `maturin develop --release --extras dev` |
| Every check, about 5 minutes | `scripts/check.sh` |
| Links and examples of the README | `python scripts/check_readme.py` (`--links` for the links alone) |
| Did the images change? | `python scripts/fingerprint.py after.json before.json` |
| Images of the README | `python examples/plates.py NAME`, `python examples/side_by_side.py` |
| Illustrated guide | `python examples/guide.py` |

After a change of the engine, run every check before pushing. Do not run `ruff format`: the code is laid out by hand.
