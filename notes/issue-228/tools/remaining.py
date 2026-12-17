"""Thermal state of the remaining thick mafic columns and pooled land/thickness statistics (#228).

Usage: python3 remaining.py RUN_DIR...  Moho temperature and transition depth recomputed per
cell with the formulas of src/tectonics/eclogite.rs (defaults; sediment rock 2050 kg/m³)."""
import csv, glob, math, statistics as st, sys
MYR = 1e6 * 365.25 * 86400
def moho(h, felsic, age):
    steady = 0.030 * h / 2.5
    cooling = 1340 * math.erf(h / (2 * math.sqrt(1e-6 * max(age, 1) * MYR)))
    hf = h * felsic
    rf = 0.0
    if hf > 0:
        d = hf * 10 / 35; x = hf / d; a0 = 0.9e-6 * hf / (d * (1 - math.exp(-x)))
        rf = a0 * d * d * (1 - math.exp(-x) * (1 + x))
    return min(1350, 10 + max(steady, cooling) + (rf + 0.2e-6 * (h * h - hf * hf) / 2) / 2.5)
q = lambda v, p: sorted(v)[int(p * (len(v) - 1))]
for run in sys.argv[1:]:
    ages, temps, depths, land, cont = [], [], [], [], [0, 0, 0, 0]
    n = 0
    for f in glob.glob(run + "/seed-*/cells_0*.csv"):
        t = int(f[-9:-4])
        if t < 100:
            continue
        for r in csv.DictReader(open(f)):
            h, fe = float(r["thick"]), float(r["felsic"])
            if t >= 500:
                n += 1
                if r["ocean"] != "1":
                    land.append(float(r["elev"]))
                if fe > 0.5 and h > 20e3:
                    cont[0] += 1
                    cont[1] += 45e3 < h <= 50e3
                    cont[2] += h > 50e3
                    cont[3] += h > 55e3
            if h * (1 - fe) > 40e3:
                age = float(r["strength_age"])
                T = moho(h, fe, age)
                z = ((1.2e9 + 1e6 * (min(T, 1100) - 800)) / 9.81 - float(r["sed"]) * 2050) / float(r["dens"])
                ages.append(age); temps.append(T); depths.append(z / 1e3)
    print(f"== {run}")
    if ages:
        print(f"  > 40 km mafic cells: {len(ages)}; thermal age p10/50/90 {q(ages,.1):.0f}/{q(ages,.5):.0f}/{q(ages,.9):.0f} Myr; "
              f"Moho p10/50/90 {q(temps,.1):.0f}/{q(temps,.5):.0f}/{q(temps,.9):.0f} °C; hot (≥ 950 °C) {sum(T >= 950 for T in temps)/len(temps)*100:.0f}%; "
              f"transition depth median {q(depths,.5):.1f} km")
    print(f"  pooled land (≥ 500 Myr) p50/90/99: {q(land,.5):.0f}/{q(land,.9):.0f}/{q(land,.99):.0f} m")
    print(f"  of all cells (≥ 500 Myr): continental 45–50 km {cont[1]/n*100:.2f}%, > 50 km {cont[2]/n*100:.2f}%, > 55 km {cont[3]/n*100:.2f}%")
