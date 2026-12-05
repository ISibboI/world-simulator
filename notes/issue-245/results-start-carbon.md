# PR #250: one explicit start carbon inventory (10 bar of CO₂)

Sebastian's decisions on #250 (2026-12-05):
- the start's CO₂ must not depend on any sediment estimate;
- the whole start carbon is **one explicit number of moles**;
- it is the CO₂ of **10 bar of CO₂ partial pressure in the air** (20 °C), in equilibrium with
  the ocean (10 °C), by the **real laws**.

The model's own trace-gas laws read those moles as a different pCO₂, which is accepted: #247 is
to fix the moles↔pressure conversion and to set the start's other gases explicitly.

## The constant: `presets::START_CARBON` = 2.02 × 10²¹ mol

`carbon.start_carbon`, changeable with `--set carbon.start_carbon=`. The derivation is in
[start_carbon.py](start_carbon.py) (output: [start_carbon.txt](start_carbon.txt)) and in the
constant's comment.

| Part | Law and values | mol |
| --- | --- | --- |
| Atmosphere | `p = n M_CO₂ g / A`: p = 10⁶ Pa, M_CO₂ = 44.01 g/mol, g = 9.81 m/s², A = 4π (6371 km)² = 5.1006 × 10¹⁴ m² (temperature does not enter) | 1.181 × 10²¹ |
| Ocean, 10 °C | Start's 1.5× ocean (2.053 × 10²¹ kg), salinity 35. Henry's law with fugacity: K₀ = 0.0439 mol/(kg atm) (Weiss, 1974), fugacity coefficient 0.943 (Weiss's virial), so 0.408 mol/kg of dissolved CO₂. With today's alkalinity of 2.3 mmol/kg (the start has no carbonate to dissolve) and K₁, K₂ of Lueker et al. (2000): pH 3.8, HCO₃⁻ 2.5 mmol/kg, CO₃²⁻ ~10⁻⁸. DIC 0.411 mol/kg | 8.43 × 10²⁰ |
| Total | rounded to 2.02 × 10²¹ | 2.025 × 10²¹ |

Sensitivity: an ocean saturated with calcite (Ca²⁺ 10.3 mmol/kg, K_sp* of Mucci, 1983) would
hold 0.577 mol/kg, 2.37 × 10²¹ mol in all.

**What the model shows.** The model converts the atmosphere's moles to pCO₂ with air's molar
mass (29 g/mol) and partitions with a fixed solubility (0.04 mol/(kg bar), no temperature) and a
cube-root buffer. It therefore reads 2.02 × 10²¹ mol as **7.26 bar** of CO₂, with a forcing of
**+94.7 W/m²**. This is accepted; #247 will fix the conversion and #252 will add the solubility's
temperature dependence.

## What else changed
- **Removed:**
  - the three derived start terms of main: the CO₂ of the faint-Sun forcing (~0.54 bar), the
    carbonate of the generated sediment cover (3.3 × 10²⁰ mol) and the seafloor law's alteration
    of the start's sea floor (4.3 × 10²⁰ mol). On main (post-#241) these gave 3.29 bar;
  - `src/tectonics/initial_sediment.rs` with all `initial_sediment.*` parameters (including
    the platform split and `platform_ocean_volume`);
  - `Simulation::dissolved_cover_carbon`, `Simulation::altered_carbon_for` and
    `CarbonCycle::reference_seafloor_uptake`;
  - `add_start_carbon` became `set_start_carbon(total)`.
- **The model's moles↔pCO₂ conversion is unchanged**, by Sebastian's correction. A
  mixture-molar-mass conversion was tried and reverted.
- **Kept:**
  - the sea floor starts unaltered and the start has no sediment;
  - `--co2` stays as an explicit override of the start's CO₂. Its forcing counts as that of all
    gases; with the reduced gases on, its CO₂ comes out slightly higher than asked.
  - `--set carbon.start_carbon=` wins over `--co2`.
- **New warning:** a warning at the start when the CO₂ exceeds the forcing fit (36× today's).
- **Tests:**
  - `seed_carbonate_cover` (test-only) gives the carbon and cover tests a carbonate cover;
  - `TODAY_LIKE_START` (viewer tests) sets today's ocean, `start_carbon=0`, the faint-Sun forcing
    and an altered sea floor;
  - the sediment-view test takes 10 erosion steps to get sediment.

## Evaluation

Barren, 8 seeds × 1000 Myr on GitHub runners: main 875afa7 (with #241 and #249) against the
branch at 268d816. Both predate #253 (ocean evaporation only between sea ice), which was merged
afterwards; its 8-seed test showed no detectable effect on global climate or pCO₂.

| | main | start inventory 2.02 × 10²¹ mol |
| --- | --- | --- |
| start pCO₂ as the model shows it | 3.29 bar | 7.26 bar (10 bar by the real laws) |
| start forcing | +84.4 W/m² | +94.7 W/m² |
| start global mean T | 29.4 °C | 34.3 °C |
| pCO₂ at 10 / 50 / 100 / 200 Myr | 2.48 / 0.96 / 0.69 / 0.60 bar | 5.75 / 1.94 / 1.04 / 0.75 bar |
| pCO₂ at 1000 Myr | 0.36 bar | 0.39 bar |
| below 1 bar (model) after | 38–59 Myr | 80–136 Myr |
| alteration depth at start / 100 Myr | 1259 / 919 m | 1431 / 1023 m |
| altered sea floor at 100 / 1000 Myr | 0.67 / 0.62 × 10²¹ mol | 1.16 / 0.67 × 10²¹ mol |
| sediment carbonate at 1000 Myr | 1.33 × 10²¹ mol | 1.29 × 10²¹ mol |
| global mean T, 200–1000 Myr | 18.4 °C | 18.4 °C |
| permanent ice, 200–1000 Myr | 0.68% | 0.62% (none while pCO₂ is high) |
| land, 200–1000 Myr | 19.9% | 22.4% (scatter between seeds 13–26%) |
| carbon closure residual (end) | 6.3 × 10⁻¹⁴ | 6.1 × 10⁻¹⁴ of the reservoirs |
| water lost to space in 1000 Myr | 2.63 × 10¹⁷ kg | 2.53 × 10¹⁷ kg (0.012% of the ocean) |
| max stratospheric H₂O | 2.7 × 10⁻⁶ | 2.7 × 10⁻⁶ |
| runtime per seed | ~1130 s | ~1380 s* |

\* Runner speed varies between requests: the earlier 10-bar runs (2.75 × 10²¹ mol) took the same
~1140 s as main.

**Reading:**
- **Drawdown.** Most of the extra carbon goes into the unaltered sea floor (1.16 × 10²¹ mol by
  100 Myr, against 0.67 on main), helped by the deeper alteration at the higher CO₂ (#241).
  pCO₂ falls below 1 bar after ~80–140 Myr.
- **After ~200 Myr** the run follows main's track: the climate of 200–1000 Myr and the end CO₂
  agree within the scatter between seeds.
- **No runaway and no moist greenhouse.** The hottest state is the start (34.3 °C global mean);
  the stratosphere stays dry.
- **Conservation** closes to ~10⁻¹³.

Intermediate runs on the way (same setup):

| Inventory | Start (as the model shows it) | Below 1 bar after | 200–1000 Myr | Notes |
| --- | --- | --- | --- | --- |
| 2.5 × 10²¹ mol | 9.06 bar, 35.8 °C | 92–188 Myr | 18.4 °C | pre-#249 |
| 2.75 × 10²¹ mol | 10.0 bar, 36.4 °C | 113–193 Myr | 18.5 °C | post-#249 |

The long-term state is insensitive to the start inventory.

## Caveats (for Sebastian)
- **Displayed pCO₂ (#247).** The model shows the start as 7.26 bar, not 10 bar: its trace-gas
  conversion (air's molar mass) and fixed solubility differ from the real laws used for the
  constant. #247 is to fix the conversion and the start's other gases.
- **Forcing (#243).** The CO₂ forcing fit (Byrne & Goldblatt, valid to 36× today's) is
  extrapolated to ~26 000×. The +94.7 W/m² is not a radiative-transfer result; #243 is to derive
  the greenhouse effect and the outgoing longwave radiation from composition and pressure. No
  clamp was added.
- **Weathering laws (#251)** are not made for bar-level CO₂.
- **Henry's constant (#252)** is fixed in the model, with no temperature dependence.
- **1 atm climate.** The climate model keeps a 1 atm atmosphere (#243/#247).

Independent checks: [review-results-2.md](review-results-2.md) (start path and leftovers; nothing
blocking, stale docs fixed).
