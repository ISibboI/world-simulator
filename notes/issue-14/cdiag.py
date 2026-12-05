"""#14 options: force analysis of trapped basins from the debug log lines (target `basins`).
Usage: cdiag.py RUNDIR [t0 t1]   (default 500-1000 Myr)"""
import re, sys, os, glob
import numpy as np

run = sys.argv[1]
t0, t1 = (float(sys.argv[2]), float(sys.argv[3])) if len(sys.argv) > 3 else (500.0, 1000.0)
F = 5e13
pat = re.compile(r'(\w+)=([^\s]+)')
recs = []; fired = []
for p in sorted(glob.glob(os.path.join(run, 'seed-*', 'log.txt'))):
    seed = int(p.split('/')[-2].split('-')[1])
    for line in open(p, errors='replace'):
        if 'basins:' not in line:
            continue
        kv = dict(pat.findall(line))
        try:
            d = {k: (float(v) if k not in ('enclosed', 'action') else v) for k, v in kv.items()}
        except ValueError:
            continue
        d['seed'] = seed
        if not (t0 <= d.get('time', -1) <= t1):
            continue
        (fired if 'basin fired' in line else recs).append(d)

def arr(k, rs):
    return np.array([r[k] for r in rs])

print(f'{len(recs)} basin analyses, {len(fired)} firings, seeds {sorted(set(r["seed"] for r in recs))}')
groups = {
    'all trapped': recs,
    '< 123 cells': [r for r in recs if r['cells'] < 123],
    '>= 123 cells': [r for r in recs if r['cells'] >= 123],
    '< 123 cells, mean age >= 300': [r for r in recs if r['cells'] < 123 and r['age'] >= 300],
    'mean age >= 300 (any size)': [r for r in recs if r['age'] >= 300],
    'mean age < 200': [r for r in recs if r['age'] < 200],
}
for name, rs in groups.items():
    if not rs:
        print(name, 'none'); continue
    ov = arr('overload', rs)
    wl, wb = arr('work_loads', rs), arr('work_buoyancy', rs)
    d, dm = arr('dissipation', rs), arr('margin_dissipation', rs)
    work = wl + wb
    margin_only = work / np.maximum(dm, 1e-300)
    print(f'== {name}: n {len(rs)}')
    print('   overload p50/p90/p99/max', np.round(np.percentile(ov, [50, 90, 99, 100]), 4))
    print('   share with overload >= 1, 0.5, 0.2, 0.1, 0.05:', [round(float(np.mean(ov >= x)), 4) for x in (1, 0.5, 0.2, 0.1, 0.05)])
    # The strength at which a share q of the analyses would fire (overload ∝ 1/F).
    for q in (0.5, 0.1, 0.01):
        print(f'   F at which {int(q*100)}% would fire: {F * np.percentile(ov, 100 * (1 - q)):.2e} N/m')
    print('   buoyancy share of the work p50', round(float(np.median(wb / np.where(work != 0, work, np.nan))), 3),
          '| loads share p50', round(float(np.median(wl / np.where(work != 0, work, np.nan))), 3))
    print('   margin share of the dissipation p50', round(float(np.median(dm / d)), 3))
    print('   margin-only ratio p50/p90/max (upper bound)', np.round(np.percentile(margin_only, [50, 90, 100]), 3))
    print('   compression > 0 share', round(float(np.mean(arr('compression', rs) > 0)), 3))
    print('   mean age / bulk km / cells (median)', round(float(np.median(arr('age', rs)))), round(float(np.median(arr('bulk', rs))) / 1e3, 2), int(np.median(arr('cells', rs))))
# What raises the overload: rank correlations.
def rank(v):
    return np.argsort(np.argsort(v))
ov = arr('overload', recs)
for k in ('age', 'bulk', 'cells', 'compression', 'land'):
    v = arr(k, recs)
    print(f'spearman(overload, {k}) = {np.corrcoef(rank(ov), rank(v))[0, 1]:.3f}')
if fired:
    print('fired:', len(fired), 'overload mean', np.mean(arr('overload', fired)), 'age mean', np.mean(arr('age', fired)),
          'cells median', np.median(arr('cells', fired)), 'bulk km mean', np.mean(arr('bulk', fired)) / 1e3)
    acts = {}
    for r in fired:
        acts[r.get('action', '?')] = acts.get(r.get('action', '?'), 0) + 1
    print('actions', acts)
