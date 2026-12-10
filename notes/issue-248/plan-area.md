# #249 follow-up plan: mixing the lithosphere's heat by area

Sebastian (2026-12-05, on PR #249): mix the thermal state in `sheet::Mixture` by area, not
by crust mass. This is a physics change that alters the dynamics, unlike the diagnostic
`floor_birth` tracer.

## Change

`Mixture` handles crustal flow and front absorption in the deforming sheet. It mixes the
contributors' thermal uplift fractions `U = thermal_fraction(age)` and inverts the mean back
to a thermal age (`birth`).
- **Before:** weighted by the crust mass each contributor gives (`thickness · density · share`).
- **After:** weighted by the **area** each gives: `share`, the fraction of a sample's column,
  with each sample standing for one cell.

Physics:
- The thermal anomaly sits in the mantle lithosphere (~100 km), not in the crust. When a share
  of a column moves, its lithosphere moves with the same share of area, whatever the thickness
  of the crust on top. Crust-mass weighting gives thick continental columns ~5× the weight of
  oceanic ones per area, so they cool the mixture.
- Example: a 10% area share of 35 km continent mixed into 20 Myr sea floor. By mass the
  continent weighs 35%, giving ~35 Myr (~450 m deeper than 20 Myr sea floor). By area it gives
  ~24 Myr.
- Elsewhere the code already weights heat this way, or sets it per sample:
  - gap healing takes the youngest neighbour;
  - rift stretching weights the donors by mass, but all its donors are continental (follow-up
    noted below).

**Fully cooled fallback, kept.** When the mean fraction is below the inversion's range (an
anomaly < 1 mm, ages ≳ 530 Myr), `birth` falls back to the oldest contributor's. Any value in
that range stands at the same depth, so the fallback only fixes a label. That label no longer
reaches the sea-floor age (`floor_birth`). The cap "never older than the oldest contributor"
stays too.

## Expected effects

- Mixtures with thinner contributors weigh less on young lithosphere and come out younger,
  mostly on young margins, rifts and arcs next to continents.
- Shallower young margins and stronger young-ocean strength.
- Slightly different slab pull: it depends on age only below the slab-pull cap, and only where
  mixtures subduct.
- Overriding at convergent boundaries is decided by buoyancy, which follows the thermal age.
- Sea-floor age statistics follow `floor_birth`, so they change only through the changed
  dynamics.
- **Continental strength (from the review):** young oceanic lithosphere flowing into a
  continental sample now shifts its thermal age much more. For example, 20% of 0 Myr lithosphere
  in a 1 Ga continental sample gives ~50 Myr.
  - Its elevation is unaffected (`thermal_weight` is 0 for normal continental crust), but its
    strength age drops: `thermal_strength` falls from 1 to ~0.71.
  - The β heating right after it starts from the younger age.
  - Weaker margins can deform and mix more. This is physically defensible, and it is measured.

## Evaluation

- Barren default, 8 seeds × 1000 Myr, `--snapshot-interval 100 --cell-dump`, GitHub runners:
  - **area**, this change (8199474);
  - **main2**, the commit before (a39313b), whose hashes equal main 8561459 and which also
    writes `floor_age`.
- Metrics, 500–1000 Myr, mean of 8 seeds with a bootstrap interval:
  - sea-floor age statistics and #14's metrics (≥ 200/300/500 Myr, oldest trapped basin) on
    `floor_age`;
  - margin and rift depth: water depth of oceanic and transitional cells next to
    continental-origin crust, by age (< 30 Myr), and of thinned continental crust (rifted
    > 0.2);
  - the gap between thermal and formation age on oceanic cells: the shares more than 5 Myr
    older or younger (runs diverge, so there is no cell-by-cell comparison);
  - continental strength: the share of continental-origin cells with strength age < 100 Myr,
    their mean strength and their mean strain rate;
  - plate count and speeds (RMS of plates, oceanic and continental), collision length;
  - felsic balance, sea level, land fraction, global temperature, pCO₂, carbon closure,
    runtime.
- Tests: area weighting (the example above, against the closed form) and the fully cooled
  fallback.
- An independent review of this plan addition, and an independent evaluation of the results.

## Plan review (independent agent): approve with changes

Full text: `~/tasks/issue-248/review-area-plan.md` (not in the repo). It confirms that "share =
area" is right at both call sites (the per-area mean conserves heat; strain heating stays with
the β step) and that the fallback is sound. Adopted:
- the `Mixture` doc comment is fixed;
- the continental-strength feedback is added to the expected effects and the metrics;
- the unmeasurable "mixed cells differ" metric is replaced by the thermal-minus-formation-age
  shares.

Not adopted: a `debug_assert!` for a zero area, which neither call site can reach. Noted as a
possible follow-up: `reheated` still takes the latest of all contributors, however small its
share.

## Not changed (possible follow-up)

`stretch_rift` weights its donors' heat by crust mass too. All its donors are continental
crust of similar thickness, so the effect is small.
