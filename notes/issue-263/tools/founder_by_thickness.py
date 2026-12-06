"""#263: instantaneous eclogite foundering rate of the cells in the dumps, binned by column
thickness (re-implements eclogite.rs with the default parameters; continental-origin cells).

Usage: python3 founder_by_thickness.py RUN_DIR"""
import csv, glob, math, sys
R, T0, MYR = 8.314, 273.15, 1e6 * 365.25 * 24 * 3600
CF = 0.63
AF = (0.9e-6 - (1 - CF) * 0.2e-6) / CF
AM = 0.2e-6
K = 2.5
def felsic_heat(A, h):
    if h <= 0: return 0.0
    d = 10 / (35 * CF) * h; x = h / d
    s = A * h / (d * (1 - math.exp(-x)))
    return s * d * d * (1 - math.exp(-x) * (1 + x))
def arr(E, T):
    return math.exp(min(E / R * (1 / (T + T0) - 1 / (800 + T0)), 200))
def rate(row):
    h = float(row["thick"]); f = float(row["felsic"]); rho = float(row["dens"]); sed = float(row["sed"])
    age = max(float(row["strength_age"]), 1.0) * MYR
    steady = 0.03 * h / K
    cool = 1340 * math.erf(h / (2 * math.sqrt(1e-6 * age)))
    hf = h * f
    T = min(10 + max(steady, cool) + (felsic_heat(AF, hf) + AM * (h * h - hf * hf) / 2) / K, 1350)
    P = 1.2e9 + 1e6 * (min(T, 1100) - 800)
    depth = max((P / 9.81 - sed * 2050) / rho, 0)
    ecl = min(h * (1 - f), max(h - depth, 0))
    if ecl <= 0: return 0.0, T
    tr = arr(250e3, T)
    td = (1 / 0.15) * 1e20 * arr(300e3, T) / (150 * 9.81 * ecl) / MYR
    return ecl * 2950 * (1 - math.exp(-1 / (tr + td))), T  # kg/m2 per Myr
bins = [0, 30, 35, 40, 45, 50, 55, 60, 100]
tot = [0.0] * (len(bins) - 1); n = [0] * (len(bins) - 1)
for f in sorted(glob.glob(f"{sys.argv[1]}/seed-*/cells_*.csv")):
    t = int(f.split("_")[-1].split(".")[0])
    if t < 500: continue
    for row in csv.DictReader(open(f)):
        if row["cls"] != "0": continue
        h = float(row["thick"]) / 1e3
        i = next(i for i in range(len(bins) - 1) if bins[i] <= h < bins[i + 1])
        r, _ = rate(row); tot[i] += r; n[i] += 1
s = sum(tot)
print("| thickness (km) | cells (share of continental) | share of foundering |")
print("|---|---|---|")
for i in range(len(tot)):
    print(f"| {bins[i]}–{bins[i+1]} | {100*n[i]/sum(n):.1f}% | {100*tot[i]/s:.1f}% |")
