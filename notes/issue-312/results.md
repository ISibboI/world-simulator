# #312 results

## Root cause

Not the hydrology: it was handed a broken surface. Seed 0 at f457382, rerun twice on GitHub
with diagnostics (branch `agent/issue-312-diag`, not for main; the crash is deterministic, same
ERROR and panic as the original run):

1. **Erosion inputs** (dumped every step from 4930 Myr): through 4933 Myr all healthy
   (relief −9.7…+4.3 km, crust density ≤ 2972 kg/m³, ocean on 27 600 cells). At 4934 Myr,
   before the hydrology ran, 271 cells of plate 1 had crust density up to 4.1e15 kg/m³ and a
   dense lower crust up to 1.1e16 m; one of them sank isostatically so deep that the sea level
   fell to −9.35e16 m: every other cell lay ~1e17 m "above sea level", and the whole ocean
   (1.58e18 m³) sat in that one cell (ocean area 1.245e10 m² = one cell, depth 1.27e8 m in the
   log). The hydrology then filled the rest of the planet as lakes (3.7e35 m³), the climate saw
   one ocean cell, and the sheet ran away a step later.
2. **Tectonic phase probe** (extremes of the surface crust after every phase from 4933 Myr):
   everything healthy up to `rotations` of the substep ending at 4934 Myr; `apply_additions`
   then breaks the 271 samples at once (thickness exactly 75 000 m = `max_crust_thickness`,
   density 4.1e15 kg/m³, formerly oceanic samples of zero thickness).
3. **Mechanism** (`boundaries.rs`, collision stacking): for a lower-plate sample that resists
   subduction, the stacked thickness was
   `loser.thickness − co2_marble / loser.density + sediment_mass / ρ_metasediment`.
   A sample with **zero crystalline crust and density 0** holds no marble, so the middle term
   is 0/0 = NaN. Such samples are rare: at 4900 Myr 5634 cells show zero-thickness crust, of
   which 5627 have density 2900 kg/m³ and only 7 have density 0 (likely from mixing
   zero-thickness neighbours, e.g. gap healing's `mass / thickness.max(1e-9)` with mass 0;
   not traced). The addition then had thickness NaN and density `mass / NaN.max(1e-9)` =
   mass / 1e-9 (f64::max ignores NaN); `apply_additions` filled each reached sample up to the
   cap (`NaN.min(room) = room`) with that density.
   Zero-thickness oceanic crust exists only late in the run (5634 cells at 4900 Myr, none
   at 4500): the old linear ridge melt law gives no crust from the cooled mantle (#208). Ridge
   crust of zero thickness is #208's matter and the precondition; the 0/0 is a bug in any
   case.

**Fix:** `stacked_thickness`: the marble CO₂ term is 0 when the marble CO₂ is 0. Bit-identical
by construction wherever the old expression was finite.
Regression test `stacking_a_sample_without_crystalline_crust_is_finite`.

## Aborts (#312 items 1–2)

`src/plausibility.rs`, called through `Planet::check_plausible`, which panics like the speed
abort (#302/#306) with the quantity, value, time and `--no-plausibility-checks`:

| check | where | bound | healthy runs (max seen) |
| --- | --- | --- | --- |
| surface relief | before `erode` | finite, ±100 km | −10.4…+5.3 km |
| crust density | before `erode` | finite, 0…5000 kg/m³ | ≤ 2993 kg/m³ |
| lakes | after `erode`, before the clamp in `set_lake_water` | finite, ≥ 0, ≤ planet's water; lakes take < 50% of the ocean per step (ocean ≥ 1% of the water) | ~1e13 m³ of 1.58e18 (seed 0, 4930 Myr) |
| temperatures | start of the carbon step | every cell's annual mean (so global and zonal) finite, −150…+300 °C | cells −46…+49 °C (snapshots), global 18…37 °C |
| bottom water | after the carbon step | −150…+300 °C (unless NaN: no ocean to solve) | 1.5…14 °C |
| carbon | after the carbon step | pCO₂, exogenic carbon, carbon in the air, ocean volume finite and ≥ 0; forcing finite | pCO₂ 0.0013…7.2 bar |

Healthy maxima: the 16 × 1000 Myr runs below, the 251f63e baseline dumps and seed 0 to 4933 Myr
(f457382, 5000 Myr run). With these checks the #312 run would have stopped at 4934 Myr with
"the crust density of 271 cell(s) is outside 0 to 5000 kg/m³ at 4934.0 Myr, at cell … 4.1e15
kg/m³" instead of three steps later in the sheet.

## Evaluation

- Hydrology, climate and carbon checks on (6cd6d7c, before the surface check and the fix),
  seeds 0–7 × 1000 Myr: no abort, no ERROR.
- Checks on, seeds 8–15 × 1000 Myr (6cd6d7c) vs main 251f63e baseline
  (`~/baselines/runs/251f63e-main-s8-15x1000`): 88/88 state hashes identical.
- Final branch (all checks incl. the surface check, and the fix; e2e7ecc), seeds 8–15 ×
  1000 Myr vs main 251f63e: 88/88 state hashes identical, no abort. No long run had the
  surface check on; its bounds are checked offline against the dumps (table).
- **Fix confirmed on the failing case:** f457382 + the fix only, seed 0 × 5000 Myr (GitHub):
  state hashes identical to the original run at all 50 snapshots to 4900 Myr; it passes 4934 Myr
  and ends at 5000 Myr without an ERROR or panic (global mean 20.5…36.9 °C over the run, pCO₂
  0.0062 bar at the end).
- CI: fmt, clippy (native and wasm32, all targets and features, `-D warnings`), doc, 780 tests.

Runs: 8 + 8 + 8 (1000 Myr) and 4 long seed-0 runs (repro ×2 counting the redundant one,
probe, fixed), ~28 seed runs.

## Caveats and overlap

- The fix touches `src/tectonics/boundaries.rs` (one expression, collision stacking), outside
  hydrology/climate/carbon. Overlap: #208 (zero ridge crust is what produces the density-0
  samples; with #208's new melt law they may become rare) and #303 (tectonics), not their
  files' logic otherwise.
- Zero-thickness crust samples with density 0 may hide more 0/0 cases elsewhere; the new
  surface check stops the run at the first broken column instead of three steps later.
- The checks panic (like the speed abort), which also ends the viewer/web worker.

## Main's 4000 Myr speed aborts are a different failure

6 of 8 main seeds × 4000 Myr (`~/baselines/runs/3b5baa6-main-8x4000`) stop at 3557–3978 Myr
with the speed abort of #302. Seed 4 rerun on this branch (fix and all checks on) stops at the
same step (3557 Myr, plate 11 at 90.8 cm/yr), and no plausibility check fires before it: the
0/0 fixed here is not behind those aborts.
