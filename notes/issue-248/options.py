"""#14 options experiment (2026-12): summary of runs (ancient.json from ancient.py + log.txt).
Usage: options.py NAME=RUNDIR [NAME=RUNDIR ...]   (analysis window 500-1000 Myr)
Per-seed means over the snapshots, then the mean over seeds with a bootstrap 95% interval."""
import json, os, re, sys, glob
import numpy as np

rng = np.random.default_rng(0)

def boot(v):
    v = np.array([x for x in v if np.isfinite(x)])
    if len(v) == 0:
        return float('nan'), float('nan'), float('nan')
    means = [rng.choice(v, len(v)).mean() for _ in range(2000)]
    return v.mean(), np.percentile(means, 2.5), np.percentile(means, 97.5)

num = r'([-+]?[0-9.]+(?:e[-+]?[0-9]+)?)'

def parse_log(path, t0=500, t1=1000):
    snaps = {}; t = None; out = {}
    for line in open(path, errors='replace'):
        m = re.search(r'INFO world_simulator: t =\s+' + num + r' Myr \| continental +' + num + r'% \| land +' + num + r'%.*?\|\s+(\d+) plates \(\s*(\d+) born, (\d+) gone\)', line)
        if m:
            t = float(m.group(1)); snaps[t] = dict(land=float(m.group(3)), plates=int(m.group(4)), born=int(m.group(5)), gone=int(m.group(6)))
            continue
        if t is None:
            continue
        d = snaps[t]
        if 'collisions' in line and 'trenches' in line:
            m = re.search(r'collisions ' + num + ' km', line); d['collision_km'] = float(m.group(1))
            m = re.search(r'trenches ' + num + ' km', line); d['trench_km'] = float(m.group(1))
        if 'sea level' in line and 'sediment part' in line and 'dry offset' in line:
            d['sea_level'] = float(re.search(r'sea level ' + num, line).group(1))
            d['sed_part'] = float(re.search(r'sediment part ' + num, line).group(1))
        if 'crust of continental origin' in line and 'thickness' in line:
            mm = re.search(r'thickness ' + num + '/' + num + '/' + num + ' km', line)
            if mm:
                d['cont_thick'] = float(mm.group(2))
        if 'crust mass (Gt):' in line:
            d['felsic'] = float(re.search(r'felsic ' + num, line).group(1))
            d['sediment'] = float(re.search(r'sediment ' + num, line).group(1))
        if 'closure residual' in line:
            d['carbon_residual'] = float(re.search(r'closure residual ' + num, line).group(1))
            d['into_mantle'] = float(re.search(r'into the mantle ' + num, line).group(1))
        if 'mean ocean age' in line and 'INFO world_simulator: t =' in line:
            pass
        if 'trapped basins (#14' in line:
            d['basin'] = line.strip()
            for k, pat in [('fired', r'fired (\d+)'), ('closed', r'closed (\d+) \('), ('closed_cells', r'\((\d+) cells, crust'),
                           ('initiations', r'initiations (\d+)'), ('slabs', r'slabs (\d+)'), ('basin_seconds', r'\), ' + num + r' s$')]:
                m = re.search(pat, line.strip())
                if m:
                    d[k] = float(m.group(1))
        if 'Finished in' in line:
            out['seconds'] = float(re.search(r'Finished in ' + num, line).group(1))
        if 'ocean area by age' in line:
            m = re.search(r'sea floor: mean age ' + num, line); d['sf_mean_age'] = float(m.group(1))
        if 'sea floor production' in line:
            m = re.search(r'created ' + num, line); d['sf_production'] = float(m.group(1))
    w = {k: v for k, v in snaps.items() if t0 <= k <= t1}
    out['snaps'] = w
    return out

def per_seed_logs(run):
    res = {}
    for sd in sorted(glob.glob(os.path.join(run, 'seed-*'))):
        p = os.path.join(sd, 'log.txt')
        if os.path.exists(p):
            res[int(sd.split('-')[-1])] = parse_log(p)
    return res

rows = []
for arg in sys.argv[1:]:
    name, run = arg.split('=', 1)
    R = json.load(open(os.path.join(run, os.environ.get('OUT_NAME', 'ancient.json'))))
    by = {}
    for r in R:
        by.setdefault(r['seed'], []).append(r)
    seeds = sorted(by)
    def ps(f):
        return [np.nanmean([f(r) for r in by[s]]) for s in seeds]
    def pmax(f):
        return [np.nanmax([f(r) for r in by[s]]) for s in seeds]
    m = {}
    m['>=200 % sf'] = ps(lambda r: 100 * r['anc'] / r['sf'])
    m['>=300 % sf'] = ps(lambda r: 100 * (r['age_anc'][1] + r['age_anc'][2]) / r['sf'])
    m['>=500 % sf'] = ps(lambda r: 100 * r['age_anc'][2] / r['sf'])
    m['>=500 % sf, mafic only (felsic <= 0.2)'] = ps(lambda r: 100 * r['anc500_mafic'] / r['sf'] if 'anc500_mafic' in r else float('nan'))
    m['>=300 % sf, mafic only'] = ps(lambda r: 100 * r['anc300_mafic'] / r['sf'] if 'anc300_mafic' in r else float('nan'))
    m['oldest sea floor Myr'] = ps(lambda r: r['max_age'])
    m['oldest trapped basin (max cell) Myr'] = ps(lambda r: r['trapped']['max_age'])
    m['oldest trapped basin (max cell, worst snapshot) Myr'] = pmax(lambda r: r['trapped']['max_age'])
    m['oldest trapped basin (region mean) Myr'] = ps(lambda r: r['trapped']['max_mean_age'])
    m['trapped basins with mean age >= 400 (count)'] = ps(lambda r: r['trapped']['basins_over400'])
    m['trapped seas % sf'] = ps(lambda r: 100 * r['trapped']['cells'] / r['sf'])
    m['trapped seas < 123 cells % sf'] = ps(lambda r: 100 * r['trapped']['small_cells'] / r['sf'])
    m['trapped water (any crust) % of sea'] = ps(lambda r: 100 * r['water']['cells'] / r['water']['sea'] if 'water' in r else float('nan'))
    m['trapped water < 123 cells % of sea'] = ps(lambda r: 100 * r['water']['small_cells'] / r['water']['sea'] if 'water' in r else float('nan'))
    m['continental crust % surface (cells)'] = ps(lambda r: 100 * r['water']['continental'] / 40962 if 'water' in r else float('nan'))
    m['trapped seas mean age Myr'] = ps(lambda r: r['trapped']['mean_age'])
    m['trapped >= 300 Myr % sf'] = ps(lambda r: 100 * r['trapped']['ge300'] / r['sf'])
    m['oceanic sediment on >=200 basement %'] = ps(lambda r: 100 * r['sed_share_anc_basement'])
    m['oceanic sediment in trapped seas %'] = ps(lambda r: 100 * r['trapped']['sed_share'])
    m['abyssal >100 Myr median bulk m'] = ps(lambda r: r['old100_abyssal'][2])
    logs = per_seed_logs(run)
    def lg(f):
        v = []
        for s in seeds:
            L = logs.get(s)
            try:
                v.append(f(L))
            except Exception:
                v.append(float('nan'))
        return v
    def mean_snap(k):
        return lambda L: np.mean([d[k] for d in L['snaps'].values() if k in d])
    def at(k, t):
        return lambda L: L['snaps'][t][k]
    m['plates (mean)'] = lg(mean_snap('plates'))
    m['continental thickness median km'] = lg(mean_snap('cont_thick'))
    m['births 500-1000'] = lg(lambda L: at('born', 1000.0)(L) - at('born', 500.0)(L))
    m['deaths 500-1000'] = lg(lambda L: at('gone', 1000.0)(L) - at('gone', 500.0)(L))
    m['collision km (mean)'] = lg(mean_snap('collision_km'))
    m['land % (mean)'] = lg(mean_snap('land'))
    m['sea level m (mean)'] = lg(mean_snap('sea_level'))
    m['sediment part of sea level m at 1000'] = lg(at('sed_part', 1000.0))
    m['sediment part slope m/100 Myr'] = lg(lambda L: (at('sed_part', 1000.0)(L) - at('sed_part', 500.0)(L)) / 5)
    m['felsic+sediment Gt/yr 500-1000'] = lg(lambda L: ((at('felsic', 1000.0)(L) + at('sediment', 1000.0)(L)) - (at('felsic', 500.0)(L) + at('sediment', 500.0)(L))) / 500e6)
    m['carbon closure residual mol at 1000'] = lg(at('carbon_residual', 1000.0))
    m['sea-floor mean age (log)'] = lg(mean_snap('sf_mean_age'))
    m['basin fired by 1000'] = lg(lambda L: L['snaps'][1000.0].get('fired', 0.0))
    m['basin closed 500-1000'] = lg(lambda L: L['snaps'][1000.0].get('closed', 0.0) - L['snaps'][500.0].get('closed', 0.0))
    m['basin closed cells 500-1000'] = lg(lambda L: L['snaps'][1000.0].get('closed_cells', 0.0) - L['snaps'][500.0].get('closed_cells', 0.0))
    m['basin closed by 1000'] = lg(lambda L: L['snaps'][1000.0].get('closed', 0.0))
    m['basin initiations by 1000'] = lg(lambda L: L['snaps'][1000.0].get('initiations', 0.0))
    m['basin slabs by 1000'] = lg(lambda L: L['snaps'][1000.0].get('slabs', 0.0))
    m['basin analysis s'] = lg(lambda L: L['snaps'][1000.0].get('basin_seconds', 0.0))
    m['runtime s'] = lg(lambda L: L['seconds'])
    rows.append((name, len(seeds), m))

keys = list(rows[0][2].keys())
print('| metric | ' + ' | '.join(f'{n} ({k} seeds)' for n, k, _ in rows) + ' |')
print('|---|' + '---|' * len(rows))
for k in keys:
    cells = []
    for _, _, m in rows:
        mean, lo, hi = boot(m[k])
        fmt = '{:.3g}'
        cells.append(f'{fmt.format(mean)} [{fmt.format(lo)}, {fmt.format(hi)}]')
    print(f'| {k} | ' + ' | '.join(cells) + ' |')
if '--seeds' in os.environ.get('OPTIONS_FLAGS', ''):
    for n, _, m in rows:
        print(n, {k: [round(x, 3) for x in v] for k, v in m.items()})
