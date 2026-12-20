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
reservoir, a proxy of Höning et al.'s global φ for the log. Changes elsewhere:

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
  `MantleWater::residual` logged every step, ≤ 2.2e-14 in all runs, but that residual holds by construction). The hydrogen-atom closure
  including the gases (plan §5) is covered by the existing escape tests; the volcanic H₂ keeps
  its source outside the water budget, as planned (§3.3).
- The Φ fallback speed (segments without convergence) is the plates' relative speed at the cell,
  not its boundary-normal part (an upper bound; such contacts are a minority).
- `slab_thermal` acts only on the reservoirs that are on (`mantle.carbon=0` restores main's
  carbon cycle whatever `slab_thermal` says).
- In legacy modes the books close but differ from plan §5: with `carbon.carbonate_sediment=0`
  `N_m` is also debited with the fixed sediment and metamorphic terms (booked as mantle
  degassing there); with `carbon.enabled=0` the reservoir is not frozen; with
  `carbon.altered_crust_samples=0` (#196's booked reservoir) the slab law does not act on the
  altered crust. The planned tests (f) for these modes are not written; the default model
  uses none of them.
- `mantle.water_rheology` (plan step 8, optional) is **not** implemented: a follow-up together
  with #279's derived drag.

**Off = main.** With `--set mantle.carbon=0` (water is off by default) the state hashes at 0 and
100 Myr of seed 8 equal main 251f63e's (`~/baselines/runs/251f63e-main-s8-15x1000`):
66815b824773bc30, aec568e77cfad4d5 (local run); and seed 0's (run `agent-scratch/runs/off100`)
equal main's seed 0 in `3b5baa6-main-8x4000` (same source tree): d9b790536cfca0af,
9d5f20e996a4206a. Run time per seed is unchanged within noise (A1 1575 s,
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

## 2. Runs

All runs: barren default, 6 subdivisions, `--snapshot-interval 100 --cell-dump`, seeds 0–7,
branch commits e2675a6 / 961d017 (identical model). Numbers: mean ± SD over seeds; paired
differences mean ± standard error over the seeds; analysis script [analyze.py](analyze.py).

| arm | settings | seeds × Myr | where |
|---|---|---|---|
| A0 / L0 | main 251f63e (= 3b5baa6): `~/baselines/runs/3b5baa6-main-8x4000` (seeds 0, 7) and `~/baselines/runs/251f63e-main-s1-6x4000` (seeds 1–6, run by this task: the 3-seed GitHub batches of the first baseline returned no result) | 8 × 4000 | baselines |
| A1 | default of this PR: carbon + slab_thermal on, water off | 8 × 1000 | `agent-scratch/runs/A1` |
| A2 | + `mantle.water=1` | 8 × 1000 | `agent-scratch/runs/A2` |
| A3 | `mantle.water=1 mantle.slab_thermal=0` (fixed shares 0.5 / 0.34) | 8 × 1000 | `agent-scratch/runs/A3` |
| L2 | as A2 | 8 × 4000 | `agent-scratch/runs/L2` (seeds 3, 6 from the first request, the others as single-seed requests) |

Seed runs used: 24 (A1–A3) + 14 (L2, of which 6 re-submitted after the batch failure) + 6
(main 4000 Myr seeds 1–6) + 1 (off check) = 45 (inside the approved 39–48), plus 12 GitHub
batches without result (infrastructure). A1–A3's first 1000 Myr are paired with L0's.

**Aborts.** No run aborted within 1000 Myr. In the 4000 Myr runs **main itself aborts in 6 of
8 seeds** (at 3557, 3559, 3751, 3761, 3818, 3978 Myr) and L2 in 6 of 8 (3203, 3231, 3309, 3546,
3861, 3901 Myr), all by #306's speed-limit abort ("plate motion ran away … by its deforming
sheet"), the known sheet runaway (#297) of the cold late mantle. Evaluated up to the last
snapshot as planned, not re-run. L2's aborts come somewhat earlier (three before main's
earliest), but only 5 of 8 paired seeds abort earlier (sign test p ≈ 0.7): no evidence of a
difference. The abort is in the tectonics'
sheet solver, which the reservoirs do not touch directly; they change it through the climate
(erosion, sediment) and the sea level (more land). It belongs to the sheet-runaway issue.

## 3. Stage 1: carbon (A1 vs A0)

| t (Myr) | N_m/N_ref | from the mantle | into it | net ingassing (Tmol/yr) | survived: altered crust / carbonate | Höning φ |
|---|---|---|---|---|---|---|
| 100 | 1.42 | 8.9 | 4.2 | −4.7 ± 0.9 | 0.47 / 0.30 | 0.38 |
| 500 | 1.29 | 8.6 | 5.1 | −3.5 ± 0.6 | 0.46 / 0.47 | 0.32 |
| 1000 | 1.16 | 7.6 | 4.9 | −2.7 ± 1.0 | 0.42 / 0.76 | 0.33 |

Paired A1 − A0:

| t | pCO₂ (bar) | global T (K) | surface reservoirs (10¹⁸ mol): exogenic / sediment carbonate / altered crust / marble | sea level, flooded share |
|---|---|---|---|---|
| 500 | +1.93 ± 0.17 (0.82 → 2.75) | +6.8 ± 0.6 (22.4 → 29.2) | +500 / +387 / +881 / +51 | no significant change |
| 1000 | +1.36 ± 0.14 (0.67 → 2.03) | +6.7 ± 0.6 (23.9 → 30.6) | +356 / +942 / +1047 / +172 | no significant change (−6 ± 34 m, +4 ± 6 points) |

- **Why.** Two causes, separable with A3 (same water, fixed slab shares): the hot slabs
  decarbonate (of the subducted altered crust ~45% survives at T_p ≈ 1580 °C, Φ threshold
  ~1800 km, so the deep share is ~0.23 instead of main's 0.5), and the start's mantle (D1)
  degasses 1.48× main's. **The slab law dominates:** paired A3 − A2 pCO₂ is −1.37 ± 0.13 bar at
  500 Myr and −1.10 ± 0.17 at 1000 Myr, ~70–80% of the whole A2 − A0 step (+1.88 / +1.40 bar);
  A3 ingasses 7–8 Tmol/yr against A1's 4–5 (main ~5–6 over 0–500 Myr), ~1.1e21 mol more over
  500 Myr, which matches A3's lower surface carbon. The rest is D1's larger start inventory.
- **Acceptance.** Closure residual ≤ 6.1e-14 of the reservoirs at every snapshot of every run (L2's maximum; ≤ 3.2e-14 in A1–A3); N_m > 0;
  no aborts. Net ingassing −4.7…−2.7 Tmol/yr: outside the planned window (−3…+5) in the first
  ~500 Myr, by the start inventory, which is D1's Earth-like total (it has to degas the carbon
  that later sits at the surface). Climate: a warmer early ocean (29–31 °C global mean, no ice),
  stratospheric H₂O lower than main's (1.2–1.6e-6 vs 2.6e-6: the escape loses less water), no
  moist greenhouse; within the climate model's range.
- The table's survived shares and "Höning φ" are the snapshot step's values (seed means), not
  time means. "Höning φ" is this code's proxy of Höning et al.'s global share (a uniform spread
  of Φ over 300–6000 km under the same threshold, `mantle::honing_share`), not their number.
  The altered crust's share (seed SD 0.07–0.1) is above the proxy (the model's slabs are
  older/faster than the uniform spread); the carbonate's share is noisier (SD 0.18–0.39) and
  rises to 0.76 by 1000 Myr: carbonate and marble on subducting crust without a sea-floor age
  get Φ from the crust's formation age (`Crust::age`), so continental margins land in the cold
  bins. ~26% of the subducted sea floor has Φ < 300 km (diffuse contacts, slow convergence,
  the 1 km/Myr floor; a grid effect, #64), which pulls both shares down. The all-or-nothing
  threshold per Φ bin makes the step-to-step shares noisy; the reservoirs integrate it.

## 4. Stage 2: water (A2 vs A1, A3)

| t (Myr) | W_m (ppm) | degassing | regassing (10¹¹ kg/yr) | retained | mean T₇ (°C) | ocean / start |
|---|---|---|---|---|---|---|
| 100 | 43 | 0.80 | 2.19 | 0.12 | 816 | 0.991 |
| 500 | 53 | 1.15 | 2.11 | 0.10 | 825 | 0.963 |
| 1000 | 63 | 1.31 | 2.30 | 0.12 | 803 | 0.933 |

Net −1.0…−1.4e11 kg/yr (0.07–0.1 OM per Gyr): small, as the plan expected for the hot era,
and inside the planned window (±6e11). Open-loop alternatives on the same slabs at 1000 Myr
(10¹¹ kg/yr): k_deep 0: 4.3, k_deep 0.25: 3.2, fixed share 0.34: 6.3, Magni et al. (2014,
abstract only): 18 (their law retains far more on the model's fast, old-ish slabs). Subducted
bound water 1.8–2.0e12 kg/yr; sea floor by Φ < 300 / 300–1000 / 1000–3000 / 3000–10000 /
> 10 000 km: 1.2 / 0.6 / 0.9 / 1.3 / 0.5 km²/yr. Water residual ≤ 2.6e-15 in A1–A3, ≤ 2.2e-14 in L2 (this logged residual, `W_m − initial − regassed + degassed`, holds by construction; the independent check ocean + mantle + escaped = start is the planet-level unit test).

**Sea level and flooding (decision D5):**

| paired, at 1000 Myr | A2 − A1 (water, slab law) | A3 − A2 (fixed shares) |
|---|---|---|
| ocean volume | −6.7% of the start (0.933) | −20% more (0.736 of the start) |
| sea level (dry offset) | −127 ± 28 m | −568 ± 34 m |
| flooded share of continental crust | −12.6 ± 4.6 points (56 → 43%) | −19 ± 4 points (→ 24%) |
| land | +4.6 ± 1.6 points (16.6 → 21.1%) | +6.9 ± 1.3 points (→ 28%) |
| pCO₂, T | no significant change | −1.10 ± 0.17 bar, −5.6 ± 0.9 K (carbon deep share 0.5) |
| W_m | 63 ppm | 147 ppm |

With the fixed present-day share (A3) the ocean loses 6e11 kg/yr from the start: a quarter of
the ocean in the first Gyr, the "drain within the first Gyr" the plan expected. With the slab
law (A2) the hot slabs return most of their water at the arcs and the ocean shrinks slowly.

## 5. Stage 3: 4000 Myr (L2 vs L0)

| t (Myr) | T_p (°C) | N_m/N_ref | net C ingassing | survived altered / Höning | pCO₂ L0 → L2 (bar) | T L0 → L2 (°C) | W_m (ppm) | retained | net water (10¹¹ kg/yr) | ocean / start | sea level L2 − L0 (m) | flooded L0 → L2 (%) | land L0 → L2 (%) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1000 | 1580 | 1.17 | −1.6 | 0.50 / 0.33 | 0.67 → 2.06 | 23.9 → 29.2 | 63 | 0.12 | −1.0 | 0.93 | −132 ± 15 | 52 → 43 | 18 → 21 |
| 2000 | 1527 | 1.05 | −1.5 | 0.57 / 0.47 | 0.28 → 0.66 | 25.4 → 29.6 | 81 | 0.12 | −0.6 | 0.88 | −245 ± 47 | 49 → 44 | 20 → 23 |
| 3000 | 1429 | 0.99 | −0.1 | 0.81 / 0.74 | 0.11 → 0.16 | 27.3 → 28.0 | 109 | 0.15 | −1.4 | 0.80 | −439 ± 90 | 37 → 31 | 26 → 30 |
| 3500 (L2: 5 seeds, L0: 8) | 1388 | 0.96 | −0.7 | 0.87 / 0.86 | 0.042 → 0.051 | 27.3 → 27.1 | 125 | 0.18 | −1.6 | 0.76 | | 40 → 32 | 27 → 33 |
| 4000 (2 seeds each, not the same seeds: L0 0, 7; L2 3, 6) | 1351 | 0.92 | −0.5 | 0.94 / 0.96 | 0.014 → 0.018 | | 149 | 0.24 | −2.3 | 0.70 | | 55 → 24 | 22 → 40 |

- **Late rows.** At 3500 Myr L2 has 5 surviving seeds; paired on those 5 seeds L2 − L0:
  sea level −497 ± 65 m, flooded −9.0 ± 4.1 points, land +6.6 ± 2.2 points. The 4000 Myr row
  is 2 seeds per arm and **not the same seeds**: not a comparison, only an illustration.
- **Carbon.** As the mantle cools the slabs keep their carbon (survived share 0.5 → 0.9) and
  the mantle's inventory falls slowly to ~N_ref (0.92–0.99 after 3 Gyr): the reservoir ends
  near today's MORB-source inventory. (Under D1's Earth-like total, N_m ≈ N_ref and a surface
  carbon ≈ today's 7.75e21 are one statement, not two independent agreements.) pCO₂
  approaches main's (2.3× at 2000, 1.4× at 3000, 1.2× at 3500 Myr): the sinks set it. Surface carbon at 3500 Myr (exogenic + sediment carbonate +
  altered crust + marble): **8.25e21 mol** (main on the same 5 seeds: 6.18e21; Earth today
  7.75e21).
- **Water.** The mantle hydrates from 39 to ~125 ppm by 3500 Myr and ~150 ppm by 4000 Myr
  (MORB source 50–200 ppm) as the retained share rises with the cooling slabs (0.12 → 0.24):
  the regassing reversal of Sandu et al. (2011) and Korenaga's hydrating mantle, here as a
  net regassing that grows late (−1.0, −0.6, −1.4, −1.6, −2.3e11 kg/yr at 1000–4000 Myr, the
  last from 2 seeds) rather than a sign change (the degassing
  is limited by the dry mantle). The ocean is at 0.76 of the start (0.95 of today's ocean) at
  3500 Myr (5 seeds) and 0.70 (0.88 of today's) at 4000 Myr in the 2 surviving seeds. Sea level falls ~440 m more than main's by 3 Gyr;
  the land share rises by ~4 points; the flooded share falls by ~5 points at 2000–3000 Myr (not
  significant per snapshot) and 9 ± 4 points at 3500 Myr (5 paired seeds).
- How strongly the late regassing grows depends on `k_deep` (D3): the logged k_deep 0 / 0.25
  regassing at 3000 Myr are 4.3 / 3.9e11 vs the model's 3.4e11, i.e. without any warming of the
  slab interior the late net regassing would be ~1.7× the model's (−2.3 instead of −1.4e11
  kg/yr).

## 6. Summary of the decisions

- **Defaults:** `mantle.carbon=1`, `mantle.slab_thermal=1` (the evaluation passes: closure,
  no aborts in 1000 Myr, reservoirs physical; the early net ingassing and the warmer early
  climate follow from D1, explained above); `mantle.water=0` (D5) until Sebastian has looked
  at §4–§5.
- **For Sebastian:** (1) switch `mantle.water` on? It lowers the sea level by ~130 m per Gyr
  early and ~440 m by 3 Gyr, raises the land share by 4–5 points, and ends with 0.88× today's
  ocean; (2) the reservoirs make the first Gyr ~7 K warmer (pCO₂ 2–3 bar instead of 0.7–0.8),
  mainly through D3's decarbonation of the hot slabs (~70–80% of the step; the fixed shares
  of A3 remove it), the rest through D1's start inventory; (3) the
  long-run aborts (sheet runaway after ~3200 Myr) are main's (6/8 seeds), not new; L2 aborts
  as often, with no evidence of earlier aborts.

## 7. Follow-ups (not in this PR)

- A stock of water in the oceanic crust (plan §10), a limit by the mantle's storage capacity
  (Dong et al. 2021; W_m stays far below it here), the water–viscosity coupling
  (`mantle.water_rheology`, with #279's derived drag).
- #309's volcanic H₂/S/aerosol per kg of erupted magma: the mantle's water degassing is per
  kg of processed mantle, so a per-magma H₂ can take its hydrogen from it (debit `W_m`) without
  double counting once the volcanic H₂ is booked from the mantle.
- A1 − A0 ocean volume is −1% at 1000 Myr with water off (lakes and the gases' water use in
  a warmer climate): not every ocean change comes from the mantle.
- Overlap with #208 A/B (`agent/issue-208-remaining`, ridge melt-column law, sea-floor
  elevation): this PR reads the ridge melt through the carbon drivers (`ridge_melt`,
  `ridge_melt_extra`) and changes the ocean volume via `exchange_mantle_water`; it edits none of
  the ridge or isostasy functions. Whichever merges second re-checks `N_ref`/`F̄` against a
  changed melting column and the sea-level numbers.
