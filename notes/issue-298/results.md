# #298: lithospheric geotherm for continental crust — results

Plan and review: `plan.md` (§6 answers the review). Code: `eclogite::continental_geotherm`
(Moho) and `thermal.rs` `cell_heat_flow` (the mantle's heat loss through continents, same q_m);
switch `eclogite.lithospheric_geotherm` (default on). Tools: `tools/moho298.py`,
`tools/compare298.py`, `tools/proto298.py`, `notes/issue-277/tools/metrics277.py`. Tables:
`dumps-500-1000.md`, `log-500-1000.md`, `log-0-500.md`, `main-f457382.txt`.

Frame: an Earth-like planet, not Earth; ~110 km cells (#64); barren planet; 4.0–3.0 Ga, T_p
~1575 °C, crustal heat 2–3× today's.

## Runs

8 seeds × 1000 Myr, 6 subdivisions, `--duration 1000 --snapshot-interval 100 --cell-dump`:
- **main**: f457382, registered baseline `/home/agent/baselines/runs/f457382-main-8x1000`;
- **geo**: 71ee870 (this branch, switch on; later commits change only tests and notes).

Results review: an independent agent re-ran the tools; all numbers checked matched; its
should-fixes (TW of the mantle loss, the foundering mechanism, the felsic-melt outliers, the
small side effects) are in this version.

16 seed runs in all, plus one local 100 Myr check: the switch off reproduces main's state hash
(seed 0, 0 and 100 Myr: d9b790536cfca0af, cd098c62acf72817). Per-seed means over 500–1000 Myr,
mean over seeds, exact Mann–Whitney (MW) and Wilcoxon paired by seed (with 8 seeds 0.0078 is the
smallest possible paired p: all 8 seeds moved the same way). No 16-seed extension was needed.

## 1. The continental Moho (primary)

| 500–1000 Myr, 8 seeds | main | geo | diff | MW p | paired p |
|---|---|---|---|---|---|
| **Moho of continental crust (mass-weighted, log)** | 867 °C | **693 °C** | −174 K | 2e−4 | 0.008 |
| **lower crust (lowest 38.7%) above 800 °C (area)** | 25.7% | **10.3%** | −15 pts | 3e−4 | 0.008 |
| Moho, area mean | 830 | 665 | −165 | 2e−4 | |
| … stable crust (30% of the area) | 659 | 520 | −139 | 2e−4 | |
| … active crust (orogens, rifts, plume-heated, young) | 898 | 735 | −163 | 2e−4 | |
| … crust < 30 / 30–40 / 40–50 / 50–60 km | 569 / 798 / 1048 / 1196 | 494 / 643 / 894 / 1039 | −75…−157 | 2e−4 | |
| … rifted crust (extension fabric ≥ 0.25) | 1024 | 868 | −155 | 2e−4 | |
| continental Moho above 800 °C (area) | 47% | 25% | −22 pts | 6e−4 | |
| lower crust above 650 °C (wet solidus) | 48% | 26% | −22 pts | 3e−4 | |
| bottom layer middle | 658 °C | 558 °C | −100 K | 6e−4 | |
| 0–500 Myr: Moho (log) / > 50 km | 854 / 1185 | 675 / 1009 | −179 / −176 | 2e−4 | |

Both primaries pass Holm easily (they are nearly the same test: the lower-crust share follows
from the Moho). The static prototype predicted 840 → 694 °C for the area mean of the steady
value; the run gives 830 → 665 °C (dumped, lagged): the feedbacks add ~−30 K.

**Plausibility.** Stable continental crust now has a 520 °C Moho at ~34 km, within Earth's 400–700
°C for stable continents, even with 2–3× today's crustal heat. Normal 30–40 km crust averages
643 °C. Hot crust remains where it should be hot: 40–50 km crust at ~890 °C and > 50 km at
~1040 °C, rifts at ~870 °C. Thick crust with Archean heat production is expected to run near its
melting range (England & Thompson 1984; Archean UHT terranes), and melting and the thermal lag
buffer it. A quarter of continental Mohos are above the fluid-absent solidus, against half
before. The lower crust above that solidus is 10% instead of 26%.

## 2. Heat and the mantle

| 500–1000 Myr | main | geo | diff | MW p |
|---|---|---|---|---|
| continental surface heat flow | 81.8 mW/m² | 77.4 | −4.4 | 2e−4 |
| … stable | 77.9 | 68.0 | −9.9 | 2e−4 |
| … of it crustal radiogenic heat | 37.6 | 38.0 | +0.3 | 0.38 |
| mantle heat loss through continents (last 5 logs) | ~5.24 TW | ~4.32 TW | −0.9 TW (~2% of the mantle's loss) | |
| T_p | 1578 °C | 1581 °C | +3 K | 0.44 |
| T_p at 1000 Myr, per seed | 1566–1593 | 1571–1591 | | |

The mantle's heat flow into continents now follows the same geotherm (~30 mW/m² mean, cratonic
keels ~15, plume-thinned lithosphere more), so the surface heat flow and the mantle budget agree
with the Moho. The mantle loses ~0.9 TW less through continents (cratonic keels and radiogenic crust take
less from the mantle), ~2% of its total loss, which would warm it by ~6 K over 1 Gyr without
feedback; T_p changes by +3 K (not significant; the guardrail was ±25 K). Stable continental heat flow of ~68 mW/m² at 3.0–3.5 Ga, ~55% of it
radiogenic, is plausible for the hotter early crust.

## 3. Side effects

| 500–1000 Myr | main | geo | diff | MW p | paired p |
|---|---|---|---|---|---|
| felsic melt up, Gt/yr (mean; main has two outlier seeds, 3 and 6) | 5.18 | 3.18 | −2.0 (−39%) | 0.083 | 0.055 |
| continental foundering, Gt/yr | 4.68 | 5.33 | +0.64 | 0.28 | |
| 0–500 Myr: continental foundering, Gt/yr | 3.11 | 5.01 | +1.9 | 0.002 | 0.008 |
| continental crust mass, 10¹⁰ Gt | 1.946 | 1.864 | −4.2% | 0.010 | 0.016 |
| felsic fraction of continental crust | 0.557 | 0.578 | +0.021 | 0.028 | 0.008 |
| continental columns with bulk felsic < 0.5 | 30.3% | 24.7% | −5.6 pts | 0.021 | 0.008 |
| lower crust felsic / silica index | 0.377 / 0.266 | 0.391 / 0.299 | +0.013 / +0.032 | ≥ 0.2 | |
| continental cells, thickness p50 | 37.7%, 36.4 km | 37.1%, 35.9 km | | ≥ 0.4 | |
| continental crust > 50 km (of the surface) | 1.36% | 0.71% | | 0.16 | 0.055 |
| flooded continental crust (#299) | 57.8% | 58.1% | +0.3 pts | 0.80 | |
| underplating at rifts, Gt/yr | 3.54 | 2.67 | −0.87 | 0.083 | 0.11 |
| bottom layer restite | 0.298 | 0.266 | −0.032 | 0.28 | 0.039 |
| pCO₂, bar | 0.855 | 0.929 | +0.074 | 0.16 | 0.039 |
| breakups (cumulative) | 4.1 | 3.0 | −1.1 | 0.23 | |
| plates, arcs, land, sea level, T | | | no significant change | ≥ 0.1 | |

- **Less crustal melting** (−39% of the mean, p 0.08): cooler lower crust reaches the
  fluid-absent solidus less often. The size is uncertain: main's mean carries two outlier seeds
  (3: 11.0, 6: 8.2 Gt/yr; the others 2.7–6.0), and 3 of 8 seeds melt more in geo.
- **More foundering early, less continental crust (−4%).** Two effects compete: a cooler Moho
  puts the eclogite transition shallower (Clapeyron slope 1 MPa/K: ~150 K → ~5 km), but slows
  the reaction and the drip (Arrhenius, ~100× from 870 to 700 °C). In main, 45–55 km columns
  have ~1050–1100 °C Mohos, so their transition lies at ~50–52 km (the pressure is capped at
  1100 °C) and almost no eclogite is below it; at ~890 °C it is at ~45 km and the column is
  still hot enough to founder fast. Over 0–500 Myr foundering in 45–50 km columns rises from
  ~0.56 to ~1.34 Gt/yr and in 50–55 km columns from ~0.90 to ~2.0, while 55–65 km columns
  founder about the same or less (lower in 6 of 8 seeds); continental foundering in all rises
  from 3.1 to 5.0 Gt/yr. Less rift underplating (−0.87 Gt/yr, p 0.08) adds to the smaller crust. What founders is mafic, so the remaining crust is more felsic (+0.02)
  and has fewer mafic-rich columns (−5.6 pts). The guardrail (±10% crust mass) holds. This is the
  model's existing eclogite physics responding to a cooler Moho, not a new mechanism.
- Thick crust is less common (> 50 km: 1.4% → 0.7% of the surface, paired p 0.055): fewer high
  plateaus, partly the same foundering.
- Small or not robust: bottom-layer restite −0.03, pCO₂ +0.07 bar (paired p 0.04 each, among
  ~50 secondary metrics), breakups −1.1 (p 0.23). Plates, flooding, land, sea level and T_p
  do not change. Warnings (485 against 485, same kinds), exit codes and run times are unchanged.

## 4. Caveats

- The geotherm is steady and conductive (the lag keeps its transient); no advection by melt
  beyond the latent heat already modelled, no lower-crustal flow.
- The orogenic deficit is not part of the lithosphere thickness (a choice, see the plan): belts
  are hot because they are thick, not because of a thinned lid.
- The geotherm's L leaves out the hotter-mantle lid factor that the plates' strength applies
  (`Lid::strength_factor_for`), so the two see slightly different lithospheres.
- Oceanic-origin columns with `thermal_weight` < 1 keep main's basal flux; when the crust's own
  heat exceeds the base temperature, q_m is clamped at 0 (no downward heat). Both rare.
- `founder`'s delamination melting keeps its own lid base (`melting.lithosphere_base`); not
  aligned with this geotherm's L (out of scope).
- The decomposition columns of `moho298.py` (steady, basal, half-space) use main's formula; for the
  geo arm only the dumped Moho, the heat flows and the shares are used.
