"""#214: per-snapshot planet statistics from seed-S/log.txt of `runs` output, mean (min–max)
over seeds, for several run directories side by side.

usage: python3 logs.py LABEL=RUNDIR [LABEL=RUNDIR ...]
"""
import re, sys, collections

PATTERNS = {
    "continental %": (r"t = +([\d.]+) Myr \| continental +([\d.]+)%", 2),
    "land %": (r"t = +([\d.]+) Myr \|.*\| land +([\d.]+)%", 2),
    "plates": (r"t = +([\d.]+) Myr \|.*\| (\d+) plates", 2),
    "largest plate %": (r"t = +([\d.]+) Myr \|.*largest ([\d.]+)%", 2),
    "sea level m": (r"sea level ([+-]\d+) m", 1),
    "flooded cont. %": (r"of the surface, (\d+)% flooded", 1),
    "crust > 50 km %": (r"(\d+)% > 50 km", 1),
    "collisions km": (r"collisions (\d+) km", 1),
    "collision stacking Gt/yr": (r"collision stacking \(Gt/yr\): ([\d.]+) stacked", 1),
    "deforming % (>=1e-16/s)": (r"strain rate ≥ 1e-16/s ([\d.]+)% of the surface", 1),
    "felsic Gt": (r"felsic ([\d.e+]+), hidden", 1),
    "temperature °C": (r"temperature global +([-\d.]+) °C", 1),
    "pCO2 bar": (r"pCO₂ ([\d.]+) bar", 1),
    "closure residual (rel)": (r"closure residual [\d.e+-]+ mol \(([\d.e+-]+) of the reservoirs", 1),
    "cont. crust masses": (r"continental crust masses (\d+)", 1),
    "largest cont. mass %": (r"continental crust masses \d+ \(\d+ specks, largest (\d+)%", 1),
}
SNAP = re.compile(r"t = +([\d.]+) Myr \| continental")
TIMES = [100, 200, 300, 500, 700, 1000]

def load(root):
    data = collections.defaultdict(lambda: collections.defaultdict(list))
    secs = []
    for seed in range(8):
        try:
            lines = open(f"{root}/seed-{seed}/log.txt", errors="replace").read().splitlines()
            secs.append(float(open(f"{root}/seed-{seed}/seconds").read()))
        except FileNotFoundError:
            continue
        t = None
        seen = set()
        for line in lines:
            m = SNAP.search(line)
            if m:
                t = round(float(m.group(1))); seen = set()
            if t is None:
                continue
            for name, (pat, g) in PATTERNS.items():
                if name in seen:
                    continue
                m = re.search(pat, line)
                if m:
                    data[name][t].append(float(m.group(g))); seen.add(name)
    return data, secs

runs = [(a.split("=")[0], load(a.split("=", 1)[1])) for a in sys.argv[1:]]
for name in PATTERNS:
    print(f"\n{name}")
    print("  t(Myr) " + " ".join(f"{label:>24s}" for label, _ in runs))
    for t in TIMES:
        cells = []
        for _, (data, _) in runs:
            v = data[name].get(t, [])
            if not v:
                cells.append(f"{'-':>24s}"); continue
            fmt = (lambda x: f"{x:.2e}") if abs(max(v, key=abs)) >= 1e5 or abs(max(v, key=abs)) < 1e-3 else (lambda x: f"{x:.3g}")
            cells.append(f"{fmt(sum(v)/len(v)) + ' (' + fmt(min(v)) + '–' + fmt(max(v)) + ')':>24s}")
        print(f"  {t:6d} " + " ".join(cells))
    # mean over 200–1000 Myr
    cells = []
    for _, (data, _) in runs:
        v = [x for t in TIMES[1:] for x in data[name].get(t, [])]
        cells.append(f"{(sum(v)/len(v) if v else float('nan')):>24.4g}")
    print("  200-1k " + " ".join(cells))
print("\nruntime s (mean, min–max): " + "; ".join(
    f"{label} {sum(s)/len(s):.0f} ({min(s):.0f}–{max(s):.0f})" for label, (_, s) in runs))
