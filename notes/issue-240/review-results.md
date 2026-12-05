# #240 round 2: independent evaluation of the implementation and results

Evaluated: branch `agent/issue-240` at `e62e463` (code `e185d23`), `git diff origin/main -- src`,
[plan-2.md](plan-2.md), [results.md](results.md), [barren-analysis.txt](barren-analysis.txt).
Logs: new `~/tasks/issue-240/runs4/barren`, baseline `~/tasks/issue-208/runs6/barren` (8 seeds
each). The design (per-m² law, d_alt law, area weighting, per-sample cap, return of unplaced
carbon) was set by the owner and is not reviewed here. Judged against an Earth-like planet, not
Earth. No builds, tests or simulations were run.

## Verdict

**Accept.** The implementation matches the decided design. The water-filling is exact, the
carbon balance closes, the units are consistent, and the results' claims hold against the logs.
Nothing physically implausible for an Earth-like planet. Nothing in the code is required to
change. Required: one small correction in results.md (finding 5). The rest is optional hardening.

## What was checked and holds

- **Law and units.** `seafloor_uptake` now returns mol/m². `u₀ = 0.015 × 2900 × 7000 = 304.5`
  mol/m². The sink is `ridge_crust / NEW_CRUST_AREAL_MASS × u` (kg/yr → m²/yr). The cap uses
  `X_cat ρ min(d_alt, H)` at the same pressure `e^x · P_ref` as the kinetics, so the implicit
  step stays monotone: `c(1 − e^{−k/c})` rises in both `c` and `k`, and d_alt never falls with
  pCO₂, inverted anchors included. `slab_carbon` is converted back to mol/kg
  (`/ NEW_CRUST_AREAL_MASS`). `Crust::altered_carbon()` is mol/m²
  (`thickness × density × mol/kg`). Room, capacity and λ are all in mol/m², and the stored value
  is `added / (thickness × density)` in mol/kg. Consistent everywhere.
- **Water-filling** (`alter_sea_floor`). Samples are sorted by room/weight, and filled samples
  are taken off `remaining` and `weight_left` until `room/w ≥ remaining/weight_left`. λ is then
  exact: Σ min(λw, room) = total. When every sample fills, λ = ∞ and each gets its room. Samples
  with no room (fill 0) sort first and are handled correctly. With no eligible sample nothing is
  placed and everything is unplaced (the old fallback by mass is gone, as planned).
- **Conservation.** `unplaced = carbon − placed` (clamped at 0), so placed + unplaced = given up
  to rounding. `Planet::alter_sea_floor` passes `unplaced` to `CarbonCycle::return_unplaced`,
  which adds it to the exogenic carbon and takes it off `budget.seafloor_burial`,
  `state.seafloor_burial` and `sinks.seafloor`. The budget closes (the unit test checks it). The
  max relative closure residual in the runs is 6.5 × 10⁻¹⁴ (baseline 2.3 × 10⁻¹⁴): rounding.
  The CO₂ catching up in the next step is the same pattern as the reduced gases' `exchange`.
- **Unaltered start (#239 option 3).** `altered_initialized = unaltered`, so there is no seeding.
  The start's carbon comes from `altered_carbon_for(uptake, τ, depth, X_cat)`, which runs the
  same capped code as `initialize_altered_carbon` with `place = false`. The test checks that the
  two agree and that measuring changes nothing. Depth and uptake are both taken at the
  pre-addition CO₂, so they are consistent with each other and with #239's convention.
  `init_carbon` 4.33 × 10²⁰ vs 4.04 × 10²⁰ mol (+7 %) checks out: `init_uptake` 1.58 × 10⁶
  mol/m² = 0.078 mol/kg vs 0.073, from the higher cap at ~0.5 bar.
- **CO₂ safety.** The step is implicit in ln r. The test uses a 1000× seafloor law and no
  degassing over 12 steps. It asserts that the sinks never exceed the carbon plus the
  degassing, that the carbon never goes below −10⁻¹⁵ of the inventory, that the ratio stays
  finite and non-negative, and that it falls monotonically to < 10⁻². `return_unplaced` only
  adds carbon. Adequate.
- **Warning.** One `warn!` per step, only when `thin_samples > 0`. The captured-log test checks
  that there is one line and what it contains. In the logs: 933 warnings over 8 seeds
  (116.6 ± 74.7 per seed), matching the table.
- **Numbers.** `analyse.py NEW BASE` reproduces `barren-analysis.txt` exactly. I extracted the
  early drawdown independently from the `carbon:` lines:

  | | pCO₂ 1 / 20 / 50 / 100 Myr | seafloor sink at 10 Myr | 1/e time (min–max over seeds) |
  |---|---|---|---|
  | new | 3.27 / 1.74 / 0.96 / 0.69 | 32.5 Tmol/yr | 36 Myr (30–44) |
  | base | 3.17 / 2.10 / 1.22 / 0.77 | 23.4 Tmol/yr | 54 Myr (44–68) |

  These match the results. pCO₂ 0.551 → 0.482 bar (−12.5 %; seed SDs ~0.03, so this is well
  outside the noise). The seed ranges of the 1/e time barely overlap. Spill: at most 5.1 × 10¹⁵
  mol per 20 Myr snapshot, against ~1.8 × 10²⁰ mol buried per 20 Myr, so < 10⁻⁴ holds.
  Unplaced: 0 steps above the 10⁻⁹ threshold, 4.8 × 10⁷ mol per run in total (rounding), so
  "nothing unplaced" holds.

## Findings

1. **Low, optional: robustness of λ under rounding.** `remaining` and `weight_left` are reduced
   by subtraction. If, at near-total saturation, the only samples left unfilled have weights
   below the rounding error of `weight_left` (e^{−age/τ} < ~10⁻¹³, crust older than ~300 Myr
   with τ = 10), `even` can come out ≤ 0. Then `min(λw, room)` ≤ 0 for every sample, *including
   the ones already counted as full*, so nothing is placed and all of it returns as unplaced.
   Conservation still holds (the budget closes through `return_unplaced`), but the placement is
   wrong for that step. This is very unlikely and was not seen. A one-line guard:
   `lambda = even.max(fill(previous filled sample))`, or clamp `remaining` at 0 and give filled
   samples their full room.
2. **Low, optional: stale cap diagnostics at t = 0.** `add_start_carbon` updates
   ratio/pressure/forcing but not `alteration_depth` / `seafloor_max_*`. The t = 0 `carbon:`
   line therefore prints "alteration depth 865 m, 0.457 mol/kg" next to pCO₂ 3.28 bar (seed 0,
   line 33), where 1256 m / 0.664 is right. Display only: every step recomputes it before
   `alter_sea_floor` uses it. Refreshing the three fields in `add_start_carbon` fixes it.
3. **Low, optional: test coverage of the wiring.** `return_unplaced` (CarbonCycle) and
   full-crust return (Simulation) are each tested, but no test drives `Planet::alter_sea_floor`
   with a full crust and checks the planet-level closure (`carbon_partition`). A small
   planet-level test with a tiny `seafloor_alteration_depth_min/max` (e.g. 1 m) would cover the
   join. The runs never had unplaced carbon, so the end-to-end path is untested in practice.
4. **Info: why pCO₂ is 12 % lower.** At the run's ~0.5 bar the new cap is 0.44 vs 0.26 mol/kg.
   For the same kinetic k (~0.09 mol/kg) that makes the saturated uptake ~7–8 % larger. The
   effective CO₂ exponent of the capped law is ~0.23 (0.9 × 0.23 from the kinetics plus
   0.1 × 0.25 from d_alt). A 12 % lower pCO₂ only takes back ~3 %. The rest comes from the
   0.3 K cooler climate (with Ea = 92 kJ/mol the kinetics fall ~4 %/K of bottom water) and ~1 %
   lower sources. The explanation in results.md ("weak exponents amplify a small change") is
   right in direction but leaves out the temperature feedback. Optional one-line addition.
5. **Minor, required (doc): thin-sample counts.** results.md says the warning fires "for 1–17 of
   ~41 000 samples". The logs give up to **26** in one step (seed 6). Per-seed maxima are
   12 / 8 / 4 / 2 / 3 / 3 / 26 / 1. The seed 2 dump's "10–17 samples 0.8–1.5 km" counts all
   thin oceanic samples, while the warning counts only eligible samples thinner than d_alt
   (at most 4 in seed 2). Please correct this to "1–26 (per-seed maxima 1–26)" and say that
   the dump counts differently.
6. **Info: thin samples as a gap-healing artefact: plausible, lightly evidenced.**
   `heal_gap` fills an enclosed hole with 1/(k+1) of each of its k neighbours. Each fill thins
   the patch by ~k/(k+1), so ~10–15 repeated fills at one spot take 7 km down to ~1 km, with
   mixed ages and a few % of felsic material. That matches the dump. The evidence is one seed's
   dump; seed 6 (26 samples) was not inspected. The effect on carbon is negligible (spills
   < 10⁻⁴, nothing unplaced), so this does not need more work here. Crust ~1 km thick inside a
   plate is not plausible as real oceanic crust, but it is a grid/resampling effect, and the
   owner has accepted those (#64). If it should be looked at, the right place is a tectonics
   issue, not #240.

## Physical plausibility (Earth-like planet)

- d_alt 760–1260 m over the run, cap 0.40–0.67 mol/kg of 7 km crust: within the decided law.
- Stored carbon: mean 1.2 / 2.0 / 2.1 × 10⁶ mol/m² (< 20 / 20–60 / ≥ 60 Myr). That is
  ~2–4 wt % CO₂ within the altered ~840 m. The fullest sample (9.5 × 10⁶ mol/m² at ~1.25 km) is
  ~11 wt % CO₂ in its altered layer. At 0.5–3 bar CO₂ these are plausible, and comparable to
  heavily carbonated Archean greenstone tops. Nothing exceeds the cation stoichiometry (fullest
  0.97 of capacity).
- The sinks still balance the sources (10.89 vs 10.80 Tmol/yr), seafloor share 82 %, as in the
  baseline. Drawdown from ~3.3 bar with an e-folding time of ~36 Myr is a plausible geological
  timescale.
- The −0.3 K change in the long-term climate is small.

## Required vs optional

- **Required:** finding 5 (correct the thin-sample count in results.md).
- **Optional:** 1 (λ guard), 2 (refresh the cap fields at the start), 3 (planet-level wiring
  test), 4 (mention the temperature feedback).
