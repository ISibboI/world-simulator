#!/usr/bin/env python3
"""Crustal thickness statistics from `--cell-dump` runs (#141).

Usage: analyse.py RUNDIR [RUNDIR ...]   (each RUNDIR holds seed-S/cells_TTTTT.csv,
boundaries_TTTTT.csv and mesh.csv). Pools all seeds per snapshot time.
"""
import csv, glob, math, os, sys
from collections import defaultdict

def pct(values, ps=(1, 5, 25, 50, 75, 95, 99)):
    v = sorted(values)
    if not v:
        return [float('nan')] * len(ps)
    return [v[min(len(v) - 1, int(round(p / 100 * (len(v) - 1))))] for p in ps]

def fmt(xs, d=1):
    return ' / '.join(f'{x:.{d}f}' for x in xs)

def load_mesh(path):
    nb = {}
    with open(path) as f:
        for row in csv.DictReader(f):
            nb[int(row['cell'])] = [int(n) for n in row['neighbors'].split(';')]
    return nb

def bfs_distance(nb, sources, limit=30):
    dist = {c: 0 for c in sources}
    frontier = list(sources)
    for d in range(1, limit + 1):
        nxt = []
        for c in frontier:
            for n in nb[c]:
                if n not in dist:
                    dist[n] = d
                    nxt.append(n)
        frontier = nxt
    return dist

def bfs_label(nb, sources, limit=3):
    """Nearest-source label (multi-source BFS): {cell: label} within `limit` rings."""
    label = dict(sources)
    frontier = list(sources)
    for _ in range(limit):
        nxt = []
        for c in frontier:
            for n in nb[c]:
                if n not in label:
                    label[n] = label[c]
                    nxt.append(n)
        frontier = nxt
    return label

RATE_BINS = [(0, 1), (1, 2), (2, 3), (3, 5), (5, 99)]

def main(dirs):
    seeds = sorted(d for root in dirs for d in glob.glob(os.path.join(root, 'seed-*')))
    times = sorted({int(os.path.basename(p)[6:11]) for s in seeds for p in glob.glob(os.path.join(s, 'cells_*.csv'))})
    nb = None
    print(f'seeds: {len(seeds)}; times: {times}')
    ocean_age_bins = [(0, 10), (10, 30), (30, 60), (60, 100), (100, 200), (200, 1e9)]
    for t in times:
        oc, tr, co, co_moho = [], [], [], []
        oc_age = defaultdict(list)
        oc_tail = defaultdict(int)
        co_tail = defaultdict(int)
        co_by_ring = defaultdict(list)
        rates = []  # (full spreading rate cm/yr) per ridge record
        young_by_rate = defaultdict(list)
        n_cells = 0
        for s in seeds:
            path = os.path.join(s, f'cells_{t:05d}.csv')
            if not os.path.exists(path):
                continue
            if nb is None:
                nb = load_mesh(os.path.join(s, 'mesh.csv'))
            rows = list(csv.DictReader(open(path)))
            n_cells += len(rows)
            cls = {int(r['cell']): int(r['cls']) for r in rows}
            # Distance (cells) from cells that are not of continental origin.
            coast = bfs_distance(nb, [c for c, k in cls.items() if k != 0])
            # Distance (cells) from ridge and trench records.
            bpath = os.path.join(s, f'boundaries_{t:05d}.csv')
            ridge, trench = [], []
            ridge_rate = {}
            if os.path.exists(bpath):
                for b in csv.DictReader(open(bpath)):
                    if b['kind'] == 'r':
                        ridge.append(int(b['cell']))
                        rates.append(-float(b['conv']))
                        c0 = int(b['cell'])
                        ridge_rate[c0] = max(ridge_rate.get(c0, -99), -float(b['conv']))
                    elif b['kind'] == 't':
                        trench.append(int(b['cell']))
            dridge = bfs_distance(nb, ridge, 5)
            rate_at = bfs_label(nb, ridge_rate, 2)
            dtrench = bfs_distance(nb, trench, 3)
            for r in rows:
                c = int(r['cell'])
                h = float(r['thick']) / 1e3
                k = int(r['cls'])
                if k == 2:
                    oc.append(h)
                    age = float(r['floor_age']) if r.get('floor_age') not in (None, '') else float(r['age'])
                    if age < 5 and c in rate_at:
                        for lo, hi in RATE_BINS:
                            if lo <= rate_at[c] < hi:
                                young_by_rate[(lo, hi)].append(h)
                    for lo, hi in ocean_age_bins:
                        if lo <= age < hi:
                            oc_age[(lo, hi)].append(h)
                    if h > 7.5:
                        oc_tail['>7.5'] += 1
                        if float(r['felsic']) > 0.05: oc_tail['>7.5 felsic>0.05 (arc/flow)'] += 1
                        if float(r['meta']) > 100: oc_tail['>7.5 metasediment>100 m'] += 1
                        if c in dtrench: oc_tail['>7.5 within 3 cells of trench'] += 1
                    if h < 6.95:
                        oc_tail['<6.95'] += 1
                        if c in dridge: oc_tail['<6.95 within 5 cells of ridge'] += 1
                elif k == 1:
                    tr.append(h)
                else:
                    co.append(h)
                    co_moho.append(h + float(r['bulk']) / 1e3)
                    ring = min(coast.get(c, 99), 10)
                    co_by_ring[ring].append(h)
                    if h < 20:
                        co_tail['<20'] += 1
                        if float(r['rifted']) > 0.05: co_tail['<20 rifted'] += 1
                        if coast.get(c, 99) <= 2: co_tail['<20 within 2 cells of non-continental'] += 1
                    if h > 45:
                        co_tail['>45'] += 1
                        if r['orogeny'] != '': co_tail['>45 orogeny-marked'] += 1
                        if c in dtrench: co_tail['>45 within 3 cells of trench'] += 1
        if not n_cells:
            continue
        print(f'\n== t = {t} Myr ({n_cells} cells) ==')
        print(f'shares: oceanic {len(oc)/n_cells:.3f}, transitional {len(tr)/n_cells:.3f}, continental origin {len(co)/n_cells:.3f}')
        print('percentiles p1/p5/p25/p50/p75/p95/p99 (km)')
        print(f'  oceanic       {fmt(pct(oc))}   mean {sum(oc)/max(1,len(oc)):.2f}')
        print(f'  transitional  {fmt(pct(tr))}')
        print(f'  continental   {fmt(pct(co))}   mean {sum(co)/max(1,len(co)):.2f}')
        print(f'  cont.+sed     {fmt(pct(co_moho))}   mean {sum(co_moho)/max(1,len(co_moho)):.2f}')
        mafic_all = oc + tr
        print(f'  ocean+trans   {fmt(pct(mafic_all))}  (share >12 km {sum(h>12 for h in mafic_all)/max(1,len(mafic_all)):.3f}, >15 km {sum(h>15 for h in mafic_all)/max(1,len(mafic_all)):.3f})')
        print('  oceanic by sea-floor age (Myr): n, p5/p50/p95, mean')
        for b in ocean_age_bins:
            v = oc_age[b]
            if v:
                print(f'    {b[0]:>4}-{b[1] if b[1] < 1e8 else "":<4} {len(v):6d}  {fmt(pct(v,(5,50,95)),2)}  {sum(v)/len(v):.2f}')
        if young_by_rate:
            print('  oceanic crust < 5 Myr within 2 cells of a ridge, by its full rate (cm/yr): n, p5/p50/p95, mean')
            for b in RATE_BINS:
                v = young_by_rate[b]
                if v:
                    print(f'    {b[0]:>2}-{b[1]:<3} {len(v):6d}  {fmt(pct(v,(5,50,95)),2)}  {sum(v)/len(v):.2f}')
        print('  oceanic tails (cells):', dict(oc_tail))
        print('  continental tails (cells):', dict(co_tail))
        print('  continental by distance (cells) from non-continental crust: ring n p10/p50/p90')
        for ring in sorted(co_by_ring):
            v = co_by_ring[ring]
            print(f'    {ring:>2}{"+" if ring == 10 else " "} {len(v):6d}  {fmt(pct(v,(10,50,90)))}')
        if rates:
            rs = sorted(rates)
            tot = sum(max(0, x) for x in rs)
            print(f'  ridge records {len(rs)}: full rate p10/p50/p90 {fmt(pct(rs,(10,50,90)),2)} cm/yr')
            for lo, hi in [(-99, 0), (0, 1.2), (1.2, 2), (2, 5.5), (5.5, 8), (8, 99)]:
                sel = [x for x in rs if lo <= x < hi]
                print(f'    {lo:>5}-{hi:<4} cm/yr: {len(sel)/len(rs):.3f} of length, {sum(max(0,x) for x in sel)/max(tot,1e-9):.3f} of production')

if __name__ == '__main__':
    main(sys.argv[1:])
