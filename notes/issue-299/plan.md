# #299: why are ~53% of the continents flooded? (plan)

Investigation only. Goal: an Earth-like planet, not Earth. Earth's ~30% flooded continental crust is
a reference point, not a target. Effects of the ~110 km grid are accepted (#64).

## Data (reuse, no new runs first)

- `~/baselines` 8698799 (8 seeds, barren default, 1000 Myr, 6 subdivisions, cell dumps every 100 Myr):
  the main analysis. Main since then adds only #296 (behaviour-neutral by default).
- `~/baselines` 44ba184 (8 seeds, snapshots every 50 Myr): log series, second sample.
- Earlier dynamic ablations in the notes: #208 phase 3 (start ocean 1.0× vs 1.25×) and #273
  (trench suction at a fixed 1350 °C mantle).

## Method

1. **Series** from the logs (`logseries.py`): flooded share, freeboard, thickness, sea level, T_p,
   oceanic crust per snapshot, and per-seed means over 200–1000 Myr.
2. **Breakdown** from the dumps (`budget.py`): flooded share by crust type (craton keel > 0.5,
   age > 500 Myr), distance from the continent's edge (cell rings), water depth, thickness, and the
   hypsometry of the continental crust around sea level.
3. **Static isostatic budget** (`budget.py`): from the dry elevations of the cells (Airy, as in
   `src/isostasy.rs` and `Crust::dry_elevation`), remove one cause at a time and solve the sea level
   again for the same water: the hot mantle's extra melt in the sea floor, the extra 0.25 ocean,
   sediment, dynamic topography, Earth's sea-floor age distribution, thicker or 2800 kg/m³
   continents. This gives each cause's sea-level change and flooded share, without feedbacks.
4. Compare the static numbers with the earlier dynamic ablations to see how much erosion and
   tectonics re-grade the continents to a new sea level.

## Runs

**0 new runs** planned. A dynamic ablation on current main (e.g. 1.0× ocean, or the hot ridge crust
off, 8 seeds × 500 Myr each = 8–16 runs) only if the conclusion turns on it. It did not (see
results): the two earlier dynamic ablations already give the size of the feedback.

## Coordination

#277 (mafic underplating) and #297 run in parallel; measured on main only, their likely effect is
noted in the results.
