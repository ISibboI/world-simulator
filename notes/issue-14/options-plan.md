# #14 options experiment: plan (2026-12-05)

Question (Sebastian, 2026-12-05): "Measure these options and report if 2 is really that good."
Option 2 = force-based trigger for closing trapped basins, executed by burial below the piece
threshold. Compared with B (rule) and D (force trigger, small basins as real slabs).

## Facts from the code (main a31efb0)

- The piece threshold is `events.min_subducting_area` = **0.3 %** of the surface (~123 cells),
  not 0.6 % / ~250 cells as the 2026-11-27 note says. Regions below it are no initiation
  candidates at all (`initiation_candidates`), and the split's old side must reach it.
- Breakup statics (#182/#195): section overload `S = max_ω ω·T_A / D(ω)`,
  `D = Σ F·s·ℓ (|v_t| + max(v_n,0) + 3·max(−v_n,0))`, `F` = 5e13 N/m. Breakups by closing are
  essentially absent (log: "0 closing").
- Initiation at boundaries uses a separate, 17× smaller strength scale,
  `initiation_resistance` = 3e12 N/m (McKenzie 1977; Mueller & Phillips 1991).
- The sheet's forces include ridge push only up to 80 Myr and the GPE of thickened continental
  crust; the margin GPE contrast of an old basin is not in them.

## Shared closure mechanic (B, C; D only above it uses real slabs)

A closing basin region R (connected oceanic-basement cells of one plate):
1. Its crystalline crust is underthrust below the rim as a sub-grid slab: booked as subducted
   oceanic crust (ledger `SubductedOceanic`/`SubductedTransitional`), its altered-crust carbon
   and marble to the slab (`trench_sediment.altered_subducted`, `marble_subducted`), as at
   trenches, so the carbon cycle returns them at arcs/the mantle.
2. Its sediment is scraped off and stacked onto the rim as metasediment (an accretionary wedge
   with the trench-accretion books: ledger subducted sediment −, accretion +; carbonate
   `carbonate_accreted`, marble `marble_accretion`), spread by the accretion profile with
   spill/delamination as for trench accretion.
3. The vacated area is refilled with new oceanic crust (ledger `NewSeaFloor`): the grid cannot
   shrink a plate interior without motion; on Earth sub-piece basins close by rollback with
   back-arc spreading behind (Calabria/Tyrrhenian, Hellenic/Aegean). This is the stand-in.
   Consequence to report: young, shallow floor displaces water (sea-level effect).

## Trapped regions (shared detection, every `breakup.interval` = 2 Myr)

Connected oceanic-basement cells of one plate; trapped if enclosed (no other-plate neighbour) or
marginal (≥ 50 % of its perimeter edges own-plate non-oceanic crust) and < 5 % of the surface.

## Triggers

- **A** baseline (`basin.mode=0`).
- **B** rule (`basin.mode=1`): trapped, < threshold, area-mean age ≥ 300 Myr, under far-field
  compression (the plate's loads do positive work on the best closing section, see C) → close.
- **C** force (`basin.mode=2`): for 6 great circles through the region's centroid, side A = plate
  cells on the positive side outside R, B = the rest (R subducts below A's margin). Loads = the
  breakup analysis's per-cell loads (net torque of the plate removed) plus the GPE push of the
  old basin at its margin: ridge-push force of its age, `F_b(t) = gρ_mα ΔT κ t (1 + 2ρ_mαΔT /
  (π(ρ_m−ρ_w)))`, t ≤ 80 Myr (≈ 3.3e12 N/m), on the rim cells toward the basin. Strength =
  `lithosphere_strength` (includes inherited orogenic/rift weakness and plume reheating); the
  basin's margin cells × sediment blanketing `1 − 0.5·h_bulk / 100 km` (conductivity contrast
  2 vs 3 W/m/K raises the isotherms by half the fill thickness). Overload = breakup limit
  analysis (same `limit_overload`) on the best of the 6 sections. Fires when ≥ 1. Then:
  < threshold → shared closure; ≥ threshold → passive-margin initiation split at the margin.
  Logged per region and analysis (debug): size, age, fill, overload, the work of plate loads and
  of the buoyancy push, the dissipation at the margin and elsewhere, and a "margin-only" ratio
  `(W_loads + W_b) / D_margin` (upper bound if the rest of the plate offered no resistance).
- **D** (`basin.mode=3`): as C, but below the threshold the region subducts as a real plate
  (split with `min_subducting_area` lowered to 0 for that split).

Expectation to test: with F = 5e13 N/m the section through the plate dominates the resistance,
so C fires rarely; if so, C's sensitivity to the strength scale (`basin.strength`) is measured.

## Runs and metrics

8 seeds × 1000 Myr barren default, `--snapshot-interval 100 --cell-dump`, A/B/C(/D), analysis
500–1000 Myr with `ancient.py`/`summ.py` (+ oldest trapped basin, trapped-sea area/age). Side
effects from the logs: plates, births/deaths, collision length, felsic + sediment balance, sea
level and its sediment part, carbon closure residual, crust mass ledger residual, runtime.
For C: fire count, ratios at firing, dominant inputs, where it fires.
Tests: closure keeps the mass ledger and carbon books closed and removes the old floor; mode 0
changes nothing.
