# #257 Deep ocean: box model (plan)

Sebastian chose option 2 (a box model). Goal: replace the bottom-water diagnostic (annual-mean
SST poleward of a fixed 55°, `CarbonParams::deep_water_latitude`, `planet.rs`
`deep_water_cells`) with the deep temperature of a box model of the overturning, solved for its
equilibrium each 1 Myr step (ventilation ~10³ yr ≪ 1 Myr).

## Boxes (from the climate state of the step)

Ocean cells: elevation < 0 (as the old diagnostic). Temperatures of the water are
`max(T, T_f)`, `T_f = −1.8 °C` (under sea ice the surface field is the ice surface; the water
below is at the freezing point).

- **Low-latitude surface `L`**: ocean equatorward of the rotation-scaled Hadley edge
  (`Rotation::hadley_edge`, 30° today, 22° at the start's 13.2 h): the warm water sphere above the
  thermocline, where the deep water upwells. `T_L` = area mean of the annual-mean SST.
- **High-latitude surface `H_N`, `H_S`** (deep-water formation, one per hemisphere): ocean
  poleward of the polar front (the Ferrel/polar-cell boundary of the wind table, Earth's 60°,
  mapped with `Rotation::actual_latitude`: 56° at 13.2 h), plus ocean with winter sea ice
  (coldest-month cover > ½) poleward of the Hadley edge (brine rejection happens at the ice).
  If a hemisphere has no ocean there, its region is the ocean within 10° of its most poleward
  ocean cell. `T_H` = area mean of the **late-winter** mixed-layer temperature: per cell the
  coldest month of `max(T_month, T_f)`. Deep water forms in winter, when the mixed layer is
  coldest and deepest (the old diagnostic took the annual mean).
- **Deep box `D`**: the water below. Its temperature is the mean of the advective–diffusive
  profile over the lower half of the ocean column (below).

Salinity is not tracked (the water cycle has no salt), so the density is temperature only.
Brine rejection enters only through the formation water being at the freezing point under sea
ice; that brine makes it denser still is not included (it would strengthen ice-covered sources).

## Density

Simplified nonlinear equation of state (Vallis 2017, §1.5; constant salinity, surface pressure):
`ρ/ρ₀ − 1 = −α₀ (T − 10 °C) − (β*/2)(T − 10 °C)²`, `α₀ = 1.67e-4 K⁻¹`, `β* = 1e-5 K⁻²`.
The thermal expansion `α₀ + β*(T − 10)` falls from 3.2e-4 at 25 °C to 0.5e-4 at −1.8 °C, so a
warm planet gets a much larger density contrast per kelvin than a cold one.

Reduced gravity `g'_h = g max(0, ρ(T_H,h) − ρ(T_L))/ρ₀`.

## Overturning (Sv)

Thermal-wind / advective–diffusive scaling (Robinson & Stommel 1959; Bryan 1987; Marotzke 1997;
Gnanadesikan 1999's northern sinking term without the Southern Ocean): per hemisphere
`ψ_h = C g'_h H² / f_h` (thermal wind across the basin over the thermocline depth `H`), with
`f_h = 2Ω sin φ_h` at the mean latitude of the formation region, and the thermocline depth from the
upwelling–diffusion balance `w H = κ`, `w = ψ / A` (A: ocean area, ψ = ψ_N + ψ_S):

```text
ψ = (C κ² A² Σ_h g'_h / f_h)^(1/3),   ψ_h = ψ (g'_h/f_h) / Σ,   H = κ A / ψ
```

So ψ ∝ Δρ^(1/3) A^(2/3) Ω^(−1/3) (the classical 1/3 law). The one calibration: `C` from a reference
Earth-like state — `T_L = 25 °C`, both `T_H = −1.8 °C` at 70°, A = 3.6e14 m², 24 h day — giving
`ψ_ref = 20 Sv` (Earth's deep overturning: NADW ~17 Sv plus the deep AABW cell; order 20–30 Sv).
Then `ψ = ψ_ref (A/A_ref)^(2/3) (Σ/Σ_ref)^(1/3)` and κ drops out of ψ. `κ = 1e-4 m²/s` (Munk 1966;
Munk & Wunsch 1998's basin-average diapycnal diffusivity) sets `H`: 1.8 km for the reference.

## Deep temperature

Source temperature `T_B = Σ ψ_h T_H,h / ψ` (the formation-region mix, weighted by each
hemisphere's sinking). In the deep, upwelling `w` balances downward diffusion of heat (Munk
1966, "abyssal recipes"): with `T(−D) = T_B` at the bottom and `T(0) = T_L` at the top,

```text
T(z) = T_B + (T_L − T_B) (e^{(z+D)/H} − 1)/(e^{D/H} − 1)
```

`D` = mean depth of the ocean cells. The deep box = the lower half of the column; its mean
`T_D = T_B + (T_L − T_B) G(D/H)` with `G(r) = 2[(e^{−r/2} − e^{−r})/r − e^{−r}/2]/(1 − e^{−r})`
(→ 1/4 as r → 0, a linear diffusive profile without overturning). Reference: D = 3.7 km,
H = 1.8 km → G = 0.11, `T_D = 1.1 °C` (Earth's deep water below ~2 km: ~1–2 °C; the seafloor
weathering's reference temperature is 2 °C). Floor `T_f = −1.8 °C` kept (physically it cannot go
below the coldest source anyway).

`T_D` replaces the old diagnostic as `StepInput::deep_water_temperature`: seafloor weathering
(#154/#240/#241 uptake and cap), its `warming` prediction (unchanged: the surface warming is
added to T_D), and the carbonate precipitation's bottom temperature (carbonate.rs). If there is
no ψ (no density contrast: Σ = 0), H → ∞ and G = 1/4; if there is no ocean, 0 °C as before.

## Expected effects

- Present-like climate: T_D ≈ 1 °C instead of SST(>55°) ≈ 2–5 °C: slightly weaker seafloor sink.
- Warm early barren planet (T_L ~ 45 °C, poles ~10 °C): winter SST instead of annual mean, plus
  mixing toward T_L: T_D maybe ~8–10 °C vs 17 °C → weaker seafloor sink, higher pCO₂ than main.
- Rotation: faster rotation (Ω × 1.8) → ψ × 0.82 at fixed Δρ, H deeper (× 1.22), so more warm
  water mixes down; the colder polar winter is partly offset. Near the freezing floor T_D keeps
  responding to T_L (no saturation). Expect a much smaller rotation effect than #255's 1.6–1.9×.

## Outputs

- New log line each step: `deep ocean: bottom water … °C (old diagnostic: SST poleward of 55° …
  °C) | overturning … Sv (north …, south …) | formation … / … °C, low latitudes … °C | thermocline
  … m, mean depth … m`. The carbon summary keeps its `bottom water` field (log parsers).
- `PlanetStatistics` and the snapshot log: deep-water temperature and overturning.
- Viewer "Simulation and planet" panel: one output row "Deep ocean" (`1.2 °C · 21 Sv`) under
  Climate, with a tooltip; one UI, same row layout on desktop/web/phone (no new inputs).
  `GlobalStatus` gains two floats (history frames of older builds no longer decode, as for #255).
- `deep_water_latitude` stays only for the old diagnostic in the log (comparison); new `--set`
  parameters `carbon.deep_ocean_diffusivity` (κ) and `carbon.deep_ocean_overturning` (ψ_ref).
- No deep DIC box; carbon partition unchanged (#252).

## Code

New `src/deep_ocean.rs` (pure function `DeepOcean::solve(&[OceanCell], params, rotation, …)` →
`DeepOcean {temperature, overturning [N,S], source [N,S], low_latitude, thermocline, depth}`,
unit tests); `planet.rs` builds the cells in `update_carbon` and stores the result; carbon.rs
params; main.rs log; viewer/global.rs row.

## Evaluation

Barren default, 8 seeds × 1000 Myr, branch vs main (paired). Deep T (new) vs old diagnostic
(same run's log line, and main's), ψ, pCO₂, global/equator/polar T, ice, seafloor and land sinks,
carbon/water closure, runtime. Rotation sensitivity: 8 seeds × 1000 Myr with
`--set temperature.day_length=24` on branch and main; the ratio of pCO₂ (history vs fixed 24 h)
on the branch against #255's 1.6–1.9×. Independent plan review and independent evaluation.

## Changes after the plan review ([review-plan.md](review-plan.md))

- **Bottom water from the densest source** (must-fix 2): `T_B` = the coldest formation water of
  the hemispheres that sink (the abyss fills with it), not the ψ-weighted mix. ψ still sums both.
- **Edge cases** (must-fix 1): formation regions lie poleward of the Hadley edge always (no
  overlap with the tropics); a hemisphere without ocean there forms no deep water; the
  low-latitude box is the rest of the ocean (fallback: all of it); without sinking `T_B` is the
  coldest formation water (or `T_L`) and the profile is diffusive (G = ¼); G uses a series below
  r = 10⁻³.
- **Low-latitude box = the ocean outside the formation regions** (suggestion: no shrinking with
  the Hadley edge). The calibration's reference `T_L` becomes Earth's annual-mean SST
  equatorward of 60°, ~21 °C, so the reference deep water is −1.8 + 0.11 × 22.8 = 0.7 °C.
- **Sensitivity for the implicit carbon step** (suggestion): the box model returns
  `∂T_D/∂T_surface` (central difference over ±0.5 K) and the seafloor uptake applies the
  predicted warming times it (1 above freezing, ~G at the freezing point).
- **Logging** (must-fix 3): the per-step `deep ocean:` line carries T_D, the old diagnostic,
  ψ (N/S), T_H (N/S) and their area shares, T_B, T_L, G, H, D, A and the sensitivity.
- Expected effects: the rotation effect may change sign once the formation water sits at the
  freezing point (weaker ψ → deeper H → warmer abyss); evaluate in windows 0–100, 100–300,
  300–1000 Myr. Kept: D = the mean depth of all ocean cells (the review's young-crust depth is a
  possible refinement), area-mean formation temperature.
