"""Histogram of path/aged codes of old sea floor (cls 2, ocean) in diag cell dumps."""
import csv, sys, glob, os
from collections import Counter
run = sys.argv[1]; t0, t1 = 500, 1000
tot = Counter(); agg = {}
for path in sorted(glob.glob(os.path.join(run, 'seed-*', 'cells_*.csv'))):
    t = int(path[-9:-4])
    if t < t0 or t > t1: continue
    with open(path) as f:
        r = csv.reader(f); h = next(r); ix = {k: i for i, k in enumerate(h)}
        for row in r:
            if row[ix['cls']] != '2' or row[ix['ocean']] != '1': continue
            age = float(row[ix['age']]); fel = float(row[ix['felsic']])
            tot['sf'] += 1
            for thr in (200, 300, 500):
                if age >= thr:
                    tot[f'ge{thr}'] += 1
                    key = (thr, 'hyb' if fel > 0.2 else 'maf', row[ix['path']], row[ix['aged']])
                    agg[key] = agg.get(key, 0) + 1
            if age > t + 180: tot['older_than_possible'] += 1
print(dict(tot))
for thr in (200, 300, 500):
    print(f'--- age >= {thr}: (felsic class, last birth op, aged-by) share of all sea floor %')
    items = sorted(((k, v) for k, v in agg.items() if k[0] == thr), key=lambda kv: -kv[1])
    for k, v in items[:15]:
        print(f'  {k[1]} path={k[2]} aged={k[3]}: {100*v/tot["sf"]:.3f}%  ({v})')
