"""Per run directory: the fastest plate rotation and sheet deformation (cm/yr) over all steps of
all seeds, from the `Tectonic step` debug lines (RUST_LOG=world_simulator::tectonics=debug),
and the most substeps and transport cycles. Usage: maxspeed.py RUN_DIR..."""
import re, sys
from pathlib import Path
ANSI = re.compile(r"\x1b\[[0-9;]*m")
STEP = re.compile(r"Tectonic step .* time=([0-9.e+-]+) substeps=(\d+) rotation=([0-9.e+-]+|NaN|inf) deformation=([0-9.e+-]+|NaN|inf) last_transport_cycles=(\d+)")
FAST = re.compile(r"Fastest plate time=([0-9.e+-]+) plate=(\d+) cells=(\d+) total=([0-9.e+-]+)")
def q(v, p):
    v = sorted(v); return v[min(len(v) - 1, int(p * len(v)))] if v else float("nan")
for d in sys.argv[1:]:
    rot, dfm, sub, cyc, seeds, best = [], [], [], [], 0, (0, None)
    for s in sorted(Path(d).glob("seed-*")):
        log = s / "log.txt"
        if not log.exists():
            continue
        got = False
        for line in open(log, errors="replace"):
            line = ANSI.sub("", line)
            if (m := STEP.search(line)):
                got = True
                r, f = float(m.group(3)), float(m.group(4))
                rot.append(r); dfm.append(f); sub.append(int(m.group(2))); cyc.append(int(m.group(5)))
            elif (m := FAST.search(line)) and float(m.group(4)) > best[0]:
                best = (float(m.group(4)), f"{s.name} t={m.group(1)} cells={m.group(3)}")
        seeds += got
    if not rot:
        print(f"{d}: no debug lines"); continue
    print(f"{d}: seeds {seeds}, steps {len(rot)} | rotation max {max(rot):.1f} (99.9% {q(rot,.999):.1f}, 99% {q(rot,.99):.1f}) at {best[1]}"
          f" | deformation max {max(dfm):.1f} (99.9% {q(dfm,.999):.1f}) | substeps max {max(sub)} | transport cycles max {max(cyc)}")
