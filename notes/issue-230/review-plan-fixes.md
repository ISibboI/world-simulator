# Review of notes/issue-230/plan-fixes.md (independent, read-only)

Checked against the worktree `agent/issue-230` (code as of this review). Line numbers are for that
checkout. Overall: the diagnosis is right and all three fixes go in the right direction, but the
plan has two factual errors (statistics, the F3 law) and leaves out one inconsistency between (a)
and (b) that probably explains why F3 alone did nothing. Fix those before implementing.

## Must-fix

1. **(b) breaks the sheet shortening statistic, which the plan says stays the same.** In
   `transport_crust` the counters `shortening_total.0/.1` (sheet.rs:1764-1767) sit *inside* the
   branch gated by `-(dilatation) >= orogenic_min_rate` (sheet.rs:1760-1761). With the new default,
   `sheet_statistics.shortening` counts only fast shortening. Either move the counting above the rate
   test (count all shortening of continental crust, gate only `orogenic +=` and `orogeny = time`),
   or change the plan text and say the statistic changes meaning. I recommend moving it, so results
   stay comparable with main.

2. **(a) and (b) disagree on the rate, and this probably explains why F3 alone did nothing.**
   Additions are per step, and the default `dt` is 1 Myr (main.rs:114). So the band's
   `MIN_OROGENIC_STRAIN` = 1 % per step (boundaries.rs:1372, 1487) means a thickening rate of about
   3·10⁻¹⁶ s⁻¹. The band marks at rates that (b) declares too slow to rework the lithosphere. With
   the proportional law, a ring thickening by 2 %/Myr gains 0.02 per step. Against healing with
   τ = 200 Myr it settles at ε̇τ ≈ 4, so it still saturates at 1 in any collision that lasts longer
   than about 50 Myr. The proportional law only limits the outer rings in short collisions. Rough
   estimate: 3 cm/yr over a 600 km band gives a mean rate of about 1.6·10⁻¹⁵ s⁻¹, and the taper gives
   the outer rings about 0.3–0.8·10⁻¹⁵. A shared rate threshold would cut exactly those rings.
   Proposal: one law for both sources. The deficit grows by ε = Δh/h only where Δh/(h·dt) ≥
   `orogenic_min_rate`. This replaces the dt-dependent 1 % per step for the deficit. Keep the 1 %
   only for the `orogeny` time stamp if wanted. Apply the test to a sample's total thickening in the
   step: summed over the `BAND_PASSES` passes (boundaries.rs:1323-1385, where the 1 % test now runs
   per pass) and over all collision additions that reach it in the same step. Several contact cells
   each have their own band, so a single addition underestimates the rate. Accumulate Δh per sample
   in `apply_additions_inner` and mark once at the end.

3. **The plan's law is not the law F3 measured.** The F3 switch divides by the thickness *after*
   the addition (boundaries.rs:1379, `crust.thickness` after `add_crust_with`). The plan specifies
   the thickness before. A doubling then gives 0.5 in F3 and 1.0 in the plan. That is fine, but the
   F3 numbers in §1 do not stand for the proposed (a); say so, and re-measure (planned anyway).
   Use h_before = `crust.thickness - fitting`, read before the add. With the thickness cap,
   `fitting` ≤ room, so this is exact.

4. **(c) is not "no physics change". Measure it as its own variant and use it as the baseline.**
   Last step's strain rate softens the viscosity through power law (sheet.rs:911-914 →
   `sheet_viscosity` 638-643, down to 1/`max_softening`). A 10⁻⁸ s⁻¹ spike at a rigid edge sample
   therefore makes it soft in the next step, besides the deficit = 1, the reset of the McKenzie age
   and the rift fabric = 1 at sheet.rs:1746-1770. Spikes also enter seismicity (activity.rs:535),
   the statistics (sheet.rs:1624) and the CLI dump (main.rs:2622). So (c) can change the deforming
   area by itself, partly in the very metric used to judge (a)/(b). The matrix needs **(c) only**,
   and (a)/(b) should be attributed against (c)-only, not against main. The plan's "(a) only, (b)
   only" also does not say whether (c) is on.

## Should

5. **The 35 km condition (boundaries.rs:1371): keep it for the time stamp, drop it for the
   deficit.** The deficit is the strain of the lithosphere (since #214, a lithosphere-thickness
   deficit). Reaching 35 km of crust has nothing to do with that, and the sheet's own shortening
   marking has no thickness condition (sheet.rs:1760). Shortening 30 → 34 km crust (basin
   inversion) reworks the lithosphere as much as 34 → 38. Under the proportional law the condition
   only adds a step at 35 km. The effect is probably small. If it stays, justify it as "orogen
   record", not as physics of the deficit.

6. **Other full marks the plan keeps, which depend on the grid.** `mark_lower_plate_fronts`
   (boundaries.rs:1461-1481) sets deficit 1 on every lower-plate neighbour of every contact cell,
   in every step. The doc comment calls this the ~110 km thrust belt; at 4 subdivisions it is
   ~440 km. `mark_suture` (events.rs:1263-1291) marks one cell on each side, so 220 / 880 km at
   6 / 4 subdivisions. Both are full marks of whole cells and grow with cell size. This likely
   contributes to the s4 excess (70 % of the continent deforming). Physically defensible option:
   mark the cell average, i.e. deficit = min(1, w_phys / cell spacing) with w_phys ≈ 120 km
   (fronts) and ~100 km (sutures). Decide after the per-source diagnostic (§3 measures exactly
   this). At minimum, list them as coarse-grid terms in the notes.

7. **Strain is attributed to rigid edge samples, which can erode blocks.** The strain estimate runs
   for every sample next to a moving one (sheet.rs:1477-1483), rigid ones included. A rigid sample
   next to a weak node gets the velocity jump across their shared face as its own strain. Often
   that is ≥ 10⁻¹⁵ s⁻¹, so it is marked by the sheet even with (b) and softened by power law. The
   next step it can be weak, and the weak zone creeps cell by cell into the block. (c) removes only
   the ill-conditioned cases. Add to the diagnostic: deficit added at samples that were *rigid*
   (`!w.weak`) versus weak in that step. If the rigid share is large, that is a separate grid term
   to discuss, not something for this PR.

8. **(c), the ≥ 3 neighbours rule.** It is consistent with the existing sliver rule (`w.weak`
   requires ≥ 3 neighbours, sheet.rs:930-937), so I accept it. Note it is not strictly needed for
   conditioning: two neighbours 60° apart give det/(tr/2)² = sin²θ = 0.75 and an exact, well-posed
   fit. The ratio test alone removes the collinear pairs (ratio ≈ 0). Keep ≥ 3 for consistency,
   but state the reason (one-cell necks have no meaningful strain), not conditioning.
   - The test `det ≥ 0.1·(tr/2)²` means λmin/λmax ≥ ~0.026, a condition number up to ~38. Typical
     edge fans pass (0°, ±60°: ratio 1; 0°, 60°, 180°: 0.67), so samples that really deform keep
     their strain. Passing samples can still be amplified a few-fold. Keep "largest strain rate"
     and "cells ≥ 10⁻¹³" as metrics (planned) and log the number of rejected samples per step, so
     the effect of (c) on the area metrics can be told apart.
   - The test must use the same normalisation as `gradient` (sheet.rs:565-568). It is scale-free,
     so m⁴ against m² does not matter. Good. Replace `count < 2 || |det| < 1e-6`
     (sheet.rs:1503) entirely.
   - Optional (nice): instead of zero, use the pseudo-inverse and keep the strain along the
     well-determined direction. Not needed for this PR.

9. **(b), the rate threshold: defensible, but test how sensitive it is.** The physics argument holds,
   and is stronger than the plan says. Slow pure-shear shortening *thickens* the mantle lid, so it
   strengthens the lithosphere thermally. A thickness deficit appears only once thickening outpaces
   diffusion and the thickened root goes unstable (Conrad & Molnar 1997; Molnar, Houseman & Conrad
   1998). This mirrors stretching, where heating is rate-free but the fabric needs ≥ 10⁻¹⁵. The
   ε̇τ check is right: τ = 6.3·10¹⁵ s, so 10⁻¹⁶ gives 0.63 and 10⁻¹⁵ gives 6.3.
   - 1/τ ≈ 1.6·10⁻¹⁶ is the self-consistent "Pe = 1" of the model's own healing. It would remove
     little, since most of the deforming area is 10⁻¹⁶–10⁻¹⁵, and still steps from 0 to saturation.
     Any hard threshold makes marking bistable (weak ⇒ faster ⇒ marked ⇒ weaker), just at a higher
     rate.
   - A net-shortening criterion: agree with rejecting it (new state carried and mixed, small gain).
   - Suggest a smooth factor instead of the step, e.g. a log ramp f = clamp(log10(ε̇ / 10^-15.5),
     0, 1) from 3·10⁻¹⁶ to 3·10⁻¹⁵. Or keep the step and run a two-point sensitivity check
     (3·10⁻¹⁶ and 3·10⁻¹⁵, s6, 8 seeds) to show the result does not hinge on the value. Either way,
     use the same law in the band (item 2).
   - The test uses the area rate (`dilatation` = e11+e22 = −e33). That matches Δh/h and the
     incompressible thickening, so it is consistent with (a). Pure shear and transpression with
     little area change are not marked. Fine, but say so.

10. **Side effects to check (add to §3).** The deficit is also read by:
    - `lithosphere_strength` (weak_zones.rs:204). Through it, the breakup analysis
      (breakup.rs:321) and the band weights (deformation.rs:52, 94: softness s⁻³ with a floor of
      0.5, up to 8× preference for weak rings, so less marking also changes where the band puts
      its strain).
    - The continental lithosphere thickness under plumes (weak_zones.rs:291, 301 → plume and LIP
      melt on continents).
    - The weak-belt tally (events.rs:962) and the strength-cause display (events.rs:1063).
    - The time stamp, gated in (b), feeds marble reheating (boundaries.rs:605-608).

    Add metrics: breakup and rift counts (planned), continental LIP/plume melt volume, the number
    of marble reheatings / orogeny stamps, and per-seed persistence of crust > 50 km (the #214
    plateau failure was a single-seed outlier: check maxima per seed, not only means).

11. **Tests to update.** boundaries.rs:2726-2753 asserts `(orogeny, orogenic) == (time, 1.0)` for
    a band sample; that becomes switch-0 only. Add a band test for the rate threshold (item 2) and
    for a sample reached by two additions in one step.

## Measurement plan (item 4 of the brief)

- **Variants at s6:** main; (c) only; (c)+(b); (c)+(a); all; plus the threshold sensitivity check
  (item 9). s4 / s5: main and all. Use **16 seeds at s6**. The s6 effects were −2.4 ± 1.2 points
  with 8 seeds, which is marginal, and GitHub runners are free. 8 seeds suffice at s4.
- **Primary outcome:** the deforming area (≥ 10⁻¹⁶ and ≥ 10⁻¹⁵) and its continental share, and the
  overlap of the deforming continent with deficit ≥ 0.59 (is the coupling broken, or does creep
  just move to other weakening, e.g. `(h₀/h)²`?). The deficit-area metrics fall partly by
  construction, so they are secondary.
- **Regression guards:**
  - Active collisions still build weakened belts: deficit-≥ 0.59 width within ~1000 km of active
    collision contacts, in km.
  - Collision convergence partitioning (rigid against material).
  - Plate speeds.
  - Crust > 50 km.
  - Flooded continental crust.
  - Breakups.
  - Run time and exit codes.
- **Diagnostic per source:** add the rigid / weak split (item 7) and the count of samples rejected
  by (c). The state-hash check against main is good; keep it.
- **Drop nothing.** "Mean deficit" is redundant with the two area thresholds but cheap.

## Minor / nice

- The plan's §1 claim "kept up by processes, not inherited" is consistent with healing
  (exp(−700/200) ≈ 0.03 of the initial deficit left). Fine.
- Mixing: upwind transport (Mixture, sheet.rs:1726-1745) and `mix_orogeny` (crust.rs:751) spread
  the deficit numerically by ~u·dt/L per step. This is a remaining resolution term, not addressed
  here. Mention it in the results.
- `orogeny = time` in the sheet needs shortening > 10⁻³ per step (sheet.rs:1770), which also
  depends on dt. Harmless, but if the threshold is reworked, express it as a rate too.
- Samples shown at several cells: handled in the band (`first_seen`, boundaries.rs:1270-1276).
  The spill and over-cap paths (boundaries.rs:1388-1442) never mark, and that stays so. The
  non-band profile path (`!use_band`) marks under the same branch, so the proportional law and
  the rate threshold apply there too. State this in the plan.
