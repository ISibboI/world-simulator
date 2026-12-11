#!/usr/bin/env python3
"""#208 step 2 A-B-C: fixed-mantle sweep. `sweep.py LABEL=DIR_TEMPLATE ... [--from T0] [--to T1]`
with `{T}` in DIR_TEMPLATE for the mantle temperature (1350, 1450, 1550; missing ones skipped).

Per label and T: per-seed means (analyse.load) of the oceanic loss, sea-floor age, speed and
plates. The apparent exponent n of `Q ∝ ΔT^n` (ΔT = T_p − 10 °C) by OLS of ln Q on ln ΔT over
all seed values, with a seed-blocked bootstrap 90% interval (seeds resampled with all their
temperatures; 2000 resamples, fixed RNG seed). Direction (plan-abc §H, review S8): Korenaga if
the interval is below 0, classical if it is above 1, neutral otherwise."""
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from analyse import load  # noqa: E402

TEMPS = [1350, 1450, 1550, 1650]


def ols(points):
    xs = [math.log(t - 10.0) for t, _ in points]
    ys = [math.log(q) for _, q in points]
    mx, my = sum(xs) / len(xs), sum(ys) / len(ys)
    sxx = sum((x - mx) ** 2 for x in xs)
    return sum((x - mx) * (y - my) for x, y in zip(xs, ys)) / sxx if sxx > 0 else float("nan")


def main():
    args, t0, t1, runs = sys.argv[1:], 200.0, 300.0, {}
    i = 0
    while i < len(args):
        if args[i] in ("--from", "--to"):
            if args[i] == "--from":
                t0 = float(args[i + 1])
            else:
                t1 = float(args[i + 1])
            i += 2
            continue
        label, template = args[i].split("=", 1)
        runs[label] = template
        i += 1
    rng = random.Random(208)
    for label, template in runs.items():
        data = {}
        for t in TEMPS:
            d = Path(template.format(T=t))
            if d.exists():
                data[t] = load(d, t0, t1)
        print(f"{label}:")
        for t, seeds in data.items():
            def mean(key):
                v = [s[key] for s in seeds.values() if key in s]
                return sum(v) / len(v) if v else float("nan")
            qa = [s["loss"] / (1 - s["continental"] / 100) for s in seeds.values()
                  if "loss" in s and "continental" in s]
            print(f"  {t}: loss {mean('loss'):.1f} TW (per ocean area "
                  f"{sum(qa) / max(len(qa), 1):.1f}), age {mean('age'):.1f} Myr, speed "
                  f"{mean('speed'):.2f} cm/yr, plates {mean('plates'):.1f}, continental "
                  f"{mean('continental'):.1f}% [{len(seeds)}]")
        seeds = sorted(set.intersection(*(set(s) for s in data.values()))) if data else []
        if len(data) < 2 or not seeds:
            continue
        # The loss, and the loss per oceanic area (the loss over the non-continental share,
        # TW for an all-ocean planet): the second separates the sea floor's cooling from the
        # change of the ocean's area.
        for name, value in [("Q", lambda s: s["loss"]),
                            ("Q/ocean area", lambda s: s["loss"] / (1 - s["continental"] / 100))]:
            points = {k: [(t, value(data[t][k])) for t in data] for k in seeds}
            n = ols([p for k in seeds for p in points[k]])
            boot = []
            for _ in range(2000):
                sample = [rng.choice(seeds) for _ in seeds]
                boot.append(ols([p for k in sample for p in points[k]]))
            boot.sort()
            lo, hi = boot[int(0.05 * len(boot))], boot[int(0.95 * len(boot)) - 1]
            verdict = "Korenaga" if hi < 0 else "classical" if lo > 1 else "neutral"
            print(f"  n({name}) = {n:.2f} (90% {lo:.2f}…{hi:.2f}) → {verdict}")


if __name__ == "__main__":
    main()
