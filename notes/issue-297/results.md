# #297: deforming sheet under weak basal drag — results

**Decided (Sebastian, 2026-12-19):** `sheet.implicit_resistances` is **on by default** (the
sea-floor age shift of +3.5 Myr, 1.5 SD, is not significant); the tiny-plate rule is
**removed**, so plates are never slowed artificially and the 1600 °C arm counts 4 / 16 (the
spikes are evaluated in #303). The runaway abort and a physical speed limit follow in #302.
Statements below about the switch staying off or the tiny-plate rule are superseded.

Plan: [plan.md](plan.md), plan review: [review-plan.md](review-plan.md), independent
evaluation: [evaluation.md](evaluation.md) (it re-derived the stability counts, the default
comparison, n(Q) and the speed ratios from the logs; its corrections are folded in here).
Note: `analyse.py` applies Holm over 4 metrics (T_p, loss, age, speed), the plan named 6;
continental area and felsic crust are not significant even unadjusted. Raw outputs: [stability.txt](stability.txt),
[sweep.txt](sweep.txt), [analyse-default.txt](analyse-default.txt),
[default-sd.txt](default-sd.txt). Earth-like planet, not Earth; grid effects (~110 km cells)
accepted (#64). Runs in `agent-scratch/runs/` of the worktree (commits 957d1b3 … 545229f;
default runs of all of them have main's state hashes).

## Answer

1. **The hangs were the tectonic substeps.** With the speed limit off, two E = 480 kJ/mol
   seeds spun the fastest plate rotation up from ~50 (seed 1) and a few hundred cm/yr
   (seed 3) to 10³–10⁴ cm/yr over ~15 Myr
   and then to 5 × 10⁷ cm/yr within two steps; the last logged steps took 7.8 × 10⁶ and
   9.8 × 10⁶ substeps, then the log stopped (cancelled after > 1 h). The sheet's transport
   cycles stayed below ~100. The NaN panic of #275/#279 came two steps after such a spin-up
   (a consequence). **Now** a step whose rotations move a cell faster than `speed_limit`
   (10 m/yr) or at a non-finite speed stops the run with a clear error; the transport cycles
   have a hard cap. Caveat: with the switch off, E 480 seed 1 now stops after 6 min at
   116 Myr, at a one-step spike (2 391 cm/yr) that the unlimited run survived (back to
   111 cm/yr) before its real runaway and hang at 134 Myr. With the switch off, weak-drag runs
   therefore stop at such spikes too; at today's drag the limit is never reached.
2. **Cause: the trench resistances did not act on the sheet's deformation.** In the sheet's
   solve the slab resistance, the bending (and megathrust pair) and suction's resistance acted
   on the plates' rotations only; the shear and yielding couplings acted on both. These
   resistances are what limits subduction speed (bending is ~65 % of the resisting power), and
   per trench cell they are ~10²⁶ N·s/m against a basal drag of ~10²⁵ (today) or ~10²⁴ N·s/m
   (weak drag) per cell. So weak lithosphere at a trench — and the sheet's rigid blocks,
   whose rotations the plates' frames take over — moved under the full slab pull against the
   drag alone: harmless at today's drag, a runaway at 10–40× less. The debug log shows it
   directly: before the spin-up, the fastest plate (4 000 cells, 92 trench cells) moved its
   fastest cell at 60 cm/yr, of which the torque balance gave 2–9 cm/yr and the frame of the
   sheet's largest block the rest; the CG solve hit its iteration cap in 104 of 116 steps,
   and 1000 iterations instead of 200 did not help (runaway at 109 instead of 116 Myr).
3. **Fix (switch `sheet.implicit_resistances`, off by default):** those resistances also
   resist the deformation, as implicit couplings in the sheet's solve and as lagged torques in
   the torque balance, with the same coefficients; with it the megathrust's cap applies to
   the material's convergence. Physically: the slab and the bent plate resist the motion of
   the material at the trench, however it is split between rotation and deformation.
4. **Weak-drag runs are stable with it** (stability limits of #279, unchanged):

   | arm (fixed mantle unless noted) | off | **on** |
   |---|---|---|
   | classical bracket 1550 °C, 300 Myr | 3 / 4 (repro) | **0 / 8** |
   | derived drag, E = 480 kJ/mol, 1550 °C | 4 / 4 (2 hangs, 1 NaN) | **0 / 4** |
   | derived drag 1450 / 1550 °C, 4 × 300 Myr | (#279: 0/4, 0/4 at 50 Myr snapshots) | **0 / 4, 0 / 4** |
   | derived drag 1600 °C, 300 Myr | (#279: 8 / 8, 500 Myr) | **2 / 16** with the tiny-plate rule (4 / 16 without, see below) |
   | default model, evolving 1000 Myr | 0 / 8 | **0 / 8** |

5. **Default model:** with the switch on, no difference is significant (paired permutation,
   8 seeds × 1000 Myr; Holm ≥ 0.53 for T_p, loss, age, speed; continental area and felsic
   crust p ≥ 0.27); all differences except the
   sea-floor age (+3.5 Myr, 1.5 seed SDs, p 0.19) are below one seed SD. By the criterion set
   before the runs (every difference below one SD) the switch therefore **stays off** by
   default; main is unchanged bit for bit.
6. **n(Q) with the derived drag, now measurable: 1.71 (90 % 1.00…2.23)** — against 0.37
   (0.10…0.84) for the fixed drag with the fix (#279's main on an older commit: −0.20). By
   #279's labels (`sweep.py`: classical only if the interval lies above 1) this is formally
   "neutral", with the lower bound exactly at 1.00; by the point estimate and the excess over
   the fixed drag (+1.34) it leans classical. Per area of sea floor 1.38 (0.81…1.78) vs 0.41.
   #279's 1.51 survives the fix: the derived drag's speed-up was not an artefact of the
   runaways.
7. **How much of the classical speed-up passes through the sheet** (1550 °C, mean speed
   200–300 Myr): with the sheet off, the classical bracket moves 1.57× faster than the fixed
   drag (4.18 vs 2.66 cm/yr, 3 seeds each); with the sheet and the fix 1.71× (4.90 vs
   2.86 cm/yr; 1.63× for the screen seeds at 1cf384a, 1.80× for seeds 4–7 at 545229f);
   without the fix 2.30× (6.58 cm/yr, with runaways; against the same 2.86 reference). So with
   the fix the speed-up is mostly the rigid plates'; before, roughly half of the excess came
   from the unstable sheet.

## Tiny plates under weak drag (added after the 1600 °C arm, decision for Sebastian)

With the fix, single-step spikes of one plate's rotation remain under weak drag, scaling with
the weakness of the drag: steps with > 100 cm/yr at the fastest cell are 0 in 3 600 steps at
today's drag (fixed mantle 1350–1550 °C), 0.17 % of steps for the derived drag at
1450–1550 °C, 0.3 % for the classical bracket, 0.4 % at 1600 °C (20 of 4 725;
[spikes.txt](spikes.txt)). They last one step.
Not tied to plate events (60 % of all steps have one within a step). The plate is a remnant
being consumed: at the three steps that crossed the speed limit (1600 °C, seeds 6, 8, 15)
5–10 cells with mostly collision boundaries and a few trench cells; the fastest weak sample on
it had force/drag of 10⁴–2 × 10⁵ cm/yr. Forces that scale with a plate's perimeter against a drag that scales
with its area spin such a sub-grid remnant up (a grid effect, #64); it is captured or consumed
within a few steps.

These three steps stopped their runs through the speed limit: without a rule for them the
1600 °C arm has **4 / 16** unstable seeds (3 panics + seed 3), a fail by the pre-stated
criterion (≤ 2 / 16). **Added after seeing this** (so not pre-registered): plates smaller than
the capture size (`events.min_plate_area_before_capture`, ~120 cells) are slowed to the speed
limit instead of stopping the run, with a warning and a counter in the log; resolved plates
still stop the run. It scales the rotation only (after the sheet's solve): the material and
the sheet's deformation on such a remnant still spike for that step (352–2 655 cm/yr), so it is
a numerical guard for sub-grid remnants, not a physical limit. Below the limit it does nothing, so the 13 seeds that never reached it
are unchanged, and the re-runs of seeds 6, 8, 15 have the same state hashes as before up to
the spike (25, 29, 30 snapshots) ([stability.txt](stability.txt), `B-derived-1600-tiny`). All
three then finish; seed 6's snapshot at 250 Myr (the step of the spike) has a sheet RMS of
24 cm/yr, back to 3.6 at 260 Myr. With the rule the arm is **2 / 16** (seeds 3 and 6, each a
single snapshot right after such a spike): a pass by the criterion, but only because of a
rule added post hoc for sub-grid plates. Default runs never reached the limit (16 × 1000 Myr).

## Remaining weakness (caveat)

- The spikes themselves (above) are not removed, only kept from stopping runs. Larger plates
  (77–211 cells, once 493 and 765) also spike to 100–500 cm/yr for a step, their rotation and the sheet's
  deformation nearly cancelling (material speed 9–100 cm/yr). A candidate cause is the lagged
  coupling of the torque balance and the sheet for small plates held by locked contacts
  (review 1.2: the locked yielding couplings are ~10²⁸ N·s/m per cell, above the sheet's
  stiffness at its viscosity floor); a follow-up if the spikes matter.
- The screen seeds 0–3 of the classical arm and the E 480 arm ran at 1cf384a, before the
  megathrust cap was applied to the material convergence; all other switch-on arms at 545229f
  (B's re-runs at 01930d2 with the tiny-plate rule).
- Snapshots every 10 Myr (#279: 50 Myr): more episodes are caught here, so "off" counts from
  #279 are lower bounds when compared.
- n(Q) uses 4 seeds × 300 Myr per temperature (as #279); the derived arm's lower bound sits
  exactly at 1.00.
- The fixed-drag arm at 1350 °C is shared with the derived arm (the derived drag is exactly 1
  at today's mantle; checked by hashes in #279).

## Runs

| set | seeds × Myr | runs |
|---|---|---|
| diagnosis, switch off: `repro-classical`, `repro-e480` (2 hung, cancelled) | 8 × 300 | 8 |
| fail-fast and debug checks (`diag-*`, `failfast-*`; minutes each) | 1 seed each | 5 |
| screen, switch on: `impl-classical2`, `impl-e480b` | 4 × 300 each | 8 |
| A classical 1550 seeds 4–7 | 4 × 300 | 4 |
| B derived 1600 (`B-derived-1600`, `-b`, re-runs `-tiny`) | 16 × 300 + 3 | 19 |
| C n(Q): derived 1350/1450/1550, fixed drag 1450/1550 | 4 × 300 each | 20 |
| D default: main (registered in `~/baselines`), switch on | 8 × 1000 each | 16 |
| E sheet off 1550: fixed drag, classical | 3 × 300 each | 6 |

86 seed runs in all, above the ~60 cap: the planned 67 plus the fixed-drag n(Q) reference (8,
needed to read the derived arm's n against the current main), the extension of B to 16 seeds
(pre-stated for 2–3 / 8) and the 3 re-runs.
