# #297: independent evaluation

Evaluator: a separate subagent that did not write the code or run the arms. It re-derived the
numbers from the raw logs in `agent-scratch/runs/`, checked the run args in `~/runs/db/*/state.json`,
read `git diff 44ba184 -- src` and ran two unit tests. No simulation runs. Framing: an Earth-like
planet, not Earth; grid effects (~110 km cells) accepted (#64).

## What I reproduced (matches)

- **Stability counts**: `notes/issue-279/stability.py` on all 17 arms gives output identical to
  `stability.txt`. The counts in the results table are right: repro-classical 3/4,
  repro-e480 4/4 (seeds 1 and 3 have no exit, seed 0 is the NaN panic `min > max ... NaN`),
  screen 0/4 + 0/4, A 0/4, C 0/4 everywhere, D 0/8 + 0/8, B 2/8 + 2/8 = 4/16, and with the
  re-runs 2/16 (seeds 3 and 6). Every arm's args match its description (switch, drag law,
  temperature, commit).
- **Default model**: `analyse.py main=D-main on=D-on-v2` gives output identical to
  `analyse-default.txt` (Holm 0.53–0.56; age +3.49 Myr, p 0.19). Age is 3.49 / 2.258 = 1.55
  SD, and every other gating metric is below 1 SD. The decision to keep the switch off follows
  the pre-stated criterion.
- **n(Q)**: `sweep.py` on C-derived-{T}-v2 and C-base-{T} gives identical numbers: 1.71
  (1.00…2.23) and 0.37 (0.10…0.84); per ocean area 1.38 and 0.41.
- **Speeds at 1550 °C**: the per-arm means in `speeds-1550.txt` are right. Sheet off:
  4.18 / 2.66 = 1.57×. With the fix: (4.65·4 + 5.15·4)/8 = 4.90, and 4.90 / 2.86 = 1.71×.
- **Hangs are substep livelocks** (question 2): yes. In repro-e480 the last logged steps are
  seed 1 at t = 134 (7 807 904 substeps, rotation 4.7 × 10⁷ cm/yr) and seed 3 at t = 280
  (9 801 330 substeps, 5.9 × 10⁷ cm/yr). The step before each took 2.6 × 10⁴ and
  1.2 × 10⁴ substeps. The largest transport cycle count of any step was 92 / 90, and nothing
  was logged after those lines. Seed 1's climate line breaks down to −253 °C at the end, which
  is a consequence of the runaway, not a cause.
- **Diagnosis at E 480 seed 1** (question 3): diag-e480-s1 follows repro-e480 seed 1 step for
  step up to 115 Myr. In 98–112 Myr the fastest plate is plate 1 (3 850–4 264 cells, 66–104
  trench cells). Its fastest cell moves at 35–61 cm/yr, of which 1.6–8.8 cm/yr comes from the
  torque balance and the rest from the frame. The CG hits its cap in 104 of 116 steps. With
  `max_iterations=1000` there are 0 unconverged solves, yet the limit is still crossed at 109
  Myr, which rules out the solver tolerance as the cause.
- **Tiny-plate re-runs**: the state hashes are identical for the first 25, 29 and 30 snapshots
  (seeds 6, 8, 15). Each re-run slows one plate, of 10, 5 and 9 cells, at the step of the
  original panic (249, 280, 296 Myr). Seed 6's deformation RMS is 24.19 at 250 and 3.59 at
  260.
- **Switch-off bit identity**: by reading the code, the only changes on the off path are
  diagnostics, new statistic fields and the panics (speed limit, transport-cycle assert); the
  `entries` refactor does the same floating-point operations in the same order. There is also a
  20 Myr default hash comparison of the branch (d69759d) against main (`agent-scratch/dbg/hb`
  vs `hm`): identical. The later commits 545229f and 01930d2 only touch code behind the switch
  or above the limit. The default runs (16 × 1000 Myr) never panicked, so they never crossed
  the limit and the tiny-plate rule could not have acted.
- **Unit tests**: `tiny_plates_are_slowed_to_the_limit_but_resolved_ones_are_not` and
  `trench_resistances_hold_a_weak_trench_zone` pass.

## Findings

1. **should — the spike rate at 1600 °C is 0.4 %, not 0.8 %.** B has 20 steps with more than
   100 cm/yr in 4 725 logged steps (2 349 + 2 376), i.e. 0.42 %. The 0.8 % looks like 20
   spikes divided by the steps of only one 8-seed arm (2 349 → 0.85 %). The other rates: today's
   drag has 0 in 3 600 (right); the classical bracket has 7 in 2 400 (0.29 %); the derived drag
   at 1450–1550 °C has 4 in 2 400 (0.17 %). "0.3 %" is fine for the classical bracket but too
   high for the derived drag. The ordering (more spikes with weaker drag) still holds, but less
   steeply than stated.

2. **should — the remnant description is overstated.** "all of its boundary in collisions" is
   not what the fastest-plate lines show. Seed 6 has 12 collision and 2 other boundary cells.
   Seed 8 has 4 collision cells and 1 trench cell. Seed 15 has 7 collision and 4 other cells.
   Say "mostly collisions". The force/drag of the fastest weak sample on these plates is
   1.0 × 10⁴, 2.0 × 10⁵ and 1.9 × 10⁴ cm/yr, so the stated lower bound of 3 × 10³ should be
   1 × 10⁴.

3. **should — the fail-fast at 116 Myr hit a recoverable spike, not the runaway.** Without the
   limit, E 480 seed 1 jumps to 2 391 cm/yr at 116 Myr and is back to 111 cm/yr at 117. The
   spin-up that hung starts around 122 and hangs at 134. So "after 6 min at t = 116 Myr instead
   of hanging" is literally true, but the run stopped 18 Myr before the runaway, at a one-step
   spike. The "runaway at 109 instead of 116" with CG 1000 is likewise only a limit crossing.
   The consequence should be stated: with the switch off (the default), a weak-drag run now
   stops at its first spike above 10 m/yr, even when that spike would have passed. This does
   not affect today's drag, where no default run came near the limit.

4. **should — the speed ratios need their denominators and commits.**
   - The 1.7× with the fix pools the screen seeds 0–3 (commit 1cf384a, before the megathrust
     cap applied to the material, 4.65 cm/yr) with A seeds 4–7 (545229f, 5.15 cm/yr). Each half
     on its own gives 1.63× and 1.80×. The 0.5 cm/yr gap between them is about 2.3 standard
     errors, so the megathrust change may have raised speeds by around 10 %. Give the range
     1.6–1.8×.
   - The 2.2× without the fix does not use the same 2.86 cm/yr reference: 6.58 / 2.86 = 2.30×.
     The 2.2× only comes out against #279's fixed-drag 3.06 cm/yr, which is an older commit
     without the switch, and that should be said. The qualitative conclusion stands (sheet off
     1.57×, on with the fix 1.6–1.8×, without the fix 2.2–2.3×).

5. **should — the n(Q) label "classical" is borderline and should be qualified.**
   - `sweep.py`, the script and criterion #279 used, labels 1.71 (90 % 1.00…2.23) as
     **neutral**, because its rule requires the interval to lie above 1. results.md calls it
     classical by the plan's looser "interval above ~0.8" rule. Both rules were stated before
     the runs, but they disagree, and the lower bound sits exactly at 1.00. Say "classical by
     the plan's criterion, at the boundary by #279's".
   - The fixed-drag reference moved from −0.20 (#279, older commit, switch off) to 0.37 (this
     commit, switch on), so the derived drag's excess over the fixed drag shrank from 1.71 to
     1.34. "#279's 1.51 survives the fix" holds for the absolute n, but the derived drag's
     extra temperature sensitivity is about 20 % smaller than in #279.

6. **should — the tiny-plate rule slows the rotation, not the material.**
   - `restrain_tiny_plates` scales `angular_velocity` after `deform_plates`. The sheet's
     velocities were solved against the unscaled rotation, and they stay as they are. In the
     re-runs, the material speed at the restrained plate's fastest cell is still 674, 2 655 and
     352 cm/yr. The panic messages of the original runs show sheet deformation of 1 654,
     5 685 and 1 346 cm/yr at those steps.
   - So the rule keeps the substep count bounded, but it does not remove the spike, and the
     scaled state is not a force-balanced solution.
   - For 5–10-cell remnants, a grid effect (#64) that acts once per affected run (1 slowing
     in each of seeds 6, 8 and 15), this is an acceptable numerical guard. It is sound in that it
     cannot act below the limit and it leaves resolved plates (≥ ~123 cells) to the panic.
   - The wording should be "rotation slowed to the limit", and the caveat should say that the
     sheet's spike remains.
   - The 2/16 vs 4/16 framing is honest: it is clearly marked post hoc and still counts seed 6,
     which stays unstable. It is fair to add that 3 of the 4 failures were panics of this PR's
     own fail-fast on one-step spikes, which a run without the limit would have survived (see
     finding 3).

7. **nit — the spikes are not limited to small plates.** The fastest-plate lines of the A, B
   and C arms show spikes on plates of 1–16 cells (most of them), on plates of 28–211 cells,
   and also on resolved plates: A seed 4 at 236 Myr, 493 cells, 266 cm/yr, material 266
   (rotation and sheet do not cancel there); B-b seed 9 at 65 Myr, 765 cells, 150 cm/yr,
   material 17. The caveat's "77–211 cells ... material speed 9–100" should mention these.

8. **nit — Holm correction.** The plan pre-stated Holm over 6 gating metrics, but `analyse.py`
   applies Holm over 4 and reports continental area and felsic crust as raw p values (0.27 and
   0.34). Since every raw p is ≥ 0.13, no conclusion changes.

9. **nit — paired controls differ slightly.**
   - repro-classical has snapshots every 5 Myr, the screen arm every 10. Subsampled to 10 Myr,
     repro-classical is still 3/4 unstable (seed 0 deformation RMS 14.3 at 190, seed 1 at 250,
     seed 3 at 170 and 280), so the contrast holds.
   - The controls ran at 957d1b3 with `speed_limit=0`, the screen at 1cf384a. These are
     functionally the same apart from the switch.
   - The classical off-arm instabilities of seeds 0 and 3 are mild (deformation RMS 12–19
     against the limit of 10). Only seed 1 is a real runaway.

10. **nit — wording.**
    - "from ~50 cm/yr to 10³–10⁴ cm/yr over ~15 Myr" fits seed 1 (35–76 up to 121, then
      2 × 10³–5 × 10³). Seed 3 was already at 230–540 cm/yr from 251 Myr.
    - The hash evidence for "main is unchanged bit for bit" (the 20 Myr dbg comparison) is not
      mentioned in the notes; add one line.

11. **nit — code.**
    - (a) The "Fastest weak sample" tuple, including a `crust.expect("samples")`, and the lag
      correlation sums are computed on every solve whatever the log level. This is a small
      cost and a theoretical panic on the default path; computing them only when
      `tracing::enabled!(DEBUG)` would avoid both.
    - (b) With the megathrust on, the torque balance's lagged pair torque uses the last Picard
      iterate `pair`, while the sheet's lagged torque uses `bending_pair = min(pair, cap at the
      final speed)`. These differ only for an unsettled iteration (the same pattern as for the
      rotations before #297).
    - Checked and correct:
      - Units: `with_deformation` adds m/s to m/s, both in the initial pair (after
        `/ SECONDS_PER_MYR`) and in the iteration (omega in rad/s × radius).
      - Signs: the material convergence is cell minus neighbour along `normal` in both
        `convergence_of` and `deformation[index]`; the implicit torques have the same form as
        `coupling_torque`.
      - Frames: `deformation_velocity_absolute` includes the frame, as the torque balance
        expects.
      - Suction cells always belong to `boundary.other` (by construction), so the
        torque-balance and sheet lagged torques agree.
      - `bending_pair.unwrap_or(bending)` matches the non-limited branch when the megathrust
        is off.
      - NaN handling: rotations are checked directly, because `f64::max` skips NaN;
        deformation is checked with a NaN-propagating fold; an infinite rotation in the
        tiny-plate rule becomes NaN and is caught by the check.
      - The tiny-plate rule and the panic measure the same quantity (fastest cell by
        rotation), so the rule leaves no gap.

12. **Not verified independently**:
    - The magnitudes "~10²⁶ N·s/m per trench cell against 10²⁵ / 10²⁴ of drag" and "bending
      ~65 % of the resisting power". The latter matches `bend_share` 64.6 % in the default
      analysis.
    - The 60 % event share: I get 62 % at 1600 °C and 53 % at 1450–1550 °C; spikes after
      events are 70 % and 53 %, so "not tied to plate events" is fair.

## Verdict

The core claims hold up:
- the hangs were substep livelocks;
- with the switch the trench resistances act on the deformation, which removes the runaways
  (0/16 screen + A, 0/12 C, against 7/8 controls), and the CG converges;
- the default model is unchanged with the switch off;
- with the switch on there is no significant default difference, and the switch stays off
  because sea-floor age moves 1.55 SD;
- the classical speed-up now comes mostly from the rigid plates.

The code is consistent in signs, units and frames, and I found no bug that affects the results.

There are no blockers. Before the PR, results.md should be corrected on:
- the 1600 °C spike rate (0.4 %, not 0.8 %);
- the remnant description (finding 2);
- the meaning of the 116 Myr fail-fast (finding 3);
- the speed-ratio denominators and the commit pooling (finding 4);
- the borderline n(Q) label (finding 5);
- what the tiny-plate rule actually limits (finding 6).

Sebastian should decide on the post-hoc tiny-plate rule, the 2/16 result that depends on it,
and the remaining one-step spikes of the lagged coupling, as results.md already says.
