"""#144/#214: what the largest plate is made of (categories as in cells.py). usage: largest.py RUNDIR"""
import csv, sys, collections, importlib.util
spec = importlib.util.spec_from_file_location("c", __file__.replace("largest.py", "cells.py"))
root = sys.argv[1]
import math
def cat(r):
    s = float(r["strength"]); sa = float(r["strength_age"])
    if r["cls"] == "2": return "oc<50" if sa < 50 else ("oc50-100" if sa < 100 else "oc>100")
    if r["cls"] == "1": return "arc/trans"
    if s >= 0.95: return "c_full"
    return "c_orog" if float(r["orogenic"]) >= 0.25 else "c_other_weak"
for t in (500, 1000):
    tot = collections.Counter(); share = []
    for seed in range(8):
        cells = list(csv.DictReader(open(f"{root}/seed-{seed}/cells_{t:05d}.csv")))
        p = collections.Counter(r["plate"] for r in cells).most_common(1)[0][0]
        mine = [r for r in cells if r["plate"] == p]
        share.append(len(mine) / len(cells))
        tot.update(cat(r) for r in mine)
    n = sum(tot.values())
    print(f"t={t}: largest plate {100*min(share):.0f}–{100*max(share):.0f}% of the surface; made of " +
          ", ".join(f"{k} {100*v/n:.0f}%" for k, v in sorted(tot.items())))
for t in (500, 1000):
    s = []
    for seed in range(8):
        cells = list(csv.DictReader(open(f"{root}/seed-{seed}/cells_{t:05d}.csv")))
        p = collections.Counter(r["plate"] for r in cells).most_common(1)[0][0]
        s += sorted(float(r["strength"]) for r in cells if r["plate"] == p and r["cls"] == "0")
    s.sort(); q = lambda x: s[int(x * (len(s) - 1))]
    print(f"t={t}: continental cells of the largest plate, strength p10/25/50/75/90 {q(.1):.2f}/{q(.25):.2f}/{q(.5):.2f}/{q(.75):.2f}/{q(.9):.2f}")
