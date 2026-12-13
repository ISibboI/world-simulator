"""#268 (crust heat): per-seed metrics and exact tests, on top of #267's tools.

Usage: python3 metrics.py tests REF RUN...    per-seed means 500-1000 Myr, MW + Wilcoxon, Holm
       python3 metrics.py early RUN...         0-300 Myr table per snapshot (early phase)

Runs are directories with seed-*/log.txt and seed-*/cells_*.csv. Do not name a run "main*" or
"base*": #267's tools then read the felsic column as main's old continental-type share (main has
the true felsic fraction since #266); link main's runs as "ref". Adds to #267's metrics: T_p, the
mantle's and the crust's radiogenic heat, the heat withheld in the mantle, the mean surface heat
flow (log), and from the dumps the surface heat flow of continental and other cells, the Moho of
all continental cells, and restite of continental crust (by mass)."""
import statistics as st
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent / "issue-267" / "tools"))
import analyse  # noqa: E402
import early_phase  # noqa: E402
import metric_tests  # noqa: E402

EXTRA_LOG = {
    "T_p °C": r"mantle: T_p ([\d.]+) °C",
    "mantle radiogenic TW": r"radiogenic heat mantle ([\d.]+) TW",
    "crust radiogenic TW": r"radiogenic heat mantle [\d.]+ TW, crust ([\d.]+) TW",
    "withheld in the mantle TW": r"withheld in the mantle ([\d.]+) TW",
    "surface heat flow mW/m² (log)": r"surface heat flow [\d.]+ TW, ([\d.]+) mW/m²",
    "Urey ratio": r"Urey ratio ([\d.]+)",
    "tonalite from foundering (mafic melt) Gt/yr": r"mafic melt\s+([\d.]+) Gt/yr",
}
analyse.LOG.update(EXTRA_LOG)
for k in ["T_p °C", "mantle radiogenic TW", "crust radiogenic TW", "withheld in the mantle TW",
          "surface heat flow mW/m² (log)", "Urey ratio"]:
    metric_tests.LOG_KEYS.append(k)
DUMP_EXTRA = ["heat flow continental mW/m² (dumps)", "heat flow other mW/m² (dumps)",
              "Moho °C of continental (dumps)", "restite of continental crust (dumps)"]
metric_tests.DUMP_KEYS.extend(DUMP_EXTRA)

_analyse_dump = analyse.analyse_dump


def analyse_dump(path, run_is_main):
    import csv
    r = _analyse_dump(path, run_is_main)
    rows = list(csv.DictReader(open(path)))
    cont = [x for x in rows if x["cls"] == "0"]
    other = [x for x in rows if x["cls"] != "0"]
    r["heat flow continental mW/m² (dumps)"] = 1e3 * st.mean(float(x["heat_flow"]) for x in cont)
    r["heat flow other mW/m² (dumps)"] = 1e3 * st.mean(float(x["heat_flow"]) for x in other)
    mt = [float(x["moho_t"]) for x in cont if x["moho_t"] not in ("NaN", "nan")]
    r["Moho °C of continental (dumps)"] = st.mean(mt) if mt else float("nan")
    m = rr = 0.0
    for x in cont:
        mm = float(x["thick"]) * float(x["dens"])
        m += mm
        for p in x["layer_parts"].split(";"):
            sh, _f, res, _e = map(float, p.split(":"))
            rr += mm * sh * res
    r["restite of continental crust (dumps)"] = rr / m if m else float("nan")
    return r


analyse.analyse_dump = analyse_dump
metric_tests.analyse_dump = analyse_dump
early_phase.analyse_dump = analyse_dump
early_phase.LOG.update(EXTRA_LOG)
early_phase.KEYS[:0] = [("mantle radiogenic TW", "log"), ("crust radiogenic TW", "log"),
                        ("withheld in the mantle TW", "log")]
early_phase.KEYS.extend([("heat flow continental mW/m² (dumps)", "dump"),
                         ("Moho °C of continental (dumps)", "dump"),
                         ("restite of continental crust (dumps)", "dump"),
                         ("tonalite from foundering (mafic melt) Gt/yr", "log")])

if __name__ == "__main__":
    mode, *rest = sys.argv[1:]
    sys.argv = [sys.argv[0]] + rest
    {"tests": metric_tests.main, "early": early_phase.main}[mode]()
