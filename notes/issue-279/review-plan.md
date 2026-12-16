# #279 plan review (independent)

Reviewed: `plan.md`, `drag.py` (ran it, plus extra checks), the uncommitted
`src/tectonics/lithosphere.rs` (the draft of `column_drag`), `dynamics.rs`, `mantle.rs`, `sheet.rs`,
`mod.rs`, and the #208 step-2 notes. I judged by physical plausibility for an Earth-like planet; grid
effects are accepted.

## Verdict

The physics is sound and the headline holds: **the derived drag is classical**. Worked out, the
column law behaves like a plain Arrhenius law with an **effective E of 286–290 kJ/mol** (drag 0.098
against 0.087 at 1550 °C). I agree with the direction. Two things are weak:

- **The runaway.** It is the *expected* outcome, not a contingency: the classical bracket lost 1 of 8
  seeds and had a sheet episode at 119 cm/yr. The test plan cannot reliably catch it (300-Myr
  sweeps, checks on 50-Myr snapshots).
- **The plume traction.** It is left in a state that contradicts the issue's own consistency
  requirement.

## Blocking

**B1. Stability testing must target the expected runaway, not wait for it.**
- The derived drag at the starting mantle (T_p ≈ 1600 °C) is 0.061 (classical 0.051).
- In the classical bracket, seed 5 failed at 402 Myr, after the sheet had been running away since
  350 Myr (`results-merged.md`, "The drag-on bracket"). The plan's fixed-mantle sweeps last 300 Myr
  and stop at 1550 °C. The evolving runs pass through the hot phase only once, in their first
  ~400 Myr. The "20 cm/yr mean speed" check runs on 50-Myr snapshots, and the 119 cm/yr
  sheet-rms episode (merged seed 6, 250 Myr, recovered) would pass it.
- Proposed additions, before or alongside the 16-seed runs:
  - a fixed-mantle stability arm at **1600 °C, ≥ 500 Myr, 4–8 seeds**, derived drag;
  - stability criteria read from the **per-step log**, not from snapshots: plate `max` speed and
    `RMS of plates` (`src/main.rs:1065–1080`), sheet `speed rms/max` and `unconverged`
    (`src/main.rs:1640–1660`);
  - set thresholds before the runs, e.g. sheet rms > 10 cm/yr, plate max > 50 cm/yr, more than
    N unconverged solves per 100 Myr. Count a seed as unstable if it crosses one, even if it
    recovers.
- Candidate feedbacks to check first if it blows up. These are concrete code paths whose relative
  weight grows as ~1/drag; none is a tuning knob:
  1. **The lagged boundary-coupling torque.** `dynamics.rs:404–446` feeds the last sheet solve's
     deformation into the torque balance explicitly, with `k = 0.5 · params.basal_drag · width`.
     That is the *unscaled* drag, while the implicit restoring term is the scaled `c·A`. The gain
     of this explicit lag grows ~10–16× in a hot mantle. Same for `k_shear` in
     `sheet.rs:707–716`. An explicit lag whose gain approaches 1 is the classic way to oscillate
     and then diverge.
  2. **Power-law softening in the sheet with only the (now weak) drag as restoring force**
     (`sheet.rs:896–925`; `stress_exponent`, `max_softening`, floor `min_viscosity`). Deformation
     speed ∝ force/c once the viscosity is at its floor.
  3. **`rigid_viscosity` is defined against c ≈ 10¹⁵** (`sheet.rs:82–84`, "would deform over
     more than ~3000 km"). With c × 0.06, the deformation length √(η/c) grows ~4×, so more samples
     enter the coupled solve. The drag-on bracket had 7.8 unconverged solves per run.
- Keep "no floor on the drag" (a floor would be tuning). A fix in one of these numerical paths is
  not tuning, though, and should be allowed in this issue.

## Should

**S1. Plume traction (§1.5): the plan contradicts the issue's own rule.**
- The issue asks for "traction ∝ η but flow speed ∝ 1/η". For a *buoyancy-driven* flow, that makes
  the traction independent of η, and the plume flow is exactly that kind of flow.
- In `mantle.rs`, the plume flux is prescribed (`plume_flux`, `Plume::flux`, l.197–202) and does
  not depend on η. In `dynamics.rs:347` it enters the traction as `c·v_m`. Its push on the plates
  therefore falls ×0.06–0.1 in a hot mantle, a hidden ∝ η driving force.
- Minimal consistent change: use the *unscaled* coefficient for the plume part of `v_m`
  (equivalently, plume velocity / drag inside the traction), and leave the plume flux for
  volcanism unchanged. This needs `mantle.rs` to return the slab part and the plume part
  separately (`velocities`, l.434).
- Direction: it adds driving force in a hot mantle, which is more classical and raises the
  runaway risk (B1). If it stays out of scope, at least measure the plume traction's share at
  1350 and 1550 °C (a power-budget line as in `korenaga-vs-model.md`) and state it in the PR.

**S2. The slab return-flow argument (§1.5) is right. Add the loop-gain reasoning.**
- `downwelling` is an EMA of the subduction rates (`mantle.rs:395–404`, `slab_memory` 100 Myr),
  scaled by `return_flow_fraction` 0.5 (l.424). It is kinematic, so traction ∝ c is consistent.
  Making it ∝ 1/η would double-count the slab buoyancy, which is already applied as slab pull.
- Positive feedback (plates → subduction → v_m → traction): in the drag-dominated limit the loop
  gain is ≈ the return fraction × geometry < 1, independent of c. It is also lagged by the EMA.
  With a weaker c its share falls relative to the slab forces. So it is not a new runaway path.
  Say this in the plan.

**S3. The headline lever is E, not the residue. Test it.**
- The derived law is effectively Arrhenius with E_eff ≈ 288 kJ/mol. Over the literature range of
  E (140–480), the drag at 1550 °C spans 0.36 to 0.025, which dwarfs every other parameter.
- The plan names E as an open lever but does not run it. I recommend one fixed-mantle arm at
  1550 °C with **E = 140 kJ/mol for the drag only**. Expose a drag-only activation parameter; do
  not change `ASTHENOSPHERE_ACTIVATION`, which also sets the slab resistance. That is the most
  Korenaga-leaning value the literature supports ("lean Korenaga where open"). E = 480 would be a
  useful stress test for B1.
- On the linearisation, which the plan states correctly: the plate driving forces (slab pull,
  ridge push) are close to fixed *stresses*. A dislocation-creep asthenosphere linearised at fixed
  stress keeps its full E (~480), which is more classical. The fixed-strain-rate value E/n ≈ 140
  is the less natural choice for this balance. So E = 300 is a defensible middle, and keeping it
  for consistency with the slab resistance (same η) is justified. HK03 wet diffusion creep is
  335 ± 75, so 300 lies within that range.

**S4. The residue-offset claim (§2) has the right number but imprecise reasoning.**
- My checks give these ratios of derived to no-residue drag at 1550 °C:

  | | V* = 2 | V* = 5 | V* = 11 cm³/mol |
  |---|---|---|---|
  | z_b = 200 km | 1.34 | 1.41 | 1.58 |
  | z_b = 410 km | 1.09 | **1.17** | 1.41 |
  | z_b = 660 km | 1.05 | 1.14 | 1.41 |

  "~15%" is right for the central values; the full range is 5–60%. Neutral would need ×10.
  For drag 1 at 1550 °C the asthenosphere must be ~12× drier (`asthenosphere_water` ≈ 0.08).
- The mechanism is not mainly "the shear zone moves down 50 km". With E = 300 and V* = 5, the
  column's fluidity is spread over **~130–300 km even today**. Quartile depths of ∫dz/η:
  - 1350 °C, 60 Myr: 167 / 219 / 290 km;
  - 1550 °C, 60 Myr: 185 / 234 / 301 km.

  The residue (62 → 116 km, plus the 50-km ramp) only removes the top of an already deep, broad
  weak zone. The median moves 15–45 km. Rephrase this, because it is what makes the conclusion
  robust.
- Fix the comment at `lithosphere.rs:110–113`. It says 300–660 km agree "within 1%"; they give
  0.101 / 0.098 / 0.095, i.e. ±3%. The plan's "deeper layers irrelevant (checked)" is likewise
  only true to ~3% at V* = 5, and not at V* = 2.

**S5. The base arm should be the branch commit with the flag off**, or verify the state hash
against main b4b1c64. Otherwise branch-only changes (new params, the reference short-cut) are
untested confounds.

## Could

- **C1. The prototype does not match the plan.** `drag.py` averages ages 5–115 Myr uniformly;
  plan and code use a triangular distribution over 0–180 Myr. The results differ by < 1%
  (0.0975 vs 0.0981 at 1550 °C). Update `drag.py` so it reproduces the table it is cited for.
- **C2. Half-space geotherm without the model's plate cap** (`FULL_THICKNESS_AGE` = 100 Myr):
  capping the ages at 100 Myr changes the factors by ≤ 1% (0.098 → 0.099). Fine as is. A hot-mantle
  age distribution (mean ~30 Myr) would give 0.088 instead of 0.098; not using the run's own
  distribution is justified.
- **C3. Missing physics. None of it flips the direction:**
  - partial melt below the residue (weakens a hotter asthenosphere further: classical);
  - Poiseuille / channel flow (Höink & Lenardic) and plate-size effects: the pressure gradient of a
    kinematic channel flux scales ∝ η, so the traction keeps the same η scaling; plate size is
    irrelevant at 110-km cells;
  - grain growth in a hotter mantle (stiffer diffusion creep): Korenaga-leaning, but
    speculative and much smaller than ×10.

  One line each in the plan is enough.
- **C4. Water lever (Q5): leaving `asthenosphere_water = 1` is right.** There is no mantle water
  reservoir (#235 is open), and the history is contested: Korenaga argues for net regassing from
  a drier Archean mantle, others for a wet early mantle. A physically grounded in-model proxy
  (melt-processed fraction minus regassing) *is* #235. Tying the water to T_p or time would be
  forcing. The planned sensitivity arm at 0.3 (drag ~0.3–0.4 at 1550 °C) is good; report the
  ~0.08 needed for neutral alongside it.
- **C5. The drag factor is already logged** (`src/main.rs:1353–1365`, "drag ×"), so the plan's
  "if it is not there" is resolved.
- **C6. Unscaled regularisations** (`dynamics.rs:375`, 1e-6; `sheet.rs:1051`, 1e-3 ×
  `params.basal_drag`): at drag 0.06 the sheet's anti-spin term reaches ~1.6% of the drag.
  Harmless, but scale it with the drag if B1 points at the sheet.
- **C7. Tests.**
  - The planned limit test holds: with V* = 0, γ = 0 and no residue, the law gives 0.0865 at
    1550 °C against Arrhenius 0.0873 (< 1%), so the 2% tolerance is fine.
  - Add `asthenosphere_water = 0` (allowed by `set`, l.292): finite and > 1.
  - Add a test that `derived_drag` stays positive, finite and continuous across T_p = 1120 °C,
    where the residue thickness `dry` reaches 0.
- **C8. Cost.** `derived_drag` evaluates 2 × 18 × 205 exp per `Coupling::new` (per step):
  negligible. Optionally cache the 1350 °C reference.
- **C9. Arms.** A third evolving arm (`drag_viscosity=1`) is not needed. A 1550 °C fixed-mantle
  sweep of it on the same commit (4 seeds) would place "derived" against "classical" cheaply,
  since they differ by only ~12% in drag. 16 seeds × 2 arms × 1000 Myr is justified by
  stability, not by power: 8 seeds already gave Holm 0.031.

## Answers to the seven questions, in brief

1. **Couette series integral:** sound for a linear drag with a kinematic v_m at the column base.
   None of the missing physics changes the direction: Poiseuille has the same η scaling;
   power-law creep linearised at fixed stress is more classical; melt is classical; grain size is
   small.
2. **Parameters:** defensible. E = 300 kJ/mol is justified (same η as the slab resistance) but is
   the dominant uncertainty, so test E = 140 (S3). The other values are standard:
   - V* = 5 cm³/mol, W = 100, r = 1;
   - γ = 0.4 K/km;
   - z_b = 410 km;
   - the dehydration ramp from the dry solidus up to the wet solidus 50 km deeper (HK96, K06);
   - the triangular age distribution over 0–180 Myr.
3. **Residue offset:** ~15% is correct for the central values (range 5–60%). The reason is a
   broad, deep shear zone that already lies mostly below the residue, more than a downward shift
   (S4).
4. **Traction:** right for the slab part (kinematic, gain < 1). Wrong to leave the plume part,
   given the issue's rule (S1).
5. **Water:** keep it at 1. #235 is the grounded route; keep the 0.3 sensitivity arm.
6. **Runaway:** for rigid plates, the linear SPD system bounds speeds at ∝ F/c (~10–16×; the
   megathrust cap and initiation resistance are plastic and add no velocity-proportional
   resistance). The likely paths to divergence are the unscaled, lagged sheet coupling, the
   softening sheet and the rigidity threshold (B1). Test it with a long 1600 °C fixed-mantle arm
   and per-step thresholds.
7. **Design:** primaries and Holm are fine. Add the 1600 °C stability arm, the E = 140 arm and the
   per-step criteria. Run the base arm from the branch.
