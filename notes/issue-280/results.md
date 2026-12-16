# #280: results

Plan, cause and fix: [plan.md](plan.md).

## Reproduction and cause

`abc-nolidc` seed 5 (#275, commit e68fb66, `--set lithosphere.lid_continents=0`), re-run on tktie
with debug lines in the erosion (`agent-scratch/repro-s5*`, not committed). State hashes at 0, 50
and 100 Myr match those of the run with the fix (below), so up to the failure it is the same
run. In the step that ends at 137 Myr:

| | the seed (cell 39516) | its 6 neighbours |
|---|---|---|
| start, erosion's surface | −7260 m | −1435, +115, +559, −1435, +103, −7002 |
| end, per cell (after deposition) | −5085 m | −50, +68, +214, +103, +262, −3591 |
| end, with sample means | −5085 m | **+82**, +59, +521, +82, +262, −3591 |

The step's sediment filled the trench (2.2 km on the seed, 3.4 km on its deep neighbour). The
last outlet below sea level (−50 m) became +82 m once the cells that show one crust sample took
their mean. The ocean flooded from the seed was then 3 cells (34 390 per cell). `spill_sea`
solved the sea level at that pocket's rim (+59 m dry) with a deficit of 1.583e18 of the
1.583e18 m³: all the water was poured into the "basin" behind the rim, which was the real
ocean. After that the climate failed: global 4.9e6 °C in the original run, tropics 1.3e8 °C at
140 Myr in the re-run.

## The failing cases with the fix

The fix applied on e68fb66 (a temporary commit, run through `runs`, 300 Myr):

| case | pour over sills, max at the snapshots | global temperature at the snapshots | pCO₂ at 300 Myr | errors |
|---|---|---|---|---|
| abc-nolidc seed 5 (failed at 137 Myr) | 0 km³ | 20.3–34.3 °C | 1.37 bar | none |
| sweep-abc-high-1350 seed 2 (failed) | 5.7e5 km³ (an ordinary sea-fed lake of 147 cells, 1.55 m of sea level) | 15.6–30.2 °C | 0.84 bar | none |

The third case (`diagabc/c1550oneside` seed 1) used a diagnostic commit (5514a7d) that is not on
main and was not re-run.

## No change otherwise: 8 seeds × 1000 Myr, paired with main

The new check runs in every erosion step, so the full pairing was run: main (b4b1c64) against
the fix (e74815e), `--duration 1000 --snapshot-interval 100`, seeds 0–7, on GitHub runners.

- **All 88 state hashes are identical** (11 snapshots × 8 seeds). In these runs the seed is
  never cut off, the check returns the seeds unchanged, and the runs are bit for bit the same.
- Runtime: mean 1636 s for main and 1623 s for the fix (runner noise; the check is one BFS over
  the cells a few times per step).
- No errors in either run.

Commit 0241bf5 only adds tests, a debug log line and comment/wording changes, so it changes no
results.

## Tests

The two `erode` regression tests fail without the fix, with the lakes taking 2.206e18 of
2.208e18 m³ and 2.205e18 of 2.206e18 m³. They pass with it. Full suite: 719 passed, 6 ignored.
fmt and clippy (`-D warnings`, `CARGO_BUILD_WARNINGS=deny`) are clean.

## Could NaN still get into the carbon budget or the climate this way?

The NaN came from the lakes taking the ocean: `set_lake_water` left an ocean of 6e5 km³, the
carbon cycle's ocean mass went to ≈0, and the climate followed. After the fix, the ocean's seed
on every surface the erosion uses lies in that surface's largest body of water. A sill-pour
basin therefore lies outside that body and cannot contain the ocean. Two guards are added on
top:

- an `error!` when the lakes hold more than half of the planet's water;
- an `assert!` that the carbon cycle's greenhouse forcing is finite, so a run stops with a clear
  message instead of carrying NaN on.

Caveat: a run that lost most of its water to space could trip the `error!` legitimately (it is
only a log line). The assert ends such a run with a panic rather than a NaN climate.
