# #292: independent evaluation of the results

An independent agent re-derived the key numbers from the raw run outputs with its own scripts
(per-seed values from the cell dumps and logs), checked the code and judged the interpretation of
a draft of [results.md](results.md). A second agent spot-checked the first one's extraction
against the raw files (s4-share seed 3: continental crust ≥ 10⁻¹⁶ from `cells_*.csv` matches the
log's own percentage to rounding). Condensed; how results.md was changed follows each point.

## Findings

1. **Bug: the series rule was not idempotent; it ratcheted to ~1.** `ThrustBelt::deficit`
   took the cell's current deficit as the strength of the "rest" and added a fresh strip on top,
   so D(o) > o. Called every step while a cell sits at the front (and 2–3 times per step where a
   cell neighbours several contacts), it re-counted the strip: at f = 0.21 the deficit goes
   0.901 → 0.941 → 0.960 → 0.979 (5 calls) → 0.994 (10); healing is only ×0.995 per step. So the
   runs tested a near-copy of off, not the rule as designed (0.90 at s4). The share rule was
   idempotent; the front-marking test only covered it.
   *Fixed* (commit a583a71): the series deficit is now that of a strip in an unreworked cell,
   applied with `max`, like the share rule; a test checks idempotence for both rules. Re-run on
   the new main at 6, 5 and 4 subdivisions (8 seeds each), results.md §3.

2. **Claim (c) holds, and more strongly:** the resolution dependence of the deforming continent
   follows the collision length almost one to one.

   | variant | continent ≥ 10⁻¹⁶ (%) per 10⁴ km of collision, s6 / s5 / s4 | Σ A·ε̇ per 10⁵ km (km²/yr) | s4/s6 ratio: continent / Σ A·ε̇ / collision length |
   |---|---|---|---|
   | off | 9.08 / 8.96 / 8.27 | 1.69 / 1.66 / 1.68 | 1.99 / 2.18 / 2.19 |
   | series (ratcheting) | 9.10 / 9.14 / 8.90 | 1.68 / 1.76 / 1.77 | 2.00 / 2.15 / 2.04 |
   | share | 9.06 / 7.77 / 7.41 | 1.65 / 1.53 / 1.53 | 1.15 / 1.30 / 1.40 |

   Across seeds within a resolution, the deforming share correlates with collision length at
   r = 0.92 / 0.94 / 0.96 (s6 / s5 / s4) with nearly the same slope and an intercept near 0. The
   convergence taken up at the boundary collapses on coarse grids (0.94 / 0.43 / 0.15 cm/yr)
   while that of the plates' rotations falls less (1.43 / 1.07 / 0.92): contacts consume a
   480 km cell slowly, collisions persist, and the convergence goes into the sheet. A grid effect
   of boundary consumption, the better follow-up target. Σ A·ε̇ is therefore *not*
   resolution-robust in practice (it tracks collision length).
   *results.md §4 rewritten accordingly.*

3. **Claim (b): mechanism right, the area effect itself not significant.** Share − off at s4:
   continent −17.7 ± 8.4 with only 5/8 seeds (p 0.094; Holm over the share family 0.28). Robust
   (8/8, p 0.0078): rigid front marks +16.8 points, front marks on deforming samples −18.5,
   convergence at the boundary +0.19 cm/yr. Σ A·ε̇ −33 % (7/8, p 0.055), flooded continental
   crust +13.2 (7/8, p 0.063), collision length −27 % (6/8). Spread closure −21.3 [−38, −5.5]
   (Σ A·ε̇: −0.41 [−0.70, −0.13]). About two thirds of the s4 drop is shorter collision length
   (rigid fronts pass convergence to the boundary, contacts are consumed faster), one third less
   deformation per km; both through the stiffened fronts. Only ~23 % of the front marks are on
   rigid samples under the share rule at s4 (many front cells keep a larger deficit or are weak
   through thick crust). *Wording in results.md changed to "suggestive" for the area effect.*

4. **Claim (a): "nothing measurable" overstates the power.** Paired runs decorrelate within
   ~200 Myr (plate counts already differ), so the design is effectively unpaired; with 8 seeds the
   detectable effect at s4/s5 is about ±12–15 points. Holm-adjusted p for series: 0.45 / 1 / 1.
   *results.md now says "no detectable effect" with that resolution, and notes finding 1.*

5. **Stability:** all 152 runs exit 0 and reach 1000 Myr. T_p ≤ 3 °C, speed ≤ 0.11 cm/yr.
   Flooded continental crust breaches ±5 at one resolution only (share s4 +13.2; series s5 +7.3,
   not on the new main). No runaway beyond off + 10. Old main has plateau runaways in every
   variant (crust > 50 km reaching 72–87 % of the continental crust in single seeds, e.g. s6-off
   seed 6, s6-series seed 11, s6-share seed 13, s5-series seed 5), pre-existing (#214-type) and
   inflating the variance; the new main has none (max 19 %) but ~52–55 % flooded continental
   crust (#287's effect, worth a look outside this issue).

## Code check

- Series formula correct apart from finding 1: strip and rest share every factor of the sheet's
  viscosity except `r = 1 − 0.75·o`, so the harmonic mean reduces to the coded expression.
  Neglected: `MIN_STRENGTH`, the 10²⁷ floor (documented upper bound) and power-law softening,
  which differs between strip and rest; acceptable.
- share ≥ 1 or W ≤ 0 gives exactly 1.0, so off is bit-identical; out-of-range deficits clamped;
  `math::powf` keeps web and desktop identical; `mean_edge_angle` is cached.
- Suture path correct (once per event).
- Minor: the spacing log uses `EARTH_RADIUS` (log only). The pre-existing Jackson et al. 2008
  elastic-thickness citation in the front's doc comment remains unchecked.
- Diagnostic (reverted): front marks are counted per (contact, neighbour) pair and step, so
  duplicates; rigidity from the previous solve; NaN "unknown" in the denominator. The bias is
  common to all variants; pooled ratios and means of per-interval ratios agree. `fixes.py`
  attaches each "deficit added" line to the preceding snapshot (it is logged before its `t =`
  line); with 200–1000 Myr the eight intervals covered are still exactly 200–1000, only the
  labels are shifted.

## Re-derived numbers

All match the draft's outputs to the printed precision, except the T_p levels, which the draft
had rounded wrongly (paired T_p differences matched). Means over seeds of per-seed means over
200–1000 Myr:

| set | continent ≥ 10⁻¹⁶ (%) | Σ A·ε̇ (km²/yr) | rigid front marks (%) | flooded (%) | > 50 km (%) | T_p (°C) | speed (cm/yr) | collisions (10³ km) | conv. at boundary (cm/yr) |
|---|---|---|---|---|---|---|---|---|---|
| s6-off | 25.95 | 0.483 | 12.6 | 19.7 | 13.6 | 1588 | 2.99 | 28.6 | 0.94 |
| s6-series | 27.56 | 0.509 | 11.4 | 21.9 | 12.8 | 1587 | 2.97 | 30.3 | 0.88 |
| s6-share | 29.63 | 0.539 | 11.0 | 21.8 | 16.0 | 1587 | 3.01 | 32.7 | 0.74 |
| s5-off | 45.76 | 0.848 | 8.5 | 17.6 | 21.9 | 1586 | 2.85 | 51.1 | 0.43 |
| s5-series | 37.05 | 0.713 | 8.8 | 24.9 | 14.4 | 1587 | 2.79 | 40.6 | 0.54 |
| s5-share | 42.87 | 0.843 | 15.2 | 20.6 | 20.5 | 1587 | 2.91 | 55.2 | 0.34 |
| s4-off | 51.66 | 1.052 | 5.9 | 22.3 | 10.1 | 1582 | 2.67 | 62.5 | 0.15 |
| s4-series | 55.10 | 1.096 | 7.9 | 25.0 | 12.1 | 1585 | 2.64 | 61.9 | 0.11 |
| s4-share | 34.01 | 0.703 | 22.7 | 35.4 | 5.9 | 1585 | 2.65 | 45.9 | 0.34 |
| new-s6-off | 25.64 | 0.573 | 14.9 | 55.5 | 2.8 | 1571 | 2.80 | 40.8 | 0.74 |
| new-s6-series | 27.26 | 0.623 | 12.7 | 52.5 | 2.7 | 1571 | 2.91 | 42.6 | 0.67 |
| new-s5-off | 33.28 | 0.733 | 11.0 | 52.2 | 3.5 | 1573 | 2.93 | 47.6 | 0.56 |
| new-s5-series | 31.96 | 0.716 | 12.6 | 53.0 | 3.8 | 1571 | 2.94 | 45.2 | 0.59 |

(The log prints the mean plate speed to one decimal per snapshot, so the speed means carry
little precision.)

Paired continent ≥ 10⁻¹⁶ (variant − off), exact sign-flip p, Holm within each family:

| | s6 (n 16) | s5 (n 8) | s4 (n 8) | Holm s6 / s5 / s4 |
|---|---|---|---|---|
| series (ratcheting) | +1.6 ± 3.0, p 0.62 | −8.7 ± 5.1, p 0.15 | +3.4 ± 6.1, p 0.61 | 1 / 0.45 / 1 |
| share | +3.7 ± 2.5, p 0.16 | −2.9 ± 5.3, p 0.61 | −17.7 ± 8.4, p 0.094 | 0.32 / 0.61 / 0.28 |

## Verdicts

- (a) Series changes nothing measurable: true within ±12 points at s4/s5, old and new main, but
  guaranteed by the ratchet; not a test of the rule as designed → fix and re-run (done, §3 of
  the results).
- (b) Share closes the spread through rigid fronts: spread and mechanism confirmed; the area
  change itself is not significant; flooding +13 at s4 is a likely side effect.
- (c) The remaining resolution dependence is not the marks: confirmed and sharpened (collision
  length, i.e. slow consumption of coarse contacts).
