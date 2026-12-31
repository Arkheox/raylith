#!/bin/bash
# Every check, about five minutes on four cores. Usage: scripts/check.sh [logs_dir]
# Needs, in a virtual environment: pip install maturin ruff mypy, then maturin develop --release --extras dev. Without scipy, some tests are
# left out: check that the logs name none as skipped for it.
cd "$(dirname "$0")/.."; logs=${1:-target/check}; mkdir -p "$logs"; rm -f "$logs"/*.rc; export RAYON_NUM_THREADS=1
run() { name=$1; shift; timeout 600 "$@" > "$logs/$name.log" 2>&1; echo $? > "$logs/$name.rc"; }
tests() { name=$1; shift; run "$name" python -m pytest -q "${@/#/tests/test_}"; }
tests light conoscopy.py simulation.py &
tests engine engine.py ebsd.py &
tests inputs agents.py problems.py lattice.py catalog.py photo.py turn.py twins.py angles.py aperture.py &
tests maps guide.py maps.py fixes.py flaws.py volume.py &
wait
tests measure measure.py &
tests solid solid.py across.py scan.py progress.py &
tests inside inside.py minerals.py &
tests realism realism.py twenty_rocks.py grown.py &
wait
run clippy cargo clippy --workspace --all-targets -q -- -D warnings
run cargo cargo test --workspace --no-fail-fast
run fmt cargo fmt --all --check
run ruff ruff check --select F,E9 python tests examples scripts
run mypy mypy --ignore-missing-imports python/raylith
grep -H . "$logs"/*.rc; ! grep -qv '^0$' "$logs"/*.rc
