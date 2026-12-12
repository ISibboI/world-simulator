"""SST spread along 5° bands (|lat| < 25°) by distance from land, per seed, 500..1000 Myr.

usage: python3 sst_spread.py RUNDIR [RUNDIR2] -- prints the mean within-band std of the annual
sea surface for all sea cells and for sea cells > 500 / > 1000 km from any land.
"""
import sys
import numpy as np
from scipy.spatial import cKDTree

R = 6371.0


def xyz(lat, lon):
    la, lo = np.radians(lat), np.radians(lon)
    return np.c_[np.cos(la) * np.cos(lo), np.cos(la) * np.sin(lo), np.sin(la)]


def spread(path):
    d = np.genfromtxt(path, delimiter=',', names=True)
    ocean = d['ocean'] == 1
    trop = np.abs(d['lat']) < 25
    pts = xyz(d['lat'], d['lon'])
    tree = cKDTree(pts[~ocean])
    dist, _ = tree.query(pts[ocean & trop])
    dist = 2 * R * np.arcsin(np.clip(dist / 2, 0, 1))
    t = d['t_annual'][ocean & trop]
    band = np.floor(d['lat'][ocean & trop] / 5)
    out = []
    for far in (0, 500, 1000):
        s, n = 0.0, 0
        for b in np.unique(band):
            m = (band == b) & (dist > far)
            if m.sum() > 5:
                s += m.sum() * t[m].std()
                n += m.sum()
        out.append(s / n)
    return out


for run in sys.argv[1:]:
    per_seed = []
    for seed in range(8):
        v = [spread(f'{run}/seed-{seed}/cells_{t:05d}.csv') for t in (500, 600, 700, 800, 900, 1000)]
        per_seed.append(np.mean(v, axis=0))
    per_seed = np.array(per_seed)
    print(run, 'all / >500 km / >1000 km from land:',
          ' '.join(f'{m:.2f}' for m in per_seed.mean(axis=0)),
          '| per seed (all):', ' '.join(f'{x:.2f}' for x in per_seed[:, 0]))
