# #141 option 1: ridge crust thickness from the spreading rate

Sebastian chose option 1 of [options.md](options.md) ("do 1", 2026-12-05).

## Law

`tectonics::ridge_crust_thickness(rate, mantle_excess)` (m), with `rate` the full spreading rate
in cm/yr and `mantle_excess` in K:

    H = H_melt(ΔT) · (1 − exp(−rate / 1 cm/yr))
    H_melt(ΔT) = max(0, 7 km + 80 m/K · ΔT)

**Rate term.** Conductive cooling truncates melting at slow spreading (Reid & Jackson 1981;
Bown & White 1994: thinning below ~2 cm/yr; Dick et al. 2003: ultraslow ridges, < ~1.2 cm/yr,
are thin and partly amagmatic). The term gives:

| full rate (cm/yr) | 0.5 (model minimum) | 1 | 2 | 3 | ≥ 5 |
| --- | --- | --- | --- | --- | --- |
| H (km) | 2.8 | 4.4 | 6.1 | 6.7 | 7.0 |

The scale is 1 cm/yr, not options.md's 0.7. The plan review pointed out that 0.7 lies on the
thick side of the data:
- Gakkel Ridge: ~2–3 km at 0.6–1.3 cm/yr (Jokat et al. 2003, *mem.*);
- SW Indian Ridge: ~4–5 km on average at 1.4 cm/yr;
- Bown & White: 6.3 ± 0.9 km above 2 cm/yr.

Since spreading needs ≥ 0.5 cm/yr (`min_spreading_rate`), new crust is ≥ 2.8 km, thicker than
the deepest alteration (2 km).

**Melt term.** ~+1 km per 10–15 K near ambient (McKenzie & Bickle 1988, *mem.*); ΔT is 0 until
#208 phase 3. Phase 3 may also shorten the rate scale with ΔT (a deeper melting onset is less
affected by surface cooling).

## Changes

1. **Crust and tectonics.**
   - `crust.rs`: the law; `new_ridge_crust(time, thickness)`. `new_oceanic_crust(time)` stays
     7 km, the reference: the initial ocean, `COMPENSATION`, tests.
   - `boundaries.rs`, spreading gap fill: thickness from the `opening` already computed there,
     with the ledger's `NewSeaFloor` recording the actual mass.
   - Open sea floor without a measured opening (second site) and the degenerate restart keep
     7 km.
2. **Area of new sea floor.** `GapStatistics` gets `new_sea_floor_area` (cells, all sites), and
   `new_crust_by_rate` holds area instead of mass.
   - `TectonicDrivers` gets `new_sea_floor_area` (m² so far).
   - The carbon cycle's seafloor uptake uses the area rate, not mass / `NEW_CRUST_AREAL_MASS`.
   - Ridge degassing and the slab's carbon per kg stay mass-based: ridge CO₂ scales with the
     melt, and carbon per kg of crust is what subducts.
   - `CarbonState` gets `new_sea_floor` (m²/yr).
3. **Reduced gases and O₂ (#202).** The escape gets the new crust as 7 km-reference-equivalent
   mass (area × `NEW_CRUST_AREAL_MASS`). Serpentinization H₂ and seafloor oxidation are then per
   m² with unchanged parameter values; the serpentinite share per rate bin is area-weighted.
4. **Ridge magma** (`activity.rs`): `opening × ridge_crust_thickness(rate, 0)` for ridges only;
   rifts keep their share of normal crust.
5. **Alteration cap (#241).** `min(d_alt, H)` is kept. New crust is ≥ 2.8 km, because spreading
   needs ≥ 0.5 cm/yr, so the cap binds only on crust thinned later. The existing
   `thin_steps` / warning reports it.
6. **Diagnostics.** The "gaps filled" log line gets the mean thickness of the new sea floor and
   the shares thinner than 5 km and 2 km.

**Not changed.**
- `COMPENSATION`: thinner crust lies deeper by isostasy.
- The 12 km oceanic classification.
- The subduction erosion floor.
- Anything in `presets.rs` or `initial_sediment.rs` (open PR #250).

## Evaluation

Barren, 8 seeds × 1000 Myr, cell dumps every 100 Myr, against main a6e7c17. Report:
- oceanic thickness percentiles, overall and for young crust by the nearest ridge's rate;
- mean new crust thickness, sea level, land fraction;
- seafloor uptake, serpentinization H₂, pCO₂, temperature;
- plate metrics (ocean age, ridge rates);
- carbon and mass closure, runtime.

Expected (with the 1 cm/yr scale): mean new crust about −1%, sea level ~−10 m, all else within
seed noise.

## Plan review (independent, short)

Sound, no break in mass or carbon closure. Its points and what was done:
1. Smooth the area rate like the mass rate: done, `Rates::ridge_area`.
2. `slab_carbon` mixes per kg of 7 km crust (first step) and per kg of actual crust (running
   update): documented. The effect is ≤ 0.5%.
3. The ridge magma rate is in cm/yr, and rifts should not be thinned: done, ridge branch only.
4. "≥ 3.6 km" holds only for the default `min_spreading_rate`: documented. The law goes to 0
   only as the rate does.
5. The 0.7 cm/yr scale was thick-side: changed to 1 cm/yr.
6. Outdated doc strings (bins in kg, `warn_thin_alteration`, the 7 km in
   `seafloor_max_areal_carbon`): fixed.
7. Build the crust once for the ledger, the area and the insert: done.
8. Tests with area and mass diverging: added (carbon), plus a unit test of the law.
