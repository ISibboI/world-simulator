# True polar wander (#219): implementation plan

For an agent that implements #219 without further input. The physics and the sources are in
[research.md](research.md); read its sections 2, 3 and 6 first. The review of this plan and
what changed because of it are in [review-plan.md](review-plan.md) and section 13.

Framing (Sebastian): an Earth-like planet, not Earth. Judge by physical plausibility
(processes, conservation, plausible ranges). Grid effects at ~110 km cells are accepted (#64)
and explained. Barren planet first. Physics over tuning: no parameter is fitted to a target.

## 1. What is built

Each step, the model computes the non-hydrostatic inertia tensor `E` of its mantle (the
sunken slabs with their dynamic compensation), moves the spin axis towards the axis of
largest inertia at the rate the rotational bulge allows, and applies that motion as **one
rigid rotation of the whole solid planet** (all plates and the mantle below them) while the
spin axis stays the world's +z. Climate, ice, erosion, rendering and the viewer need no
change: they already read latitude from +z and already cope with crust moving under the
world cells.

Off by default at first (`--set polar_wander=1` turns it on); off is main bit for bit.

## 2. Code map (main at f457382)

| what | where |
|---|---|
| grid: icosphere, unit vectors, `nearest_from` | `src/sphere.rs` |
| spin axis | implicit: world +z everywhere (`asin(vertex.z)`); no axis variable exists. ~19 simulation sites (`temperature.rs:715` with four cached band structures, `climate.rs:378` and nine more, `ocean.rs:111,265`, `planet.rs:664–675,1575,1881,2254`), `render.rs:16–29`, `sun.rs:204–222`, ~11 viewer and shader sites |
| rotation rate, day length (#255) | `src/rotation.rs` (`Rotation::of_run`, `ratio()`); held by the temperature model (`temperature.rs:901`, `TemperatureModel::rotation()`) |
| plates | `Plate` (`tectonics/mod.rs:652`): `rotation: DQuat` (plate-local → world), `angular_velocity` (rad/Myr, relative to the mantle), crust samples in the plate's frame |
| plate motion | `Simulation::move_plates` (`mod.rs:2330`): `rotation = (quat(ω dt) · rotation).normalize()`; then `transport_crust`, `resolve_ownership` (`boundaries.rs:395`, rebuilds `owners` from scratch from the rotations), `polarities.end_pass` |
| substep count | `begin_step` (`mod.rs:1437–1458`): the farthest any cell moves, over `max_substep_movement` (0.5) cell spacings; `check_speed_limit` (`mod.rs:1547`) |
| step order | `Planet::continue_step` (`planet.rs:1192`): tectonics begin → substeps → `end_step` (`mod.rs:1597`) → temperature → water cycle → erosion |
| slab mass | `MantleFlow` (`tectonics/mantle.rs:215`): `slab_mass[stage][cell]` in kg of excess mass on `slab_grid` (icosphere 4, 2562 cells), stages 100–660, 660–1200, 1200–2000, 2000–2891 km; fed by `sinking_slabs` (`dynamics.rs:1324`), advanced in `MantleFlow::step` (`mantle.rs:357`) |
| other mantle state | `downwelling` on `grid` (icosphere 2), `plumes` (unit vectors), caches `evaluation` and `interpolation` (evaluation grid ↔ simulation cells, built once) |
| viscous response | `tectonics/kernels.rs`: propagator, `LayeredMantle::kernels` (surface share `K_s`), `stage_kernels`, `GreenTable`; layers in `MantleParams::viscosity_layers` |
| viscosity against temperature | `lithosphere::Coupling::viscosity` (`lithosphere.rs:736`): Arrhenius, 300 kJ/mol about 1350 °C, relative only; reached through `Simulation::coupling()` |
| mantle temperature | `thermal::MantleThermal` (global scalars) |
| other world-frame state in tectonics that lasts across steps | `PlateSheet::rift_plume` (`sheet.rs:262`, a plume position), `LipEvent.position` (`volcanism.rs:166`), `Segment.contact_sum` (`polarity.rs:89`, reset each step), `dynamic_topography` (recomputed at the end of `end_step`), matching caches (hints only) |
| state per world cell outside tectonics | climate state (stays in the spin frame, correct); ground-attached but not advected today: regolith label (`planet.rs:131`), snow pack and tree line (`temperature.rs:693–698`), lake continuity (`planet.rs:1339`) |
| state hash | `Planet::state_hash` (`planet.rs:1092–1164`); optional features add their fields only when on |
| parameters | `TectonicParams` + `set` (`mod.rs:523–566`, pattern `mantle.steady_start`), `--set` (`main.rs:585`, `presets.rs:340`) |
| statistics, panel, codec | `PlanetStatistics` (`planet.rs:477`), log lines in `main.rs` `snapshot()`, `GlobalStatus` (`viewer/global.rs:21–271`, rows at ~445–720), `VERSION = 24` (`viewer/history/codec.rs:500`); example of a new row end to end: commit 401037f |
| tests | in-file `#[cfg(test)]`; `small_planet()` (`planet.rs:2600`); off checks are done with runs (state hash lines against main) |

Facts that shape the design:

- No tectonic process depends on latitude (the only use of +z is the arbitrary east/north
  basis of the plume section arms, `breakup.rs:1362`), and every plate velocity in the dynamics is
  either a difference of two plates or relative to the mantle. A common rotation of plates
  and mantle changes nothing in the force balance.
- `resolve_ownership` does not read the previous `owners`; the incremental matching falls
  back to a full scan when a plate turned by more than one cell spacing since the last
  matching (`matching.rs:180`).
- The mantle's evaluation grid is by default the same icosphere as the slab grid, and
  `slab_field` uses that to visit each pair of cells once.

## 3. Design

### 3.1 Rotate the solid, keep the axis (design A)

Two ways to represent TPW:

- **A. Rotate the solid planet in the world frame; the spin axis stays +z.** Plates:
  premultiply every `Plate::rotation` by the common rotation inside `move_plates`. Mantle:
  give `MantleFlow` a frame quaternion. Nothing else changes.
- **B. Keep the solid fixed and move an axis vector.** Tectonics is untouched, but ~35
  production sites must read latitude, east and north from the axis; the cached latitude
  structures (temperature bands and equator bins, climate latitude and sweep orders, the
  planet's deep-water and tropics masks) must be rebuilt as the axis moves; the PNG maps, the
  sun, wind arrows, cloud shader and cell info need the axis per frame; ~70 test assertions
  assume +z.

**A is chosen.** It is the smaller change, a missed site cannot silently leave part of the
climate in the old frame, and the viewer and the maps show the new latitudes by
construction (the issue asks for that). Its costs, to be measured in section 9:

- More substeps: the common rotation adds to every cell's motion over the grid. At
  0.3°/Myr that is 3.3 cm/yr, at 1°/Myr 11 cm/yr, on top of plates moving at up to
  ~10–20 cm/yr.
- More motion of crust over the world grid, which the ownership resolution has to resample
  (the same kind of motion as a fast plate; no new mechanism).
- The ground-attached per-cell memories outside tectonics (regolith label, snow, lakes) see
  that extra motion. They are not advected with plates today either; this stays as it is and
  is noted as an existing limitation.

### 3.2 The inertia tensor

`E` is the trace-free non-hydrostatic inertia tensor in kg m², in the world frame:

```
E = −a² Σ_stage G_s Σ_cell m_{s,c} ( r̂_c ⊗ r̂_c − 1/3 )
```

- `m_{s,c}`: `slab_mass[stage][cell]` (kg); `r̂_c`: the world position of the slab-grid cell,
  `frame · slab_grid.vertex(c)` (3.5); `a`: `planet_radius`.
- `G_s`: the **degree-2 geoid kernel** of the stage: the mean over the stage's depth range of
  `G_2(d) · α(d)/α(0)`, sampled like `stage_kernels` does (`STAGE_SAMPLES` depths, the same
  expansivity table). `G_2` is computed once at start-up from the model's own
  `viscosity_layers`:

  ```
  G_2(d) = N_s / (k r²)                     (r = (a − d)/a, r_c = (a − d_cmb)/a, k = 3 / (5 ρ̄))
  ```

  where `N_s` solves the 2×2 system for the equipotential displacements at the surface and
  the CMB (self-gravitation; boundaries deflect relative to the perturbed equipotentials):

  ```
  N_s (1 − k ρ_s)        − N_c k r_c⁴ Δρ_c        = k ( r⁴ − K_s r² − K_c r_c² r² )
  −N_s k r_c² ρ_s + N_c (g_c/g − k r_c Δρ_c)      = k ( r_c²/r − K_s r² r_c² − K_c r² / r_c )
  ```

  with `K_s`, `K_c` the shares of the load's weight carried by the surface and by the CMB,
  `ρ_s = 3300` (`MANTLE_DENSITY`, the dry surface jump, as everywhere in the mantle code),
  `Δρ_c = 4340` kg/m³ (PREM), `ρ̄ = 5515` kg/m³, and `g_c/g = 1`: gravity is constant with
  depth, as in the propagator. (PREM's 1.089 would have to enter the CMB's stress sheet and
  its equipotential term alike; using it in only one of them is wrong. Review finding 6.) The right-hand sides are
  the load and the two boundary sheets `−K_s r²` and `−K_c (r/r_c)²` (areal densities per
  unit load density at their own radii), each with its degree-2 attenuation. Without
  self-gravitation (`ρ_s = Δρ_c = 0`) this reduces to `G_2 = r² − K_s − K_c r_c²`.
  A reference implementation with the exact expressions is
  [diag/kernels2.py](diag/kernels2.py) (`kernels`, `geoid_sg`, `stage_geoid_sg`); port that,
  do not re-derive.
- `K_c` is new, but needs no new tracking: `LayeredMantle::kernels` joins two solutions from
  the surface and two from the CMB at the load. `Pair::surface_stress` is carried through
  the orthonormalisation for both pairs; for the pair from the CMB it is the stress at the
  CMB (`kernels.rs:55–94`). So
  `K_c = −(below.surface_stress[0] c[2] + below.surface_stress[1] c[3]) · r_c / r²`.
  Re-document the field as "stress at the pair's starting boundary", add a function that
  returns `(K_s, K_c)`, and leave `kernels` and its callers bit-identical.

Expected values (from the reference script, the acceptance values of the unit test):
uniform viscosity `G_2` = −0.064, −0.238, −0.369, −0.208 at 150, 660, 1500, 2500 km; for the
default layers the stage means are −0.040, −0.084, −0.110, −0.060. All negative: slab
graveyards are degree-2 geoid lows and go to the poles (research.md, section 3.2).

Not included, with reasons (research.md, section 6): deep piles and lateral mantle temperature
(not in the model); the lithosphere's isostatic dipole moment (step 8, optional); plume heads
(< 1% of the tensor, section 10); remnant bulge (broken lithosphere).

Cost: one pass over 4 × 2562 masses per step. Negligible.

### 3.3 The axis of largest inertia

`E` is a symmetric 3×3 matrix: diagonalise it with cyclic Jacobi rotations (a fixed number
of sweeps, e.g. 8; skip a rotation whose off-diagonal element is exactly zero, so that
`E = 0` or a diagonal `E` cannot divide by zero; only `+ − × ÷` and `sqrt`, so no call into `math` is needed and the result
is the same on every platform). Sort the eigenvalues `λ₁ ≤ λ₂ ≤ λ₃` with their eigenvectors.
`e₃` is the maximum-inertia axis; it is used for statistics only. The motion uses all three.

### 3.4 The rate law

Quasi-fluid Liouville equation (Ricard et al. 1993a; Cambiotti et al. 2011, eq. 7–10;
research.md, section 2.1), with `n` the spin direction in the solid frame:

```
dn/dt = [ E n − (n·E n) n ] / (T · B)
```

- `B = β ω²`, the hydrostatic bulge's `C − A`, evaluated at the end of the step: `B = 1.0712 × 10⁻³ · M a² · (Ω/Ω₀)²`
  (Chambat et al. 2010). `M a²` from the model: `M = g a² / G` with the model's gravity
  (use the constants the isostasy or kernels code already has; for Earth
  `M a² = 2.424 × 10³⁸` kg m²). `Ω/Ω₀` is `Rotation::ratio()` of the step (#255): the early
  planet's 13.2 h day makes the bulge 3.3 times larger and TPW correspondingly slower.
- `T`, the bulge's readjustment time: **30 kyr at an upper-mantle viscosity of 10²¹ Pa s**
  (Ricard et al. 1993a; Cambiotti et al. 2011 for lower mantle ×30), proportional to the
  viscosity. The model's mantle has no absolute viscosity, but its basal drag
  (10¹⁵ Pa s/m ≈ 10²⁰ Pa s over 100 km of asthenosphere, the ×0.1 layer) corresponds to that
  same 10²¹ Pa s reference. So `T = 0.030 Myr × coupling().viscosity`, the model's existing
  viscosity factor against mantle temperature (1 at 1350 °C; ~0.15 at 1500 °C; 0.09 at the
  start's 1550 °C, i.e. `T` ≈ 2.6 kyr). A hotter mantle relaxes faster. Use the coupling of
  the step itself (before `evolve_mantle` in `end_step`). Two things to document in the
  module: the factor is the asthenosphere's Arrhenius law, while the bulge's relaxation is
  controlled mostly by the lower mantle, so one factor for both is a first-order choice
  (decision 6); and with `lithosphere.viscosity=0` the factor is 1 and `T` stays 30 kyr. No new parameter is fitted; `T`'s reference value is a documented
  constant with `--set polar_wander_relaxation=<kyr>` for sensitivity runs (literature range
  13–100 kyr).
- No remnant bulge term, no cap on the rate. The speed limit
  `(λ₃ − λ_i) / (2 T B)` is a property of the equation.

**Integration.** `T B / (λ₃ − λ_i)` is of the order of the step (section 10), so an explicit
Euler step would overshoot. For constant `E` over a step the equation has the exact solution
`n(t + Δt) ∝ exp(E Δt / (T B)) n(t)`: in the eigenbasis, multiply the component of `n` along
`e_i` by `exp((λ_i − λ₃) Δt / (T B))` (all factors ≤ 1) and normalise. This is
unconditionally stable, exact for a fixed tensor, and handles inertial interchange without a
special case (when `λ₃ − λ₂ → 0` the factor → 1 and nothing moves). Use `math::exp`.
If `n` is exactly perpendicular to `e₃` it stays there (an unstable equilibrium); floating
point noise is enough to leave it, and the test in step 4 covers the 90° case with a tiny
offset.

In design A, `n` is always +z in the world frame at the start of the step, and `E` is
assembled in the world frame, so the update gives the new axis `n'` in world coordinates.
The solid must turn so that the material now under `n'` comes under +z: the rotation `R` by
the angle between `n'` and `z` about `n' × z` (minimal rotation; identity if the angle is
below ~10⁻¹²). Keep the sign of `n'` in the hemisphere of +z (the equation is even in `n`).

### 3.5 Applying the rotation

At the end of `end_step` (after `mantle.step`, so `E` includes the step's new slabs) compute
`R` for the step just taken and store it as a pending rotation vector `w = axis · angle`
(rad). During the **next** step it is applied in equal parts in every substep, together
with the plates' own motion:

- `move_plates(dt_sub)`: `delta_tpw = quat(w · dt_sub / dt_step)`;
  `plate.rotation = (delta_tpw · delta_plate · plate.rotation).normalize()` for every plate,
  and `mantle.rotate(delta_tpw)`.
- `begin_step`: add the common rotation to the substep count: the farthest motion of a cell
  is `max_cell |(ω_plate + w/dt) × r| · dt`. `check_speed_limit` keeps using the plate's own
  rotation (the limit guards against runaway dynamics, not TPW).
- `begin_step` moves the pending rotation vector and the step's `dt` into `TectonicStep`
  (and clears the pending one). The substeps read only that copy, so the rotation that this
  step's `end_step` computes cannot leak into its own substeps and a step taken in parts is
  unambiguous.
- `Plate::angular_velocity` is **not** changed: it stays the velocity relative to the mantle
  that the torque balance, the sheet, the statistics and the viewer read.

The one-step delay (the rotation for step k is applied during step k+1) is 1 Myr against
relaxation times of 1–10 Myr and a forcing that changes over tens of Myr. Applying the
rotation inside the substeps keeps `owners`, the matching caches and the polarity segments
consistent at every point where the code reads them (they are consistent right after
`resolve_ownership`, which follows `move_plates`).

**Mantle frame.** `MantleFlow` gets `frame: DQuat` (mantle → world, identity at the start)
and `rotate(delta)`: `frame = (delta · frame).normalize()`. Its grids stay as they are; only
the mapping between the mantle's grids and the world changes:

- `step`, `prime`: transform the incoming world positions (`subduction`, `slabs`) by
  `frame⁻¹` before `nearest_from` / `tent_weights`.
- Plumes: keep `Plume::position` in the **world** frame (it has many readers: breakup,
  events, sheet, volcanism, weak zones, activity, viewer) and rotate the positions in
  `rotate` (`position = (delta · position).normalize()`). `new_plume` draws candidates in
  the world frame and evaluates `downwelling_inflow` at `frame⁻¹ · candidate`.
- `velocities`: `evaluate` works on the world-fixed evaluation grid; rotate the sources
  into the world frame (`frame · grid.vertex(cell)` for the downwellings; plumes are already
  there). Same cost, the cached `mapping` stays valid. The result stays the flow relative
  to the mantle (do not add `w × r`).
- `dynamic_topography`: keep computing the slab field on the slab grid in the mantle frame
  (the symmetric pair path), add the plume swells there with `frame⁻¹ · position`, and
  interpolate to the simulation cells at `frame⁻¹ · mesh.vertex(cell)`: the cached
  `interpolation` weights must be rebuilt whenever `frame` changed since they were built
  (41k hinted `nearest_from` walks and tent weights; cheap next to `slab_field`). Keep a
  copy of the frame the cache was built for. When `frame` is the identity the weights are
  bit-identical to today's.
- `plume_swell_gradient(r)`: plumes are in the world frame, so unchanged.
- `PlateSheet::rift_plume` (a remembered plume position, compared with the plumes by dot
  product): rotate it with the same `delta` in `move_plates`.
- `LipEvent.position`: document as "world position at the time of the event" (it is a log
  and display record); no change.
- `Segment.contact_sum`: mixes positions that differ by less than one step's rotation; no
  change.
- `ForceBalance` (normals, mantle velocity per world cell; computed in `begin_step`, read
  again by `plate_events` in `end_step`): stale by one step's rotation, as it already is by
  one step's plate motion; no change.

Why a frame and not resampling the grids: a rotation of a fraction of a degree per step on a
7° (slab) or 25° (downwelling) grid would smear the fields a little every step. With the
frame the mantle state is not touched at all.

### 3.6 The start: align once

With the steady start (#213, default) `prime` fills the mantle at the first `end_step` with
the slabs of the initial trenches. The initial geography is generated without regard to the
spin axis, so `e₃` is typically tens of degrees from +z (section 10: 16–84° in the eight
diagnostic seeds). Left alone, the pole would run there at the speed limit, which at the
start is high (hot mantle: `T` ≈ 2.6 kyr): a swing of tens of degrees in the first few Myr,
an artefact of the initial condition (review finding 1).

A planet that existed before epoch 0 already spins about `e₃`. So, in the spirit of the
steady start: right after `prime`, the first pending rotation is the **full** rotation that
takes `e₃` to +z (sign of `e₃` chosen in the hemisphere of +z), instead of the rate law's
step. It is applied over the substeps of the second step like any pending rotation: one
expensive step (a 45° turn is ~80 substeps at half a cell each), no new mechanism. It is
logged as "initial alignment: X°", and it does **not** count in the TPW rate, the path
length or the total wander (the statistics' reference pole is the pole after the alignment).
Without the steady start the mantle starts empty and nothing is done.

### 3.7 What follows without code

- **Climate, ice, oceans, weathering, carbonate latitudes, snow**: read latitude from +z and
  the surface from `owners`; they see continents drift in latitude as they do with plate
  motion.
- **Viewer, PNG maps, cell info**: show the rotated planet; plate orientations in the history
  frames include the rotation.
- **Plate velocities shown and logged**: relative to the mantle, as before. Say so in the
  panel text of the new row (step 7).

### 3.8 Conservation

- Crust, sediment, carbon and every other quantity stored in the plates' samples: the samples
  are untouched by a rotation of the frames. What the rotation does add is motion of all
  plates over the world grid, and `resolve_ownership` resamples every plate boundary as it
  does for moving plates: neighbouring plates' local grids are not aligned, so their
  nearest-vertex claims shift independently, which produces small overlaps (a consumed
  sample) and gaps (filled) that are booked in the ledger and the gap statistics. This is the
  grid effect the issue points at ("the resampling onto the grid has to stay
  mass-conserving"). The books must close to round-off as on main, and the size of the
  artefact per degree of rotation is measured (test 7) and reported (section 9).
- Mantle: `slab_mass` and `downwelling` are not resampled. Exact.
- Angular momentum: the spin axis is fixed in space, the spin rate unchanged (the change is
  `δC/C` ~ 10⁻⁵).
- Water, heat and carbon in the climate: untouched.

## 4. Switch, parameters, determinism

- `TectonicParams::polar_wander: bool` (default `false`), `--set polar_wander=1`;
  `polar_wander_relaxation: f64` (kyr at the reference viscosity, default 30). Add both to
  `TectonicParams::set` after the pattern of `mantle.steady_start` and to the parameter docs.
- Off must be main bit for bit: with the switch off, no rotation is computed or applied,
  `frame` stays the identity, and every changed code path must produce the same bits as
  before. Watch for: `(delta_tpw · delta_plate · rotation)` with an identity quaternion is
  **not** guaranteed bit-identical to `(delta_plate · rotation)`: branch on the switch
  instead. Likewise skip `frame⁻¹ ·` transforms when the frame is the identity, or prove them
  exact (`DQuat::IDENTITY * v` is not exact in general).
- All transcendental math through `crate::math` (`exp`, `acos`, `quat_from_scaled_axis`);
  Jacobi needs only `sqrt`. No hash-map iteration. `--web-math` runs must stay bit-identical
  between desktop and web (the existing CI wasm checks plus the state hash of a short run).
- State hash: when on, add the mantle `frame` (four `f64`) and the pending rotation to
  `Planet::state_hash`, after the pattern of the optional fields at `planet.rs:1132–1161`.

## 5. Codec and versions

- No saved-state format exists; history frames live for one run. A format change needs only
  the `VERSION` bump.
- `GlobalStatus` gets two floats (step 7): the TPW rate (°/Myr) and the total angle between
  the current pole and the start's pole in the mantle frame. `FLOATS` + 2, `of`,
  `from_bytes`, `values`, the test fixtures in `global.rs` and `codec.rs`; `VERSION` 24 → 25
  (or the next free number at the time). With the switch off the two values are NaN and the
  row is hidden (as `water_lost` does, `global.rs:71–74`); 0 means on and at rest.
- Per-cell channels: none.

## 6. Tests (unit, in-file)

1. `kernels.rs`: `(K_s, K_c)` — a load just below the surface gives `K_s → 1, K_c → 0`, just
   above the CMB the reverse; `K_s` equals `kernels()` exactly. Degree-2 geoid kernel:
   uniform viscosity gives −0.238 ± 0.005 at 660 km and −0.369 ± 0.005 at 1500 km
   (self-gravitating), −0.143 and −0.219 without self-gravitation; default layers give the
   four stage means of 3.2 within 0.003; all four are negative.
2. Jacobi: random symmetric matrices reproduce `V Λ Vᵀ`; eigenvalues sorted; a diagonal
   matrix is returned unchanged; `E = 0` gives finite output, and the rate law then gives no
   rotation and no NaN.
3. Inertia tensor: one slab cell of mass `m` in one stage gives
   `E = −a² G m (r̂⊗r̂ − 1/3)`; with `G < 0` its largest eigenvector is `r̂` (the mass goes to
   the pole); rotating the mantle frame by `Q` turns `E` into `Q E Qᵀ`.
4. Rate law against the analytic solution. For a tensor with eigenvalues `(0, 0, Δ)` and the
   axis at angle `θ₀` from `e₃`: `tan θ(t) = tan θ₀ · exp(−Δ t / (T B))`. Check after one
   step of 1 Myr and after 100 steps of 0.01 Myr (they agree to 10⁻¹²: the integrator is
   exact for constant `E`). The initial speed is `Δ sin θ₀ cos θ₀ / (T B)`; at 45° with
   `Δ / B = 0.003` and `T = 36 kyr` that is 2.4°/Myr (Tsai & Stevenson 2007, eq. 18).
   `θ₀ = 90° − 10⁻⁶°` leaves the unstable point and arrives: since `cot θ₀ ≈ 6 × 10⁷`, run for
   `Δ t / (T B) = 25` and require `θ < 1°`.
5. **A synthetic mass anomaly moves to the pole at the expected rate** (the issue's check,
   with the sign of research.md 3.2), in two parts (review finding 2: in a running planet
   slab mass leaves its stage every step, `prime` overwrites the mantle, and the plates feed
   new slabs, so the law cannot be checked there).
   - *5a, unit, exact.* A `MantleFlow` alone with `steady_start` off, no plumes
     (`plume_interval` infinite) and all stage residences infinite, so the mass stays; one
     slab cell loaded with mass `m` in stage 2 at colatitude π/4. Drive the loop "tensor →
     `advance` → minimal rotation → `rotate`" for 50 steps of 1 Myr with fixed `T B`,
     without any plates. The colatitude of `frame · vertex` must follow
     `tan θ_k = tan θ₀ · exp(−Δ t_k / (T B))` to 10⁻⁹ (no delay in this loop). The cell moves
     along its meridian towards the pole of its own hemisphere. Twice the mass: twice the
     initial speed. `Ω/Ω₀ = 2`: a quarter of the speed.
   - *5b, integration.* A small `Simulation` (subdivisions 4) with the switch on, plates
     frozen (zero angular velocities, no events) and a **prescribed** pending rotation (a
     `#[cfg(test)]` setter) of 0.3° per step about the x axis for 10 steps: every plate's
     `rotation` and the mantle `frame` have turned by the same total rotation, plume
     positions and `rift_plume` have turned with them, and the rotation prescribed in step k
     is applied during step k+1 (one-step delay).
6. Mantle frame (mesh and evaluation grid at subdivisions ≥ 4, so that the symmetric
   `slab_field` path of production is the one tested): after `rotate(Q)`, deposits at world
   position `p` land in the cells around `Q⁻¹ p`; total `slab_mass` and `downwelling` are
   unchanged by `rotate`; `dynamic_topography` at world cell `c` equals the unrotated field
   evaluated at `Q⁻¹ vertex(c)` (relative rms difference < 5% for a smooth field of a few
   loaded cells; exactly equal when `Q` is a symmetry of the icosphere, see 7);
   `velocities` equal the rotated unrotated field to a relative rms < 5% (the nearest coarse
   cell differs); with the identity frame both are bit-identical to before (assert equality).
7. Resampling under a pure common rotation (review finding 3). Plates frozen as in 5b:
   - *Exact fixed point.* Rotate by 72° about one of the twelve original icosahedron
     vertices, which maps the icosphere onto itself, in half-cell substeps. If no sample was
     consumed or created on the way, `owners` is the corresponding permutation of the
     initial owners and the surface crust of every cell equals that of its pre-image; in any
     case the ledger closes to round-off.
   - *Artefact rate.* Rotate by 10° about an arbitrary axis in half-cell substeps. The mass
     ledger closes to round-off. Record crust mass created (gap fills) and destroyed
     (consumed samples) per degree and per km of plate boundary; assert an upper bound once
     measured, and write the number into `results.md` (section 9 scales it by the path
     length).
7b. Steps in parts: `steps_taken_in_parts_end_alike` with the switch on and a nonzero pending
   rotation gives equal state hashes.
8. Off: `polar_wander = false` leaves `frame` the identity and the pending rotation zero
   after 5 steps of `small_planet()` (and `Simulation::step`, which never calls
   `set_rotation_rate`, works: the default ratio is 1); the state hash equals a recorded main hash for a short
   run (done as a run, step 9, as the project does).

## 7. Steps

Each step compiles, passes `cargo fmt`, clippy and the tests with
`CARGO_BUILD_WARNINGS=deny`, and is one commit. Steps 1–6 leave the default run bit-identical
to main.

1. **Kernels.** `LayeredMantle::kernels_with_cmb` → `(K_s, K_c)`; `geoid_kernel(l, depth)`
   with self-gravitation; `stage_geoid_kernels` (stage means with expansivity). Tests 1.
   Constants `MEAN_DENSITY`, `CMB_DENSITY_JUMP`, `CMB_GRAVITY_RATIO` with their PREM source.
2. **Small linear algebra.** `tectonics/polar_wander.rs` (new module): symmetric 3×3 type or
   plain arrays, Jacobi eigen-decomposition, the exact step of the rate law
   (`fn advance(n, E, dt, relaxation_times_bulge) -> DVec3`), the minimal rotation from `n'`
   to z. Tests 2, 4. Module doc: the physics in ten lines with the sources.
3. **Mantle frame.** `MantleFlow::frame`, `rotate`, the transforms of 3.5, the cache
   invalidation, `slab_inertia(&stage_geoid_kernels, radius) -> [[f64; 3]; 3]` in the world frame.
   Tests 3, 5a, 6. With the identity frame every path is bit-identical (branch, do not multiply).
4. **Parameters.** `polar_wander`, `polar_wander_relaxation` in `TectonicParams` and `set`;
   README parameter list.
5. **Wiring.** `Simulation` gets `polar_wander: Option<PolarWander>` state (pending rotation
   vector, the rotation rate ratio of the step (default 1 until set), last rate, cumulative
   path length, the reference pole after the initial alignment);
   `Simulation::set_rotation_rate(ratio)` called by `Planet` before `begin_step` with
   `Rotation::of_run(day_length, time).ratio()` (the same call the temperature model makes);
   `end_step` computes the pending rotation (the full alignment right after `prime`, 3.6); `begin_step` counts it into the substeps;
   `move_plates` applies it to plates, mantle and `rift_plume`. Tests 5b, 7, 7b, 8.
   Debug log per step: rate, lag angle to `e₃`, `λ₃ − λ₂`, `λ₃ − λ₁` in units of `M a²`,
   `T B/(λ₃ − λ_i)`.
6. **State hash** (when on) and the `--web-math` check: a 20 Myr run on and off, desktop;
   off equals main's hash.
7. **Statistics and panel.** `Statistics` / `PlanetStatistics`: TPW rate (°/Myr, last step),
   total wander (angle between the current and the initial pole in the mantle frame,
   `acos(z · frame z)`), path length (°), the principal differences `(λ₃ − λ₁)/M a²`,
   `(λ₃ − λ₂)/M a²`. One snapshot log line `polar wander: …`. `GlobalStatus` + 2 floats, one
   row "Polar wander" with sparkline in `planet_rows` (hidden when off), tooltip: "The solid
   planet turns relative to its spin axis so that the mantle's mass excesses lie on the
   equator. Plate velocities are shown relative to the mantle." `VERSION` bump. The row uses
   the existing `row`/`spark` helpers, so the UI guidelines (touch targets ~44–48 px, font
   from the browser, phone-friendly panel) are met by the panel as it is; no new controls.
   Also add to the snapshot log a latitude statistic of the land: the area-weighted mean of
   `sin² φ` over continental crust and over land (1/3 for a uniform distribution), and the
   share of land within 30° of the equator (1/2 for uniform). These are needed for the
   evaluation and are cheap; they go into the log only.
8. **Optional, only if Sebastian asks (decision 3): the lithosphere's dipole moment.** Per
   world cell, the isostatic geoid height `N = −(2πG/g) ∫ Δρ z dz` of the column (crust
   layers, sediment, water, thermal lithosphere) against a reference column, added to `E`
   as a surface mass `σ = 5 ρ̄ N / 3` (the degree-2 relation between surface mass and geoid).
   Size: section 10. Not part of the first PR.
9. **Evaluation** (section 9), `notes/issue-219/results.md`, PR.

## 8. Things to watch while implementing

- The common rotation must not enter anything that reads `angular_velocity` as "relative to
  the mantle" (list in the code map of the inventory: `dynamics.rs:368–414, 831, 1386, 1540`,
  `sheet.rs:690–786`, `statistics.rs:278, 405`, `viewer/fields.rs`). Only `move_plates` and
  the substep count see it.
- `matched_rotation` is compared with `rotation` to decide incremental matching. The TPW part
  counts in that angle, correctly; the substep count keeps it below one cell.
- `split_plate` / merges copy rotations; nothing to do, new plates inherit rotated frames.
- `prime` (the steady start, #213) runs at the first `end_step`; the frame is still the
  identity then. The pending rotation of the first step is computed from the primed mantle.
- The polar `owners`/cells near ±z get no special treatment anywhere in tectonics; none is
  needed.
- Re-check the ground-attached per-cell state outside tectonics once before the evaluation
  (`TemperatureModel::snow`, `snow_albedo`, `warmest_season`, any persistent ice-sheet field;
  the erosion's regolith, `lake_depth`, `load_correction`): those that persist across steps go
  into the "ground memories" metric of section 9.
- Pausing and stepping in parts (`steps_taken_in_parts_end_alike`): the pending rotation is
  state of the step and must give the same result in parts.

## 9. Evaluation

All runs at **6 subdivisions**, through `runs submit` from the worktree, results under
`~/baselines/runs/<name>/` for anything reusable (register in `~/baselines/INDEX.tsv`), never
only in the worktree. Staged: 8 seeds per arm, 16 only if a criterion below is inconclusive.
Cap for this task: 48 seed runs.

| stage | runs | purpose |
|---|---|---|
| 0 | seed 0, 20 Myr, off, local (`cores run 1`) | off = main: the state hash lines equal main's at the same commit base |
| 1 screening | 8 seeds × 300 Myr, on | does it run, rates and substeps sane, books closed; compare with the first 300 Myr of the baseline |
| 2 confirmation | 8 seeds × 1000 Myr, on, `--snapshot-interval 100 --cell-dump` | all metrics |
| baseline | reuse `f457382-main-8x1000` from `~/baselines/INDEX.tsv` if the branch's base is still that main (8 seeds × 1000 Myr, same args); otherwise 8 new runs of the branch with the switch off, registered | off arm |
| 3 only if inconclusive | + 8 seeds on, + 8 seeds off (seeds 8–15) | more seeds for the land-latitude and climate differences |
| 4 only if the conclusion depends on it | 8 seeds × 1000 Myr with `polar_wander_relaxation=100` | sensitivity to `T` (literature's slow end) |

Total: 16 (stages 1–2), + 8 if the baseline cannot be reused, + 16 (stage 3), + 8 (stage 4):
at most 48 seed runs through `runs`. Not counted, all local and short (`cores run 1`): the
stage 0 pair, the determinism pair and the `--web-math` pair (20–50 Myr each), and the
100 Myr debug-log run. The baseline `f457382-main-8x1000` has the same arguments as stage 2.

Metrics and acceptance (plausibility for an Earth-like planet, not Earth's numbers):

| metric | from | accept |
|---|---|---|
| off equals main | stage 0 | identical state hashes |
| TPW rate (after the initial alignment) | new log line, per step | no step above `(λ₃ − λ₁)/(2 T B)` (the equation's own limit; assert in debug builds). Distribution over the 8 seeds comparable with the offline estimate of section 10 (seed means 0.19–0.41°/Myr; accept a factor 2 either way for the ensemble median, not seed by seed: on-runs diverge from the diagnostic runs). No Earth band: at 4.0–3.0 Ga the hot mantle lets the pole follow the axis closely |
| lag between pole and `e₃` | debug log | time-mean within a factor 3 of `T_i ×` (rate of `e₃`), both from the same log; offline: 0.1–2.8° |
| total wander, path length | new statistics | report; net wander over 1000 Myr of tens of degrees is expected |
| non-hydrostatic differences | new statistics | `(λ₃ − λ₁)/M a²` of order 10⁻⁶–10⁻⁴ (Earth: 1.5 × 10⁻⁵) |
| mass books | ledger residual, gap statistics, sediment and felsic budgets, sea-level budget in the snapshot logs | residuals as on the baseline (same order; no trend with the TPW rate) |
| tectonics unchanged in distribution | plate count, speeds (rms, max), continental area, land fraction, ocean age percentiles, collision and trench lengths, supercontinent cycle period (#215's measure) | medians of the 8 seeds within the baseline's seed-to-seed spread (interquartile ranges overlap). TPW does not act on tectonics except through erosion and the grid, so any clear shift is a bug or a grid artefact to explain |
| slab girdle at the poles | new log line in both arms: mass-weighted mean `sin² φ` of `slab_mass` weighted with the stage kernels (world frame) | above 1/3 in the time mean with TPW. Off arm: from the diagnostic runs in `~/tasks/issue-219/runs/diag` (same main, seeds 0–7; `zz/mass` of the TPWDIAG lines), expected ≈ 1/3 |
| land latitude | new log line: mean `sin² φ` of land and of continental crust, share of land within 30° | report on vs off; expected: below 1/3 at times of a supercontinent ringed by subduction. No pass/fail: this is the result Sebastian asked about ("compare with Earth's statistics": Earth today 0.29 for land, Pangaea at 250 Ma lower) |
| climate | global mean, equator and pole temperature, ice and snow cover, land precipitation, CO₂ and weathering lines | report on vs off and explain differences; no pass/fail |
| ground memories | regolith thickness statistics, snow budget "dropped" term | no large change against the baseline (they see more grid-relative motion) |
| runtime and substeps | `seconds` per seed; substeps per step with and without TPW already at the screening (debug log, one seed, 100 Myr, local) | report. Up to +30% wall time is accepted without asking; above that, finish the evaluation, report the number and ask Sebastian (no safe fallback is known, section 11) |
| determinism | one seed twice; one `--web-math` seed, 50 Myr | identical hashes |

Look at snapshots (PNG, Read tool) of two seeds at three times with and without TPW; the
planet must look like a rotated version of a plausible planet, with no seam, stripe or
pole-related artefact.

An independent evaluation of the results by a separate subagent goes to
`notes/issue-219/review-results.md` before the PR.

## 10. Expected size in this model, and whether it is worth it

Offline estimate from 8 diagnostic runs of 1000 Myr (research.md, section 7; scripts in
[diag/](diag/)): the slabs give `C₃ − C₁` = 0.8–1.5 × 10⁻⁵ M a² (Earth 1.48 × 10⁻⁵); mean TPW
rate 0.19–0.41°/Myr, median 0.13–0.20, 95th percentile 0.5–1.3, peaks 0.8–5.3°/Myr; path
190–410° and net wander 38–83° per 1000 Myr; excursions of 50–88° within 100 Myr; lag behind
the axis 0.1–2.8°; initial misalignment 18–82° (hence 3.6). Plume heads < 1%, lithosphere
1.5–3% of the tensor. Mean `sin² φ` of continental crust 0.34 → 0.32.

Worth it? **Yes, as a medium-priority item.**

- For: the driver is already in the model and gives Earth-like magnitudes with no tuned
  parameter; the latitude of individual continents changes by tens of degrees within
  100 Myr a few times per Gyr, which is as large as what plate motion does to them and
  feeds straight into ice, deserts and weathering; the change is contained (one new module,
  the kinematic step, the mantle frame).
- Against: the effect on long-term global statistics is small (land latitude distribution,
  probably global climate means); runs get slower (estimate +10–40% in tectonics from the
  extra substeps at 2–4.5 cm/yr of common motion, more during fast episodes); the model lacks
  the stable deep structure that probably limits Earth's TPW, so the pole wanders more than
  Earth's documented record.
- Size: about 700–1000 lines with tests; 2–3 days of agent work including the evaluation;
  16–48 seed runs.

## 11. Risks

| risk | likelihood | what to do |
|---|---|---|
| more substeps make runs slower | likely +10–40% of the tectonic part | measure (section 9). Fallback: none that is safe is known in advance; splitting the common rotation from the substeps (one rotation and one `resolve_ownership` per step) breaks the half-cell rule and is **not** to be tried without asking |
| resampling artefacts grow with the extra grid-relative motion (spurious gaps, duplicated samples, sediment sharing) | possible | compare gap statistics and ledger residuals per unit of TPW path; if a term scales with the TPW rate, report it as a grid effect (#64) with numbers rather than fixing sub-grid behaviour |
| the pole wanders much more than on Earth because the model has no stable deep structure | likely: excursions of 50–88° per 100 Myr in the offline estimate | report; it is a plausible Earth-like planet (research.md, section 6). Do not add a damping term or a cap |
| the sign surprises readers of the issue (slab rings go to the poles) | certain | explain in the PR, with the kernel table |
| kernels are a small difference of large terms; an error in `K_c` flips the result | possible | tests 1 with the published uniform-viscosity values; the reference script |
| the one-step delay or the integrator misbehave at an inertial interchange | unlikely | test 4 at 90°; the exact step cannot overshoot |
| ground-attached per-cell memories (regolith label, snow) degrade | possible, small | metric in section 9; if clearly worse, open a follow-up issue to advect them (it would also fix them for plate motion); out of scope here |
| bit-identity of off broken by an "identity" multiplication | easy to do | branch on the switch; stage 0 |
| chaotic divergence makes on/off comparisons noisy | certain | compare distributions over 8 seeds, not seed by seed |

## 12. Open questions and decisions for Sebastian

1. **Do it at all?** Recommendation: yes, medium priority (section 10).
2. **Default.** Off at first; propose turning it on by default in the same PR if the
   evaluation passes, or in a follow-up after you looked at it?
3. **Lithosphere's dipole moment** (step 8): recommendation: leave out (1.5–3% of the
   tensor).
4. **No stable deep structure** (LLSVP-like piles): accept for now (my recommendation), or
   make TPW wait for a lower-mantle field (#195/#215 direction)?
6. **`T` against mantle temperature**: scaled with the model's (asthenosphere) viscosity
   factor (my recommendation; ~2.6 kyr in the hot early mantle, so the pole follows the axis
   within a degree or two), or fixed at 30 kyr (lag 3–25°, peaks smoothed)?
5. **The viscosity profile used for the geoid**: the model's `viscosity_layers` (my
   recommendation: one mantle for topography and geoid), or a geoid-fitted literature profile
   (lid ×10) for this purpose only? It changes the size by ~2, not the direction.

## 13. Review

Independent review: [review-plan.md](review-plan.md). It confirmed the physics (sign chain,
equation of motion, integrator, direction of the rotation, the 2×2 system, the check values)
and the inventory of world-frame state. What changed because of it:

| finding | response |
|---|---|
| 1. A fast artificial reorientation at the start (random orientation of the primed mantle, hot mantle) | Accepted. New section 3.6: one full alignment after `prime`, kept out of the statistics. The diagnostic runs confirm 18–82° of initial misalignment. The offline estimate now starts aligned and no longer skips 100 Myr |
| 2. Test 5 cannot run as written | Accepted. Split into 5a (mantle alone, infinite residences, exact law) and 5b (prescribed rotation, frozen plates) |
| 3. Test 7 circular; conservation overstated | Accepted. Test 7 is now the exact icosahedral fixed point plus a measured artefact rate; 3.8 reworded; test 6 on a mesh ≥ 4 |
| 4. Acceptance criteria calibrated on Earth or unfalsifiable | Accepted. Rate band replaced by the equation's limit and an ensemble comparison with the offline estimate; lag criterion made testable; slab-girdle metric gets an off arm from the diagnostic runs; climate is report-only |
| 5. Runtime rule contradicts section 11 | Accepted. Above +30%: report and ask; substeps measured at the screening |
| 6. Two values of g at the CMB in the reference script | Accepted. Constant g throughout (script, plan 3.2, test values recomputed: changes of 1–2%) |
| 7. Smaller gaps (K_c from the existing tracking, name clash, default rotation rate, which temperature sets `T`, pending rotation snapshotted into `TectonicStep`, `E = 0`, test 4's angle and duration, steps in parts, tolerances, NaN for the hidden row, the +z basis in `breakup.rs`, stale `ForceBalance`, ground-attached state, what `T` scales with) | All taken over in sections 2–8 |
| 8. Local check runs not counted | Listed in section 9; total stays within 48 |
