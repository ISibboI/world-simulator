#!/usr/bin/env python3
"""#272 step 1: sea-floor heat loss, mantle history, ridge production, area-age from a run dir."""
import csv, math, re, sys, glob, os, statistics as st
R = 6371e3
AREA = 4 * math.pi * R * R
def E(a):
    a = max(a, 0.0)
    if a <= 55: return 1020 * math.sqrt(a)
    return 1020 * math.sqrt(55) + 48 * (a - 55) + 96 / 0.0278 * (math.exp(-0.0278 * 55) - math.exp(-0.0278 * a))
def q(a, dt=1.0):  # W/m2 at reference
    return 1e-3 * (E(a) - E(a - dt)) / dt
num = r'([-\d.e+]+)'
def parse_log(path):
    out = {}; t = None
    for line in open(path):
        m = re.search(r't = +([\d.]+) Myr .*mean speed +([\d.]+)', line)
        if m: t = round(float(m.group(1))); out[t] = {'speed': float(m.group(2))}; continue
        if t is None: continue
        d = out[t]
        m = re.search(r'mantle: T_p ([\d.]+) .*radiogenic heat mantle ([\d.]+) TW.*core ([\d.]+) TW \| loss oceanic ([\d.]+) TW, continental ([\d.]+) TW.*oceanic crust ([\d.]+) km', line)
        if m: d.update(Tp=float(m.group(1)), Hm=float(m.group(2)), core=float(m.group(3)), Qo=float(m.group(4)), Qc=float(m.group(5)), hcrust=float(m.group(6)))
        m = re.search(r'trenches ([\d.]+) km, ridges ([\d.]+) km', line)
        if m and 'slab pull' in line: d.update(trench=float(m.group(1)), ridge=float(m.group(2)))
        m = re.search(r'speed oceanic +([\d.]+)', line)
        if m: d['vocean'] = float(m.group(1))
        m = re.search(r'new sea floor \+([\d.]+)', line)
        if m: d['newsf'] = float(m.group(1))
        m = re.search(r'magmatism \(km³/yr\): ridges ([\d.]+)', line)
        if m: d['ridgemag'] = float(m.group(1))
        m = re.search(r'plates > 1%: (\d+)', line)
        if m: d['plates1'] = int(m.group(1))
        m = re.search(r'(\d+) plates \(', line)
        if m: d['plates'] = int(m.group(1))
    return out
def parse_cells(path):
    n = 0; oc = []; cls = [0, 0, 0]
    for row in csv.DictReader(open(path)):
        n += 1; c = int(row['cls']); cls[c] += 1
        if c == 2: oc.append(float(row['age']))
    ca = AREA / n
    res = {'f_cont': cls[0] / n, 'f_trans': cls[1] / n, 'f_ocean': cls[2] / n}
    res['Qref_ocls'] = sum(q(a) for a in oc) * ca / 1e12
    res['prod10'] = sum(1 for a in oc if a < 10) * ca / 1e6 / 10e6  # km2/yr
    res['meanage'] = sum(oc) / len(oc)
    bins = [0] * 11
    for a in oc: bins[min(int(a // 20), 10)] += 1
    res['hist'] = [100 * b / len(oc) for b in bins]
    res['qmean_ocls'] = sum(q(a) for a in oc) / len(oc) * 1e3  # mW/m2
    return res
run = sys.argv[1]
rows = {}
for sd in sorted(glob.glob(os.path.join(run, 'seed-*'))):
    s = int(sd.split('-')[-1])
    log = parse_log(os.path.join(sd, 'log.txt'))
    for t, d in log.items():
        f = os.path.join(sd, 'cells_%05d.csv' % t)
        if os.path.exists(f) and 'Tp' in d: d.update(parse_cells(f))
        rows.setdefault(t, []).append(d)
keys = ['Tp', 'Qo', 'Qref', 'Qc', 'Hm', 'f_ocean', 'f_trans', 'f_cont', 'Qref_ocls', 'qmean_ocls', 'meanage', 'prod10', 'newsf', 'hcrust', 'ridge', 'trench', 'vocean', 'speed', 'plates', 'plates1']
print('t ' + ' '.join(keys))
for t in sorted(rows):
    ds = [d for d in rows[t] if 'Tp' in d]
    for d in ds:
        d['Qref'] = d['Qo'] / ((d['Tp'] - 10) / 1340)
    line = [str(t)]
    for k in keys:
        v = [d[k] for d in ds if k in d]
        line.append('%.4g±%.2g' % (st.mean(v), st.pstdev(v)) if v else 'NA')
    print(' '.join(line))
for t in sorted(rows):
    ds = [d for d in rows[t] if 'hist' in d]
    if ds: print(t, 'hist', ' '.join('%.1f' % st.mean(d['hist'][i] for d in ds) for i in range(11)))
