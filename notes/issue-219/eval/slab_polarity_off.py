"""Off arm of the slab-girdle metric (#219): the geoid-kernel-weighted mean sin² latitude of the
slab masses, from the TPWDIAG lines of the diagnostic runs (main without polar wander)."""
import re
import statistics
import sys
from pathlib import Path

KERNELS = [-0.0403, -0.0836, -0.1104, -0.0602]  # stage means, default layers (plan 3.2)
for seed_dir in sorted(Path(sys.argv[1]).glob("seed-*")):
    per_time = {}
    for line in open(seed_dir / "log.txt", errors="replace"):
        if "TPWDIAG slab" not in line:
            continue
        t = float(re.search(r"time=([0-9.]+)", line).group(1))
        s = int(re.search(r"stage=(\d)", line).group(1))
        m = float(re.search(r"mass=([-0-9.e+]+)", line).group(1))
        zz = float(re.search(r" zz=([-0-9.e+]+)", line).group(1))
        a = per_time.setdefault(t, [0.0, 0.0])
        a[0] += abs(KERNELS[s]) * zz
        a[1] += abs(KERNELS[s]) * m
    values = [w / m for t, (w, m) in sorted(per_time.items()) if m > 0 and t >= 100]
    print(f"{seed_dir.name}: time mean {statistics.fmean(values):.3f} over {len(values)} steps (t ≥ 100 Myr), "
          f"range {min(values):.3f}–{max(values):.3f}")
