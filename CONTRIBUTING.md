# Rules of the project

1. **Nothing hidden.** A researcher must be able to see and change every number that shapes a result.
   - What describes a rock goes in its recipe, what describes a mineral in `catalog/mineral_catalog.yml`, what drives
     the engine in `catalog/settings.yml`, with a name, a unit, limits and a meaning. What concerns one call is an
     argument of the function.
   - Python, the command line and the YAML files give access to the same things, under the same names.
   - Only these may stay in the code: laws and constants of physics and geometry, published formulas (with their
     source), and numerical safeguards that do not change a result.
   - A value taken out of the code keeps its default, so that images stay the same.
2. **Limits are written down.** Each finished step adds what it does not do to `TODO.md`.
3. **Each measure is tested** against an exact value, an independent calculation, or by taking the thing away.
4. **One judge.** Inputs are checked by the engine, before computing, with a sentence that says where, what and how to
   mend it. The same rule is never written twice.
5. **Data have a source.** What is estimated says so.
6. **Grains are formulas.** Meshes serve only to look at a rock or to export it (`docs/architecture.md`).
7. **Same seed, same image**, whatever the number of processors.

## From a change to a release

To work on Raylith itself, install it with `pip install -e ".[dev]"`: the Python files are then used where they are, and the tools of the tests come with it.

1. Work goes to `dev`. The checks run on the developer's machine; GitHub runs nothing by itself.
2. Once `dev` is approved, it goes to `second`, where GitHub runs all the tests, once: the code, the bugs, the packages of each system.
3. If everything passes, `second` goes to `main`, and the release is made from there. Only the installation is tried again: the same
   tests are not run twice on the same code. If something fails, the mend goes to `dev` first.
4. The number of the version is in `Cargo.toml`, and in the links of `docs/pypi.md`, the page shown on PyPI. The tag `vX.Y.Z` on the
   commit of `main`, pushed to GitHub, starts `release.yml`: it builds the packages, installs each one on its own system, then sends
   them to PyPI. A number already sent can never be used again.
