# #186: ocean evaporation under sea ice — plan

## Current state (main, 875afa7)

- `climate.rs::month_inputs`: ocean cells (`elevation < 0`) evaporate by the bulk formula
  `E = ρ C_E |U| (q_sat(T) − RH q_sat(T − ΔT))` at the cell's monthly mean surface temperature
  `T`. There is no ice or open-water factor.
- Lakes got one in #173: `lake_potential = potential · open_water(T, lake_ice)` with the
  temperature model's monthly lake-ice cover (sublimation neglected).
- Under sea ice `T` is the **ice surface** temperature (the temperature model's ocean column is
  either open water or ice, `WaterColumn::step`). The bulk formula therefore already acts like a
  sublimation formula at the ice surface temperature, with the air assumed at RH 0.8 of
  saturation 1 K below the surface. That deficit (≈ 0.26 q_sat(T)) is always positive, so ice
  always "sublimates": ≈ 2–3 cm/yr at −30 °C, ≈ 20 cm/yr at −5 °C, ≈ 30 cm/yr at a melting
  surface (0 °C, monthly rates).
- Physically, over pack ice the air is close to saturation with respect to ice and in winter
  warmer than the surface (surface inversion), so the net latent flux is near zero or negative
  (hoar frost) in winter and small in summer; observed annual sublimation over Arctic pack ice
  is a few cm of water per year at most (SHEBA, Persson et al., 2002: latent heat flux of
  a few W/m² at most, 1 W/m² ≈ 1.1 cm/yr). Leads and polynyas evaporate strongly, but the model
  has no explicit leads.
- The temperature model's sea-ice "cover" is `min(h / ice_albedo_thickness, 1)` (h ice
  thickness, 0.5 m): thin ice is partly open (leads). The albedo uses it, and so does the
  aerosol cloud effect (open-water cloud change weighted by the open share `1 − cover`, #204).
  The annual mean of this cover is `TemperatureFields::ice` on ocean cells; there is no
  monthly sea-ice field.
- Latent heat of evaporation is not in the surface energy balance (#155/#184), so evaporation
  does not feed back on temperature directly; only through precipitation → weathering → pCO₂
  and through snow on land (#226) and the albedo it brings.

## Change

1. `temperature.rs`: accumulate the sea-ice cover per season exactly as the lake-ice cover
   (`seasonal_lake_ice`), take monthly means and interpolate them to the fine ocean cells (as
   the annual `ice` field does) → new `TemperatureFields::monthly_sea_ice` (0–1 on ocean cells,
   NaN on land and lakes). Same cover definition as albedo and aerosols.
2. `climate.rs`: `Climate::update` takes `monthly_sea_ice`; in `month_inputs` the ocean
   evaporation becomes `E = (1 − c) · E_bulk(T)`, `c` the month's sea-ice cover. Sublimation
   from the ice is neglected, as for lakes (justification above). Where no sea-ice cover is
   known (NaN: lake cells the climate sees as ocean, #168; or an empty field), fall back to the
   lake ice if known, else no factor. The lake potential of lake-on-ocean cells keeps its own
   rule (`ice_free`). A switch `ClimateParams::sea_ice_evaporation` (default on) allows paired
   tests.
3. Diagnostics: `WaterCycle` gets the global mean evaporation the ice removed (open-water
   formula minus actual) and P and E poleward of 60°; `PlanetStatistics` and the headless log get
   a line with these plus the sea-ice area (Σ cover·area, % of the ocean) and the March and
   September extent per hemisphere (cover ≥ 0.15).
4. Unit tests: (a) a pure function test of the ice factor (0, 0.5, 1, NaN fallback); (b) a
   water-cycle test: an ocean planet with a given sea-ice cover poleward of 60° evaporates there
   (1 − c) of the ice-free run, nowhere else differently in the evaporation, and P = E still
   closes globally.

## Why this form

- Matches the issue ("scale with the open-water fraction") and the lake treatment (#173).
- Uses the model's own definition of the open share, consistent with albedo and aerosols.
- Caveat: the open part evaporates at the monthly mean surface temperature, which in partly
  frozen months mixes water and ice and is colder than the leads' water (−1.8 °C), and the
  model's air humidity follows the surface, not the cold air over leads. Leads are therefore
  underestimated and the neglected sublimation overestimated; the two partly offset. Doing
  better needs an air temperature/humidity separate from the surface, i.e. the latent-heat /
  surface-energy work of #155/#184.

## Expected effect

Sea ice covers a few % of the surface on the barren default. Global evaporation and
precipitation drop by ≲ 1 %; precipitation poleward of 60° drops noticeably (more over and
downwind of the ice). Second order: less snow on high-latitude land (#226) → lower albedo there,
slightly less ice; weathering changes little (cold, ice-covered land weathers little), so pCO₂
and temperature should change within noise.

## Evaluation

Barren default, 8 seeds × 1000 Myr, branch vs main (same args): global P/E, P and E poleward of
60°, sea-ice area and extent, global/polar temperature, frozen fraction, snow cover, pCO₂,
carbon closure residual, water budget (P = E globally; lake evaporation in = out, snow budget).
Independent check of the results by a separate agent.

## Interactions (not fixed here)

- #155 (precipitation +7 %/K): unaffected in kind; less ice in warm climates now raises E a bit
  more with warming (slightly larger sensitivity in cold climates).
- #184 (lake latent heat): unaffected; lake evaporation keeps its #173 ice rule.

## Changes after the plan review ([plan-review.md](plan-review.md))

1. **Open water at least at the freezing point.** The open part evaporates at
   `max(T, −1.8 °C)` (`ClimateParams::sea_freezing_temperature`), not at the monthly mean
   surface temperature, which in partly frozen months mixes in the ice surface:
   `E = (1 − c) · E_bulk(max(T, T_f))`. Ice-free cells (c = 0) are unchanged.
   No minimum lead fraction under thick pack: with the model's air humidity (tied to the
   evaporating surface) a lead evaporates ≈ 0.26 m/yr, so 1–2 % leads would add < 1 cm/yr;
   the real, larger lead fluxes into cold, dry air need an air temperature separate from the
   surface (#155/#184). Recorded as a caveat.
2. **Fallback.** Lake cells the climate sees as ocean are ocean cells in the temperature model
   (its lakes need elevation ≥ 0), so every ocean cell has a sea-ice value; the lake-ice
   fallback is dropped. Without a sea-ice field (unit tests, no temperature model) the whole
   cell evaporates, as before #186.
3. **Lake potential** of lake-on-ocean cells is computed from the whole-surface bulk value,
   before the ice factor (no double scaling).
4. **Months.** The field is indexed by the month the climate solves (`months[slot]`, Jan/Apr/
   Jul/Oct); the March/September extents in the log are diagnostics only.
5. **Evaluation.** Adds ocean-only evaporation poleward of 60°; the comparison is the switch
   on/off (`--set climate.sea_ice_evaporation=0`) at the same commit and seeds, 1000 Myr, with
   main's own run as a check that "off" reproduces main.
