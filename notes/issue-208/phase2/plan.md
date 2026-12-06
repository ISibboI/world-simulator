# #208 phase 2: day length by tidal braking, and its entry into the climate

Issue: <https://github.com/ISibboI/world-simulator/issues/208>, phase table in
[../plan.md](../plan.md): "day length as an input (tidal braking), and its entry into the
climate (heat-transport diffusivity, Hadley/ITCZ width, wind belts). Medium effort; medium
risk: retunes the climate's meridional transport; needs a scaling law, not a GCM."

Project goal: an Earth-like planet, not Earth. A plausible smooth law for the day length and one
documented scaling per climate quantity; no tuning. Grid effects (~110 km cells) accepted.
Focus: the barren default, which starts at epoch 0 (4.0 Ga) and runs forward to at most
1.2 S₀ (5900 Myr).

## 1. Day length vs time (a time-dependent input, like the Sun)

New module `src/rotation.rs`, beside `src/sun.rs`. The day length is interpolated linearly in
age between geological anchor points (piecewise linear: no transcendental math, so `--web-math`
is unaffected). The age is `4000 Myr − time` (time = simulated Myr since epoch 0).

| age (Ma) | day (h) | source |
|---:|---:|---|
| 4000 (start) | 13.2 (± ~2) | extrapolated with the 3.2→2.46 Ga slope (2.4 h/Gyr) |
| 3200 | 15.2 | Moodies Group tidal deposits (Eriksson & Simpson 2000; de Azarevich & Azarevich 2017), recomputed by Farhat et al. 2022 Table 3: 15.17 ± 0.65 h. *(Corrected after the review: Eulenfeld & Heubeck 2023 get ~13 h from the same rocks, which would put the start at an implausible ~9 h.)* |
| 2460 | 17.0 | Joffre Fm. cyclostratigraphy (Lantink et al. 2022: 16.98 ± 0.50 h) |
| 1400 | 18.7 | Xiamaling Fm. cyclostratigraphy (Meyers & Malinverno 2018: 18.68 ± 0.25 h) |
| 500 | 21.8 | Luoyixi / Alum shale cyclostratigraphy (21.8–22.0 h; Farhat et al. 2022 Table 2); Elatina tidal rhythmites 620 Ma 21.9 ± 0.4 h (Williams 2000) agree |
| 0 (today) | 24.0 | |
| future | +2.85 h/Gyr | the mean rate since 2.46 Ga; today's rate (~4.4 h/Gyr over the Phanerozoic, ~6 h/Gyr now) is a transient near-resonance of the ocean tide (Farhat et al. 2022), and the torque falls as the Moon recedes. 29.4 h at 1.9 Gyr after today (the end of a run at 1.2 S₀) |

- **Resonance stall: not included (a choice; proposed).** Zahnle & Walker (1987) and Bartlett &
  Stevenson (2016) proposed that the solar atmospheric thermal tide (period ½ day, resonant at a
  ~21 h day) locked the day length in the Precambrian; Mitchell & Kirscher (2023) fit a stall at
  ~19 h between ~2 and ~1 Ga. The review of Laskar et al. (2024, Sedimentologika, "Did
  atmospheric thermal tides cause a daylength locking in the Precambrian?") finds that the lock
  rests mainly on Pannella's stromatolite estimates; with only the robust cyclostratigraphic
  points it is not supported; whether the resonance was strong enough to lock is debated
  (Farhat et al. 2024 against; Wu et al. 2023, Sci. Adv., for). The anchors above (the
  robust cyclostratigraphic points) already give a slow Proterozoic (1.6 h/Gyr from 2.46 to 1.4
  Ga), so the curve stays close to the "stall" data without a flat segment. A flat 19 h segment
  could be added later as an option if wanted.
- Earth-Moon specifics (the Moon's mass and orbit) only orient the numbers; an Earth-like planet
  with a large moon brakes in the same way.

## 2. How the climate depends on the rotation rate

`Rotation { ratio = Ω/Ω₀ = 24 h / day }`, where Ω₀ = 7.292e-5 s⁻¹ is the constant the code
uses today (24 h solar vs sidereal: the ratio is the same to 0.3%, and today maps exactly to the
current constant). One scaling per quantity:

| quantity | where | scaling | source |
|---|---|---|---|
| meridional heat transport D (band diffusion `heat_transport`) and the weak 2-D diffusion `local_heat_transport` | `temperature.rs` | `× (Ω/Ω₀)^(−4/5)` | Vladilo et al. 2015 (ApJ 804, 50): baroclinic eddy diffusivity `ℓ_mix |v′|` with the Rhines scale as mixing length gives D ∝ Ω^(−4/5); it matches the aquaplanet GCMs of Kaspi & Showman (2015) for Ω ≳ 0.3 Ω₀, where the Ω^(−2) of Stone (1972)/Williams & Kasting (1997) does not |
| eddy moisture diffusivity K (`eddy_diffusivity`) of the water cycle | `climate.rs` | same `× (Ω/Ω₀)^(−4/5)` | the same eddies carry heat and moisture |
| Hadley-cell edge (30° today) | wind table, eddy fade-out bands | `φ_H = 30° (Ω/Ω₀)^(−1/2)` | Held (2000): cells end where their winds become baroclinically unstable, φ_H ∝ (NH/Ωa)^{1/2}; idealised GCMs over a wide range of Ω: the descending (subtropical, winter) edge ∝ Ω^(−1/2) (winter descending edge: Hill, Bordoni & Mitchell 2022). Mitchell & Hill (2021) find a weaker Ω^(−1/3) for the downdraft width: sensitivity at 13.2 h: 22° with −1/2, 25° with −1/3. Held & Hou's (1980) axisymmetric Ω^(−1) is the upper bound, not reached in eddying atmospheres |
| wind belts (trade winds, westerlies/storm tracks, polar easterlies) and the eddy fade-out bands (`hadley_width`, `polar_width`) | `climate::zonal_mean_wind`, `low_level_wind`, `surface_wind_stress`, the water cycle's diffusivity | Earth's table read at a **reference latitude**: the circulation latitude φ maps to φ·30°/φ_H inside the Hadley cell, and linearly from φ_H..90° to 30..90° beyond it. So the trade winds and their convergence in the ITCZ narrow with the Hadley cell, the subtropical dry belt moves equatorward with its edge, and the storm tracks follow (50° → 45° at a 13 h day) | one mapping for everything that uses the three-cell table (no new jets: more jets at faster rotation, Kaspi & Showman, are beyond a zonal table) |
| subtropical cells of the ocean (`subduction_latitude`, 30° today) | `temperature.rs` Ekman transport | mapped like the wind belts (at the Hadley edge) | the cells end where the trade winds do |
| Ekman transport `M = −τ f/(f² + r²)` | `temperature.rs` | `f = 2Ω sin φ` with the actual Ω | physics, no scaling law |
| Sverdrup gyres `β ∂ψ/∂x + r ∇²ψ = curl τ/ρ₀` | `ocean.rs` | `β = 2Ω cos φ / R` with the actual Ω; the friction r scales with Ω so that the western boundary width r/β stays one coarse cell (which is what sets r) | physics; the interior transport ∝ 1/Ω |
| thermally driven winds (off by default) | `climate.rs` | f with the actual Ω | physics |
| tropical free troposphere (weak temperature gradient band, `free_air_latitude` 30°) | `temperature.rs` | mapped like the wind belts | the WTG region is the Hadley cell |

Not changed: the ITCZ position (the moist-static-energy maximum, physically determined; its
search window ±30° stays), daily-mean insolation (independent of the day length), the sea-salt
emission by latitude of the cloud correction (#204; a small calibrated correction, documented),
the year (Kepler; days per year are not used anywhere).

**Bit identity.** At a day of exactly 24 h, `ratio == 1.0`: every factor returns exactly 1
(and the latitude mapping returns its input) by an explicit early return, so the climate is bit
for bit today's. Tests: `Rotation::PRESENT` gives the identity for every scaling; a temperature
run with `day_length = 24` equals the run before the change (state hash of a short planet run
with `--set temperature.day_length=24` equals main's).

## 3. Parameters

`temperature.day_length` (hours): > 0 a fixed day; 0 follows the tidal history. The default of
`TemperatureParams` stays 24 (Earth's, like the orbit defaults, so the unit tests of the
climate keep today's planet); the start preset (`presets::Start::apply_sun`, renamed or
extended) sets 0, so every run follows the history; `--set temperature.day_length=24` gives the
old climate. The water cycle receives the rotation of the time step from the planet with each
update (like the temperature model receives the time).

UI: one output row "Day length" in the "Simulation and planet" panel (from the view's time,
like the Sun's row); no input. No layout change (shared egui code; no new input elements).

## 4. Evaluation

Barren default, 8 seeds × 1000 Myr, this branch against main (same commit base). Report:
global/equatorial/polar temperatures, equator-pole gradient, ice, precipitation pattern (ITCZ,
desert belts: zonal precipitation profile), pCO₂ and the sinks, water and carbon closure,
runtime, the day-length curve. Independent evaluation by a separate agent.

Expected: at 13.2 h, D × 0.62, φ_H = 22°. Warmer tropics, colder poles (Spiegl et al. 2015 and
Kaspi & Showman: a larger equator-pole gradient with faster rotation), narrower dry belts at
~22° instead of ~30°. The barren start (10 bar CO₂) is warm, so the colder poles may grow some
sea ice; the weathering of the warmer tropics may draw CO₂ down a little faster.

## Changes after the review ([review-plan.md](review-plan.md))

- Citations corrected (3.2 Ga anchor, the stall review, the Hadley edge) and the start's
  ±2 h uncertainty stated.
- Mapping direction: geographic (circulation) latitude → reference latitude for the wind table,
  the wind stress and the eddy fade-out bands; `subduction_latitude` and `free_air_latitude`
  are reference latitudes and go through the inverse (`Rotation::actual_latitude`).
  `zonal_mean_wind` itself is unchanged, so the sea salt of the aerosol keeps Earth's latitudes.
- `math::powf` for the exponents (Clippy, `--web-math`).
- Evaluation: paired differences per seed with their spread; the direct effect at fixed CO₂
  (`--no-carbon-cycle`) beside the full run; one far-future stability check (29.4 h).
- The 24 h hash check uses `--set temperature.day_length=24`, which `Parameters::set` applies
  after the start preset; the web version builds the parameters the same way.
