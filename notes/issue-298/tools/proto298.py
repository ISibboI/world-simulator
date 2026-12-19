"""#298: static prototype of a lithospheric Moho geotherm on main's dumps.

Usage: python3 proto298.py RUN [--window 500 1000] [--km 3.0]

Per continental cell: steady Moho of main (basal flux + half-space of the strength age +
radiogenic) against a two-layer conductive lithosphere: crust (k 2.5, its radiogenic heat R)
over a mantle lid (k_m) to the base at T_L = T_s + (1330 - T_s) * scale at the depth
L = max(h, L_keel * min(1, sqrt(t / 100 Myr))) with L_keel = 110 + 140 * craton km.
q_m = (T_L - T_s - R/k) / (h/k + (L - h)/k_m); T_moho = T_s + q_m h/k + R/k (<= T_p).
"""
import sys, math, re, csv, statistics as st
from collections import defaultdict
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
import moho298 as m

args = sys.argv[1:]
window = (500.0, 1000.0); km = 3.0
if "--window" in args:
    i = args.index("--window"); window = (float(args[i+1]), float(args[i+2])); del args[i:i+3]
if "--km" in args:
    i = args.index("--km"); km = float(args[i+1]); del args[i:i+2]

def cell(x, t, tp):
    h = float(x["thick"]); f = float(x["felsic"])
    scale = (tp - m.TS) / (m.TREF - m.TS)
    mafic = m.MAFIC_A * m.rad_factor(t)
    sa = max(float(x["strength_age"]), 1.0)
    parts = [tuple(float(v) for v in p.split(":")) for p in x["layer_parts"].split(";")]
    lh = [float(v) * 1e-6 for v in x["layer_heat"].split(";")]
    decay = m.DECAY_SHARE * h * f
    top = fel = 0.0
    for (sh, *_), a in zip(parts, lh):
        th = sh * h; fel += th * a * (top + m.mean_depth(th, decay)); top += th
    R = (fel + mafic * (h*h - (h*f)**2) / 2) / m.K
    basal = scale * m.QB * h / m.K
    cool = (tp - m.TS) * math.erf(h / (2 * math.sqrt(m.KAPPA * sa * m.SPM)))
    old = min(m.TS + max(basal, cool) + R, tp)
    TL = m.TS + (1330 - m.TS) * scale
    keel = 110e3 + 140e3 * float(x["craton"])
    L = max(h + 1.0, keel * min(1.0, math.sqrt(sa / 100.0)))
    qm = max(TL - m.TS - R, 0.0) / (h / m.K + (L - h) / km)
    new = min(m.TS + qm * h / m.K + R, tp)
    return old, new, qm * 1e3, m.classify(x, t), h

for run in args:
    per = defaultdict(list)
    for sd in sorted(Path(run).glob("seed-*")):
        tps = m.parse_log(sd / "log.txt"); acc = defaultdict(list)
        for p in sorted(sd.glob("cells_*.csv")):
            t = float(re.search(r"cells_(\d+)", p.name).group(1))
            if not (window[0] <= t <= window[1]) or t not in tps: continue
            for x in csv.DictReader(open(p)):
                if x["cls"] != "0": continue
                o, n, q, c, h = cell(x, t, tps[t])
                b = "h<40" if h < 40e3 else ("h40-50" if h < 50e3 else "h>50")
                for k in ("all", c, b):
                    acc[k + " old"].append(o); acc[k + " new"].append(n); acc[k + " q_m"].append(q)
                    acc[k + " new>800"].append(1.0 if n > 800 else 0.0)
                    acc[k + " old>800"].append(1.0 if o > 800 else 0.0)
        for k, v in acc.items(): per[k].append(st.mean(v))
    for k in sorted(per):
        print(f"{k:16s} {st.mean(per[k]):8.2f} sd {st.stdev(per[k]):6.2f}")
