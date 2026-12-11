# #208 step 2, A–B–C: results

Plan: [plan-abc.md](plan-abc.md) (its "Changes after the review" is what was implemented).
Background: [korenaga-vs-model.md](korenaga-vs-model.md). Analysis: [analyse.py](analyse.py)
(evolving runs), [sweep.py](sweep.py) (fixed-mantle sweep, exponent with a seed-blocked
bootstrap). Code: e68fb66 (runs), f0ef652 (+ a doc link).

## Answer

**A, B and C are implemented as decided, and the model still goes the classical way for the
heat loss, but A has a side effect that rules it out as a default as it stands: it destroys the
continents.**

- **Fixed-mantle sweep (drag following the viscosity, the default): still classical.** n ≈ 3.2
  for the loss and 2.0 for the loss per oceanic area (step 2: 3.1 / 2.5 over the same
  1350–1550 °C); the sea floor is younger at 1550 than at 1350 °C (45 against 62 Myr).
- **Evolving runs: the mantle cools less than in step 2 (1468 °C at 1000 Myr; step 2 1424, base
  1513), but this is confounded by the lost continents** (evaluation M4): the sea floor is
  *older* than base's (75 against 61 Myr) and the heat flow per oceanic area is *lower* (129
  against 137 mW/m²); the extra loss (+9.6 TW against base) comes from ~1.4× more ocean area once
  the continents are gone, not from faster spreading. Neither "classical" nor "Korenaga" fits
  this run; it is a different planet. In the diagnostic the convergence at trenches falls with
  T_p (3.3 cm/yr at 1350 °C, 1.0 at 1550 °C).
- **Without the drag's viscosity, ABC is Korenaga-like.** `abc-nodrag`: the mantle *warms* for
  ~300 Myr (1550 → 1559 °C) and is at 1529 °C at 1000 Myr (base 1513, Holm p 0.03); the sea floor
  is 107 Myr old (base 61); the sweep's loss per oceanic area falls with T_p (n = −0.37, 90%
  −0.56…−0.16: Korenaga's sign), the loss itself is flat (n = 0.32).
- **The side effect: continental crust is consumed** in every ABC variant: 34% → **6–12%** of the
  surface (mean over 200–1000 Myr; base 34%, step 2 31%), **1.5–5.2% at 1000 Myr** in abc
  (4–7% in abc-nodrag), felsic crust 16.6 → **4.4–9.2** ×10⁹ Gt (mean; 1.3 at 1000 Myr in abc),
  land 1–5% at the end. It starts also at today's mantle (1350 °C sweep after 300 Myr:
  continental 35.5% step 2, 31.8% A and low, 28.1% central, 25.9% tl, 23.0% high: A starts it,
  C's larger bending makes it worse, B alone does nothing).
  The attribution sweeps put it on **A** (A only at 1550 °C: 10.8% continental after 300 Myr; B
  only: 31.7%; step 2: 30.4%). The crust budget shows how (1550 °C sweeps, 200–300 Myr): collision consumption 405 Gt/yr with A
  only against 173 with B only and 245 in step 2, and "additions lost" (stacked crust above the
  thickness cap, delaminated) 50 Gt/yr against 1–3. A's force pair
  transmits the slab's pull across every trench to the overriding plate, which is pushed into
  its other neighbours; continents are crushed and stacked beyond the cap. Over 100–300 Myr of abc against
  base: collision stacking 227–327 against 16–39 Gt/yr, eclogite foundering −25…−42 against
  −1…−3, continental denudation 26–29 against 5–10 Gt/yr (evaluation); abc-nodrag goes the same
  way mainly through sediment subduction and foundering. The bending in A is also no longer a
  resistance to the plates' motion over the mantle, so in a hot, soft mantle the whole
  lithosphere spins: net rotation ~12 cm/yr at 1550 °C (diagnostic), mean speeds of 10–16 cm/yr
  in the mantle frame, only ~3.7 cm/yr after removing the net rotation, and ~1–4 cm/yr of
  convergence. **The "mean speed" of the ABC runs with the drag on is mostly net rotation and is
  no evidence for either direction.**
- **The plates' deformation runs away with A** (evaluation M3): the sheet's deformation speed
  rms 18 cm/yr in abc (base 0.7, step 2 3.0), peaks of ~1000 cm/yr, ~4 unconverged sheet solves
  per snapshot (base 0); the same in A only at 1550 °C.
- **#272:** at 1350 °C the loss is unchanged by construction (41.6 against 41.5 TW).

So the honest answer for this rheology: B and C alone do not change the direction (B only: n =
2.7); A changes the plates' relative motion in Korenaga's direction but, formulated as a
rigid force pair between plates, it does so by moving the plates' resistance from the mantle to
their neighbours, with large side effects (continents, net rotation). Only with the drag not
following the viscosity (`drag_viscosity=0`, the Korenaga-leaning bracket of step 2) is the
result Korenaga-like.

## What changed (code)

All in `src/tectonics/lithosphere.rs`, `dynamics.rs`, `sheet.rs`, `weak_zones.rs`; switches
under `lithosphere.*`, defaults = A, B and C central:

| switch | default | old | what |
|---|---|---|---|
| `bending_convergence` | 1 | 0 | A: bending on the convergence `(v_p − v_q)·n`, a force pair on both plates (symmetric blocks); not scaled by the slab's length (review S6) |
| `bending_absolute` | 1 | 0 | B: `h = max(min(h_th, 100 km), z_dry + 50 km)`, `B = (h / 112 km)³`: 1 at 1350 °C for every slab age, 1.9 at 1450, 3.25 at 1550 |
| `bending_thermal_limit` | 0 | 0 | B's stricter reading: `h = min(h_th, max(100 km, z_wd))` |
| `bending_scale` | 2.1 | 1 | C: bending × S_b |
| `mantle_scale` | 0.75 | 1 | C: basal drag (and traction) and the mantle part of the slab resistance × S_m |
| `lid_continents` | 1 | 1 | 0: continental lithosphere keeps today's strength |
| `slab_mantle_convergence` | 0 | 0 | sensitivity (review S4): the mantle part also on the convergence |

The old switches reproduce step 2 bit for bit: state hashes of e8e0ec3 and the new code with
`bending_convergence=0 bending_absolute=0 bending_scale=1 mantle_scale=1` agree at 0, 10 and
20 Myr for the default evolving run and for a fixed 1350 °C run (seed 0). The log line
`lithosphere:` now also shows the mantle part, the bending (20/80 Myr) and the drag factor.

## The calibration at 1350 °C (C)

Fixed 1350 °C, 200 Myr, power diagnostic (temporary local build, not pushed); means of the
100–200 Myr samples; f = bending / (bending + basal drag + slab's mantle part) (review S1).
Reference `cold` = step 2's law in the same binary, 4 seeds.

| | S_m | S_b | f | speed (cm/yr) | convergence | sea-floor age* | loss (TW) | plates |
|---|---|---|---|---|---|---|---|---|
| step 2 (cold, 4 seeds) | 1 | 1 | 19% | 3.81 | 4.75 | 61.9 | 40.9 | 25.1 |
| A+B, no C (2 seeds) | 1 | 1 | 23% | 4.15 | 4.07 | 58.9 | 41.3 | 29.2 |
| **low 20%** (4) | 0.927 | 0.747 | 20% | 3.66 | 4.37 | 63.8 | 40.4 | 24.2 |
| **central 40%** (4) | 0.75 | 2.1 | 40% | 3.67 | 3.37 | 63.1 | 40.3 | 29.1 |
| **high ~58%** (4) | 0.45 | 5.5 | 58% | 3.73 | 2.09 | 75.6 | 36.8 | 29.0 |
| **thermal limit 40%** (4) | 0.6 | 4.0 | 39% | 4.16 | 3.73 | 66.3 | 39.8 | 23.6 |

*the log's mean ocean age, not the cell dumps' area mean.

- Low, central and thermal limit meet the tolerances fixed in the plan (speed, age, loss ±10%,
  plates ±20%; central: plates +16%).
- **60% cannot be reached with today's state kept.** Bending in A resists only the relative
  motion: more of it slows the convergence (2.1 against 4.75 cm/yr) and ages the sea floor
  (+22%), and taking resistance from the mantle instead speeds the plates over the mantle. The
  high bracket (58%) keeps the speed but is outside the age tolerance (+22%, loss −10%); it is
  run as the bracket with this caveat.
- Six calibration rounds (2–4 seeds each, ~40 runs, `agent-scratch/calib/`); the speed
  responds non-linearly (more bending → more net rotation).
- In the 4-seed × 300 Myr sweep at 1350 °C the central calibration gives loss 41.6 TW (step 2
  41.5), sea-floor age 61.9 Myr (56.3; cell-dump mean, +10%), speed 4.17 (4.01), plates 29.8
  (25.1, +19%), **continental area 30.1% (35.7%)**: A costs continental crust also today.

## The evolving runs (8 seeds × 1000 Myr; means over 200–1000 Myr)

All 48 new seed runs exited 0. Paired sign-flip tests, Holm over the four primary metrics.

| | base | step2 | nodrag | **abc** | **abc-nodrag** | abc-low | abc-high | abc-tl | abc-nolidc† |
|---|---|---|---|---|---|---|---|---|---|
| T_p at 1000 Myr (°C) | 1513 | 1424 | 1511 | **1468** | **1529** | 1459 | 1454 | 1453 | 1474 |
| T_p at 100 / 200 / 500 Myr | 1552 / 1551 / 1541 | 1544 / 1535 / 1496 | 1552 / 1550 / 1540 | 1549 / 1539 / 1509 | 1557 / 1559 / 1556 | | | | |
| oceanic loss (TW) | 45.0 | 59.6 | 44.9 | 54.5 | 44.9 | 55.2 | 57.5 | 54.7 | 54.2 |
| loss at T_ref (TW) | 39.5 | 54.3 | 39.5 | 48.9 | 39.1 | 49.7 | 51.9 | 49.5 | 48.4 |
| sea-floor age (Myr) | 61 | 32 | 58 | **75** | **107** | 62 | 68 | 71 | 74 |
| mean speed, mantle frame (cm/yr) | 4.0 | 7.0 | 4.0 | 10.0 | 3.9 | 11.1 | 10.5 | 11.7 | 10.4 |
| plates | 22 | 26 | 23 | 20 | 29 | 11 | 37 | 9 | 20 |
| continental (% of surface) | 34.2 | 30.5 | 34.9 | **6.4** | **12.3** | 7.2 | 8.9 | 7.3 | 6.6 |
| felsic crust (10⁹ Gt) | 16.6 | 14.6 | 16.6 | 4.4 | 9.2 | 5.6 | 4.9 | 5.4 | 4.6 |
| land (%) | 17.6 | 19.2 | 17.8 | 6.1 | 12.0 | 6.9 | 8.6 | 6.9 | 6.1 |
| new sea floor (Gt/yr) | 361 | 534 | 351 | 428 | 265 | 383 | 514 | 398 | 426 |

†one seed (5) of abc-nolidc lost its ocean for one step at 137 Myr (see "A bug found"); its
climate and carbon are invalid from there; the table includes it.

- **abc against base:** T_p −45 K, loss at T_ref +9.4 TW, age +14 Myr, speed +6.0 cm/yr, all
  Holm p 0.031 (every seed); continental −28 points, felsic −12 (p 0.008).
- **abc against step 2:** T_p **+44 K**, loss at T_ref −5.3 TW, age +43 Myr (all Holm 0.031):
  ABC moves the model towards Korenaga relative to step 2, but not past base.
- **abc-nodrag against base:** T_p **+16 K** (Holm 0.031), age +46 Myr (0.031), loss at T_ref
  and speed n.s.; continental −22 points. This is the only variant that leans Korenaga, and it
  loses its continents too. Against nodrag (step 2's law with the drag off): T_p +18 K, age +49 Myr (Holm 0.031 each).
- **The bracket:** low, central and high all cool the mantle about alike (1454–1468 °C); the share
  does not decide the direction. The thermal limit (abc-tl) also cools it (1453 °C) and leaves
  9 plates (the lithosphere coalesces when young slabs barely bend).
- **Lid strength off on continents (abc-nolidc):** without the failed seed 5, no measurable
  effect (7 seeds against abc: continental −0.3 points p 0.73, felsic p 0.92, T_p +7 K p 0.11) —
  A's loss of continents swamps it; the decision stays open but is not testable on top of A.

## Fixed-mantle sweep (4 seeds × 300 Myr, means 200–300 Myr; n by OLS, 90% seed bootstrap)

| | 1350 °C loss / age / speed / cont. | 1550 °C loss / age / speed / cont. | n(Q) | n(Q per ocean area) |
|---|---|---|---|---|
| step 2 | 41.5 / 56 / 4.0 / 36% | 63.7 / 32 / 7.7 / 30% | 3.09 (2.90…3.27) | 2.53 |
| off (no coupling) | 41.6 / 56 / 3.8 / 35% | 45.3 / 59 / 4.0 / 36% | 0.65 (0.30…1.04) | 0.68 |
| **abc** | 41.6 / 62 / 4.2 / 30% | 65.0 / 45 / 13.7 / 17% | **3.19 (2.90…3.52)** classical | 1.97 (1.55…2.43) |
| **abc-nodrag** | = abc | 43.5 / 85 / 3.6 / 23% | **0.32 (0.11…0.60)** neutral | **−0.37 (−0.56…−0.16) Korenaga** |
| abc-low | 41.0 / 62 / 4.3 / 33% | 64.7 / 41 / 13.8 / 14% | 3.30 | 1.50 |
| abc-high‡ | 39.4 / 74 / 3.9 / 25% | 69.5 / 40 / 12.7 / 19% | 4.17 | 3.54 |
| abc-tl | 40.4 / 65 / 4.6 / 29% | 61.0 / 49 / 15.8 / 11% | 2.97 | 1.36 |
| A+B (no C) | 40.9 / 55 / 4.4 / 33% | 56.0 / 53 / 10.8 / 14% | 2.23 | 0.46 |
| A only | = A+B | 62.1 / 48 / 13.1 / 11% | 2.96 | 0.91 |
| B only | = step 2 | 60.8 / 33 / 7.4 / 32% | 2.74 | 2.31 |
| mantle part on convergence (S4) | 42.2 / 60 / 4.5 / 27% | 62.9 / 48 / 12.2 / 15% | 2.86 | 1.83 |

(step 2 and off over 1350–1550 °C, as the new sweeps; n over 1350–1650 °C was 3.28 / 0.77.
‡ without seed 2 at 1350 °C, whose climate failed at ~250 Myr, inside the window.) With 4 seeds
the smallest exact sign-flip p is 0.125 and the seed bootstrap has 35 distinct resamples: the
intervals are too narrow and the sweep's direction calls are **descriptive only** (evaluation S4).

- β (`Nu ∝ Ra^β`) has the sign of n: positive (classical) for every variant with the drag's
  viscosity; for abc-nodrag the loss is flat and the loss per oceanic area falls (β < 0).
- The sea-floor age goes Korenaga's way only with the drag off (62 → 85 Myr); with it on, the
  age at 1550 °C is 40–49 Myr (step 2: 32), younger than at 1350.
- The S4 sensitivity (the mantle part also on the convergence) does not change the direction.

## The force budget (power diagnostic, 2 seeds × 200 Myr, samples 100–200 Myr)

| | step 2 1350 | **abc 1350** | step 2 1550 | **abc 1550** | step2-nodrag 1550 | **abc-nodrag 1550** | low 1550 | high 1550 | tl 1550 |
|---|---|---|---|---|---|---|---|---|---|
| bending share f | 17% | 42% | 79% | 47% | 40% | 54% | 63% | 34% | 53% |
| drag / slab mantle / bending (% of all resisting) | 54 / 24 / 16 | 33 / 21 / 39 | 13 / 3 / 59 | 39 / 8 / 42 | 51 / 2 / 35 | 41 / 1 / 49 | 24 / 6 / 52 | 52 / 8 / 31 | 24 / 7 / 35 |
| mean speed (mantle frame) | 3.9 | 3.5 | 6.2 | 10.0 | 4.1 | 3.2 | 11.2 | 10.7 | 16.0 |
| net rotation (equatorial, cm/yr) | – | 0.8 | – | **12.0** | – | 1.8 | 7.6 | 13.4 | 12.4 |
| subducting plate → trench | 3.9 | 3.3 | 4.0 | 2.5 | 3.8 | 1.9 | 5.5 | 1.5 | 11.2 |
| overriding plate advancing | 0.8 | −0.1 | 2.7 | −1.5 | 0.4 | −0.4 | −1.4 | −1.2 | −0.3 |
| **convergence at trenches** | 4.7 | 3.3 | 6.7 | **1.0** | 4.1 | **1.5** | 4.1 | 0.3 | 10.9 |
| resistance-weighted slab age (Myr) | 59 | 68 | 25 | 45 | 34 | 111 | 48 | 41 | 85 |

- A does what it should for the convergence: the overriding plates now retreat
  (−0.1…−1.5 cm/yr) instead of advancing (0.8 → 2.7), and the convergence falls from 3.3 to 1.0
  cm/yr between 1350 and 1550 °C for the central calibration (Korenaga's direction for U).
- But the plates move fast over the mantle: with the bending internal to the plate system,
  only the drag (×0.065 at 1550 °C with S_m) and the slab's mantle part hold the lithosphere
  against the mantle; the net rotation reaches ~12 cm/yr (~1.1°/Myr; Earth's estimates are
  ~0.1–0.4°/Myr depending on the reference frame).
- Large scatter between calibrations at 1550 °C (low: 4.1 cm/yr convergence, tl: 10.9): 2 seeds,
  a 100 Myr window, and plate reorganisations; read as indicative only.

## A bug found (triggered by the new runs)

Two of the ~100 new seed runs (abc-nolidc seed 5 at 137 Myr; sweep-abc-high-1350 seed 2) lost
the whole ocean for one step: the surface hydrology classified the ocean as a closed
depression ("sea-fed lakes … 1.58e9 km³ poured over sills", ocean volume 1.6e9 → 6e5 km³), the
climate failed (global temperature 4.9e6 °C at 200 Myr in abc-nolidc seed 5, 5.8e270 °C in
sweep-abc-high-1350 seed 2) and the carbon budget turned NaN. Both seeds are excluded from the
corrected numbers (‡; abc-nolidc with 7 seeds); the diagnostic run c1550oneside seed 1 failed
the same way. The tectonic state was normal (reproduced
locally with the same state hash; elevation −6.8…+4.7 km the step before). It is a fragility of
the lake/ocean detection, triggered by the new runs' topography (few continents, a ring of
high crust?); none of the 136 earlier seed runs hit it. Worth its own issue.

## Changes after the evaluation

An independent evaluation (fresh agent, diff and raw data, not these notes; it recomputed the
sweep and evolving tables from the logs, which agree) found the code correct (signs, torques,
symmetric positive semi-definite blocks, power k u², no double counting; old behaviour
reproduced, sweep-b-1350 = sweep-step2-1350 seed for seed) and these points, taken in:
- M1: the continents fall at 1350 °C too, and C's larger bending worsens it (Answer);
- M2: the mean speed with the drag on is mostly net rotation (Answer);
- M3: the failed seeds are excluded, and the sheet's runaway deformation is reported;
- M4: the evolving abc's cooling is confounded by the lost continents, not classical by itself;
- S2: the force on the overriding plate is a modelling choice (Caveats);
- S3: today's state is only marginally comparable after the recalibration (300 Myr sweep: age
  +10%, plates +19%, continental −16% and falling);
- S4: the 4-seed sweeps are descriptive.

Not done: the two extra unit tests of plan F1 (torque pair, equal rotations) beyond the
behavioural test `bending_resists_the_convergence_on_both_plates`.

## Caveats

- The power diagnostic and the calibration use 2–4 seeds and a 100–200 Myr window; the 1350 °C
  states are not fully stationary.
- A's force pair puts the whole bending reaction on the overriding plate (a trench welded to
  the upper plate). This is a modelling choice, not required by the physics: the dissipation
  depends on the convergence, but whether its reaction reaches the upper plate depends on the
  interplate coupling — the same reason the plan gave for not moving the mantle part. On Earth the force an upper plate can take across the megathrust is limited
  by the interface's strength (~10¹²–10¹³ N/m), and trenches migrate relative to upper plates
  (back-arc extension); neither is in the rigid-plate model. A one-sided variant (no reaction on
  q, a non-symmetric system) was tried as a diagnostic and is ill-posed (unbounded power); it is
  not reported.
- S6 (no slab-length factor for the bending) and A were not separated.
- Earth-like checks at 1350 °C hold for speed and loss; the sea-floor age (+10%) and plates
  (+19%) are at the tolerances in the 300 Myr sweep, and A costs ~6 points of continental area
  in 300 Myr even there. No A–C run is Earth-like over 1000 Myr (2–7% continents at the end).
- The grid: trenches are one ~110 km cell wide, and the force pair acts at the trench cell and
  its neighbour; the net rotation and the continent loss are not grid effects that a finer grid
  would remove.

## Decisions for Sebastian

1. **A as a default?** As implemented (the decision's "action and reaction"), it destroys the
   continents and spins the lithosphere in a hot mantle. Options: (a) keep the switch but default
   A off (`bending_convergence=0`), keeping B and C; (b) a follow-up that limits what the trench
   transmits to the upper plate (megathrust strength) — a new mechanism, its own issue; (c) accept.
2. **drag_viscosity**: with ABC it decides the direction: on → classical (T_p 1468 °C at 3.0 Ga);
   off → Korenaga-like (1529 °C, the sea floor 107 Myr old).
3. **The craton lid factor**: not testable on top of A (continents are consumed either way);
   without A it stays as in results.md (−15% felsic crust).
4. **#272** is untouched (1350 °C loss 41.6 TW), and the **#271** rule stands as in results.md.
5. The hydrology bug above: an issue?

## Runs

`agent-scratch/runs/{abc,abc-nodrag,abc-low,abc-high,abc-nolidc,abc-tl}` (8 × 1000 Myr) and
`sweep-{abc,abc-nodrag,abc-low,abc-high,abc-tl}-{1350,1450,1550}`,
`sweep-{a,b,ab,smc}-{1350,1550}` (4 × 300 Myr), all on GitHub runners from e68fb66, args as
step 2's (`--duration … --snapshot-interval 50 --cell-dump`, sweeps `--set thermal.evolve=0
--set thermal.start_temperature=T`); bracket args `mantle_scale/bending_scale` = 0.927/0.747
(low), 0.45/5.5 (high), `bending_thermal_limit=1` 0.6/4.0 (tl). Calibration and diagnostic:
`agent-scratch/calib/`, `agent-scratch/diagabc/` (local, temporary branch
`tmp/issue-208-abc-diag`, not pushed).
