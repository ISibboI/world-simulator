"""#267: the hot early phase (0-300 Myr) after the merge with main (#269's hot mantle).

Usage: python3 early_phase.py RUN_DIR...   (8 seeds x 300 Myr, snapshots and dumps every 25 Myr)

Per snapshot time: mean [min..max] over seeds of log and dump metrics. Felsic melt and
foundering are the logged rates over the last snapshot interval; the continental volume is
relative to t = 0 of the same seed; "max drop" is the largest drop of the continental volume
between two snapshots of any seed (a collapse would show here)."""
import re
import statistics as st
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from analyse import LOG, analyse_dump, dumps, parse_log  # noqa: E402

LOG["T_p °C"] = r"mantle: T_p ([\d.]+) °C"
LOG["crust heat ×today"] = r"crust [\d.]+ TW \(×([\d.]+) today"
KEYS = [
    ("T_p °C", "log"),
    ("felsic melt up Gt/yr", "log"),
    ("felsic melt from restite Gt/yr", "log"),
    ("mafic melt Gt/yr", "log"),
    ("eclogite foundering Gt/yr", "log"),
    ("foundering continental Gt/yr", "log"),
    ("Moho °C (cont.)", "log"),
    ("Moho °C (> 50 km)", "log"),
    ("bottom layer felsic (cont.)", "log"),
    ("bottom layer restite (cont.)", "log"),
    ("felsic of continental (log)", "log"),
    ("land %", "log"),
    ("highest land m", "log"),
    ("vol %", "dump"),
    ("continental > 50 km %", "dump"),
    ("> 70 km %", "dump"),
    ("> 74 km (at the cap) %", "dump"),
    ("thickest km", "dump"),
]


def fmt(v):
    if not v:
        return "–"
    m = st.mean(v)
    f = (lambda x: f"{x:.3g}") if abs(m) < 100 else (lambda x: f"{x:.0f}")
    return f"{f(m)} [{f(min(v))}..{f(max(v))}]"


def main():
    for run in sys.argv[1:]:
        run = Path(run)
        is_main = run.name.startswith("main")
        table, drops = {}, []
        for seed in sorted(run.glob("seed-*")):
            snaps, _ = parse_log(seed / "log.txt")
            for s in snaps:
                for k, kind in KEYS:
                    if kind == "log" and k in s and not (k == "Moho °C (> 50 km)" and s[k] == 0):
                        table.setdefault(s["t"], {}).setdefault(k, []).append(s[k])
            vol0, prev = None, None
            for t, f in dumps(seed):
                a = analyse_dump(f, is_main)
                vol = a["continental volume (km·cells)"]
                vol0 = vol0 or vol
                a["vol %"] = 100 * (vol / vol0 - 1)
                if prev is not None:
                    drops.append((100 * (vol / prev - 1), seed.name, t))
                prev = vol
                for k, kind in KEYS:
                    if kind == "dump" and k in a:
                        table.setdefault(t, {}).setdefault(k, []).append(a[k])
        times = sorted(table)
        print(f"\n### {run.name}: mean [min..max] over seeds\n")
        print("| metric | " + " | ".join(f"{t:.0f}" for t in times) + " |")
        print("|---" * (len(times) + 1) + "|")
        for k, _ in KEYS:
            if any(k in table[t] for t in times):
                print(f"| {k} | " + " | ".join(fmt(table[t].get(k)) for t in times) + " |")
        drops.sort()
        print(f"\nLargest continental volume drops between snapshots (%, seed, t): {drops[:3]}")


if __name__ == "__main__":
    main()
