# Issue #303: results of A + B + C in production form

2026-12-20. Follows [evaluation.md](evaluation.md) (diagnosis and prototypes, sections 5–7).
Sebastian's decisions of 2026-12-19: A + B + C in one PR, on by default if the 16-seed check
passes; the land effect seen in the prototype (−3.7 points at 300 Myr, 2.2 SE, 8 seeds) to be
confirmed or dismissed with 16 seeds; D is #311; E only if lag kicks survive A–C; plates are
never slowed down artificially.

## 1 What changed

| Switch (default now on) | What it does |
| --- | --- |
| A `sheet.attach_slivers` | A sample with fewer than three neighbours in its plate's mesh that is not part of a larger rigid block moves with the material next to it: a weak neighbour in the mesh (directly or through other such samples), else the sample shown at a neighbouring cell of the plate (a weak one, or the rigid block it belongs to), else the plate's frame. Its force and basal drag act there. |
| B `sheet.mean_frame` | A plate without a substantial rigid block takes the drag-weighted mean rigid motion of its material as its rotation. Bookkeeping: the material's velocity is unchanged. |
| C `events.capture_stalled` | A tiny plate is exempt from capture only while it goes down at a trench now, not while an old slab of it decays below a boundary that has become a collision. |

- The prototype code was cleaned up (documentation, no prototype wording); the logic is the
  prototype's. With the defaults flipped (e5bb3cf), seed 8 at 100 Myr has the state hash of the
  evaluated `--set` arm (18946d0c49e2cc78).
- **Switches off = main bit for bit:** seed 8, default settings, 100 Myr: aec568e77cfad4d5 on
  this branch with all three off and on main 251f63e.
- **D (`ridge_push_distributed`) was removed from the branch** (it is #311; the prototype stays
  in the history, commit ad625d3, for whoever takes #311 up).
- Tests (new): `slivers_move_with_the_material_next_to_them` and
  `isolated_samples_move_with_the_frame` (A), `mean_frame_keeps_the_material_velocity` (B: the
  material's velocity is the same with and without, the rotation takes up its mean motion),
  `tiny_plates_whose_subduction_stalled_are_captured` and the extended
  `tiny_plates_that_subduct_are_not_captured` (C, both switch positions). All 769 tests pass
  with the new defaults; fmt, clippy (native and wasm32, `-D warnings`), doc clean with
  `CARGO_BUILD_WARNINGS=deny`.

## 2 Weak drag: 1600 °C fixed, derived drag, 16 seeds × 300 Myr

Same configuration as the evaluation (`--set thermal.evolve=0 --set
thermal.start_temperature=1600 --set lithosphere.drag_derived=1`), main 251f63e (run on a
temporary branch with the diagnostics of `diag303.patch`, switches off) against A + B + C.

| Arm | Runs aborted (#306) | Steps with fastest rotation > 1 / > 3 m/yr | Of these, lag kicks | Fastest rotation (cm/yr) | Fastest deformation median / p99 / max (cm/yr) | Steps with a sample > 5 m/yr | Substeps mean (max) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Main | **6 of 16** (seeds 5, 8, 11, 12, 13, 14 at 68–273 Myr) | 14 / 5 | 9 | 555 | 78 / 1259 / 2279 | 210 | 5.1 (93) |
| A + B + C | **0 of 16** | 2 / 0 | **0** | 187 | 12.5 / 47 / 315 | 0 | 4.3 (32) |

- All six aborts on main are the speed check of #306 tripped by one sample of the sheet at
  29–43 m/yr ("by its deforming sheet at one of its samples"), the class of evaluation 4.1.
  So the prototype's "prevents the aborts", inferred then, is now counted: 6 of 16 against 0 of
  16 (main's base changed since the evaluation, now it aborts).
- Plates above 1 m/yr with A + B + C (all classified with `triggers.py`): two ridge-push
  remnants (3 cells at 187 cm/yr, 1 cell at 102 cm/yr) and one plate of
  255 cells at 4 Myr at 101 cm/yr, driven by ridge push and trench suction (its lagged terms
  alone give 0.1 cm/yr). **No lag kick survives A–C in 16 seeds**, so E is not needed now.
  On main 9 of the 14 were lag kicks, 4 ridge-push remnants of 1–2 cells, 1 a 378-cell plate driven
  by ridge push and trench suction.
- Planet (paired, means over seeds; at 300 Myr only the 10 seeds where main did not abort):

| Quantity | 300 Myr: main / A+B+C (diff, SE) | Mean of 100–300 Myr |
| --- | --- | --- |
| Land % | 21.4 / 23.2 (+1.8, 0.6) | +0.4 (0.9) |
| Continental area % | 32.7 / 31.0 (−1.7, 0.5) | −0.8 (0.5) |
| Mean plate speed cm/yr | 4.65 / 4.26 (−0.4, 0.4) | −0.2 (0.2) |
| Plates | 33.9 / 26.7 (−7.2, 2.5) | −2.5 (1.1) |
| Mean ocean age Myr | 50 / 55 (+4, 3) | +2 (1.4) |
| Surface heat flow TW | 72.9 / 69.2 (−3.7, 1.9) | −1.2 (0.9) |
| Continental crust 10¹⁰ Gt | 1.95 / 1.85 (−0.10, 0.01) | −0.05 (0.02) |
| Captures (cumulative) | 6.5 / 22.1 | |

- **The land effect of the prototype is dismissed at weak drag:** with 16 seeds land at
  300 Myr is 1.8 points *higher* (2.9 SE, 10 paired seeds), over 100–300 Myr unchanged. The
  prototype's −3.7 points came from eight seeds on the older main.
- Less continental crust at weak drag (−5 % at 300 Myr, 7 SE) and arc production −8 %, with
  ~7 fewer plates. Flooding moves the other way here (−7.8 points at 300 Myr): the effect of
  the captures on land depends on the regime (see section 3).

## 3 Default settings: 16 seeds × 1000 Myr

Main: seeds 0–7 from `~/baselines/runs/3b5baa6-main-8x4000` (tree of main 251f63e; first
1000 Myr), seeds 8–15 run here (`~/baselines/runs/251f63e-main-s8-15x1000`). A + B + C: 16 seeds
on 7566a90 with the switches set. To attribute the effects, an A + B arm (C off) on seeds 0–7.
No run aborted in any arm within 1000 Myr.

Paired differences A + B + C − main, 16 seeds (SE in brackets):

| Quantity | Main at 1000 Myr | Diff at 300 | Diff at 1000 | Diff, mean of 100–1000 |
| --- | --- | --- | --- | --- |
| Land % | 18.7 | +1.0 (0.7) | **−3.5 (1.3)** | **−1.3 (0.6)** |
| Continental crust flooded % | 50 | −3.3 (2.3) | **+10.7 (3.6)** | +4.5 (1.9) |
| Continental area % | 35.9 | −0.4 (0.4) | +0.7 (0.5) | +0.4 (0.3) |
| Continental crust 10¹⁰ Gt | 1.92 | −0.01 (0.01) | −0.02 (0.02) | 0.00 (0.01) |
| Mean plate speed cm/yr | 2.85 | −0.10 (0.09) | −0.16 (0.14) | −0.07 (0.04) |
| Plates | 30.3 | −4.3 (0.8) | −5.3 (1.6) | −4.2 (0.7) |
| Mean ocean age Myr | 85 | +1 (3) | +8 (6) | +3 (3) |
| T_p °C | 1585 | +0.6 (0.6) | +7.8 (2.2) | +3.1 (1.2) |
| Surface heat flow TW | 56.1 | −1.1 (0.8) | −1.8 (1.1) | −1.3 (0.4) |
| Captures (cumulative) | 13 | +8 | +32 | |

Attribution, seeds 0–7 (paired differences at 1000 Myr / mean of 100–1000 Myr):

| Quantity | A + B − main | (A + B + C) − (A + B) |
| --- | --- | --- |
| Land % | +1.6 (2.0) / −0.1 (1.2) | **−5.6 (1.9)** / −1.8 (1.2) |
| Flooded % | −2.5 (5.0) / +1.1 (3.6) | +15.4 (5.5) / +5.7 (3.7) |
| Plates | −2.0 (2.0) / −1.4 (0.9) | −4.5 (2.7) / −2.4 (0.9) |
| T_p °C | +4.1 (3.5) / +1.6 (1.5) | +3.9 (2.6) / +1.6 (1.2) |
| Heat flow TW | −0.7 (1.0) / −0.6 (0.6) | −2.7 (1.4) / −0.5 (0.5) |
| Captures at 1000 Myr | 14 → 12 | 12 → 47 |

Reading:

- **A + B change nothing measurable at default settings.** All differences are within about
  one standard error.
- **C causes a land effect at default settings, late:** none up to 500 Myr, −3.5 points at
  1000 Myr (2.6 SE, 16 seeds; −5.6 against A + B on seeds 0–7). Over 100–1000 Myr it is −1.3
  points (2.4 SE). It builds up steadily from about 600 Myr on, and both halves of the seeds
  agree (−4.0 and −2.9 points at 1000 Myr for seeds 0–7 and 8–15); the −5.6 against A + B is
  inflated by an A + B arm that happened to sit high. C captures about 3.5 times as many tiny
  plates (45 against 13 per seed over 1000 Myr), so the planet has about 4 plates fewer (25
  against 30). The continents are as large and as massive, but sit lower: freeboard −644 m
  against −423/−517 m (seeds 0–7), flooded continental crust +11 points. Most likely cause:
  less collisional stacking. Collision length is 37–53 % shorter and collision stacking about
  45 % lower; stalled microplates that are captured no longer collide and stack later. Trench
  length is not the cause (on seeds 8–15 it differs by 3.5 %, and at 500 Myr there are already
  4 plates fewer at equal trench length; independent review). Heat flow is 1.3 TW lower (2 %,
  3.7 SE) and T_p up to 8 °C higher at 1000 Myr (3.6 SE), with fewer plate boundaries.
- **Caveat:** the land and flooding differences still grow at 1000 Myr; A + B + C was not run
  longer here.
- Is this plausible for an Earth-like planet? Yes, both are: 14–15 % land with 61 % of the
  continental crust flooded, and 18–19 % with 50 %, are both in the range of an Earth-like
  planet, and the mechanism is physical. The microplates that C captures stalled at a
  collision (or whose boundary became diffuse or diverging), which is when real microplates
  join a neighbour (Farallon fragments, evaluation section 2). The old rule kept them as
  independent plates until their slab broke off.
- Run time: A + B + C ran 1744 s per seed against main's 2275 s (seeds 8–15, GitHub runners),
  23 % faster (fewer substeps and plates).

Fine points of the code (independent review, [review-results.md](review-results.md)): a spring
between two adjacent attached samples whose masters differ is dropped (a little stiffness
lost); samples tied only to the plate's frame (no neighbour in the mesh, no neighbouring cell
of the plate) carry no force or drag in the solve and move with the frame, which B changes, so
"the material's velocity is unchanged" holds for all other samples. Neither showed in the runs.

## 4 Main beyond 1000 Myr (observation, not part of this check)

Main's 8 × 4000 Myr baseline (`3b5baa6-main-8x4000`, run for #208) aborted in 6 of 8 seeds
between 3557 and 3978 Myr. Each time the #306 check was tripped by one sheet sample at
77–280 cm/yr while the fastest rotation was 7–21 cm/yr: the fast-sample class that A
removes. A + B + C were not run that long here, so this is likely but not shown.

## 5 Decisions

- A + B + C are on by default (as decided, the check passed: no aborts, no lag kicks, no fast
  samples, no artificial slowing).
- **C's land effect at default settings (−3.5 points at 1000 Myr, from thinner, lower
  continents when stalled microplates are captured) is real.** Keep C on (recommended: it does
  what the capture rule says it does, and the result is plausible), or turn it off
  (`events.capture_stalled` default `false`, one line; A + B alone are neutral at default and do
  the work against the aborts).
- E (coupled solve) is not needed for now: no lag kick survived A–C in 16 × 300 Myr at weak
  drag.

## 6 Runs

64 seed runs in total, always 6 subdivisions:

| Arm | Seeds | Where |
| --- | --- | --- |
| Main, default, 1000 Myr | 8–15 (0–7 reused from `3b5baa6-main-8x4000`) | `~/baselines/runs/251f63e-main-s8-15x1000` |
| A + B + C, default, 1000 Myr | 0–15 | `agent-scratch/runs/d-pack` (7566a90 with `--set`) |
| A + B, default, 1000 Myr | 0–7 | `agent-scratch/runs/d-ab` (e5bb3cf, `events.capture_stalled=0`) |
| Main, weak drag, 300 Myr | 0–15 | `~/baselines/runs/251f63e-weak1600-16x300` (05a3e78 = 7566a90 + diag303, switches off) |
| A + B + C, weak drag, 300 Myr | 0–15 | `agent-scratch/runs/w-pack` (05a3e78 with `--set`) |

Weak-drag runs had `RUST_LOG=info,world_simulator::tectonics=debug WS_DIAG303=100
WS_DIAG303_DEF=500 WS_DIAG303_SWEEPS=20 WS_DIAG303_TIGHT=1e-8 WS_DIAG303_ATTACH=1`. Main's
six aborted weak-drag seeds and seeds 1–6 of the 4000 Myr baseline were marked failed by the
run scheduler (before #313); their logs were taken from the GitHub artifacts.

Scripts: `scripts/planet.py` (paired comparison of the planet, new), `scripts/arms.py`,
`scripts/triggers.py --rot`, `scripts/samples.py`, `scripts/fastest.py`.
