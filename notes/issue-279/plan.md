# #279: basal drag from the dry residue and the asthenosphere beneath it — plan

Follow-up of #275 (#208 step 2). Today the basal drag coefficient is `basal_drag × mantle_scale
× drag`, where `drag` is 1 at every mantle temperature (`lithosphere.drag_viscosity=0`, the
default, a bracket) or the asthenosphere's Arrhenius factor (`=1`, the classical bracket,
`exp(E/R (1/T_p − 1/T_ref))`, E = 300 kJ/mol: ×0.087 at 1550 °C). This plan replaces the switch
by a drag derived from the column under the plate.

The goal is an Earth-like planet, not Earth: the drag is judged by plausible physics and ranges,
not by Earth's numbers. Grid effects (~110 km cells) are accepted.

## 1. Physics

### 1.1 The drag of a layered column (Couette in series)

The plate moves at `v_p` over mantle that flows at `v_m` (`mantle.rs`, the slab return flow and
plumes) somewhere below the low-viscosity zone. Between them the column shears in simple shear;
without a horizontal pressure gradient the shear stress τ is the same at every depth, so
`Δv = τ ∫ dz / η(z)`. The drag coefficient (Pa s/m) is therefore the inverse of the column's
integrated fluidity:

    c = 1 / ∫₀^{z_b} dz / η(T(z), P(z), C_w(z))

The integral is dominated by the weakest layer: the cold top of the plate and a stiff dry residue
add almost nothing (they move with the plate); the hot, wet asthenosphere below them takes the
shear. This is the standard way to treat a low-viscosity zone in plate–mantle coupling (e.g.
Richards, Yang, Baumgardner & Bunge 2001; Höink & Lenardic 2008, 2011; Forsyth & Uyeda 1975's
drag ∝ η_a/h_a is its one-layer form), and it has no free "shear-zone thickness": the depth range
that shears follows from the temperature, pressure and water profiles.

Only the ratio to the reference matters (the model keeps its present-day calibration,
`basal_drag = 1e15` Pa s/m ≈ 10²⁰ Pa s over 100 km, × `mantle_scale` 0.75):

    drag(T_p) = c̄(T_p) / c̄(1350 °C)

with `c̄` the area mean over the sea floor (§1.4). Exactly 1 at the reference.

### 1.2 The viscosity

Newtonian (the torque balance is linear), olivine:

    η ∝ exp((E + P V*) / (R T)) / f_w(C_w)

| quantity | value | range | source |
|---|---|---|---|
| E | 300 kJ/mol | 140–480 | the model's asthenosphere (`ASTHENOSPHERE_ACTIVATION`); wet diffusion creep 335 ± 75 (Hirth & Kohlstedt 2003, *mem.*); 480 for wet dislocation creep at fixed stress, ~140 (= 480/3.5) at fixed strain rate. Keeping 300 makes the classical bracket (`drag_viscosity=1`) the exact limit of the new law without the dry layer, pressure and geotherm |
| V* | 5 cm³/mol | 2–11 | poorly constrained for diffusion creep; HK03 wet diffusion ~4 (0–10), dry diffusion ~6, wet dislocation ~11 (*mem.*) |
| T(z) | half-space geotherm of the plate's age to the adiabat `T_p + γz`, γ = 0.4 K/km | γ 0.3–0.5 | Turcotte & Schubert; the model's `LidShape` uses the same erf profile |
| P(z) | ρ g z, ρ = 3300 kg/m³ | | |
| z_b | 410 km (top of the transition zone) | 300–660 | the pressure term makes deeper layers irrelevant (checked) |

Partial melt in the asthenosphere (a further weakening, classical direction) is not modelled.

### 1.3 Water: the dehydrated residue and the asthenosphere's water

`f_w = 1 + (W − 1) w(z)^r`, with `w` the water content relative to today's MORB source
(50–200 ppm; Saal et al. 2002; Hirth & Kohlstedt 1996):

- **W**, the wet/dry fluidity ratio at today's water content: **100** (range 10–500).
  Hirth & Kohlstedt (1996): the MORB-source mantle is 500 ± 300 times less viscous than dry
  olivine; water lowers the viscosity ×140 at 300 MPa. Lower values have been argued (Fei et
  al. 2013: little effect of lattice water). The drag turns out insensitive to W above ~10
  (§2): once the residue is ~10× stiffer it moves with the plate.
- **r** = 1 (diffusion creep; 1.2 for dislocation, HK03).
- **Profile w(z)**: the residue of melting is dry above the dry solidus (`LidShape::dry`, 62 km
  today, ∝ T_p − 1120 °C, 116 km at 1550 °C) and recovers linearly to the full water content at
  the wet solidus 50 km deeper (`WET_SOLIDUS_OFFSET`; Hirth & Kohlstedt 1996; Korenaga 2006).
  Below: `w = asthenosphere_water` (default 1).
- **asthenosphere_water**: a parameter (relative to today, all temperatures), default 1. A
  drier early mantle (Korenaga 2008, *Terra Nova*; Korenaga, Planavsky & Evans 2017) would raise
  the drag, but the model has no mantle water budget (#235); tying the water to T_p or time
  without one would be forcing a direction. It stays 1, as a documented sensitivity.

This puts Korenaga's mechanism in: in a hotter mantle the dry residue is thicker and pushes the
shear zone deeper, where pressure stiffens it. It is the plate's part (the residue moves with the
plate), not a fixed drag.

### 1.4 The age mean

The integral depends on the plate's age (the cold lid is thicker under old sea floor, so the
shear zone lies deeper): at 1350 °C c(5 Myr)/c̄ ≈ 0.70, c(100 Myr)/c̄ ≈ 1.28. The model applies one
coefficient per step to all oceanic cells (and ×`continental_drag_factor` under continents), so
the factor is the area mean over a fixed age distribution: the present-day triangular one, area
∝ (1 − t/180 Myr) (Parsons 1982; Sclater et al. 1980), mean 60 Myr (the model's 64 Myr at
1350 °C), 18 ages. A per-cell age-dependent drag would change the 1350 °C calibration; it is out
of scope (noted as a possible follow-up). Using the run's own age distribution would add a
feedback (older sea floor → more drag) that is not in either view; not done.

Continents keep `continental_drag_factor` (×4) and the same temperature factor: under a keel
the shear zone is the same hot asthenosphere (the keel column's own factor at 1550 °C is 0.084
for a 200 km keel, the oceanic one 0.098).

### 1.5 The mantle flow's traction

The torque balance uses `c (v_m − v_p)`; the same `c` multiplies the flow's driving traction.
The issue asks to keep traction and flow speed consistent (traction ∝ η, a buoyancy-driven
flow's speed ∝ 1/η):

- The **slab part** of `v_m` (`mantle.rs`) is kinematic: its flux is the subduction rate × the
  return fraction, so its speed is fixed by mass balance, and the slab's weight is already
  applied to the plates as slab pull (and resisted as the slab resistance ∝ η). A flow speed ∝
  1/η on top would count the slab's buoyancy twice. Its speed rises with η⁻¹ through the
  subduction rate (the mantle part of the slab resistance ∝ η). Traction ∝ c is consistent here.
- The **plume part** has a prescribed flux independent of η. Physically a hotter mantle has more
  vigorous plumes; that is a plume-model question (it would also change volcanism), not this
  issue. Not changed; noted.

So no change to the traction beyond `c` itself. (A diagnostic of the traction's share is not
on main; not added.)

## 2. What the law gives (prototype, [drag.py](drag.py), to be re-checked in a unit test)

| drag(T_p) | 1250 | 1450 | 1550 | 1650 °C |
|---|---|---|---|---|
| **derived, central** | 4.25 | 0.285 | **0.098** | 0.039 |
| classical bracket (Arrhenius 300 kJ/mol) | – | 0.275 | 0.087 | 0.031 |
| #275 default bracket | 1 | 1 | 1 | 1 |
| W = 10 / 500 | 4.26 / 4.25 | 0.283 / 0.285 | 0.096 / 0.098 | |
| no dry residue (w = 1 everywhere) | 4.36 | 0.269 | 0.083 | 0.029 |
| E = 140 / 480 kJ/mol | 2.05 / 9.27 | 0.56 / 0.14 | 0.36 / 0.025 | 0.25 / 0.006 |
| V* = 2 / 11 cm³/mol | 3.83 / 5.01 | 0.31 / 0.26 | 0.110 / 0.087 | |
| γ = 0.3 K/km | | 0.277 | 0.093 | |
| asthenosphere_water 0.5 / 0.2 / 0.1 | | | 0.19 / 0.46 / 0.88 | |

**Expected direction: classical.** The physics says the drag follows the asthenosphere's Arrhenius
almost fully. The dehydrated residue offsets only ~15% of the softening at 1550 °C (0.098 against
0.083 without it): the shear zone just moves down by the extra ~50 km of residue, where the
pressure stiffens it only ×1.5–2 while the adiabat warms it. Neither W nor V* within their
ranges changes this. The two open levers are the effective activation energy (140–480 kJ/mol)
and a drier early mantle (#235); the central values are kept, not picked for a direction.

In Korenaga's own balance there is no separate asthenospheric drag (his η_M also follows
Arrhenius); his slower plates come from bending. So a classical drag is consistent with his view.
Whether the model then leans Korenaga depends on the bending (#275's megathrust-limited A and
C), not on the drag.

## 3. Implementation

`src/tectonics/lithosphere.rs`:
- `LithosphereParams::drag_derived` (`lithosphere.drag_derived`, bool), and the sensitivity
  parameters `drag_activation_volume` (5e-6 m³/mol), `drag_water_weakening` (W = 100),
  `asthenosphere_water` (1). Constants: adiabat 0.4 K/km, column base 410 km, age distribution.
- `fn column_drag(T_p, …) -> f64`: the age-mean coefficient (arbitrary units), midpoint rule over
  depth (~4 km steps), using `LidShape::of(T_p).dry` and `WET_SOLIDUS_OFFSET`, `math::exp` and
  `math::erfc` (deterministic, web-math safe).
- `Coupling::new`: `drag = viscosity` if `drag_viscosity` (kept as the classical override, it
  wins), else `column_drag(T_p)/column_drag(1350)` if `drag_derived` (needs `viscosity` on;
  1 at the reference exactly), else 1. Then × `mantle_scale` as now.
- Default: `drag_derived` **off** in the first commit (no change to the default model); the
  default is Sebastian's decision after the results.
- Log the drag factor in the existing mantle/lithosphere snapshot line if it is not there.

Tests: drag 1 at 1350 °C; monotonic falling with T_p; finite and positive over 1000–2000 °C
(bounded: no zero or NaN that would decouple the plates entirely); between the classical
bracket and 1 at 1550 °C; insensitive to W above 10; the no-residue limit with V* = 0 and
γ = 0 recovers the Arrhenius factor of the asthenosphere within 2% at 1550 °C.

## 4. Runs (after commit; `runs submit`, args as #275)

Base: main b4b1c64 (#275's defaults, drag fixed). Paired seeds.

- Evolving, `--duration 1000 --snapshot-interval 50 --cell-dump`, seeds 0–15 (16: the
  classical bracket lost one of 8 seeds to a runaway, so stability needs more seeds; power is
  ample for the primaries):
  - `base` (main, no `--set`),
  - `derived` (`--set lithosphere.drag_derived=1`).
- Fixed mantle, 4 seeds × 300 Myr, `--set thermal.evolve=0 --set thermal.start_temperature=T`,
  T = 1350, 1450, 1550: `sweep-base-T` and `sweep-derived-T` (at 1350 identical by construction;
  run once for base, checked by state hash for derived).
- Sensitivity (if cores allow): `sweep-dry-1550` with `asthenosphere_water=0.3` at 1550 °C, to
  show how far a drier early mantle would move it.

Metrics ([analyse.py](../issue-208/step2/analyse.py), [sweep.py](../issue-208/step2/sweep.py),
means 200–1000 Myr): T_p (end), sea-floor age, plate speed, oceanic heat loss, n(Q) from the
sweep at 1350/1450/1550 °C, continental area, felsic mass, continental thickness and flooding,
largest plate, plate count, deformation rms and unconverged solves, collision stacking, and
stability: failed seeds, maximum speed of any snapshot, maximum deformation rms. Holm over the
four primaries.

**Bounded motion.** Pass if no seed fails and no snapshot exceeds 20 cm/yr mean speed. If a
runaway appears, find the feedback (sheet, velocity solve) before reporting; a floor on the drag
would be tuning and is not planned.

## 5. Review and what changed ([review-plan.md](review-plan.md))

An independent review (given the code and this plan) agreed with the physics and the expected
classical direction (the column law behaves like Arrhenius with an effective ~288 kJ/mol). Folded
in:

- **B1 stability test.** Added a fixed-mantle arm at **1600 °C**, 8 seeds × 500 Myr (drag
  ×0.061), and stability thresholds fixed before the runs, read from every logged snapshot (not
  only means): a seed is **unstable**, even if it recovers, if it fails, or any snapshot has a
  mean speed > 20 cm/yr, a plate RMS speed > 25 cm/yr, or a sheet deformation rms > 10 cm/yr
  (base: ~0.7–0.9; the classical bracket's runaway seed had 9.8 before it blew up). If one
  appears, the first suspects are numerical, each gaining weight ~1/drag: the lagged boundary
  coupling (unscaled `basal_drag`, `dynamics.rs` ~404–446, `sheet.rs` ~707–716), power-law
  softening in the sheet restored only by the drag, and `sheet.rigid_viscosity` (set against
  today's drag). Fixing those is not tuning; a floor on the drag would be.
- **S1 plume traction: implemented, then rejected** (it made the plates ride the plume flow and run away; off by default, see [results.md](results.md)). The plumes' flux is prescribed; a buoyancy-driven flow
  under a weaker asthenosphere is faster, so its traction `c v_m` should not depend on η. With
  the derived drag the plumes' part of the mantle flow is sped up by 1/drag
  (`lithosphere.plume_traction`, on with `drag_derived`; `MantleFlow::velocities(…,
  plume_speed)`); the plumes' volcanism and swells are untouched. The slab return flow stays
  kinematic (§1.5); it is no runaway path either: its gain is the return fraction × geometry (< 1),
  lagged by the mantle's 100 Myr memory of subduction.
- **S3 activation energy, the dominant lever.** A drag-only parameter
  `lithosphere.drag_activation` (default 300 kJ/mol; the slab resistance keeps its 300) and
  1550 °C sweep arms at 140 (the least classical end) and 480 kJ/mol (a stress test).
- **S4.** The residue's offset is ~15% at the central values, 5–60% over column bases 200–660 km
  and V* 2–11 cm³/mol. The shear is already spread over ~130–300 km today (median depth
  ~220 km), so the residue only trims its top. Neutral would need an asthenosphere ~12× drier
  (water ≈ 0.08). The code comment on the column base now says ±3%.
- **S5.** The base arm runs from main b4b1c64; the branch with the switch off is checked against
  it by state hash.
- Could: [drag.py](drag.py) now uses the triangular age distribution as the code (table §2
  within 1%); tests for water = 0 and continuity at the dry solidus added.

Run list after the review (all from the branch commit unless "main"):

| name | args | seeds × Myr |
|---|---|---|
| `base` (main) | – | 16 × 1000 |
| `derived` | `drag_derived=1` | 16 × 1000 |
| `sweep-base-{1350,1450,1550}` (main) | fixed mantle | 4 × 300 |
| `sweep-derived-{1450,1550}` | fixed mantle | 4 × 300 (1350 ≡ base, hash-checked) |
| `fixed1600-derived` | fixed 1600 °C | 8 × 500 |
| `sweep-e140-1550`, `sweep-e480-1550` | `drag_activation=140e3 / 480e3` | 4 × 300 |
| `sweep-water03-1550` | `asthenosphere_water=0.3` | 4 × 300 |
| `sweep-classical-1550` | `drag_viscosity=1` | 4 × 300 |

## References

- Forsyth, D. & Uyeda, S. (1975), *GJRAS* 43, 163–200.
- Fei, H. et al. (2013), Small effect of water on upper-mantle rheology based on silicon
  self-diffusion coefficients, *Nature* 498, 213–215.
- Hirth, G. & Kohlstedt, D. L. (1996), Water in the oceanic upper mantle, *EPSL* 144, 93–108.
- Hirth, G. & Kohlstedt, D. L. (2003), Rheology of the upper mantle and the mantle wedge, AGU
  Monograph 138, 83–105.
- Höink, T. & Lenardic, A. (2008, 2011), *GRL* 35, L10304; *GJI* 186.
- Korenaga, J. (2006), Archean geodynamics and the thermal evolution of Earth, AGU Monograph 164.
- Korenaga, J. (2008), Plate tectonics, flood basalts and the evolution of Earth's oceans,
  *Terra Nova* 20, 419–439.
- Korenaga, J., Planavsky, N. J. & Evans, D. A. D. (2017), *Phil. Trans. R. Soc. A* 375.
- Parsons, B. (1982), Causes and consequences of the relation between area and age of the ocean
  floor, *JGR* 87, 289–302.
- Richards, M. A., Yang, W.-S., Baumgardner, J. R. & Bunge, H.-P. (2001), Role of a
  low-viscosity zone in stabilizing plate tectonics, *G³* 2.
- Saal, A. E. et al. (2002), *Nature* 419, 451–455.
