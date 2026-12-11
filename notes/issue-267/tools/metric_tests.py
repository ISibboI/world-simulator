"""#267: per-seed metrics and exact tests against a reference run (K = 4 round).

Usage: python3 metric_tests.py REF RUN...   (run directories as for analyse.py)

For each metric: per seed the mean over 500-1000 Myr (log snapshots or cell dumps), then the
mean over seeds; against REF the exact two-sided Mann-Whitney U on the per-seed values and the
Wilcoxon signed-rank test paired by seed (the seeds share their initial state)."""
import statistics as st
import sys
from pathlib import Path

from scipy.stats import mannwhitneyu, wilcoxon

sys.path.insert(0, str(Path(__file__).parent))
from analyse import analyse_dump, dumps, parse_log  # noqa: E402

LOG_KEYS = [
    "felsic melt up Gt/yr",
    "felsic melt from fully mobile layers Gt/yr",
    "eclogite foundering Gt/yr",
    "foundering continental Gt/yr",
    "mafic melt Gt/yr",
    "land %",
    "Moho °C (> 50 km)",
    "bottom layer depletion (cont.)",
    "Moho °C (cont.)",
    "sea level m",
    "highest land m",
    "conversion net Gt/yr",
]
DUMP_KEYS = [
    "continental volume (km·cells)",
    "continental cells %",
    "land %",
    "thickest km",
    "bottom layer felsic (cont., dumps)",
    "bottom layer felsic, by its mass (cont., dumps)",
    "Moho °C of continental > 50 km (dumps)",
    "felsic of continental (true units)",
    "continental > 50 km %",
    "continental > 60 km %",
    "> 75 km %",
    "> 80 km %",
]


def per_seed(run):
    out = {}
    run = Path(run)
    is_main = run.name.startswith("main") or run.name.startswith("base")
    for seed in sorted(run.glob("seed-*")):
        values = {}
        snaps, _ = parse_log(seed / "log.txt")
        late = [s for s in snaps if 500 <= s["t"] <= 1000]
        for k in LOG_KEYS:
            # Logs before 2026-12-11 print 0 °C for the Moho of crust > 50 km when there is
            # none (newer ones "none", not matched): skipped, as in analyse.py.
            v = [s[k] for s in late if k in s and not (k == "Moho °C (> 50 km)" and s[k] == 0)]
            if v:
                values["log: " + k] = st.mean(v)
        dump_values = {}
        for t, f in dumps(seed):
            if 500 <= t <= 1000:
                a = analyse_dump(f, is_main)
                for k in DUMP_KEYS:
                    if k in a and a[k] == a[k]:
                        dump_values.setdefault(k, []).append(a[k])
                if t == 1000:
                    values["dump: continental volume at 1000 Myr"] = a["continental volume (km·cells)"]
        for k, v in dump_values.items():
            values["dump: " + k] = st.mean(v)
        try:
            values["runtime s"] = float((seed / "seconds").read_text())
        except OSError:
            pass
        out[seed.name] = values
    return out


def main():
    ref, *others = sys.argv[1:]
    data = {r: per_seed(r) for r in [ref] + others}
    keys = []
    for d in data.values():
        for v in d.values():
            for k in v:
                if k not in keys:
                    keys.append(k)
    names = [Path(r).name for r in data]
    print("| metric (per-seed means 500–1000 Myr) | " + " | ".join(names) + " |")
    print("|---" * (len(names) + 1) + "|")
    for k in keys:
        cells = []
        for r, d in data.items():
            vals = [v[k] for v in d.values() if k in v]
            if not vals:
                cells.append("–")
                continue
            cell = f"{st.mean(vals):.4g}"
            if r != ref:
                seeds = sorted(s for s in set(d) & set(data[ref]) if k in d[s] and k in data[ref][s])
                a = [data[ref][s][k] for s in seeds]
                b = [d[s][k] for s in seeds]
                if len(seeds) >= 3 and a != b:
                    mw = mannwhitneyu(a, b, method="exact").pvalue
                    try:
                        pw = wilcoxon(a, b).pvalue
                    except ValueError:
                        pw = float("nan")
                    cell += f" (MW {mw:.2g}, paired {pw:.2g})"
            cells.append(cell)
        print(f"| {k} | " + " | ".join(cells) + " |")


if __name__ == "__main__":
    main()
