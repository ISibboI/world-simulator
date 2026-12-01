# #240 results review (independent)

Reviewed: `plan.md`, `review-plan.md`, `results.md`, `analyse.py`, the code diff
`git diff d0592d5 -- src` (only `src/carbon.rs`), and the run logs: new
`~/tasks/issue-240/runs/{barren,modern}`, baselines `~/tasks/issue-234/runs/{barren,modern}-new2`.
I re-ran `analyse.py` on both pairs and parsed the `carbon:` lines myself for pCO₂ and bottom
water per seed. The law (decided, invented) is taken as given. No builds, tests or simulations
were run; `cargo fmt --check` is clean.

## Verdict

**Ready for a PR after small text fixes in `results.md`.** The code is correct and complete.
Every number in the barren table matches `analyse.py` on the logs. The explanation (φ absorbs
the stronger law, per-kg uptake unchanged, the extra seafloor sink comes with more crust) is
supported. The modern regression paragraph leaves out one visible difference (finding 3). It is
noise, but it should be stated.

## Findings

1. **Info: the code is correct.**
   - *Call sites.* The cap sits inside `seafloor_uptake` and is evaluated at that call's own `x`.
     That one place covers every user of the law: `sinks` (implicit step), `uptake_now` (slab
     carbon before calibration), `law_seafloor_uptake` (seeding the start, #234), `calibrate`
     (φ and slab carbon). `seafloor_max_carbon` has no other references in `src/`. The old
     `--set` name now errors (tested).
   - *Monotonicity.* `f(c,k) = c(1 − e^{−k/c})` increases in both `c` and `k`. Both rise with
     `x` (with d_max clamped to ≥ d_min), so `excess(x)` stays increasing for
     `solve_increasing`. At fixed `x` the cap does not depend on φ, so `calibrate` stays
     monotone in φ. The kinks at the anchors are continuous and harmless for bisection.
   - *Determinism.* Only `math::ln`, `math::exp` and `math::exp_m1` are used (`math::powf`
     only in tests). Nothing else is non-portable.
   - *State.* `alteration_depth` and `seafloor_max_carbon` are set consistently in `new`,
     `hold_forcing` and `step`, at `self.ratio`, which equals `exp(x_new)`. They are not
     serialized, so the format does not change.
2. **Info: the barren numbers and the explanation check out.**
   - Every table row reproduces: pCO₂ 0.422 → 0.406, φ 1.213 → 1.165, share 0.755 → 0.775,
     d_alt 797 ± 36 m, c_max 0.421, seeded uptake 0.051 → 0.054, closure 1.5e‑14.
   - Per seed: pCO₂ falls in 6 of 8 seeds (6 and 7 rise), and φ falls in all 8.
   - The curvature figures are right. With `c` going from 0.26 to 0.421 at a fixed `k`, uptake
     rises +4.0 % at u = 0.05, +5.9 % at 0.07 and +8.0 % at 0.09.
   - The seeded uptake (+5 %, at the held CO₂ with φ = 1) is a clean, paired measure of the law
     change and matches the expected ~+4.5 %.
   - The per-kg uptake is unchanged: subducted 0.0714 vs 0.071 mol/kg. That fits a −4 % φ and
     slightly lower pCO₂ cancelling the +4–6 % curvature. So "φ absorbs it" holds.
   - The +0.6 Tmol/yr seafloor sink comes with +6.5 % subducted crust (118 vs 111 Gt/yr) and
     +7 % ridge degassing. The ridge rates of the same seed already differ by 3 % at 30 Myr
     (seed 0: 3.00 vs 2.92), so the tectonics really do diverge. The crust difference is about
     1.4 σ of the ensemble difference, so "chance" is a fair reading.
   - The pCO₂ difference is about 0.5 σ. "Within the seed spread" is correct.
3. **Low (required, text): the modern paragraph omits that the seafloor terms fell.**
   - The modern ensemble has a seafloor sink of 6.48 vs 7.00 Tmol/yr and crust concentrations
     5–8 % lower (young 0.041 vs 0.044, subducted 0.058 vs 0.061, max 0.131 vs 0.143 mol/kg).
     The law change (+1.6 % cap at k/c ≈ 0.2) can only raise them, by about +0.3 %.
   - The cause is the climate of these chaotic runs. Mean bottom water is 2.91 vs 3.28 °C:
     −0.37 K × ~0.145 /K from the 92 kJ/mol activation energy ≈ −5 %. Two seeds also have lower
     pCO₂ (0.0009–0.0010 vs 0.0012–0.0014 bar).
   - Since φ is clamped at 3 in modern, nothing re-balances, so such drifts stay visible.
   - Add one sentence: "seafloor sink and crust carbon per kg are 5–8 % lower, explained by
     0.4 K colder bottom water and lower pCO₂ in two seeds; not the law (+0.3 % expected)".
4. **Low (required, wording): "the cap does not bind" needs a qualifier.**
   - It is true that the cap is far from saturation: k/c_max ≈ 0.13–0.26 and the max sample is
     0.16 vs 0.42 mol/kg.
   - But the saturating form still trims the uptake by ~6–12 % below the linear kinetic term,
     and that trim is the whole effect of this change.
   - Suggested: "far from saturation (k/c_max ≲ 0.26); the cap matters only through the
     curvature of the saturation term".
5. **Low (optional, wording): range rows are seed means.**
   - "pCO₂ range over the run 0.280–0.586" and "d_alt run range 717–876" are means over seeds
     of each seed's min and max, not the ensemble's extremes. For example, seed 5 runs at
     0.28 bar on average, so its own minimum is lower.
   - Label them "mean of per-seed min/max".
6. **Low (optional, code): a non-positive `seafloor_alteration_pressure_min` silently turns the
   seafloor sink off.**
   - With `p_min = 0`, `ln(p/0)/ln(p_max/0)` gives inf/inf = NaN. With `p_min < 0`, `ln` of a
     negative number gives NaN.
   - `NaN.clamp(0, H)` is NaN, so the cap is NaN. Then `max > 0.0` is false and the uptake is 0.
   - This only happens through a bad `--set`. Either treat `p_min ≤ 0` like the degenerate case
     (→ d_min) or reject it in `set`.
7. **Low (optional, tests): one test from the plan review (finding 7) was not added.**
   - That test checks that while CO₂ is held, `state.seafloor_uptake × new_crust ==
     sinks.seafloor`. It pins the seeding and the step sink to the same cap.
   - It is cheap, and it guards the path that the barren runs exercise most directly (the +5 %
     seeded carbon).
   - The sweep that `excess` stays increasing is covered indirectly by
     `seafloor_uptake_follows_the_cap`, which uses a binding cap. That is sufficient.

## Physical plausibility (Earth-like planet, not Earth)

- d_alt 720–890 m at 0.3–0.6 bar and c_max 0.38–0.47 mol/kg (≈1.7–2 wt% CO₂ in bulk crust as a
  ceiling) are plausible ceilings for a CO₂-rich barren ocean world. They sit between modern
  ocean crust (~0.5 km altered) and the deeply carbonated Archean greenstones.
- The realized uptake is ~0.07 mol/kg (~0.3 wt% CO₂ in bulk). That is well above modern Earth
  but plausible at ~1400× PAL. It comes from the existing kinetics (#154, #234), not from this
  change.
- Nothing implausible is introduced. The high-pCO₂ range (> 1 bar) is exercised only in unit
  tests. This is acknowledged in the caveats and accepted in the plan.

## Before the PR

- Required: findings 3 and 4 (two sentences in `results.md`).
- Optional: findings 5, 6 and 7.
- CI (clippy and tests with `CARGO_BUILD_WARNINGS=deny`) was not re-checked by this review;
  confirm it ran on `2546f87`.

## Addressed (author)

- Fix 1: the modern paragraph now states the 5–8 % lower seafloor sink and crust carbon, and why it is noise.
- Fix 2: "does not bind" is qualified. The cap trims the uptake through the saturation curve.
- Optional: the min–max rows are labelled as seed means. A non-positive or NaN
  `seafloor_alteration_pressure_min` now gives the minimum depth, never NaN (tested).
- Not done: the held-CO₂ seeding test. The seeding reads `CarbonState::seafloor_uptake`,
  which the same `seafloor_uptake` call computes, so it adds little.
