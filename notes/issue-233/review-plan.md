# Review of `notes/issue-233/plan.md` (marble tracer)

Reviewer: independent agent, 2026-12-01. Read: plan, issue #233, #200/#234 notes, `crust.rs`,
`boundaries.rs` (collision/subduction/accretion, `erode_overriding_samples`, addition placement),
`mod.rs` (`metamorphose_sediment`, `carbon_drivers`, `apply_surface_change`), `planet.rs`
(`carbon_partition`), `carbon.rs` (`start`, `before_start`). Also glanced at the uncommitted
work-in-progress diff in the worktree; it follows the plan so far.

Overall: the design is sound and fits the existing machinery well (struct-generic `CrustCarbon`
mixing, reuse of #227's carbonate buffers, inventory instead of booked sink). Two physics
points need a decision before implementation (M1, M2), one expectation in the evaluation is
probably wrong (M3), and conservation should be instrumented rather than residual-only (M4).

## Major

**M1. Renewed decarbonation at every collision stacking is likely churn-dominated.**
Collision stacking in this model is a per-substep, per-contact event; the archived summary
records high collision churn (partly boundary noise), and stacked crust is added at the winner's
contact cell, i.e. right at a boundary that persists and can make that crust the loser again.
Marble is formed exactly there (orogens, stacked margins), so its re-stacking rate is far higher
than the continental average (~20 Gt/yr stacked vs ~2·10²² kg of continental crust ≈ 1 Gyr mean
recurrence). Applying d = 0.5 per event makes the *effective* decarbonation of carbonate
1 − 0.5ⁿ for n passes; with n ≈ 2–3 within one orogen that is 75–90 %, i.e. the parameter
`metamorphic_decarbonation` = 0.5 silently becomes ~0.8–0.9, set by grid churn, not physics.
The plan's own caveat (surviving marble is purer, 0.5 overstates) points the same way.
Suggestions (in order of preference, all physics rather than tuning):
- (a) **One event per orogeny**: decarbonate the stacked marble only if the loser crust's
  last orogeny (`Crust::orogeny`, already set by `mark_orogeny` on collision belts) is older
  than an orogenic duration (tens of Myr, e.g. ~50 Myr); re-stacking inside a running orogen is
  the same metamorphic event. Cheap, uses existing state.
- (b) **Two pools**: `CrustCarbon { wedge/unheated, marble/heated }`. Unheated carbonate
  (accretionary wedges, low grade) decarbonates d at its first stacking; marble that already
  survived an event decarbonates a much smaller share (or none), following the purity argument.
  This also fixes that wedge carbonate (never metamorphosed) and marble are treated alike.
- At minimum: measure the marble turnover `inventory / marble_stacked flux` and the share of
  marble CO₂ from crust re-stacked within < 20/50 Myr of its last stacking, and run a
  sensitivity with the renewed share = 0 (in addition to 0.5). If turnover is ≲ 200 Myr, adopt (a)
  or (b).

**M2. Uniform concentration over the column misplaces where marble leaves.**
`CrustCarbon` is a column-mean concentration, but marble sits in the upper crust (metasediment
on top of the basement; stacked cover). Consequences:
- `thin_from_below` (thickness cap / delamination, subduction erosion of the underside) removes
  marble at the column mean, although it removes basement first (`thin_from_below` keeps the
  metasediment mass). The plan expects `lost` to be large exactly because of the cap and then
  reads it as "carbonate into the mantle with the delaminated lower crust" — that reading is not
  physical for upper-crustal marble; it is an artefact of the uniform tracer.
- `thin_from_top` (erosion) removes metasediment first but marble only at the mean, so
  exhumation under-delivers marble to weathering.
Suggestion: give marble the same rule as metasediment mass: `thin_from_below` keeps the marble
mol (concentration rises) as long as the remaining column can hold it (e.g. up to the
metasediment mass × a max carbonate fraction, or simply up to the remaining mass × 1/M);
erosion from the top can stay at the mean (conservative) or take it with the metasediment
first. If kept uniform, state it as a caveat and report `lost` split by cause (M4) rather than
calling it delamination.

**M3. φ calibration and initial marble = 0: the expectation "pCO₂ changes little" is doubtful.**
φ is calibrated over the last window of the ramp-up, when the marble inventory is still small
(initial marble 0, formation ~0.5–0.7 Tmol/yr). Renewed decarbonation and marble subduction
scale with the inventory, so the extra degassing grows *after* calibration, for as long as the
reservoir grows; φ cannot absorb it, so pCO₂ and temperature should drift up relative to #236
over 200–1000 Myr. This is physically fine (a planet whose marble reservoir builds up) but must
be expected and measured, not read as noise. Also, a start with a 10 % carbonate cover but no
marble at all is somewhat inconsistent; consider seeding the continental basement with a
modest initial marble (e.g. from the inventory/continental-mass ratio the run reaches, or from
#200's research range) as an option, or at least discuss it. Report degassing-by-source over
time and the time the marble reservoir levels off.

**M4. Conservation must be instrumented, not only a residual.**
`lost = formed − subducted − decarbonated − eroded − inventory` with a `lost ≥ 0` test hides
errors of the same sign (e.g. a forgotten removal path looks like "delamination"). Count the
known sinks explicitly and keep the residual as the check:
- thickness cap in `add_crust_with_carbon` (also hit by burial metamorphism? no — its mass is
  capped to the room — but by collision/shortening/arc additions and crustal-flow transfers),
- additions that find no room (`remaining` after the spill loop in addition placement),
- plate removal/capture, overwritten hidden samples, merges' cap.
Then unit tests can require `residual == 0` to round-off (not just `≥ 0`), and the run reports
each sink. #234's 0.05 % residual is a benchmark; marble with explicit counters should be similar.

## Minor

- **m1. Collision addition arithmetic.** The addition's crystalline mass becomes
  `m_c − co2_m`, total `m_c + sed − co2_sed − co2_m`. The existing `altered` rescaling
  (`loser.carbon · m_c/mass`) must use the new mass so altered mol is conserved; add a test that
  the addition's altered mol equals the loser's. Book `co2_m` like the sediment's CO₂
  (`Decarbonation −co2`, `CollisionConsumed +co2`) and subtract it from the **felsic** mass in the
  felsic fraction as well, otherwise the material budget (`felsic_and_sediment`, collision term)
  shows a phantom.
- **m2. Accretion transfer.** Scraped metasediment carries `marble × metasediment-part mass`
  (column mean; see M2, it underestimates). Subducted marble = loser marble mol − transfer
  exactly; test both sum to the loser's marble. Note the inconsistency with #234, where the
  scraped metasediment carries no altered carbon (fine, but state it).
- **m3. Double counting with #227.** With the switch on, #227's `crust` formula
  `(accreted + stacked − collided + …)/M` must be *replaced* by the inventory, never added; the
  sediment-carbonate `lost` stays unchanged (it already subtracts accreted and stacked). The
  marble `formed` terms must equal exactly `(1−d)·carbonate_stacked/M + carbonate_accreted/M +
  (1−d)·metamorphosed/M`; add a test that, over steps, `formed` equals the old booked "in crust"
  inflow to round-off. `marble_stacked`/`marble_decarbonated` are transfers/sinks of marble and
  must not enter #227's `carbonate_stacked`/`carbonate_decarbonated` (the WIP keeps them separate:
  good). `decarbonated_co2` must add the marble CO₂ once.
- **m4. Drivers / `start()`.** Feeding `M·marble_subducted(+eroded)` and `M·marble_decarbonated`
  into `subducted_carbonate`/`decarbonated_carbonate` is sound (same material, same buffers,
  `slab_carbonate_return` 0.5). But `start()` sets `before_start` from these drivers; confirm with
  a test that marble formed/subducted before `start()` (if any tectonics runs before it) is
  booked consistently — either drivers are zero at start or `formed` includes the pre-start
  marble. Also check the ramp-up hold: marble decarbonation during the hold goes into the
  buffers like the rest (consistent with #227).
- **m5. Altered carbon stacked in collisions does not decarbonate** (#234), while marble does.
  Veins/amygdale carbonate in stacked oceanic crust would react in the same event. Acceptable as
  scope, but name the asymmetry in the caveats.
- **m6. Silicate supply factor.** `1 − M·marble` of the *surface* sample: fine and tiny; make sure
  it multiplies exactly 1.0 when off (no `(1.0 - 0.0)` in a different evaluation order inside
  a sum). Same for drivers: `x + M·(0+0)` is exact except for −0.0; keep the off path's
  expressions identical or gate them by the switch.
- **m7. Bit-identity.** Besides hashing marble only when on: the collision addition's mass,
  thickness and `carbon` scaling must not reorder floating-point operations when off (gate the
  new expressions on `params.marble`, or ensure `co2_m = 0.0` enters as `x − 0.0`). Verify with
  an actual run, not only by reasoning (see E1).
- **m8. Diffuse shortening / arcs / crustal flow** carry marble unchanged — correct per plan;
  arcs get none (fine: arc additions are new crust).

## Evaluation plan: missing items

- **E1.** Switch-off bit-identity: 2 seeds × ~100 Myr (barren default) with `carbon.marble=0`,
  state hashes vs #236's head at every snapshot. Cheap, decisive.
- **E2.** Churn diagnostics (M1): marble turnover vs stacking (`inventory / stacked marble
  flux`), restacking interval distribution, effective cumulative decarbonation share
  `(decarbonated sediment + marble) / (metamorphosed + stacked + accreted carbonate)`; a
  sensitivity run with the renewed share 0 (or the chosen fix) on the 8 seeds, maybe 500 Myr.
- **E3.** Sink breakdown (M4): cap/delamination, no-room additions, plate removal, residual.
- **E4.** Time series of degassing by source (arc carbonate incl. marble, metamorphic sediment
  vs marble) and pCO₂/T drift vs #236 after the ramp-up (M3); the time the marble reservoir
  levels off.
- **E5.** Where marble sits at 1000 Myr: share on continental-origin crust, in orogens
  (`orogeny` recent), on oceanic crust; concentration distribution; marble share of eroded
  bedrock vs of crust (shows the M2 bias).
- **E6.** Plausibility: marble/carbonate ratio of the crust vs the sediment carbonate
  (Earth orientation: a substantial part of crustal carbonate is metamorphic; no exact target),
  and metamorphic CO₂ flux in plausible range (Earth orientation ~1–3 Tmol/yr incl. all
  sources, *mem.*).
- **E7.** Modern regression run: also report the marble numbers there, not only that nothing
  broke.

## Verdict
Proceed after deciding M1 (recommend (a), one decarbonation per orogeny via `Crust::orogeny`,
or (b) two pools) and M2 (keep marble on `thin_from_below`), adding explicit sink counters (M4),
and adjusting the expectation and evaluation for the post-calibration drift (M3).
