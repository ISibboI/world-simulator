"""#278: per-seed metrics and exact tests, on top of #268's and #267's tools.

Usage: python3 metrics278.py tests REF RUN...    per-seed means 500-1000 Myr, MW + Wilcoxon, Holm
       python3 metrics278.py early RUN...         0-300 Myr table per snapshot (early phase)

Runs are directories with seed-*/log.txt and seed-*/cells_*.csv (do not name them "main*" or
"base*", see #268's tools). Adds: from the log, the "crust heat layers" line (#278; only runs
with it) and the felsic melt's heat per mass relative to new crust; from the dumps, for every
run (#281's too, from #263's profile, which needs no log line): the share of continental
crust's felsic heat in the top layer, the heat production ratio top/bottom layer, and the
temperature in the middle of the bottom layer (linear geotherm to the lagged Moho)."""
import csv
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent.parent / "issue-268" / "tools"))
import metrics as m268  # noqa: E402  (registers #268's extras)

analyse, early_phase, metric_tests = m268.analyse, m268.early_phase, m268.metric_tests

EXTRA_LOG = {
    "top layer share of felsic heat (log)": r"crust heat layers: continental top layer ([\d.]+) of",
    "top layer heat production µW/m³ (log)": r"heat production top ([\d.]+) µW/m³",
    "bottom layer heat production µW/m³ (log)": r"heat production top [\d.]+ µW/m³, bottom ([\d.]+) µW/m³",
    "bottom layer middle °C (log)": r"bottom layer middle ([\d.]+) °C",
    "top layer heat per felsic mass vs new crust": r"vs new crust: top layer ([\d.]+)",
    "crust heat per felsic mass vs new crust": r"vs new crust: top layer [\d.]+, crust ([\d.]+)",
    "felsic melt heat per mass vs new crust": r"felsic melt heat ×([\d.]+) new crust",
}
analyse.LOG.update(EXTRA_LOG)
early_phase.LOG.update(EXTRA_LOG)
for k in EXTRA_LOG:
    metric_tests.LOG_KEYS.append(k)
DUMP_EXTRA = ["top layer share of felsic heat (dumps)",
              "heat production top/bottom (dumps)",
              "bottom layer middle °C (dumps)"]
metric_tests.DUMP_KEYS.extend(DUMP_EXTRA)

# #263's decay length per felsic thickness (eclogite::RADIOGENIC_DECAY_SHARE).
DECAY_SHARE = 10.0 / (35.0 * 0.63)

_analyse_dump = analyse.analyse_dump


def layer_heat(x):
    """Felsic heat (relative units, W/m² up to a factor) and thickness per layer of a row."""
    h = float(x["thick"])
    parts = [list(map(float, p.split(":"))) for p in x["layer_parts"].split(";")]
    shares = [p[0] for p in parts]
    thick = [s * h for s in shares]
    if "layer_heat" in x and x["layer_heat"]:
        prod = [float(v) for v in x["layer_heat"].split(";")]
        return [p * t for p, t in zip(prod, thick)], thick
    # #263's profile: exponential over the felsic thickness.
    hf = h * float(x["felsic"])
    d = DECAY_SHARE * hf
    if hf <= 0 or d <= 0:
        return [0.0] * len(thick), thick
    norm = -math.expm1(-hf / d)
    heat, top = [], 0.0
    for t in thick:
        a, b = min(top, hf), min(top + t, hf)
        heat.append((math.exp(-a / d) - math.exp(-b / d)) / norm)
        top += t
    return heat, thick


def analyse_dump(path, run_is_main):
    r = _analyse_dump(path, run_is_main)
    rows = [x for x in csv.DictReader(open(path)) if x["cls"] == "0"]
    top = total = top_t = bot = bot_t = 0.0
    temp = weight = 0.0
    for x in rows:
        heat, thick = layer_heat(x)
        top += heat[0]
        total += sum(heat)
        top_t += thick[0]
        if len(heat) > 1:
            bot += heat[-1]
            bot_t += thick[-1]
        mt = x["moho_t"]
        h = float(x["thick"])
        if mt not in ("NaN", "nan") and h > 0:
            middle = 1.0 - 0.5 * thick[-1] / h
            temp += thick[-1] * (10.0 + (float(mt) - 10.0) * middle)
            weight += thick[-1]
    nan = float("nan")
    r["top layer share of felsic heat (dumps)"] = top / total if total else nan
    r["heat production top/bottom (dumps)"] = (top / top_t) / (bot / bot_t) if bot > 0 and top_t else nan
    r["bottom layer middle °C (dumps)"] = temp / weight if weight else nan
    return r


analyse.analyse_dump = analyse_dump
metric_tests.analyse_dump = analyse_dump
early_phase.analyse_dump = analyse_dump
early_phase.KEYS.extend([("top layer share of felsic heat (dumps)", "dump"),
                         ("heat production top/bottom (dumps)", "dump"),
                         ("bottom layer middle °C (dumps)", "dump"),
                         ("bottom layer heat production µW/m³ (log)", "log"),
                         ("felsic melt heat per mass vs new crust", "log")])

if __name__ == "__main__":
    mode, *rest = sys.argv[1:]
    sys.argv = [sys.argv[0]] + rest
    {"tests": metric_tests.main, "early": early_phase.main}[mode]()
