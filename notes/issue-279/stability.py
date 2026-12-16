#!/usr/bin/env python3
"""#279 stability check: `stability.py DIR ...` (runs output dirs with seed-*/log.txt).

Per seed, over every logged snapshot: the largest mean plate speed, plate RMS speed (plates
> 1%), sheet deformation rms, unconverged deformation solves (the log's running total, last value), and the exit. A seed is
unstable (plan §5, thresholds fixed before the runs) if it failed, or any snapshot has a mean
speed > 20 cm/yr, a plate RMS speed > 25 cm/yr or a deformation rms > 10 cm/yr."""
import re
import sys
from pathlib import Path

ANSI = re.compile(r"\x1b\[[0-9;]*m")
MEAN = re.compile(r"mean speed +([0-9.]+) cm/yr")
RMS = re.compile(r"RMS of plates > 1% +([0-9.]+) cm/yr")
DEF = re.compile(r"deformation: .*speed rms ([0-9.]+) max ([0-9.]+) cm/yr.*?(\d+) unconverged")
TIME = re.compile(r"t = +([0-9.]+) Myr")

for d in sys.argv[1:]:
    print(d)
    unstable = 0
    seeds = sorted(Path(d).glob("seed-*"), key=lambda p: int(p.name.split("-")[1]))
    for s in seeds:
        log = s / "log.txt"
        exitf = s / "exit"
        code = exitf.read_text().strip() if exitf.exists() else "-"
        m = r = dr = 0.0
        unconv = 0
        t = 0.0
        if log.exists():
            for line in ANSI.sub("", log.read_text(errors="replace")).splitlines():
                if x := TIME.search(line):
                    t = float(x.group(1))
                if x := MEAN.search(line):
                    m = max(m, float(x.group(1)))
                if x := RMS.search(line):
                    r = max(r, float(x.group(1)))
                if x := DEF.search(line):
                    dr = max(dr, float(x.group(1)))
                    unconv = int(x.group(3))
        bad = code != "0" or m > 20 or r > 25 or dr > 10
        unstable += bad
        print(f"  {s.name:8} exit {code:>4} t {t:6.0f}  max mean {m:6.1f}  max rms {r:6.1f}  "
              f"max deform rms {dr:6.2f}  unconverged {unconv:4d}  {'UNSTABLE' if bad else ''}")
    print(f"  unstable: {unstable} of {len(seeds)} seeds with output (seeds without an output "
          "directory hung or never ran)")
