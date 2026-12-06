"""Plate-breakup investigation (#214): interior sections refined along weak lithosphere.

usage: python3 probe2.py LABEL=RUNDIR ... [from_myr]
Section-probe groups: `inner` (straight level section, >= 25 % of the plate on both sides),
`cut25` (the 8 most overloaded level sections of each family refined by a minimum cut of the
strength within 8 cells; parts >= 25 %), `cut10` (the same, parts >= 10 %). Plates >= 15 % of the
sphere. Shares are per analysis (2 Myr); episodes are runs of consecutive analyses of one plate
with S > 1 lasting >= 6 Myr (what a breakup needs)."""
import re, sys, collections
import numpy as np
T0 = float(sys.argv[-1]) if sys.argv[-1].replace(".","").isdigit() else 200.0
args = [a for a in sys.argv[1:] if "=" in a]
MESH = 40962
for a in args:
    label, root = a.split("=", 1)
    rows = collections.defaultdict(list); per_seed = {}
    episodes = collections.Counter(); seeds_with = collections.defaultdict(set)
    for seed in range(8):
        try: lines = open(f"{root}/seed-{seed}/log.txt", errors="replace")
        except FileNotFoundError: continue
        last = {}  # (group, plate) -> (t_last, t_start, counted)
        cnt = collections.Counter(); n = 0
        for line in lines:
            if "Section probe:" not in line: continue
            head, *parts = line.split("Section probe:")[1].split("|")
            d = dict(re.findall(r"(\w+)=(\S+)", head))
            t = float(d["t"]); cells = int(d["cells"])
            if t < T0 or cells < 0.15 * MESH: continue
            n += 1
            for part in parts:
                name, *v = part.split(); v = [float(x) for x in v]
                rows[name].append((v[0], v[1] / cells, v[2], v[5], v[6]))
                if v[0] > 1:
                    cnt[name] += 1
                    key = (name, d["plate"])
                    tl, ts, done = last.get(key, (None, None, False))
                    if tl is not None and t - tl <= 2.0 + 1e-6:
                        if not done and t - ts >= 4.0 - 1e-6:   # third consecutive analysis: >= 6 Myr
                            episodes[name] += 1; seeds_with[name].add(seed); done = True
                        last[key] = (t, ts, done)
                    else:
                        last[key] = (t, t, False)
        per_seed[seed] = (n, cnt)
    print(f"\n## {label}: plates >= 15 % of the sphere, {T0:.0f}-1000 Myr, {len(rows['any'])} analyses")
    print(f"  {'section':12s} {'S med':>6s} {'p90':>6s} {'p99':>6s} {'>1':>6s} {'>0.5':>6s} | part/plate med | strength | rim share | depth | episodes >= 6 Myr (seeds) | S>1 per seed (% of its analyses)")
    for name in ("any", "inner", "cut25", "cut10"):
        if name not in rows: continue
        v = np.array(rows[name]); S = v[:, 0]
        ps = " ".join(f"{100*per_seed[s][1][name]/max(per_seed[s][0],1):.1f}" for s in sorted(per_seed))
        print(f"  {name:12s} {np.median(S):6.2f} {np.percentile(S,90):6.2f} {np.percentile(S,99):6.2f} {100*np.mean(S>1):5.1f}% {100*np.mean(S>0.5):5.1f}% | "
              f"{np.median(v[:,1]):.3f} | {v[:,2].mean():.2f} | {v[:,3].mean():.2f} | {v[:,4].mean():.1f} | {episodes[name]} ({len(seeds_with[name])}) | {ps}")
