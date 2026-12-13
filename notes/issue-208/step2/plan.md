# #208 step 2 (+ #271): plate dynamics from the mantle temperature

Issues: [#208](https://github.com/ISibboI/world-simulator/issues/208) (phase 3, step 2 of
[phase3/plan.md §10](../phase3/plan.md)), [#271](https://github.com/ISibboI/world-simulator/issues/271)
(slab buoyancy and oceanic eclogite instead of the `excess_melt` classification shortcut), for
[#272](https://github.com/ISibboI/world-simulator/issues/272) (the sea floor loses 20–30% more
heat than Earth's; the mantle cools 1550 → 1522 °C instead of warming).

Project rules: an Earth-like planet, not Earth; physical plausibility, conservation, plausible
ranges; grid effects (~110 km cells) accepted and explained; physics over tuning; every constant
with a source (*mem.* = cited from memory, as elsewhere in the repo). Epoch 0 = 4.0 Ga, start
ocean 1.25×, `START_CARBON` 1.884e21 mol (PR #269, merged as 30b2763).

## 0. Direction (Sebastian, 2026-12-10)

On the classical-versus-Korenaga question the project leans towards **Korenaga**: where the
physics is open, include the mechanisms his view rests on, where they are well founded —

- the **dehydrated, depleted lid**: a hotter mantle starts melting deeper, the residue loses its
  water to the melt and is ~2 orders of magnitude stiffer (Hirth & Kohlstedt 1996), so the
  stiff lid is thicker, and its depletion makes it buoyant (Korenaga 2003, 2006);
- the **buoyancy of thick crust and residue delaying slab pull** (phase 3 plan §10, review S5);
- **plate bending** at trenches as a major resistance that grows with the lid's thickness cubed
  (Conrad & Hager 1999; Korenaga 2003), so plates in a hotter mantle can be *slower*, the sea
  floor older and the heat loss falling with `T_p` (β < 0; Korenaga 2003, 2006, 2008, 2013).

Physics, not tuning: the classical mechanism (a less viscous asthenosphere, Arrhenius) is in
too. No knob is set to make plates slower; the result reports which way the model goes and
which mechanism dominates, also if it is the classical way.

**What step 2 can and cannot do for #272** (review M4): every coupling is neutral at the
reference mantle, so the model's excess loss *at 1350 °C* (37–42 TW against Earth's ~32, from
its ridge production on the grid) stays. Step 2 changes how the loss depends on `T_p`. A warmer
mantle from β < 0 would offset that bias, not remove it; the results report the loss at the
reference temperature next to `Q(T_p)`, and #272's grid/ridge-production question stays open.

## 1. What is coupled, and the reference

Every coupling is written as a factor or a difference relative to the reference mantle
(`T_ref` = 1350 °C, `REFERENCE_MANTLE_TEMPERATURE`) on top of the calibrated present-day
dynamics (`slab_pull`, `slab_sinking_speed`, `basal_drag`, `neutral_buoyancy_age`,
`self_sustaining_slab_length`, the strength). At `T_p` = 1350 °C and crust without extra melt
every factor is exactly 1 and every difference 0. So the plumbing test of phase 3
(`thermal.start_temperature=1350 thermal.evolve=0 thermal.crust_heat_decay=0` +
today's ocean) must still reproduce main's state hashes, now with all step 2 couplings on —
except where §3 deliberately makes the slab's buoyancy depend on the trench sample's own crust
(also at the reference); that part is checked separately (§9).

Switches (prefix `lithosphere.`, all on by default; for ablations only, not tuning knobs):
`viscosity`, `column` (§3+§4, #271; off = phase 3's relative classification and fixed crust
term), `lid` (§5), `arc_melt` (§6).

## 2. Asthenosphere viscosity (classical direction)

`η(T_p)/η_ref = exp(E/R (1/T_p − 1/T_ref))` (kelvin), E = 300 kJ/mol (wet olivine, Hirth &
Kohlstedt 2003, the eclogite step's `creep_activation`): 0.087 at 1550 °C (11.5× less viscous),
0.30 at 1450 °C.

- **Basal drag** coefficient (`basal_drag × continental_drag_factor` per cell; the torque
  balance, the sheet, the breakup analysis, the statistics) × `η/η_ref`. The boundary shear
  coupling and the collision coupling are expressed in units of `basal_drag` but are faults and
  belts in the lithosphere, not asthenosphere: unchanged.
- **Slab resistance** (`slab_resistance`): its coefficient is split into the mantle's viscous
  resistance to the sinking slab (× `η/η_ref`) and the bending of the plate into the trench
  (§5, not the asthenosphere). Share of bending at the reference: `B_0` = 0.4 (Conrad & Hager
  1999: bending can dissipate a large part of the slab's energy, their preferred estimates
  ~40%, *mem.*; Buffett 2006 lower, Korenaga 2003 higher; one constant, stated with its range).

## 3. Slab buoyancy from the column (#271)

Today `slab_buoyancy(age, length)` = `[θ(age) f(L) − θ(a_n) f(min(L, L_s))] / N` with
`θ(a) = √(a/100 Myr)` (thermal pull ∝ lithosphere thickness), `a_n` = 10 Myr
(`neutral_buoyancy_age`: 7 km crust outweighs the thermal contraction below it), `L_s` = 150 km
(`self_sustaining_slab_length`: "the crust floats only to 80–100 km, then eclogite"),
`f(L) = L / 600 km`, `N` the full reference slab. In the model's own units, one unit is the
thermal pull per area of a 100 Myr slab, `U = D_0 / θ(a_n)`, with `D_0` = 7000 m × (3300 −
2900) kg/m³ = 2.8 × 10⁶ kg/m², the reference crust's deficit.

New, per trench cell from its own crust sample (the slab's deep part is taken to be made of the
same crust as the arriving sample: the segment has no memory of what it subducted; stated):

    B = [ s_T θ(age) f(L) − S/U · f(min(L, L_u)) + (P − P_0)/U · (f(L) − f(min(L, L_u))) ] / N

- **Thermal pull** `s_T = (ρ_a/ρ_0)(T_p − T_s)/(T_ref − T_s)`: the contraction of the cooled
  lithosphere is `ρ α ΔT` times its thickness; `ρ_a` = the mantle at `T_p`
  (`eclogite::mantle_density`, α = 3 × 10⁻⁵). 1.142 at 1550 °C.
- **Shallow, unreacted column** `S` (kg/m²): the crust's deficit against the asthenosphere at
  `T_p`, `h ρ_a − h ρ_c` (crystalline crust; sediment left out as before), plus the **extra
  depletion buoyancy** of the residue of the hot mantle's extra melt, `β_d × M_x` with the extra
  melt's mass `M_x` = `Crust::excess_melt_mass` (the tracer of phase 3) and `β_d` = 0.04: the
  residue is lighter by `Δρ/ρ ≈ β_d F` (Schutt & Lesher 2006: 0.4–1.1% at F = 0.2, i.e. β_d
  0.02–0.06; Jordan 1979; Oxburgh & Parmentier 1977), and `∫Δρ dz = β_d ∫ρ F dz` = β_d × melt
  mass. The reference residue is in the calibration (`a_n`); only the extra counts. Korenaga's
  mechanism; at 1550 °C: crust 7.08 + residue 1.91 = 9.0 × 10⁶ kg/m² against 2.8 at the
  reference.
- **Eclogite** below the unreacted length `L_u`; the deep column `P` (kg/m², positive pulls):
  the mafic crust as eclogite against the asthenosphere, `h_m (ρ_e − ρ_a)`, the felsic crust at
  its own density (`h_f (ρ_c − ρ_a)`, buoyant: continental crust stays light at depth), less
  the extra residue (harzburgite stays buoyant at all depths, `β_d M_x`). `ρ_e` = the eclogite
  step's 3450 kg/m³ for basaltic crust, mixed linearly by the crust's density towards 3300 for
  its olivine cumulates (phase 3 §4: 2972 kg/m³ = 18% olivine → 3423). `P_0` = the reference
  crust's (7 km × 150 = 1.05 × 10⁶): the calibrated `slab_pull` already contains it (the model
  treats today's deep crust as neutral: eclogite 1.05 against residue ~1.0 × 10⁶ — consistent).
- **Where the crust turns to eclogite** (the same rule as #228 / PR #261, `eclogite.rs`): the
  transition pressure at the slab crust's temperature, `1.2 GPa + 1 MPa/K (T − 800 °C)`, plus
  the reaction's kinetic delay, the reaction time `τ(T)` = 1 Myr × Arrhenius (250 kJ/mol) times
  the slab's descent rate `w` (unreacted metastable basalt is carried deeper in cold slabs;
  Kirby et al. 1996; Hacker 1996). Depth `z_e(T) = z_tr(T) + w τ(T)` (the closed form of the
  integral of the unreacted fraction `exp(−t/τ)`), slab crust temperature `T = 800 °C + (T_p −
  T_ref)` (the eclogite step's reference temperature, warmed with the wedge one to one; the
  slab top at 50–100 km is 600–900 °C today, Syracuse et al. 2010, *mem.*), `w` = 3 cm/yr
  (5 cm/yr at ~37°). At the reference: 40 km + 30 km = ~70 km; `L_u = L_s × z_e(T)/z_e(T_ref)`
  (so exactly 150 km at the reference, the "80–100 km" of the current docstring). At 1550 °C:
  τ = 0.012 Myr, `z_e` ≈ 47 km, `L_u` ≈ 100 km — hot slabs eclogitise early (Sizova et al.
  2010; van Hunen & van den Berg 2008).

Numbers at 1550 °C for normal hot ridge crust (23 km, 2972, extra melt 0.70): `S/U` = 1.02
(reference 0.316): the shallow column is neutral only at ~80 Myr (crust alone ~49 Myr; plan
§10 estimated ~60). The deep column: eclogite 3.29, residue −1.91 → `(P − P_0)/U` = +0.04. A
full 600 km slab of 60 Myr pulls `1.142 × 0.775 − 1.02 × 0.167 + 0.04 × 0.833 ≈ 0.75` against
the reference's 0.70: established slabs pull as before (the thermal pull is larger, the
eclogite comes earlier), while **young and short slabs are buoyant much longer**: subduction
initiation and young slabs (where `initiation_strength` adds `slab_pull × (−B)`) are
resisted — Korenaga's direction, by the physics, not by a rule.

`sinking_slabs` (the mass of slabs for the mantle flow) gets the same thermal scale `s_T`.

## 4. The subduct-or-resist decision (`resists_subduction`, #271)

The binary decision (accrete or stack instead of subduct; collisions; polarity) stops judging
the reference-equivalent column. It judges the absolute column, with Cloos (1993)'s criterion
written as physics: crust resists subduction where its crustal buoyancy exceeds the thermal
contraction of the fully cooled plate, so that the column cannot become negatively buoyant at
any age. The model's threshold, 2000 m (dry; 16.5 km of 2900 crust; Cloos's ~17 km plateaus),
is that contraction at today's mantle: the GDH1 plate's subsidence from ridge to old floor,
3051 m wet = 2103 m dry. Both sides change with `T_p`:

- the crust's buoyancy against the hot, lighter asthenosphere: `crustal_buoyancy + h (ρ_a −
  ρ_0)/ρ_0`;
- the threshold × `s_T` (the fully cooled plate contracts `ρ α ΔT` more; the plate thickness,
  ~95 km in GDH1, is kept).

At 1550 °C, normal hot ridge crust has 2160 m against a threshold of 2285 m: it subducts, with
a margin of 5%; ~30 km arc or stacked hot crust resists (phase 3's evaluation: ~3% of the
surface). Normal ridge crust would resist above ~1600 °C. The extra residue is *not* added
here: the 2000 m are calibrated on plateaus (Cloos), which are thick crust over their own thick
residue in the same proportion as hot ridge crust; adding it again would count it twice for
them. With it, hot normal crust would jam above ~1500 °C: stated as the main uncertainty, and
measured offline on the cell dumps (share of trench crust that would jam with it). The
age-dependent part of the buoyancy is in the slab force (§3).

`T_p` is passed into `resists_subduction(mantle_excess)` (a small argument at ~20 call sites in
`dynamics`, `boundaries`, `polarity`, `events`). `is_continental`, `thermal_weight`,
`is_oceanic` and the subduction-erosion floor keep the reference equivalent (they are about
the lithosphere's class and its thermal state, not the subduct-or-resist decision); since
`relative_buoyancy ≤ crustal_buoyancy`, continental (≥ 3000 m relative) still resists.
`excess_melt` stays for mass, height and carbon.

## 5. The lid: thinner by temperature, thicker by dehydration (strength, bending)

Lithosphere thickness at thermal age `t` over mantle `T_p`:
`h(t, T_p) = max(h_th, h_dry)`,

- `h_th = 2√(κ t) erf⁻¹((T_i − T_s)/(T_p − T_s))`, the depth of a fixed isotherm `T_i` =
  1200 °C (the base of the thermal lithosphere at today's mantle, ~0.9 ΔT) in the half-space
  solution, `t` capped at the plate's full thickness (100 Myr, `FULL_STRENGTH_AGE`): thinner in
  a hotter mantle (×0.75 at 1550 °C);
- `h_dry = 62 km × (T_p − T_sol)/(T_ref − T_sol)`, the dehydrated residue down to where dry
  melting starts (2 GPa at 1350 °C, 3.7 GPa at 1550 °C, `T_sol` = 1120 °C as in phase 3):
  115 km at 1550 °C (Korenaga 2006: ~60 km today, about twice that in the Archean, *mem.*).

The lid factor `λ = h(t, T_p)/h(t, T_ref)` (1 at the reference) multiplies

- the thermal term of the lithosphere's strength (`weak_zones::lithosphere_strength`,
  `sheet_strength`, the swell load's lithosphere): at 1550 °C young lithosphere is up to 1.85×
  stronger (dry lid), old lithosphere 0.9× (thinner thermal lid);
- the bending part of the slab resistance as `λ³` at the slab's age (bending ∝ η h³; Conrad &
  Hager 1999; Korenaga 2003). At 1550 °C: ×6.4 at 20 Myr, ×2.1 at 50 Myr, ×0.73 at 100 Myr.

Together with §2: slab resistance at 1550 °C ≈ `0.6 × 0.087 + 0.4 λ³` = 2.6× the reference for
20 Myr slabs, 0.88× for 50 Myr, 0.34× for 100 Myr.

## 6. Arc throughput

New arc crust per subducted sample (`arc_crust_per_subduction`) × the wedge's melt
productivity `(T_p − T_sol)/(T_ref − T_sol)` (×1.87 at 1550 °C), like the ridge's melting
column (phase 3 §6). The wedge carbon stays per subducted area. Recycling (subduction erosion,
foundering) already follows the rates and the Moho temperature.

## 7. Diagnostics (log line `lithosphere:` every snapshot)

η factor, lid factors (10 and 50 Myr), the trench-cell shares: trench cells whose slab is
buoyant (`B < 0`), convergent contacts whose lower-plate crust resists (jam), mean slab
buoyancy; the jam share with the residue counted (§4's uncertainty, computed per sample).
Analysis adds: oceanic heat loss and its value at the reference temperature, mean sea-floor age
(per area), plate speed (`mean speed`), `T_p(t)`, the effective β from
`d ln Q / d ln ΔT` across runs.

## 8. Evaluation

8 seeds × 1000 Myr (`--duration 1000 --snapshot-interval 50 --cell-dump`), all through `runs`:

| label | args |
|---|---|
| base (main 30b2763) | — |
| **step2** (all on) | — |
| visc (viscosity only) | `lithosphere.column=0 lithosphere.lid=0 lithosphere.arc_melt=0` |
| column (buoyancy + eclogite only) | `lithosphere.viscosity=0 lithosphere.lid=0 lithosphere.arc_melt=0` |
| nolid (all but §5) | `lithosphere.lid=0` |

(Cheaper ablations, 4 seeds × 500 Myr, if the GitHub queue is long.) Metrics: phase 3's
`analyse.py` (T_p, heat flows, land, freeboard, climate, carbon, crust, foundering, runtime) +
§7. Statistics: per-seed means over 200–1000 Myr; **paired** permutation test (sign flips of
the 8 per-seed differences, exact, 256 permutations; same seed = same generated planet) against
base, and an unpaired permutation test where pairing does not hold (ablations of different
code); no optional stopping (the 8 seeds are fixed beforehand), the seeds are the replicates.
Failure criteria, stated beforehand: snowball/runaway; continental crust < 2% or no trenches;
any budget not closing; `T_p` outside 1300–1800 °C; plates > 15 cm/yr mean.

The main question — does coupling bring the sea-floor heat loss and `T_p` to plausible values?
— is answered from the T_p course, the oceanic loss at fixed T_p (the reference-temperature
value), the mean sea-floor age and the plate speed, with the ablations naming the dominant
mechanism. No target curve is prescribed (Herzberg 2010, Korenaga 2013 are context).

## 9. Tests

- Factors: η, `s_T`, λ, the arc factor exactly 1 at the reference; monotone; values at 1550 °C.
- Slab buoyancy: the reference sample reproduces today's function exactly; hot crust is buoyant
  longer when short; a full hot slab pulls; felsic crust stays buoyant deep.
- Eclogite depth: the reference gives `L_s`; hotter → shallower.
- `resists_subduction`: at excess 0 identical to before; normal hot crust at 1550 °C subducts,
  23 km + 8 km arc resists; normal crust at 1650 °C resists.
- Plumbing: 1350 °C fixed, today's ocean, no crust decay: main's state hashes with
  `lithosphere.column=0` (and the hash difference with it on comes only from non-standard trench
  samples; documented).
- Carbon closure and the crust ledger (existing tests on the default start).

## 10. Overlaps and risks

- PRs #266/#270 (layered crust) change `Crust` in `crust.rs`; #256/#260 change strength and
  sheet code (`weak_zones`, `sheet`): mechanical conflicts at the strength and drag sites; the
  new physics lives in a new module `tectonics/lithosphere.rs` to keep them small.
- Plate speeds can change by large factors (η 11×): plates faster than ~10 cm/yr move more than
  a cell per step; watched as a failure criterion.
- Many constants (β_d, `B_0`, `T_i`, the slab temperature, `w`) are uncertain; the results
  state which ones decide, rather than tuning them.

## Changes after the review ([review-plan.md](review-plan.md))

The sections above are the plan as reviewed; these changes supersede them where they differ.

- **One column convention (M1, M2c).** Compositional contrasts are taken at a common
  temperature (`h (ρ₀ − ρ_c)`, eclogite `ρ_e − ρ₀`); all thermal effects are in `s_T = (T_p −
  T_s)/(T_ref − T_s)` (1.149 at 1550 °C; no `ρ_a`, which counted the crust's own contraction
  twice). The extra residue (`β_d M_x`) is counted explicitly in both the slab force and the
  decision (Korenaga's mechanism; only the extra, so the reference is untouched). The
  calibration `a_n` = 10 Myr is the crust alone (`U` matches the half-space contraction of
  100 Myr lithosphere, 8.85 vs 8.5 × 10⁶ kg/m²); the reference residue is not in the model.
- **The subduct-or-resist decision (M2).** The absolute Cloos criterion flips *all* normal sea
  floor at one mantle temperature (~1500 °C with the residue, ~1560 °C without, ~1400 °C with
  §5's thinner plate): a knife edge set by modelling choices. Physically, Cloos's binary is the
  decoupling of crust that stands out above the plate it rides on (plateaus, arcs, margins);
  the fate of normal sea floor is the slab's force balance (§3), where young hot slabs are
  buoyant, resist initiation (`initiation_strength = slab_pull·(−B)`) and do not pull. So:
  crust resists where its column buoyancy (crust + extra residue) exceeds that of the normal
  ridge crust of the step's mantle by today's margin (2000 − 848 m), scaled with the pull of a
  full slab of normal crust at the reference age relative to today's (`r` ≈ 1.04 at 1550 °C).
  Normal crust is therefore never jammed by the binary rule, at any `T_p`; whether it subducts
  is the force balance. At the reference this is exactly today's 2000 m. The share that the
  absolute rule would jam is logged (`absolute`) for comparison. Unlike phase 3's tracer-based
  relative classification, the reference is the *current* mantle's normal crust, and the
  buoyancy of thick hot crust acts in the dynamics.
- **Deep slab (M3).** The deep (eclogitised) part of the slab is the normal ridge crust of the
  step's mantle (what subducted over the last ~10 Myr), the shallow part (≤ `L_u`, ~2–3 Myr of
  convergence) the arriving sample. No per-segment memory (simplest fallback; stated).
- **Lid (S1).** The strength (weak zones, sheet, swell, breakup) gets only the thermal lid's
  factor (the 1200 °C isotherm's depth, ×0.76 at 1550 °C): yield strength is carried by the
  cold top. The dehydrated layer enters only the bending: `max(h_th, h_dry)` (Korenaga 2003).
  This departs from §0's "stronger lid" for the strength; Korenaga's stiffening acts through
  the bending.
- **Bending exponent (S2).** `lithosphere.bending_exponent` = 3 (fixed bending radius); 1 is
  the sensitivity case (radius ∝ thickness; Buffett 2006, Ribe 2010). Reported, not tuned.
- **Ridge push (S3)** × `s_T` (also the sheet's ridge-push field).
- **Arc throughput (S4).** Flux melting, not dry decompression: `(T_p − T_wet)/(T_ref −
  T_wet)` with the wet solidus ~1000 °C (Grove et al. 2006, *mem.*): ×1.57 at 1550 °C. No
  water-flux cap (stated). Kept on (the brief's scope), ablated.
- **Evaluation (M5, S5–S8).**
  1. *Fixed-mantle sweep* (`thermal.evolve=0`, `thermal.start_temperature` = 1350, 1450, 1550,
     1650 °C; 4 seeds × 300 Myr; metrics over 100–300 Myr): step2, `visc` (viscosity only),
     `column` (column + lid + arc, no viscosity), and at 1550 °C `bend1`
     (`bending_exponent=1`). Gives `Q(T_p)`, plate speed, sea-floor age, trench and jam shares
     directly, hence β and the dominant mechanism. step2 vs `column=0` at 1350 °C (= `visc` at
     1350, where viscosity is 1) is the measured change at today's mantle (S8).
  2. A 0-D prediction `C dT/dt = H(t) + Q_core − Q(T_p)` with that `Q(T_p)`, before the long runs.
  3. *Evolving runs*, 8 seeds × 1000 Myr: base (main 30b2763), step2, and the ablations visc,
     column, nolid.
  - Statistics: per-seed means over 200–1000 Myr; **paired** exact permutation tests (sign
    flips of the 8 per-seed differences, 256 permutations; all configurations start from the
    same generated planet, checked by the t = 0 state hash) for all comparisons. Primary
    metrics, declared now: `T_p` at 1000 Myr, the oceanic loss normalised to the reference
    temperature, mean sea-floor age, plate speed; Holm over these four; everything else
    exploratory. The seeds are the replicates; no seeds added after a first look.
  - Plates faster than ~10 cm/yr are a result if the budgets close (substeps keep them below
    half a cell per substep; runtime is watched). A share of buoyant trench cells near 1 or no
    subduction for > 200 Myr is a declared *regime* outcome (stagnant/episodic lid), not a
    failure.
- **Frames of the other tests (S9).** Relative (reference-equivalent, phase 3): `is_continental`,
  `thermal_weight`, `is_oceanic`, `is_continental_origin(_column)` (strength thinning, orogeny
  marks, rifting, crustal flow), the subduction-erosion floor. Step 2's criterion: every
  subduct-or-resist decision (`resists_subduction`: trench/collision classes, polarity,
  accretion and collision stacking, initiation, events). A thinned hot margin can be
  "continental origin" by the relative test and subduct by the criterion; both are about
  different things (the lithosphere's class vs. its decoupling).
- η at 1450 °C is 0.275 (not 0.30).
