# #312 plan: late-run blow-up (lakes 3.7e35 m³ at 4934 Myr)

1. **Aborts** (`src/plausibility.rs`, called from `Planet::check_plausible`): pure check functions
   returning `Result<(), String>`; the planet panics with the message, the time and the switch,
   like the speed-limit abort of #302/#306. `--no-plausibility-checks` turns them off. They only
   read the state, so healthy runs keep main's state hashes.
   - Hydrology (after `erode`, before `set_lake_water`, which clamps): lake volume non-finite,
     negative or above the planet's water; or the lakes taking more than half the ocean in one
     step (unless the ocean is already below 1% of the water).
   - Climate (start of the carbon step): every cell's annual mean (so also the global and every
     zonal mean) finite and in −150…+300 °C.
   - Carbon (after the carbon step): pCO₂, exogenic carbon, carbon in the air, ocean volume
     finite and ≥ 0; forcing finite; the bottom water (when defined) in −150…+300 °C.
2. **Root cause**: no restart from snapshots, so seed 0 rerun to 4935 Myr at f457382 plus a
   diagnostic (branch `agent/issue-312-diag`, not for main) that logs and dumps the erosion's
   inputs from 4930 Myr; a replay test runs `erode` on a dump bit for bit (checked on a short run).
3. **Evaluation**: 16 seeds × 1000 Myr with the checks on (no abort; seeds 8–15 against
   main's 251f63e baseline for the state hashes), the repro and probe runs, the fixed seed 0 to
   5000 Myr, the bounds' margin against healthy runs.
4. **Added after the repro** (the hydrology was handed a broken surface): a surface check
   before the erosion (relief ±100 km, crust density 0–5000 kg/m³), and the fix of the 0/0 in
   collision stacking (`boundaries.rs`, see results.md).
