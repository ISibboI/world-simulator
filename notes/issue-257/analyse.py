"""Summaries of the #257 runs (from #208 phase 2's analyse.py, plus the bottom water and the
box model's per-step line): per seed and snapshot, from the snapshot log lines.

Usage: python3 analyse.py DIR [DIR ...]  (DIR/seed-S/log.txt); prints means over seeds by time
and paired differences when two directories are given (second minus first)."""
import re, sys, os, statistics as st

PAT = {
    'T': r'    temperature global +([-\d.]+) °C, equator +([-\d.]+) °C, poles +([-\d.]+) °C .*permanently frozen +([\d.]+)% \| planetary albedo ([\d.]+) \| heat transport ([-+\d.]+)/([-+\d.]+) PW \(ocean at 20°N ([-+\d.]+), 20°S ([-+\d.]+)\) \| gyres (\d+) Sv(?:.*day ([\d.]+) h)?',
    'P': r'    land precipitation ([\d.]+) m/yr \(20–60° ([\d.]+) m/yr, (\d+)% of land below 0.25 m/yr\), runoff ([\d.]+) m/yr \| global precipitation ([\d.]+), evaporation ([\d.]+) m/yr \(clipped ([\d.]+)%\) \| ITCZ \[([-\d, ]+)\]',
    'C': r'    carbon: pCO₂ ([\d.]+) bar .*sources ([\d.]+) Tmol/yr .*sinks ([\d.]+) \(land ([\d.]+), seafloor ([\d.]+)\).*bottom water ([-\d.]+|NaN) °C',
    'R': r'closure residual ([-\d.e+]+) mol \(([-\d.e+]+) of',
    'O': r'\| ocean volume ([\d.e+]+) km³',
    'K': r'climate classes of land: A ([\d.]+)%, B ([\d.]+)%, C ([\d.]+)%, D ([\d.]+)%, E ([\d.]+)%',
}

DEEP = re.compile(r'deep ocean: bottom water ([-\d.]+) °C \(old diagnostic, SST poleward of \d+°: ([-\d.]+) °C\) \| overturning ([\d.]+) Sv.*source ([-\d.]+) °C, low latitudes ([-\d.]+) °C, their weight ([\d.]+) \| thermocline (\d+) m.*sensitivity ([-\d.]+) K/K.*time=([\d.]+)')

def parse(path):
    out = {k: [] for k in PAT}
    deep = {}
    for line in open(path, errors='replace'):
        m = DEEP.search(line)
        if m:
            g = [float(x) for x in m.groups()]
            deep[round(g[8])] = g
            continue
        for k, p in PAT.items():
            m = re.search(p, line)
            if m and (k != 'C' or 'INFO world_simulator:     carbon' in line):
                out[k].append(m.groups())
    n = min(len(out['T']), len(out['P']), len(out['C']))
    nan = float('nan')
    snaps = []
    for i in range(n):
        t = out['T'][i]; p = out['P'][i]; c = out['C'][i]
        itcz = [float(x) for x in p[7].split(',')]
        snaps.append(dict(
            glob=float(t[0]), eq=float(t[1]), pole=float(t[2]), grad=float(t[1]) - float(t[2]),
            ice=float(t[3]), alb=float(t[4]), htN=float(t[5]), htS=-float(t[6]),
            oceN=float(t[7]), oceS=-float(t[8]), gyre=float(t[9]),
            day=float(t[10]) if t[10] else 24.0,
            landP=float(p[0]), midP=float(p[1]), arid=float(p[2]), runoff=float(p[3]),
            gP=float(p[4]), gE=float(p[5]), clip=float(p[6]),
            itcz_spread=max(itcz) - min(itcz),
            pco2=float(c[0]), src=float(c[1]), sink=float(c[2]), land=float(c[3]), sea=float(c[4]),
            deep=float(c[5]),
            old=deep.get(round(i * INTERVAL), [nan] * 9)[1],
            psi=deep.get(round(i * INTERVAL), [nan] * 9)[2],
            Tsrc=deep.get(round(i * INTERVAL), [nan] * 9)[3],
            TL=deep.get(round(i * INTERVAL), [nan] * 9)[4],
            H=deep.get(round(i * INTERVAL), [nan] * 9)[6],
            sens=deep.get(round(i * INTERVAL), [nan] * 9)[7],
            ocean=float(out['O'][i][0]) if i < len(out['O']) else float('nan'),
            B=float(out['K'][i][1]) if i < len(out['K']) else float('nan'),
            E=float(out['K'][i][4]) if i < len(out['K']) else float('nan'),
        ))
    resid = float(out['R'][-1][1]) if out['R'] else float('nan')
    return snaps, resid

def load(d):
    seeds = {}
    for s in range(16):
        p = f'{d}/seed-{s}/log.txt'
        if os.path.exists(p):
            snaps, resid = parse(p)
            sec = open(f'{d}/seed-{s}/seconds').read().strip() if os.path.exists(f'{d}/seed-{s}/seconds') else 'nan'
            where = open(f'{d}/seed-{s}/where').read().strip() if os.path.exists(f'{d}/seed-{s}/where') else '?'
            seeds[s] = dict(snaps=snaps, resid=resid, sec=float(sec), where=where)
    return seeds

INTERVAL = 20.0
KEYS = ['day', 'glob', 'eq', 'pole', 'grad', 'ice', 'gyre', 'landP', 'gP', 'clip', 'pco2', 'land',
        'sea', 'src', 'deep', 'old', 'psi', 'Tsrc', 'TL', 'H', 'sens']

def window(snaps, lo, hi, interval):
    return [s for i, s in enumerate(snaps) if lo <= i * interval <= hi]

def mean_of(snaps, k):
    v = [s[k] for s in snaps if s[k] == s[k]]
    return st.mean(v) if v else float('nan')

def report(dirs, interval, windows):
    data = [load(d) for d in dirs]
    for d, seeds in zip(dirs, data):
        print(f'== {d}: {len(seeds)} seeds; runtime s', {s: (int(v["sec"]), v["where"]) for s, v in seeds.items()},
              'max |closure| %.1e' % max(abs(v['resid']) for v in seeds.values()))
        print('window  ' + ' '.join(f'{k:>7}' for k in KEYS))
        for lo, hi in windows:
            row = [st.mean(mean_of(window(v['snaps'], lo, hi, interval), k) for v in seeds.values()) for k in KEYS]
            print(f'{lo:>4}-{hi:<4}' + ' '.join(f'{x:7.3g}' for x in row))
    if len(data) == 2:
        a, b = data
        common = sorted(set(a) & set(b))
        print(f'== paired difference ({dirs[1]} − {dirs[0]}), mean [min, max] over {len(common)} seeds')
        for lo, hi in windows:
            parts = []
            for k in KEYS:
                diffs = [mean_of(window(b[s]['snaps'], lo, hi, interval), k) - mean_of(window(a[s]['snaps'], lo, hi, interval), k) for s in common]
                parts.append(f'{k} {st.mean(diffs):+.3g} [{min(diffs):+.2g},{max(diffs):+.2g}]')
            print(f'{lo}-{hi}: ' + ' | '.join(parts))

if __name__ == '__main__':
    args = sys.argv[1:]
    interval = 20.0
    if args and args[0].startswith('--interval='):
        interval = float(args.pop(0).split('=')[1])
    windows = [(0, 0), (20, 100), (100, 300), (300, 600), (600, 1000)]
    report(args, interval, windows)
