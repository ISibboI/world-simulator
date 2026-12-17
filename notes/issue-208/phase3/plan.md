# #208 phase 3: radiogenic heat, the mantle temperature, and what it drives

Issue: <https://github.com/ISibboI/world-simulator/issues/208> (`complexity: high`). Phase table
in [../plan.md](../plan.md): "radiogenic heat (input, U/Th/K decay) + mantle temperature (state,
parameterised thermal evolution with a Urey ratio). Mantle T drives ridge melt (oceanic crust
thickness, ridge depth → freeboard), plate speed/viscosity, arc crust production, lithosphere
strength, degassing per melt … Revisit the 1.5× start ocean with the hotter mantle's ridge
depth."

Project goal: an Earth-like planet, not Earth. Physical plausibility, conservation and plausible
ranges; Earth's history only orients the values; grid effects (~110 km cells) are accepted.
Barren preset only; every run starts at epoch 0 (4.0 Ga, right after the oceans rained out, no
sediment), and the time-dependent inputs evolve from there. Later-epoch starts are gone (#245).

Delivery (from the brief):

1. **Core PR** (this plan, §1–§9): radiogenic heat as an input, the mantle potential temperature
   `T_p` as simulated state with a thermal evolution, its start value, and its feeds: ridge crust
   (thickness, density) → ridge depth and freeboard; the eclogite step; degassing per melt. The
   1.5× start ocean is revisited with numbers, as a decision for Sebastian.
2. **Only if 1 is sound** (§10, same PR or stacked follow-up): plate speed and viscosity,
   lithosphere strength, crust throughput.
3. **Composition** (TTG, more mafic early crust): not now; how it builds on #263 (§11).

## 1. Radiogenic heat production (a time-dependent input)

New module `src/tectonics/thermal.rs` (beside `eclogite.rs`; the mantle flow module `mantle.rs`
is about plumes and slabs and stays as it is).

Heat production per kg of element today and decay constants (Turcotte & Schubert, *Geodynamics*
Table 4.2, *mem.*):

| isotope | W/kg of isotope | λ (1/Gyr) | share of the element |
|---|---|---|---|
| ²³⁸U | 9.46e-5 | 0.155 | 0.9928 |
| ²³⁵U | 5.69e-4 | 0.985 | 0.0072 |
| ²³²Th | 2.64e-5 | 0.0495 | 1 |
| ⁴⁰K | 2.92e-5 | 0.554 | 1.17e-4 |

Composition: bulk silicate Earth of McDonough & Sun (1995): U 20 ppb, Th/U 3.9, K/U 12 400. That
is 19.5 TW for 4.0e24 kg today, with shares ²³⁸U 0.386, ²³⁵U 0.017, Th 0.423, K 0.174. The relative
heat production at age `a` (Gyr before today) is `Σ sᵢ exp(λᵢ a)` ([history.py](history.py)):

| age (Ga) | 4.0 (epoch 0) | 3.5 | 3.0 | 2.5 | 2.0 | 1.0 | 0 |
|---|---|---|---|---|---|---|---|
| × today | **3.70** | 2.91 | 2.35 | 1.94 | 1.64 | 1.24 | 1 |

(The issue's "2–3×" was a rough number; 3.7× at 4.0 Ga follows from the half-lives; ⁴⁰K and
²³⁵U make most of the difference.)

Split between mantle and crust. The model's continental crust is today's volume at every epoch
(Korenaga's crust, phase 1), and its crust model already produces ~0.9 µW/m³ (felsic) and 0.2
(mafic) today: `0.4 × 5.1e14 m² × 35 km × 0.9 µW/m³ ≈ 6.4 TW`, as Earth's crust (~7 TW; Rudnick
& Gao 2003; Jaupart et al. 2007, *mem.*). So the mantle keeps **13 TW today** (BSE 20 − crust 7),
and both decay with the same factor (`H_m(t) = 13 TW × f(age)`: 48 TW at epoch 0). The crust's
heat production (the eclogite step's `felsic_heat_production`, `mafic_heat_production`) is
multiplied by the same factor (the same elements in the same ratios; the early crust's composition
is §11's question). The factor is a function of the run time only (age = 4000 Myr − time), like
the Sun and the day; past today it keeps decaying.

Transcendental math (`exp`) goes through `crate::math` (Clippy, `--web-math`).

## 2. The mantle temperature (simulated state) and its evolution

State: `T_p`, the potential temperature of the convecting mantle (°C), in `Simulation`
(`MantleThermal { temperature, heat flows of the last step }`), in the state hash, logged every
step. Evolution, once per tectonic step (explicit Euler; the time constant `C ΔT/Q` is ~Gyr, the
step 1 Myr):

    C dT_p/dt = H_m(t) + Q_core − Q_loss

- `C = 5.0e27 J/K`: the mantle's mass 4.0e24 kg × c_p 1250 J/(kg K).
- `Q_core = 10 TW`, constant: the core–mantle boundary heat flow, 5–15 TW (Lay et al. 2008,
  *mem.*). The plumes carry part of it back up; the model's plume swells are not added to the
  surface loss (simplification, documented).
- **`Q_loss` from the model's own plates** (the "heat loss scaling with plate speed and area"
  option of the brief):
  - oceanic: the GDH1 plate model's heat flow (Stein & Stein 1992; the same model the bathymetry
    uses), `q(t) = 510 t^(−1/2)` mW/m² for t ≤ 55 Myr, `48 + 96 e^(−0.0278 t)` after, per cell
    of the thermal age `Crust::age(time)`, scaled with `(T_p − T_s)/(1350 − T_s)` (half-space and
    plate cooling are linear in the temperature contrast). To be robust on the grid near ridges
    (the cell of age 0.1 Myr would carry 1.6 W/m²), each cell gives the mean flux over the last
    step, `(E(t) − E(max(t − dt, 0)))/dt` with the cumulative heat `E(t) = ∫q`, exact also for
    cells born during the step. Weighted by the crust's `thermal_weight` (the same weight as the
    thermal uplift).
  - continental: the basal (mantle) heat flow below thick lithosphere, the eclogite step's
    `continental_basal_heat_flow` (30 mW/m²), scaled with the same temperature ratio, with
    weight `1 − thermal_weight`.
  - So the loss emerges from the area–age distribution of the model's sea floor: faster plates
    and more ridge mean younger, hotter sea floor and more loss. With the plates' speed fixed
    (step 1 does not change it) the loss is linear in `T_p − T_s`: `Q ∝ ΔT^(1+β)` with `β = 0`.
- Surface heat flow (exposed for the energy tracker #265, `Simulation::heat_flow()`, total and
  per cell): `Q_loss` + the crust's radiogenic heat (felsic and mafic heat production × thickness
  × the decay factor). Not part of the mantle balance (the crust's heat leaves at once).

Check at t = 0 (the generator's sea floor: mean age 60 Myr): oceanic 31.4 TW at the reference
temperature, continental 6.1 TW; Earth: oceans 32 TW incl. hotspots, continents' mantle part
~6–7 TW (Jaupart et al. 2007, *mem.*). The model's sea floor loses heat like Earth's.

**Why β = 0 (and not the classical scaling).** Classical boundary-layer convection (`Nu ∝ Ra^β`,
β ≈ 1/3, with an Arrhenius viscosity) run backwards from today's Urey ratio (~0.3) gives a
"thermal catastrophe": the mantle would have been molten before ~1–2 Ga (Christensen 1985;
Korenaga 2006's "hot mantle paradox", *mem.*). Petrology says ~1500–1600 °C in the Archean
(Herzberg et al. 2010: non-arc basalts 1500–1600 °C at 2.5–3.5 Ga, *mem.*). Korenaga (2003,
2006) resolves the paradox with plate tectonics whose heat flow is insensitive to (or falls with)
the mantle temperature: a hotter mantle melts deeper, makes a thicker dehydrated and stiff
lithosphere, and plates move slower. The model's plates have no such dependence in step 1 (their
speed is the torque balance's, independent of `T_p`), so the loss scales with `ΔT` only — the
middle ground (β = 0) between the catastrophe and Korenaga's β < 0. Step 2 (§10) can add the
speed's dependence; then β becomes emergent.

Offline check ([history.py](history.py), Earth-like reference loss 38 TW at 1350 °C, mantle
13 TW, core 10 TW): starting at **1558 °C** at 4.0 Ga, the mantle warms to a peak of 1586 °C at
3.3 Ga (1582 °C after 1000 Myr), then cools to 1350 °C today at −95 K/Gyr (present Urey ratio
0.34, secular cooling 15 TW). This is Herzberg's and Korenaga's shape (warming in the early
Archean while the heat production is high, a peak at ~3 Ga, cooling since). Sensitivity of the
start that reaches 1350 °C today: 1367–1748 °C for mantle heat 16–10 TW or core 15–5 TW; β = 1/3
gives 1618 °C, β = −0.15 1535 °C.

## 3. The start value

**`T_p(0) = 1550 °C`** (`thermal.start_temperature`): the reference history's 1558 °C, rounded,
inside Herzberg's 1500–1600 °C. The in-model evolution then depends on the model's own heat loss
(§2); it is not tuned to reach 1350 °C at 4 Gyr (the runs are 1000 Myr). `--set
thermal.start_temperature=` and `thermal.evolve=0` (keep `T_p` fixed) are the switches;
`thermal.start_temperature=1350` with `thermal.evolve=0` must reproduce main's state hashes (with
the ocean decision undone: `--set ocean_volume=…`), the plumbing test.

## 4. Ridge crust: thickness and density (the main feed)

- **Thickness**: `ridge_crust_thickness(rate, T_p − 1350)` (#141's hook, 80 m/K, McKenzie &
  Bickle 1988): 23 km at fast spreading for 1550 °C. The ridge gap fill (`boundaries.rs`, the one
  call) and the volcanic activity (`activity.rs`) get the excess; the gap fill without an opening
  rate (`new_oceanic_crust` in `boundaries.rs`) gets the fast-spreading thickness at `T_p`.
- **Density** (new): hotter mantle makes MgO-richer primary melts (Herzberg et al. 2010:
  `T_p = 1463 + 12.74 MgO − 2924/MgO`: 11.3 wt% at 1350 °C, 19.0 at 1550 °C), which crystallise
  olivine cumulates. Mass balance with Fo90 olivine (49.4 wt% MgO, 3300 kg/m³) and the reference
  crust (the model's 2900): olivine share `x = (MgO − 11.3)/(49.4 − 11.3)` = 0.20 at 1550 °C,
  density `1/((1−x)/2900 + x/3300)` = **2972 kg/m³** (2941 at 1450 °C). A lower bound: picritic
  gabbro is also pyroxene-richer than MORB gabbro. Without it, the 23 km crust would stand 2.8 km
  higher than 7 km crust instead of 2.1 km.
- **Initial sea floor** of the generator: the start's ridge crust (thickness at fast spreading
  and density at `T_p(0)`), so that the start does not jump at t = 0. The isostatic reference
  (`COMPENSATION`: 7 km crust at 5651 m when fully cooled) stays.
- **Consequence**: the sea floor stands **~2.1 km higher** (wet; 23 km × (3300−2975)/3300 = 2265
  m dry vs 848 m for 7 km), i.e. the ocean basins hold ~0.65 × 10¹⁸ m³ less water (half of
  today's ocean). This is the freeboard effect of a hot mantle (Flament et al. 2008, *mem.*:
  emergence of the continents only once the mantle cooled, ~2.5 Ga). See §7.
- Not changed: the GDH1 subsidence curve (its amplitude would grow ~11% with `ΔT`, but whether
  the ridge rises or the old floor sinks relative to the continents' cold lithosphere needs a
  lithosphere model; left out and stated); slab pull (step 2); plume crust (it would follow the
  plume's excess temperature, #141 option C; later).

## 5. Classification relative to the crust of its time (needed by §4)

The crust classes have present-day thresholds that 23 km oceanic crust breaks:

| threshold | value | 23 km hot ridge crust |
|---|---|---|
| `MAX_OCEANIC_THICKNESS` (oceanic vs transitional) | 12 km | transitional: no subduction initiation, no sea-floor age |
| `SUBDUCTION_RESISTANCE_BUOYANCY` (Cloos 1993: accretes instead of subducting) | 2000 m dry (16.5 km of 2900) | 2265 m: resists, all new sea floor accretes |
| `CONTINENTAL_BUOYANCY` (continental, no thermal uplift) | 3000 m | 2265 m at 1550 °C, 3000 m at ~1640 °C |

Without a change, a mantle hotter than ~1480 °C stops the subduction of all new sea floor. That
is the Archean "buoyant thick crust" debate (Davies 1992; van Hunen & van den Berg 2008: subduction
in a mantle up to ~200 K hotter works, with frequent slab break-off; Sizova et al. 2010, *mem.*),
but here it would be an artefact of thresholds calibrated on today's crust: the model has no
slab eclogitisation (once in the slab, thick mafic crust turns to eclogite, 3450–3500 kg/m³, and
pulls; #141's deferred point), so it cannot decide this question physically.

**Decision (proposed; for Sebastian):** the thresholds judge crust relative to the normal ridge
crust it formed as. A new tracer `Crust::mantle_excess` (K): the excess potential temperature of
the mantle that the sample's oceanic crust melted from, mixed by mafic mass like
`Crust::floor_birth` (it travels with it through `FloorMix`; crust without sea floor has 0).
The classification subtracts the hot ridge crust's excess (`80 m/K × excess` of thickness and the
matching excess of crustal buoyancy at its density) before comparing with the thresholds. So
normal crust of every mantle temperature is oceanic and subducts, and plateaus and stacked crust
that stand out above it still resist. At `excess = 0` everything is as before. The
alternative (absolute thresholds) is stated in the PR with its effect.

The tracer is per sample (not the current `T_p`), because a sample's class must not change
without the sample changing, and the crust class is evaluated in ~200 places without access to the
simulation. Sea floor lives < 200 Myr, during which `T_p` changes by ≲ 20 K (1.6 km of crust),
so it is close to "relative to today's ridges" anyway.

## 6. The other feeds

- **Eclogite step (#228)**: `Simulation::eclogite_mantle_temperature()` returns `T_p` (the one
  hook in `eclogite.rs`); `eclogite.mantle_temperature` is no longer a `--set` parameter (its
  field stays as the unit tests' reference). The crust's heat production in the Moho temperature
  is multiplied by the decay factor (§1), in `founder_eclogite` (a scaled copy of the
  parameters, no change to the functions). At 1550 °C the mantle is 0.6% lighter (contrast
  +13%), the Moho of young lithosphere ~15% hotter; at 4.0 Ga the crust's radiogenic Moho warming
  is 3.7× today's (felsic 35 km: ~110 → ~400 K), which reaches mixed columns (arc roots on
  continents; crust of continental origin is all felsic in the tracer and does not founder).
  Ablation switch `thermal.crust_heat_decay=0`.
- **Degassing per melt** (`carbon.rs`): ridge CO₂ is incompatible and leaves the mantle at small
  melt fractions, so the ridge degassing per area scales with the mantle processed, the height of
  the melting column, `∝ (T_p − T_sol)` with the dry solidus at the surface `T_sol` = 1120 °C
  (Hirschmann 2000, *mem.*; melting starts at ~2 GPa at 1350 °C, ~3.7 GPa at 1550 °C), not with
  the melt mass: per kg of melt the ridge CO₂ is diluted by `(T_p − 1120)/(1350 − 1120) × H₀/H`
  (0.57 at 1550 °C: ×1.87 per area, ×3.3 melt). The arcs' wedge carbon (`wedge_carbon`, per kg of
  subducted crust) is a per-area rate in substance (the arc crust is per subducted sample), so it
  is applied per kg of reference-thickness crust: the subducted mass is scaled by
  `7 km × 2900 / (thickness × density of the current normal ridge crust)`. Both are accumulated in
  the tectonics as cumulative drivers (`ridge_melt_carbon`, `subducted_crust_area_equivalent`),
  scaled with the step's `T_p`, so the carbon module's differences stay exact. The slab's
  sediment, carbonate and altered-crust carbon are per sample and stay. Plume degassing stays
  (#229). Mantle carbon and water are #235.
- **New sea floor area** (seafloor weathering, serpentinization) already comes from the area
  (#141); the #241 cap uses the actual thickness. No change.

## 7. The start ocean (decision for Sebastian, with numbers)

Phase 1 chose 1.5× today's ocean (Korenaga et al. 2017: net regassing; Dong et al. 2021: a hotter
mantle stores less water), and said that a hotter mantle floods the continents too, so phase 3
must revisit it or count the effect twice. With §4 the basins hold ~0.65e18 m³ less (half of
today's ocean). Measured before the long runs (`--duration 0`, seed 0, plus the first 20 Myr):
land fraction, flooded share of the continental crust and freeboard for ocean factors 0.75, 1.0,
1.25, 1.5 with the hot mantle (and 1.5 at 1350 °C for reference). Then 8 seeds × 1000 Myr with
**1.5×** (phase 1's choice, kept for the comparison) and with the factor that gives about the same
land at t = 0 as main (expected ~1.0×). The PR states both and leaves the choice to Sebastian;
the code default is the one that keeps the planet Earth-like by the land criterion, if the 1.5×
run is a water world.

Note: Korenaga et al.'s larger early ocean comes with **slower** early plates (older, deeper sea
floor); in step 1 the plates' speed does not depend on `T_p`, so the deeper sea floor of their
model is missing here. Step 2 can change this.

## 8. Outputs

- Log line every snapshot: `mantle: T_p, radiogenic heat (mantle, crust) TW, core TW, loss
  (oceanic, continental) TW, surface heat flow TW and mW/m², Urey ratio, normal ridge crust km /
  kg/m³`. Statistics fields for `analyse.py`.
- `Simulation::mantle_temperature()`, `Simulation::heat_flow()` (struct with the flows in W, and
  per cell in W/m²) for #265.
- UI: one output row "Mantle" in the "Simulation and planet" panel (T_p and the surface heat flow
  in mW/m²), like the day length row; no input, no layout change (shared egui code, the web frame
  gains two floats). Touch targets and fonts unchanged.

## 9. Tests

- Decay factor: 1 today, 3.70 at 4.0 Ga, monotone; shares sum to 1.
- Mantle step: energy balance (C ΔT = (H + Q_core − Q) dt); a fixed temperature with
  `evolve = 0`; cooling when the loss exceeds the input.
- GDH1 cumulative heat: continuous at 55 Myr; step mean equals q at mid-step for old crust; a cell
  born in the step gives E(age)/dt.
- Ridge crust density: 2900 at the reference, 2972 ± 2 at 1550 °C, monotone.
- Classification: new ridge crust at 1550 °C (23 km, 2975) is oceanic, does not resist
  subduction and is not continental; a 23 km plateau on reference crust resists; mixtures carry
  the tracer by mafic mass; at excess 0 every existing classification test passes unchanged.
- Degassing: the per-melt dilution is 1 at the reference and the per-area ridge CO₂ grows with
  `T_p − 1120`.
- Planet: `thermal.start_temperature=1350`, `thermal.evolve=0` and today's ocean reproduce main's
  state hashes (local, 2 seeds × 20 Myr, native and `--web-math`).
- Ledger and carbon closure tests already run over the default start.

## Evaluation

8 barren seeds × 1000 Myr (`--duration 1000 --snapshot-interval 50 --cell-dump`), against main
`2ec91d0` (same args), through `runs`:

- branch with the chosen start ocean (and with 1.5× if different); measures from the logs and
  cell dumps (`analyse.py`): `T_p` and heat flows over time; oceanic crust thickness (new and all
  sea floor) and ridge depth (mean depth of 0–5 Myr floor, old floor); freeboard, land fraction,
  flooded share, sea level; plate speed, count, largest plate; continental crust volume (felsic
  mass, continental area) over time; eclogite foundering flux; temperature, pCO₂, sources and
  sinks, carbon closure; runtime.
- An ablation for attribution if the first look needs it (e.g. `thermal.crust_heat_decay=0`, or
  `T_p` fixed at 1550).
- Paired per-seed differences against main with their spread; if seeds are added after a first
  look, the new batch is tested on its own (Welch's t-test on the per-seed means; stated).
- Failure criteria, stated beforehand: a snowball or runaway (> 50 °C mean); continental crust
  vanishing (< 2% of the surface) or subduction stopping (no trenches) within 1000 Myr; any
  budget not closing; `T_p` leaving 1300–1800 °C.
- Independent evaluation by a separate agent (re-derives the key numbers from the raw outputs).

## 10. Step 2 (only if step 1 is sound): plate speed, viscosity, strength, throughput

Physics available in the model's terms (all from `T_p`, each documented):

- **Asthenosphere viscosity** `η ∝ exp(E/R (1/T − 1/T_ref))` (E ≈ 300 kJ/mol, wet olivine;
  Hirth & Kohlstedt 2003): 11× lower at +200 K. It scales the basal drag coefficient and the slab
  resistance (`slab_sinking_speed`): faster plates, more heat loss (β > 0, the classical
  direction).
- **Buoyancy of thick crust** against slab pull: the neutral-buoyancy age (10 Myr today) where the
  thermal contraction balances the crust's deficit grows as `(h_c Δρ_c / (ρ α ΔT))²`: ~60 Myr for
  23 km of 2972 at 1550 °C: young slabs pull less (Korenaga's direction, β < 0), against the
  eclogite pull of the slab at depth (which the model lacks).
- **Lithosphere strength** (`weak_zones`, the sheet): a hotter mantle thins the lithosphere at a
  given age (the depth of a fixed isotherm in the half-space solution).
- **Crust throughput** (Sebastian on #239): arc crust production per subducted sample scales with
  the wedge's melt productivity (`∝ T_p − T_sol` like the ridge), recycling follows from
  subduction erosion and foundering, which already depend on the rates and the Moho temperature.

The net direction is debated (Korenaga vs the classical view), so step 2 is only worth doing with
an evaluation that shows which way the model goes and why. It touches the calibrated dynamics
(#256 and #260, lithosphere strength and plume weakening, overlap with the strength and sheet
code; not blockers). It becomes a stacked follow-up PR unless step 1 turns out small and clean.

## 11. Composition (not now): on top of #263

#263 (`agent/issue-263`, no PR yet) adds a mafic lower continental crust, arc composition and root
foundering. Composition of the early crust builds on it:

- **TTG**: tonalite–trondhjemite–granodiorite forms by partial melting of hydrated mafic crust at
  the base of thick (hot) crust or in slabs (Moyen & Martin 2012, *mem.*). With #263's mafic lower
  crust and this phase's Moho temperature (now with the decay factor) and `mantle_excess` tracer,
  a rule "mafic lower crust above its wet solidus (~700–800 °C at 1–1.5 GPa) melts a TTG fraction
  into the felsic upper crust, the restite (garnet amphibolite/eclogite) founders" would turn hot
  early mafic crust into felsic crust physically, and give the Archean's fast throughput at a
  near-steady volume.
- **More mafic early crust**: #263's arc composition (felsic fraction of arc crust) could depend
  on the wedge's `T_p` (hotter wedge → more mafic, MgO-rich arc magma), and the crust's heat
  production on its felsic fraction (TTG are K-poor), which would replace §1's "same factor for
  the crust" by a composition-dependent one.

Left as a stated follow-up issue (labelled `geology`, `enhancement`, `complexity: high`).

## Risks

- The freeboard change is large (§4): it is the physics of a hot mantle, but it moves the land
  fraction, the climate (darker planet, less land weathering) and the carbon cycle together.
- The relative classification (§5) is a modelling decision; it keeps the tectonics running but
  hides the "buoyant Archean crust" question until slab eclogite and step 2 exist.
- The crust's 3.7× heat production may make the eclogite step much more active on continents
  (ablation switch).
- Literal edits for the tracer in files that #263 also changes (mechanical; conflicts are left to
  whoever merges second, as instructed).

## Changes after the review ([review-plan.md](review-plan.md))

- **§5 tracer (M1, taken).** The tracer is not a temperature but `Crust::excess_melt`: the mass
  fraction of the sample's *mafic* crust that is the hot mantle's extra melt (`1 − H₀ρ₀/(Hρ)`
  for new ridge crust, 0.70 at 1550 °C, the same at every spreading rate). It mixes by mafic mass
  through `FloorMix` (now over all contributions, also those without sea floor), is diluted by
  mafic crust added on top (`add_crust`), and keeps its fraction where crust is removed. The
  classes judge `Crust::reference_equivalent()`: the column with that mass taken out (at 3000
  kg/m³; the remainder of normal hot crust is reference crust within ~60 m). This handles slow
  spreading (hot thin crust → thin reference crust), stacking (2 × 23 km judged like 2 × 7 km),
  stretching and erosion (fraction kept), and plateaus or arcs on top (no extra melt of their
  own). At `excess_melt = 0` it returns the sample itself (bit identity).
- **Plumbing test (M2, taken).** `ridge_crust_density` is exactly 2900 at an excess ≤ 0 and its
  olivine share is relative to the reference melt's MgO; the hash check also sets
  `thermal.crust_heat_decay=0`. `T_p` is not in the state hash (it enters through the crust).
- **Wedge carbon (S1, taken).** The subducted extra melt is booked per sample
  (`TrenchSediment::excess_melt_subducted`) and taken off the wedge's driver, instead of a factor
  of the current `T_p`.
- **Ridge CO₂ (S2, partly).** ×1.87 per area (Hirschmann's solidus would give ×1.73; carbonated
  melting starts deeper and depends less on `T_p`) is an upper bound; the range ×1.1–1.9 is
  stated in the results. No extra switch (the carbon cycle is not the main effect here).
- **Omitted freeboard effects (S3, taken as text).** A thicker depleted residue raises the sea
  floor (+0.5–1.4 km at 200 K by the reviewer's estimate), a larger subsidence amplitude lowers
  old floor (~0.3 km), and slower plates (Korenaga) would deepen it; together ±~1 km. Stated with
  the ocean numbers.
- **Ocean (S4, taken).** The default stays phase 1's 1.5× (the water-inventory evidence alone
  spans 1–2×; it is Sebastian's decision); runs with 1.5× and 1.0× are both reported with land as
  the result; "near water world" (< 5% land over 200–1000 Myr) is a guardrail.
- **Thick-crust buoyancy (S5, planned).** A tracer-based neutral-buoyancy age (the slab pull of
  young thick crust, `dynamics.rs` `slab_buoyancy`) belongs with step 2's plate speed; stated as
  the main caveat of the relative classification.
- **Other thresholds (S6, taken).** `thermal_weight`, `is_continental` and the felsic branch of
  `resists_subduction` judge the reference equivalent; the subduction-erosion floor is the
  sample's normal crust (`7 km + extra melt`).
- **Crust heat ×3.7 (S7, taken as text).** Reported (Moho, continental heat flow) with the
  inconsistency: the early crust would differentiate (or be less enriched), §11.
- **Assumptions of 7 km (S9, partly).** The rift melt in the activity uses the normal ridge
  thickness; plume crust density (2950) stays (plume crust following the plume's temperature is
  #141 option C).
- **Ablations (S11, partly).** `thermal.evolve=0` at 1550 °C and `thermal.crust_heat_decay=0` if
  the first runs need attribution; the absolute-threshold variant is described, not run (it stops
  all subduction of new crust by construction at > ~1480 °C).
