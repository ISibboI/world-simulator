# #297: deforming sheet unstable under weak basal drag — plan

Issue: [#297](https://github.com/ISibboI/world-simulator/issues/297), follow-up of #279 /
PR #293 (merged; `lithosphere.drag_derived`, off). Earth-like planet, not Earth; coarse-grid
(~110 km cells) inaccuracies accepted (#64). Physics over tuning; lean towards Korenaga's
mechanisms where physics allows (not forced).

## 1. Diagnosis so far (before this plan was fixed)

Runs on current main (44ba184 + diagnostics only; state hashes of default runs unchanged):
`agent-scratch/runs/repro-*` (4 seeds each, fixed mantle 1550 °C, 300 Myr, `speed_limit=0`,
per-step debug log of the substeps, fastest rotation and deformation).

- **The hangs are the tectonic substeps.** E = 480 kJ/mol, seeds 1 and 3: the fastest cell
  speed of the plates' rotations climbed over ~10–20 Myr from ~50 cm/yr to 2–5 × 10³ cm/yr,
  then within two steps to 5 × 10⁷ cm/yr; the last logged steps took 7.8 × 10⁶ and
  9.8 × 10⁶ substeps, after which the log stopped for > 1 h at 100 % CPU (cancelled). The
  transport sub-cycles stayed below ~100 throughout. Seed 0 ended with the NaN panic of #275/#279
  (`min > max, or either was NaN`, a clamp) two steps after reaching 4 × 10⁵ cm/yr: the NaN
  is a consequence of the runaway, not its cause.
- The classical bracket at 1550 °C on current main: 3 of 4 seeds over the #279 limits
  (seed 1: rotation 417 cm/yr at 248 Myr, recovering by 256 Myr).
- **A mechanism found in the code:** in the sheet's solve the resistances at trenches — slab
  resistance (the mantle's part), bending and the megathrust's pair, the resistance of trench
  suction — act on the plates' rotations only (`cell_forces`), not on the deformation `u`.
  The boundary shear coupling and the yielding (nascent) resistances act on both (implicit
  couplings of the solve and lagged torques in the torque balance). The trench resistances
  are what limits a subducting plate to ~`slab_sinking_speed` in the torque balance (bending
  is 72–89 % of the resisting power, #279); per trench cell they are ~10²⁶ N·s/m, against a
  basal drag of ~1.2 × 10²⁵ N·s/m per cell today and ~10²⁴ in the classical bracket at 1550 °C.
  So a weak zone at a trench moves under its full slab pull against only the drag and its
  own viscosity: harmless at today's drag, a runaway when the drag is 10–40× weaker. Its
  deformation then feeds the lagged coupling torques of the torque balance, which spins the
  plates up.
- Not the cause of the hangs, but noted: single weak samples (plate edges, ill-conditioned
  neighbourhoods, viscosity at the floor) can show 10³ cm/yr for a step in otherwise quiet
  runs; they do not grow and do not enter the rotations. The speed limit therefore applies to
  the rotations only.

## 2. Changes

1. **Fail fast** (always on, does not change any state): `speed_limit` (cm/yr, default
   1000 = 10 m/yr, a cell spacing in ~10 kyr; stable weak-drag runs reach ≤ ~70 cm/yr at the
   fastest cell, default runs ~20): a step whose plate rotations move a cell faster, or any
   non-finite rotation or deformation speed, stops the run with a panic naming the time and the
   speeds. At the limit a 1 Myr step takes ~200 substeps. The sheet's transport sub-cycles get
   a hard cap of 10⁴ per substep (assert). 0 disables the speed limit, not the NaN check.
2. **`sheet.implicit_resistances`** (switch, off = main bit for bit): the trench resistances
   also act on the deformation, with the coefficients that `cell_forces` uses for the rotations
   — slab resistance and the bending not held by the megathrust against the mantle on the
   subducting side, the megathrust's pair across the trench, suction's resistance on the
   overriding plate's cells — as implicit couplings of the sheet's solve (as the shear coupling
   is), and their lagged torques on the last deformation in the torque balance. Physically:
   the slab and the bending resist the motion of the material at the trench, whatever part of
   it is rigid rotation. Unit test: under a weak drag a weak subducting plate's material
   converges at the trench < ½ as fast with the switch as without, and within 2× the rigid
   plate's convergence.
3. Per-step debug line (`RUST_LOG=world_simulator::tectonics=debug`): substeps, fastest
   rotation and deformation, transport cycles, sheet RMS, step-to-step correlation of the
   deformation, CG iterations; and the fastest weak sample. Diagnostics only.

Further levers only if the screen (§3) shows that (2) is not enough, in this order, each as a
switch: (a) the drag-derived rigidity threshold and viscosity floor (the deformation length
`√(η/c)` kept at today's, i.e. `η_floor, η_rigid ∝ c`; the issue's proposal 3) — physically
questionable because the lithosphere's viscosity does not depend on the asthenosphere's, so
only with a reason from the diagnosis; (b) an inner iteration of the torque balance and the
sheet (semi-implicit coupling, the issue's proposal 2).

## 3. Screen (done; the gate for the rest)

Pre-stated gate (review 4.2): an arm passes the screen with at most 1 of 4 seeds over the
limits, against its paired control with the switch off (same seeds, same commit apart from
the switch): `repro-classical` (3/4 unstable) and `repro-e480` (4/4; 2 hangs cancelled, 1 NaN
panic). Result (`impl-classical2`, `impl-e480b`, snapshots every 10 Myr): **0/4 and 0/4**,
no panic; the sheet's CG now converges (≤ 11 of 300 solves at the iteration cap, against 104
of 116 before); worst snapshot deformation RMS 4.3 / 6.1 cm/yr (off: 167 / 19 000); mean speed
≤ 7.9 / 12.0 cm/yr. Single-step spikes of one plate's rotation remain (≤ 264 / 682 cm/yr at
the fastest cell, back within a step); they are below the speed limit and do not touch the
snapshot metrics. The further levers (b, then a; review 4.3) are therefore not pursued.

## 4. Runs (fixed before seeing their results)

All at 6 subdivisions, `dt` 1 Myr. Stability limits of #279 (plan §5 there, unchanged): a seed
is unstable if it fails, or any snapshot has a mean speed > 20 cm/yr, a plate RMS speed
> 25 cm/yr or a sheet deformation RMS > 10 cm/yr. Snapshots every 10 Myr (finer than #279's
50, so counts are not directly comparable: they catch more episodes).

| stage | arm | seeds × Myr | runs |
|---|---|---|---|
| done | diagnosis (repro 8 × 300, of which 2 hung and were cancelled; 5 short fail-fast / debug runs) | | 13 |
| done | screen: switch on, classical and E 480 at 1550 °C | 4 × 300 each | 8 |
| A | switch on, classical bracket 1550 °C | 8 × 300 (screen seeds 0–3 + 4–7) | +4 |
| B | switch on, derived drag fixed 1600 °C | 8 × 300 | 8 |
| C | n(Q): switch on, derived drag fixed 1350 / 1450 / 1550 °C | 4 × 300 each (#279's design) | 12 |
| D | default model: main (this branch, switch off: same state hashes as main 44ba184) vs switch on, evolving | 8 × 1000 each; main registered in `~/baselines` | 16 |
| E | sheet off: main drag and classical bracket at 1550 °C | 3 × 300 each | 6 |

Total 67 seed runs, 21 of them spent on diagnosis and the screen. This is above the ~60 cap
because the issue asks five separate questions (fail-fast, stability under two drag laws,
default unchanged, n(Q), the sheet-off diagnostic); the review's suggestion to defer n(Q)
(4.1) is not taken because the task asks for it. The screen runs (seeds 0–3 of A and E 480) are
from commit 1cf384a, before the megathrust change (§2.4 below); A's seeds 4–7 and all other
arms from the final code. Because the screen passed with a margin, A is not repeated. An evolving derived-drag arm (#279's 14/16) is not
planned: B (fixed 1600 °C, the hottest of the range) is the harder case and C covers
1450–1550 °C; it is added (8 × 1000) only if B and C pass and budget allows.

**Criteria (pre-stated).**
- Stability: A and B each have at most 1 of 8 seeds over the limits, the 1450/1550 arms of
  C at most 1 of 4 (#279, 50 Myr snapshots: classical 2/4, fixed 1600 °C 8/8, derived 1550 0/4).
  A panic (speed limit or NaN) counts as one unstable seed (review 3.2). With 2–3 of 8, add
  8 seeds; at 16 the pass is ≤ 2 of 16 with no hang (review 4.4); ≥ 4/8 is a fail. Mean speeds
  are reported next to the counts (review 4.6).
- Default unchanged: D, means over 200–1000 Myr per seed (`notes/issue-208/step2/analyse.py`,
  paired sign-flip permutation test on the seeds), Holm over 6 gating metrics (T_p at 1000 Myr,
  oceanic loss at T_ref, sea-floor age, mean speed, continental area, felsic crust): no
  Holm-significant difference, and every difference smaller than main's seed SD. The sheet's
  deformation RMS is expected to fall (the trench resistances hold weak trench zones) and is
  reported, not gating (review 4.5). If it fails, the switch stays off by default and the
  differences are reported.
- n(Q): fit as in #279 (`notes/issue-208/step2/sweep.py`): `Q ∝ (T_p − T_s)^…`, n with 90 %
  bootstrap interval from the 1350/1450/1550 means of 200–300 Myr. n > 1 with the interval
  above ~0.8: classical; interval including 0 or below ~0.5: Korenaga-lean; between: neutral.
- Sheet-off diagnostic (E): ratio of the classical bracket's mean speed to main's at 1550 °C
  with the sheet off, against the same ratio with the sheet on (A vs. the #279 1550 base):
  the part of the classical speed-up carried by the sheet.

## 5. Review (review-plan.md) and what changed

- 1.1 (diagnosis not localised at trenches): the screen answers it functionally — the
  trench resistances alone remove the runaway in 8 of 8 screen seeds whose controls ran away
  in 7 of 8; the fastest-plate debug line (plate, frame part, boundaries) was added for the
  remaining single-step spikes. 1.3 (CG at the cap): with the switch the CG converges; one
  control run with `max_iterations=1000` (E 480 seed 1, switch off) is in
  `diag-e480-s1-cg1000` to rule out the solver tolerance as the cause.
- 1.2 (locked nascent couplings as a second lag channel): not pursued after the screen passed;
  noted as a caveat.
- 2.4 (megathrust cap on the rigid convergence): fixed — with the switch the pair's cap
  applies to the material convergence (rotation plus last deformation), in the Picard
  iteration and in `bending_pair`.
- 2.6 (coupled loop under-tested): the unit test now iterates the torque balance and the sheet
  30 times (megathrust on, the default) and requires the material convergence to settle
  within 5 % over the last 6 iterations.
- 3.2, 4.4, 4.5, 4.6, 3.4: taken into the criteria and runs above. 4.1: see the run table.
- 3.3: the panic stops the viewer and the web worker too (better than a hang); said in the PR.

## 6. Evaluation
Independent subagent evaluation of the results (re-derive the key numbers from the logs, look
for bugs in the diff) in `evaluation.md`, then `results.md`, then the PR to main.

## 7. Changes after the plan was fixed (post hoc, reported as such in results.md)

- Fixed-drag n(Q) reference with the switch (1450/1550 °C, 4 × 300 Myr each, 8 runs): needed
  to read the derived arm's n(Q) against the current main (#279's base was an older commit).
- B had 2 / 8 unstable → extended to 16 seeds as pre-stated; 4 / 16 (3 panics through the
  speed limit at single-step spikes of 5–10-cell plates). Rule added afterwards: plates
  smaller than the capture size are slowed to the speed limit instead of stopping the run
  (no effect below the limit); the 3 panicked seeds re-run (identical state hashes up to the
  spike). With it 2 / 16.
- Run total 86 instead of 67.
