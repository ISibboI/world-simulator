# #208 phase 2: independent review of the implementation and results

Reviewer: independent evaluator (read-only). Subject: branch `agent/issue-208-phase2`
(`git diff 5322e16..HEAD -- src`), [results.md](results.md), raw runs in `agent-scratch/runs/`.

**Verdict: ready for PR.** The code is correct and bit-identical at 24 h. The numbers in
results.md reproduce from the raw data. The physical reading holds up. Before opening the PR:
two small wording fixes and three caveats to add (listed at the end). None needs new runs.

## 1. Numbers vs raw data

- `analyse.py main branch` and `analyse.py main-fixed branch-fixed`, rerun: output **identical**
  to full.txt and fixed.txt. `zonal.py main-dump branch-dump 100 200 300`: **identical** to
  zonal.txt. The scripts pair the T/P/C snapshot lines correctly: 51 snapshots per 1000 Myr
  run, 11 per 200 Myr run. The carbon regex only matches the `pCO₂ … bar` line.
- Direct-effect table: all rows match fixed.txt. Equator +4.2 K [3.5, 4.9], poles −6.2,
  gradient 28.7 → 39.1 K, AHT 3.3 → 2.6 PW, ocean at 20°N 1.0 → 0.15, gyres 13 → 7.6 Sv,
  P 2.39 → 2.58, ITCZ swing 22.5 → 14.7°, seafloor sink 72.5 → 50.3 Tmol/yr [−35, −9].
- Full run: pCO₂, global, equator/pole Δ, gradient and ice all match full.txt. Ratios
  1.56/1.92/1.70/1.63 (stated as "1.6–1.9×", fine); every seed [+0.2, +1.2] bar. The ITCZ swing
  narrows by 4.3–8.1°. Closure max 9.1e-14. Runtime ranges match `seconds`. Water lost to space:
  2.45–2.63 vs 2.48–2.61 × 10¹⁷ kg, checked per seed in the logs.
- Hash check: `hash-main` and `hash-branch` (the latter logs
  `Overrode temperature.day_length=24`, applied after the preset; all states show `day 24.00 h`)
  both log `dc7e45feb17f7c23`, `c374bb909924b559`. Confirmed, though only 1 seed × 10 Myr.
- Future run: a fixed 29.4 h day with the start's Sun and CO₂ (as stated), gradient 26.6–27.4 K.
  Confirmed.
- Zonal claims: the ITCZ, dry-belt shift, storm-track shift and dry-land share at 25–35° are
  all confirmed. **Wording:** "poleward of 70°: 0.45 → 0.31 m/yr" is the 70–75° band only. The
  mean poleward of 70° is about 0.30 → 0.19 m/yr.

## 2. Code

- **Bit identity at 24 h: correct.** `ratio = 24/24 = 1.0` exactly, and the history at 4000 Myr
  gives age 0, so 24.0. There are early returns in `eddy_diffusivity_factor`, `hadley_edge`,
  `reference_latitude` and `actual_latitude`. Everything else is multiplication by an exact 1.0:
  `EARTH_ROTATION * ratio`, `friction * ratio`, `heat_transport * eddy_factor`,
  `local_heat_transport * eddy_factor * 2.0 / …` (the factor sits after the first operand, so
  rounding is unchanged), and `eddy_diffusivity * 1.0`. The unit tests and the hash run back
  this up.
- **Mapping direction: correct everywhere.**
  - Forward (actual → reference, then Earth's value): the wind table in `low_level_wind` and
    `surface_wind_stress`, and the eddy fade-outs in climate.rs (`hadley_width` and
    `polar_width` are Earth-calibrated widths, so they are applied to the reference latitude).
  - Inverse (Earth parameter → actual latitude): `subduction_latitude` (30° → 22.25°) and
    `free_air_latitude`.
  - `actual_latitude` is the exact inverse; the test checks the round trip.
- **Coriolis: all uses updated.** These are the climate's thermal wind, the temperature model's
  Ekman `f`, and the gyre `β`. The three `EARTH_ROTATION` constants are merged into
  `rotation.rs`, and grep finds no other 7.292e-5.
- **Gyre friction ∝ Ω: correct as a numerical choice.** It keeps the boundary width r/β on the
  grid, so ψ ∝ 1/Ω exactly (test `gyres_weaken_as_one_over_the_rotation_rate`). Real bottom
  friction does not depend on Ω; the interior Sverdrup transport, which dominates, is physical.
- **Day-length interpolation: correct.** Spot values: 200 Myr → 13.7 h, 1000 → 15.69, 5900 →
  29.41. Before epoch 0 it is clamped to 13.2 h, after today it is linear. The extrapolated
  13.2 h follows from the 3.2–2.46 Ga slope.
- **UI and codec: correct.** `day_length` is appended as float 21 in both `values()` and
  `from_bytes`. `FLOATS` = 22 feeds `BYTES` and the count offset, and the codec `VERSION` is
  bumped from 17 to 18. The row uses `value()` (NaN-safe). The log line `| day {:.2} h` sits at
  the end of the temperature line, and analyse.py's optional group parses it.
- **Wiring:** `Climate::set_rotation` is called in `update_water_cycle` from
  `temperature.rotation()`, so the water cycle uses the same Ω as the temperature update.
  Nothing is stored in the state (the rotation derives from the time), so resuming needs
  nothing extra. Only `Start::apply_sun` (via `Parameters::new`) switches the history on. The
  default `TemperatureParams` keeps a fixed 24 h, so tests and other callers are unchanged.
- **No bugs found.** Rotation dependences that were not mapped (minor, optional):
  - `thermal_wind_equator` (10° fade of the geostrophic balance): the equatorial deformation
    radius scales as Ω^(−1/2), so ~7.4° at 13.2 h.
  - The latitude pattern of the ocean albedo (P₂, partly Earth's cloud belts) and the sea-salt
    latitude in aerosol.rs (already a caveat) are still Earth's.
  - The 18-band EBM diffusion scales the tropical Hadley transport by Ω^(−4/5) like the eddies.
    The plan review asked for this to be documented; results.md does not say it yet.

## 3. Physical interpretation

- **Seafloor-weathering feedback: verified, but model-specific.** The bottom water is the
  annual-mean SST of ocean cells poleward of a fixed `deep_water_latitude` = 55°
  (planet.rs `deep_water_cells`; floored at −1.8 °C in carbonate.rs). From the logs (window
  means over 8 seeds):

  | run | window | bottom water main | branch |
  |---|---|---:|---:|
  | fixed CO₂ | 20–300 Myr | 17.3 °C | 12.1 °C |
  | full | 100–300 Myr | 3.9 °C | 2.5 °C |
  | full | 300–1000 Myr | ~3.1 °C | 1.2 °C (min seed 0.3) |

  - With 92 kJ/mol, −5 K gives ×0.51. The sink actually falls ×0.69, so the other factors
    (uptake caps, alteration depth) damp it.
  - In equilibrium the seafloor sink returns to the sources in both runs (7.4 vs 7.8 Tmol/yr at
    600–1000 Myr), so the higher pCO₂ is what restores it. The chain is right.
  - Two qualifications:
    1. The 1.6–1.9× pCO₂ and the +2–4 K global warming hinge on bottom water = mean SST
       poleward of 55°. That is more polar-weighted than e.g. Krissansen-Totton et al. (2018),
       who tie deep water to the global mean temperature.
    2. In the branch the bottom water already approaches the −1.8 °C floor after 300 Myr, so
       the feedback will saturate in a colder mid-run.
- **Ocean heat transport at 20°N (1.0 → 0.15 PW): the explanation is right, the metric
  exaggerates it.**
  - 19.47° (the band interface) maps to reference 26.25°. There Earth's trade stress is about
    a quarter of that at 19.5°, and f is 1.82× larger, so the Ekman mass flux is ~15% of
    main's.
  - In addition, the subduction temperature is the winter SST of the band holding the
    subduction latitude (22.25° → band 19.5–26.4°). That band is adjacent to the interface, so
    ΔT across 19.5° is nearly zero by construction. This is a grid artefact on top of the
    physics.
  - The subtropical cells' transport peak moves to ~13°. A fixed-latitude diagnostic
    overstates the collapse; suggest calling it "at 20°N" and not "nearly vanishes" in the PR.
- **Gyres ×0.58 at 13.2 h:** consistent with Sverdrup 1/β (×0.55). The future 29.4 h run gives
  20 vs 12 Sv at t = 0 (×1.67, not ×1.22). Part of this is the wind belts moving into other
  basins, and the max-|ψ| metric is basin-sensitive. Harmless; no instability.
- **Gradient +10 K, tropics warmer, poles colder, global mean unchanged at fixed CO₂:**
  plausible. The direction and rough size match idealised GCMs: Kaspi & Showman 2015, and a
  larger equator–pole contrast at faster rotation in Spiegl et al. 2015. GCMs also show small
  global-mean changes from cloud and humidity responses that the EBM cannot produce; state
  this.
- **ITCZ swing narrows:** the direction agrees with Faulk, Mitchell & Bordoni (2017; the
  ITCZ's poleward extent shrinks with faster rotation). The model's mechanism (the MSE maximum
  under weaker diffusion) is not isolated; fine as is.
- **Ice 0.4 → 2.6–2.8%:** consistent with ~3 K colder poles. The cell dumps show the extra ice
  cells are nearly all ocean (sea ice), not land. No snowball tendency within 1000 Myr. The
  mid-run (16–18 h, lower CO₂) is not covered.
- **Precipitation:** a wetter ITCZ and storm track with stronger subtropical P−E deficits is
  plausible (steeper q gradient under Clausius–Clapeyron offsets the smaller D). The drier
  polar caps partly come from the linear mapping, which widens the polar eddy fade-out in
  actual latitude (15° reference ≈ 19° actual). That is a consequence of the stretch, not a
  derived scaling.

## 4. Before the PR

Required (text only):

1. results.md: correct the "poleward of 70°" precipitation numbers (0.30 → 0.19 m/yr mean;
   0.45 → 0.31 is the 70–75° band).
2. Caveats: add that the EBM's band diffusion scales the Hadley transport like the eddies
   (asked in the plan review). Add that the near-zero OHT at 19.5° partly comes from the
   subduction band becoming adjacent to that interface (ΔT ≈ 0), and that the STC peak moves
   to ~13°.
3. Caveats: say that the pCO₂ ×1.6–1.9 and the +2–4 K hinge on the bottom water diagnostic
   (annual-mean SST poleward of a fixed 55°). Note that it nears the −1.8 °C floor in the
   branch, so the feedback saturates in a colder planet.

Optional:

- Scale `thermal_wind_equator` by Ω^(−1/2).
- Map the sea-salt and cloud-albedo latitude patterns.
- Run one seed to ~2000 Myr (16–18 h) for the ice minimum and maximum the plan review asked
  for.
- Run one seed with a Hadley exponent of −1/3.
- Report the peak ocean heat transport instead of the value at 20°.

Decisions for Sebastian:

- The start day of 13.2 h ± ~2 h (Eulenfeld & Heubeck give ~13 h at 3.2 Ga, which would mean
  ~11 h at the start), and leaving out the Proterozoic resonance stall.
- Whether the bottom-water diagnostic, which now couples rotation into the carbon cycle, is
  acceptable as is.
- A follow-up issue for the pressure dependence of D (∝ p) at 7–10 bar, which may matter more
  than rotation at the start.
