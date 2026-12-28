#!/usr/bin/env python3
"""Lists every picture that the laptop's version draws, how many dots it was painted with, and how many of the screen's it
covers at the largest that it's ever drawn on 2880 x 1800: close up, being read, and with the numbers at their biggest. The
app measures this itself, by going through every scene. Anything under 1 needs painting again (see sharper.py).

python3 audit.py [all]      only the ones that are close to 1, or all of them"""
import os, subprocess, sys
HERE = os.path.dirname(os.path.abspath(__file__))
r = subprocess.run(["cargo", "test", "--lib", "every_picture_is_as_sharp", "--", "--nocapture"], cwd=os.path.join(HERE, ".."), capture_output=True, text=True)
rows = [l.split()[1:] for l in r.stdout.splitlines() if l.startswith("AUDIT ") or " AUDIT " in l]
if not rows: sys.exit(r.stderr[-3000:] or "it said nothing")
rows.sort(key=lambda v: float(v[6]))
print(f"{'picture':34}{'painted':>13}{'largest on screen':>20}{'dots each':>11}   from")
for way, name, w, h, x, y, least, whose in rows:
    if way == "flat" and ("all" in sys.argv or float(least) < 1.15): print(f"{name:34}{w + ' x ' + h:>13}{x + ' x ' + (y if y != '0' else '-'):>20}{least:>11}   the {whose}'s")
flat = [v for v in rows if v[0] == "flat"]; bad = [v for v in flat if float(v[6]) < .995]; print(f"{len(flat)} pictures, {len(bad)} too small")
up = [v for v in rows if v[0] == "upright" and float(v[6]) < .995]
if up: print("Stood upright, these are drawn larger than they were painted: " + ", ".join(f"{v[1]} ({v[6]})" for v in up))
sys.exit(bool(bad))
