"""#249 area-weighted heat mixing: margin/rift depth and thermal ages from cell dumps, plus log metrics.
Usage: area.py NAME=RUNDIR ... (500-1000 Myr; per-seed means, then mean over seeds with bootstrap 95%)."""
import csv, sys, glob, os, re
import numpy as np
rng = np.random.default_rng(0)
def boot(v):
    v = np.array([x for x in v if np.isfinite(x)])
    if not len(v): return (np.nan,)*3
    m = [rng.choice(v, len(v)).mean() for _ in range(2000)]
    return v.mean(), np.percentile(m, 2.5), np.percentile(m, 97.5)
def mesh_nb(path):
    nb = []
    with open(path) as f:
        r = csv.reader(f); next(r)
        for row in r: nb.append([int(x) for x in row[4].split(';')])
    return nb
num = r'([-+]?[0-9.]+(?:e[-+]?[0-9]+)?)'
def logm(path):
    d = {}; t = None
    for line in open(path, errors='replace'):
        m = re.search(r'INFO world_simulator: t =\s+' + num + r' Myr .*?\|\s+(\d+) plates', line)
        if m:
            t = float(m.group(1)); d[t] = {'plates': int(m.group(2))}
            ml = re.search(r'\| land +' + num + '%', line)
            if ml: d[t]['land'] = float(ml.group(1))
            continue
        if t is None or t < 500: continue
        x = d[t]
        for k, pat in [('pco2', r'pCO₂ ' + num + ' bar'), ('temp', r'global +' + num + ' °C'),
                       ('v_oc', r'speed oceanic +' + num), ('v_co', r'continental +' + num + r', max'),
                       ('rms', r'RMS of plates > 1% +' + num), ('coll', r'collisions ' + num + ' km'),
                       ('sea', r'sea level ' + num + r' m \(dry'), ('felsic', r'crust mass \(Gt\):.*?felsic ' + num),
                       ('sed', r'crust mass \(Gt\):.*?sediment ' + num), ('carbon', r'closure residual ' + num),
                       ('land', r'\| land +' + num + '%'), ('sfmean', r'sea floor: mean age ' + num),
                       ('sf200', r'sea floor: mean age [0-9.]+ Myr, ≥ 200 Myr ' + num)]:
            mm = re.search(pat, line)
            if mm: x[k] = float(mm.group(1))
        if 'Finished in' in line: d['secs'] = float(re.search('Finished in ' + num, line).group(1))
    return d
out = {}
for arg in sys.argv[1:]:
    name, run = arg.split('=', 1); res = {}
    for sd in sorted(glob.glob(os.path.join(run, 'seed-*'))):
        nb = mesh_nb(os.path.join(sd, 'mesh.csv')); per = {}
        for p in sorted(glob.glob(os.path.join(sd, 'cells_*.csv'))):
            t = int(p[-9:-4])
            if t < 500: continue
            with open(p) as f:
                r = csv.reader(f); h = next(r); ix = {k: i for i, k in enumerate(h)}; data = list(r)
            col = lambda k: np.array([float(row[ix[k]]) if row[ix[k]] != '' else np.nan for row in data])
            cls, elev, ocean, plate, age, rifted, fa = col('cls'), col('elev'), col('ocean'), col('plate'), col('age'), col('rifted'), col('floor_age')
            sa, st, sr = col('strength_age'), col('strength'), col('strain')
            n = len(cls)
            nearcont = np.array([any(cls[m] == 0 and plate[m] == plate[c] for m in nb[c]) for c in range(n)])
            sea = ocean == 1
            yo = (cls == 2) & sea & (fa < 30)
            vals = {
                'young margin depth m (oceanic, <30 Myr, next to own continent)': -np.median(elev[yo & nearcont]) if (yo & nearcont).any() else np.nan,
                'young open floor depth m (oceanic <30 Myr, not at continent)': -np.median(elev[yo & ~nearcont]),
                'transitional next to continent, depth m': -np.median(elev[(cls == 1) & sea & nearcont]) if ((cls == 1) & sea & nearcont).any() else np.nan,
                'transitional thermal age Myr (median)': np.median(age[(cls == 1)]) if (cls == 1).any() else np.nan,
                'rifted continental (rifted>0.2) below sea: depth m': -np.median(elev[(cls == 0) & (rifted > 0.2) & sea]) if ((cls == 0) & (rifted > 0.2) & sea).any() else np.nan,
                'rifted continental thermal age Myr (median)': np.median(age[(cls == 0) & (rifted > 0.2)]) if ((cls == 0) & (rifted > 0.2)).any() else np.nan,
                'oceanic: thermal younger than floor age by >5 Myr, %': 100 * np.mean((age < fa - 5)[(cls == 2) & np.isfinite(fa)]),
                'oceanic: thermal older than floor age by >5 Myr, %': 100 * np.mean((age > fa + 5)[(cls == 2) & np.isfinite(fa)]),
                'mean sea depth m': -np.mean(elev[sea]),
                'continental: strength age < 100 Myr, %': 100 * np.mean(sa[cls == 0] < 100),
                'continental: mean strength': np.mean(st[cls == 0]),
                'continental: mean strain rate': np.mean(np.abs(sr[cls == 0])),
            }
            for k, v in vals.items(): per.setdefault(k, []).append(v)
        L = logm(os.path.join(sd, 'log.txt'))
        snaps = {k: v for k, v in L.items() if isinstance(k, float) and k >= 500}
        for k in ['plates', 'pco2', 'temp', 'v_oc', 'v_co', 'rms', 'coll', 'sea', 'land', 'sfmean', 'sf200']:
            per['log ' + k] = [s.get(k, np.nan) for s in snaps.values()]
        try:
            per['log felsic+sed Gt/yr 500-1000'] = [((L[1000.0]['felsic'] + L[1000.0]['sed']) - (L[500.0]['felsic'] + L[500.0]['sed'])) / 500e6]
        except KeyError: pass
        per['log carbon residual at 1000'] = [L.get(1000.0, {}).get('carbon', np.nan)]
        per['runtime s'] = [L.get('secs', np.nan)]
        for k, v in per.items(): res.setdefault(k, []).append(np.nanmean(v))
    out[name] = res
names = list(out); keys = list(out[names[0]])
print('| metric | ' + ' | '.join(names) + ' |'); print('|---|' + '---|' * len(names))
for k in keys:
    print(f'| {k} | ' + ' | '.join('{:.4g} [{:.4g}, {:.4g}]'.format(*boot(out[n].get(k, []))) for n in names) + ' |')
