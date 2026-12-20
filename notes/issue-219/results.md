# True polar wander (#219): implementation and evaluation

Implementation of [plan.md](plan.md) (design A: the spin axis stays +z, the whole solid planet
turns), with Sebastian's decisions of 2026-12-19: the model's own `viscosity_layers` for the
geoid, `T` scaled with the asthenosphere's viscosity factor, no lithosphere term, no deep
structure. Framing: an Earth-like planet, not Earth; grid effects at ~110 km cells are accepted
(#64) and explained.

## What was built

| part | where |
|---|---|
| CMB share `K_c` of the propagator, self-gravitating degree-2 geoid kernels, stage means | `src/tectonics/kernels.rs` (`shares`, `geoid_kernels`, `stage_geoid_kernels`) |
| Jacobi eigen-decomposition, exact step of the quasi-fluid Liouville equation, minimal rotation to the pole, the planning step in `end_step`, statistics, land/slab latitudes | `src/tectonics/polar_wander.rs` (new) |
| mantle frame quaternion: deposits, downwellings and plume births in the mantle frame, plumes rotated in the world, `velocities` and `dynamic_topography` through the frame (interpolation rebuilt when the frame turns), `slab_inertia`, `slab_polarity` | `src/tectonics/mantle.rs` |
| switch `polar_wander` (default **off**), `polar_wander_relaxation` (kyr at 10²¹ Pa s, default 30); pending rotation snapshotted into `TectonicStep`; applied in equal parts per substep to every plate's rotation **and angular velocity**, the mantle, `rift_plume` and the polarity segments' contact sums; TPW motion counted into the substeps but not into the speed-limit cap | `src/tectonics/mod.rs`, `src/tectonics/polarity.rs` |
| `Ω/Ω₀` of the step (#255) for the bulge; state hash of frame and pending rotation when on | `src/planet.rs` |
| log lines `polar wander:` (on) and `latitudes:` (both arms); panel row "Polar wander" with sparkline, hidden when off (two `GlobalStatus` floats, codec `VERSION` 25) | `src/main.rs`, `src/viewer/global.rs`, `src/viewer/history/codec.rs` |

Changes against the plan, from re-checking the world-frame inventory on current main (#300,
#301, #306, #307, #308 add no world-frame state that lasts across steps):

- **Angular velocities turn with the plates.** The plan kept `angular_velocity` unchanged.
  It is a world-frame vector; left alone, the 20–80° initial alignment step would move plates
  about axes that are off by that angle, and `end_step`'s boundary classification would use
  them. Turning it with the solid keeps it "relative to the mantle", exactly.
- **Polarity contact sums turn too** (`Polarities::rotate_contacts`): they collect world
  positions over a step and re-centre segments at its end; without the turn the alignment step
  would drag segment anchors.
- The speed-limit assertion (#306) applies to the plates' own substeps; the TPW part only adds
  substeps (its rate is bounded by the bulge, and the alignment step needs ~90 substeps).
- Known staleness within one step, as with plate motion: the dynamic topography per world
  cell and the last torque balance are recomputed at the next step.

## Unit tests (all pass; 780 tests in total)

Plan tests 1–8 and 7b: `kernels.rs` (shares' limits, `K_s` bit-identical to `kernels`; uniform
viscosity `G_2` = −0.238/−0.369 self-gravitating, −0.143/−0.219 without; default stage means
−0.040, −0.084, −0.110, −0.060, all negative), `polar_wander.rs` (Jacobi, analytic rate law to
10⁻¹², 2.39°/Myr initial speed of Tsai & Stevenson, the unstable 90° point, minimal rotation,
rotated tensors), `mantle.rs` (one slab cell's tensor and its rotation; **the slab anomaly moves
to the pole on its meridian at `tan θ_k = tan θ₀ e^(−Δ t_k/TB)` to 10⁻⁹**, twice the mass twice
the speed, `Ω/Ω₀ = 2` a quarter; frame: deposits, masses, and the topography and flow fields
turn exactly under an icosahedral symmetry), `mod.rs` (off: nothing turns; a prescribed
rotation turns plates, angular velocities, mantle, plumes and `rift_plume` alike, during the
step after it was planned; the initial alignment; resampling under a pure common rotation),
`planet.rs` (steps in parts give the same hash with TPW).

**Resampling under a pure common rotation** (frozen plates, subdivisions 4, half-cell
substeps): the crust ledger closes to round-off. Starting from grid-aligned plates, the first
10° cost 0.2% of the crust mass (consumed as "subducted oceanic" at overlaps), then
2.2 × 10⁻⁴ of the crust mass and 0.5% of the cells as gap fills per further degree.

## Checks

| check | result |
|---|---|
| off = main | seed 0, 100 Myr, local: state hashes at 0 and 100 Myr equal main's (`d9b790536cfca0af`, `9d5f20e996a4206a`, baseline `3b5baa6-main-8x4000`) |
| determinism | seed 1, 30 Myr, on, twice: identical hashes at all four snapshots |
| `--web-math` | runs (seed 1, 30 Myr, on); all new transcendental math goes through `crate::math` (Clippy's `disallowed_methods` passes for desktop and wasm32), so desktop `--web-math` and the web version agree by construction |
| CI | fmt, clippy `--all-targets --all-features -D warnings` (desktop and wasm32), doc `-D warnings`, tests with `CARGO_BUILD_WARNINGS=deny` |

## Evaluation: 8 seeds × 1000 Myr, on against off

On: `--duration 1000 --snapshot-interval 100 --cell-dump --set polar_wander=1`, commit 07f4fea,
GitHub runners, `~/tasks/issue-219/runs/on-1000`. Off: baseline `3b5baa6-main-8x4000` (same
source tree as this branch's base with the switch off; its first 1000 Myr). Full table:
[eval/eval-1000.txt](eval/eval-1000.txt) from [eval/analyze.py](eval/analyze.py) (median and
interquartile range of the 8 seeds of each seed's time mean over the snapshots 100–1000 Myr).
Stage 1 (300 Myr screening) was replaced by the local 100 Myr debug run of seed 0; stages 3 and
4 were not needed. Runs used: 8 (plus 4 short local checks).

### The polar wander itself

| metric | on (8 seeds) | plan's expectation (offline estimate) |
|---|---|---|
| initial alignment (outside the statistics) | 18–82° | 18–82° |
| mean rate (path / time) per seed | 0.19–0.46°/Myr, median 0.26 | 0.19–0.41 (accept ×2 for the median) |
| fastest step | 0.9–4.8°/Myr | 0.8–5.3 |
| path over 1000 Myr | 193–455° | 190–410° |
| net wander at 1000 Myr | 25–149°; excursions of 30–60° within 100 Myr | 38–83° |
| `(C−A)/M a²` | 1.15 × 10⁻⁵ [0.84, 1.37] | 0.8–1.5 × 10⁻⁵ (Earth 1.5 × 10⁻⁵) |
| lag of the pole behind the axis (snapshots) | time means 0.1–1.4°, one seed 4.9° (max 33°, an inertial interchange: `C−B` small) | 0.1–2.8° |
| `T` | 2.0–2.7 kyr (hot mantle, ×0.07–0.09 viscosity) | ~2.6 kyr at the start |
| rate against the equation's limit `(λ₃−λ₁)/(2TB)` | the limit is ~30–40°/Myr at these `T`; never approached | — |
| slab girdle: kernel-weighted mean sin² lat of the slabs | **0.44** [0.41, 0.46] | > 1/3; off arm (diagnostic runs, same main): 0.34 (0.28–0.41 by seed) |

The slabs go to the poles as the sign of the kernels says, at the rates of the offline estimate.
The net wander is larger than estimated in some seeds (the on-runs diverge from the diagnostic
ones); the missing deep structure (decision 4) lets the pole wander more than Earth's record.

### Land and climate (no pass/fail)

| metric | on | off |
|---|---|---|
| land, mean sin² lat (1/3 even) | **0.251** [0.240, 0.268] | 0.278 [0.272, 0.291] |
| continental crust, mean sin² lat | 0.295 [0.283, 0.306] | 0.324 [0.316, 0.361] |
| land within 30° of the equator | 61% [58, 64] | 57% [54, 58] |
| global / equator / pole temperature | 22.2 / 34.6 / −3.5 °C | 22.7 / 35.5 / −3.5 °C |
| permanently frozen, sea ice | 1.9%, 3.1% | 1.9%, 2.9% |
| land weathering sink | 4.3 Tmol/yr [3.0, 4.6] | 3.3 [2.5, 3.8] |
| pCO₂ | 0.95 bar | 0.93 bar |

With TPW the land sits nearer the equator (the slab-free side of the planet, where continents
gather, rotates to the equator): sin² lat 0.25 against 0.28 (Earth today 0.29 for land). More
tropical land weathers more; the CO₂ stays about the same (more degassing, see below) and the
planet is ~0.5 K cooler, mostly at the equator.

### Tectonics, mass books, runtime

| metric | on | off | |
|---|---|---|---|
| mass books: sea-level "unexplained" | 0 | 0 | closed |
| plates, continental area, land | 33, 32.9%, 17.7% | 32, 34.7%, 15.9% | IQRs overlap |
| plate speed mean, RMS | 2.9, 3.4 cm/yr | 2.8, 3.4 cm/yr | overlap |
| trench, collision length | 120k, 47k km | 113k, 34k km | overlap |
| **mean ocean age** | **67.7 Myr** [64.8, 72.9] | **77.5** [74.6, 82.9] | **no overlap** |
| **new sea floor** (crust budget) | **375 Gt/yr** [361, 410] | **305** [290, 313] | **no overlap** |
| ridge length | 110k km | 100k km | no overlap |
| gap fills per Myr: new sea floor, shared | 455, 1481 | 360, 1000 | |
| sea-floor production: created / kinematic | **1.29–1.55** (by seed) | 1.09–1.16 | |
| regolith on cold land (median) | 0.15 m [0.12, 0.19] | 0.19 [0.16, 0.25] | overlap |
| wall time to 1000 Myr (GitHub) | median ~2160 s | ~1710 s | +26% of the medians; per seed ×1.04–1.88, median ×1.19 (uncontrolled runners) |
| substeps per Myr (from the plate-matching passes; review) | ~3.3 | ~2.7 | +22% |

**A grid artefact that scales with the polar wander.** The model fills gaps between plates
with new sea floor and consumes overlaps; even plates moving rigidly over the world grid make
such gaps and overlaps, because neighbouring plates' sample grids are not aligned (the off arm
creates 9–16% more sea floor than the plates' divergence opens). TPW adds a common motion over
the grid of ~3 cm/yr, about as much as the plates' own (2.8 cm/yr), and the excess grows to
29–55%, in proportion to each seed's TPW path (seeds with 190–200° of path: 1.29; with
420–455°: 1.54–1.55; roughly +0.08 per 100° of path). The extra young sea floor lowers the
mean ocean age by ~10 Myr and raises ridge length, production and subduction alike (books
closed; the consumed crust is booked as subducted oceanic). The ridges' CO₂ follows the
production. Nothing in the force balance sees TPW; the kinematic production (4.2 against
3.9 km²/yr) moves much less than the created one.

**Not all of the shift is the artefact** (independent review, [review-results.md](review-results.md),
finding 1): the *kinematic* spreading is also higher (+11%, 4.05–4.58 against 3.46–4.24 km²/yr,
Mann–Whitney p ≈ 0.003), matching the +10% ridge length, and it does not follow the TPW path
(r = 0.06, while created/kinematic follows it with r = 0.96). Ocean age goes roughly with the
production: about one third of the age shift is the path-scaled artefact, two thirds come with
longer ridges whose cause is open (a real effect of the changed land latitudes and erosion, a
subtler artefact, or chance in 8 seeds). Open checks before turning it on: a control that
applies the same rotation history about random axes (separates "the solid turns" from "where
it turns to"), and a unit test with smaller substeps (artefact per degree or per resampling
pass).

This is the "risk 11" of the plan: a resampling artefact of the existing kind (#64), measured
rather than fixed. Fixing it means limiting the gap fills at ridges to the kinematic opening
(a change to the resampling, for plate motion as well) or design B (moving the axis instead of
the planet, ~35 sites); neither is in this PR.

## Verdict and decision

The polar wander works as planned: correct sign and rate law, Earth-like `C−A` without a fitted
parameter, slabs to the poles, land to the equator, books closed, determinism, +26% runtime.
The evaluation fails one acceptance criterion of the plan: the ocean age and the sea-floor
production shift beyond the seed spread, through the grid artefact above.

So the switch stays **off by default** in this PR (decision 2a was "on if the evaluation
passes"). Decision for Sebastian: (a) turn it on anyway (one line, `polar_wander: true`),
accepting ~10 Myr younger ocean floor and ~20% more sea-floor turnover, a third of it a known
grid artefact and two thirds not yet explained; (b) keep it off and first run the control above
(8 more runs, within the approved budget) to find the cause of the longer ridges; or (c) keep it
off until the gap filling is tied to the kinematic opening (a separate issue, which would also
reduce the existing 9–16% artefact of plate motion).

Minor (review): `LipEvent.position` stays a world position of the event time (read by the cell
info for 3 Myr after an event; a few tenths of a degree off); the rate statistics' first
interval includes the alignment step (small); with `T` of ~2–3 kyr the pole follows the axis
within about a degree, so sensitivity runs on `T` were not spent.

Snapshots: seed 5 at 300 and 1000 Myr on and off look like plausible planets; with TPW the
continents sit at lower latitudes; no seam, stripe or pole artefact.
