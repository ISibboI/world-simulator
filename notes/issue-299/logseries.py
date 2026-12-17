"""Per-snapshot series from main's log.txt files: land, sea level, flooded share, freeboard,
continental thickness, oceanic crust thickness, T_p.  Usage: logseries.py RUN_DIR [RUN_DIR...]"""
import re, sys, glob, os
import numpy as np

PAT = {
    "t": r"t = +([0-9.]+) Myr \| continental +([0-9.]+)% \| land +([0-9.]+)% \| mean ocean age +([0-9.]+)",
    "sea": r"sea level ([+-]?[0-9]+) m \(dry offset; changes by tectonics ([+-]?[0-9]+) m, surface processes ([+-]?[0-9]+) m; sediment part ([+-]?[0-9]+) m\) \| ocean volume ([0-9.e]+) km³ \| crust of continental origin ([0-9.]+)% of the surface, ([0-9]+)% flooded, freeboard ([+-]?[0-9]+) m, thickness ([0-9]+)/([0-9]+)/([0-9]+)",
    "mantle": r"mantle: T_p ([0-9.]+) °C.*oceanic crust ([0-9.]+) km",
}


def series(log):
    rows, cur = [], None
    for line in open(log):
        m = re.search(PAT["t"], line)
        if m:
            cur = dict(t=float(m[1]), cont=float(m[2]), land=float(m[3]), age=float(m[4]))
            rows.append(cur)
            continue
        if cur is None:
            continue
        m = re.search(PAT["sea"], line)
        if m:
            cur.update(sea=float(m[1]), sea_tec=float(m[2]), sea_surf=float(m[3]), sea_sed=float(m[4]),
                       vol=float(m[5]), origin=float(m[6]), flooded=float(m[7]), freeboard=float(m[8]),
                       th10=float(m[9]), th50=float(m[10]), th90=float(m[11]))
        m = re.search(PAT["mantle"], line)
        if m:
            cur.update(tp=float(m[1]), ocrust=float(m[2]))
    return rows


def main():
    keys = ["land", "origin", "flooded", "freeboard", "th50", "sea", "sea_sed", "age", "tp", "ocrust"]
    for run in sys.argv[1:]:
        per_seed = [series(f) for f in sorted(glob.glob(os.path.join(run, "seed-*/log.txt")))]
        times = sorted({r["t"] for s in per_seed for r in s})
        print(f"# {run} ({len(per_seed)} seeds), mean over seeds")
        print("t " + " ".join(keys))
        for t in times:
            vals = []
            for k in keys:
                v = [r[k] for s in per_seed for r in s if r["t"] == t and k in r]
                vals.append(f"{np.mean(v):.1f}" if v else "-")
            print(f"{t:.0f} " + " ".join(vals))
        for lo in (0, 200):
            v = [r["flooded"] for s in per_seed for r in s if lo <= r["t"] <= 1000 and r["t"] > 0 and "flooded" in r]
            print(f"flooded mean {lo}-1000 Myr (t>0): {np.mean(v):.1f}%")


def regression(runs):
    """Flooded share against sea level and median thickness over 200–1000 Myr snapshots,
    per run and pooled: correlations and the least-squares slopes."""
    def fit(rows):
        X = np.array([[1, r["sea"], r["th50"]] for r in rows])
        y = np.array([r["flooded"] for r in rows])
        b = np.linalg.lstsq(X, y, rcond=None)[0]
        return (np.corrcoef(X[:, 1], y)[0, 1], np.corrcoef(X[:, 2], y)[0, 1], b[2], len(y))
    pooled = []
    for run in runs:
        rows = [r for f in sorted(glob.glob(os.path.join(run, "seed-*/log.txt"))) for r in series(f)
                if 200 <= r["t"] <= 1000 and "flooded" in r]
        pooled += rows
        print("%s: r(sea) %.2f, r(thickness) %.2f, slope %.1f points/km, n %d" % ((run,) + fit(rows)))
    print("pooled: r(sea) %.2f, r(thickness) %.2f, slope %.1f points/km, n %d" % fit(pooled))


if __name__ == "__main__":
    if sys.argv[1] == "--regression":
        regression(sys.argv[2:])
    else:
        main()
