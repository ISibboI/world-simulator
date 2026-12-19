# #235: mantle reservoirs for carbon and water — implementation plan

Written 2026-12-19 on main `f457382` (after #300/#301). Research and sources:
[research.md](research.md). Independent review: [review-plan.md](review-plan.md); what changed
because of it is in §12.

**Framing (Sebastian).** An Earth-like planet, not Earth: judge by physical plausibility
(processes, conservation, plausible ranges), not by Earth's exact numbers. Grid effects of the
~110 km cells are accepted (#64) and explained where they matter (§10). Barren planet first.
Mantle and plate thermal evolution lean towards Korenaga's mechanisms as physics, not forced.
Physics over tuning: every parameter below is a literature value or follows from an existing
model law; none is fitted to a target of the runs.

## 1. Code map: who handles which carbon and water flux today (main `f457382`)

Line numbers are of `f457382`; search by name if they moved.

### Carbon

| flux / reservoir | where | how it is computed now |
|---|---|---|
| exogenic carbon `N` (air + ocean), pCO₂, forcing | `src/carbon.rs`: `CarbonCycle` (`carbon`, `ratio`, `forcing`), `exogenic_carbon()`, `CarbonCycle::step()` (l. 890) | implicit step for `ln r`; start inventory `presets::START_CARBON` = 1.884e21 mol (`presets.rs` l. 211, `Start::apply_state`) |
| ridge degassing | `carbon.rs` `degassing_of` in `step()`: `ridge_carbon · rates.ridge_melt` | 0.03 mol per kg of new crust (Earth: 2 Tmol/yr on 65 Gt/yr). `ridge_melt` = new crust + `TectonicDrivers::ridge_melt_extra`: the #208-phase-3 correction `tectonics/thermal.rs::ridge_carbon_per_melt()` (l. 466) makes the CO₂ per area follow the **mantle processed** (melting column `∝ T_p − 1120 °C`), not the crust mass. Accumulated in `MantleThermal::ridge_carbon_extra` by `Simulation::evolve_mantle()` |
| arc degassing, mantle wedge's own carbon | `wedge_carbon · rates.wedge` | 0.015 mol per kg of subducted crust at the areal mass of reference crust (`wedge_extra` removes the hot mantle's extra melt, `TrenchSediment::excess_melt_subducted`) |
| arc degassing, subducted carbonate sediment and marble | `step()`, buffers `budget.buffers[0]`; driver `TectonicDrivers::subducted_carbonate` from `tectonics/mod.rs::carbon_drivers()` (l. 1780): `TrenchSediment::{carbonate_subducted, marble_subducted, marble_eroded}` (`tectonics/boundaries.rs` l. 817, 1170) | fixed share `slab_carbonate_return` = 0.5 returns at arcs, **the rest is booked `budget.carbonate_to_mantle` and forgotten** |
| arc degassing, altered oceanic crust (#234) | `step()`, buffer `budget.buffers[2]`; driver `subducted_altered` = `TrenchSediment::{altered_subducted (boundaries.rs l. 721), altered_eroded (l. 1171), altered_foundered (eclogite.rs l. 930)}` | fixed share `slab_return` = 0.5 returns; **the rest is booked `budget.altered_to_mantle`** (`altered_crust_to_mantle` for #196's booked reservoir with `altered_crust_samples=0`) |
| plume tails | `plume_carbon · Σ Plume::flux()` | fixed 1 Tmol/yr per 0.036 m²/s. **#229 (in work, branch `agent/issue-229`) replaces it** by `tail_carbon` (0.114 mol/kg) × tail crust rate (`TectonicDrivers::tail_crust` = `ledger.plume_tails`), switch `carbon.tail_magma_carbon` |
| LIPs | `lip_carbon · lip_crust` rate (pulse, unsmoothed) | 0.07 mol per kg of LIP crust (`ledger.lips`) |
| metamorphic decarbonation | buffer `budget.buffers[1]`, driver `decarbonated_carbonate` | carbonate decarbonated in burial metamorphism and collisions (crust → air; not a mantle flux) |
| seafloor weathering → altered crust | `sinks()`, `seafloor_uptake()`; placed in samples by `Planet::alter_sea_floor()` (`planet.rs` l. 1696) → `Simulation::alter_sea_floor()` (`tectonics/mod.rs` l. 1977), `CrustCarbon::altered` (`tectonics/crust.rs` l. 267) | not a mantle flux; feeds the subducted altered carbon |
| land weathering → carbonate sediment | `sinks()`; `Planet::precipitate_carbonate()` (l. 1740), `Cohort::carbonate` | not a mantle flux; feeds the subducted carbonate |
| reduced gases' carbon (CH₄) | `CarbonCycle::exchange()`, `reduced.rs` | exogenic ↔ gases |
| budget and closure | `carbon.rs::CarbonBudget` (cumulative flows), `planet.rs::CarbonPartition` + `Planet::carbon_partition()` (l. 860), logged by `main.rs::log_carbonate()` (l. 2538, line "carbon reservoirs …") | `residual = reservoirs + to_mantle − mantle_degassing − initial − reduced_gases` ≈ 1e-14. **`to_mantle` and `mantle_degassing` are only cumulative counters: the mantle is an infinite source and sink.** `to_mantle` also holds carbon lost with removed crust (`lost`, `altered.lost`, `marble.lost`: differences of inventories, ~1e-4 of it) and `before_start` (0 since the epoch-0 start has no sediment) |

Size of the flows on main (barren default, 8 seeds × 1000 Myr, run `base-default` of #302 on
`4496263`; `~/tasks/issue-235/tmp/baseline_numbers.py`): **from the mantle 7.4 ± 0.4 Tmol/yr**
(ridges ~4.5–5, wedge ~1.3–1.5, plumes ~0.7–1), **into the mantle 5.7 ± 0.4 Tmol/yr** (altered
crust ~4–7, carbonate ~0.03–0.5), so the mantle loses a net ~1.7e21 mol per Gyr while the surface
reservoirs (sediment carbonate, marble) grow. T_p 1559 → 1578 → 1572 °C, new sea floor
280–330 Gt/yr and 4.4–4.9 km²/yr, mean ocean age ~80 Myr, convergence ~3.7 cm/yr.

### Water

| flux / reservoir | where | how it is computed now |
|---|---|---|
| the planet's water | `TectonicParams::ocean_volume` (m³; `tectonics/mod.rs` l. 382, default 1.335e18, × `presets::EARLY_OCEAN_FACTOR` = 1.25 at the start, #239); `Simulation::water_volume()`, `ocean_volume()` (less lakes) | a parameter that is mutated as state |
| loss to space | `escape.rs::Escape::step()` returns m³ → `Planet::update_escape()` (`planet.rs` l. 1974) → `Simulation::remove_water()` (`tectonics/mod.rs` l. 1751; negative volumes add water) → sea level re-solved, booked in `SeaLevelBudget::escape` | 2.2e17 kg per Gyr (1.3e-4 of the ocean) on main |
| water used by the reduced gases | `reduced.rs` `GasBudget::water_used` (serpentinization H₂, CO oxidation, CH₄ chemistry), added to the escape's volume | 1.2e21 mol = 2.1e19 kg per Gyr (1.2% of the ocean) on main: the larger loss |
| volcanic H₂ (#223) | `reduced.rs::ReducedParams::volcanic_ratios()`: `mantle_water` (10 mol H₂O per mol of arc + plume mantle CO₂) × H₂/H₂O | **`mantle_water` is a gas-composition ratio; the H₂'s hydrogen comes from nowhere** (an infinite mantle) |
| slab water, regassing, volcanic H₂O outgassing | — | **not modelled** |
| mantle water and rheology | `tectonics/lithosphere.rs`: `LithosphereParams::asthenosphere_water` (l. 193, "1: the model has no mantle water budget (#235)"), used by the derived drag (`drag_derived`, off by default, #279) | fixed 1 |
| ocean mass in the carbon partition | `carbon::ocean_mass(tectonics.ocean_volume())` in `Planet::update_carbon()` | follows the ocean volume automatically |
| sea level | `Simulation::solve_sea_level()` (l. 2439), `SeaLevelBudget` (l. 799), logged in `main.rs` (l. 1454) | re-solved after every change of the volume |

### Mantle thermal state and melt production (the couplings)

- `tectonics/thermal.rs`: `MantleThermal::temperature` (T_p, °C), `Simulation::mantle_temperature()`,
  `mantle_excess()` (over `eclogite::REFERENCE_MANTLE_TEMPERATURE` = 1350 °C),
  `ThermalParams::heat_capacity` = 4.0e24 kg × 1250 J/(kg K) (the mantle's mass is implicit here).
- Ridge melt: `tectonics/crust.rs::normal_ridge_thickness()` (7 km + 80 m/K), `ridge_crust_density()`;
  the ledger's `new_sea_floor` (kg/m² summed over cells), `GapStatistics::new_sea_floor_area`.
- Arc melt: `lithosphere.rs::Coupling::arc_melt` (`∝ T_p − 1000 °C`).
- Plume melt: `tectonics/volcanism.rs` (tails, LIPs; ledger terms `plume_tails`, `lips`).
- Slab state at the trench: the subduction branch of `Simulation::resolve_ownership()`
  (`boundaries.rs` l. 708–760) has the subducting sample (`loser_crust`: `floor_birth` → age,
  thickness, sediment, `CrustCarbon`), the step's `thermal` (T_p) and the segment
  (`polarities.segment_at(...)`, `polarity.rs::Segment::rate`, rad/Myr, the convergence of the
  last velocity solve).
- Epoch: `START_AGE` = 4000 Myr before today (`thermal.rs` l. 78); `crate::sun::age_of_run`.

### State, switches, codec

- Parameters: `presets::Parameters` (`tectonics`, `erosion`, `climate`, `temperature`, `carbon`,
  `escape`), `Parameters::set()` dispatches `--set PREFIX.NAME=VALUE` (`presets.rs` l. 340).
- `Planet::state_hash()` (`planet.rs` l. 1092) hashes per-cell state only; optional tracers are
  hashed only when their switch is on. Global scalars (exogenic carbon, T_p, ocean volume) are not
  hashed directly; they act through the cells.
- Viewer history: `viewer/history/codec.rs` `VERSION` = 24; the header holds
  `viewer/global.rs::GlobalStatus` (`BYTES = 1 + FLOATS·4 + 4`). A new field in `GlobalStatus`
  needs `FLOATS + 1` and a version bump (old histories in the browser's IndexedDB are then
  discarded, as on every bump).
- No checkpoint/restore format exists (no serde): a run's state lives in memory only.

## 2. Design in one page

- **State:** two scalars, `mantle carbon` N_m (mol) and `mantle water` W_m (kg), in **one
  well-mixed box** of the mantle's mass M = 4.0e24 kg. No second box: an exchange time between
  an upper and a lower mantle would be a free knob (research §4).
- **Degassing = mantle processed × concentration.** Every existing mantle source of carbon keeps
  its form and coefficient and is multiplied by `N_m / N_ref`. The same processed mantle, times
  the water concentration `W_m / M`, is the water degassing.
- **Regassing = what the slabs carry past the arc.** The tectonics records what subducts by
  the slab's thermal parameter Φ = age × convergence speed. The share that passes follows the
  slab's temperature at 125 km depth (Φ and T_p), from van Keken et al.'s (2011) subduction-zone
  models: their temperature fits, and for water their own retained shares. Carbon that survives
  decarbonation still loses the existing arc share (0.5).
- **Coupling to the surface:** carbon through the existing exogenic budget; water through
  `Simulation::remove_water()` (sea level re-solved, ocean mass of the carbon partition follows).
- **Switches** (`--set mantle.NAME=`): `carbon`, `water`, `slab_thermal`, `water_rheology`.
  All off = main bit for bit.
- **No tuned parameter.** Parameters and their sources are in §3.5. The two inventories at the
  start are decisions (§11).

## 3. The laws

Symbols: T_p mantle potential temperature (°C); Φ (km) = age of the subducting sea floor (Myr) ×
convergence speed (km/Myr); `c_m = N_m/M`, `x_m = W_m/M`.

### 3.1 Mantle processed by melting

The ridge coefficient `ridge_carbon` = 0.03 mol per kg of new 7 km crust is Earth's ridge flux
per magma mass (Le Voyer et al. 2019: 0.029). Per m² of new sea floor the melt comes from a
column of `melt_depth` = 60 km of mantle (Cowan & Abbot 2014; Foley 2015 uses 70 km), i.e.
`ρ_m · 60 km` = 1.98e8 kg/m² against 2.03e7 kg/m² of crust: a mean extent of melting
`F̄ = NEW_CRUST_AREAL_MASS / (MANTLE_DENSITY · melt_depth)` = 0.103 (Marty 2012: 0.12 ± 0.03).

- **Reference concentration** `c_ref = ridge_carbon · F̄` = 3.08e-3 mol/kg = 37 ppm C: the
  mantle that gives today's ridge flux with the model's coefficient. Literature MORB source:
  16 ± 9, 20 ± 8, 30 ± 10 ppm; 37 is at its upper end because all processed carbon is taken to
  degas.
- **Reference inventory** `N_ref = c_ref · M` = **1.23e22 mol**, inside Dasgupta & Hirschmann's
  0.7–10e22 mol (their MORB-like mantle: 0.7–1.0e22).
- **Processed mantle (kg/yr), by site**, defined from the existing carbon terms so that no new
  melt parameter is needed: `P_site = (carbon source of the site at N_m = N_ref) / c_ref`.
  - ridges: `rates.ridge_melt / F̄` — `ridge_melt` already carries the T_p scaling of the
    melting column (`ridge_carbon_per_melt`);
  - plume tails: `tail_carbon · tail rate / c_ref` (#229; `plume_carbon · plume_flux / c_ref`
    if #229's switch is off or not merged);
  - LIPs: `lip_carbon · lip rate / c_ref`;
  - arc wedge: `wedge_carbon · rates.wedge / c_ref` (carbon only, see §3.3).
  The plume coefficients imply 23–37 kg of processed mantle per kg of magma, i.e. today's
  enrichment of the plume source over the MORB source stays in the coefficient.

On main's hot mantle `P_ridge` ≈ 1.5e15 kg/yr (Earth today ~6.5e14): the mantle passes through
the ridges' melting zone once in ~2.6 Gyr. With the wedge and the plumes, the carbon's
e-folding time is `N_ref / (degassing at N_ref)` = 1.23e22 / 7.4e12 ≈ **1.7 Gyr**; the water's
(ridges, wedge and plumes, ~2.0e15 kg/yr) ≈ **2 Gyr**.

### 3.2 Carbon

- **Degassing.** `ridges`, `arc_wedge`, plume tails and LIPs are each multiplied by
  `s = N_m / N_ref` (start-of-step value; explicit, the time scale is Gyr against a 1 Myr step).
  `arc_plume_mantle_degassing` scales with them, and so do the volcanic H₂/CO/S (#223), the O₂
  sink (#212) and the volcanic aerosol, which are proportional to it.
- **Ingassing.** `N_m` gains what the cycle already books as "to the mantle":
  `Δ(carbonate_to_mantle + altered_to_mantle + altered_crust_to_mantle)` per step, and loses
  `Δmantle_degassing`. The diagnosed remainders (`lost`, `altered.lost`, `marble.lost`,
  `altered.eroded_to_mantle`, `before_start`: carbon that left the samples with removed crust,
  ~1e-4 of the flow) are added to the mantle in the partition (§5), not to the `N_m` the law
  uses.
- **Deep share with `slab_thermal` off:** the fixed `1 − slab_return` and
  `1 − slab_carbonate_return` (0.5 each), as on main.
- **Deep share with `slab_thermal` on:** `deep = (1 − return) · survived`, the structure of
  Höning et al. (2019)'s `f · φ`, with φ from the model's own slabs instead of their uniform
  spread of slab temperatures:
  - carbon **survives** if the slab-top temperature at 125 km (§3.4) is below the
    decarbonation temperature there, `T_decarb` = 953 °C (Foley & Smye 2018's line as quoted
    by Höning: 3.125e-3 K/m · z + 835.5 K). Höning et al. apply the line at 80 km to their own
    slab-top temperatures; applying it at 125 km to van Keken et al.'s fits is **this plan's
    combination** of two published pieces, not a published law;
  - altered crust and marble use the top of the volcanic crust, sediment carbonate the top of
    the sediment;
  - carbon that does not survive returns at arcs, like the arc share;
  - thresholds: Φ > 330 km at 1350 °C (today: only the hottest slabs decarbonate, Cascadia at
    Φ ~300 km, as Dasgupta & Hirschmann 2010 state), > 1150 km at 1500 °C, > 2150 km at
    1575 °C (crust); 630 / 2300 / 4300 km (sediment). At the model's start the median slab
    (Φ ~2000 km) is at the threshold;
  - carbon without a slab sample of its own: subduction erosion takes the step's survived
    share of the slab samples (it goes down the same trench); **eclogite that founders with its
    altered carbon** (#228) sinks into hot mantle, not along a cold slab top: it is taken to
    decarbonate in full and return (a choice; today's code returns half).

### 3.3 Water

- **Degassing.** `D = x_m · (P_ridges + P_wedge + P_tails + P_LIPs)` (kg/yr), all of the
  processed mantle's water (D_H₂O ≈ 0.01, so melt of F̄ ≥ 0.1 takes > 90%). What stays in the
  crust's glass and minerals is counted as released: the crust's bound water is counted in
  full when it subducts, whatever its origin, and the model keeps no stock of water in the
  crust (§10). The plume part follows #229's plume carbon term through `P_tails`.
- **Bound water of subducting sea floor:** `bound_water` = 4.2e5 kg per m², van Keken et al.
  (2011)'s input of 1.0e12 kg/yr over the 2.40 km²/yr of their 56 subduction zones (their
  Table 2; sediment 7%, upper crust 35%, gabbro 28%, slab mantle 31%). Per m² of subducted
  area of samples with oceanic crust formed at a ridge (`floor_birth` finite), whatever the
  crust's thickness (hydration is limited by how deep water circulates, like #240's alteration
  depth). No age factor: the slab mantle is hydrated at the outer rise at any age, and young
  sea floor is hot and retains little anyway.
- **Retained share.** The share of the bound water that passes 230 km is van Keken et al.'s
  own model output, as a function of the slab's temperature 7 km below its top at 125 km depth,
  `T₇` (§3.4). From their Table 2 (56 zones, weighted by input; computed by the review,
  [vk2011/vk.py](vk2011/vk.py) on [vk2011/vk_table2.txt](vk2011/vk_table2.txt), which is
  also the fixture of the test in step 1):

  | T₇ (°C) | 700–900 | 600–700 | 500–600 | 400–500 | < 400 |
  |---|---|---|---|---|---|
  | zones | 6 | 9 | 25 | 13 | 3 |
  | retained | 0.02 | 0.10 | 0.24 | 0.60 | 0.68 |

  The law is the piecewise-linear function through (800, 0.02), (650, 0.10), (550, 0.24),
  (450, 0.60), (375, 0.68), constant outside. It reproduces their global 0.34 on their zones
  (a test). `R = Σ subducted area · bound_water · retained(T₇)`.
  - The water still in the slab at 125 km is mostly lost before 230 km, so a dehydration
    threshold at 125 km overstates the retention (0.57 on the same zones; the first version of
    this plan, see §12).
  - With `slab_thermal` off: the fixed present-day share 0.34.
  - A slab of Φ = 2000 km (the model's median) retains ~0.15 at 1350 °C and ~0.05 at 1575 °C.
- **Ocean.** `ΔV = (D − R) · years / SEA_WATER_DENSITY` is added to the planet's water in the
  same `Simulation::remove_water()` call as the escape's loss (one sea-level solve per step),
  booked in a new `SeaLevelBudget::mantle_water` by its share of the volume (not the existing
  `mantle`, which is dynamic topography; add the term to `total()` and to the log). The
  regassing is limited so that the ocean stays above the escape's floor
  (`escape.min_ocean_fraction`); `W_m` cannot go below 0 (D ∝ W_m).
- **Volcanic H₂ (#223): no separate booking.** The plumes' H₂ is part of the water that D
  already takes out of the mantle; the arcs' is slab water that never left the surface
  budget. Booking it from `W_m` as well would count it twice. Its 4e9 kg/yr is 5% of D and is
  left where it is: the gases' hydrogen stays a source outside the water budget, as on main,
  and the closure (§5) lists it as such.
- **Diagnostics only** (exact per step, because the tectonics records by Φ, §3.4): the
  regassing with `k_deep` = 0 and 0.25, with the fixed share, with Magni et al. (2014)'s
  `W = max(0, 1.06 v + 0.14 a − 0.023 T_p + 17)·1e5 kg/m²` (v and a of the Φ bin's mean); the
  carbon's survived share with Höning et al.'s global φ(T_p); the mantle's storage capacity at
  T_p (Dong et al. 2021: 2.29 OM at 1600 K, 0.72 OM at 1900 K, linear) and `W_m` as a share of
  it. Logged next to the model's values, not used.

### 3.4 Slab temperatures

van Keken et al. (2011), 56 models of today's subduction zones, temperature at 125 km depth
(°C), Φ (km) = age × trench-normal convergence speed:

| level | fit | `k` |
|---|---|---|
| top of the sediment | `1331 − 58.6 ln Φ` | 0.5 |
| top of the volcanic crust | `1303 − 60.23 ln Φ` | 0.5 |
| 7 km below it (`T₇`) | `1622 − 132.5 ln Φ` | `k_deep` = 0.5 |

**Mantle temperature:** `T = T_fit(Φ) + k · (T_p − 1350 °C)`.
- The fits describe today's Earth, so they are anchored at the model's present-day reference
  (`eclogite::REFERENCE_MANTLE_TEMPERATURE` = 1350 °C), not at the 1421.5 °C that van Keken et
  al.'s models use for it (a different convention for the same mantle).
- `k` = 0.5 at the slab top is their rule of thumb (§4.1: "the effect is strongest at the top
  of the slab, which sees a change of ΔT_p/2 with a strong further reduction in temperature
  change as one descends into the slab crust").
- For `T₇` they give no number, only "less". `k_deep` = 0.5 is the upper bound; it is also about
  what conduction gives if the incoming plate's geotherm is hotter in proportion to T_p
  (T₇/T_p ≈ 0.45), which their test (wedge temperature varied) may not include. It is the one
  parameter of the water law without a published value: decision D3, with 0.25 and 0 logged.

**Recording by Φ.** The tectonics does not apply the laws. In the subduction branch it adds
each subducted sample's area, altered carbon, carbonate (with marble) and sea-floor area to
bins of ln Φ: `PHI_BINS` = 32 bins of equal width from 30 km to 30 000 km (width 0.216, i.e.
±11% in Φ; below and above go into the end bins), plus Σ age and Σ speed per bin for Magni's
formula. `mantle.rs` and `carbon.rs` apply the laws at each bin's centre with the step's T_p.
So the thresholds are not tectonic parameters, and any alternative law can be evaluated
exactly on the same slabs.

Φ per sample: age = `time − floor_birth` (samples without sea-floor age: `Crust::age(time)`);
speed = `Segment::rate · planet_radius / 1000` (rad/Myr × m → km/Myr) of the contact's segment
if it is positive, else the boundary-normal component of the plates' relative velocity at the
cell (as at `boundaries.rs` l. 256–260), at least 1 km/Myr. The dip is not simulated and not
needed.

### 3.5 Parameters (`MantleParams`, prefix `mantle.`)

| name | default | source |
|---|---|---|
| `carbon`, `water`, `slab_thermal` | on (see §11 D5) | switches |
| `water_rheology` | off | switch (§8 step 8) |
| `mass` | 4.0e24 kg | as `thermal.heat_capacity` |
| `melt_depth` | 60e3 m | Cowan & Abbot 2014; gives F̄ and c_ref |
| `surface_carbon_today` | 7.75e21 mol | Hirschmann & Dasgupta 2009; for the start (§4) |
| `reference_water` | 125 ppm | MORB source 50–200 ppm; for the start, the log and `water_rheology` |
| `start_carbon`, `start_water` | NaN = derived (§4) | decisions D1, D2 |
| `bound_water` | 4.2e5 kg/m² | van Keken et al. 2011 |
| `decarbonation_temperature` | 953 °C | Foley & Smye 2018 via Höning et al. 2019 |
| `top_sensitivity`, `deep_sensitivity` | 0.5, 0.5 | van Keken et al. 2011 §4.1; D3 |
| `fixed_water_share` | 0.34 | van Keken et al. 2011 (`slab_thermal` off) |

The fits of §3.4 and the retention table of §3.3 are constants in `src/mantle.rs`.
`slab_return` and `slab_carbonate_return` stay in `CarbonParams`.

## 4. Inventories at epoch 0

The start's surface inventories are decided (#239: ocean 1.25 × 1.335e18 m³; #245: 1.884e21 mol
of exogenic carbon). The mantle's follow from **Earth-like totals**: the planet holds what
Earth holds today, surface plus MORB-like mantle, and the start only partitions it differently.

- **Carbon:** `start_carbon = N_ref + surface carbon today − START_CARBON` = 1.23e22 + 7.75e21
  − 1.88e21 = **1.82e22 mol** (s = 1.48 at the start). The surface carbon that Earth's crust
  holds today is still in the mantle at 4.0 Ga, apart from the start's 10 bar. This agrees with
  Miyazaki & Korenaga (2022): the Hadean's fast plates had buried most of the early atmosphere's
  CO₂ by then.
- **Water:** `start_water = today's mantle + today's ocean − start ocean` = 5.0e20 (125 ppm) +
  1.368e21 − 1.711e21 = **1.57e20 kg** (39 ppm, 0.11 OM). A dry early mantle, hydrated since: as
  Korenaga (2011) and Miyazaki & Korenaga's "dried out in ~500 Myr".
- Both are computed in code from the constants (`N_ref`, `surface_carbon_today`,
  `presets::START_CARBON`, `reference_water`, the default and the start's `ocean_volume`), so
  that a later change of #239 or #245 carries through; `start_carbon`/`start_water` override
  them. The start's sea floor is unaltered and there is no sediment, so no other carbon is at
  the surface.
- Both are decisions for Sebastian (§11 D1, D2) with the alternative "today's concentrations
  at the start" (1.23e22 mol, 5.0e20 kg).
- Consequence at t = 0 with the defaults: mantle degassing is 1.48 × main's (ridges ~6.5–7
  instead of ~4.5 Tmol/yr), water degassing ~0.8e11 kg/yr.

## 5. Conservation books

**Carbon.** `CarbonBudget` gains `mantle: f64` (the `N_m` of the law) and `mantle_initial`.
`CarbonPartition` gains `mantle` = `budget.mantle` + the diagnosed remainders (`lost + altered.lost
+ marble.lost + altered.eroded_to_mantle + before_start`), and its residual becomes

`exogenic + sediment + altered_crust + buffers + crust + mantle − initial − mantle_initial −
reduced_gases`.

With the switch off, `mantle_initial = 0` and `mantle = to_mantle − mantle_degassing`, so the
residual is main's expression (computed in the same order: see step 2). `budget.mantle` is
updated by per-step increments inside `CarbonCycle::step()`, not recomputed from the
cumulative counters, so that a path that changes the counters without the reservoir shows up
in the residual.

**Carbon details.**
- `N_m` is debited with the scaled mantle sources themselves (ridges + wedge + tails + LIPs,
  × years), not with `Δmantle_degassing`: with `carbon.carbonate_sediment=0` that counter also
  holds the fixed sediment and metamorphic terms. With `carbon.enabled=0` the reservoir is
  frozen.
- The wedge term `params.wedge_carbon * rates.wedge` occurs seven times in `step()` (l. 980,
  987, 1084, 1094, 1133, 1138, 1139; the last derives `arc_carbonate` by subtraction). Compute
  `let wedge = s * params.wedge_carbon * rates.wedge` once and use it everywhere; likewise the
  ridge and plume terms.
- The survived parts of the buffers (step 3) are sub-accounts of `budget.buffers`, not new
  reservoirs.
- Subduction erosion's carbonate is mixed into `TrenchSediment::carbonate_subducted`
  (`boundaries.rs` l. 1170): the by-Φ record must take only the slab branch's part, so the
  eroded part is the difference (the conservation test at `boundaries.rs` l. 4187 must follow).

**Water.** The closure is on hydrogen atoms, after the existing test `gas_budgets_close`
(`escape.rs` l. 832 ff.), so that it does not hold by construction:

`2·(ocean + lakes + W_m)/M_H₂O + 2·H₂ + 4·CH₄ in the air + H escaped as water
(EscapeState::water_lost) + H escaped from the gases (GasBudget::escaped_hydrogen_atoms) −
H from the volcanic source so far (2 · GasBudget::volcanic_hydrogen) = initial`

`ocean + lakes` is `Simulation::water_volume() · SEA_WATER_DENSITY`. The volcanic hydrogen is
the one term from outside (§3.3). New `WaterBudget` in `mantle.rs`: `initial_surface`,
`initial_mantle`, cumulative `degassed`, `regassed`. Logged as a residual relative to the
ocean's hydrogen; expected ≤ 1e-12.

**Log lines** (in `main.rs`, next to "carbon reservoirs"): `mantle carbon: N_m, N_m/N_ref, net
ingassing Tmol/yr (in, out), survived share of the altered crust and of the carbonate, Höning
φ` and `mantle water: W_m (kg, ppm, OM, share of capacity), regassing and degassing kg/yr,
retained share of the bound water, the regassing of the alternative laws (§3.3), ocean volume /
start, closure residual`, plus the Φ distribution of the subducted area (< 300, 300–1000,
1000–3000, 3000–10000, > 10000 km) and the area-weighted mean T₇.

## 6. Switch and "off = main"

- `mantle.carbon=0`: the factor `s` is not applied (the code path multiplies by the literal
  1.0, which is exact) and `start_carbon` is ignored. `mantle.water=0`: no call of
  the mantle's volume is not added to the
  escape's. `mantle.slab_thermal=0`: fixed shares.
- The tectonic accumulators of §8 step 1 are written whatever the switches say. They feed
  nothing in the tectonics, so the trajectory is main's.
- Check: seed 0, 6 subdivisions, 30 Myr, all three off: every snapshot's state hash and the
  "carbon:" and "escape:" log lines equal main's (`f457382`, or the main the branch is on).
  `Planet::state_hash()` needs no new term: the reservoirs are global scalars.
- The partition's residual must keep main's floating-point order when off (step 2 keeps the
  old expression in the off branch).

## 7. Codec and version impact

- No per-sample state, no change of `Crust`, `CrustCarbon` or the state hash.
- `GlobalStatus` gains two floats, `mantle_carbon` (N_m/N_ref) and `ocean_volume` (relative to
  today's 1.335e18 m³): `FLOATS + 2`, `codec::VERSION` 24 → 25 (comment the reason, as for the
  earlier bumps). Old browser histories are dropped on load, as on every bump. If another PR
  bumps the version first, take the next number.
- The status panel shows the two values in the existing global list (shared egui code, desktop
  and web). **UI guidelines:** one UI for desktop and web; on touch devices targets of
  ~44–48 CSS px, font size follows the browser's base size, usable on phones (responsive,
  panels collapsed by default on narrow screens), no separate mobile UI. The change adds two
  read-only rows to an existing list, so it adds no input elements; check it on a narrow
  window.
- New `--set mantle.*` parameters work on the web through the URL's `set` parameters like the
  other prefixes; `viewer/parameters.rs` needs a change only if it lists prefixes or switches
  explicitly (check `KNOWN`/flag lists near l. 60).
- wasm: no file or thread use; nothing platform-specific.

## 8. Steps

Each step ends CI-clean (`cargo fmt --check`, `clippy --all-targets --all-features`, the wasm32
clippy, `cargo test`, `cargo doc`, with `CARGO_BUILD_WARNINGS=deny`, through `cores run 3`) and
with its own commit. Rebase on main first; **if #229 is merged, build on it** (plume tails by
`tail_carbon`); if not, write the plume term so that both forms scale with `s`.

1. **Slab record in the tectonics (diagnostics only).**
   - New `src/tectonics/slab.rs`: `PHI_BINS`, `phi_bin(phi)`, `bin_centre(i)`,
     `thermal_parameter(age, speed)`, and `SlabRecord { area, altered, carbonate, age_area,
     speed_area: [f64; PHI_BINS] }` (kg/m², mol/m² or m²/m² summed over cells, cumulative), a
     field of `TrenchSediment`. No parameters in `TectonicParams`.
   - In the subduction branch of `resolve_ownership` (`boundaries.rs` after l. 721) compute Φ
     once per contact (§3.4) and add the sample to its bin: area 1 if `floor_birth` is finite,
     `altered_carbon()`, the subducted carbonate of l. 817 and the subducted marble.
   - `Simulation::slab_record() -> SlabRecord` scaled by the cell area; `carbon_drivers()`
     unchanged.
   - `src/mantle.rs` (started here): the fits, `slab_temperature(level, phi, t_p, k)`,
     `retained_water(t7)`.
   - Tests: the fits at Φ = 1000 km and 1350 °C give 926, 887 and 707 °C, +0.5 K per K of T_p;
     the thresholds of §3.2 within 2%; `retained_water` on van Keken et al.'s 56 zones
     (the table as a test fixture) gives 0.34 ± 0.02; a two-plate subduction test (pattern:
     `boundaries.rs` l. 2340 ff.) puts an old fast slab and a young slow one into the expected
     bins; Σ bins of `altered` = `altered_subducted`, Σ `carbonate` ≤ `carbonate_subducted` +
     marble.
   - Check: 30 Myr run, hashes equal main's; the new log line prints the Φ distribution.
2. **Mantle carbon reservoir with fixed shares.**
   - New `src/mantle.rs`: `MantleParams` (§3.5) with `set()`, `c_ref()`, `n_ref()`;
     `Parameters` gains `mantle`, prefix `mantle.`; `CarbonCycle::new` takes what it needs
     (`Option<MantleCarbon { start, reference }>`).
   - `CarbonCycle::step()`: `s` on the mantle sources, each computed once (§5: the wedge term
     occurs seven times); `budget.mantle` credited with the step's deep carbon and debited with
     the scaled sources; `CarbonState` gains `mantle_carbon`, `mantle_scale`.
   - `CarbonPartition` and `log_carbonate` as in §5.
   - Tests: (a) off: `Sources` bit-identical to main's for a fixed driver sequence (compare
     with the unscaled formula in the test); (b) on with `start = N_ref`: first step identical,
     `N_m` changes by `in − out`; (c) closed system: constant drivers for 5000 steps, total of
     exogenic + buffers + burial + mantle constant to 1e-12, `N_m` relaxes to
     `N_ref · in/out_ref`; (d) doubling `start_carbon` doubles the mantle sources of the first
     step; (e) the planet-level closure test (pattern: the existing carbon closure test in
     `planet.rs`) with the reservoir on, residual < 1e-12 of the reservoirs; (f) the same with
     `carbon.carbonate_sediment=0` and with `carbon.enabled=0` (reservoir frozen); (g) the
     parameter fingerprint test in `presets.rs` gets the seventh group.
   - Check: off = main (30 Myr hashes and log lines); a 100 Myr local run on (seed 0) for the
     log line and the closure (`cores run 1`, or `runs submit` if it exceeds a few minutes).
3. **Carbon deep share by slab temperature.**
   - `StepInput` gains the step's `SlabRecord` increments and T_p; `CarbonCycle::step()`
     computes the survived share of the step's subducted altered carbon and carbonate from the
     bins (§3.2); subduction erosion (the drivers' total less the bins' sum) takes the same
     share; foundered eclogite's carbon none.
   - The survived part of each buffer is tracked as a sub-account (`survived: [f64; 2]`,
     ≤ the buffer, same release): to the mantle `(1 − return) · survived released`, to the
     arcs the rest.
   - Tests: all survived = main's split bit for bit; none survived = everything returns at
     arcs; the budget closes with a mixed sequence; survived ≤ buffered; a hot mantle lowers
     the share for the same bins.
4. **Evaluation stage 1 (carbon), §9.** Results to `notes/issue-235/results.md`.
5. **Mantle water reservoir.**
   - `src/mantle.rs`: `MantleWater` (W_m, `WaterBudget`), `step(input) -> ocean volume change`
     with `input`: years, processed mantle (new `CarbonState::processed_mantle` = (ridges +
     wedge + tails + LIPs at reference) / c_ref), the `SlabRecord` increments, T_p, the ocean
     volume and its floor. It also returns the alternative laws' regassing for the log.
   - `Planet`: owns `MantleWater`; in `update_escape()` (or right after it when the escape is
     off) the mantle's volume change is added to the escape's before the single
     `remove_water()` call, which gets the split for `SeaLevelBudget::{escape, mantle_water}`.
   - Tests: the hydrogen closure of §5 over 5000 steps with escape and gases on (≤ 1e-12);
     steady state `x_m → R/P`; the floor limits regassing; off = main's call; `slab_thermal`
     off gives 0.34 of the bound water; the planet-level closure in a short run with
     `--no-escape` and with `--no-reduced-gases`.
   - Check: off = main (hashes, "carbon reservoirs", "escape:" and sea-level budget lines);
     100 Myr run on.
6. **Viewer and codec** (§7): two `GlobalStatus` floats, version 25, status rows; test: the
   codec round trip (existing tests) and a `vscreen` screenshot of the panel at 1280×800 and at
   a narrow window (`vscreen start issue-235`; `--subdivisions 4`, short duration).
7. **Evaluation stage 2 (water) and stage 3 (long runs), §9.**
8. **Optional, own switch, no runs in this task: `mantle.water_rheology`.** In
   `thermal.rs::coupling_at()`, multiply `LithosphereParams::asthenosphere_water` by
   `W_m / reference_water` (the tectonics gets `W_m` once per step through a setter). It acts
   only with the derived drag (`lithosphere.drag_derived`, off by default, #279), so the
   default model is unchanged. A dry early mantle (0.3 × today's water) stiffens the
   asthenosphere: Korenaga's mechanism as physics. To be evaluated with #279, not here. Skip
   the step if time is short; note it on the PR.
9. **PR:** description short (what changed, key numbers, caveats, decisions), `Closes #235`,
   results in `notes/issue-235/results.md`; an independent evaluation of the results by a
   subagent (`review-results.md`) before the PR.

Estimated size: ~700–1000 lines with tests (`mantle.rs` ~350, `tectonics/slab.rs` ~200,
`carbon.rs` ~150, `planet.rs`/`main.rs` ~150, viewer ~50). Steps 1–3: about a day; 5–6: about a
day; runs and write-up: 1–2 days of wall time.

## 9. Evaluation

**Run rules (standing).** 8 seeds per arm first, 16 only if the result is inconclusive; ALWAYS
6 subdivisions; screen by duration; cap ~48–60 seed runs for the task; reuse and register
baselines in `~/baselines/INDEX.tsv`, results under `~/baselines/runs/`, never in a worktree.
Runs through `runs submit --seeds … --args "…" --out <dir>` and `runs wait <id>` in the
background. All arms: barren default, `--duration D --snapshot-interval 100 --cell-dump`.

| # | arm | seeds × Myr | runs | note |
|---|---|---|---|---|
| A0 | main, off | 0–7 × 1000 | 0 (8) | reuse `~/baselines/runs/f457382-main-8x1000` if the branch's base is still that main with identical args; else run and register (8) |
| A1 | carbon on (`mantle.water=0`) | 0–7 × 1000 | 8 | stage 1 |
| A2 | carbon + water on | 0–7 × 1000 | 8 | stage 2 |
| A3 | carbon + water on, `mantle.slab_thermal=0` (fixed shares 0.5 and 0.34) | 0–7 × 1000 | 8 | stage 2; the closed-loop answer to D3 |
| L0 | main, off | 0–7 × 4000 | 7–8 | seed 0 exists (`f457382-s0-5000myr`: it aborted at 4935 Myr with #297's sheet runaway, usable to 4000 Myr; say so when registering) if the base matches |
| L2 | carbon + water on | 0–7 × 4000 | 8 | stage 3 |
| | **total** | | **39–48** | |

- **Why long runs:** the reservoirs change on a ~2 Gyr time scale and the mantle stays hot
  for the first Gyr (main's seed 0: T_p 1584 °C → 1344 °C by 4000 Myr). The question of the
  issue (what happens as the mantle cools) needs the run to 4000 Myr (today). A long seed that
  aborts before 4000 Myr is reported as a finding and evaluated up to its last snapshot, not
  re-run. A 4000 Myr seed
  takes ~2.5 h on a GitHub runner (36 min per 1000 Myr).
- **Screening:** before A1 and A2, one local seed × 100 Myr each (not counted) to see the log
  lines and the closure. Stage 3 starts only after A2 is read: if A2 shows a defect, fix first.
- **One variant arm (A3), the rest from diagnostics.** A3 gives the closed-loop effect of the
  slab law (sea level, pCO₂ and climate feeding back). The other sensitivities are open-loop,
  from the logged alternatives on the same slabs (`k_deep` 0 and 0.25, Magni's flux, Höning's
  φ, 0.5× and 2× `bound_water` by scaling). A further arm (e.g. D1/D2's alternative start) only
  if Sebastian asks: it would bring the total to 47–56.
- **Inconclusive** means: the paired difference A1−A0 or A2−A1 of a headline metric is smaller
  than twice its standard error but its sign matters for a decision. Then seeds 8–15 for the
  two arms concerned (+16, total ≤ 64: above the cap, so it needs Sebastian's approval).

**Metrics** (mean ± SD over seeds, per 100 Myr and as means over 500–1000 Myr, and for the long
arms over each Gyr):
- carbon: N_m/N_ref, mantle degassing by site, deep ingassing, net ingassing, survived shares,
  pCO₂, global temperature, sinks, surface reservoirs (sediment carbonate, marble, altered
  crust), closure residual;
- water: W_m (ppm, OM), D, R, retained share, ocean volume / start, sea level (dry offset) and
  its `mantle_water` budget term, flooded share of the continental crust, land share, closure
  residual, share of Dong's capacity;
- slabs: Φ distribution, area rate, mean age at the trench;
- side effects: T_p, plate speed, volcanic H₂ and aerosol source, escape, aborts.

**Acceptance (soundness, not targets):**
1. Off = main bit for bit (hashes of a 30 Myr run; the A0 baseline is main's by construction).
2. Both budgets close: residual ≤ 1e-12 of the reservoirs at every snapshot of every run.
3. No new aborts or non-finite values; the run-time cost per step is unchanged within noise.
4. The reservoirs stay inside the physically possible: N_m > 0, W_m ≥ 0, the ocean above the
   escape's floor. W_m above Dong's capacity is reported, not a failure (the capacity is a
   diagnostic).
5. The fluxes are of the literature's order when scaled by the model's rates (not by Earth's):
   net carbon ingassing within −3…+5 Tmol/yr (Kelemen & Manning's 0–4.3 Tmol/yr for Earth's
   3 km²/yr against the model's ~4.6); net water flux within ±6e11 kg/yr (Kurokawa's and
   Korenaga's < 3.9–4.5e11 for Earth's area rate). Outside: explain, do not tune.
6. The climate stays in the range the other models are made for (no snowball or moist
   greenhouse caused by the reservoirs alone); if it does not, report it as a finding.

**To report without judging by Earth's numbers:** the ocean volume and the flooded share at
1000, 2000, 3000 and 4000 Myr against main; the surface carbon at 4000 Myr against Earth's
7.75e21 mol; the mantle's water at 4000 Myr against the MORB source's 50–200 ppm; how the net
water flux changes sign or size as the mantle cools.

**Expected** (from main's rates; to be checked, not aimed at):
- Carbon: degassing starts ×1.48, so the early pCO₂ is drawn down more slowly. With the fixed
  shares (in ≈ 5.7 Tmol/yr) s falls from 1.48 to ~1.16 in the first Gyr; with `slab_thermal`
  the deep share is ~0.25–0.3 instead of 0.5 while T_p is ~1575 °C (in ≈ 3–3.5 Tmol/yr), s
  falls to ~1.0, and more carbon returns at arcs and stays at the surface. As the mantle cools
  the deep share rises to 0.5.
- Water: degassing ~0.8e11 kg/yr at the start (39 ppm × 2.0e15 kg/yr). Bound water subducts
  at ~1.9e12 kg/yr (4.6 km²/yr); at 1575 °C the median slab retains ~0.05, so the regassing is
  ~0.5–2e11 kg/yr depending on the share of old, fast slabs. **The net flux in the hot era is
  small and of either sign** (±1e11 kg/yr = ±0.07 OM, ±~170 m of sea level, per Gyr). As the
  mantle cools the retained share rises to ~0.15–0.3 and regassing takes over (Sandu et al.
  2011's reversal; Korenaga's hydrating mantle): the ocean should shrink in the later Gyr, by
  an amount that depends on `k_deep` (D3). With the fixed share 0.34 (A3) regassing is
  ~6e11 kg/yr from the start: 0.4 OM per Gyr, which would drain the continents within the
  first Gyr. That contrast is the reason for A3.

## 10. Risks, grid effects, open questions

- **The water balance is uncertain in size by ×5 and in its dependence on T_p** (research
  §2.4). The retained share is van Keken et al.'s model output for today's slabs; its shift
  with T_p rests on one sentence of theirs for the slab top and on `k_deep` for the level that
  matters. Magni et al.'s fit (3–13% retained before 2.8 Ga) is the published check; the
  diagnostics show it on the same slabs.
- **The start ocean (1.25×, #239) was chosen without a water cycle.** With net regassing the
  ocean shrinks from the first step; with net degassing it grows. Either way the flooding
  result of #299 changes.
- **No stock of water in the crust.** Hydrated oceanic crust holds ~0.1 OM (3.5e5 kg/m² over
  the sea floor). The plan takes the water from the ocean when the crust subducts. A stock
  would lower the ocean by ~0.1 OM within the first ~50 Myr (the start's sea floor is
  unaltered) and then stay nearly constant. Left out for simplicity; a follow-up if the first
  results make sea level the focus.
- **One box.** Enriched deep stores are outside the model, so its mantle inventories are at
  the low end of the literature and react faster than Earth's whole mantle would.
- **Deep carbonated melting** (from ~300 km) may strip carbon from a taller column than
  60 km. Then c_ref and N_ref are smaller for the same ridge flux and the reservoir reacts
  faster. Not modelled; stated as an uncertainty of the time scale (×0.3–1).
- **Extrapolation in T_p.** The fits and the retention table are for today's slabs and are
  shifted by up to +125 K for a 1600 °C mantle; the table's hot end (T₇ > 700 °C) rests on six
  zones. Hotter slabs are also weaker and may not subduct the same way; the tectonics decides
  that elsewhere (#271).
- **The carbon threshold is this plan's combination** of a decarbonation line and slab-top
  fits (§3.2), and all or nothing per Φ bin; Höning et al.'s global φ is logged against it.
- **Volcanic H₂** keeps its source outside the water budget (4e9 kg/yr, §3.3).
- **Thick hot-mantle crust (23 km).** Hydration and carbonation are taken per m² of sea floor
  and by depth into the slab, not by rock type, so the laws do not see the thickness. Whether
  bending faults hydrate a slab under 23 km of crust as they do today is unknown.
- **Grid effects (#64).** A subducting cell falls into one Φ bin, and the carbon law is all or
  nothing per bin, so the shares jump from step to step; the reservoirs integrate it. Slow convergence at
  diffuse zones gives small Φ (hot); the log's Φ distribution shows how much area that is.
  Sub-cell age offsets at fracture zones and the slab's dip are not resolved.
- **Explicit coupling.** Mantle sources use the start-of-step N_m: stable (Gyr against Myr).
  The implicit CO₂ step is untouched.
- **Interaction with work in progress.** #229 changes the plume term (handled in step 2) and
  with it the plumes' water degassing (`P_tails`);
  #251 is closed without a change of the weathering laws (research on main,
  `notes/issue-251/research.md`). The A0 baseline must be re-run if #229 or another
  model change merges before stage 1 (#305, doc and notes only, does not count).
- **Not obtained:** the full texts of Magni et al. (2014) and Korenaga et al. (2017). Neither
  supplies a parameter of the model; Magni's formula is a logged cross-check, to be labelled
  "abstract only" in the notes unless the paper is read.

## 11. Decisions for Sebastian

- **D1. Mantle carbon at epoch 0.** Recommended: Earth-like total, **1.82e22 mol** (today's
  MORB-like mantle plus today's surface carbon, less the start's 10 bar): degassing starts at
  1.48 × main's. Alternative: today's mantle, 1.23e22 mol (starts exactly like main).
- **D2. Mantle water at epoch 0.** Recommended: Earth-like total, **1.57e20 kg** (39 ppm,
  0.11 OM): a dry early mantle under the 1.25× ocean. Alternative: today's MORB-source
  mantle, 5.0e20 kg (125 ppm), i.e. a planet with 1.6 OM of water in total.
- **D3. The slab law.** Recommended: van Keken et al.'s retained share by slab temperature for
  water and the decarbonation threshold for carbon, both from the model's own slabs and T_p,
  with `k_deep` = 0.5 (how much the slab's interior warms per kelvin of mantle temperature;
  the source says only "less than 0.5 of ΔT_p"; 0.25 and 0 are logged). Alternative: fixed
  shares (carbon 0.5, water 0.34), which arm A3 runs for comparison. To be confirmed after the
  results.
- **D4. Scope:** the volcanic H₂ keeps its own source (negligible, §3.3); the water–viscosity
  coupling is wired but off (step 8); a stock of water in the crust and a limit by Dong et
  al.'s storage capacity are left to follow-ups. OK?
- **D5. Defaults on the PR:** carbon on, water on, as for earlier features, or water off by
  default until its effect on sea level and flooding has been looked at. Recommended: decide
  after stage 2's results.
- **D6. Run budget:** 39–48 seed runs, 15–16 of them 4000 Myr long (~2.5 h each on GitHub
  runners). OK?

## 12. Review

[review-plan.md](review-plan.md) (independent subagent, 2026-12-19) reviewed the first version
of this plan. Its verdict: the carbon part sound once the bookkeeping is fixed; the water
retention rule a blocker. All findings are adopted:

| finding | change |
|---|---|
| 1 (blocker): the all-or-nothing dehydration threshold at 125 km retains 0.57 on van Keken et al.'s own zones against their 0.34, and far too much for the model's slabs | §3.3: the retained share is their Table 2 output as a function of T₇; one `bound_water`; expectations redone (§9): the hot era's net flux is small, not −0.2 OM per Gyr |
| 2: linear T_p scaling contradicts the source and anchors today at the wrong T_p | §3.4: `T_fit + k (T_p − 1350)`, k = 0.5 at the top, `k_deep` a decision (D3); thresholds recomputed |
| 3: volcanic H₂ counted twice; closure by construction | §3.3: no booking from W_m; §5: closure on hydrogen atoms with the gases in the air |
| 4: carbon bookkeeping (debit source, seven wedge terms, buffers, subduction erosion) | §5 "Carbon details", steps 2 and 3 |
| 5: the diagnostics cannot answer D3; carbon time scale 1.7 Gyr | arm A3 (§9, total 39–48); the tectonics records by Φ and the laws are applied outside it (§3.4, step 1); §3.1 and §9 corrected |
| 6–7: bound water mixes two papers; start water 1.57e20 kg | §3.3 (4.2e5 kg/m² over their own 2.40 km²/yr); §4, computed in code |
| 8–10: speed units and fallback; age factor; wedge water | §3.4; §3.3 (no age factor; `P_wedge` included) |
| 11–13: #229 and plume water; one sea-level solve; the failed 5000 Myr seed | §10; §3.3 and step 5; §9 |
| 14–16: Höning's line at 125 km is this plan's combination; foundered eclogite; Dong criterion; tests | §3.2, §10; §9 acceptance 4; steps 1 and 2 |

The review's spot checks of eight literature items against the extracted texts found the
parameters as cited, except the two points of findings 2 and 6. Le Voyer et al.'s 1.32 Tmol/yr
is not in the extracted abstract and rests on a search snippet; it is used only as a
comparison for the existing `ridge_carbon`.
