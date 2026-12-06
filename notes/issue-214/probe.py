"""Plate-breakup investigation (#214): analysis of the `breakup_probe` log lines.

usage: python3 probe.py LABEL=RUNDIR [LABEL=RUNDIR ...] [--seeds 0-7] [--from 200] [--base LABEL]

Reads RUNDIR/seed-S/log.txt (runs with `--set breakup.probe=1`,
`RUST_LOG=info,breakup_probe=debug`). Prints, per run:
  1. the stress breakups: sizes, depth below the parent's existing boundary, composition;
  2. the sections of large plates: overload of the most overloaded section and of the most
     overloaded section that leaves >= 25 % of the plate on both sides, with the sheet's loads
     and with the loads of rigid plates;
  3. plate and continent sizes per seed, with tests against the base run (Mann-Whitney U,
     exact, two-sided, on per-seed time means; Wilcoxon signed-rank on the per-seed pairs as a
     secondary test).
"""
import re, sys, collections, statistics as st
import numpy as np
from scipy import stats

args = [a for a in sys.argv[1:] if "=" in a and not a.startswith("--")]
opt = {}
rest = sys.argv[1:]
for i, a in enumerate(rest):
    if a.startswith("--"):
        opt[a[2:]] = rest[i + 1]
lo, hi = (int(x) for x in opt.get("seeds", "0-7").split("-"))
SEEDS = list(range(lo, hi + 1))
T0 = float(opt.get("from", 200))
CATS = "yomOabfc"
NAMES = {"y": "ocean <20 Myr", "o": "ocean 20-50", "m": "ocean 50-100", "O": "ocean >100",
         "a": "arc/transitional", "b": "cont. belt", "f": "cont. full strength", "c": "cont. other"}

KV = re.compile(r"(\w+)=(\S+)")
SEC = re.compile(r"([pr])(\d+)([yomOabfc]):([\d.]+)")

def q(v, p):
    return float(np.percentile(v, p)) if len(v) else float("nan")

def load(root):
    out = {"breakups": [], "sections": [], "plates": collections.defaultdict(list), "seeds": []}
    for seed in SEEDS:
        try:
            lines = open(f"{root}/seed-{seed}/log.txt", errors="replace")
        except FileNotFoundError:
            continue
        out["seeds"].append(seed)
        for line in lines:
            if "breakup_probe" not in line:
                continue
            if "Breakup probe:" in line:
                head, _, sec = line.partition(" section=")
                d = dict(KV.findall(head.split("Breakup probe:")[1]))
                cells = [(m[0], int(m[1]), m[2], float(m[3])) for m in SEC.findall(sec)]
                def cats(s):
                    return {c[0]: int(c[1:]) for c in s.split(",")}
                def catf(s):
                    return {c[0]: float(c[1:]) for c in s.split(",")}
                out["breakups"].append(dict(
                    seed=seed, t=float(d["t"]), kind=d["kind"], mesh=int(d["mesh"]),
                    parent=int(d["parent"]), piece=int(d["piece"]), largest=int(d["largest"]),
                    parent_depth=int(d["parent_depth"]), piece_depth=int(d["piece_depth"]),
                    parent_cont=float(d["parent_cont"]), piece_cont=float(d["piece_cont"]),
                    old_boundary=int(d["old_boundary"]), old_piece=int(d["old_boundary_piece"]),
                    parent_cats=cats(d["parent_cats"]), rim_cats=cats(d["rim_cats"]),
                    rim_s=catf(d["rim_s"]), cells=cells))
            elif "Section probe:" in line:
                head, *parts = line.split("Section probe:")[1].split("|")
                d = dict(KV.findall(head))
                rec = dict(seed=seed, t=float(d["t"]), plate=int(d["plate"]), cells=int(d["cells"]),
                           depth=int(d["depth"]), cont=float(d["cont"]), timer=float(d["timer"]))
                for part in parts:
                    name, *v = part.split()
                    v = [float(x) for x in v]
                    rec[name] = dict(S=v[0], piece=v[1], strength=v[2], opening=v[3], km=v[4],
                                     rim=v[5], bd=v[6])
                out["sections"].append(rec)
            elif "Plate probe:" in line:
                d = dict(KV.findall(line.split("Plate probe:")[1]))
                top = [float(x) for x in d["top"].split("/")]
                masses = [float(x) for x in d["top_masses"].split("/")]
                out["plates"][seed].append(dict(
                    t=float(d["t"]), plates=int(d["plates"]), top=top, masses=masses,
                    continental=float(d["continental"]), nmasses=int(d["masses"]),
                    lp_cont=float(d["largest_plate_continental"]),
                    one_plate=float(d["most_continent_on_one_plate"])))
    return out

def breakups(label, data):
    b = [x for x in data["breakups"] if x["t"] >= T0 and x["kind"] != "rift"]
    rifts = [x for x in data["breakups"] if x["t"] >= T0 and x["kind"] == "rift"]
    early = [x for x in data["breakups"] if x["t"] < T0]
    print(f"\n## {label}: stress breakups, {T0:.0f}-1000 Myr, seeds {data['seeds']}")
    print(f"n = {len(b)} ({sum(x['kind']=='opening' for x in b)} opening, "
          f"{sum(x['kind']=='other' for x in b)} other; plume rifts {len(rifts)}; before {T0:.0f} Myr: {len(early)})")
    if not b:
        return
    per_seed = collections.Counter(x["seed"] for x in b)
    print("per seed:", " ".join(f"{s}:{per_seed[s]}" for s in data["seeds"]))
    def summary(sel, name):
        if not sel:
            print(f"  {name:28s} n=0"); return
        fr = [x["piece"] / x["parent"] for x in sel]
        sp = [x["piece"] / x["mesh"] for x in sel]
        med = [st.median(c[1] for c in x["cells"]) for x in sel]
        rim = [sum(c[1] < 3 for c in x["cells"]) / len(x["cells"]) for x in sel]
        pd = [x["piece_depth"] for x in sel]
        rel = [x["piece_depth"] / max(x["parent_depth"], 1) for x in sel]
        s = [np.mean([c[3] for c in x["cells"]]) for x in sel]
        strip = [x["old_piece"] / max(sum(c[0] == "p" for c in x["cells"]), 1) for x in sel]
        print(f"  {name:28s} n={len(sel):4d} | piece/parent med {q(fr,50):.3f} (p10 {q(fr,10):.3f}, p90 {q(fr,90):.3f}), "
              f">=25%: {100*np.mean(np.array(fr)>=0.25):3.0f}% | piece/sphere med {100*q(sp,50):.2f}% (p90 {100*q(sp,90):.2f}%) | "
              f"section depth med {q(med,50):.1f} cells, {100*np.mean(rim):.0f}% of its cells within 3 of the old boundary | "
              f"piece depth med {q(pd,50):.0f} (p90 {q(pd,90):.0f}), /parent depth med {q(rel,50):.2f} | mean section strength {np.mean(s):.2f}")
    summary(b, "all")
    for lo_, hi_, name in [(0, .05, "parent < 5% of sphere"), (.05, .15, "parent 5-15%"), (.15, 2, "parent >= 15%")]:
        summary([x for x in b if lo_ <= x["parent"] / x["mesh"] < hi_], name)
    summary([x for x in b if x["parent"] == x["largest"]], "parent = largest plate")
    summary([x for x in b if x["piece_cont"] >= 0.5], "piece >= 50% continental")
    summary([x for x in b if x["piece_cont"] < 0.1], "piece < 10% continental")
    # deep breaks
    deep = [x for x in b if x["parent"] / x["mesh"] >= 0.15 and x["piece"] / x["parent"] >= 0.25]
    print(f"  breakups that cut a plate >= 15% of the sphere into parts >= 25%: {len(deep)} "
          f"({', '.join('seed %d t=%.0f %.0f%%->%.0f%%' % (x['seed'], x['t'], 100*x['parent']/x['mesh'], 100*x['piece']/x['mesh']) for x in deep[:12])})")
    # composition
    sec = collections.Counter(); par = collections.Counter(); rim = collections.Counter()
    ssum = collections.Counter(); by_depth = collections.defaultdict(collections.Counter)
    for x in b:
        for side, bd, c, s in x["cells"]:
            sec[c] += 1; ssum[c] += s
            by_depth["0-2" if bd < 3 else "3-5" if bd < 6 else ">=6"][c] += 1
        par.update(x["parent_cats"]); rim.update(x["rim_cats"])
    ts, tp, tr = sum(sec.values()), sum(par.values()), sum(rim.values())
    print(f"  composition of the new boundary ({ts/len(b):.0f} cells per breakup, both sides):")
    print(f"    {'kind':20s} {'boundary':>8s} {'parent':>7s} {'rim<3':>6s} {'enrich':>6s} {'mean s':>6s}")
    for c in CATS:
        print(f"    {NAMES[c]:20s} {100*sec[c]/ts:7.1f}% {100*par[c]/tp:6.1f}% {100*rim[c]/tr:5.1f}% "
              f"{(sec[c]/ts)/max(par[c]/tp,1e-9):6.2f} {ssum[c]/max(sec[c],1):6.2f}")
    for k in ("0-2", "3-5", ">=6"):
        n = sum(by_depth[k].values())
        print(f"    boundary cells {k:>3s} cells from the old boundary: {100*n/ts:4.1f}% of all; "
              + ", ".join(f"{c} {100*by_depth[k][c]/max(n,1):.0f}%" for c in CATS))
    # dominant composition per breakup
    dom = collections.Counter()
    for x in b:
        cnt = collections.Counter(c[2] for c in x["cells"])
        n = len(x["cells"])
        yo = (cnt["y"] + cnt["o"]) / n; belt = cnt["b"] / n; ci = (cnt["f"] + cnt["c"]) / n; old = (cnt["m"] + cnt["O"]) / n
        best = max([(yo, "ridge flank (ocean <50)"), (belt, "belt"), (ci, "interior continent"), (old, "interior ocean (>50)")])
        dom[best[1]] += 1
    print("  breakups by the dominant kind of their boundary: " + ", ".join(f"{k} {v} ({100*v/len(b):.0f}%)" for k, v in dom.most_common()))

def sections(label, data):
    s = [x for x in data["sections"] if x["t"] >= T0]
    if not s:
        return
    print(f"\n## {label}: sections of plates >= 2% of the sphere, {T0:.0f}-1000 Myr ({len(s)} analyses)")
    mesh = 40962
    print(f"  {'plates':22s} {'n':>6s} | {'S any med':>9s} {'p90':>5s} {'>1':>5s} | {'S inner med':>11s} {'p90':>5s} {'p99':>5s} {'>1':>6s} {'>0.5':>6s} | rigid/sheet any med (p10-p90) | inner med (p10-p90) | inner: strength, rim share, depth")
    for lo_, hi_, name in [(.02, .05, "2-5% of sphere"), (.05, .15, "5-15%"), (.15, .3, "15-30%"), (.3, 2, ">= 30%"), (.15, 2, ">= 15%")]:
        sel = [x for x in s if lo_ <= x["cells"] / mesh < hi_ and "inner" in x]
        if not sel:
            continue
        a = np.array([x["any"]["S"] for x in sel]); i = np.array([x["inner"]["S"] for x in sel])
        ar = np.array([x["any_rigid"]["S"] for x in sel]); ir = np.array([x["inner_rigid"]["S"] for x in sel])
        ra = ar[a > 0] / a[a > 0]; ri = ir[i > 0] / i[i > 0]
        print(f"  {name:22s} {len(sel):6d} | {q(a,50):9.2f} {q(a,90):5.2f} {100*np.mean(a>1):4.1f}% | {q(i,50):11.2f} {q(i,90):5.2f} {q(i,99):5.2f} {100*np.mean(i>1):5.2f}% {100*np.mean(i>0.5):5.1f}% | "
              f"{q(ra,50):.3f} ({q(ra,10):.2f}-{q(ra,90):.2f}) | {q(ri,50):.3f} ({q(ri,10):.2f}-{q(ri,90):.2f}) | "
              f"{np.mean([x['inner']['strength'] for x in sel]):.2f}, {np.mean([x['inner']['rim'] for x in sel]):.2f}, {np.mean([x['inner']['bd'] for x in sel]):.1f}")
    big = [x for x in s if x["cells"] / mesh >= 0.15 and "inner" in x]
    if big:
        a = [x["any"] for x in big]
        print(f"  plates >= 15%: their most overloaded section cuts off a piece of median {100*q([y['piece'] for y in a],50)/mesh:.2f}% of the sphere "
              f"({100*np.mean([y['piece']/x['cells'] for x, y in zip(big, a)]):.1f}% of the plate on average), "
              f"section depth mean {np.mean([y['bd'] for y in a]):.1f} cells, {100*np.mean([y['rim'] for y in a]):.0f}% of it within 3 cells, strength {np.mean([y['strength'] for y in a]):.2f}")
        # continental share effect on inner overload
        for lo_, hi_ in [(0, .2), (.2, .5), (.5, 1.01)]:
            sel = [x for x in big if lo_ <= x["cont"] < hi_]
            if sel:
                print(f"    continental share {lo_:.1f}-{hi_:.1f}: n={len(sel)}, S inner med {q([x['inner']['S'] for x in sel],50):.2f}, S any med {q([x['any']['S'] for x in sel],50):.2f}")

def series(data):
    """Per seed: time means over T0..1000 of the plate probe."""
    rows = {}
    for seed, recs in data["plates"].items():
        r = [x for x in recs if x["t"] >= T0]
        if not r:
            continue
        lp = np.array([x["top"][0] for x in r]); cm = np.array([x["masses"][0] for x in r])
        rows[seed] = dict(largest=100 * lp.mean(), largest_max=100 * lp.max(), plates=np.mean([x["plates"] for x in r]),
                          mass=100 * cm.mean(), mass_min=100 * cm.min(), dispersed=100 * np.mean(cm < 0.75),
                          gt30=100 * np.mean(lp >= 0.30), one_plate=100 * np.mean([x["one_plate"] for x in r]),
                          second=100 * np.mean([x["top"][1] for x in r]))
    return rows

KEYS = [("largest", "largest plate, time mean (% of sphere)"), ("largest_max", "largest plate, maximum"),
        ("gt30", "time with largest plate >= 30% (%)"), ("second", "second-largest plate, mean"),
        ("plates", "plates"), ("mass", "largest continental mass (% of cont. crust), mean"),
        ("mass_min", "largest continental mass, minimum"), ("dispersed", "time with largest mass < 75% (%)"),
        ("one_plate", "most continent on one plate (% of cont.), mean")]

def plates(runs):
    base_label = opt.get("base", runs[0][0])
    S = {label: series(data) for label, data in runs}
    print(f"\n## Plates and continents per seed, time means over {T0:.0f}-1000 Myr (10 Myr samples); tests against {base_label}")
    for key, title in KEYS:
        print(f"\n{title}")
        for label, _ in runs:
            rows = S[label]
            seeds = sorted(rows)
            v = [rows[s][key] for s in seeds]
            if not v:
                continue
            line = f"  {label:16s} mean {np.mean(v):6.1f}  sd {np.std(v, ddof=1) if len(v) > 1 else 0:5.1f}  [" + " ".join(f"{x:5.1f}" for x in v) + "]"
            if label != base_label and base_label in S:
                b = S[base_label]
                bv = [b[s][key] for s in sorted(b)]
                try:
                    u = stats.mannwhitneyu(v, bv, alternative="two-sided", method="exact")
                    common = [s for s in seeds if s in b]
                    d = [rows[s][key] - b[s][key] for s in common]
                    w = stats.wilcoxon(d).pvalue if any(d) else 1.0
                    line += f"  diff {np.mean(v)-np.mean(bv):+6.1f} | MWU p={u.pvalue:.3f} | paired diff {np.mean(d):+.1f} ± {np.std(d, ddof=1)/np.sqrt(len(d)):.1f} s.e., Wilcoxon p={w:.3f}"
                except Exception as e:
                    line += f"  (test failed: {e})"
            print(line)

runs = [(a.split("=")[0], load(a.split("=", 1)[1])) for a in args]
for label, data in runs:
    breakups(label, data)
    sections(label, data)
plates(runs)
