# #186: ocean evaporation under sea ice — results

Commit edf030c on `agent/issue-186`. Barren default (`--duration 1000`), seeds 0–7, two runs
of the same binary: **on** (the change) and **off** (`--set climate.sea_ice_evaporation=0`).
"Off" reproduces main bit for bit: all 672 shared log values (global P, land P, temperature,
pCO₂ at every snapshot of 8 seeds) are identical to main's run of the same seeds (875afa7,
`--duration 1000`). Numbers are means over the snapshots of 100–1000 Myr per seed, then the
ensemble mean; the difference is paired by seed (± standard error over the 8 seeds).
Script: [analyse.py](analyse.py) (`analyse.py ON OFF [MAIN]`).

## What changed

`E_ocean = (1 − c) · E_bulk(max(T, −1.8 °C))` with `c` the temperature model's monthly sea-ice
cover `min(h / 0.5 m, 1)` (the open share its albedo and the aerosols' clouds use; new field
`TemperatureFields::monthly_sea_ice`). Sublimation from the ice is neglected, as for lakes
(#173). Ice-free ocean is unchanged (partly open cells whose monthly mean surface is below −1.8 °C
now evaporate a little more from their open part, as its water is at least at the freezing
point; negligible here). See [plan.md](plan.md) and the
[plan review](plan-review.md); independent check of these results:
[results-review.md](results-review.md).

## Results

| metric | on (#186) | off (= main) | on − off |
|---|---|---|---|
| global P = E (m/yr) | 1.047 | 1.068 | −0.021 ± 0.018 |
| ocean evaporation prevented by the ice (global mean, m/yr) | 0.0023 | 0 | (direct effect, −0.21 % of E) |
| P poleward of 60° (m/yr) | 0.490 | 0.506 | **−0.016 ± 0.005** (−3 %) |
| E poleward of 60° (m/yr) | 0.216 | 0.231 | **−0.015 ± 0.004** |
| ocean E poleward of 60° (m/yr) | 0.232 | 0.253 | **−0.020 ± 0.002** (−8 %) |
| sea-ice area (% of ocean, annual mean) | 1.93 | 1.86 | +0.06 ± 0.10 |
| extent N March / S September (% of ocean, cover ≥ 0.15) | 3.48 / 3.34 | 3.06 / 3.58 | +0.42 ± 0.27 / −0.24 ± 0.26 |
| extent N September / S March | 0 / 0 | 0 / 0 | seasonal ice only |
| land P (m/yr) | 0.574 | 0.610 | −0.036 ± 0.036 |
| global T (°C) | 18.09 | 18.39 | −0.30 ± 0.26 |
| polar T (> 70°, °C) | −2.44 | −2.69 | +0.25 ± 0.30 |
| permanently frozen (% of surface) | 0.89 | 0.66 | +0.23 ± 0.14 |
| planetary albedo | 0.3085 | 0.3048 | +0.004 ± 0.003 |
| pCO₂ (bar) | 0.519 | 0.490 | +0.029 ± 0.017 |
| land weathering (Tmol/yr) | 1.89 | 1.81 | +0.08 ± 0.12 |
| snow stored (km³) | 3055 | 2195 | +860 ± 396 |
| carbon closure residual (abs, mol) | 8.9e7 | 8.7e7 | +2e6 ± 8e6 |
| lake evaporation / returned to the air (km³/yr) | 1073 / 1089 | 1680 / 1748 | −608 ± 836 / −660 ± 834 |

**Direct effect.** The ice removes 0.0023 m/yr of global evaporation (0.2 %), the same at every
snapshot (0.0020–0.0025 ensemble mean; SE over seeds 7e-5). Over the ice itself this is
≈ 0.15 m/yr: the barren planet is warm (18 °C, poles −2.5 °C), its sea ice is seasonal (winter
only, ≈ 2 % of the ocean in the annual mean, ≈ 3.5 % at the winter maximum, none in summer), so
the old formula evaporated it near the freezing point. The polar ocean now evaporates 8 % less
and the air poleward of 60° gets 3 % less precipitation, both many standard errors from zero
and steady through the run (time series in the script's output).

**Everything else is within the noise of diverging trajectories.** The runs diverge from the
first snapshot (the climate feeds erosion and sea level), so the other differences are
chaotic, not caused: global P −0.021 ± 0.018 is ten times the direct effect and not
significant; T, sea-ice area and extent, land P, weathering and lake evaporation are within
1.5 standard errors (detection limit of 8 paired seeds: about 0.5 K in T, 0.04 m/yr in
global P). pCO₂ (+6 %, 1.8 SE), frozen surface (1.6 SE) and stored snow (2.2 SE)
are borderline; their sign (slightly colder, more snow, less weathering → more CO₂) is
consistent with each other but not with the mechanism (less polar precipitation would mean less
snow), comes mostly from seeds 6 and 7, and the time series swings both ways (T −0.6 K at 600–800 Myr, ±0.1 K elsewhere).
Reading: no detectable effect on the planet's climate state.

**Budgets.**
- Water: the solve keeps P = E; the logs show P = E to 2 decimals at 335 of 336 snapshots. The
  exception is one snapshot (on, seed 6, 900 Myr) where 1.93 % of the precipitation came out
  negative and was clipped (P 1.08 vs E 1.06), presumably from a month whose solve did not fully
  converge (inferred; the log does not say). Clipping exists on main too (off: up to 0.11 %,
  8 non-zero snapshots in 5 seeds), but is more frequent with the change (on: 18 snapshots in
  7 seeds, of which one at 1.93 % and one at 0.22 %, both seed 6 in a cold phase). A plausible
  cause: fully iced cells now evaporate nothing, so an unconverged solve more easily leaves
  negative precipitation there. Clipping is not a leak of water by the change (P = E holds where
  the solve converges) and it recovers by the next snapshot; worth watching on colder planets. Lake water given to the air equals the lakes' evaporation (as on main), and
  the snow budget is unchanged code.
- Carbon: the closure residual stays ~1e8 mol (≈ 5e-14 of the reservoirs), as on main.

## Plausibility

- Earth's Arctic Ocean evaporates of order 0.1 m/yr (most of it from the ice-free marginal seas
  in summer), against ≈ 0.25–0.3 m/yr precipitation. Here, poleward of 60° the ocean evaporates
  0.23 m/yr, precipitation is 0.49 m/yr: wetter than Earth's Arctic, but this polar ocean is
  mostly ice-free (polar T −2.5 °C, ice in winter only), so it is closer to a subpolar sea.
- Under the ice the model now has no evaporation; Earth's pack ice sublimates a few cm/yr and
  its leads (1–2 % open water in winter) evaporate strongly into cold air. With the model's air
  humidity tied to the evaporating surface, a lead evaporates ≈ 0.26 m/yr, so a minimum lead
  fraction would add < 1 cm/yr; the strong lead fluxes need an air temperature and humidity
  separate from the surface, i.e. the latent-heat work of #155/#184.

## Caveats and interactions

- Thick ice (h ≥ 0.5 m) now evaporates nothing, with no lead floor. Irrelevant on this warm
  planet (seasonal ice only), but in a cold state with perennial pack the polar ocean would get
  no evaporation at all, where Earth's gets a few cm/yr from sublimation and leads.
- The cover is the temperature model's (coarse ~440 km mesh, interpolated to the fine cells),
  and the ice model's "open share" of thin ice (h < 0.5 m) stands in for leads.
- Latent heat is still not in the surface energy balance, so less evaporation does not warm the
  polar surface (#155/#184).
- #155 (precipitation +7 %/K): in a colder climate with more ice, evaporation now drops further,
  so the precipitation sensitivity rises slightly; negligible at today's 2 % sea-ice cover.
- #184 (lake latent heat): untouched; lakes keep their #173 ice rule.
