"""Did a change of the engine change the images? Fingerprints of every rock, compared with a file made before.

Usage: python scripts/fingerprint.py before.json, then after the change: python scripts/fingerprint.py after.json before.json
"""
import hashlib
import json
import sys

import raylith

prints = {}
for name in sorted(raylith.rocks()):
    for label, rock in ((name, raylith.Rock(name)), (f"{name} varied", raylith.Rock(name).vary(0.2, 7))):
        section, total = rock.cut(200, 200, pixel_um=5, seed=11, supersample=1), hashlib.sha256()
        for mode, stage_deg in (("ppl", 0), ("xpl", 30), ("rl", 0)):
            total.update(section.image(mode, stage_deg).tobytes())
        total.update(section.mineral_map().tobytes())
        prints[label] = total.hexdigest()[:16]
with open(sys.argv[1], "w") as file:
    json.dump(prints, file, indent=1)
if len(sys.argv) > 2:
    with open(sys.argv[2]) as file:
        before = json.load(file)
    print("changed:", [name for name in prints if before.get(name) != prints[name]] or "nothing")
