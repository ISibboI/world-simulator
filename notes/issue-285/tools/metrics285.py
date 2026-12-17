"""#285: per-seed metrics and exact tests, on top of #278's, #268's and #267's tools.

Usage: python3 metrics285.py tests REF RUN...    per-seed means 500-1000 Myr, MW + Wilcoxon, Holm
       python3 metrics285.py books RUN...         the sediment's element books per seed (last
                                                  snapshot) and the fluxes over 500-1000 Myr

Runs are directories with seed-*/log.txt and seed-*/cells_*.csv (link main's runs as "ref").
Adds from the log the "sediment elements (#285)" line (only runs with it) and the withheld heat
of the crystalline crust (withheld minus the sediment's part); from the dumps the heat
production of continental sediment (sed_hp, by sediment mass)."""
import csv
import re
import statistics as st
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent / "issue-278" / "tools"))
import metrics278 as m278  # noqa: E402  (registers #278's, #268's and #267's extras)

analyse, early_phase, metric_tests = m278.analyse, m278.early_phase, m278.metric_tests

EXTRA_LOG = {
    "sediment heat TW": r"sediment elements \(#285\): sediment heat ([\d.]+) TW",
    "continental sediment µW/m³ (log)": r"continental sediment ([\d.]+) µW/m³",
    "sediment heat per felsic mass vs new crust": r"heat per felsic mass vs new crust ([\d.]+) \| withheld for sediment",
    "withheld for sediment TW": r"withheld for sediment (-?[\d.]+) TW",
    "felsic sediment 1e9 Gt": r"felsic sediment ([\d.]+)e9 Gt",
}
analyse.LOG.update(EXTRA_LOG)
early_phase.LOG.update(EXTRA_LOG)
for k in EXTRA_LOG:
    metric_tests.LOG_KEYS.append(k)
DUMP_EXTRA = ["continental sediment µW/m³ (dumps)", "continental sediment km (dumps)"]
metric_tests.DUMP_KEYS.extend(DUMP_EXTRA)

_analyse_dump = analyse.analyse_dump


def analyse_dump(path, run_is_main):
    r = _analyse_dump(path, run_is_main)
    rows = [x for x in csv.DictReader(open(path)) if x["cls"] == "0"]
    heat = mass = 0.0
    for x in rows:
        if "sed_hp" not in x or not x["sed_hp"]:
            continue
        m = float(x["sed"])
        heat += float(x["sed_hp"]) * m
        mass += m
    nan = float("nan")
    r["continental sediment µW/m³ (dumps)"] = heat / mass if mass else (0.0 if "sed_hp" in rows[0] else nan)
    r["continental sediment km (dumps)"] = st.mean(float(x["sed"]) for x in rows) / 1e3
    return r


analyse.analyse_dump = analyse_dump
metric_tests.analyse_dump = analyse_dump
early_phase.analyse_dump = analyse_dump

BOOKS = re.compile(
    r"books \(TW as heat\): inventory ([\d.]+), transit ([\d.]+), eroded ([\d.]+), buried ([\d.]+), "
    r"stacked ([\d.]+), accreted ([\d.]+), subducted ([\d.]+), subduction-eroded ([\d.]+), lost "
    r"([\d.]+) \| residual of eroded U/Th/K (\S+)")
TIME = re.compile(r"(?:Snapshot|snapshot)[^\d]*([\d.]+) Myr")
NAMES = ["inventory", "transit", "eroded", "buried", "stacked", "accreted", "subducted",
         "subduction-eroded", "lost"]


def books(runs):
    for run in runs:
        print(f"== {run}")
        for seed in sorted(Path(run).glob("seed-*")):
            snaps, _ = analyse.parse_log(seed / "log.txt")
            lines = [m for m in BOOKS.finditer(open(seed / "log.txt").read())]
            if not lines:
                continue
            last = lines[-1]
            vals = dict(zip(NAMES, map(float, last.groups()[:9])))
            res = last.group(10)
            print(f"  {seed.name}: " + ", ".join(f"{k} {v:.4f}" for k, v in vals.items())
                  + f" | residual/eroded {res}")


if __name__ == "__main__":
    mode, *rest = sys.argv[1:]
    if mode == "books":
        books(rest)
    else:
        sys.argv = [sys.argv[0]] + rest
        {"tests": metric_tests.main, "early": early_phase.main}[mode]()
