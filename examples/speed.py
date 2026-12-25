"""How long a section takes on this computer: the table of the README.

Usage: python examples/speed.py [rock ...]
"""
import os
import statistics
import sys
import time

import raylith

ROCKS = ["marble", "sandstone", "granite", "basalt", "mica_schist"]
SIDE, PIXEL_UM, TIMES = 500, 2.5, 3


def seconds(work):
    """Median of a few runs: another program can slow one of them down."""
    runs = []
    for _ in range(TIMES):
        start = time.perf_counter()
        work()
        runs.append(time.perf_counter() - start)
    return statistics.median(runs)


print(f"{os.cpu_count()} cores, {SIDE} x {SIDE} pixels of {PIXEL_UM} um, median of {TIMES} runs, in seconds")
print(f"{'rock':20}{'section':>9}{'one view':>10}")
for name in sys.argv[1:] or ROCKS:
    rock = raylith.Rock(name)
    made = seconds(lambda: rock.cut(SIDE, SIDE, pixel_um=PIXEL_UM, seed=1))
    section = rock.cut(SIDE, SIDE, pixel_um=PIXEL_UM, seed=1)
    print(f"{name:20}{made:9.1f}{seconds(lambda: section.image('xpl', 20)):10.1f}", flush=True)
