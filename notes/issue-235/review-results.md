# #235: independent review of the implementation and results

Reviewer: independent subagent, 2026-12-20. Read: plan.md (with §12), results.md, analyze.py,
`git diff 251f63e -- src`, the run logs (A1–A3, L2, off100, L0 symlinks), `~/tasks/issue-235/tmp/
{paired,stage12,long,a0}.txt`. I recomputed the paired L2 − L0 differences at 3000 and 3500 Myr on
the common seeds and the maximum closure residuals from the logs. D1–D3 and D5 were not
re-examined.

**Verdict.** The code does what the plan says. I found no conservation or bookkeeping bug that
blocks the PR. The numbers in results.md match the tables and the logs (checked every cell of §3–§5
except the escape/stratosphere remarks). But one headline explanation is contradicted by the
project's own A3 arm, several smaller statements are wrong, and the 3500/4000 Myr rows mix seed
sets. Those should be fixed in results.md and the PR text before Sebastian decides D5.

## Should fix (in results.md / PR text; no code change needed)

1. **§3 "Why": the pCO₂ step is mostly the slab law, not the start inventory.** results.md
   l. 115–117 says the step from main "is dominated by the start inventory … more than by the slab
   law (in 4.2–5.1 vs main's ~4.3 Tmol/yr)". Both parts are wrong:
   - **Main's ingassing is not ~4.3 Tmol/yr.** From L0's cumulative "into the mantle" (8 seeds) it is
     **~5.0–5.9 Tmol/yr over 0–500 Myr** (2.36–3.03e21 mol) and ~4.4–4.9 over 500–1000. A1's
     4.2–5.2 is *below* main's despite A1's larger altered crust reservoir.
   - **A3 isolates the slab law.** A3 is A2 with fixed shares. Paired A3 − A2: pCO₂ **−1.37 ± 0.13 bar
     at 500 Myr, −1.10 ± 0.17 at 1000**, against the whole A2 − A0 step of +1.88 / +1.40 bar. So about
     70–80% of the step is the slab law (decarbonation of hot slabs), and A3 sits only +0.5 / +0.3 bar
     above A0. The carbon books agree: A3 ingasses 7.0–8.0 Tmol/yr against A2's 4.1–5.3. Over
     500 Myr that is ~1.1e21 mol, which matches A3 − A2's surface reservoirs (exogenic −368, sediment
     −208, altered −597, sum −1.17e21 mol).
   - Caveat for A3: it also switches the water to the fixed share (+5 points of land, so more
     weathering). The carbon-book match shows that the ingassing dominates anyway.
   - Consequence for §6 item (2): the ~7 K warmer first Gyr comes mainly from D3's carbon threshold
     (deep share ~0.23 instead of 0.5) and less from D1. "With D1's alternative the step would be
     smaller" is true but names the smaller lever. Say so, because it is what Sebastian decides on.
2. **The off = main evidence cites the wrong seed and hashes.** results.md l. 55–57 says seed 8,
   hashes 66815b824773bc30 / aec568e77cfad4d5, against `251f63e-main-s8-15x1000`. The off run
   (`agent-scratch/runs/off100`, `--set mantle.carbon=0`) is **seed 0**. Its hashes are
   **d9b790536cfca0af** (0 Myr) and **9d5f20e996a4206a** (100 Myr), and they equal main's seed 0 in
   `~/baselines/runs/3b5baa6-main-8x4000` (3b5baa6 and 251f63e have no `src` diff, checked). The
   claim holds; the cited evidence is wrong. Note also that the 0 Myr hash proves nothing; only the
   100 Myr hash does.
3. **The 3500 and 4000 Myr rows (§5) are not comparisons.**
   - At 3500 Myr L0 has 8 seeds and L2 5 (survivors 1, 2, 3, 6, 7), so the row is unpaired and biased
     towards survivors. Paired on the 5 common seeds:

     | quantity (L2 − L0, mean ± SE, n = 5) | value |
     |---|---|
     | sea level | −497 ± 65 m |
     | flooded share | −9.0 ± 4.1 points |
     | land | +6.6 ± 2.2 points |
     | pCO₂ | +0.010 ± 0.009 bar |
     | surface carbon | 8.25e21 vs 6.18e21 mol |

     The text quotes "main: 6.5e21", which is the 8-seed mean. Use the paired numbers and fill the
     empty sea-level cell.
   - At 4000 Myr there are 2 seeds per arm, and they are different seeds (L0: 0, 7; L2: 3, 6). "flooded
     55 → 24, land 22 → 40" is not a difference at all and must not be read as one. "Not significant
     per snapshot before 4000 Myr" (l. 179) implies that it is significant at 4000; it is not testable
     there. Say "n = 2, unpaired, indicative only", or drop the L0 columns from that row. The same
     applies to "0.88 of today's ocean (2 seeds)" and "~150 ppm by 4000 Myr": both rest on n = 2
     survivors.
   - The 3500/4000 L2 survivors are also the seeds that did not abort, so they are a selected subset.
4. **Survived carbonate share: misstated noise and comparison.** l. 125–128 says the carbonate's
   survived share is "near Höning et al.'s global φ" and that its SD over seeds is 0.07–0.1.
   - From stage12.txt, the carbonate share is 0.30 ± 0.39, 0.47 ± 0.25 and 0.76 ± 0.18 (A1 at 100,
     500, 1000 Myr), against "Höning" 0.38, 0.32, 0.33. At 1000 Myr that is not near, and the SD
     is 0.18–0.39. Only the altered crust's share has an SD of 0.07–0.1.
   - All of these are single-step values at the snapshot, not 100 Myr means. Say so in the table
     headers (the same holds for "from the mantle / into it / net").
5. **"Höning φ" is not Höning et al.'s φ.** `mantle::honing_share` (src/mantle.rs l. 372) is the
   code's own proxy: a uniform ln Φ spread of 300–6000 km under the same threshold and the same
   k = 0.5. It shows how the model's Φ distribution differs from a fixed one; it is not a check
   against Höning et al. Label it, for example "φ for a uniform 300–6000 km Φ spread (after Höning
   et al.)".
6. **Closure figures.** The acceptance criterion (≤ 1e-12) still passes; the quoted maxima are
   understated.
   - Carbon: "≤ 3.2e-14" (l. 119) is the seed mean at 1000 Myr. The maxima over all snapshots are
     4.7e-14 (A1), 4.2e-14 (A2), 5.3e-14 (A3) and 6.1e-14 (L2).
   - Water: "≤ 5e-15 in all runs" (l. 39) and "≤ 2.6e-15" (§4); L2 reaches **2.2e-14** and A3
     8.9e-15.
   - More important: the logged `MantleWater::residual` (mantle.rs l. 458) is true by construction
     (`W − initial − regassed + degassed`). It checks only rounding, not that the ocean got what the
     mantle gave. The independent closure (ocean + mantle + escaped) is only a unit test over 8 steps
     (planet.rs `mantle_water_closes_the_water_books`). Say so. Better: log
     `water_volume + escaped − initial_surface + (W_m − W_m0)/ρ` once per snapshot. It costs three
     numbers that `Simulation::water_exchanged` already has.

## Notes (deviations, caveats to state, minor)

7. **Unlisted deviations from plan §5** (both affect only non-default settings):
   - N_m is debited with Δ`mantle_degassing` (carbon.rs `deep_ingassing` block), not with the scaled
     sources. With `carbon.carbonate_sediment=0` this debits the fixed sediment and metamorphic terms
     from the mantle (carbon.rs l. ~1290). The review's finding 4 asked for exactly this to be
     avoided.
   - With `carbon.enabled=0` the reservoir is not frozen as planned: `mantle_degassing` still
     grows, so N_m falls.

   The books still close (the partition uses the same counters). The planned test (f) for these
   two cases is missing. List both under "Deviations", or debit `years·(ridges + wedge + plumes)`
   directly.
8. With `carbon.altered_crust_samples=0` (#196's booked reservoir), the slab law does not act on the
   altered crust (the fixed `slab_return` path). This is a non-default setting; state it with
   "`slab_thermal` acts only on…".
9. **Φ for samples without a sea-floor age** uses `Crust::age` (boundaries.rs, after l. 750). That is
   the formation age of continental or arc crust, not a thermal age, and it puts subducting
   continental or transitional crust (and its marble, Crust level) mostly into the cold end bins,
   where it always survives. This probably drives part of the rise of the carbonate share
   (0.30 → 0.76 in A1). It does not affect `area` (water), which needs `floor_birth`. State it as a
   caveat, or use `strength_age`. crust.rs l. 506–508 itself says the thermal state follows
   `Crust::age`/`strength_age`, not the sea-floor age.
10. **Grid/diffuse effect worth one sentence.** 26% of the subducted sea floor has Φ < 300 km
    (1.2 of 4.5 km²/yr) and 10% Φ > 10 000 km. The first is very hot (no carbon survives, water
    retained ~0.02), largely slow diffuse contacts and the 1 km/Myr floor. That is accepted under
    #64, but it pushes the global survived and retained shares down.
11. **N_m ≈ N_ref and surface carbon ≈ 7.75e21 are one statement, not two.** D1 set the total to
    N_ref + 7.75e21 (+ the start's exogenic carbon). N_m ending at 0.96 N_ref therefore implies
    surface ≈ 8.2e21 by closure. "without being aimed at it" is fair for the time evolution; don't
    present the surface number as an independent agreement with Earth.
12. **Wording.**
    - "steady growth of net regassing (−1 → −2.3e11)": it goes −1.0, −0.6, −1.4, −1.6, −2.3 (1000,
      2000, 3000, 3500, 4000), so it is not monotonic, and the last value has n = 2.
    - "pCO₂ converges to main's after ~3 Gyr": at 3000 Myr L2 is still 1.4× main's, paired
      +0.046 ± 0.016 bar.
13. **Aborts.** Paired by seed, L2 aborts earlier in 5 of 8 seeds and later in 3 (seeds 2, 3, 6).
    That is a sign test with p ≈ 0.7, so not even "suggestive". With censoring at 4000 Myr the mean
    is ~3630 vs ~3800 Myr. Say "no evidence of a difference with 8 seeds".
14. **A1 − A0 ocean volume −1.5e7 ± 5.8e6 km³ (−1%) at 1000 Myr with the water off.** This is likely
    lakes, or the reduced gases' water use in the warmer climate (the escape itself loses less). It
    is small, but the PR should not attribute every ocean change to the mantle; the A2 − A1 pairing
    already isolates the mantle.
15. **Run times** come from different runner batches (A2: 1049–1831 s per seed). "Unchanged within
    noise" is fine, but it is not evidence of more than "no large cost".

## Checked and fine

- **Carbon scaling.** `scale` is the literal 1.0 when off, and every wedge, ridge and plume use (7×
  wedge) goes through `wedge_carbon` or `ridge_carbon`, so off is bit-exact. The start's
  1.82e22 mol and 1.579e20 kg are computed from the constants (log at t = 0). `N_ref` = 1.23e22
  mol, `F̄` = 0.103.
- **`budget.mantle` increments.** Δ(to_mantle) − Δ(mantle_degassing), from start-of-step snapshots.
  The partition with the mantle on is main's residual with `to_mantle − mantle_degassing` replaced
  by `mantle − mantle_initial`, plus the diagnosed remainders (lost, altered.lost, eroded_to_mantle,
  marble.lost, before_start), as planned.
- **Survived sub-accounts.** They gain `survived_gain` ≤ the buffer's own gain (the same
  Δdriver/M and the same `.max(0)`, clamped), are released at the buffer's `release`, and are not
  double-counted in the partition (they sit inside `buffers`). The decarbonated part returns in full
  at arcs.
- **Slab record.** It is filled only in the subduction branch, with the same expressions as the
  drivers (altered, marble after the accretion transfer, `fraction·(sediment − accreted)·ρ/M`).
  Erosion is the residual `gained − binned − foundered` and takes the step's share; foundered
  carbon gets 0. Units: mol/m² per sample × cell area. Φ is in km (rad/Myr·m/1000 × Myr).
- **Water step.** Degassing is `x_m·P·years` ≤ W_m. The regassing is limited so that the ocean stays
  above the escape's floor (`room` includes the degassing), so `exchange_mantle_water`'s clamp
  cannot bind. The sea-level change is booked in `SeaLevelBudget::mantle_water` and in `total()`.
  Magni's units are right (km/Myr/10 = cm/yr).
- **Determinism.** L2 equals A2 bit for bit at 500/1000 Myr, which is consistent with determinism.
  3b5baa6 = 251f63e for `src`. The abort times in results.md match the logs.
- **Numbers.** Every cell of the §3, §4 and §5 tables (1000–3000 rows) matches stage12, long and
  paired.
