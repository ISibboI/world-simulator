"""Per run directory: the fastest plate rotation, sheet deformation and sheet material speed
(cm/yr) over all steps of all seeds, from the `Tectonic step` debug lines
(RUST_LOG=info,world_simulator::tectonics=debug), with the speed limit of #302 where logged, and
the most substeps and transport cycles. Usage: maxspeed.py RUN_DIR..."""
import re, sys
from pathlib import Path
ANSI = re.compile(r"\x1b\[[0-9;]*m")
KV = re.compile(r"(\w+)=([^ ]+)")
FAST = re.compile(r"Fastest plate time=([0-9.e+-]+) plate=(\d+) cells=(\d+) total=([0-9.e+-]+)")
def q(v, p):
    v = sorted(v); return v[min(len(v) - 1, int(p * len(v)))] if v else float("nan")
for d in sys.argv[1:]:
    rows, seeds, best = [], 0, (0, None)
    for s in sorted(Path(d).glob("seed-*")):
        log = s / "log.txt"
        if not log.exists():
            continue
        got = False
        for line in open(log, errors="replace"):
            line = ANSI.sub("", line)
            if "Tectonic step" in line:
                got = True
                kv = dict(KV.findall(line.split("Tectonic step", 1)[1]))
                rows.append({k: float(kv.get(k, "nan")) for k in
                             ("rotation", "deformation", "material", "limit", "substeps", "last_transport_cycles", "time")})
            elif (m := FAST.search(line)) and float(m.group(4)) > best[0]:
                best = (float(m.group(4)), f"{s.name} t={float(m.group(1)):.0f} cells={m.group(3)}")
        seeds += got
    if not rows:
        print(f"{d}: no debug lines"); continue
    col = lambda k: [r[k] for r in rows if r[k] == r[k]]
    out = f"{d}: seeds {seeds}, steps {len(rows)} | rotation max {max(col('rotation')):.1f} (99.9% {q(col('rotation'),.999):.1f}) at {best[1]}"
    out += f" | deformation max {max(col('deformation')):.1f}"
    if col("material"):
        ratio = [max(r["rotation"], r["material"]) / r["limit"] for r in rows if r["limit"] == r["limit"]]
        out += f" | material max {max(col('material')):.1f} | limit {min(col('limit')):.0f}..{max(col('limit')):.0f} | largest share of the limit {max(ratio):.3f}"
    out += f" | substeps max {max(col('substeps')):.0f} | transport cycles max {max(col('last_transport_cycles')):.0f}"
    print(out)
