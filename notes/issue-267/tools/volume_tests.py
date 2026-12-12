"""#267: continental volume per seed (dump class 0, km·cells) and exact tests.

Usage: python3 volume_tests.py REF RUN... (run directories with seed-*/cells_*.csv).
Prints per run the volume at 1000 Myr and the mean over 500–1000 Myr, and against REF the
exact two-sided Mann–Whitney U and the Wilcoxon signed-rank test paired by seed."""
import csv, statistics as st, sys
from pathlib import Path
from scipy.stats import mannwhitneyu, wilcoxon


def volumes(run):
    out = {}
    for seed in sorted(Path(run).glob("seed-*")):
        v = {}
        for t in range(500, 1001, 100):
            f = seed / f"cells_{t:05d}.csv"
            if f.exists():
                v[t] = sum(float(r["thick"]) for r in csv.DictReader(open(f)) if r["cls"] == "0") / 1e3
        out[seed.name] = v
    return out


ref, *others = sys.argv[1:]
data = {r: volumes(r) for r in [ref] + others}
for r, d in data.items():
    end = [v[1000] for v in d.values() if 1000 in v]
    late = [st.mean(v.values()) for v in d.values()]
    line = f"{Path(r).name}: 1000 Myr {st.mean(end):.4g} ({st.mean(end) / 5.224e5 - 1:+.1%}), 500–1000 {st.mean(late):.4g}"
    if r != ref:
        seeds = sorted(set(d) & set(data[ref]))
        for name, pick in (("1000", lambda v: v[1000]), ("500–1000", lambda v: st.mean(v.values()))):
            a = [pick(data[ref][s]) for s in seeds]
            b = [pick(d[s]) for s in seeds]
            line += f" | {name}: MW p = {mannwhitneyu(a, b, method='exact').pvalue:.3f}, paired p = {wilcoxon(a, b).pvalue:.3f}"
    print(line)
