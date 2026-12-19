# Review of plan.md (#219, true polar wander)

Independent review against main f457382, the notes in this folder and my own derivations. I
did not build or run the model. I ran `diag/kernels2.py` (and a variant of it) with python3.

## Verdict

The plan is sound in its core and can be implemented after the corrections below. The physics
is right: the sign chain, the equation of motion, the exact integrator, the direction of the
frame rotation, and the 2×2 self-gravitation system as written, which matches the script. Design A is
the right choice, and its inventory of world-frame state is nearly complete. The weak parts are
three:

- the start of a run: the primed mantle is misaligned with +z, and the early mantle is hot;
- two tests that are not well posed as written (5 and 7);
- acceptance criteria that are calibrated on Phanerozoic Earth or cannot be falsified.

None of the findings changes the design.

## Findings, by severity

### 1. (High) The first steps carry a large, fast, artificial reorientation

**What.** With `mantle.steady_start` on (default, `mantle.rs:179`), `prime` fills all four slab
stages at the first `end_step` with the steady-state mass of the initial trenches. Their
orientation relative to +z is random, because the initial geography is generated without
regard to the spin axis. At the first pending rotation, `e₃` is therefore typically tens of
degrees from +z, and the pole runs to it at close to the speed limit. The plan does not
mention this transient.

**Evidence.** The speed limit is `Δ/(2TB)`. At the start, the mantle is at 1550 °C
(`thermal.rs:174`), so `coupling().viscosity` = exp(300 kJ/mol / R · (1/1823 − 1/1623)) ≈
0.087 and `T` ≈ 2.6 kyr. The 13.2 h day makes `B` 3.3 × B₀. For an Earth-like
`Δ/B₀ = 0.014`, the limit is 0.014 / 3.3 / (2 × 0.0026 Myr) ≈ 0.8 rad/Myr ≈ 45°/Myr.
Even for `Δ/B₀ = 0.003` it is ~10°/Myr. So a 30–90° swing happens in the first ~2–10 Myr:

- Every cell then moves at several m/yr. The substep count of those steps grows ×30–50
  (`begin_step`, `mod.rs:1447–1458`).
- The climate sees its latitudes jump. The time-mean rate metric (section 9) and "total
  wander" are then dominated by an artefact of the initial condition.
- The offline estimate hides this: it starts `n = +z` and drops the first 100 Myr
  (`tpw_offline.py`, `summarise(skip=100)`).

**Fix.** Decide this explicitly in the plan. I recommend aligning the start, in the spirit of
#213's steady start: a planet that existed before epoch 0 would already spin about `e₃`. After
`prime`, set the first pending rotation to the full rotation that takes `e₃` to +z (sign
chosen towards +z). Apply it over the substeps of step 2 like any pending rotation. That costs
one expensive step and no new mechanism. Log it as "initial alignment" and keep it out of
the rate and path statistics. If `steady_start` is off, the mantle starts empty and nothing is
needed. Whatever is chosen, the metrics in section 9 must exclude the alignment, and the
results must report it.

### 2. (High) Test 5 cannot be run as written

**What.** "A `Simulation` on a small mesh with the switch on, no trenches feeding the mantle,
one slab cell loaded … step it … compare with `tan θ(t)`" has four problems:

- **The load changes with time.** `MantleFlow::step` moves mass out of each stage every step
  (`mantle.rs:321–333`, residences 13/45/67/74 Myr), so `Δ` and the stage kernel change. The
  analytic law assumes a constant `E`.
- **The steady start interferes.** With `steady_start` on, `prime` overwrites the slab state at
  the first `end_step`.
- **The trenches feed the mantle.** A `Simulation` with plates has trenches and ridge push; the
  plates move and deposit slabs. Nothing in the plan freezes them.
- **"Within the one-step delay" is too vague.** The discrete scheme is exact with a shift: the
  pending rotation of step k is applied during step k+1, and `E` is recomputed in the rotated
  frame. The angle after N steps is therefore exactly `f^(N−1)(θ₀)`, with `f` the analytic
  one-step map. The test can be exact to round-off.

**Fix.** Split it:

- **5a (unit, no `Simulation`).** Use `MantleFlow` and the new `PolarWander` state. Set the
  stage residences to `f64::INFINITY`, which makes `leave = 1 − exp(−0) = 0` with no new hook.
  Turn the steady start off and the plumes off (`plume_interval = ∞`). Put one load in stage 2.
  Loop "compute pending rotation → `mantle.rotate` in k substeps". Assert that the world
  position of the loaded cell follows `tan θ_N = tan θ₀ · exp(−(N−1) Δ dt/(TB))` to
  ~1e-10. Keep the "twice the mass" and "Ω ×2 → 4× slower" checks here.
- **5b (integration).** Use a `Simulation` with the switch on and a prescribed pending rotation
  (a `#[cfg(test)]` setter). Assert that after the step every plate's rotation changed by
  `delta_tpw · delta_plate` and the mantle frame by `delta_tpw`. Equivalently, compare
  `frame⁻¹ · plate.rotation` before and after against the plate's own `quat(ω dt)`, to ~1e-12.

Say which hooks are allowed (`#[cfg(test)]` setters only).

### 3. (Medium) Test 7 is circular, and §3.7 overstates the conservation

**What.**

- **The comparison is circular.** Test 7 compares a prescribed-rotation run with the spread
  "between two different prescribed rotations". If the rotation path is wrong in both, the
  test still passes.
- **"Forced to zero afterwards" is unclear.** It is not stated what is forced to zero, or when.
- **The test mesh misses the production path.** `small_planet()` uses `icosphere(3)`
  (`planet.rs:2601`), so the evaluation grid is `min(4, 3) = 3`. That differs from the slab
  grid (4), so the symmetric `slab_field` path that production runs use (mesh 6) is never
  exercised.
- **The conservation claim is too strong.** §3.7 says crust is "untouched by a rotation of the
  frames". The samples are, but `resolve_ownership` resamples at every plate boundary.
  Plates that do not move relative to each other still have local grids that are not aligned
  with each other. A common rotation therefore changes their nearest-vertex claims
  independently and produces overlaps (`choose_overriding` → a loser that is consumed) and
  gaps (filled with new crust) where today there are none. The issue asks for exactly this
  ("the resampling onto the grid has to stay mass-conserving").

**Fix.** Replace test 7 with a direct measurement of the resampling artefact of a pure common
rotation:

- **Setup.** Freeze the plates (`#[cfg(test)]`: zero `angular_velocity`, no sheet velocity, no
  events or erosion; or call `move_plates`/`resolve_ownership` directly). Apply a common
  rotation of, say, 10° in half-cell substeps. Count:
  - the gap fills and consumed samples (`gap_statistics`, ledger terms);
  - the crust mass created and destroyed per degree of rotation.
- **Assertion.** The ledger closes to round-off. Record the per-degree artefact rate in the
  notes; it is the number the evaluation scales by the TPW path length.
- **Exact check.** Rotate by a symmetry of the icosphere: 72° about one of the 12
  original icosahedron vertices, which `SphereMesh::icosphere(n)` maps onto itself. Then
  `owners` must be an exact permutation of the old owners, provided the substeps pass through
  intermediate angles without events. Without that, the test has no fixed point.
- **Mesh.** Use a mesh with subdivisions ≥ 4 for the mantle-frame tests (test 6), so that the
  symmetric `slab_field` path is covered.
- **Wording in §3.7.** Rewrite it: "samples untouched; the extra grid-relative motion
  resamples plate boundaries; booked by the ledger; size measured per degree in test 7".

### 4. (Medium) Acceptance criteria calibrated on Earth or unfalsifiable

- **The rate band is Earth's.** "Time-mean per seed within 0.05–1.5°/Myr" is the
  Phanerozoic range. The evaluation covers epoch 0–1000 Myr (4.0–3.0 Ga), with a mantle at
  ~1550→~1450 °C (`T` × 0.09–0.3) and `B` × 2–3.3. By the plan's own physics, rates several
  times Earth's are expected and plausible (Rose & Buffett 2017, cited in research.md 2.3).
  The criterion would fail a correct implementation. Make it "report; explain against the
  model's own `Δ` and `TB`". If you keep a hard check, make it the integrator property
  "per-step rate ≤ (λ₃ − λ₁)/(2TB) of that step", which is a unit-test property anyway.
- **The offline comparison cannot be met.** "Offline estimate … reproduced within a factor
  1.5 for the same seeds' mantle" is impossible: with TPW on, the runs diverge chaotically
  from the off-runs whose `TPWDIAG` lines fed the offline estimate. Compare distributions
  (median and p95 over the 8 seeds, after excluding the alignment of finding 1).
- **The lag criterion is ill-posed.** "Lag … must not grow without bound" cannot be falsified
  over a finite run. "Mean ≈ T_i × rate of e₃" is undefined near `λ₃ ≈ λ₂`, where `e₃`
  legitimately jumps by 90° (inertial interchange) and the lag is legitimately large. Replace
  it with "lag ≤ X° whenever `(λ₃ − λ₂)/(λ₃ − λ₁) > 0.2`; report the rest". Or simply report the
  lag distribution against `T_2 = TB/(λ₃ − λ₂)`.
- **The slab-girdle metric has no off arm.** "≈ 1/3 without TPW" has no data: the baseline is
  main and has no slab moments. A sharper on-arm-only metric is the angle between `e₃` and +z.
  Without TPW it is that of a random axis (mean 1 rad ≈ 57°); with TPW it should be a few
  degrees. Or log the slab-mass sin²φ with the switch off on the branch, which costs 8
  off-runs that are counted already if the baseline cannot be reused.
- **The climate criterion should be "report".** "No snowball or runaway that the baseline
  does not have" could fail for a real effect of TPW: moving land to a pole is one of the
  proposed triggers. Make it "report and explain".

### 5. (Medium) Runtime acceptance and fallback contradict each other

**What.**

- Section 9 says "accept up to +30% wall time. If more, apply section 11's fallback". Section
  11 says there is no safe fallback, and that splitting the rotation from the substeps "is
  **not** to be tried without asking".
- The estimate "+10–40% of the tectonic part" assumes ~1°/Myr. Finding 1 and the hot early
  mantle make episodes of 5–40°/Myr plausible. The substep count rises in proportion
  (`begin_step`: `max |(ω + w/dt) × r| dt / (0.5 · edge)`).

**Fix.**

- Replace the fallback sentence with: "If more than +30%: report the distribution of substeps
  per step and the TPW rates that cause it, and ask Sebastian; do not change the substep rule".
- Add the substep count per step (median, p99, max) to the screening (stage 1) metrics, so
  that this shows up after 300 Myr and not after 1000.

### 6. (Low–medium) The self-gravitating kernel mixes two values of g at the CMB

**What.**

- **The inconsistency.** In `kernels2.py::geoid_sg`, the CMB deflection by stress is converted
  to mass with the surface gravity: `sc0 = −K_c (r/r_c)²`, where `K_c` is a share of the load's
  weight under constant `g`. The equipotential term of the same boundary uses
  `g_c/g = 1.089`. Physically, a boundary stress σ deflects the CMB by `σ/(Δρ_c g_c)`, so the
  stress sheet is `−K_c (r/r_c)² · g/g_c` if the load's weight is taken at `g`. The two
  choices differ by 10–27% in the kernel. With `sc0` divided by 1.089, `G_2` goes from −0.073
  to −0.061 at 660 km, from −0.236 to −0.211 at 1500 km, and from −0.157 to −0.115 at 2500 km
  (default layers).
- **What is correct.** The 2×2 system in plan §3.2 transcribes the script correctly (I checked
  both rows term by term with l = 2). The sheet potentials, `k = 3/((2l+1) ρ̄)`, the CMB
  potentials `k r (r_c/r)^l`, `k r_c^l σ_s` and `k r_c σ_c`, and `ρ_s = 3300` are all correct.
  `ρ_s = 3300` holds under oceans too, because sea surface and sea floor both follow `N`.
- **Why it matters for the implementer.** The plan says "port that, do not re-derive", which
  would carry the inconsistency into the model.

**Fix.** Pick one convention: either `g_c/g = 1` throughout (a constant-g model, consistent
with the propagator), or `g_c` in both CMB terms. State it in the module doc, and recompute
the test-1 acceptance values (−0.236, −0.366, the four stage means) for the convention chosen.
The direction of the result is unaffected; the rate changes by ≲ 25%, inside the factor-2
uncertainty that the plan already states.

### 7. (Low) Smaller correctness and specification gaps

**Code changes**

1. **`K_c` needs no new tracking.** `Pair::surface_stress` is already tracked through
   `orthonormalise` for every pair, including `from_cmb`. There it is the stress at the pair's
   starting boundary, the CMB, initialised `[0, 1]` (`kernels.rs:55–94`). So
   `K_c = −(below.surface_stress · [c[2], c[3]]) · r_c / r²`. Say so, and rename or re-document
   the field ("stress at the starting boundary"). The sign and normalisation agree with the
   script (`K_c` → 0.995 at 2880 km; I checked both).
2. **Name clash in step 3.** Step 3 calls `slab_inertia(&stage_kernels, …)`, but
   `stage_kernels` is the existing surface-kernel function. Use `stage_geoid_kernels`, as in
   step 1.
3. **Rotation rate when nobody sets it.** `set_rotation_rate` is "called by Planet before
   begin_step", but `Simulation::step` (`mod.rs:1426`, used by tectonics tests) never calls it.
   Define the default (ratio 1, or `Rotation::of_run` from a day-length parameter in
   `TectonicParams`) and the time at which `B` is evaluated (the end of the step, as `end_step`
   uses it).
4. **Which mantle temperature sets `T`.** `evolve_mantle` runs after `mantle.step` in
   `end_step` (`mod.rs:1693`). Say whether `T` uses the coupling before or after it. I suggest
   before, i.e. the step's own temperature, like `resolve_ownership`.
5. **Where the substeps get `w` and the step's `dt`.** Snapshot `w` and `dt` into
   `TectonicStep` at `begin_step`, so that a pending rotation written by this step's
   `end_step` cannot leak into its own substeps, and so that a step taken in parts is
   unambiguous.
6. **`E = 0` must be safe.** With no slabs (steady start off at t = 0, or a stagnant planet),
   Jacobi must skip zero off-diagonal pivots instead of dividing by them. Add a test:
   `E = 0` gives no rotation and no NaN.
7. **Test 4's start angle.** "θ₀ = 90° − 10⁻⁶" does not say degrees or radians, nor how long
   to run. With `cot θ₀ ≈ 10⁶`, arrival needs `Δ t/(TB) ≳ 20`; give that time.

**Tests and UI**

8. **Steps taken in parts.** §8 mentions them, but the test list does not. Add
   `steps_taken_in_parts_end_alike` with the switch on and a nonzero pending rotation.
9. **Test 6 tolerances.** `velocities` on the world-fixed evaluation grid with rotated sources
   is not exactly "the rotated vectors": the sampling to the nearest coarse cell differs.
   Give a tolerance, e.g. relative rms < 5% on a smooth field.
10. **Hiding the panel row.** "The two values are 0 and the row is hidden when off" cannot
    tell "off" from "on and at rest". Use NaN for off, as `water_lost` does
    (`global.rs:71–74`).

**Documentation and inventory**

11. **The claim that no tectonic process depends on latitude.** §2 says "No tectonic process
    depends on latitude". Nearly true, but `plume_sections` builds its east/north basis from
    `DVec3::Z` (`breakup.rs:1362`). It is only an orientation of the section arms, and TPW
    does not change it in a meaningful way, but the claim should say "apart from the basis of
    the plume section arms".
12. **Stale `ForceBalance` vectors.** `ForceBalance` (`dynamics.rs:88–97`, normals and
    `mantle_velocity` per world cell) is computed in `begin_step` and read again by
    `plate_events` in `end_step`, after the step's TPW rotation. It is stale by at most one
    step's rotation, the same kind of staleness that plate motion already causes. Note it in
    §3.5's list as "no change".
13. **`LipEvent.position` doc.** It says "mantle frame" today (`volcanism.rs:170`). The plan
    correctly re-documents it as a world position at the time of the event. Its reader,
    `activity.rs:505`, draws footprints for `LIP_PULSE` after the event; the error is ≤ a few
    steps of TPW. Fine.
14. **Ground-attached state outside tectonics.** The inventory should be checked once more
    against `TemperatureModel` (`snow`, `snow_albedo`, `warmest_season`,
    `temperature.rs:692–698`), the ice-sheet fields (`temperature.rs:560`, if persistent),
    and erosion's `regolith`, `lake_depth` and `load_correction` (`erosion.rs:420–524`).
    Those that persist go into the "ground memories" metric.
15. **What `T` is scaled with.** `coupling().viscosity` is the asthenosphere's Arrhenius
    factor. The bulge's relaxation is controlled mostly by the lower mantle. Using one factor
    for both is a reasonable first choice, but document it. Note also that with
    `lithosphere.viscosity = 0` the factor is 1 (`lithosphere.rs:737–745`), so `T` stays at
    30 kyr in such runs.

### 8. (Low) Run count

- Stages 1–4 come to 48. The determinism checks (one seed twice, one `--web-math` seed), the
  debug-log run for substeps, and the stage-0 main reference are not counted. They are small
  but should be listed, so that the total stays inside the 48–60 cap.
- Stage 1 (8 × 300 Myr) repeats the first 300 Myr of stage 2. That is acceptable as
  screening, but use stage 1's results as the decision point for finding 5: substeps and
  runtime.
- The baseline `f457382-main-8x1000` exists in `~/baselines/INDEX.tsv` with the same args
  (`--duration 1000 --snapshot-interval 100 --cell-dump`). Reuse is fine if the branch base is
  unchanged.

## Checked and found correct

- **Sign chain.**
  - A point mass has inertia `m r² (1 − r̂r̂)`, with trace-free part `−m r² (r̂r̂ − 1/3)`. With
    the kernel, `E = −a² G m (r̂r̂ − 1/3)`; the `(r/a)²` of the load is inside `G`, and the
    sheets sit at `a` and `r_c`.
  - For `G < 0` the largest eigenvector is `r̂`, so the spin axis goes to the mass: slab
    graveyards go to the poles.
  - The degree-2 part of a point mass is exactly its trace-free inertia, so applying the l = 2
    kernel to it is exact.
- **Kernel values.** I reproduced the uniform-viscosity values (−0.064, −0.236, −0.366,
    −0.206 at 150/660/1500/2500 km), the values without self-gravitation (−0.143, −0.219) and
    the default stage means (−0.039, −0.082, −0.109, −0.059). With `STAGE_SAMPLES = 8` instead
    of the script's 16 they change by ≤ 1e-4. All are negative. `K_s → 1` at the surface and
    `K_c → 1` at the CMB.
- **Equation of motion.** `dn/dt = [En − (n·En)n]/(TB)` is gradient ascent of `n·En` on the
  sphere, so the pole moves towards the maximum-inertia axis. Linearised, it gives
  `T_i = TB/(λ₃ − λ_i)`. At angle θ the speed is `Δ sinθ cosθ/(TB)`. The speed is at most
  `(λ₃ − λ₁)/2 /(TB)` for any `n`.
- **Exact integrator.** `n(t) = e^{At} n₀/|e^{At} n₀|` satisfies the equation identically
  (differentiate). Scaling by `exp((λ_i − λ₃)Δt/(TB))` is the same up to normalisation. Since
  `e^{A}` is positive definite, `n'·z > 0` always, so the hemisphere rule never triggers.
- **Check values.** Tsai & Stevenson: 0.003/(2 × 0.036 Myr) = 0.0417 rad/Myr = 2.39°/Myr. `B`
  scales as `(24/13.2)² = 3.31`. `M a²` = 2.424e38 kg m². 1°/Myr = 11.1 cm/yr. The
  viscosity factor at 1500 °C is 0.152.
- **Direction of `R`.** A rotation about `n' × z` by ∠(n', z) takes `n'` to `z`, so the
  material under the new axis comes under +z. Premultiplying `Plate::rotation`
  (local → world) and `frame` (mantle → world) is correct. Applying `quat(w·dt_sub/dt)` in
  every substep composes exactly to `quat(w)`, because the axis is the same.
- **The one-step delay.** `E` is recomputed each step in the frame that already contains the
  previous rotation, and `n = +z` again. Nothing is double-counted; the delay is a pure time
  shift and cannot overshoot.
- **The world-frame inventory of design A against the code.**
  - `resolve_ownership` does not read the old `owners`; `new_owners` is rebuilt
    (`boundaries.rs:433–470`).
  - Incremental matching checks `rotation_angle(matched_rotation, rotation) < edge`
    (`matching.rs:177–180`).
  - Polarity anchors are plate-local; `contact_sum` is reset per step.
  - `lookup_cache` and `TrackedCrust` are hints only.
  - `velocities()` is called in `begin_step` and its `mapping` cache stays world-fixed.
  - `dynamic_topography` is recomputed at the end of `end_step` after `mantle.step`, so
    crust and the mantle field do not move relative to each other through TPW.
  - Plumes are read in the world frame by `reheat_above_plumes`, `melt_strength_at`,
    `plume_sections` and volcanism, so rotating their positions in `rotate` is right.
  - `rift_plume` is compared with the plumes by dot product (`breakup.rs:718–722`) and
    rotated alongside them.
  - `new_plume` draws isotropically, so evaluating `downwelling_inflow` at
    `frame⁻¹ · candidate` keeps the RNG sequence.
  - `prime` runs while the frame is still the identity.
  - Plate velocities are recomputed from scratch each step (`dynamics.rs:831`). The common
    rotation never enters the torque balance.
- **Off = main.** The plan correctly warns that identity multiplications are not
  bit-identical and requires branching. The `interpolation` cache's staleness test must
  include the frame (the plan says so). The symmetric `slab_field` path stays valid because
  it runs entirely in the mantle frame.
- **State hash and codec.** Optional fields are hashed only when on (`planet.rs:1132–1161`).
  There is no saved-state format, only the history `VERSION` (24, `codec.rs:500`).
  `GlobalStatus` has `FLOATS = 26` (`global.rs:21`).
- **Step length.** The default `dt` is 1 Myr (`main.rs:114`), which matches the step
  assumptions in §3.4.
