"""#144/#214: lithosphere strength by kind of lithosphere, collision fronts and plume-reset cells,
from the cell and boundary dumps of `runs` output (seed-S/cells_TTTTT.csv, boundaries_TTTTT.csv).

usage: python3 cells.py RUNDIR [seeds] [times]
"""
import csv, math, sys, collections

root = sys.argv[1]
seeds = [int(s) for s in (sys.argv[2].split(",") if len(sys.argv) > 2 else range(8))]
times = [int(t) for t in (sys.argv[3].split(",") if len(sys.argv) > 3 else range(100, 1001, 100))]

def pct(v, qs=(10, 50, 90)):
    v = sorted(v); n = len(v)
    return "/".join(f"{v[min(n - 1, int(q / 100 * n))]:.2f}" for q in qs) if v else "-"

# #214 model (weak_zones.rs); MODEL = "main" recomputes the #144 terms instead.
import os
MODEL = os.environ.get("MODEL", "214")
PLATE, L0, LC, TA = 110e3, 60e3, 250e3, 1330.0
def te(L, h):
    hc = min(L * 400 / TA, h); hm = max(L * 700 / TA - h, 0)
    return (hc ** 3 + hm ** 3) ** (1 / 3)
def continental(d, k, h):
    lss = PLATE + (LC - PLATE) * k
    L = lss - (lss - L0) * d
    e = min(te(L, max(h, 1.0)) / (PLATE * 700 / TA), 1.0)
    return e * ((35e3 / h) ** 2 if h > 35e3 else 1.0)

def terms(r):
    """thermal, thick-crust, belt/lithosphere, fabric, plume flag, fertile flag"""
    sa = float(r["strength_age"]); age = float(r["age"])
    th = math.sqrt(min(max(sa, 0) / 100, 1))
    fb = 1 - 0.5 * float(r["rifted"])
    d = float(r["orogenic"])
    if MODEL == "main":
        thin = min((float(r["thick"]) - float(r["meta"])) / 35e3, 1.0) if r["cls"] == "0" else 1.0
        return th, thin, 1 - 0.75 * d, fb, sa < min(age, 100.0) - 0.5, False
    if r["cls"] == "0":
        h = float(r["thick"]); k = float(r.get("craton") or 0)
        lith = continental(d, k, min(h, 35e3)); thick = continental(d, k, h) / max(lith, 1e-9)
    else:
        lith = thick = 1.0
    return th, thick, lith, fb, sa < min(age, 100.0) - 0.5, d < 0.1

def category(r, s, t):
    th, thick, og, fb, plume, fert = t
    if r["cls"] == "2":
        sa = float(r["strength_age"])
        return "oc<50" if sa < 50 else ("oc50-100" if sa < 100 else "oc>100")
    if r["cls"] == "1":
        return "arc/trans"
    if s >= 0.95:
        return "c_full"
    k = min((th, "c_thermal"), (thick, "c_thick"), (og, "c_fert" if fert else "c_orog"), (fb, "c_fabric"))
    return k[1]

CATS = ["oc<50", "oc50-100", "oc>100", "arc/trans", "c_full", "c_thermal", "c_thick", "c_orog", "c_fert", "c_fabric"]
# aggregate over seeds per time
agg = collections.defaultdict(lambda: collections.defaultdict(list))
coll = collections.defaultdict(lambda: collections.Counter())
coll_thick = collections.defaultdict(list)
check = []
for t in times:
    for seed in seeds:
        try:
            cells = list(csv.DictReader(open(f"{root}/seed-{seed}/cells_{t:05d}.csv")))
            brec = list(csv.DictReader(open(f"{root}/seed-{seed}/boundaries_{t:05d}.csv")))
        except FileNotFoundError:
            continue
        on_b = set(int(b["cell"]) for b in brec)
        n = len(cells)
        A = agg[t]
        A["n"].append(n)
        weak = collections.Counter(); weakint = collections.Counter(); deficit = collections.Counter()
        catn = collections.Counter(); plume_weak = 0; plume_n = 0; plume_made = 0
        cont = cont_full = cont_og = 0; cont_s = A["cont_s"]
        for r in cells:
            s = float(r["strength"]); tt = terms(r)
            prod = max(tt[0] * tt[1] * tt[2] * tt[3], 0.05)
            check.append(abs(prod - s))
            c = category(r, s, tt)
            catn[c] += 1
            A["s_" + c].append(s)
            if s < 0.75:
                weak[c] += 1
                if int(r["cell"]) not in on_b:
                    weakint[c] += 1
            deficit[c] += 1 - s
            if tt[4]:
                plume_n += 1; A["s_plume"].append(s)
                if s < 0.75: plume_weak += 1
                # strength without the plume reset
                age = float(r["age"]); th0 = math.sqrt(min(max(age, 0) / 100, 1))
                s0 = max(min(th0 * tt[1] * tt[2] * tt[3], 1), 0.05)
                A["plume_gain"].append(s0 - s)
                if s < 0.75 and s0 >= 0.75: plume_made += 1
            if r["cls"] == "0":
                cont += 1
                cont_full += s >= 0.95
                cont_og += float(r["orogenic"]) >= 0.25
                cont_s.append(s)
                A["cont_d"].append(float(r["orogenic"]))
                A["cont_k"].append(float(r.get("craton") or 0))
            if float(r["orogenic"]) >= 0.25 and r["cls"] == "0":
                A["s_orog>=.25"].append(s)
            if r["cls"] == "0" and float(r["rifted"]) >= 0.25:
                A["s_fabric>=.25"].append(s)
        A["weak_share"].append(sum(weak.values()) / n)
        A["plume_share"].append(plume_n / n)
        A["plume_made"].append(plume_made / max(sum(weak.values()), 1))
        A["cont_area"].append(cont / n); A["cont_full"].append(cont_full / max(cont, 1)); A["cont_og"].append(cont_og / max(cont, 1))
        A["plume_weak_of_weak"].append(plume_weak / max(sum(weak.values()), 1))
        for c in CATS:
            A["area_" + c].append(catn[c] / n)
            A["weak_" + c].append(weak[c] / max(sum(weak.values()), 1))
            A["weakint_" + c].append(weakint[c] / max(sum(weakint.values()), 1))
            A["def_" + c].append(deficit[c] / max(sum(deficit.values()), 1e-9))
        # collision fronts
        bycell = {int(r["cell"]): r for r in cells}
        for b in brec:
            if b["kind"] != "c" or b["continental"] != "1":
                continue
            r = bycell[int(b["cell"])]
            s = float(r["strength"])
            side = "none" if b["overriding"] == "" else ("upper" if b["overriding"] == b["plate"] else "lower")
            C = coll[t]
            C["all"] += 1; C["side_" + side] += 1
            if s >= 0.95:
                C["full"] += 1; C["full_" + side] += 1
                if r["orogeny"] == "":
                    C["full_never"] += 1
                else:
                    since = t - float(r["orogeny"])
                    C["full_healed" if since > 250 else "full_recent"] += 1
                coll_thick[t].append(float(r["thick"]) / 1e3)
            elif s < 0.5:
                C["weak_" + side] += 1

print(f"max |product of terms - strength| = {max(check):.4f} (dump rounding 0.001)")
print(f"melt-weakened cells (product - strength > 0.01): {100*sum(c > 0.01 for c in check)/len(check):.3f}% of cell samples, of which weakened by >0.1: {100*sum(c > 0.1 for c in check)/len(check):.3f}%")
print("\n## Area and weak lithosphere by category (mean over seeds)")
for t in times:
    A = agg[t]
    if not A["n"]: continue
    m = lambda k: sum(A[k]) / len(A[k])
    print(f"\nt={t}: weak (<0.75) {100*m('weak_share'):.0f}% of the planet; plume-reset cells {100*m('plume_share'):.1f}% "
          f"(of the weak lithosphere {100*m('plume_weak_of_weak'):.1f}%)")
    print(f"  continental origin {100*m('cont_area'):.0f}% of the planet: s>=0.95 on {100*m('cont_full'):.0f}%, orogenic>=0.25 on {100*m('cont_og'):.0f}%, strength p10/50/90 {pct(A['cont_s'])}")
    print(f"  continental thermotectonic deficit p10/50/90 {pct(A['cont_d'])}, keel p10/50/90 {pct(A['cont_k'])}")
    print(f"  weak only because of a plume reset: {100*m('plume_made'):.1f}% of the weak lithosphere")
    print(f"  {'category':10s} {'area%':>6s} {'weak%':>6s} {'weak-int%':>9s} {'deficit%':>8s}  strength p10/50/90")
    for c in CATS:
        print(f"  {c:10s} {100*m('area_'+c):6.1f} {100*m('weak_'+c):6.1f} {100*m('weakint_'+c):9.1f} {100*m('def_'+c):8.1f}  {pct(A['s_'+c])}")
    for g in ("s_orog>=.25", "s_fabric>=.25", "s_plume"):
        print(f"  {g:14s} n/seed {len(A[g])/len(A['n']):7.0f}  p10/50/90 {pct(A[g])}")
    if A["plume_gain"]:
        print(f"  plume reset lowers strength by p50/p90 {pct(A['plume_gain'], (50, 90))}")
print("\n## Continental collision-boundary cells")
for t in times:
    C = coll[t]
    if not C["all"]: continue
    f = lambda k: 100 * C[k] / max(C["all"], 1)
    print(f"t={t}: n={C['all']} full(>=0.95) {f('full'):.1f}% [upper {C['full_upper']}/{C['side_upper']}, lower {C['full_lower']}/{C['side_lower']}, "
          f"none {C['full_none']}/{C['side_none']}]; full: never orogenic {C['full_never']}, healed(>250 Myr) {C['full_healed']}, "
          f"recent {C['full_recent']}; median thickness of full {pct(coll_thick[t], (50,))} km; weak(<0.5) upper {C['weak_upper']} lower {C['weak_lower']}")
