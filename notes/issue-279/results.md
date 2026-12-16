# #279: basal drag from the dry residue and the asthenosphere — results

Plan: [plan.md](plan.md) (with the review folded in, §5), review: [review-plan.md](review-plan.md),
independent evaluation of these results: [evaluation.md](evaluation.md). Raw outputs:
[analyse-evolving.txt](analyse-evolving.txt), [sweep.txt](sweep.txt),
[stability.txt](stability.txt) ([stability.py](stability.py)); scripts of #275
([analyse.py](../issue-208/step2/analyse.py), [sweep.py](../issue-208/step2/sweep.py)). Earth-like
planet, not Earth; grid effects (~110 km cells) accepted.

## Answer

1. **The physically derived drag is classical.** The drag of the column under the plate (Couette
   layers in series, `c ∝ 1/∫ dz/η(T, P, water)`) follows the asthenosphere's Arrhenius almost
   fully: ×0.29 at 1450 °C, ×0.098 at 1550 °C, ×0.061 at 1600 °C (the classical bracket: 0.275 /
   0.087 / 0.054). The dehydrated residue is Korenaga's mechanism and it is in, but it only trims
   the top of a shear zone that is already spread over ~130–300 km depth; it offsets ~15% of the
   softening (5–60% over the plausible column base and activation volume). Water weakening of the
   residue (W = 10–500) makes no difference once the residue is ~10× stiffer.
2. **With it the model turns classical**: fixed-mantle exponent n(Q) = 1.5 (90% 1.2–1.8) against
   −0.2 for main; in the evolving runs the mantle is 64 K cooler at 1000 Myr, the sea floor 34 Myr
   younger, the plates 3.4 cm/yr faster, the oceanic heat loss +13 TW (all Holm < 0.001, n = 14).
3. **It does not keep plate motion bounded.** 14 of 16 evolving seeds and all 8 fixed-1600 °C
   seeds crossed the stability thresholds fixed before the runs (7 of the 16 evolving seeds by a
   hang or the speed limits, the other 7 by the sheet-deformation limit only); 2 evolving seeds,
   2 of 8 fixed-1600 °C seeds and 2 of 4 seeds at E = 480 kJ/mol hung, and one panicked on a NaN. The
   cause is the deforming sheet under a weak drag, not the drag's derivation: the classical
   bracket does the same, and the same seed is stable with the sheet off or with a 10× higher
   floor on the sheet's viscosity.
4. **Only the open levers make it neutral**: an effective activation energy of 140 kJ/mol
   (dislocation creep linearised at a fixed strain rate) gives n(Q) = 0.42, a hot mantle 3× drier
   than today's gives 0.47; both stable at 1550 °C. Per area of sea floor the central derived drag
   gives n = 1.05 (0.80…1.31), which straddles 1: part of the extra loss is the ocean growing as
   continents shrink. Neither is a central value, and the water
   content has no budget in the model (#235).

**Recommendation:** keep `drag_derived` off (the merged code changes nothing by default) and keep
#275's fixed drag as the bracket until the sheet is stable under a weak drag (follow-up issue).
Switching the derived drag on today would make the model classical and unstable.

## The drag law (unit tests, [drag.py](drag.py))

| drag(T_p) / today | 1450 °C | 1550 °C | 1600 °C | 1650 °C |
|---|---|---|---|---|
| **derived (central: E 300 kJ/mol, V* 5 cm³/mol, W 100, water 1)** | 0.287 | **0.098** | 0.061 | 0.039 |
| classical bracket (`drag_viscosity=1`) | 0.275 | 0.087 | 0.054 | 0.031 |
| #275 default bracket | 1 | 1 | 1 | 1 |
| E = 140 kJ/mol (drag only) | 0.56 | 0.36 | | 0.25 |
| asthenosphere water 0.3 | | 0.32 | | |
| E = 480 kJ/mol (drag only) | 0.14 | 0.025 | | 0.006 |

Area-mean over the present-day age distribution; old sea floor drags ~1.8× more than young
(5 vs 100 Myr at 1350 °C) because its thicker cold lid pushes the shear deeper; not used per
cell (it would change the 1350 °C calibration).

## Fixed-mantle sweep (4 seeds × 300 Myr, means 200–300 Myr)

| arm | 1450 °C loss / age / speed / cont. | 1550 °C loss / age / speed / cont. | n(Q) (90%) | direction |
|---|---|---|---|---|
| base (main) | 41.1 / 69.2 / 3.67 / 31.4% | 40.1 / 75.4 / 3.06 / 31.3% | −0.20 (−0.39…0.00) | Korenaga-lean |
| **derived** | 45.1 / 59.0 / 4.93 / 27.8% | 51.0 / 53.5 / 5.26 / 25.2% | **1.51 (1.22…1.78)** | **classical** |
| classical bracket | – | 68.7 / 47.4 / 14.3 / 21.6% | 3.15 (1.26…5.89) | classical (seed 3 ran away) |
| E = 140 kJ/mol | – | 43.7 / 62.3 / 3.53 / 30.7% | 0.42 (0.26…0.58) | neutral |
| water 0.3 | – | 44.1 / 69.8 / 3.85 / 29.2% | 0.47 (0.28…0.66) | neutral |

1350 °C (loss 41.3 TW, age 59.4 Myr, speed 3.92 cm/yr) is shared: with the drag at today's
mantle exactly 1, the derived, classical and E = 140 arms are identical to main there (state
hashes checked for the derived arm, seed 0). The water-0.3 arm is not: its drag is normalised to
today's water, so at 1350 °C it would be ×3.25. Its n(Q) is a "wet today, 3× drier hot past"
scenario. n(Q per ocean area) is 1.05 (0.80…1.31) for the derived arm. The classical arm's
n(Q) is contaminated by its unstable seeds.

## Evolving runs (16 seeds × 1000 Myr, means 200–1000 Myr; derived n = 14)

| | base (main b4b1c64) | **derived** | Δ (p) |
|---|---|---|---|
| T_p at 1000 Myr (°C) | 1594 | **1531** | −64 (Holm < 0.001) |
| oceanic loss at T_ref (TW) | 32.7 | 45.5 | +13.0 (Holm < 0.001) |
| sea-floor age (Myr) | 92 | **59** | −34 (Holm < 0.001) |
| mean speed (cm/yr) | 2.9 | **6.3** | +3.4 (Holm < 0.001) |
| continental area (%) | 29.0 | 22.5 | −6.7 (p 0.0005) |
| felsic crust (10⁹ Gt) | 16.0 | 13.9 | −2.2 (p 0.004) |
| collision stacking (Gt/yr) | 31 | 275 | ×9 |
| eclogite foundering (Gt/yr) | 6.6 | 22.6 | ×3.4 |
| sheet deformation rms (cm/yr) | 0.78 | 7.7 | ×10 |
| unconverged deformation solves per run (final total) | 0 | 1–16 (median 7) | |
| bending share of the resisting power (%) | 72 | 89 | +17 |
| net rotation (cm/yr) | 0.46 | 1.25 | +0.79 |
| plates / largest plate | 23.9 / 58% | 22.7 / 55% | n.s. |
| continents at 1000 Myr: flooded / median thickness | 11% / 46 km | 5% / 51 km | |

The derived arm's continental metrics come from runs with repeated sheet runaways (below): the
loss of continents and the ×9 stacking are largely the instability's, so they say little about
the drag itself. The thermal metrics (T_p, age, loss) agree in sign and size with the sweep.

## Stability

Thresholds fixed before the runs (plan §5): a seed is unstable if it fails, or any snapshot has a
mean speed > 20 cm/yr, a plate RMS speed > 25 cm/yr or a deformation rms > 10 cm/yr, even if it
recovers. Snapshots are every 50 Myr, so short episodes between them are missed (the numbers are
lower bounds).

| arm | unstable | failed / hung | worst snapshot (mean / deformation rms, cm/yr) |
|---|---|---|---|
| base, 16 × 1000 Myr | **0 / 16** | 0 | 3.4 / 1.3 |
| derived, 16 × 1000 Myr | **14 / 16** | 2 hung (seeds 0, 6) | 51 / 199 |
| derived, fixed 1600 °C, 8 × 500 Myr | **8 / 8** (6 finished) | 2 hung (seeds 4, 7) | 104 / 341 |
| derived, fixed 1450 / 1550 °C, 4 × 300 Myr | 0 / 4, 0 / 4 | 0 | 7.4 / 7.3 |
| E = 480 kJ/mol, 1550 °C | 4 / 4 | 1 NaN panic, 2 hung | 140 / 245 |
| E = 140 kJ/mol / water 0.3, 1550 °C | 0 / 4, 0 / 4 | 0 | 4.6 / 3.5 |
| classical bracket, 1550 °C | 2 / 4 | 0 | 105 / 281 |

The runaways are episodic: the sheet's deformation grows over 10–50 Myr, spikes (seed 3 of the
classical bracket at 1550 °C: rms 1612 cm/yr, plate RMS 475 cm/yr at 180 Myr), often recovers
and recurs. The order of instability follows the drag at the run's temperature: E 140 and water
0.3 (drag ~0.3) are stable, the derived drag at 1450–1550 °C marginal, at 1600 °C and with E 480
(drag ≤ 0.06) always unstable.

**Ablations** (classical bracket, seed 3, fixed 1550 °C, 300 Myr, snapshots every 5 Myr):

| variant | worst plate RMS / deformation rms (cm/yr) | verdict |
|---|---|---|
| reproduction | 475 / 1612 (two episodes) | runaway |
| `sheet.enabled=0` (rigid plates) | 4.9 / – | stable |
| `sheet.min_viscosity=1e28` (10× floor) | 5.5 / 2.2 | stable |
| boundary shear and collision couplings scaled with the drag (patched) | 12.8 / 10.5 | marginal, no blow-up |
| `--dt 0.25` | 27.8 / 34.3 (one episode) | milder, but not removed |

So the instability is in the thin viscous sheet (#70) when the drag is weak: its deformation
length `√(η_min/c)` grows from ~1100 km to ~4000 km at the sheet's viscosity floor (1e27 Pa s m),
so weak zones deform at plate scale and the weakening feedbacks of the sheet (power-law softening
up to ×5, stretching heats and weakens continental lithosphere) are no longer held by the drag.
The lagged boundary coupling (unscaled `basal_drag`, review B1) contributes but is not the sole
cause; the quarter time step's much milder episode points to a partly numerical (explicit,
lagged) instability rather than a purely physical one. One seed per ablation: indicative only.
The higher floor stops the runaway but piles up unconverged solves, so it is not a free fix.
An open check: with the sheet off the classical bracket ran at only 3.3–4.0 cm/yr at 1550 °C
(base with the sheet: 3.1), so part of the "classical" speed-up may run through the sheet; a
base run without the sheet would separate the two.
The sheet's floor and `rigid_viscosity` were set against today's drag (`sheet.rs`: "with basal
drag of ~10¹⁵ …"). Raising the floor would be tuning; the physical question is what limits the
deformation of weak lithosphere when the asthenosphere is weak. Follow-up issue.

**Hangs and the NaN.** The two hung derived seeds (no log output after t ≈ 242 and 383 Myr for
29–35 h at 100% CPU), the two fixed-1600 °C seeds that hit the 6 h runner limit three times each,
and the hung E = 480 seeds are most likely livelocks of the runaway, not solver loops on NaN: two
loop counts grow with the velocities without bound, the tectonic substeps
(`(max_angle / max_substep_angle).ceil()` in `Simulation::begin_step`, ∝ the fastest plate) and
the transport sub-cycles (`(largest / 0.5).ceil()` in `transport_crust`, ∝ the deformation
velocity). At 10³–10⁶ cm/yr each step takes 10³–10⁶ substeps or cycles; an infinite velocity
saturates the count. E = 480 seed 1's last climate line (mean −827 °C) shows the state was already
broken. The NaN panic (`min > max, or either was NaN` in a clamp, E = 480 seed 0 at ~137 Myr) is
the same as the classical bracket's seed 5 in #275. Not reproduced (the episodes need hours to
reach); a guard (fail fast on non-finite or absurd velocities) belongs to the follow-up.

## The plume traction variant (rejected)

The issue asked for the mantle flow's traction and speed to be consistent. The slab return flow
is kinematic (mass balance of the subduction rate), so traction ∝ c is consistent for it. For the
plumes, a first version sped their flow up by 1/drag so their traction stayed today's
(`lithosphere.plume_traction`). It made the plates ride the 16× faster plume flow almost
unresisted (seed 7 at 1600 °C: 28 cm/yr within 5 Myr, 23–28 cm/yr thereafter, against 4.7–5.2
without; the first set of runs with it: 11 of 13 evolving seeds and 8 of 8 fixed-1600 °C seeds
unstable, `agent-scratch/runs/pt/`). The plumes' prescribed flux is a kinematic flow too, so its
speed is not ∝ 1/η; the switch is off by default and kept for the record. A hotter mantle's more
vigorous plumes are a plume-model question.

## Runs

`agent-scratch/runs/` in the worktree: `base` (main b4b1c64), `derived`, `fixed1600-derived`,
`sweep-{base,derived}-{1350,1450,1550}`, `sweep-{classical,e140,e480,water03}-1550` (from
c68655c), `pt/` (with plume traction, 4fda8d6), ablations in `agent-scratch/dbg/`.
