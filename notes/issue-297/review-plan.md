# #297: independent review of plan.md (and the diff 44ba184..e4dbdb8)

Reviewer: independent subagent, 2026-12-17. Read: issue #297/#279, `notes/issue-279/{results,evaluation}.md`,
the plan, `git diff 44ba184 -- src`, `cell_forces`, `deform_plates`, `update_plate_velocities`,
`begin_step`, and the logs in `agent-scratch/runs/{repro-*,failfast-*,diag-*}`. No runs, no builds.

**Summary.** The implementation of `sheet.implicit_resistances` is correct (signs, frames,
coefficients, SPD operator, off state identical); the fail-fast is sound. The weak point is the
diagnosis. The trench mechanism is plausible by the numbers, but nothing localises the runaway
to trenches. The richer logs point at least as strongly to an unconverged sheet solve, tiny
plates and step-to-step flips of the lagged coupling. The screen will tell whether the fix
helps. If it does not, the plan has no pre-stated next step and no budget for one. The run plan
exceeds the cap (~66 against 48–60).

## 1. Diagnosis

**1.1 (should, high) The runaway zone is not localised. The logs show other candidates.**
The trench argument holds by the numbers. R ≈ 10²⁶ N·s/m per trench cell, against a drag
over a weak zone √(η/c) long. Under the weak drag that is ~36 cells × 10²⁴ ≈ 4 × 10²⁵ per trench
cell, so R dominates. At today's drag, 36 × 1.2 × 10²⁵ ≈ 4 × 10²⁶ dominates R. That fits "harmless
today, runaway when weak". But `failfast-e480-s1b/seed-1` (the only run with the full debug
line) shows:
- The sheet's CG hits `max_iterations = 200` in **104 of 116 steps**, from t = 0, with a residual
  of 1–11 × 10⁻³ (tolerance 10⁻³). An unconverged block-Jacobi CG on an operator this
  ill-conditioned (weak drag on the diagonal, viscosity at the floor) leaves its error in the
  smoothest modes: rotations of small blocks and plate-scale drifts of weak regions.
- `deformation` (max over active samples) reaches 10³–1.8 × 10⁴ cm/yr. In the same step,
  `sheet_max` (weak samples only) is 38–57 cm/yr. The spikes are at **rigid-block samples**
  (`block_rotation × r − frame × r`), not at weak trench zones.
- At the step that crossed 1000 cm/yr (t = 116), the fastest weak sample is on **plate 12 with
  6 samples** (force/drag 3 × 10⁴ cm/yr).
- In the repro run of the same seed, the rotation went 60 → 2391 → 74 cm/yr (t = 113/116/119) and
  2721 at 125, then ran away at 131. Seed 3 sat at 200–700 cm/yr for 40 Myr. These are
  intermittent, recovering spikes, not a monotone spin-up at a trench. At t = 111,
  `lag_correlation` = 0.15 and `lag_ratio` = 6.4, a step-to-step flip.

Before the screen is read, add three things to the debug output: the plate with the fastest
rotation (id, samples, boundary kinds, trench cells), the distance of the fastest weak sample
to the nearest trench, and the lagged torque of that plate split by coupling kind (shear,
nascent, collision, trench) against its drag torque. Re-run e480 seed 1 (1 run, already
known to spike at 116 Myr). That decides cheaply whether the trench mechanism is the one at
work.

**1.2 (should) Locked nascent contacts as a lag channel.** The nascent coupling is
`strength / lock_speed`. It is not scaled with the drag, and #279's ablation pA scaled only the
shear and collision couplings. At a locked contact next to a fast-deforming weak zone, the
lagged torque `−coupling · Δu·n` is ≈ strength × |Δu|/lock, up to 10³× the plastic strength. The
implicit block cancels it only if Δu is current. A small or weakly dragged neighbour then
rotates to copy the old deformation, and the deformation responds the next step. That fits the
dt = 0.25 result of #279 (much milder, so a numerical lag) and the flips in 1.1. The trench fix
does not touch this channel. The decomposition of 1.1 shows it.

**1.3 (should) Unconverged solves as a numerical control.** Given 1.1, one cheap arm decides
whether the instability is numerical: `sheet.max_iterations=1000` (or a looser cap with a stated
tolerance), on the e480 configuration, seeds 1 and 3. Also check whether default runs hit the
cap (count `unconverged` in an existing default log). If default runs converge and weak-drag
runs do not, that is a primary finding. #279 already saw unconverged solves pile up with the
10× floor.

**1.4 (nit) Frame-following inflates "rotation".** `angular_velocity += rotation * frame`
puts the rotation of the plate's largest block (≥ 20 % of the plate) into ω. A frame block with a
fast or near-pole rotation raises `max |ω × r|` over the whole plate, which drives both the
substeps and the speed limit, even when the material speed (ω × r + u) is moderate. Log the
fastest material speed next to the rotation, so a frame artefact can be told from a runaway.

**1.5 (nit) The other candidates in the brief.** The viscosity under-relaxation (geometric mean
over the last strain rate) damps, it does not drive. The crust-thinning weakening of stretched
continents is a physical positive feedback away from trenches, which this fix does not reach.
The fastest weak samples in s1b are mostly continental (`continental=true`), which favours an
interior or continental-margin zone over a trench. 1.1's distance-to-trench check covers it.

## 2. Implementation of `sheet.implicit_resistances`

**2.1 (ok) Signs, frames, coefficients.** Checked:
- In the torque balance, the force −k (u·d) d at R r gives the torque −k R (u·d)(r × d), the same
  sign as the implicit `outer(m, m)` blocks on the left-hand side.
- The suction cells are `boundary.other`'s (`owners == other`) and the torque goes to `other`.
  The sheet's `lagged_torque` uses `owners[cell].plate`, the same plate.
- The slab resistance and the rest of the bending act on `boundary.plate` against the mantle.
  The mantle and rotation parts stay in `cell_forces`. Only u is implicit, so nothing is counted
  twice.
- Without the megathrust: `bending_pair` is empty, `unwrap_or(bending)` makes the whole bending
  a pair, and it matches the pre-loop lagged term on `deformation[index]` (cell − neighbour).
- `boundary.normal` and `normals[index]` are the same vector.
- `deformation_velocity_absolute` (frame added back) is relative to the torque balance's
  rotation in both places.

**2.2 (ok) The CG operator.** A one-sided coupling adds `k d dᵀ` to its own node only. The
coupling term `s = k (u_b·d − u_a·d)`, scattered as −s on a and +s on b, is symmetric
positive semidefinite, and the drag keeps the operator definite. Rigid nodes created for trench
cells deep in a block get no edges within their own block. That is correct, and it is the
existing pattern.

**2.3 (ok) The off state.** The entries are refactored from `(index, …)` to `(cell, other, …)`
with the same arithmetic order: `(a − b)·scale`, then the dot product. `check_speed_limit` only
reads. The new statistics only read `sheet.velocity`. Bit-identity is plausible, and the state
hashes of the runs confirm it.

**2.4 (should) The megathrust cap ignores the deformation once the pair acts on the
material.** `pair_coupling` and `bending_pair` are set from the rigid convergence
(`convergence_of(ω_p, ω_q)`). With the switch on, the pair resists the material convergence
(rotation + Δu), so where Δu converges the transmitted force exceeds the cap. The nascent
contacts already add `deformation[index]·n` to their speed. Do the same for the megathrust
speed when `implicit` is on, or argue in the doc comment why not.

**2.5 (nit) The pair differs between the torque balance and the sheet.** With the megathrust,
the lagged pair and rest torques in the torque balance use the last iteration's `pair`. The
sheet uses `bending_pair = min(pair, megathrust_pair(final speed))`. `cell_forces` already had
this difference. It only shows up as a small rigid correction in the sheet's net-torque removal.
Use `bending_pair` in both places, or note the difference.

**2.6 (should) The coupled lag loop is only tested for 4 iterations.** The torque balance
(R implicit on ω, lagged on u) and the sheet (R implicit on u, rotations in the forces) form one
block Gauss-Seidel sweep per step on an SPD system. It converges, but at a rate of ~R/(R + D),
which tends to 1 as the drag D → 0. The split between rotation and deformation then settles
over many steps. Extend the unit test to 30–50 iterations and assert that the convergence
settles monotonically, without sign flips (the `lag_ratio`/`lag_correlation` idea). Cover the
megathrust path too: its lagged code path differs (2.4/2.5) and it is the default if
`megathrust_strength` is `Some`.

## 3. Fail-fast

**3.1 (ok)** A limit on the rotations only, at 1000 cm/yr (~180 substeps per 1 Myr step), with a
NaN-propagating fold and an explicit `angular_velocity.is_finite()` check, since `f64::max`
skips NaN. 0 disables the limit but keeps the NaN check. The transport assert
`largest < 0.5 · 10⁴` comes before `cycles` is computed and also catches NaN. Right.

**3.2 (should) A panic is not a hard fail of an arm.** The criterion is "≤ 1 seed over the
limits *and none hangs or panics*". One seed with a transient spike over 1000 cm/yr would fail
the arm, while a seed sitting at 900 cm/yr counts as one unstable seed. In e480 seed 1 a spike
of 2391 recovered to 74. Count a panic as an unstable seed. Any rotation over 1000 cm/yr is far
over the 20/25 cm/yr limits anyway.

**3.3 (nit)** The deformation is limited only through the transport cap. At one substep per
step that cap sits at ~5 × 10⁴ cm/yr, so a deformation-only runaway would run on, though
finitely. The stability criteria catch it. A panic in the GUI or web build kills the app
instead of hanging it: acceptable. Say so in the PR. A NaN that panics earlier, inside the
step (the old clamp), still gives the old message.

**3.4 (nit)** The limit is on in default runs, so a default run could now abort where main
would not. The risk is negligible (default runs reach ~20 cm/yr), but run D's main baseline on
this branch with the switch off (hash-identical) so that both arms share the limit, and register
it in `~/baselines` (`INDEX.tsv` is empty).

## 4. Runs and criteria

**4.1 (should) The plan exceeds the cap: ~66 against 48–60.** Cut C to 1450 °C only (4 runs, a
stability check in the issue's goal range) and defer the n(Q) fit to the follow-up that asks the
classical-vs-Korenaga question. #297's goal is stability, and the issue only says that stability
then *lets* n(Q) be tested. That saves 8 runs, ~58 in all. If the fix holds, note that it
strengthens the bending-limited regime, which leans Korenaga-wards by physics, not by forcing.
That is worth stating as an expectation, not as a target.

**4.2 (should) No pre-stated gate after the screen.** State the go/no-go for the screen, for
example ≤ 1/4 unstable per arm. Name `repro-classical` and `repro-e480` (same seeds 0–3,
snapshot times matched at 10 Myr; theirs are 5 Myr) as the paired off controls: 3/4 and 4/4
unstable. State what happens on a fail: 1.3's numerical control, then lever (b), with run
counts reserved inside the cap.

**4.3 (should) The order of the further levers.** (a), viscosity floor and rigidity scaled with
the drag, is rightly called physically questionable and comes close to tuning. (b), the
semi-implicit or inner iteration, is what the dt = 0.25 result and the flips (1.1/1.2) point
to. Put (b) first, behind 1.3.

**4.4 (should) The pass threshold at 16 seeds is missing.** For example "≤ 2/16, none
hanging".

**4.5 (should) The default-unchanged criterion D gates on a metric the change targets.** The
switch acts directly on the deformation at trenches, so the sheet deformation RMS will likely
move by more than a seed SD by design. Make it reported, not gating, or pre-state its expected
direction. Keep the other 6 metrics with Holm.

**4.6 (nit)** Arm E (sheet off, 4 + 4 × 300 Myr) is cheap and answers the issue's proposal 4.
Keep it. #279's stability limits (mean 20, plate RMS 25 cm/yr) could, at 1600 °C, flag plates
that are fast but stable under a classical scaling. Unlikely at the expected 10–15 cm/yr, but
report the mean speeds next to the counts.
