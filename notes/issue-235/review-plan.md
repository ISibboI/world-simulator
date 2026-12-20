# #235: independent review of plan.md

Reviewed 2026-12-19 against main `f457382`, `research.md`, the literature notes and the
extracted texts (`~/tasks/issue-235/tmp/lit/`). The arithmetic behind the numbers below is in
`~/tasks/issue-235/tmp/review/py/vk.py` (van Keken et al. 2011, Table 2, parsed from
`vk2011.txt`).

## Verdict

The carbon part is sound and executable once the bookkeeping details below are fixed. The
code map is accurate, the c_ref/N_ref derivation and the thresholds check out, and the
switches off can reproduce main. **The water part should not be implemented as written.** Its
slab retention rule (all deep water passes if the 7 km level is below 750 °C at 125 km) retains
57% of the bound water on van Keken et al.'s own 56 slabs, where their models retain 34%. In the
Φ = 1000–3000 km range, where the model's slabs sit, the rule passes all of the deep water,
while van Keken's models retain only 2–16%. Together with the T_p scaling (finding 2), this
probably turns the plan's "largest expected effect" (−0.2 OM per Gyr, continents uncovered) into
an artefact. Fix findings 1–2 before step 5. The other findings can be fixed while implementing.

## Findings

### Blocker

**1. The water retention law overstates regassing by ×1.7 on Earth's slabs and by more on hot
ones.** van Keken et al. (2011) Table 2 gives, for each of the 56 zones, the speed, the age, the
trench length and the H₂O flux at input, 100, 150 and >230 km (`vk2011.txt` l. 555–683). The
length-weighted results:
- the efficiency is 0.344 (the paper's 32%);
- the plan's rule (§3.3: deep share 0.59 of the input if T₇ₖₘ < 750 °C at T_p 1420) gives
  **0.57**, not the "45–50%" of §3.3 and §10;
- retained share by the 125 km Moho temperature T₇ (vK's fit):

| T₇ at 125 km | zones | retained to >230 km |
|---|---|---|
| 700–900 °C | 6 | 0.02 |
| 600–700 °C | 9 | 0.10 |
| 500–600 °C | 25 | 0.24 |
| 400–500 °C | 13 | 0.60 |
| < 400 °C | 3 | 0.68 |

The rule fails because the water still in the slab at 125 km is mostly lost between 125 and
230 km (slab mantle and lawsonite; vK §3.2: 6.8 → 5.4 → 3.4 × 10¹¹ kg/yr). The threshold sits
at the hot end of a gradual curve. The model's median slab (Φ ~2000 km, T₇ ~600–690 °C after
scaling) is in the 0.02–0.10 rows, not at 0.59.

*Change:* replace the two-layer threshold by a retained fraction of the total bound water as a
piecewise-linear function of T₇ (the scaled 125 km Moho temperature, §3.4), tabulated from vK
Table 2 (the bins above, or a monotone fit through the 56 points). This is published model
output, not a tuned knob. It also removes the need for `shallow_water`/`deep_water`: one
`bound_water` per m², which vK's own area gives as 4.2 × 10⁵ kg/m² including the sediment's
7%. Keep `dehydration_temperature` only as a logged diagnostic. Then redo the "Expected" water
numbers in §9: with this table, regassing on a 1575 °C mantle is likely a few 10¹⁰ kg/yr, and
the ocean may grow slightly rather than shrink. Update D3 to offer this table as the
recommended law.

### Major

**2. The T_p scaling of the slab temperatures contradicts the source it is fitted to, and
anchors Earth at the wrong T_p.**
- *Scaling against the source.* vK §4.1 (`vk2011.txt` l. 524–528, 606–611): varying T_p, "the
  effect is strongest at the top of the slab, which sees a change of ΔTp/2 with a strong
  further reduction in temperature change as one descends into the slab crust". The plan
  instead scales all three levels linearly from the surface (§3.4). That gives dT/dT_p ≈ 0.62
  at the crust top and 0.49 at the 7 km level for Φ = 1000 km, so it overstates the sensitivity
  of the deep level, which decides the water.
- *Wrong anchor.* The fits describe *present-day Earth* at vK's T_p = 1421.5 °C (GDH1-based).
  The model's present-day reference is `eclogite::REFERENCE_MANTLE_TEMPERATURE` = 1350 °C, the
  petrological convention. Inserting the model's T_p into a fit anchored at 1420 makes every
  model slab ~35–65 K colder than vK's slab at the same thermal state. At the crust top that is
  a factor of ~2–3 in the threshold Φ.
- *Change:* `T(level, Φ, T_p) = T_fit(level, Φ) + k_level · (T_p − 1350)`, with k = 0.5 for the
  sediment and crust top (vK's rule of thumb). For the 7 km level, vK give no number: use 0.5
  as the stated upper bound and log the alternative 0.25 as a diagnostic, or make it a decision
  for Sebastian. Do not cite England & Wilkins for the deep level. Recompute the thresholds of
  §3.2. Example for the crust top at 1575 °C: T_fit < 841 °C, Φ > ~2150 km, against the plan's
  1600 km.

**3. Volcanic H₂: double counted against D, from the wrong reservoir at arcs, and the water
closure is tautological.**
- *Double count.* D = x_m · P already takes *all* of the plume and ridge mantle's water. The
  plume part of the volcanic H₂ is a share of that same water, so taking its hydrogen from W_m
  *in addition* (§3.3) counts it twice. The arc part of the H₂ is mostly slab water (the plan
  itself says arc water is the slab's), which in the plan never leaves the ocean.
- *Change:* take the plume share of `volcanic_hydrogen` out of D before D goes to the ocean (W_m
  loses D in total), and take the arc share from the ocean, which is already the default
  because `water_used` excludes volcanic H₂. Alternatively, state that the 4 × 10⁹ kg/yr is
  negligible and leave the H₂ booking out (then D4 changes).
- *Tautological closure.* The closure in §5 uses `gases` = cumulative `water_used` +
  `volcanic_hydrogen`, which closes by construction. It also omits the hydrogen standing in the
  air (`GasState::hydrogen`, `methane`) and the escaped H₂/CH₄ (`escaped_hydrogen_atoms`).
- *Change:* close on hydrogen atoms instead:
  2·(ocean + lakes + W_m)/M_H₂O + 2·H₂ + 4·CH₄ in the air + H escaped as water
  (`EscapeState::water_lost`) + H escaped from the gases = initial. The pattern is the existing
  hydrogen test in `escape.rs` l. 874.

**4. Carbon bookkeeping gaps that will break the residual or the "processed mantle" in some
configurations.**
- *Δ`mantle_degassing` is the wrong source for N_m.*
  - With `carbon.carbonate_sediment=0`, `mantle_degassing` also holds the fixed sediment and
    metamorphic terms (`carbon.rs` l. 1085–1091), which are not mantle carbon.
  - With `carbon.enabled=0`, degassing is booked while the exogenic carbon stays fixed.
  - *Change:* debit N_m with the scaled mantle sources themselves (ridges + wedge + tails +
    LIPs) × years. Define N_m as frozen when the cycle is disabled.
- *Wedge term in many places.* `params.wedge_carbon * rates.wedge` appears at l. 980, 987,
  1084, 1094, 1133, 1138 and 1139 (the last derives `arc_carbonate` by subtraction). Scale all
  of them: compute `let wedge = s * params.wedge_carbon * rates.wedge` once. "s on the four
  mantle sources" alone would leave `arc_carbonate` and `wedge_arcs` wrong.
- *Survived buffers.* Step 3's `buffers_survived` must be a sub-account of `budget.buffers`, not
  an extra reservoir. Otherwise add it to `CarbonPartition::buffers`.
- *Subduction erosion.* Its carbonate is added to `trench_sediment.carbonate_subducted`
  (`boundaries.rs` l. 1170), so "paths without a slab sample take the step's share" needs a
  separate `carbonate_eroded` accumulator. Its conservation test at `boundaries.rs` l. 4187 must
  follow.

**5. The evaluation cannot answer D3, and the expected carbon numbers are off.**
- *D3 needs closed-loop runs.* The diagnostics give the open-loop flux of an alternative law on
  the same slabs. D3 (and D5) are about the closed-loop result: sea level, pCO₂, and the climate
  feeding back.
- *Change:* add one arm of 8 × 1000 Myr: carbon and water on with `slab_thermal=0` (fixed
  0.5/0.32). The total becomes 39–48, within the cap. Better still: let the tectonics accumulate
  the subducted bound water and carbon **binned by T₇ (or by Φ and T_p)**, and apply the law in
  `mantle.rs`. Then the diagnostics for alternative laws are exact per step, and the thresholds
  no longer need to live in `TectonicParams` with a cross-prefix `mantle.` → `slab.` routing
  (step 1).
- *Wrong carbon expectations.* The carbon e-folding time is N_ref / out_ref = 1.23e22 / 7.4e12
  ≈ **1.7 Gyr**, not 2.6 (wedge and plumes also deplete N_m). With in ≈ 5.7 Tmol/yr held fixed,
  s goes from 1.48 to ~1.16 in 1 Gyr (−22%), and to ~1.0 with `slab_thermal` (in ≈ 3.4), not
  "~10–15%". Correct §9's expectation. It does not change the run plan.

### Minor

6. **Bound water per m² mixes two papers.** It is vK's flux over Hacker's 2.7 km²/yr. vK's own
   zones give 2.40 km²/yr and 4.2 × 10⁵ kg/m² (≈ 3.9 × 10⁵ without sediment). If finding 1 is
   not adopted, use vK's own numbers: shallow 1.46, deep 2.46 × 10⁵.
7. **Start water arithmetic.** 5.0e20 + 1.368e21 − 1.711e21 = **1.57e20 kg (39 ppm)**, not
   1.5e20. Compute `start_water` and `start_carbon` in code from the constants (N_ref,
   `START_CARBON`, `EARLY_OCEAN_FACTOR`, 125 ppm, 7.75e21) rather than hard-coding them, so a
   later change of #239/#245 carries through.
8. **Units of the speed.** `Segment::rate` is rad/Myr and `planet_radius` is in m
   (`dynamics.rs` l. 1247), so km/Myr = rate × radius / 1000. The rate can be ≤ 0 or stale for
   new or diffuse segments; the fallback should use the boundary-normal component of
   `(ω_lower − ω_upper) × r`, not its magnitude (vK use the trench-normal speed).
9. **Age factor on slab-mantle water.** Bending-fault serpentinization happens at the outer
   rise whatever the plate age. With finding 1 (total bound water), apply
   `1 − exp(−age/10 Myr)` only to the crust's share (~60%), or drop it. Also, `alteration_time`
   is a carbon parameter; don't reuse it silently.
10. **Wedge water.** Carbon scales the wedge's own degassing with s, but water excludes
    `P_wedge` (~4.5e14 kg/yr, i.e. ~1.7e10 kg/yr at the start's x_m). Include it for
    consistency or state why not.
11. **Plume water depends on #229.** `P_tails` is defined from the tail carbon flux, so #229's
    change of that flux changes the water degassing as well. Say so in §10. Re-run A0 after
    #229 merges, as the plan already says.
12. **Sea level.** A second `solve_sea_level()` per step (via `exchange_mantle_water`) costs run
    time. Combine the escape volume and the mantle water volume into one `remove_water` call
    and split the budget term by share. Add `mantle_water` to `SeaLevelBudget::total()` and its
    log (`SeaLevelBudget::mantle` already exists for dynamic topography; keep the names
    distinct).
13. **Long baselines.** `f457382-s0-5000myr` is recorded as *failed* (exit 101, the #297
    sheet runaway at 4935 Myr). It is usable to 4000 Myr, but say so when it is registered as
    L0. Define how a long seed that aborts before 4000 Myr in L0 or L2 is counted (as a finding,
    not re-run). Main's T_p falls 1584 → 1344 °C by 4000 Myr in that run, so **the 4000 Myr
    stage is justified**.
14. **Höning at 125 km.** Höning evaluate decarbonation at 80 km ("if decarbonation takes
    place, this occurs before … this depth"). Applying Foley & Smye's line at 125 km with vK's
    fits is the plan's own combination; label it so in §3.2. Giving eclogite-foundered carbon
    the slabs' survived share is also a choice: delaminated lower crust sinks into hot mantle,
    so full decarbonation is at least as plausible. Disclose it.
15. **Acceptance 4.** "W_m below Dong's capacity" can fail with no remedy, because the capacity
    is diagnostic only. Make it "report if exceeded".
16. **Tests.** Add the `presets.rs` parameter fingerprint test (it lists six parameter groups;
    `mantle` makes seven). Also add a test that the vK table law reproduces ~0.34 on vK's 56
    zones at T_p = 1350 (model) ≙ 1421.5 (vK).

### Checked and fine

- Code map: struct, function and line references are correct at `f457382`. `before_start`,
  `return_unplaced`, `exchange`, `lost`/`altered.lost`/`marble.lost`, eclogite
  `altered_foundered` and lakes are all covered. `altered.initial` is 0 at epoch 0
  (`unaltered_start`), so the "Earth-like total" needs no correction for it.
- Arithmetic: F̄ = 0.1025, c_ref = 3.08e-3 mol/kg = 37 ppm, N_ref = 1.23e22, start carbon
  1.817e22 (s = 1.48), P_ridge ≈ 1.5e15 kg/yr, plume 23–37 kg/kg, D ≈ 0.6–0.7e11 kg/yr, steady
  x_m 110–330 ppm.
- Fits at Φ = 1000 km: 926, 887, 707 °C. All nine thresholds of §3.2/§3.3 recompute within 2%.
  Höning's φ: 0.95 / 0.79 / 0.68.
- Off = main: ×1.0 is exact, and the new accumulators feed nothing. Keeping main's residual
  expression in the off branch and the 30 Myr hash plus log-line check are adequate. Also
  compare the "carbon reservoirs" and sea-level budget lines.
- Codec: `VERSION` 24, `FLOATS` 26, `BYTES = 1 + 4·FLOATS + 4`. The UI change is read-only
  rows; the guidelines are covered.
- Run budget 31–40 (39–48 with the arm of finding 5) is within the rules. 6 subdivisions,
  8 seeds per arm, 16 only if inconclusive. 4000 Myr ≈ 2.2–2.6 h per seed on GitHub
  (1000 Myr: 32–39 min in `f457382-main-8x1000`).
- No hidden tuning knob in the carbon part. `start_carbon`/`start_water` are decisions and are
  presented as such.

### Literature spot checks

| item | source text | result |
|---|---|---|
| vK fits 1331−58.6 lnΦ, 1303−60.23 lnΦ, 1622−132.5 lnΦ; Φ = age × convergence speed; T_p 1421.5 | vk2011.txt l. 123, 252–277, 521 | match |
| vK split 7/35/28/31%, 3.4e11 kg/yr, 32%, upper crust −89% | l. 310–316, 480–502, 762, 810 | match |
| vK T_p sensitivity | l. 524–528, 606–611 | **contradicts the plan's linear scaling (finding 2)** |
| vK area / bound water per m² | Table 2 | 2.40 km²/yr, 4.2e5 kg/m², **not** 2.7 / 3.7e5 (finding 6) |
| Höning A = 3.125e-3 K/m, B = 835.5 K, c 0.3–0.6, z′ = 80 km | ax_1905.12392.txt l. 345, 380–395 | match (depth: finding 14) |
| Hacker gabbro 9.7 − 0.01 T wt% < 750 °C, 0.03 above; 2.7 km²/yr; Φ with descent rate | hacker08.txt l. 594–595, 506, 523 | match |
| Cowan & Abbot d_melt = 60 km, f_d = 0.9, χ = 0.23 | ax_1401.0720.txt l. 258–296 | match |
| Le Voyer 16.5 ± 1.6 km³/yr, 80–90% degassed | abstracts.txt l. 18 | match; the 1.32 Tmol/yr figure is missing from the extracted abstract text (rests on literature.md) |
