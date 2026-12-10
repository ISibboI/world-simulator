# #65 option 1: tropical band coupling — results (2026-12-11)

Plan: [plan.md](plan.md) (with the changes after the [plan review](review-plan.md)).

**Short answer:** the gap still existed on current main (−11.8 K). With the coupling it is −2.7 K
(every seed between −2.3 and −2.9 K; coastal −1.7 K, inland −2.9 K). The energy is conserved
exactly: the coupling's global sum is ~1e-14 W/m², i.e. rounding. Mid- and high-latitude
continents keep their climates. The main side effect is that tropical land has smaller seasons:
its January–July range drops from 11.2 to 5.9 K. That is still within Earth's range, but at its
low end. Global mean temperature, pCO₂ and the land weathering sink do not change
measurably.

## 1. The gap on current main

Main a305a00 (= origin/main 30b2763 plus notes), 8 seeds × 1000 Myr, barren default,
`--duration 1000 --cell-dump --snapshot-interval 100`. Runs `r1210-233107-eb7d` (main) and
`r1210-235119-daa5` (branch 7cc349c). Gap as defined in #33: fine land cells 0–300 m without
lakes at |lat| < 25°, minus the mean sea surface of their 5° band. Means over the snapshots
500–1000 Myr, taken per seed first. Script: [eval65.py](eval65.py); output: [eval-runs.txt](eval-runs.txt).

| | main | branch | change (per-seed range) |
|---|---|---|---|
| gap, all lowland | **−11.8 K** (−10.2 … −13.5) | **−2.7 K** (−2.3 … −2.9) | +9.1 (+7.4 … +11.2) |
| gap, coast cells | −7.3 | −1.7 | +5.6 |
| gap, inland | −12.8 | −2.9 | +9.9 |
| tropical sea (\|lat\| < 25°), annual mean | 38.8 °C | 36.4 °C | −2.3 |
| tropical lowland, annual mean | 26.8 °C | 33.5 °C | +6.7 |

So the problem still existed on main, as large as on e55bf1d (−10.9 K). The barren start, the
carbon cycle, the deep ocean, the 1.25× ocean and the faster early rotation did not change it.
With the coupling, the land warms by 6.7 K and the tropical sea cools by 2.3 K: the heat comes
from the sea of the same bands. (The tropics are hot in these runs, ~1 bar of CO₂ at 500–1000 Myr;
that is the carbon cycle's state, not part of this issue.)

The remaining −2.7 K is mostly the missing latent heat of wet land. The model has no soil
moisture, so land exchanges only dry heat with the air, while the sea also exchanges latent heat.
Real dry land would be warmer than the sea (no evaporation); the model cannot show that. Coast
cells still read a little cold because the 440 km temperature cells interpolate the land column of
a mostly-land coarse cell (a grid effect, #64).

## 2. Side effects, 8 seeds (main against branch)

Paired exact sign-flip permutation test (256 sign patterns). Each pair is the same seed, but the
two runs diverge geographically: the climate changes erosion and with it the tectonics. The pairs
are therefore only loosely matched, and that noise dominates the side-effect metrics. Holm-corrected
over the 17 side-effect metrics. The p of the gap is 0.008 (the smallest possible with 8 seeds).

| metric (500–1000 Myr) | main | branch | diff | per-seed range | p | Holm |
|---|---|---|---|---|---|---|
| tropical seasonal range \|Jul−Jan\|, lowland 10–25° (K) | 11.2 | 5.9 | −5.3 | −7.0 … −4.3 | 0.008 | 0.13 |
| \|Jul−Jan\| interior lowland 40–60° (K) | 29.4 | 30.4 | +0.9 | −5.7 … +7.7 | 0.51 | 1 |
| global mean T (°C) | 23.79 | 23.83 | +0.05 | −1.1 … +1.8 | 0.90 | 1 |
| permanent ice (% of surface) | 0.39 | 0.18 | −0.21 | −0.54 … +0.04 | 0.09 | 1 |
| pCO₂ (bar) | 1.10 | 1.13 | +0.04 | −0.10 … +0.17 | 0.37 | 1 |
| land weathering sink (Tmol/yr) | 2.95 | 2.93 | −0.02 | −1.5 … +0.9 | 0.94 | 1 |
| seafloor sink (Tmol/yr) | 13.15 | 12.94 | −0.21 | −3.9 … +2.5 | 0.81 | 1 |
| weathering intensity | 0.38 | 0.51 | +0.13 | −0.06 … +0.21 | 0.016 | 0.25 |
| precipitation, tropical land (m/yr) | 0.92 | 0.99 | +0.07 | −0.27 … +0.44 | 0.47 | 1 |
| precipitation, all land (m/yr) | 0.79 | 0.82 | +0.03 | −0.20 … +0.34 | 0.64 | 1 |
| Köppen A / B / C / D / E (% of land) | 15.6 / 41.4 / 16.7 / 21.3 / 5.1 | 19.6 / 46.9 / 12.6 / 18.5 / 2.4 | +4.1 / +5.5 / −4.1 / −2.8 / −2.7 | ±10 … 16 each | 0.06–0.25 | ≥ 0.94 |
| snow cover north, January (%) | 17.7 | 14.6 | −3.2 | −39 … +16 | 0.68 | 1 |
| perennial snow (% of land) | 0.78 | 0.08 | −0.69 | −2.6 … +0.35 | 0.09 | 1 |

No side effect is significant after the correction. Only the tropical seasonal range moves
consistently in every seed. The weathering intensity is higher in 7 of 8 seeds, as warmer
tropical land should make it, but the carbon cycle balances the sinks against degassing, so the
land sink and pCO₂ stay within the noise. The Köppen shifts (more A and B, less C, D and E) agree
in sign with a warmer subtropical belt, but their seed-to-seed spread is larger than the shift.
The fixed-geography probe in section 3 separates the direct climate effect from the geographic
noise.

## 3. Fixed geography: the direct effect

To remove the geographic noise, the probe reruns the temperature model on main's cell dumps at
500 and 1000 Myr. It uses each seed's forcing and aerosol sources, and runs once with
`tropical_coupling = 0` and once with 13, so the geography is identical
([probe-coupling.diff](probe-coupling.diff), [probe.sh](probe.sh), [probe_sum.py](probe_sum.py);
output [probe-runs.txt](probe-runs.txt)). Means of the 8 seeds, k = 0 → 13:

| metric | 1000 Myr | 500 Myr |
|---|---|---|
| gap (lowland < 300 m) | −9.3 → −2.6 K | −8.7 → −2.6 K |
| coast / inland | −4.7 → −1.7 / −10.4 → −2.8 K | −4.4 → −1.7 / −9.7 → −2.8 K |
| seasonal range (warmest − coldest month), lowland 10–25° | 12.4 → 6.4 K | 11.5 → 6.0 K |
| seasonal range, lowland 25–40° | 23.1 → 20.1 K | 18.7 → 16.4 K |
| seasonal range, interior lowland 40–60° | 32.7 → 32.2 K (−0.49, all seeds −0.13 … −0.78) | 29.1 → 28.7 K (−0.34) |
| annual mean, lowland 25–40° | +2.1 K | +1.8 K |
| annual mean, interior lowland 40–60° | +0.6 K | +0.4 K |
| land share with coldest month ≥ 18 °C (A temperature) | 0.24 → 0.42 | 0.33 → 0.52 |
| land share with coldest month < −3 °C (D/E) | 0.33 → 0.30 | 0.21 → 0.20 |
| global mean | −0.12 K | −0.08 K |
| heat moved into land (global mean) | 2.6 W/m² | 2.3 W/m² |
| coupling residual (global sum) | < 1e-13 W/m² | < 1e-13 W/m² |

- **Continental climates outside the tropics are kept** (the criterion was set before the runs):
  the seasonal range of interior lowland at 40–60° changes by −0.3 to −0.5 K (< 1 K), and the
  cold-winter (D/E) land share by −0.01 to −0.03. The coupling is zero beyond 35° (at the 24 h
  day; beyond ~28° at epoch 0's 13.2 h day), so the effect there is indirect, through the
  sea and the band transport.
- **The subtropical belt (25–40°) gets warmer winters**: +2 K in the annual mean and −2 to −3 K in
  range. It lies in the fade-out zone. Its tropical-temperature share (coldest month ≥ 18 °C)
  grows, which explains most of the Köppen A gain in the runs.
- **The tropical seasonal cycle is halved** (12 → 6 K). This is the main cost, as the 2026-11-27
  probe already predicted. Earth's tropical land at 10–25° has ~3–5 K in humid regions and
  10–20 K in dry interiors (Sahara, Arabia, central Australia). 6 K is plausible as an average,
  but too uniform: the model's band air has the small seasonal cycle of the sea-dominated band,
  while real monsoon and desert continents heat the air above them in summer (heat lows, the
  warm upper troposphere of monsoons). The pre-stated flag was < 5 K; it is not reached.
- The global mean barely moves (−0.1 K): the coupling conserves the band's energy, and with a
  linear OLR the band-mean temperature is unchanged in equilibrium.

The probe's k = 0 baseline does not reproduce the dumped temperatures exactly. Its tropical
lowland is ~2.5 K warmer than the run's (its sea 0.3–0.8 K colder, mid-latitude land within
0.3 K). Its gap is therefore −9.3 K instead of −11.6 K at 1000 Myr. The likely cause is state
the dump does not hold (ice, lake and snow history, sources between snapshots); I did not chase
it further. The probe is used only for k = 0 against k = 13 differences on identical geography.
Its absolute gap with the coupling (−2.6 K) agrees with the runs (−2.7 K).

## 4. Conservation and code

- The exchange is `conductance (T_band − T)` for every surface: land 13 W/m²/K; open water
  13 + 18,000 · dq_s/dT(T) · (open share) W/m²/K, i.e. ~21 at 25 °C and ~45 at 38 °C. The
  band's air is the conductance- and area-weighted mean of its surfaces. That makes the exchange
  exactly zero-sum along every band, and it puts the band's air near the sea surface, which sets
  the free troposphere by convection.
- The fluxes come from the temperatures at the start of a substep and enter each surface as a
  fixed heat input. The tests are:
  - `tropical_coupling_sums_to_zero_along_every_band`: random inputs, 1e-12 relative;
  - `the_tropical_coupling_keeps_the_heat_of_every_band`: the model with sunlight, OLR and every
    other transport off; the heat of the land, ocean and lake columns of every band stays fixed
    to 1e-9 while a hot tropical continent with a lake cools towards the sea;
  - `tropical_coupling_follows_the_hadley_cell`: the weight is ½ exactly at the #255 edge
    `30° (Ω/Ω₀)^(−1/2)` for day lengths 8–40 h, with full strength to 18.5° and zero from 27.9°
    at 13.2 h;
  - `tropical_land_is_about_as_warm_as_the_sea_of_its_latitude`: a bright test continent goes
    from < −8 K to within −5…+2 K, keeps a seasonal cycle, and the residual is < 1e-9;
  - `tropical_coupling_leaves_continental_climates_alone`: the seasonal range and the annual
    mean of a 40–70° continent's interior change by < 1 K.
- In the runs the logged residual is ~1e-14 W/m² every step, against 2–3 W/m² moved into land.
- For #265: the coupling is one internal transport that sums to zero, and it is logged per step
  (`tropical band coupling (#65) into land … W/m², residual …`). Two known leaks are not new:
  the ice-thickness cap and the implicit in-cell exchange and local diffusion, which are not
  exactly zero-sum.

## 5. Not done / caveats

- **No modern-biosphere regression check:** the modern preset was removed in #245.
- The seasonal damping in the tropics (above). Options if Sebastian wants larger tropical
  seasons: a lower k within its plausible range (8 instead of 13; the probe of 2026-11-27 gave
  ~−3.6 K gap at 10), or, later, a model of the band air's own seasonal cycle over large
  continents. I did not tune k.
- The remaining −2.7 K needs land evaporation (soil moisture) in the energy balance; that is a
  larger step (#132).
- Air density, c_p and the bulk coefficients are Earth's 1-bar values, as for A, B and the land
  heat capacity. The barren planet's denser CO₂ atmosphere would couple more strongly.
