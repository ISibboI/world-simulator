#!/usr/bin/env python3
"""Compare snapshot log metrics of two run directories (#141).

Usage: compare.py BASE NEW [TIMES...]  (each holds seed-S/log.txt). Prints per metric the
seed mean ± standard deviation and the mean paired difference (NEW − BASE) with its
standard error, at each time (default 500 1000).
"""
import math, os, re, statistics, sys, glob

NUM = r'([-+]?[0-9.]+(?:e[-+]?[0-9]+)?)'
METRICS = [
    ('land %', r't = {T}\.0 Myr .*?\| land +' + NUM + '%'),
    ('mean ocean age (Myr)', r't = {T}\.0 Myr .*?mean ocean age +' + NUM),
    ('mean plate speed (cm/yr)', r't = {T}\.0 Myr .*?mean speed +' + NUM),
    ('sea level dry offset (m)', r'sea level ' + NUM + r' m \(dry offset'),
    ('cont. flooded %', r'crust of continental origin .*? surface, ' + NUM + '% flooded'),
    ('freeboard (m)', r'freeboard ' + NUM + ' m'),
    ('global T (°C)', r'temperature global +' + NUM),
    ('pCO2 (bar)', r'    carbon: pCO₂ ' + NUM),
    ('ridge degassing (Tmol/yr)', r'    carbon: .*?\(ridges ' + NUM),
    ('seafloor sink (Tmol/yr)', r'    carbon: .*?seafloor ' + NUM + r'\)'),
    ('serpentinization H2 (Tmol/yr)', r'serpentinization H₂ ' + NUM),
    ('O2 seafloor sink capacity (Tmol/yr)', r'O₂ sinks .*?seafloor ' + NUM + ' of ' + NUM, 2),
    ('new sea floor mass (Gt/yr)', r'crust mass budget \(Gt/yr\): new sea floor ' + NUM),
    ('sea floor created (km2/yr)', r'sea floor production \(km²/yr\): kinematic ' + NUM + ', created ' + NUM, 2),
    ('ridge magma (km3/yr)', r'magmatism \(km³/yr\): ridges ' + NUM),
    ('new sea floor mean H (km)', r'mean thickness ' + NUM + ' km'),
    ('new sea floor < 5 km (%)', r'mean thickness [0-9.]+ km, ' + NUM + '% thinner than 5 km'),
    ('new sea floor < 2 km (%)', r'thinner than 5 km, ' + NUM + '% thinner than 2 km'),
    ('thin alteration steps', r'samples thinner than the alteration depth in ' + NUM + ' steps'),
    ('carbon closure residual (rel)', r'closure residual [-+0-9.e]+ mol \(' + NUM),
    ('relative boundary speed median', r'relative speed median ' + NUM),
]

def block(log, T):
    """The lines from the snapshot summary of time T to the next 'Finished' or summary."""
    lines = open(log, encoding='utf-8', errors='replace').read().split('\n')
    start = None
    for i, l in enumerate(lines):
        if re.search(rf'world_simulator: t = *{T}\.0 Myr', l):
            start = i
    if start is None:
        return ''
    out = [lines[start]]
    for l in lines[start + 1:]:
        if re.search(r'world_simulator: t = ', l) or 'Finished in' in l:
            break
        out.append(l)
    return '\n'.join(out)

def values(root, T):
    res = {}
    for log in sorted(glob.glob(os.path.join(root, 'seed-*', 'log.txt'))):
        seed = log.split(os.sep)[-2]
        b = block(log, T)
        for m in METRICS:
            name, pat = m[0], m[1].replace('{T}', ' *' + str(T))
            g = m[2] if len(m) > 2 else 1
            mm = re.search(pat, b)
            if mm:
                res.setdefault(name, {})[seed] = float(mm.group(g))
    return res

def runtime(root):
    out = {}
    for f in glob.glob(os.path.join(root, 'seed-*', 'seconds')):
        out[f.split(os.sep)[-2]] = float(open(f).read().strip())
    return out

def fmt(x):
    return f'{x:.4g}'

def main():
    base, new = sys.argv[1], sys.argv[2]
    times = [int(t) for t in sys.argv[3:]] or [500, 1000]
    for T in times:
        a, b = values(base, T), values(new, T)
        print(f'\n== t = {T} Myr ==   metric | base mean ± sd | new mean ± sd | paired diff ± se (n)')
        for m in METRICS:
            name = m[0]
            if name not in a and name not in b:
                continue
            av = a.get(name, {}); bv = b.get(name, {})
            def ms(d):
                v = list(d.values())
                if not v: return '–'
                return f'{fmt(statistics.mean(v))} ± {fmt(statistics.stdev(v)) if len(v) > 1 else 0}'
            seeds = sorted(set(av) & set(bv))
            diff = [bv[s] - av[s] for s in seeds]
            d = (f'{fmt(statistics.mean(diff))} ± {fmt(statistics.stdev(diff) / math.sqrt(len(diff)))} ({len(diff)})'
                 if len(diff) > 1 else '–')
            print(f'  {name:38s} | {ms(av):20s} | {ms(bv):20s} | {d}')
    ra, rb = runtime(base), runtime(new)
    print(f'\nruntime (s, mixed local/GitHub): base {statistics.mean(ra.values()):.0f}, new {statistics.mean(rb.values()):.0f}')

if __name__ == '__main__':
    main()
