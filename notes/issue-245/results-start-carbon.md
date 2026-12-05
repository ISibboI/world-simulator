# PR #250: one explicit start carbon inventory (10 bar of CO₂)

Sebastian's decisions on #250 (2026-12-05): the start's CO₂ must not depend on any sediment
estimate; the whole start carbon is **one explicit number**, set for **pCO₂ = 10 bar**. The
explicit start of the other gases (N₂, …) comes with #247; their background is unchanged here.

## What changed
- `carbon.start_carbon` (mol, `--set carbon.start_carbon=`), default `presets::START_CARBON` =
  **2.75 × 10²¹ mol** of exogenic carbon (atmosphere + ocean). By the model's own partition
  (`carbon::exogenic_carbon`, ocean DIC buffer and solubility) with the start's 1.5× ocean:
  **pCO₂ = 10.00 bar** (1.79 × 10²¹ mol in the air, 0.96 × 10²¹ mol dissolved), forcing
  **+98.95 W/m²**.
- It replaces the three derived terms of main: the CO₂ of the faint-Sun forcing (~0.54 bar), the
  carbonate of the generated sediment cover (3.3 × 10²⁰ mol), and the seafloor law's alteration
  of the start's sea floor (4.3 × 10²⁰ mol). On main (post-#241) these gave **3.29 bar**.
- Removed: `src/tectonics/initial_sediment.rs` and all its parameters (`initial_sediment.*`,
  incl. the platform split and `platform_ocean_volume`, `biogenic_pelagic`, `platform_carbonate`
  of the barren preset), `Simulation::dissolved_cover_carbon`, `Simulation::altered_carbon_for`,
  `CarbonCycle::reference_seafloor_uptake`; `add_start_carbon` became `set_start_carbon(total)`.
  The faint-Sun compensation is no longer a default (only a test helper).
- Kept: the sea floor starts unaltered (`carbon.unaltered_start`) and the start has no sediment.
  `--co2` stays as an explicit override of the start's pCO₂ (then `start_carbon` = 0 and the
  forcing follows `--co2`): it is the natural unit for a climate experiment, and costs nothing.
- A warning at the start when the CO₂ exceeds the forcing fit (36× today's).
- Tests: `seed_carbonate_cover` (test-only) gives carbon/cover tests the carbonate cover the
  generator gave; `TODAY_LIKE_START` (viewer tests) now sets today's ocean, `start_carbon=0`, the
  faint-Sun forcing (+61.76 W/m²) and an altered sea floor; the sediment view test takes 10
  steps of erosion for sediment.

## Evaluation: barren, 8 seeds × 1000 Myr, main 875afa7 (post-#241, #249) vs 9f73b40

Means of 8 seeds (per-seed table: `analyse.py` on the run directories, all seeds exit 0):

| | main | 10 bar start |
| --- | --- | --- |
| start pCO₂ | 3.29 bar | 10.00 bar |
| start global mean T | 29.4 °C | 36.4 °C |
| max global mean T (any step) | 29.1 °C | 36.1 °C (36.4 at t = 0) |
| pCO₂ at 10 / 50 / 100 / 200 Myr | 2.48 / 0.96 / 0.69 / 0.60 bar | 8.18 / 2.85 / 1.35 / 0.83 bar |
| pCO₂ at 1000 Myr | 0.36 bar | 0.40 bar |
| below 1 bar after | 38–59 Myr | 113–193 Myr |
| alteration depth at start / 100 Myr | 1259 / 919 m | 1500 / 1102 m |
| altered sea floor at 100 / 1000 Myr | 0.67 / 0.62 × 10²¹ mol | 1.50 / 0.69 × 10²¹ mol |
| sediment carbonate at 1000 Myr | 1.33 × 10²¹ mol | 1.45 × 10²¹ mol |
| global mean T, 200–1000 Myr | 18.4 °C | 18.5 °C |
| permanent ice, 200–1000 Myr | 0.68% | 0.70% (0% in the first ~100 Myr) |
| land, 200–1000 Myr | 19.9% | 21.9% (scatter between seeds 13–28%) |
| carbon closure residual (end) | 6.3 × 10⁻¹⁴ | 6.8 × 10⁻¹⁴ of the reservoirs |
| water lost to space in 1000 Myr | 2.63 × 10¹⁷ kg | 2.47 × 10¹⁷ kg (0.012% of the ocean) |
| max stratospheric H₂O | 2.7 × 10⁻⁶ | 2.6 × 10⁻⁶ |
| runtime (GitHub runners) | ~1140 s | ~1140 s |

Reading:
- **Drawdown.** Most of the extra carbon goes into the unaltered sea floor (1.5 × 10²¹ mol by
  100 Myr, twice main's), helped by the deeper alteration of the higher CO₂ (#241: 1500 m at
  10 bar). pCO₂ reaches 1 bar after ~110–190 Myr instead of ~40–60, and from ~200 Myr on the
  run is on main's track: the climate of 200–1000 Myr and the end CO₂ are the same within the
  scatter between seeds. The carbon-cycle model's own range for 4.0 Ga (0.01–1 bar,
  `notes/issue-208/early-co2-and-escape.md`) is reached after ~150 Myr.
- **No runaway, no moist greenhouse.** The hottest state is the start, 36.4 °C global mean
  (~45 °C at the equator), cooling as the CO₂ falls. The stratosphere stays dry (cold trap) and
  the escape loses as little water as on main.
- **Conservation** closes to ~10⁻¹³, as on main.

## Caveats (for Sebastian)
- **The CO₂ forcing is extrapolated far beyond its fit**: Byrne & Goldblatt (2014) fitted to
  36× today's CO₂; 10 bar is ~36 000×. The +99 W/m² is the fit's extrapolation, not a radiative
  transfer result; at bar levels pressure broadening and the CO₂ continuum matter, and
  radiative–convective models give a different (likely larger) greenhouse effect for 10 bar. No
  clamp was added; whether to clamp or replace the forcing at high CO₂ is a decision for you.
- **The climate model keeps a 1 atm atmosphere** (#243/#247): heat capacity, lapse rate,
  pressure broadening and the H₂O cold trap do not see the 10 bar (11 bar with the background).
- **The other gases** keep their background; #247 is to set their start explicitly.
- The start is ice-free and hot for ~100 Myr; the land and the climate after ~200 Myr are as on
  main.
- **What "10 bar" means in the model:** `atmospheric_carbon` converts pCO₂ to moles with the
  molar mass of air (29 g/mol). In an atmosphere of 10 bar CO₂ the mean molar mass is ~42 g/mol,
  so the same 1.79 × 10²¹ mol in the air would weigh as ~13–14 bar. This belongs with #243 (the
  atmosphere's own mass and composition); it changes how "10 bar" reads, not the code here.
- `--co2` sets the forcing of all gases at the start (as before); with the reduced gases on, its
  CO₂ is slightly higher than the ratio given (barren: ~1.2× for `--co2 1`).
  `--set carbon.start_carbon=` gives the CO₂ exactly and wins over `--co2`.

Independent check: [review-results-2.md](review-results-2.md) (nothing blocking; stale docs fixed).
