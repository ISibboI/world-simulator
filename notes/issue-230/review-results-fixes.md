# Independent evaluation of the #230 fix results

Read-only. Checked: `git diff 327ed3e e463fd0 -- src`, the diagnostic commit 9ad8afa,
`notes/issue-230/fixes.py`, `analysis/*.txt`, and the raw runs in `agent-scratch/runs/`.
Spot checks against the raw cell dumps (own script, `tasks/issue-230/tmp/spot.py`) reproduce
fixes.py exactly: x-all-s6 seed 0 c16 22.94 / oro59 11.95; x-off-s6 seed 0 36.39 / 33.31; seed 1
62.57 / 54.84; x-all3e16 seed 13 68.27; x-all-s4 seed 1 19.72. x-off-s6 has the same final state
hash as main-s6 (seeds 0, 3, 7), so "off = main" holds.

## Summary verdict

The combined change does what it claims at 6 subdivisions, and the effect is solid:
deforming continental crust (≥ 10⁻¹⁶ s⁻¹) 38.5 → 28.0 % (−10.5 ± 2.4, 14/16 seeds, sign test
p ≈ 0.004), surface ≥ 10⁻¹⁶ 11.3 → 8.6 %, deficit ≥ 0.59 34.7 → 16.9 % (16/16), spikes gone
(16/16), worst seed (c16_max) 75.6 → 61.9 %. No instability: all exit 0, T_p unchanged, plate
speeds −4 % (n.s. to marginal). **But the attribution has to be stated differently from the
plan, and three things must be fixed or said before a PR** (items 1–3 under §4).

## 1. Does each fix do what it claims?

| | (c) vs off | (b) on top: cb − c | (a) on top: all − cb | all − off |
|---|---|---|---|---|
| spikes / snapshot | −0.77 (16/16) | −0.02 | 0 | −0.79 |
| c16 (% cont. ≥ 10⁻¹⁶) | +1.5 ± 2.5 | −2.4 ± 2.7 | **−8.4 ± 2.7** | **−10.5 ± 2.4** |
| a16 (% surface) | +0.1 ± 0.6 | −0.9 ± 0.7 | −1.9 ± 0.7 | −2.7 ± 0.8 |
| oro59 | +2.2 ± 2.1 | −6.4 ± 2.5 | −12.6 ± 2.6 | −17.8 ± 2.0 |
| oro90 | +1.6 ± 1.9 | −0.3 ± 1.8 | −8.0 ± 1.7 | −7.8 ± 1.3 |
| crust > 50 km | −0.6 ± 3.4 | +3.6 ± 3.0 | −6.8 ± 2.0 | −5.3 ± 1.9 |

(paired, 15–16 seeds; the column sums agree with the total within noise.)

- **(c) works as a pure numerical fix.** Spikes 0.80 → 0.03 per snapshot, max strain rate
  10⁻⁸ → 1.2·10⁻¹³ s⁻¹; nothing else significant except flooded −3.4 (t = −2.7), which I read
  as a multiple-comparison false positive (cb − c then gives +8.3 the other way). The
  remaining ≥ 10⁻¹³ cells (max 1.3·10⁻¹³) are the "real fast weak samples" the plan predicts.
  Rejected estimates ~100–140 per 100 Myr — small.
- **(b) alone (on top of c) does not significantly reduce the deforming area** (c16 −2.4 ± 2.7,
  10/15). It lowers the deficit (oro_mean −0.08, t = −4; fresh orogeny −15 points, 15/15), but
  the collision full marks and fronts refill it: in the diagnostic, full collision marks
  2.46 → 3.53 and fronts 1.15 → 2.59 %/100 Myr when (b) is switched on. (Partly a bookkeeping
  effect, see below, but the outcome metric agrees: oro90 unchanged.)
- **Most of the area reduction is (a), measured on top of (b)** (−8.4 of −10.5 points).
  Because (a) uses (b)'s rate threshold, "(a)" here means "(a) given (b)"; (a) alone was not
  measured and the interaction is not separable. The write-up should say "(a)+(b) together;
  (b) alone is not significant on the deforming area" rather than credit (b) as the main fix
  (the plan §2 and the old F1 numbers put (b) first).
- **ovl** (share of deforming continental crust with deficit ≥ 0.59) 68 → 44 %: the remaining
  deforming continent is much less tied to the deficit. This is the real evidence that the
  weak → creep → weaker feedback has been cut, and should be the headline next to c16.

### Statistics
- Pairing is legitimate and helps a little: per-seed c16 of off and all correlate r ≈ 0.4
  (off/c 0.5) — the initial continental layout persists despite chaotic divergence. Paired SE
  2.4 vs unpaired 3.1. Paired t is fine; sign counts are a good robustness check.
- Multiple comparisons: ~30 metrics × 4 comparisons; with |t| ≥ 2 expect several false
  positives. Primary outcomes (c16, a16, ovl, oro59) for all − off pass easily (|t| 3.6–13);
  secondary side effects at |t| ≈ 2–3 (speed, thick50, flooded at s6 alone) need support from
  consistency across resolutions (below) before being called real.
- Per-seed values are heavy-tailed (runaway seeds, flooded 3–49 %); a median or rank test
  would be more robust than means for c16_max, flooded and thick50 — not decisive here.
- 8 seeds at s5/s4 are enough for the main effect at s5 (8/8) but marginal at s4 (t = −2.3).
- cb is missing seed 4 (the c-variant runaway seed, c16 73.6); paired diffs exclude it
  correctly, but the unpaired cb mean (15 seeds) is not comparable to the 16-seed means.
  A re-run (`x-cb-s6-seed4`) was still at ~500 Myr at 14:51; fold it in or say it is missing.
- **Run time cannot be compared**: placement differs (off, cb, 3e16, main-s5/s4 on GitHub;
  c, all, all-s5 local; all-s4 mixed 4/4). The "−130 s" / "+55 s" are machine effects. Drop
  the run-time row or state this.

### The diagnostic lines: how to read them (must be stated)
From 9ad8afa:
- Every amount is **room-limited** (`min(strain, 1 − orogenic)`), i.e. the deficit actually
  added given the current state, not the marking activity. When (b)/(a) lower the deficit,
  fronts, sutures and full marks "add" more without marking more cells (fronts 1.2 → 2.8 is
  mostly this). The would-be sheet amounts in x-all ("slow" 3.1) are measured against the
  lower deficit of that run and are not a counterfactual of off.
- The fast/slow split is hard-coded at 10⁻¹⁵ (`RIFT_FABRIC_MIN_RATE`, `RIFT_RATE`) in all runs,
  including x-all3e16: there "slow" contains the applied 3·10⁻¹⁶–10⁻¹⁵ part.
- Collision strain is only logged with (a) on, the old full mark only with (a) off; there is
  no would-be value of the other law. "Rejected" counts the relative-test failures that the
  old test accepted, in every variant.
- Units are per cell count ("% of the surface fully weakened per 100 Myr"), fine.

## 2. Side effects and stability (all − off unless noted)

| | s6 (16) | s5 (8) | s4 (8) |
|---|---|---|---|
| continental % surface | +1.5 ± 0.5 | +2.3 ± 0.9 | +0.7 ± 1.0 |
| flooded continental crust (points) | +5.0 ± 1.6 | +7.3 ± 4.4 | +8.8 ± 3.9 |
| crust > 50 km (% cont.) | −5.3 ± 1.9 | −14.1 ± 5.8 | −3.8 ± 2.3 |
| mean plate speed (cm/yr) | −0.14 ± 0.08 | −0.09 ± 0.08 | −0.14 ± 0.09 |
| T_p (°C) | +0.9 ± 1.1 | +0.2 | +1.3 |

- Consistent across resolutions, so real: **thinner, wider, more flooded continents**
  (mass conserved: less thick crust → more area at lower freeboard). Fewer weak belts → less
  sheet thickening, and (a) puts less weakness into outer collision rings. Plausible and
  acceptable: less crust > 50 km (12 % vs 17 %) is closer to an Earth-like planet, and the
  flooding change goes the plausible way (see time series: late flooding is low in both). Plate speeds −3–5 %, within noise per
  resolution but the same sign at all three — say "slightly slower (~0.1 cm/yr)".
- T_p, RMS speeds, continental speeds: no change. All 16+16+16+8+8 runs exit 0 at 1000 Myr.
- Tails to mention: x-all-s4 seed 1 floods 61 % of its continental crust (main-s4 seed 1:
  32 %) with c16 20 % and speed 2.3 cm/yr; s6 all seed 2 34 %, s5 all seed 3 44 %. Flooding has
  a heavy upper tail that grows with the fixes; worth one sentence and a look at seed-1 s4.
- Runaways (c16 rising to > 75 % late): off seed 1 (75.6), c seed 4 (88.6), 3e16 seeds 11
  and 13 (84.6, 94.2), s4/s5 main several. x-all-s6 max 61.9, x-all-s5 seed 7 still 90.9
  (c16 mean 63.4), x-all-s4 most seeds 80–93. So the fix removes runaways at s6 in this
  sample (P(no runaway in 16 | rate 2/16) ≈ 0.12, so weak evidence), not at s5/s4.

**Time series** (own script `tasks/issue-230/tmp/ts.py`, mean / max over seeds per snapshot).
The 200–1000 Myr window mean hides trends that should go into the write-up:

| t (Myr) | 200 | 400 | 600 | 800 | 1000 |
|---|---|---|---|---|---|
| c16 off-s6 | 41.5 | 46.2 | 43.6 | 32.1 | 25.8 (max 75.6) |
| c16 all-s6 | 23.8 | 33.2 | 34.4 | 25.6 | 20.3 (max 61.9) |
| c16 all3e16-s6 | 29.2 | 41.1 | 43.5 | 36.6 | 26.0 (max 94.2) |
| c16 main-s5 / all-s5 | 44.5 / 26.9 | 52.3 / 40.4 | 55.7 / 41.8 | 64.3 / 39.0 | 59.6 / 30.6 (max 93 / 91) |
| c16 main-s4 / all-s4 | 49.5 / 36.2 | 62.5 / 50.6 | 69.0 / 64.2 | 81.8 / 73.4 | 85.8 / 76.9 |
| flooded off-s6 / all-s6 | 37 / 51 | 16 / 23 | 10 / 11 | 6.5 / 7.8 | 5.0 / 8.2 |

- At s6 the fix lowers c16 at every time, by most early (−18 at 200 Myr, −5 at 1000 Myr);
  both variants peak at 400–600 Myr and decline.
- **At s4 the fix only delays the growth: c16 still climbs to 77 % by 1000 Myr** (main
  86 %). The s4 window-mean (−8.9) understates that s4 still runs away. At s5 the mean turns
  down after 500 Myr but one seed reaches 91 %.
- **The flooded share is dominated by the early, still-flooded continents** (50–60 % at
  100 Myr, from the initial thinned margins) and falls to 5–8 % by 1000 Myr in both
  variants. The "+5 points flooded" is mostly a slower emergence in the first 400 Myr; late
  values (8 % vs 5 %) are both low for an Earth-like planet (shelf seas ~20–30 % of
  continental crust). That low late flooding is a main-model property, not caused by the fix
  (the fix moves it slightly in the plausible direction). (The t = 0 log value reads 100 %;
  excluded.)

## 3. Threshold sensitivity and resolution dependence

**Threshold.** At 3·10⁻¹⁶ (both sheet and collision rate): c16 −2.2 ± 4.0 (n.s.), a15
unchanged, two runaway seeds (c16 → 85/94 %, crust > 50 km 56–59 %), thick50 +4.8. ovl still
−14.8 and oro59 −8.2. So **the area result depends strongly on the threshold** (a factor 3
removes ~80 % of the effect). The physical case for 10⁻¹⁵ (= sheet reference strain rate
where power-law softening starts, = rift-fabric threshold, ε̇τ ≫ 1) is reasonable and is
not a tuning to the outcome, but the write-up must state the sensitivity plainly: the fix is a
step whose position matters, and the area ≥ 10⁻¹⁵ is only 0.3–0.4 % of the surface, i.e. the
sheet now marks almost nowhere (sheet "fast" 0.37 vs would-be "slow" 3.1 %/100 Myr). In
effect the sheet's own deficit feedback is switched off and the deficit comes from collisions
and fronts. That is a defensible model choice, but it should be said in those words. A test
at 3·10⁻¹⁵ would show whether the effect saturates (the review already declined the ramp; OK).

**Resolution.** After the fix c16 is 28 / 36 / 61 % at 6 / 5 / 4 subdivisions (before
38.5 (16 seeds) / 56 / 70). The relative gain is −27 / −35 / −13 %: the fix helps at s5 (the
web resolution) but barely at s4, and the resolution dependence remains large (s4 still
deforms ~2× s6). Sources in x-all (applied, % of the surface per 100 Myr):

| | sheet ≥ 10⁻¹⁵ | collision strain | fronts | sutures | total |
|---|---|---|---|---|---|
| s6 | 0.37 | 1.66 | **2.79** | 0.14 | 4.96 |
| s5 | 0.65 | 2.12 | **3.03** | 0.24 | 6.04 |
| s4 | 1.57 | 3.71 | **5.34** | 0.17 | 10.8 |

**Lower-plate fronts now dominate (~50–56 %)** and, with collision strain, scale with the
cell size (one full ring of 110/220/440 km). The plan deferred cell-average marking of fronts
"until the diagnostic" — the diagnostic now answers it: fronts are the next lever and the main
grid term. Recommend stating this as the follow-up (fronts and sutures marked by a physical
width / cell width fraction), not necessarily in this PR. At s4 almost no collision strain
falls below the rate (0.01 vs 0.30 at s6): coarse cells receive larger Δh/h per call, so the
rate test bites less — another grid effect to explain (#64 accepted).

## 4. Must state or fix before a PR (prioritised)

1. **The measured code is not the PR head.** Runs used the diagnostic build on base 327ed3e;
   the branch has since merged #282 (crust heat production, thermal.rs/layers.rs/eclogite.rs,
   +1400 lines in src), which can change lithosphere strength and the sheet. Either run a
   short check on the merged head (e.g. 8 seeds s6 head vs current main, c16/oro59/flooded/
   > 50 km) or state explicitly that the numbers are on 327ed3e and why they should carry over.
2. **Attribution wording**: (c) spikes only; (b) alone not significant on the deforming area;
   the area reduction is (a)+(b) together, ~80 % appearing when (a) is added; (a) alone not
   measured. Don't present (b) as the main fix.
3. **Threshold sensitivity**: 3·10⁻¹⁶ keeps only ~20 % of the area effect and has runaway
   seeds; say so, together with the physical reason for 10⁻¹⁵ and that the sheet now
   contributes ~7 % of the deficit.
4. Diagnostic caveats from §1 (room-limited amounts, fixed 10⁻¹⁵ split, no counterfactual for
   (a)); otherwise "fronts doubled" will be misread as more front marking.
5. Run time: placement confounded — drop or caveat. Missing cb seed 4: include or note.
6. Resolution: remaining 28 / 36 / 61 % (window means; at s4 c16 still climbs to 77 % by
   1000 Myr, so the fix only delays the s4 runaway), fronts as dominant cell-size-dependent source,
   explained as a coarse-grid effect with the follow-up named.
7. Side effects: thinner/wider/more flooded continents (+5–9 points flooded, crust > 50 km
   down), plate speeds ~−0.1 cm/yr; flooding tail (s4 seed 1, 61 %).

Code observations (no blockers): the sheet test compares the node's dilatation rate (areal,
i.e. thickening rate) with the threshold, consistent with (a)'s Δh/h law — pure-shear and
strike-slip deformation never mark, which is physically consistent with a "thickening"
deficit but worth one sentence. Samples rejected by (c) get no strain rate and so are never
marked or softened; fine. The orogeny time stamp is kept under the old conditions as planned.
