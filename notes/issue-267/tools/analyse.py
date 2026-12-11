"""#267 (from #263's tool): compares runs (8 seeds x 1000 Myr, snapshots and cell dumps every 100 Myr).

Usage: python3 analyse.py RUN_DIR...   (each with seed-*/log.txt, seed-*/cells_*.csv, seconds)

Log metrics: per seed the mean over the snapshots 500-1000 Myr, then mean [min..max] over seeds.
Dump metrics: pooled over seeds and the dumps 500-1000 Myr unless noted. "Continental" = cell
class 0 (`Crust::is_continental_origin`; transitional = class 1), the same test on every branch The felsic
column is the true felsic mass fraction on the branch and the continental-type share on main
(1.0 = continental crust), so felsic figures are given as both."""
import csv, math, re, statistics as st, sys
from pathlib import Path

LOG = {
    "land %": r"\| land +([\d.]+)%",
    "continental % (log)": r"\| continental +([\d.]+)%",
    "T °C": r"temperature global +([-\d.]+) °C",
    "pCO2 bar": r"carbon: pCO₂ ([\d.]+) bar",
    "sea level m": r"sea level ([+-]\d+) m \(dry",
    "plates": r"\| (\d+) plates",
    "speed cm/yr": r"mean speed +([\d.]+) cm/yr",
    "ocean age Myr": r"mean ocean age +([\d.]+) Myr",
    "highest land m": r"elevation +-?\d+ m \.\. +(\d+) m",
    "land mean m": r"land mean +(-?\d+) m",
    "arcs Gt/yr": r"arcs ([+-][\d.]+), LIPs",
    "collision stacked Gt/yr": r"collision stacked ([+-][\d.]+)",
    "subducted transitional Gt/yr": r"subducted transitional ([+-][\d.]+)",
    "eclogite foundering Gt/yr": r"eclogite foundering ([+-][\d.]+)",
    "additions lost Gt/yr": r"additions lost ([+-][\d.]+)",
    "foundering continental Gt/yr": r"foundering from continental crust ([-\d.]+) Gt",
    "arc cumulates (implied) Gt/yr": r"arc cumulates foundered \(implied\) ([-\d.]+)",
    "felsic of continental (log)": r"felsic fraction of continental crust ([\d.]+)",
    "felsic of transitional (log)": r"of transitional crust\s+([\d.]+)",
    "buoyant (is_continental) crust mass Gt": r"crust mass \(Gt\): continental ([\d.e+]+)",
    "transitional crust mass Gt": r"crust mass \(Gt\): .*transitional ([\d.e+]+), oceanic",
    "crust lighter than 2850 kg/m³ Gt (log \"felsic\")": r"crust mass \(Gt\): .*felsic ([\d.e+]+), hidden",
    "carbon closure mol": r"closure residual ([-\d.e+]+)",
    "top layer felsic (cont.)": r"layers: continental top layer felsic ([\d.]+)",
    "top layer share (cont.)": r"layers: continental top layer felsic [\d.]+ \(([\d.]+) of the mass",
    "bottom layer felsic (cont.)": r"bottom layer felsic\s+([\d.]+)",
    "bottom layer depletion (cont.)": r"bottom layer felsic\s+[\d.]+, (?:restite [\d.]+, )?depletion ([\d.]+)",
    "bottom layer restite (cont.)": r"bottom layer felsic\s+[\d.]+, restite ([\d.]+)",
    "felsic melt from restite Gt/yr": r"at the largest melt fraction, ([\d.]+) from restite\)",
    "felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr": r"felsic melt up [\d.]+ Gt/yr \(([\d.]+) (?:fully mobile|at the largest melt fraction)",
    "Moho °C (cont.)": r"\| Moho ([\d.]+) °C",
    "Moho °C (> 50 km)": r"> 50 km ([\d.]+) °C[^|]*\|",
    "felsic melt up Gt/yr": r"felsic melt up ([\d.]+) Gt/yr",
    "mafic melt Gt/yr": r"mafic melt\s+([\d.]+) Gt/yr",
    "conversion surface Gt/yr": r"felsic crust \+ felsic sediment \(Gt/yr\):.*surface ([+-][\d.]+)",
    "conversion metamorphism Gt/yr": r"felsic crust \+ felsic sediment \(Gt/yr\):.*metamorphism ([+-][\d.]+)",
    "conversion substeps Gt/yr": r"felsic crust \+ felsic sediment \(Gt/yr\): substeps ([+-][\d.]+)",
    "conversion deep Gt/yr": r"felsic crust \+ felsic sediment \(Gt/yr\):.*deep ([+-][\d.]+)",
    "conversion net Gt/yr": r"felsic crust \+ felsic sediment \(Gt/yr\):.*\| net ([+-][\d.]+)",
}
FOUNDER_BINS = r"foundered by column thickness [^:]*: ([\d./]+) Gt/yr"
ZERO_IF_MISSING = {"eclogite foundering Gt/yr", "additions lost Gt/yr"}
CAP = r"thickness cap: (\d+) additions (?:lost crust|did not fit)[^,]*, (\d+) so far \| (\d+) additions without receiving crust, (\d+) so far"


def parse_log(path):
    snaps, cur, cap = [], None, None
    for line in open(path, encoding="utf-8"):
        m = re.search(r"t = +([\d.]+) Myr \| continental", line)
        if m:
            cur = {"t": float(m.group(1))}
            snaps.append(cur)
        if cur is None:
            continue
        if "crust mass budget" in line:
            cur["budget"] = True
            if "residual" in line:
                cur["residual line"] = line.strip()
        for k, p in LOG.items():
            if k not in cur:
                mm = re.search(p, line)
                if mm:
                    cur[k] = float(mm.group(1))
        mm = re.search(FOUNDER_BINS, line)
        if mm and "bins" not in cur:
            cur["bins"] = [float(x) for x in mm.group(1).split("/")]
        mm = re.search(CAP, line)
        if mm:
            cap = tuple(int(g) for g in mm.groups())
            cur["cap"] = cap
    for s in snaps:
        if s.get("budget"):
            for k in ZERO_IF_MISSING:
                s.setdefault(k, 0.0)
    return snaps, cap


def dumps(seed):
    out = []
    for f in sorted(seed.glob("cells_*.csv")):
        out.append((float(re.search(r"(\d+)", f.stem).group(1)), f))
    return out


def q(v, p):
    return v[int(p * (len(v) - 1))] if v else float("nan")


def analyse_dump(path, run_is_main):
    rows = list(csv.DictReader(open(path)))
    n = len(rows)
    r = {}
    cont = [x for x in rows if x["cls"] == "0"]
    mass = lambda x: float(x["thick"]) * float(x["dens"])
    fel = lambda x: float(x["felsic"]) * (0.63 if run_is_main else 1.0)
    cm = sum(mass(x) for x in cont)
    r["felsic of continental (true units)"] = sum(mass(x) * fel(x) for x in cont) / cm if cm else float("nan")
    r["continental cells %"] = 100 * len(cont) / n
    r["continental volume (km·cells)"] = sum(float(x["thick"]) for x in cont) / 1e3
    tm = lambda x: float(x["thick"]) * (1 - fel(x))
    r["> 40 km mafic %"] = 100 * sum(1 for x in rows if tm(x) > 40e3) / n
    r["continental > 50 km %"] = 100 * sum(1 for x in cont if float(x["thick"]) > 50e3) / n
    r["continental > 60 km %"] = 100 * sum(1 for x in cont if float(x["thick"]) > 60e3) / n
    r["> 70 km %"] = 100 * sum(1 for x in rows if float(x["thick"]) > 70e3) / n
    # 75 km is the thickness cap (max_crust_thickness): > 74 km counts columns at the cap.
    r["> 74 km (at the cap) %"] = 100 * sum(1 for x in rows if float(x["thick"]) > 74e3) / n
    r["> 75 km %"] = 100 * sum(1 for x in rows if float(x["thick"]) > 75e3) / n
    r["> 80 km %"] = 100 * sum(1 for x in rows if float(x["thick"]) > 80e3) / n
    r["thickest km"] = max(float(x["thick"]) for x in rows) / 1e3
    r["_land"] = [float(x["elev"]) for x in rows if x["ocean"] != "1"]
    r["land %"] = 100 * len(r["_land"]) / n
    if "top_felsic" in rows[0]:
        cm2 = sum(mass(x) * float(x["upper_share"]) for x in cont)
        r["top layer felsic (cont., dumps)"] = sum(mass(x) * float(x["upper_share"]) * float(x["top_felsic"]) for x in cont) / cm2 if cm2 else float("nan")
        r["bottom layer felsic (cont., dumps)"] = sum(mass(x) * float(x["bottom_felsic"]) for x in cont if x["layers"] != "1") / max(1e-9, sum(mass(x) for x in cont if x["layers"] != "1"))
        if "bottom_share" in rows[0]:
            bm = lambda x: mass(x) * float(x["bottom_share"])
            multi = [x for x in cont if x["layers"] != "1"]
            r["bottom layer felsic, by its mass (cont., dumps)"] = sum(bm(x) * float(x["bottom_felsic"]) for x in multi) / max(1e-9, sum(bm(x) for x in multi))
            r["bottom layer share (cont., dumps)"] = sum(bm(x) for x in multi) / max(1e-9, sum(mass(x) for x in multi))
            r["bottom layer depletion (cont., dumps)"] = sum(bm(x) * float(x["bottom_depl"]) for x in multi) / max(1e-9, sum(bm(x) for x in multi))
        if "bottom_restite" in rows[0]:
            r["bottom layer restite, by its mass (cont., dumps)"] = sum(bm(x) * float(x["bottom_restite"]) for x in multi) / max(1e-9, sum(bm(x) for x in multi))
            r["bottom layer fertile, by its mass (cont., dumps)"] = sum(bm(x) * (float(x["bottom_felsic"]) - float(x["bottom_restite"])) for x in multi) / max(1e-9, sum(bm(x) for x in multi))
            # Silica index of the bottom layer (#267 plan-restite): fertile felsic at 1, mafic at
            # 0, restite at its mass-balance composition (source 66.6 wt% SiO2, melt 72.5, its
            # degree D): (66.6 - 72.5 D) / (1 - D), on the scale 50.5..66.6. Bottom layer only.
            def silica(x):
                parts = x["layer_parts"].split(";")
                sh, f, rr, e = (float(v) for v in parts[-1].split(":"))
                d = e / (rr + e) if rr + e > 0 else 0.0
                res = ((66.6 - 72.5 * d) / (1 - d) - 50.5) / (66.6 - 50.5) if d < 1 else 0.0
                return (f - rr) + rr * res
            r["bottom layer silica index, by its mass (cont., dumps)"] = sum(bm(x) * silica(x) for x in multi) / max(1e-9, sum(bm(x) for x in multi))
            # Per layer (top first) of 4-layer continental columns: felsic and restite by mass.
            four = [x for x in cont if x["layers"] == "4"]
            for i in range(4):
                lm = lambda x: mass(x) * float(x["layer_parts"].split(";")[i].split(":")[0])
                val = lambda x, j: float(x["layer_parts"].split(";")[i].split(":")[j])
                tot = max(1e-9, sum(lm(x) for x in four))
                r[f"layer {i + 1} of 4 felsic (cont., dumps)"] = sum(lm(x) * val(x, 1) for x in four) / tot
                r[f"layer {i + 1} of 4 restite (cont., dumps)"] = sum(lm(x) * val(x, 2) for x in four) / tot
        mt = [float(x["moho_t"]) for x in cont if x["moho_t"] not in ("NaN", "nan") and float(x["thick"]) > 50e3]
        r["Moho °C of continental > 50 km (dumps)"] = st.mean(mt) if mt else float("nan")
    # Felsic distribution of transitional (cls 1) crust thicker than 15 km (arcs).
    arcs = [fel(x) for x in rows if x["cls"] == "1" and float(x["thick"]) > 15e3]
    r["transitional >15 km: median felsic (true)"] = st.median(arcs) if arcs else float("nan")
    return r


def run_summary(run):
    run = Path(run)
    is_main = run.name.startswith("base") or run.name.startswith("main")
    per_seed_log, caps, secs, series, pooled_land, dump_vals = {}, [], [], {}, [], {}
    residual_lines = 0
    seedvals = {}
    for seed in sorted(run.glob("seed-*")):
        snaps, cap = parse_log(seed / "log.txt")
        residual_lines += sum(1 for s in snaps if "residual line" in s)
        bins = [s["bins"] for s in snaps if 500 <= s["t"] <= 1000 and "bins" in s]
        if bins:
            per_seed_log.setdefault("_bins", []).append([st.mean(b[i] for b in bins) for i in range(len(bins[0]))])
        late = [s for s in snaps if 500 <= s["t"] <= 1000]
        for k in LOG:
            # Logs before 2026-12-11 print 0 °C for the Moho of thick crust when there is none;
            # newer ones print "none", which the pattern does not match (skipped either way).
            v = [s[k] for s in late if k in s and not (k == "Moho °C (> 50 km)" and s[k] == 0)]
            if v:
                per_seed_log.setdefault(k, []).append(st.mean(v))
        if cap:
            caps.append(cap)
        try:
            secs.append(float((seed / "seconds").read_text()))
        except Exception:
            pass
        for t, f in dumps(seed):
            a = analyse_dump(f, is_main)
            for k, v in a.items():
                if k.startswith("_"):
                    continue
                series.setdefault(k, {}).setdefault(t, []).append(v)
                if 500 <= t <= 1000:
                    dump_vals.setdefault(k, []).append(v)
            if 500 <= t <= 1000:
                pooled_land += a["_land"]
                for k2, v2 in a.items():
                    if not k2.startswith("_"):
                        seedvals.setdefault(k2, {}).setdefault(seed.name, []).append(v2)
    pooled_land.sort()
    return dict(log=per_seed_log, caps=caps, secs=secs, series=series, land=pooled_land,
                dump=dump_vals, residual_lines=residual_lines, seedvals=seedvals)


def cell(v):
    return f"{st.mean(v):.4g} [{min(v):.3g}..{max(v):.3g}]" if v else "–"


def main():
    runs = [(Path(r).name, run_summary(r)) for r in sys.argv[1:]]
    names = [n for n, _ in runs]
    print("| metric | " + " | ".join(names) + " |")
    print("|---" * (len(names) + 1) + "|")
    for k in LOG:
        if all(not s["log"].get(k) for _, s in runs):
            continue
        print(f"| {k} | " + " | ".join(cell(s['log'].get(k)) for _, s in runs) + " |")
    print("| foundered by column thickness <40/40-45/45-50/50-55/55-65/>65 km Gt/yr | " + " | ".join("/".join(f"{st.mean(b[i] for b in s['log']['_bins']):.2f}" for i in range(6)) if s['log'].get('_bins') else "–" for _, s in runs) + " |")
    print("| runtime s | " + " | ".join(cell(s["secs"]) for _, s in runs) + " |")
    print("| cap: additions over the cap per run (sum over seeds) | " + " | ".join(f"{sum(c[1] for c in s['caps'])} ({cell([c[1] for c in s['caps']])})" for _, s in runs) + " |")
    print("| additions without receiving crust per run (sum) | " + " | ".join(str(sum(c[3] for c in s["caps"])) for _, s in runs) + " |")
    print("| snapshots with a ledger residual ≥ 0.005 Gt/yr | " + " | ".join(str(s["residual_lines"]) for _, s in runs) + " |")
    for k in runs[0][1]["dump"]:
        print(f"| {k} (dumps 500–1000) | " + " | ".join(cell(s['dump'].get(k)) for _, s in runs) + " |")
    for p in (0.5, 0.9, 0.99):
        print(f"| land p{int(p*100)} m (pooled 500–1000) | " + " | ".join(f"{q(s['land'], p):.0f}" for _, s in runs) + " |")
    print()
    for k in ("felsic of continental (true units)", "continental volume (km·cells)", "continental > 50 km %", "> 75 km %", "thickest km", "top layer felsic (cont., dumps)", "bottom layer felsic (cont., dumps)"):
        print(f"\n{k} by time (mean over seeds)")
        print("| t | " + " | ".join(names) + " |")
        print("|---" * (len(names) + 1) + "|")
        ts = sorted(runs[0][1]["series"].get(k, {}))
        for t in ts:
            print(f"| {t:.0f} | " + " | ".join(f"{st.mean(s['series'][k][t]):.4g}" if t in s['series'].get(k, {}) else "–" for _, s in runs) + " |")


    def mann_whitney(a, b):
        """Two-sided Mann-Whitney U p-value (normal approximation with tie correction; exact
        enough for 8 vs 8 to say p < 0.01 / 0.05)."""
        xs = sorted([(v, 0) for v in a] + [(v, 1) for v in b])
        ranks = [0.0] * len(xs)
        i = 0
        while i < len(xs):
            j = i
            while j + 1 < len(xs) and xs[j + 1][0] == xs[i][0]:
                j += 1
            for k in range(i, j + 1):
                ranks[k] = (i + j) / 2 + 1
            i = j + 1
        r1 = sum(r for r, (_, g) in zip(ranks, xs) if g == 0)
        n1, n2 = len(a), len(b)
        u = r1 - n1 * (n1 + 1) / 2
        mu = n1 * n2 / 2
        sd = math.sqrt(n1 * n2 * (n1 + n2 + 1) / 12)
        z = (u - mu) / sd if sd else 0.0
        return u, math.erfc(abs(z) / math.sqrt(2))


    print("\nMann-Whitney U (two-sided) on per-seed means, first run vs each other run")
    ref_name, ref = runs[0]
    for key in ("continental volume (km·cells)", "felsic of continental (true units)", "continental > 50 km %", "thickest km"):
        for name, s in runs[1:]:
            a = [st.mean(v) for v in [ref["seedvals"].get(key, {}).get(sd, []) for sd in sorted(ref["seedvals"].get(key, {}))] if v]
            b = [st.mean(v) for v in [s["seedvals"].get(key, {}).get(sd, []) for sd in sorted(s["seedvals"].get(key, {}))] if v]
            if a and b:
                u, p = mann_whitney(a, b)
                print(f"- {key}: {ref_name} {st.mean(a):.4g} vs {name} {st.mean(b):.4g}: U = {u:.0f}, p = {p:.4f}")
    for key in ("eclogite foundering Gt/yr", "sea level m", "land %", "highest land m"):
        for name, s in runs[1:]:
            a, b = ref["log"].get(key), s["log"].get(key)
            if a and b:
                u, p = mann_whitney(a, b)
                print(f"- {key}: {ref_name} {st.mean(a):.4g} vs {name} {st.mean(b):.4g}: U = {u:.0f}, p = {p:.4f}")


if __name__ == "__main__":
    main()
