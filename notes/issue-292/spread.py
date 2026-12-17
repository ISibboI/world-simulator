#!/usr/bin/env python3
"""#292: resolution spread of a metric (s4 - s6 by default) per variant, and its change against
off with a bootstrap 95 % interval (seeds resampled independently at each resolution; pairs within
a resolution kept). Usage: spread.py RUNS_DIR [METRIC] [COARSE] [FINE]; RUNS_DIR holds
s{N}-{off,series,share}."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fixes  # noqa: E402

root = sys.argv[1]
metric = sys.argv[2] if len(sys.argv) > 2 else "c16"
coarse, fine = (sys.argv[3], sys.argv[4]) if len(sys.argv) > 4 else ("4", "6")
rng = np.random.default_rng(292)


def per_seed(res, variant):
    d = os.path.join(root, f"s{res}-{variant}")
    return {s: fixes.seed_metrics(p)[metric] for s, p in fixes.seeds(d).items()}


off = {r: per_seed(r, "off") for r in (coarse, fine)}
for variant in ("off", "series", "share"):
    on = {r: per_seed(r, variant) for r in (coarse, fine)}
    spread = np.mean(list(on[coarse].values())) - np.mean(list(on[fine].values()))
    diffs = {r: np.array([on[r][s] - off[r][s] for s in sorted(on[r]) if s in off[r]]) for r in on}
    change = diffs[coarse].mean() - diffs[fine].mean()
    boot = [rng.choice(diffs[coarse], len(diffs[coarse])).mean()
            - rng.choice(diffs[fine], len(diffs[fine])).mean() for _ in range(20000)]
    lo, hi = np.percentile(boot, [2.5, 97.5])
    print(f"{metric} s{coarse}-s{fine} {variant:7s} spread {spread:6.1f}  change vs off {change:+6.1f} [{lo:+.1f}, {hi:+.1f}]")
