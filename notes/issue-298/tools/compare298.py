"""#298: dump metrics of two arms (moho298.run_seed), mean over seeds, diff, exact MW and
Wilcoxon paired by seed. Usage: python3 compare298.py REF RUN [--window 500 1000] [--keys REGEX]"""
import re, sys, statistics as st
from pathlib import Path
from scipy.stats import mannwhitneyu, wilcoxon
sys.path.insert(0, str(Path(__file__).parent))
import moho298 as m

args = sys.argv[1:]
window = (500.0, 1000.0); pat = r"^(moho_t|moho>800|moho>650|lc>800|lc>650|q_surf_mW|q_crust_mW|thick_km|share|A_bulk_uW)\[(all|stable|active|h0-30|h30-40|h40-50|h50-60)\]$"
if "--window" in args:
    i = args.index("--window"); window = (float(args[i+1]), float(args[i+2])); del args[i:i+3]
if "--keys" in args:
    i = args.index("--keys"); pat = args[i+1]; del args[i:i+2]
ref, run = args
def load(r):
    seeds = sorted(Path(r).glob("seed-*"), key=lambda p: int(p.name[5:]))
    return {int(s.name[5:]): m.run_seed(s, window) for s in seeds}
a, b = load(ref), load(run)
seeds = sorted(set(a) & set(b))
keys = sorted(k for k in a[seeds[0]] if re.match(pat, k))
print(f"| {window[0]:.0f}-{window[1]:.0f} Myr, {len(seeds)} seeds | main | geo | diff | MW p | paired p |")
print("|---|---|---|---|---|---|")
for k in keys:
    x = [a[s][k] for s in seeds if k in a[s]]; y = [b[s][k] for s in seeds if k in b[s]]
    if len(x) < 2 or len(y) < 2: continue
    p = mannwhitneyu(x, y, method="exact").pvalue
    pp = wilcoxon([b[s][k] - a[s][k] for s in seeds if k in a[s] and k in b[s]]).pvalue if len(x) == len(y) else float("nan")
    print(f"| {k} | {st.mean(x):.3f} | {st.mean(y):.3f} | {st.mean(y)-st.mean(x):+.3f} | {p:.2g} | {pp:.2g} |")
