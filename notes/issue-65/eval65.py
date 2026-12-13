"""#65 evaluation: per-seed metrics over snapshots 500..1000 Myr, main vs branch.

usage: python3 eval65.py BASE_DIR[:A-B] NEW_DIR[:A-B] [BASE2 NEW2 ...] -- each DIR holds seed-S/ with
cells_*.csv and log.txt (runs with --cell-dump --snapshot-interval 100).
Paired exact sign-flip permutation test over the seeds (per-seed means first), Holm-corrected
over the side-effect metrics.
"""
import csv, itertools, math, re, statistics as st, sys

TIMES = [500, 600, 700, 800, 900, 1000]


def cells_metrics(path):
    sea, land = {}, []
    trop_season, extra_season, trop_p, land_p = [], [], [], []
    for r in csv.DictReader(open(path)):
        lat, elev, lake = float(r['lat']), float(r['elev']), float(r['lake'])
        t, ocean = float(r['t_annual']), r['ocean'] == '1'
        if ocean:
            if abs(lat) < 25:
                sea.setdefault(math.floor(lat / 5), []).append(t)
            continue
        if elev < 0 or lake > 0:
            continue
        p = float(r['precip'])
        land_p.append(p)
        season = abs(float(r['t_jul']) - float(r['t_jan']))
        if abs(lat) < 25:
            trop_p.append(p)
            if elev < 300:
                land.append((math.floor(lat / 5), t, r['coast'] != '0'))
            if 10 <= abs(lat) < 25 and elev < 300:
                trop_season.append(season)
        if 40 <= abs(lat) < 60 and elev < 500 and r['coast'] == '0':
            extra_season.append(season)
    means = {b: st.mean(v) for b, v in sea.items() if len(v) > 5}
    gap = [(t - means[b], c) for b, t, c in land if b in means]
    m = lambda v: st.mean(v) if v else float('nan')
    # Spread of the sea surface along each 5° band (cell-weighted mean of the band std).
    spread = [(len(v), st.pstdev(v)) for v in sea.values() if len(v) > 5]
    return {
        'trop_sea': m([t for v in sea.values() for t in v]),
        'trop_lowland': m([t for _, t, _ in land]),
        'sst_band_std': sum(n * s for n, s in spread) / sum(n for n, _ in spread),
        'gap': m([g for g, _ in gap]),
        'gap_coast': m([g for g, c in gap if c]),
        'gap_inland': m([g for g, c in gap if not c]),
        'trop_season': m(trop_season),
        'extra_season': m(extra_season),
        'trop_land_precip': m(trop_p),
        'land_precip': m(land_p),
    }


def log_metrics(path):
    climate, carbon, koppen, snow = [], [], [], []
    snapshot_time = None
    for line in open(path, encoding='utf-8', errors='replace'):
        tm = re.search(r'time=([\d.]+)', line)
        t = float(tm.group(1)) if tm else None
        m = re.search(r't = +([\d.]+) Myr \|', line)
        if m:
            snapshot_time = float(m.group(1))
        m = re.search(r'climate: mean (-?[\d.]+) °C, permanent ice ([\d.]+)%', line)
        if m and t is not None and 500 <= t <= 1000:
            climate.append((float(m.group(1)), float(m.group(2))))
        m = re.search(r'carbon: pCO₂ ([\d.]+) bar.*sources ([\d.]+) Tmol/yr.*sinks [\d.]+ \(land ([\d.]+), '
                      r'seafloor ([\d.]+)\).*weathering intensity ([\d.]+)', line)
        if m and t is not None and 500 <= t <= 1000:
            carbon.append(tuple(float(x) for x in m.groups()))
        in_window = snapshot_time is not None and 500 <= snapshot_time <= 1000
        m = re.search(r'climate classes of land: A ([\d.]+)%, B ([\d.]+)%, C ([\d.]+)%, '
                      r'D ([\d.]+)%, E ([\d.]+)%', line)
        if m and in_window:
            koppen.append(tuple(float(x) for x in m.groups()))
        m = re.search(r'snow on land: cover north Jan/Apr/Jul/Oct (-?[\d.]+)/.*perennial ([\d.]+)% '
                      r'of land', line)
        if m and in_window:
            snow.append((float(m.group(1)), float(m.group(2))))
    col = lambda rows, i: st.mean(r[i] for r in rows) if rows else float('nan')
    return {
        'mean_T': col(climate, 0),
        'perm_ice': col(climate, 1),
        'pCO2': col(carbon, 0),
        'degassing': col(carbon, 1),
        'land_sink': col(carbon, 2),
        'seafloor_sink': col(carbon, 3),
        'weathering_int': col(carbon, 4),
        **{f'koppen_{g}': col(koppen, i) for i, g in enumerate('ABCDE')},
        'snow_N_jan': col(snow, 0),
        'perennial_snow': col(snow, 1),
    }


def seed_metrics(d, s):
    rows = []
    for t in TIMES:
        try:
            rows.append(cells_metrics(f'{d}/seed-{s}/cells_{t:05d}.csv'))
        except FileNotFoundError:
            pass
    out = {k: st.mean(r[k] for r in rows) for k in rows[0]} if rows else {}
    out.update(log_metrics(f'{d}/seed-{s}/log.txt'))
    return out


def sign_flip(diffs):
    observed = abs(sum(diffs))
    count = total = 0
    for signs in itertools.product((1, -1), repeat=len(diffs)):
        total += 1
        count += abs(sum(s * d for s, d in zip(signs, diffs))) >= observed - 1e-12
    return count / total  # exact: 2^n patterns (65536 for 16 seeds)


def main():
    # Pairs of directories (main, branch), each with its own seeds: DIR or DIR:FIRST-LAST.
    def dirs(arg):
        d, _, r = arg.partition(':')
        lo, hi = map(int, (r or '0-7').split('-'))
        return [(d, s) for s in range(lo, hi + 1)]
    pairs = [(dirs(sys.argv[i]), dirs(sys.argv[i + 1])) for i in range(1, len(sys.argv) - 1, 2)]
    left = [x for p in pairs for x in p[0]]
    right = [x for p in pairs for x in p[1]]
    a = [seed_metrics(d, s) for d, s in left]
    b = [seed_metrics(d, s) for d, s in right]
    seeds = range(len(a))
    keys = list(a[0])
    print(f'{"metric":18} {"main":>9} {"branch":>9} {"diff":>8} {"diff range":>17} {"p":>6} {"Holm":>6}')
    results = []
    for k in keys:
        x, y = [r[k] for r in a], [r[k] for r in b]
        d = [q - p for p, q in zip(x, y)]
        results.append((k, st.mean(x), st.mean(y), st.mean(d), min(d), max(d), sign_flip(d)))
    # Holm over all but the gap metrics (side effects).
    side = sorted((r[6], i) for i, r in enumerate(results) if not r[0].startswith('gap'))
    holm = {}
    running = 0.0
    for rank, (p, i) in enumerate(side):
        running = max(running, min(1.0, p * (len(side) - rank)))
        holm[i] = running
    for i, (k, x, y, d, lo, hi, p) in enumerate(results):
        h = f'{holm[i]:.3f}' if i in holm else '-'
        print(f'{k:18} {x:9.3f} {y:9.3f} {d:+8.3f} {lo:+8.3f}..{hi:+8.3f} {p:6.3f} {h:>6}')
    print('\nper seed (main | branch): gap, gap_inland, trop_season, mean_T, pCO2')
    for s in seeds:
        f = lambda r: ' '.join(f'{r[k]:7.2f}' for k in ('gap', 'gap_inland', 'trop_season', 'mean_T', 'pCO2'))
        print(s, f(a[s]), '|', f(b[s]))


if __name__ == '__main__':
    main()
