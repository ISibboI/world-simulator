# #240 plan review (independent)

Reviewed: `plan.md`, `research.md`, and `src/carbon.rs` (`seafloor_uptake`, `sinks`,
`CarbonCycle::step`, `calibrate`, `solve_increasing`, `CarbonParams::set`), `src/planet.rs`
(`alter_sea_floor`), `src/tectonics/mod.rs` (`initialize_altered_carbon`, `alter_sea_floor`),
`src/tectonics/crust.rs` (`OCEANIC_THICKNESS`). The decided law is taken as given.

## Verdict

**Approve with small changes.** Putting the cap inside `seafloor_uptake`, evaluated at that
call's own `x`, reaches every place the law is used in one edit: the implicit step's sinks
(`sinks` → `seafloor_uptake`), the logged `uptake_now` / slab carbon (`step`), the calibration
of φ and its slab carbon (`calibrate`), and `CarbonState::seafloor_uptake`, which seeds the
start's sea floor (`planet.rs::alter_sea_floor` → `initialize_altered_carbon`). No call site is
missed. `seafloor_max_carbon` has no other references in `src/`, the presets, `web.rs` or
`main.rs`. Conservation is unchanged because the crust samples get exactly `seafloor_burial`, as
before. The only real problem is that the plan's expected outcome is wrong (finding 1).

## Findings

1. **Medium: the expected effect is wrong, so the evaluation would test the wrong thing.** The
   plan says the stronger sink makes "the CO₂ settle somewhat lower". But φ is calibrated at
   the end of the hold (`end_hold` → `calibrate`), so the sinks again balance the sources at the
   start's CO₂ (the law's cap is the same for every φ, so it changes only φ's value). The
   +4–7 % in the seafloor term (my check: k = 0.05 → +4 %, k = 0.09 → +7 % at 0.26 → 0.44 mol/kg)
   is absorbed by a slightly lower φ. That φ also lowers land weathering, so the land/seafloor
   split moves a little toward the sea floor. What does change:
   (a) φ, and the land vs. seafloor shares;
   (b) the seed carbon of the start's sea floor (`state.seafloor_uptake` uses φ = 1 during the
   hold, so it rises by the same few percent: more initial altered carbon, and more arc return
   later);
   (c) the CO₂ response away from the start, which is slightly stiffer because the cap now grows
   with pCO₂.
   After calibration, the barren-default CO₂ should be nearly the same as #236's baseline.
   Rewrite the expectation and report φ and the seed carbon (initial altered carbon in mol).
2. **Medium: the barren default barely exercises the law.** At 0.4–0.54 bar, d_alt only moves
   between ~800 and ~866 m, and k/c_max ≈ 0.1–0.2, so the cap is far from binding. Eight seeds
   × 1000 Myr will show a few-percent shift inside the seed noise. Fewer, cheaper baseline
   comparisons would do (e.g. 4 seeds × 500 Myr; the 8-seed baseline exists, so 8 seeds are
   also fine if runs are free). Add **one** run where pCO₂ is high (≳ 3–10 bar, e.g. a
   faint-young-Sun or high-degassing setup via existing `--set` overrides, if one exists that
   reaches it). It should show d_alt/c_max actually moving and k/c_max approaching 1. Otherwise
   the run evaluates only the plumbing.
3. **Low: solver monotonicity depends on d_max ≥ d_min.** The argument "the cap rises with x"
   holds only for the default anchors. If someone overrides `seafloor_alteration_depth_max <
   _depth_min`, the cap falls with pCO₂. `c(1 − e^{−k/c})` with c falling and k rising is then
   not guaranteed to increase, and `solve_increasing` assumes `excess` increases. Either clamp
   (use `max(d_min, d_max)` as the upper depth, or clamp the interpolated depth to [d_min, d_max]
   before [0, H]), or reject the override in `set`/validation. Document whichever you choose.
   The kinks at the anchors are harmless: `solve_increasing` is bracket expansion plus
   bisection, and `excess` stays continuous.
4. **Low: degenerate pressure anchors.** If `p_max ≤ p_min`, the log interpolation divides by
   zero or a negative number, and NaN or nonpositive pressures need a branch too. The draft in
   the worktree already handles these (`!(pressure > p_min) || !(p_max > p_min)` → d_min).
   Add them to the plan's test list: `p_max ≤ p_min`, pressure ≤ 0 / NaN → d_min, finite
   result.
5. **Low: determinism.** The plan should state that the interpolation uses `crate::math`
   (`math::ln` or `math::log10`, both exist; the draft uses `math::ln` of the ratio and
   `math::exp(x)·REFERENCE_PRESSURE`, which is fine). Computing it straight from `x`
   (`ln p = x + ln 280e-6`) would save one exp/ln pair per call, but this is optional and the
   cost is negligible.
6. **Low (state it, don't change it): per kg vs. actual sample thickness.** c_max is per kg of
   new crust of thickness H = 7000 m. `alter_sea_floor` and `initialize_altered_carbon`
   distribute carbon by sample mass (thickness × density), so thick oceanic samples (up to
   12 km) get more carbon per m² than `ρ X_cat d_alt`. Neither function caps a sample's
   concentration. After a pCO₂ drop, the e^{−age/τ} tail keeps adding to crust that is already
   above the new cap. This is consistent with "the crust keeps what it took up" and conserves
   carbon, but say so in one line in the plan and doc comment, as a grid-scale approximation.
7. **Low: test additions** (beyond the listed anchor, clamp and `set` tests):
   - `excess`/`sinks(x)` stays increasing over an x sweep that crosses both anchors (0.1 and
     100 bar), with the default parameters;
   - while held (φ = 1), `state.seafloor_uptake · new_crust == sinks.seafloor` to rounding. This
     pins the seeding and the step's sink to the same cap, at the same pCO₂ and warming;
   - `set("seafloor_max_carbon", …)` errors, so old command lines fail loudly rather than
     silently (planned; good).
   The uptake ≤ cap test is nearly tautological; keep it cheap.
8. **Info: anchors and numbers check out.** 500 m per decade reproduces all four anchors.
   d(0.4 bar) = 801 m → 0.423 mol/kg, d(0.54) = 866 m → 0.458, and 500 m → 0.264. The baseline
   code matches: `git diff cb6ecbc d0592d5 -- src` is empty, so the baseline at cb6ecbc equals the
   branch's base. Skipping `GlobalStatus` is proportionate. The new `CarbonState` fields are
   not serialized, so adding them is free.

## Suggested changes to the plan

- Replace "CO₂ settles somewhat lower" with the expectations of finding 1. Add φ, the land and
  seafloor shares, and the initial altered carbon to the reported quantities.
- Trim the barren comparison if it costs anything, and add one high-pCO₂ run (finding 2).
- Add a d_max ≥ d_min guard, the degenerate-anchor handling and the extra tests (findings 3, 4
  and 7).
- Add one sentence on thick samples and the absence of a per-sample cap (finding 6).
