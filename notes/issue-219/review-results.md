# Independent review of the TPW implementation and evaluation (#219)

Reviewed: `git diff dbd2696 -- src/` at 0ef2549, `results.md`, `eval/eval-1000.txt`, `eval/*.{py,sh}`,
the logs of `runs/on-1000` and `baselines/runs/3b5baa6-main-8x4000` (first 1000 Myr). No
builds or runs. My log analyses were small python scripts over the existing `log.txt` files
(`~/tasks/issue-219/tmp/review/{prod,sub,age}.py`). Framing: an Earth-like planet, not Earth;
grid effects at ~110 km cells are accepted if they are explained (#64).

## Findings, most severe first

### 1. (major, evaluation) Most of the ocean-age shift does not scale with the TPW path

`results.md` puts the ~10 Myr younger ocean floor down to the resampling artefact. The part of
the sea-floor production that comes from the artefact does scale with the path, and the
evidence for that is strong:

- Per 100 Myr interval (72 intervals, 100–1000 Myr, 8 seeds), the ratio created/kinematic
  correlates with that interval's TPW path increment at **r = 0.96**. Slope: +1.05 per 1 °/Myr.
  Intercept: 1.05, which is the off arm's level (1.02–1.26). The excess (created − kinematic)
  correlates at r = 0.97. Intervals with less than 10° of path have ratios of 1.11–1.18, the
  same as off.
- The excess is ~3.5 × 10⁶ km² of new sea floor per degree of TPW. That is the same order as
  the unit test's 0.5% of cells per degree.

But the **kinematic** production, the plates' own divergence, also changes, and the write-up
says it "moves much less":

- Per-seed means over 100–1000 Myr: on 4.05–4.58 km²/yr, off 3.46–4.24 km²/yr (+11%). On is
  higher in 7 of 8 seeds, with one tie. Mann–Whitney U = 59.5 of 64, p ≈ 0.003.
- It does **not** follow the path: within seeds, corr(Δpath, kinematic) = 0.06. Per unit
  ridge length the production is the same in both arms (~3.9 × 10⁻⁵ km²/yr per km). So the
  +11% is the +10% ridge length.
- Mean ocean age goes with the kinematic production. Across the 16 seed means,
  log age = 5.68 − 0.95 log k − 0.23 log(created/k), with a residual SD of 3.5%. Within each
  arm, age ∝ k^−1.2 (on) and k^−0.8 (off), with r = −0.90 and −0.83. Within seeds, age
  correlates with kinematic production at −0.75, but with the artefact excess only at −0.52.
- Decomposition of the on − off shift (Δ log age = −0.146): about −0.10 goes with the longer
  ridge system and about −0.04 with the path-scaled artefact. The two predictors correlate at
  0.62, so the split is rough, but the ordering holds.

So "a grid artefact that scales with the polar wander" explains roughly a third of the age
shift. The rest goes with a persistent +10% ridge length, more plates (33 vs 32), more trench
(+6%) and more collision length (+35%, IQRs overlap). Its cause is not established. It could be:

- an indirect, physical consequence (land at the equator → climate and erosion → GPE and
  forces), or
- a slow feedback of the artefact: 48% more "shared" fills and churned young crust change
  age-dependent forces and boundaries, or
- a bug I did not find (see 4).

The plan says such a shift "is a bug or a grid artefact to explain"; it is not yet explained.

**Action:** correct the attribution in `results.md` and in the PR text. Name the
kinematic/ridge-length shift as an open item. One cheap discriminator: an arm that applies the
same rotations with no physical cause. Rerun one or two seeds with the logged rotation history
replayed about random axes, or about the same axes with the land/climate coupling unchanged.
If ridge length rises with any common rotation, the cause is the grid; if not, it is physics
through land latitude.

### 2. (moderate, evaluation) Artefact mechanism: per degree or per substep?

TPW also raises the substep count. From the cumulative plate-matching passes per plate, about
2.7 substeps/Myr off and about 3.3 on (+22%). Off, the excess also correlates with substeps
(r = 0.67). The data cannot tell whether the excess is per degree of grid-relative motion or
per resampling pass. Both are grid artefacts, but the fix the write-up proposes ("limit gap
fills at ridges to the kinematic opening") only targets the first.

**Action:** repeat `a_common_rotation_keeps_the_books` at the same angle with quarter-cell
substeps. If the gap fills double, the artefact is per pass. This is a unit-test-sized check.

### 3. (moderate, evaluation) Runtime +26% is not a controlled number

The wall time comes from log timestamps on different GitHub VMs. The per-seed ratios on/off are
1.04, 1.14, 1.10, 1.16, 1.48, 1.88, 1.31 and 1.23: median 1.19, ratio of sums 1.27. Seed 5
(+88%) is probably runner noise or trajectory. The substep proxy (+22%) plus the per-step
rebuild of the interpolation weights makes +20–30% plausible, right at the 30% threshold.

**Action:** report it as "+20–30% (substeps +22%)" and report the substeps per step, as the
plan asks under "runtime and substeps"; `results.md` does not give them. If the number matters
for the decision, time a short window on tktie with paired local runs.

### 4. (minor, implementation) World-frame inventory: complete for state, two small leftovers

Checked against the code, these are consistent:

- plates (`turn·δ·rotation`, with `ω ← turn·ω`; the per-step composition is exact)
- the mantle: frame and plumes
- deposits, downwellings and plume births, through `to_mantle`
- `evaluate`'s downwelling sinks, through `to_world`
- the dynamic-topography interpolation, keyed on the frame
- `slab_inertia` and `slab_polarity`
- `rift_plume`
- the polarity `contact_sum`

Segment anchors, the sheet velocities and the matching hints live in plate frames, and
incremental matching stays valid because substeps include the TPW motion.

Not turned:

- (a) `ForceBalance.normals` and `mantle_velocity`, which the write-up acknowledges as stale for
  one step.
- (b) `LipEvent.position` in `volcanism.record`. `Simulation::activity` reads it for 3 Myr after
  emplacement, but only for the cell-info display (`viewer/cell_info.rs`). Up to ~1–5° of
  offset at the fastest steps.

**Action:** turn the recent LIP positions in `move_plates`, or note them as a display-only
leftover.

### 5. (minor, evaluation) The statistics include the initial-alignment interval

`analyze.py` time-averages snapshots 100–1000. Rate-type log lines at t = 100 cover 0–100 Myr,
which includes the 18–82° alignment at step 2 (first-interval ratios 1.34–1.99 vs
1.06–1.15 off). `production.sh` does the same. The effect is small: 100–1000 ratios are
1.26–1.54 against 1.29–1.55 reported. The IQRs use `statistics.quantiles`' default
(exclusive) method, which is fine but wider than the usual inclusive one at n = 8.

For age and new sea floor the "no overlap" conclusions survive a rank test: separation is
nearly complete, p < 0.01.

**Action:** start rate metrics at the 200 Myr line, or say that they include the alignment.

### 6. (minor, evaluation) Two plan criteria were not evaluated as written

- Lag: the plan asks for "time-mean within a factor 3 of `T_i ×` rate of `e₃`". Only lag ranges
  against the offline estimate are reported; there is no debug log.
- Substeps per step: see 3.

The lag is small (0.1–1.4°), and the equation's limit (30–40°/Myr) is about 100 times the
actual rates. So the pole follows `e₃` nearly adiabatically: the TPW is set by how the slab
distribution evolves, not by `T`. Two consequences:

- `polar_wander_relaxation` sensitivity runs are not worth spending.
- The path, which drives the artefact, includes back-and-forth of `e₃` (path/net = 2–8; seed 5
  near an inertial interchange, with lag up to 33°). That is physically plausible (Earth's TPW
  also oscillates), but it means artefact ∝ path, not ∝ net wander.

**Action:** state this in `results.md`.

### 7. (nit) Panel tooltip wording

`viewer/global.rs` says the "mantle's mass excesses (old sunken slabs…) lie towards the poles".
In this model the slabs plus the deflections they drive are geoid lows, and that is why they go
to the poles. "Mass excesses go poleward" reads as the textbook-opposite statement. It also says
"angle turned since the start", but `total` is measured from the post-alignment reference pole.

## Verified correct

- **Sign chain.** `E = −a² Σ G_s m (r̂r̂ − I/3)` with `G_s < 0` puts a positive weight on
  `r̂r̂`, so the slab direction is the largest eigenvector and slabs go to the pole. Matches
  plan §3 and the unit test. The geoid kernels match the reference script for uniform
  viscosity (−0.238/−0.369 self-gravitating). The default stage means are all negative.
- **Rate law.** `advance` is the exact normalised solution of `dn/dt = [En − (n·En)n]/(TB)` for
  constant `E` (the linear system's normalised flow), so it cannot overshoot.
  `rotation_to_pole` is the minimal rotation, with no spin about z. `T = 30 kyr × asthenosphere
  factor` and `B ∝ (Ω/Ω₀)²` are as decided. The logged bulge 3.4 × 10⁻³ implies Ω/Ω₀ ≈ 1.8.
  The debug assert on the equation's limit is present.
- **Frames.** `to_mantle = frame⁻¹·x` and `to_world = frame·x` are used consistently in
  `prime`, `step`, `new_plume`, `dynamic_topography` (plume sources in the mantle frame,
  interpolation weights built with `frame⁻¹·mesh`, cache keyed on the frame) and `evaluate`
  (world). The tests for an icosahedral symmetry and the analytic `tan θ` law cover this well.
- **Off = main by construction.**
  - With `polar_wander: false`: `polar_wander` is `None`, `pending = 0`, so the substep count
    is the old one and `move_plates(_, None)` is the old code.
  - The frame stays the identity, so the `to_*` branches return their input unchanged and the
    cache check `built != frame` is never true.
  - `set_rotation_ratio` and `plan_polar_wander` do nothing, and the hash adds nothing.
  - The only new off-arm work is read-only: computing the kernels at construction and the
    `latitudes:` log line.
  - The 0 and 100 Myr hash equality with the baseline confirms it.
- **Mass books.** The sea-level "unexplained" term is 0 in both arms. The unit test closes the
  ledger under a pure rotation.

## Verdict

(a) **Physics and implementation: correct.**
- The sign, the rate law, the frame transforms, cache invalidation and the world-frame
  inventory are right, apart from a display-only LIP leftover and the acknowledged one-step
  staleness.
- Off is bit-identical to main.
- Rates (0.19–0.46°/Myr), `(C−A)/Ma²` ≈ 1.2 × 10⁻⁵, slabs poleward (0.44 vs 0.34) and land
  equatorward (0.25 vs 0.28) are plausible for an Earth-like planet with a hot early mantle and
  no deep piles.

(b) **The evaluation supports "TPW works as planned", but only partly supports the attribution
of the side effects.**
- The path-scaled resampling artefact in sea-floor creation is real and well shown (r = 0.96).
- About two thirds of the ocean-age shift goes instead with a +10–11% rise in ridge length and
  kinematic spreading, which does not scale with the path. Its cause is open.
- Runtime is +20–30%, uncontrolled.

(c) **Default: keep it off,** as the PR proposes, but for a broader reason than the one given:
the cause of the ridge-length and kinematic shift is not established. Turn it on once:
1. the shift is attributed, by a replayed-rotation control (finding 1), and
2. the artefact's mechanism is pinned, by the substep-size test (finding 2), ideally with the
   gap-fill fix.

If Sebastian wants it on now, the honest cost is "~10 Myr younger sea floor, a third of it a
known grid artefact, two thirds unexplained", not "a grid artefact" alone.
