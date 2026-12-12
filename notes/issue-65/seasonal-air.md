# #65: seasonal band air — finding before implementation (2026-12-11)

Request (Sebastian, 2026-12-11): make the band's air seasonal, so that tropical land and lakes
relax towards the air of the current season instead of a yearly mean, keeping the coupling
zero-sum; prefer the free-air rule applied per season.

## Finding: the band's air is already that of the current time step

The PR's coupling does **not** use a yearly mean. In `TemperatureModel::update`
(`src/temperature.rs`), `tropical_exchange` is called inside
`for (season, insolation) in insolation.iter().enumerate() { for _ in 0..substeps_per_season {`,
once per substep (24 seasons × 8 substeps = 192 per year), with the ocean, land and lake surface
temperatures of that substep (`self.ocean_surface[cell]`, `self.land[cell]`,
`self.lake_surface[cell]`). The band's air is the band-mean sea surface **at that moment** (with
5% of the mean of all surfaces), and the uniform withdrawal is computed in the same substep, so
the exchange is zero-sum per band and per substep (test
`tropical_coupling_sums_to_zero_along_every_band`; logged residual ~1e-14 W/m²).

Only the #33 free-air *shift* of high ground (`previous_free_air_excess`) uses annual means
(the previous year's, warming only, for high fine cells); the coupling does not. That shift stays
annual: making it seasonal would change the seasons and snow of high ground, which is outside
this request. The two airs are also built slightly differently (the #33 air is interpolated
between band centres and not weighted by the coupling's taper; the coupling's air is one value
per band, taper-weighted), which matters only near the Hadley edge. The "yearly mean" in the request came from a mis-paraphrase of results.md §4,
which says the band's air has "the small seasonal cycle of a sea-dominated band" — a small
cycle, not none.

So "the free-air rule applied per season" is what the PR already does, at a finer step than a
season or month. Implementing it again would change nothing, and a 16-seed run of it would
reproduce `coupled2`. I therefore did not change the code and did not submit runs.

## Why the tropical seasons are still small

The air follows the sea surface, and the tropical sea surface has a small seasonal cycle. From the
dumps (500–1000 Myr, 8 seeds, cells at 10–25°, summer minus winter month, i.e. Jul − Jan in the
north and Jan − Jul in the south):

| | sea | lowland < 300 m |
|---|---|---|
| main (`base-main`) | 1.2 K | 11.5 K |
| branch (`coupled2`) | 1.3 K | 7.0 K |

(The dumps have only January and July. The sea's warmest − coldest range is larger, because the
50 m mixed layer peaks 1–3 months after the solstice, but only by a factor of order 1.5–2.)

Land at 13 W/m²/K towards an air that varies by ~1–2 K, plus B and the local diffusion, keeps
only part of its own seasonal forcing: the coupling damps the land's seasons whatever the time
resolution of the air is.

Two reasons make that cycle small. First, the model's tropical sea has a weak seasonal cycle:
even scaled up for the January/July sampling (×1.5–2) it is ~2–2.5 K, at the low end of Earth's
2–4 K for zonal-mean SST at 10–25°. Second, the air is taken from the sea alone (land enters only
through the 5% `FREE_AIR_SHARE`, ~2% of the weight in a band with 30% land).

Is a small seasonal cycle of the air physical? Over the sea, yes: near-surface air over a tropical
ocean stays within ~1 K of the SST through the year (it follows the SST within days, it does not
lag it), and Earth's zonal-mean SST at 10–25° varies by ~2–4 K. The zonal-mean air of Earth's
tropical bands has a larger cycle (~5–6 K at 20°N) mainly because **land heats it in summer**:
heat lows and monsoons warm the lower and middle troposphere above the continents. With the air
taken from the sea alone, the model leaves that out by construction.

Reviewed by an independent agent against the code (2026-12-11): the main finding holds (band air
from the current substep, lines ~1387–1429 and `tropical_exchange`; zero-sum per band and
substep). Its corrections to the estimates below are applied.

## Options (not implemented; for Sebastian)

1. **Accept** the ~7 K tropical range of the current design (below Earth's 10–20 K for dry
   interiors; on a barren planet all land is dry). No code change.
2. **The band's air includes its land** (heat lows): air = mean of all the band's surfaces
   weighted by their conductance to the air (sea 13 W/m²/K dry plus ~21–27 W/m²/K latent at
   25–30 °C, i.e. ~34–40 in total; land 13 W/m²/K), the heat still taken evenly from the band,
   so the sea keeps its pattern and the exchange stays zero-sum per substep. In effect this raises
   the land's share of the air from today's ~2% (`FREE_AIR_SHARE`) to ~14% in a band with 30%
   land. Rough estimate (land damping ~33 W/m²/K, back-solved from 11.5 → 7.0 K): the air's
   seasonal cycle grows by ~1 K, but the land's range only by ~0.5 K, and the annual gap widens
   to about −3.6…−3.8 K, because the cold land also pulls the air down. So it does not buy much. Physically the land should only heat the air
   when it is warmer than it (dry convection reaches the free troposphere; a cold stable surface
   does not), which would need an asymmetric rule. Needs a run to know.
3. **Couple only the annual-mean contrast**: each year, the flux `k (T̄_air − T̄_land)` from the
   previous year's annual means, applied as a constant heat input through the year and taken
   evenly from the band in every substep (exactly zero-sum per substep, since the pattern is
   fixed). This closes the annual gap like today but leaves the land's seasonal cycle undamped
   (~11–12 K). The one-year lag acts as a fixed-point iteration with a factor of about −k/D
   (|0.4| at most), so it converges. It treats the coupling as the mean circulation's heat import rather than an
   instantaneous surface–air exchange; the latter also damps real seasons, so this is a modelling
   choice, not a physical improvement. Already listed in the 2026-11-27 check (§4) as an
   alternative.
4. **A larger k** (decided against: k = 13 stays).

## Correction: land evaporation does not explain the remaining gap

Earlier text (plan.md, results.md §6, check-2026-11-27.md §4, the PR body) attributed the
remaining −3.4 K to missing latent heat or said it "needs land evaporation". That is wrong:

- Evaporation **cools** the surface that evaporates, so land evaporation would make land colder
  and widen the gap.
- On a **barren** planet it is also weak: no transpiration, and bare soil dries within days after
  rain.
- What does favour dry land on Earth is that the **sea** loses ~100 W/m² of latent heat and bare
  desert does not. The model has no separate surface latent flux for land or sea (only lakes
  have a latent conductance in the coupling; its A + B T OLR
  lumps the sea's latent loss into the planet's energy balance alike for land and sea), so it
  cannot reproduce deserts being warmer than the sea of their latitude. That is a missing
  sea-surface/land contrast in the surface energy budget, not missing land evaporation.

Candidate causes of the remaining −3.4 K, without tuning:

- **The albedo deficit against a finite exchange** (the direct reading): barren land's planetary
  albedo 0.37 against 0.22 for the tropical sea is ~50–60 W/m² less absorbed sunlight;
  `gap ≈ ΔQ / (B + k + local)` with k = 13 gives a few K for continental interiors, where the
  neighbours move together and the local diffusion's effective damping is small (for a single
  cell it would be ~40 W/m²/K). The k probe (k = 8 / 13 / 20 →
  −4.4 / −3.3 / −2.5 K) shows exactly this dependence.
- **Seasonal band air:** not a cause; the air is already seasonal (above), and with option 2 the
  annual gap would get larger, not smaller.
- **Underestimated advective warming of land by marine air:** the coupling is the model's
  representation of it. Sensible heat uses the neutral bulk coefficient C_H = 1.2e-3 and U = 5
  m/s, the low end of the plausible 8–25 W/m²/K for unstable, rough daytime desert. A
  stability-dependent C_H would raise it in summer days (and lower it in stable winter nights).
  That is a choice of k, which Sebastian fixed at 13.
- **Land albedo:** `land_albedo` = 0.32 (surface) gives a planetary 0.37 in the tropics. Fresh
  basalt and dark regolith are ~0.1–0.2, bright sand 0.3–0.4; a barren, weathered surface of
  mixed rock and sediment at 0.25–0.35 is plausible. The 2026-11-27 probe showed the gap's
  sensitivity: 0.27 → −1.9 K on main without coupling. A lower land albedo would be a tuning of a
  plausible value; not changed here.
- The 440 km temperature cells (#64) smear coasts (coast cells sit 1 K closer to the sea than
  inland), but that does not set the inland remainder.
