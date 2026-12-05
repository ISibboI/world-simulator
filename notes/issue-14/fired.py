"""#14 round 2: firings from the debug lines ('basin fired'): age, fill, size, rings; clock test.
Usage: fired.py RUNDIR [t0 t1]"""
import re, sys, os, glob
import numpy as np
run = sys.argv[1]
t0, t1 = (float(sys.argv[2]), float(sys.argv[3])) if len(sys.argv) > 3 else (0.0, 1000.0)
pat = re.compile(r'(\w+)=("?[^\s"]+"?)')
F = []; A = []
for p in sorted(glob.glob(os.path.join(run, 'seed-*', 'log.txt'))):
    for line in open(p, errors='replace'):
        if 'basins:' not in line:
            continue
        kv = {k: v.strip('"') for k, v in pat.findall(line)}
        try:
            t = float(kv['time'])
        except (KeyError, ValueError):
            continue
        if not t0 <= t <= t1:
            continue
        (F if 'basin fired' in line else A).append(kv)
def a(k, rs):
    return np.array([float(r[k]) for r in rs if k in r])
print(f'{run}: firings {len(F)}')
if F:
    age, fill, cells = a('age', F), a('bulk', F), a('cells', F)
    print('  age p10/50/90', np.round(np.percentile(age, [10, 50, 90])), '| fill km p10/50/90', np.round(np.percentile(fill, [10, 50, 90]) / 1e3, 1), '| cells p50/p90', np.percentile(cells, [50, 90]))
    print('  share fired with age >= 300:', round(float(np.mean(age >= 300)), 2), '| age < 200:', round(float(np.mean(age < 200)), 2))
    print('  spearman(age, fill) at firing', round(float(np.corrcoef(np.argsort(np.argsort(age)), np.argsort(np.argsort(fill)))[0, 1]), 2))
    if 'ring' in F[0]:
        print('  rings p50/p90', np.percentile(a('ring', F), [50, 90]))
    acts = {}
    for r in F:
        acts[r.get('action', '?')] = acts.get(r.get('action', '?'), 0) + 1
    print('  actions', acts)
