# #235: mantle reservoirs for carbon and water — implementation and results

Plan: [plan.md](plan.md) (reviewed: [review-plan.md](review-plan.md)). Decisions taken
(Sebastian, 2026-12-19): D1 start mantle carbon 1.82e22 mol; D2 start mantle water 1.57e20 kg
(39 ppm); D3 van Keken et al. (2011) slab law with the slab interior warming 0.5 K per K of T_p
(`mantle.deep_sensitivity`, **an upper bound**: van Keken et al. say only "less than ΔT_p/2");
D4 scope as planned; D5 `mantle.water` off by default, `mantle.carbon` and `mantle.slab_thermal`
on; D6 the run budget.

Framing: an Earth-like planet, not Earth; physical plausibility, not Earth's numbers; grid
effects of the ~110 km cells accepted (#64).

## 1. What was implemented

New module `src/mantle.rs`: `MantleParams` (prefix `mantle.`), the slab record by thermal
parameter Φ (`SlabRecord`, 32 bins of ln Φ, 30–30 000 km), van Keken et al.'s slab temperature
fits with the T_p shift, the retention table, the decarbonation test, the `MantleWater`
reservoir, Höning et al.'s global φ for the log. Changes elsewhere:

| where | what |
|---|---|
| `tectonics/boundaries.rs` (subduction branch of `resolve_ownership`) | Φ per subducted sample (age of its sea floor, else of its crust, × the segment's convergence, else the plates' relative speed at the cell, ≥ 1 km/Myr) and the record of its area, altered carbon, marble and subducted sediment carbonate; `eclogite.rs` records the foundered altered carbon. Feeds nothing in the tectonics. |
| `carbon.rs` | `CarbonParams::mantle`; `N_m` in `CarbonBudget::mantle`; the mantle sources (ridges, wedge, plume tails, LIPs) × `N_m/N_ref`; with `slab_thermal` the survived parts of the carbonate and altered-crust buffers (`CarbonBudget::survived`): of the survived part the arcs return `slab_return` (0.5), the rest goes into the mantle; the decarbonated part returns at arcs in full; `CarbonState` gains the mantle carbon, scale, processed mantle, deep ingassing and survived shares. |
| `planet.rs` | the slab record's increments per step; `MantleWater` (with `mantle.water`) stepped after the carbon step; the carbon partition with the mantle as a reservoir. |
| `tectonics/mod.rs` | `exchange_mantle_water()` (ocean volume, sea level re-solved, `SeaLevelBudget::mantle_water`), `slab_record()`, `water_exchanged()`. |
| `main.rs` | log lines "mantle carbon (#235)" (per snapshot) and "mantle water" (per step); the sea-level budget's "mantle water" term when non-zero. |
| viewer | two rows in the planet panel, "Mantle carbon" (N_m/N_ref) and "Ocean" (surface water / today's ocean), with sparklines; `GlobalStatus` + 2 floats, history codec version 24 → 25 (old browser histories are discarded on load, as on every bump). Checked on a virtual screen at 1280×800 and 420×800 (read-only rows in the existing list, no new input elements). |

**Re-derived against current main (#307 plume CO₂, #300/#301/#306/#308).** `N_ref` comes from
the ridge coefficient (0.03 mol/kg, unchanged) and the 60 km melting column: `F̄` = 0.103,
`c_ref` = 3.08e-3 mol/kg (37 ppm C), `N_ref` = 1.230e22 mol (unchanged from the plan). #307's
plume tails degas `tail_carbon` = 0.005 / 0.044 = 0.114 mol per kg of tail magma; at the
reference concentration that is 37 kg of processed mantle per kg of tail magma (F ≈ 2.7%, a
plausible low degree of melting for plume tails); the water from the tails follows the same
processed mantle. LIPs: 23 kg per kg (their coefficient implies an enriched source).

**Deviations from the plan** (simplifications, none changes a law):
- `MantleParams` is a field of `CarbonParams` (`--set mantle.NAME=` dispatches to it) instead of
  a seventh parameter group; no change of `Planet::new`'s signature.
- The mantle's water is exchanged in its own `exchange_mantle_water()` call after the carbon
  step (its own sea-level solve and budget term), not merged into the escape's
  `remove_water()`.
- The water closure is on water mass: surface water + mantle water + water removed by the escape
  (incl. the gases' water use) stays the start's (test `mantle_water_closes_the_water_books`, and
  `MantleWater::residual` logged every step, ≤ 5e-15 in all runs). The hydrogen-atom closure
  including the gases (plan §5) is covered by the existing escape tests; the volcanic H₂ keeps
  its source outside the water budget, as planned (§3.3).
- The Φ fallback speed (segments without convergence) is the plates' relative speed at the cell,
  not its boundary-normal part (an upper bound; such contacts are a minority).
- `slab_thermal` acts only on the reservoirs that are on (`mantle.carbon=0` restores main's
  carbon cycle whatever `slab_thermal` says).
- `mantle.water_rheology` (plan step 8, optional) is **not** implemented: a follow-up together
  with #279's derived drag.

**Off = main.** With `--set mantle.carbon=0` (water is off by default) the state hashes at 0 and
100 Myr of seed 8 equal main 251f63e's (`~/baselines/runs/251f63e-main-s8-15x1000`):
66815b824773bc30, aec568e77cfad4d5. Run time per seed is unchanged within noise (A1 1575 s,
A2 1545 s, A3 2025 s per 1000 Myr on GitHub runners against main's 2275 s for seeds 8–15).

**Tests** (all pass; fmt, clippy native and wasm32 with `-D warnings`, doc clean): fits at
Φ = 1000 km (926/887/707 °C), decarbonation thresholds of plan §3.2 (within 3%), the retention
law gives 0.34 on van Keken et al.'s 56 zones (their own 0.34), bins, reference and start
inventories, water budget closure, relaxation and floor, fixed share; carbon: reference
inventory = the infinite mantle bit for bit and 2× inventory doubles the mantle sources; the
mantle's increments equal the cumulative counters over 40 000 steps and relax to the balance;
deep share: cold slabs = fixed split bit for bit, hot slabs return everything at arcs, a
1600 °C mantle decarbonates a bin that survives today; planet-level carbon closure tests now
run with the reservoir on; planet-level water closure on/off.
