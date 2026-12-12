"""#144: per-seed ranges of the weak-zone shares and the continental crust thickness
behind the thinning term. usage: python3 extra.py RUNDIR"""
import csv, math, sys, statistics as st
root = sys.argv[1]
for t in (100, 500, 1000):
    yo, og, thin_share, basement, deep_full = [], [], [], [], []
    for seed in range(8):
        cells = list(csv.DictReader(open(f"{root}/seed-{seed}/cells_{t:05d}.csv")))
        weak = [r for r in cells if float(r["strength"]) < 0.75]
        yo.append(sum(r["cls"] == "2" for r in weak) / len(weak))
        og.append(sum(r["cls"] == "0" and float(r["orogenic"]) >= 0.25 for r in weak) / len(weak))
        cont = [r for r in cells if r["cls"] == "0"]
        b = [(float(r["thick"]) - float(r["meta"])) / 1e3 for r in cont]
        basement += b
        thin_share.append(sum(x < 35 for x in b) / len(b))
    rng = lambda v: f"{100*min(v):.0f}–{100*max(v):.0f}%"
    print(f"t={t}: weak lithosphere that is oceanic {rng(yo)}; continental orogenic>=0.25 {rng(og)}; "
          f"continental basement < 35 km on {rng(thin_share)} of continental cells, median {st.median(basement):.1f} km")
