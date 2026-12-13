"""#144/#214: the lithosphere along new split boundaries, from the `split_boundary` debug lines in
seed-S/log.txt. Per cause and time window: share of boundary cells per category, enrichment
(boundary share / share on the two plates) and mean boundary strength.

usage: python3 splits.py RUNDIR [seeds]
"""
import re, sys, collections
root = sys.argv[1]
seeds = [int(s) for s in (sys.argv[2].split(",") if len(sys.argv) > 2 else range(8))]
# #144 categories (main) and #214 ones (c_thin -> c_thick, new c_fert); missing ones count 0.
CATS = ["oc<50", "oc50-100", "oc>100", "arc", "c_full", "c_thermal", "c_thin", "c_thick", "c_orog", "c_fert", "c_fabric"]
pat = re.compile(r"Split boundary.*?: (.*) plume=(\d+)/(\d+)(?: melt=(\d+)/(\d+))? a=\d+ b=\d+ cause=(\w+) time=([\d.]+)")
B = collections.defaultdict(lambda: collections.Counter()); P = collections.defaultdict(lambda: collections.Counter())
S = collections.defaultdict(lambda: collections.Counter()); N = collections.Counter(); MS = collections.Counter()
for seed in seeds:
    try: lines = open(f"{root}/seed-{seed}/log.txt", errors="replace")
    except FileNotFoundError: continue
    for line in lines:
        m = pat.search(line)
        if not m: continue
        body, pb, pp, mb, mp, cause, t = m.groups(); t = float(t); mb = int(mb or 0); mp = int(mp or 0)
        win = "0-200" if t < 200 else "200-1000"
        keys = [(cause, win), ("ALL", win)]
        if t < 100:
            keys += [(cause, "0-100"), ("ALL", "0-100")]
        for key in keys:
            N[key] += 1
            for item in body.split():
                name, v = item.split("=")
                b, p, s = v.split("/")
                B[key][name] += int(b); P[key][name] += int(p); S[key][name] += float(s)
            B[key]["plume"] += int(pb); P[key]["plume"] += int(pp)
            B[key]["melt"] += mb; P[key]["melt"] += mp; MS[key] += mb > 0
for key in sorted(N):
    tb = sum(B[key][c] for c in CATS); tp = sum(P[key][c] for c in CATS)
    print(f"\n{key[0]} {key[1]} Myr: {N[key]} splits, {tb/N[key]:.0f} boundary cells per split, mean strength {sum(S[key][c] for c in CATS)/max(tb,1):.2f}")
    print(f"  {'cat':9s} {'bnd%':>6s} {'plates%':>8s} {'enrich':>6s} {'mean s':>6s}")
    for c in CATS:
        b = B[key][c]; p = P[key][c]
        print(f"  {c:9s} {100*b/max(tb,1):6.1f} {100*p/max(tp,1):8.1f} {(b/max(tb,1))/max(p/max(tp,1),1e-9):6.2f} {S[key][c]/max(b,1):6.2f}")
    print(f"  plume-reset {100*B[key]['plume']/max(tb,1):.1f}% of boundary cells vs {100*P[key]['plume']/max(tp,1):.1f}% of the plates")
    print(f"  melt-weakened {100*B[key]['melt']/max(tb,1):.2f}% of boundary cells vs {100*P[key]['melt']/max(tp,1):.2f}% of the plates; splits crossing melt: {MS[key]}")

# Per split: share of the boundary on continental-origin lithosphere.
print("\nShare of splits by the continental fraction of their new boundary (200-1000 Myr):")
hist = collections.defaultdict(lambda: [0, 0, 0, 0])
for seed in seeds:
    try: lines = open(f"{root}/seed-{seed}/log.txt", errors="replace")
    except FileNotFoundError: continue
    for line in lines:
        m = pat.search(line)
        if not m or float(m.group(7)) < 200: continue
        b = {i.split("=")[0]: int(i.split("=")[1].split("/")[0]) for i in m.group(1).split()}
        tot = sum(b.values()); c = sum(v for k, v in b.items() if k.startswith("c_"))
        f = c / max(tot, 1)
        hist[m.group(6)][0 if f < 0.1 else 1 if f < 0.5 else 2 if f < 0.9 else 3] += 1
for cause, h in sorted(hist.items()):
    n = sum(h)
    print(f"  {cause:15s} n={n:4d}: <10% {100*h[0]/n:3.0f}%, 10-50% {100*h[1]/n:3.0f}%, 50-90% {100*h[2]/n:3.0f}%, >=90% {100*h[3]/n:3.0f}%")
