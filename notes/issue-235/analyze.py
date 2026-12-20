#!/usr/bin/env python3
"""#235 evaluation: key numbers of run directories (seed-*/log.txt), mean ± SD over seeds.

usage: analyze.py [--until T] [--step S] LABEL=DIR [LABEL=DIR ...]

Per snapshot (every S Myr up to T): T_p, pCO₂, global temperature, sea level (dry offset), ocean
volume, flooded share of the continental crust, land, mantle carbon (N_m/N_ref), mantle sources
and deep ingassing, survived shares, surface carbon reservoirs, carbon closure; and from the
per-step "mantle water" lines, means over the 100 Myr before the snapshot: W_m, degassing,
regassing, retained share, the alternative regassings, mean T₇, ocean / start, water closure.
"""
import glob
import re
import statistics as st
import sys

NUM = r"([-+\d.eE]+|NaN|inf)"


def parse(log):
    snaps, steps = {}, {}
    t = None
    for line in open(log, errors="replace"):
        m = re.search(r"world_simulator: t = +([\d.]+) Myr \| continental +([\d.]+)% \| land +([\d.]+)%", line)
        if m:
            t = float(m.group(1))
            snaps[t] = {"cont": float(m.group(2)), "land": float(m.group(3))}
            continue
        m = re.search(r"mantle water: ([\d.e+-]+) kg \(([\d.]+) ppm.*degassing ([\d.e+-]+) kg/yr, regassing ([\d.e+-]+) "
                      r"\(subducted ([\d.e+-]+), retained ([\d.]+), limited ([\d.e+-]+)\) \| regassing with k_deep 0 "
                      r"([\d.e+-]+), 0.25 ([\d.e+-]+), fixed share ([\d.e+-]+), Magni ([\d.e+-]+) \| mean T₇ " + NUM +
                      r" °C \| sea floor by Φ[^:]*: ([\d.]+) / ([\d.]+) / ([\d.]+) / ([\d.]+) / ([\d.]+) km²/yr \| "
                      r"ocean ([\d.]+) of the start \| closure " + NUM + r".*time=([\d.]+)", line)
        if m:
            g = m.groups()
            keys = ["wm", "ppm", "deg", "reg", "sub", "ret", "lim", "reg0", "reg025", "regfix", "regmagni", "t7",
                    "phi1", "phi2", "phi3", "phi4", "phi5", "oceanratio", "wclosure"]
            steps[float(g[-1])] = {k: float(v) for k, v in zip(keys, g[:-1])}
            continue
        if t is None:
            continue
        r = snaps[t]
        m = re.search(r"mantle: T_p ([\d.]+)", line)
        if m:
            r["tp"] = float(m.group(1))
        m = re.search(r"sea level ([-+\d]+) m \(dry offset.*ocean volume ([\d.e+-]+) km³ \| crust of continental "
                      r"origin ([\d.]+)% of the surface, (\d+)% flooded", line)
        if m:
            r.update(zip(["sl", "vol", "origin", "flooded"], map(float, m.groups())))
        m = re.search(r"temperature global +([-\d.]+) °C", line)
        if m:
            r["temp"] = float(m.group(1))
        m = re.search(r"world_simulator:     carbon: pCO₂ ([\d.]+) bar.*sources ([\d.]+) Tmol/yr \(ridges ([\d.]+), "
                      r"arcs ([\d.]+), plumes ([\d.]+)", line)
        if m:
            r.update(zip(["pco2", "src", "ridges", "arcs", "plumes"], map(float, m.groups())))
        m = re.search(r"carbon reservoirs.*exogenic ([\d.]+), sediment carbonate ([\d.]+), altered sea floor ([\d.]+), "
                      r"in crust \(marble, wedges\) ([\d.]+).*closure residual " + NUM + r" mol \(" + NUM, line)
        if m:
            r.update(zip(["exo", "sed", "alt", "crust", "cres", "crel"], map(float, m.groups())))
        m = re.search(r"mantle carbon \(#235\): ([\d.e+-]+) mol \(([\d.]+) of N_ref.*from the mantle ([\d.]+) Tmol/yr, "
                      r"into it ([\d.]+) \(net ingassing ([-+\d.]+)\) \| survived decarbonation: altered crust ([\d.]+), "
                      r"carbonate ([\d.]+) \(Höning[^:]*: ([\d.]+)\)", line)
        if m:
            r.update(zip(["nm", "s", "out", "in", "net", "surv_alt", "surv_carb", "honing"], map(float, m.groups())))
        m = re.search(r"escape:.*lost so far ([\d.e+-]+) kg", line)
        if m:
            r["esc"] = float(m.group(1))
        m = re.search(r"mean speed +([\d.]+) cm/yr", line)
        if m:
            r["speed"] = float(m.group(1))
    # Means of the per-step water lines over the 100 Myr before each snapshot.
    for t, r in snaps.items():
        window = [v for s, v in steps.items() if t - 100 < s <= t]
        if window:
            for k in window[0]:
                vals = [w[k] for w in window if w[k] == w[k]]
                if vals:
                    r["w_" + k] = st.mean(vals)
            r["w_ocean_end"] = window[-1]["oceanratio"]
            r["w_wm_end"] = window[-1]["wm"]
            r["w_ppm_end"] = window[-1]["ppm"]
            r["w_closure_max"] = max(abs(w["wclosure"]) for w in window)
    return snaps


def main():
    args = sys.argv[1:]
    until, step = 1000.0, 100.0
    while args and args[0].startswith("--"):
        if args[0] == "--until":
            until = float(args[1])
        elif args[0] == "--step":
            step = float(args[1])
        args = args[2:]
    arms = {}
    for arg in args:
        label, root = arg.split("=", 1)
        arms[label] = [parse(log) for log in sorted(glob.glob(f"{root}/seed-*/log.txt"))]
    keys = ["tp", "pco2", "temp", "sl", "vol", "flooded", "land", "s", "out", "in", "net", "surv_alt", "surv_carb",
            "honing", "exo", "sed", "alt", "crust", "crel", "w_ppm_end", "w_deg", "w_reg", "w_ret", "w_reg0",
            "w_reg025", "w_regfix", "w_regmagni", "w_t7", "w_ocean_end", "w_closure_max", "w_phi1", "w_phi2",
            "w_phi3", "w_phi4", "w_phi5", "w_sub", "speed"]
    for label, seeds in arms.items():
        print(f"## {label} ({len(seeds)} seeds)")
        present = [k for k in keys if any(k in r for s in seeds for r in s.values())]
        print("t n " + " ".join(present))
        t = step
        while t <= until + 1e-9:
            rows = [s[t] for s in seeds if t in s]
            if rows:
                cells = []
                for k in present:
                    v = [r[k] for r in rows if k in r]
                    if v:
                        cells.append(f"{st.mean(v):.4g}±{st.pstdev(v):.2g}")
                    else:
                        cells.append("-")
                print(f"{t:.0f} {len(rows)} " + " ".join(cells))
            t += step
        print()


if __name__ == "__main__":
    main()
