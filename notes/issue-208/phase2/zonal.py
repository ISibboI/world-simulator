"""Zonal means of precipitation, P − E and land aridity from the cell dumps of two run
directories (DIR/seed-S/cells_TTTTT.csv), averaged over seeds and the given snapshot times.

Usage: python3 zonal.py MAIN_DIR BRANCH_DIR TIME [TIME ...]"""
import csv, sys, os, statistics as st

def zonal(path, bins):
    sums = {b: [0.0, 0.0, 0, 0, 0] for b in bins}  # precip, p−e, n, land n, dry land n
    with open(path) as f:
        for row in csv.DictReader(f):
            lat = float(row['lat'])
            b = min(int((lat + 90) // 5) * 5 - 90, 85)
            p = float(row['precip']); e = float(row['evap'])
            s = sums[b]
            s[0] += p; s[1] += p - e; s[2] += 1
            if float(row['elev']) >= 0:
                s[3] += 1
                if p < 0.25:
                    s[4] += 1
    return {b: (s[0] / max(s[2], 1), s[1] / max(s[2], 1), s[4] / s[3] if s[3] else float('nan')) for b, s in sums.items()}

def mean_profile(d, times, bins):
    profiles = []
    for s in range(16):
        for t in times:
            p = f'{d}/seed-{s}/cells_{t:05d}.csv'
            if os.path.exists(p):
                profiles.append(zonal(p, bins))
    out = {}
    for b in bins:
        vals = [pr[b] for pr in profiles]
        out[b] = tuple(st.mean(v[i] for v in vals if v[i] == v[i]) if any(v[i] == v[i] for v in vals) else float('nan') for i in range(3))
    return out, len(profiles)

if __name__ == '__main__':
    a, b = sys.argv[1], sys.argv[2]
    times = [int(t) for t in sys.argv[3:]]
    bins = list(range(-90, 90, 5))
    pa, na = mean_profile(a, times, bins)
    pb, nb = mean_profile(b, times, bins)
    print(f'zonal means over {na} / {nb} snapshots (seeds × times {times})')
    print('lat band | P main  P branch (m/yr) | P−E main  P−E branch | dry land share main  branch')
    for x in bins:
        print(f'{x:+4d}..{x+5:+4d} | {pa[x][0]:5.2f} {pb[x][0]:5.2f} | {pa[x][1]:+5.2f} {pb[x][1]:+5.2f} | {pa[x][2]:5.2f} {pb[x][2]:5.2f}')
