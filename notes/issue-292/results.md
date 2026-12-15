# #292: results

Plan: [plan.md](plan.md) (review: [review-plan.md](review-plan.md)). Independent evaluation of
these results: [evaluation.md](evaluation.md). Scripts: [fixes.py](fixes.py) (#230's, extended),
[spread.py](spread.py).

## What changed

Two parameters (both `--set`):

| parameter | default | meaning |
|---|---|---|
| `thrust_belt_width` | 100 km | width W of the thrust belt built from the lower plate's leading edge, and of a suture zone on either side; the share of a contact cell it covers is f = min(1, W / spacing); 0 = whole cells (main) |
| `thrust_belt_series` | on | how the reworked strip becomes the cell's deficit: **series** = the deficit whose sheet viscosity is the harmonic mean of strip and rest (they strain in series when the belt is shortened across or sheared along); **off = share** = the deficit f itself (Sebastian's proposal) |

The lower-plate fronts (`mark_lower_plate_fronts`) and the sutures (`mark_suture`, also terrane
accretion) set the deficit to `max(orogenic, D)` instead of 1 (idempotent: the mark repeats every
step); sutures keep their orogeny time stamp. D = 1 when f = 1, so W = 0 (and any W ≥ spacing)
reproduces main bit for bit: the state hash of `thrust_belt_width=0` equals main's at 0/50/100
Myr at 4 and 6 subdivisions (old main 7a978ec), and at 6 subdivisions on the new main a0b75ef
(#287 merged).

Mesh spacing (logged now at the start): 120.3 / 240.6 / 481.1 km at 6 / 5 / 4 subdivisions, so
f = 0.83 / 0.42 / 0.21, and the series deficit 0.99 / 0.95 / 0.90 (a strip in an unreworked
cell; a larger deficit of the cell is kept).

W = 100 km: the Main Himalayan Thrust flat from the frontal thrust to the mid-crustal ramp,
~100 km in Nepal (Cattin & Avouac 2000; Avouac 2003), the locked width (~100 km, Ader et al.
2012), about the map width of the Sub- and Lesser Himalaya (10–25 + 60–80 km; Upreti 1999;
Hodges 2000). See plan §2.1 for the caveats (thin-skinned belts; the deficit at the front is a
proxy).

## Why two rules

In the sheet, continental lithosphere of normal thickness is rigid (≥ 10²⁸ Pa·s·m) for a
deficit ≤ 0.58 and on the viscosity floor for ≥ 0.82 (viscosity ∝ (0.5·(1 − 0.75·orogenic))⁶).
With the share rule, an active front cell without other weakening turns rigid at 5 and 4
subdivisions (f = 0.42, 0.21). Physically, a 100 km weak belt in a 480 km cell, shortened across
it, deforms in series with the rest: the cell's viscosity is about that of the belt divided by f
(a few 10²⁷), so the cell still deforms. Main's full mark is close to that; the share rule is not.
The series rule is that homogenisation in the sheet's own law. Both were run.

## Runs

Barren default start, 1000 Myr, snapshots every 100 Myr with the cell dump; per-seed means over
200–1000 Myr, then means over seeds; paired differences ± standard error, "n/N" seeds moving the
same way, p = exact two-sided sign-flip permutation test. All 136 runs exited normally.

- Old main (7a978ec) + the change + a log-only diagnostic (commit 3168f04; state unchanged,
  checked): 16 seeds at 6 subdivisions, 8 at 5 and 4; off / series / share.
- New main (a0b75ef, #287 trench suction) merged (commit 1d27fdd): 8 seeds at 6 and 5
  subdivisions, off / series (ratcheting).
- After the evaluation, the fixed series rule (commit a583a71): 8 seeds at 6, 5 and 4
  subdivisions, plus off at 4.

## 1. Old main: off, series, share

**The series columns of §1 and §2 are superseded:** the independent evaluation found that the
series rule as first coded ratcheted to ~1 at the fronts (it re-counted the strip at every step,
[evaluation.md](evaluation.md) finding 1), so those runs tested a near-copy of off. The fixed rule
is measured in §3. The share and off columns are unaffected.

| metric | s6 off | series | share | s5 off | series | share | s4 off | series | share |
|---|---|---|---|---|---|---|---|---|---|
| continental crust ≥ 10⁻¹⁶ s⁻¹ (%) | 25.9 | 27.6 | 29.6 | 45.8 | 37.1 | 42.9 | 51.7 | 55.1 | 34.0 |
| worst snapshot per seed (%) | 42.7 | 43.0 | 46.1 | 68.3 | 52.1 | 62.3 | 67.1 | 71.7 | 51.0 |
| surface ≥ 10⁻¹⁶ (%) | 7.7 | 8.1 | 8.6 | 11.4 | 10.0 | 11.3 | 14.8 | 14.9 | 10.7 |
| Σ A·ε̇ of the continental crust (km²/yr) | 0.48 | 0.51 | 0.54 | 0.85 | 0.71 | 0.84 | 1.05 | 1.10 | 0.70 |
| front-ring marks on rigid samples (%) | 12.6 | 11.4 | 11.0 | 8.5 | 8.8 | 15.2 | 5.9 | 8.0 | 22.7 |
| front-ring marks on samples ≥ 10⁻¹⁶ (%) | 88.7 | 89.8 | 89.2 | 89.1 | 88.1 | 79.1 | 86.9 | 85.9 | 68.4 |
| collisions: convergence at the boundary (cm/yr) | 0.94 | 0.88 | 0.74 | 0.43 | 0.54 | 0.34 | 0.15 | 0.11 | 0.34 |
| collision length (10³ km) | 28.6 | 30.3 | 32.7 | 51.1 | 40.6 | 55.2 | 62.5 | 61.9 | 45.9 |
| deficit from fronts (% of surface per 100 Myr) | 2.36 | 2.35 | 1.91 | 3.61 | 2.59 | 0.89 | 4.78 | 3.90 | 0.36 |
| deficit from sutures | 0.14 | 0.15 | 0.09 | 0.22 | 0.21 | 0.04 | 0.24 | 0.17 | 0.02 |
| deficit from the collision band | 1.41 | 1.50 | 1.76 | 2.49 | 2.11 | 3.15 | 3.38 | 3.59 | 3.14 |
| deforming continent with deficit ≥ 0.59 (%) | 39.5 | 39.8 | 40.6 | 58.9 | 53.4 | 51.2 | 72.6 | 69.2 | 51.6 |
| T_p (°C) | 1588 | 1587 | 1587 | 1586 | 1587 | 1587 | 1582 | 1585 | 1585 |
| continental area (%) | 29.1 | 29.7 | 29.4 | 26.5 | 28.4 | 27.9 | 27.2 | 26.6 | 28.9 |
| flooded continental crust (%) | 19.7 | 21.9 | 21.8 | 17.6 | 24.9 | 20.6 | 22.3 | 25.0 | 35.4 |
| crust > 50 km (%) | 13.6 | 12.8 | 16.0 | 21.9 | 14.4 | 20.5 | 10.1 | 12.1 | 5.9 |
| mean plate speed (cm/yr) | 2.99 | 2.97 | 3.01 | 2.85 | 2.79 | 2.91 | 2.67 | 2.64 | 2.65 |

Paired differences against off:

| | s6 series | s5 series | s4 series | s6 share | s5 share | s4 share |
|---|---|---|---|---|---|---|
| **continental crust ≥ 10⁻¹⁶** | +1.6 ± 3.0 (p 0.62) | −8.7 ± 5.1 (p 0.15) | +3.4 ± 6.1 (p 0.61) | +3.7 ± 2.5 (p 0.16) | −2.9 ± 5.3 (p 0.61) | −17.7 ± 8.4 (5/8, p 0.094) |
| Σ A·ε̇ continental | +0.03 ± 0.04 | −0.14 ± 0.09 | +0.04 ± 0.10 | +0.06 ± 0.03 | −0.00 ± 0.09 | **−0.35 ± 0.15** (7/8, p 0.055) |
| front marks on rigid samples | −1.2 ± 1.2 | +0.4 ± 1.7 | +2.1 ± 1.5 | −1.6 ± 1.1 | **+6.8 ± 1.9 (8/8, p 0.008)** | **+16.8 ± 3.3 (8/8, p 0.008)** |
| convergence at the boundary | −0.06 ± 0.14 | +0.11 ± 0.13 | −0.04 ± 0.04 | −0.20 ± 0.12 | −0.09 ± 0.06 | **+0.19 ± 0.06 (8/8, p 0.008)** |
| surface ≥ 10⁻¹⁶ | +0.4 ± 0.7 | −1.4 ± 1.0 | +0.1 ± 1.2 | +0.9 ± 0.6 | −0.1 ± 1.1 | −4.1 ± 1.6 (7/8, p 0.039) |
| T_p (°C) | −1.2 ± 1.2 | +0.8 ± 1.4 | +2.4 ± 1.1 | −1.3 ± 1.4 | +0.2 ± 1.3 | +2.9 ± 1.4 |
| continental area | +0.6 ± 0.7 | +1.9 ± 1.0 | −0.6 ± 1.5 | +0.3 ± 0.5 | +1.4 ± 0.8 | +1.8 ± 1.8 |
| flooded continental crust | +2.2 ± 1.9 | +7.3 ± 4.6 | +2.8 ± 4.4 | +2.2 ± 2.4 | +3.0 ± 2.4 | **+13.2 ± 5.8** (7/8, p 0.063) |
| crust > 50 km | −0.8 ± 3.1 | −7.5 ± 4.5 | +2.0 ± 1.8 | +2.3 ± 2.0 | −1.4 ± 3.7 | −4.1 ± 2.6 |
| mean plate speed | −0.02 ± 0.05 | −0.06 ± 0.09 | −0.03 ± 0.10 | +0.02 ± 0.03 | +0.06 ± 0.08 | −0.02 ± 0.08 |

**Share rule:** at s4 the deforming continent falls by 18 points (5/8 seeds, p 0.094, Holm over
the share family 0.28: suggestive, not significant) and the s4 − s6 spread closes (−21 points,
interval excluding 0), through the mechanism the review predicted: front-ring marks on rigid samples rise from 6 to
23 % (8/8), the strain-weighted deformation of the continent falls by a third, and more of the
collisions' convergence is taken up at the boundary instead of inside the plates (+0.19 cm/yr,
8/8), and the collisions get shorter (−27 %, 6/8). About two thirds of the s4 drop is the shorter
collision length, one third less deformation per km of collision (evaluation finding 3). At s5 the front cells stiffen too (+7 points rigid, 8/8) without a significant change in
area. Side effect beyond the pre-stated limit at one resolution: flooded continental crust +13
points at s4 (limit ± 5; +3 at s5, +2 at s6, so by the rule "two resolutions" it is reported as a
side effect, not counted as real). The deficit-based secondaries (deficit ≥ 0.59) fall by
construction under the share rule.

**Resolution spread** (continental crust ≥ 10⁻¹⁶, s4 − s6; change against off with a bootstrap
95 % interval):

| | off | series | share |
|---|---|---|---|
| s4 − s6 | 25.7 | 27.5 (+1.8 [−10.6, +14.7]) | 4.4 (**−21.3 [−37.4, −5.7]**) |
| s5 − s6 | 19.8 | 9.5 (−10.3 [−21.7, 0.0]) | 13.2 (−6.6 [−17.0, +4.5]) |

## 2. New main (#287 merged), 8 seeds, ratcheting series rule (superseded by §3)

| metric | s6 off (= new main) | s6 series | difference | s5 off | s5 series | difference |
|---|---|---|---|---|---|---|
| continental crust ≥ 10⁻¹⁶ (%) | 25.6 | 27.3 | +1.6 ± 4.3 (p 0.72) | 33.3 | 32.0 | −1.3 ± 3.5 (p 0.77) |
| surface ≥ 10⁻¹⁶ (%) | 9.4 | 10.1 | +0.7 ± 1.5 | 12.2 | 11.6 | −0.7 ± 1.1 |
| Σ A·ε̇ continental (km²/yr) | 0.57 | 0.62 | +0.05 ± 0.09 | 0.73 | 0.72 | −0.02 ± 0.09 |
| deforming continent with deficit ≥ 0.59 (%) | 57.0 | 59.3 | +2.3 ± 2.5 | 63.4 | 62.9 | −0.6 ± 3.1 |
| T_p (°C) | 1572 | 1571 | −0.6 ± 1.0 | 1573 | 1572 | −1.3 ± 1.0 |
| continental area (%) | 33.6 | 33.4 | −0.2 ± 0.4 | 32.5 | 33.1 | +0.6 ± 0.5 |
| flooded continental crust (%) | 55.5 | 52.5 | −3.1 ± 3.6 | 52.2 | 53.0 | +0.8 ± 2.7 |
| crust > 50 km (%) | 2.8 | 2.7 | −0.1 ± 0.7 | 3.5 | 3.8 | +0.3 ± 1.0 |
| mean plate speed (cm/yr) | 2.80 | 2.91 | +0.11 ± 0.06 | 2.93 | 2.93 | +0.01 ± 0.04 |
| RMS of plates > 1 % (cm/yr) | 3.42 | 3.60 | +0.18 ± 0.07 (7/8, p 0.047) | 3.47 | 3.50 | +0.03 ± 0.05 |

Note: on the new main the s5 − s6 spread is
already smaller (33 vs 26 %, against 46 vs 26 % on the old main), and the continents are thin and
half flooded (#287's effect, not this change's).

## 3. The fixed series rule on the new main (8 seeds, commit a583a71)

Off at 4 subdivisions was run on the same commit (off is unchanged by the fix: W = 0 gives the
full mark); off at 6 and 5 is §2's (identical code path, state hash of off = new main).

| metric | s6 off | s6 series | difference | s5 off | s5 series | difference | s4 off | s4 series | difference |
|---|---|---|---|---|---|---|---|---|---|
| **continental crust ≥ 10⁻¹⁶ (%)** | 25.6 | 25.7 | +0.0 ± 3.7 (p 0.98) | 33.3 | 29.7 | −3.6 ± 3.2 (p 0.33) | 43.7 | 45.4 | +1.8 ± 6.4 (p 0.80) |
| worst snapshot per seed (%) | 36.6 | 39.4 | +2.8 | 44.8 | 42.3 | −2.4 | 60.9 | 65.8 | +4.9 |
| surface ≥ 10⁻¹⁶ (%) | 9.4 | 9.5 | +0.1 ± 1.3 | 12.2 | 10.7 | −1.6 ± 1.1 | 16.1 | 16.2 | +0.0 ± 2.1 |
| Σ A·ε̇ continental (km²/yr) | 0.57 | 0.59 | +0.01 ± 0.08 | 0.73 | 0.66 | −0.07 ± 0.08 | 0.95 | 0.98 | +0.03 ± 0.14 |
| collision length (10³ km) | 40.8 | 42.9 | +2.0 ± 5.8 | 47.6 | 41.2 | −6.4 ± 5.1 | 60.9 | 61.5 | +0.6 ± 8.4 |
| T_p (°C) | 1571.3 | 1570.9 | −0.3 ± 0.6 | 1572.6 | 1571.3 | −1.3 ± 0.8 | 1573.2 | 1574.1 | +0.9 ± 2.3 |
| continental area (%) | 33.6 | 33.4 | −0.2 ± 0.6 | 32.5 | 32.7 | +0.2 ± 0.5 | 31.0 | 31.1 | +0.1 ± 0.8 |
| flooded continental crust (%) | 55.5 | 53.3 | −2.3 ± 3.1 | 52.2 | 52.3 | +0.1 ± 2.2 | 53.7 | 51.3 | −2.4 ± 5.5 |
| crust > 50 km (%) | 2.8 | 3.4 | +0.5 ± 0.6 | 3.5 | 4.6 | +1.1 ± 1.3 | 3.9 | 4.8 | +0.9 ± 0.9 |
| mean plate speed (cm/yr) | 2.80 | 2.91 | +0.11 ± 0.10 | 2.93 | 2.98 | +0.05 ± 0.04 | 2.85 | 2.88 | +0.03 ± 0.13 |
| RMS of plates > 1 % (cm/yr) | 3.42 | 3.48 | +0.07 ± 0.07 | 3.47 | 3.58 | +0.11 ± 0.10 | 3.42 | 3.32 | −0.10 ± 0.12 |

**Primaries** (Holm over the three): none significant (p 0.98 / 0.33 / 0.80). No stability limit
is touched. With 8 seeds, which decorrelate within ~200 Myr, the detectable effect at s5/s4 is
about ±12 points of the deforming continent, so this is "no detectable effect", not proof of none.
All 32 runs exited normally. The s4 − s6 spread is 18.1 (off) and 19.7 (series) points; s5 − s6
7.7 and 4.0.

## 4. What sets the remaining resolution dependence

Not the deficit marks. With the marks as on main, the deforming continent follows the **collision
length** almost one to one: per 10⁴ km of collision it is 9.1 / 9.0 / 8.3 % at 6 / 5 / 4
subdivisions, while the collision length itself is 29 / 51 / 63 thousand km (old main), and
across seeds within a resolution the two correlate at r = 0.92–0.96 with an intercept near 0
(evaluation finding 2). The strain-weighted deformation Σ A·ε̇ tracks it the same way (1.7 km²/yr
per 10⁵ km at every resolution), so it is not resolution-robust either. The convergence taken up
at the boundary collapses on coarse grids (0.94 / 0.43 / 0.15 cm/yr), while that of the plates'
rotations falls less: a contact needs much longer to consume a 480 km cell, so collisions persist
and their convergence goes into the sheet. That is a coarse-grid effect of boundary consumption
(#64). The collision band's whole-ring width (taper depth ≈ 360 / 480 / 720 km, plan §4) is a
second, smaller grid term. On the new main (#287) the spread is smaller (s4 − s6 18 points against
26 on the old main).

## 5. Conclusions

- The front and suture marks now have a physical width (W = 100 km) independent of the grid. With
  the series rule (default, fixed) there is no detectable change at 6, 5 or 4 subdivisions on the
  new main: main's full mark was already close to what a 100 km belt inside a larger cell means
  for the sheet (0.90–0.99 instead of 1).
- The share rule (as proposed in the issue) closes most of the s4 − s6 gap (old main), but by
  making the coarse fronts rigid, which shortens the collisions; that is not what a sub-cell belt
  does, and it floods more continental crust at s4. Not recommended as the default.
- The remaining resolution dependence comes from the grid itself: collisions on coarse grids last
  longer and are longer, because a contact consumes a large cell slowly; the collision band is
  whole rings wide. A possible follow-up issue: collision consumption and the band's ring geometry
  at coarse resolution.

Decision for Sebastian: keep the PR with the series rule (no behaviour change, the width made
explicit and physical), switch to the share rule, or close it unmerged.
