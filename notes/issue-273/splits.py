#!/usr/bin/env python3
"""#273: splits by cause 200-1000 Myr from the cumulative `splits by cause` log line, and the
continental cells on their new boundaries: `splits.py LABEL=DIR ...`."""
import re, sys
from pathlib import Path
SNAP = re.compile(r"world_simulator: t = +([0-9.]+) Myr")
CAUSE = re.compile(r"(plume rift|stress opening|stress other|sheet|initiation) (\d+) \([^;]*; boundary (\d+)/")
for arg in sys.argv[1:]:
    label, d = arg.split("=", 1)
    tot = {}
    for sd in sorted(Path(d).glob("seed-*")):
        t, at = None, {}
        for line in (sd / "log.txt").read_text(errors="replace").splitlines():
            if m := SNAP.search(line):
                t = float(m.group(1))
            elif "splits by cause" in line and t is not None:
                at[t] = {m.group(1): (int(m.group(2)), int(m.group(3))) for m in CAUSE.finditer(line)}
        if 200.0 not in at or 1000.0 not in at:
            continue
        for c, (n, b) in at[1000.0].items():
            n0, b0 = at[200.0].get(c, (0, 0))
            x = tot.setdefault(c, [0, 0])
            x[0] += n - n0
            x[1] += b - b0
    print(label + ": " + " | ".join(f"{c} {n} splits, {b} continental boundary cells" for c, (n, b) in tot.items()))
