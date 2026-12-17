# Review of the phase-2 plan (day length by tidal braking, rotation scalings)

Reviewer: independent agent, read-only review of `plan.md` against the code in `src/` (as of the
branch's base) and the literature, checked where possible.

**Verdict: go with changes.** The design is sound: day length as a time-derived input, like
the Sun; one documented scaling per quantity; Ω entering the Ekman, Sverdrup and thermal-wind
physics directly; an exact identity at 24 h. The required changes below fix citations, one of
which mis-attributes the oldest anchor, and make the latitude mapping and the evaluation
precise. Nothing needs rework.

## 1. Day-length history

- **3.2 Ga anchor: wrong attribution (required).** 15.17 ± 0.65 h is Farhat et al.'s (2022,
  A&A 665 L1, Table 3) value for the Moodies tidal rhythmites of **Eriksson & Simpson (2000)
  and de Azarevich & Azarevich (2017)**. It is not from Eulenfeld & Heubeck. Farhat derived it
  from a lunar semi-major axis of 46.45 R⊕. **Eulenfeld & Heubeck (2023, JGR Planets,
  doi:10.1029/2022JE007466)** reanalysed the same Moodies bundles and get ~70% of today's lunar
  distance and a day of **~13 h** at 3.2 Ga. They also note that a 21 h resonance would change
  that estimate. (Also, a 2022 paper cannot "recompute" a 2023 one.) Keep 15.2 h, which is
  consistent with Farhat's tidal model and the 2.46 Ga point, but cite it correctly and state
  that the 3.2 Ga value is uncertain (~13–15 h). Then call the 13.2 h start "an extrapolation
  with an uncertainty of ±2 h". A 13 h anchor at 3.2 Ga combined with 17 h at 2.46 Ga would
  extrapolate to an implausible ~9 h at 4.0 Ga. That supports the choice of the
  Farhat/Eriksson value as the anchor, and the plan should say so.
- 2.46 Ga, 16.98 ± 0.50 h: this is Farhat's model-consistent recomputation of Lantink et al.
  (PNAS 2022; their headline figure is ~17 h). Say "as given by Farhat et al. 2022 Table 2", and
  date Lantink to 2022.
- 1.4 Ga, 18.7 h (Meyers & Malinverno 2018) and 0.5 Ga, 21.8–22.0 h (Luoyixi, Alum): correct.
  Elatina: Williams' own figure is 21.9 ± 0.4 h. Farhat's recomputation gives 22.27 ± 0.23 h
  (and Sonett & Chan give 20.56 h). The words "agree" are fine for this.
- Future +2.85 h/Gyr (29.4 h at 5.9 Gyr): plausible and conservative. Today's
  ~2.3 ms/century (≈6.4 h/Gyr) is anomalously high (near-resonant ocean dissipation), and the
  torque falls as a⁻⁶. Farhat et al. do not model the future, so present the value as a choice
  and do not attribute it to them. Its effect is small: ratio 0.82, D × 1.17, φ_H ≈ 33°.
- **No resonance stall: agreed.** Fix the citation (required): the review is **Laskar,
  Farhat, Lantink, Auclair-Desrotour, Boué & Sinnesael (2024, Sedimentologika)**, "Did
  atmospheric thermal tides cause a daylength locking in the Precambrian? A review on recent
  results". "GCMs give a resonance too weak to lock" is contested: Wu et al. (2023, Sci. Adv.)
  argue that a lock is possible. Write "debated; the robust cyclostratigraphic points do not
  require it" instead of a firm negative. The Mitchell & Kirscher (2023, Nat. Geosci.) citation
  is correct.
- Solar vs sidereal day: ratio = 24 h/day with Ω₀ = 7.292e-5 is fine. The paleo values are
  solar LOD, and the ≤0.3% difference is negligible.

## 2. Scaling laws

- **D ∝ Ω^(−4/5): defensible.** Confirmed in Vladilo et al. (2015, ApJ 804, 50; eq. 23 of the
  arXiv version). Their ESTM matches GCMs for Ω ≳ 0.3 Ω₀, and the Ω^(−2) law does not. Every
  ratio in this plan (0.82–1.82) lies in that range. Caveats to state in the notes:
  - D in this model is total atmospheric transport. That includes the Hadley cell and latent
    heat, which are not baroclinic eddies, so applying one exponent to all of it is an
    approximation.
  - Vladilo's D also scales with pressure (∝ p c_p/m²). The 10 bar start uses Earth's D today.
    Mixing that in is out of scope here, but it is a larger effect than rotation and deserves
    its own issue (optional suggestion).
- **Same factor on the moisture eddy diffusivity: consistent.** The same eddies carry heat and
  moisture. There is no double count: the EBM's D does not take a latent-heat transport from the
  water cycle (I checked: none is passed). The water cycle's transport inside the Hadley cell
  goes by the table winds, not K, so K × Ω^(−4/5) affects only the extratropics, as it should.
- **Hadley edge ∝ Ω^(−1/2): defensible, but the citation is wrong (required).** Ω^(−1/2) is the
  theory of Held (2000) / Vallis (QG two-layer model). In idealised GCMs it is the **winter,
  descending edge of the solsticial cell** (Hill, Bordoni & Mitchell 2022, JAS, "Toward a unified
  theory for the Hadley cell descending and ascending edges"; the ascending edge goes as
  Ω^(−2/3)). **Mitchell & Hill (2021, JAS, "omega governor")** find instead a weaker ≈Ω^(−1/3)
  for the cell width and strength. Cite both and keep Ω^(−1/2) as the central choice. Note the
  sensitivity: at 13.2 h the edge is 22.2° (−1/2) or 24.6° (−1/3). Optionally, a one-seed
  sensitivity run with −1/3.
- **Latitude mapping: sensible, but state its direction (required).** The table, the eddy
  fade-out (`hadley_width`, `polar_width` in `climate.rs` ~l.765) and `surface_wind_stress`
  need geographic → reference latitude (φ·30/φ_H, then linear to 90°). This is applied **after**
  `circulation_latitude` and keeps its sign. `subduction_latitude` and `free_air_latitude` are
  parameters in reference latitude, so they need the **inverse** mapping (reference →
  geographic; 30° → φ_H) at both uses: the Ekman cut-off at `temperature.rs:1092` and the
  `subduction_band` at :1108; the 15° fade in `free_air_shift`. Spell this out, so that nobody
  maps the parameters forwards (which would widen them). Implement the mapping once, as
  `Rotation::reference_latitude` / `geographic_latitude`, and keep `zonal_mean_wind` itself
  unchanged, so that the aerosol stays untouched.
  - The mapping is continuous with a kink at φ_H. The storm-track check (50° → 44.8° at
    13.2 h) is right.
  - With fixed table speeds, compressing the trades raises ITCZ convergence by 30/φ_H (×1.35).
    That is physically in the right direction, but expect a sharper ITCZ rain peak. Name it as
    an expected result.
- **Gyre friction r ∝ Ω: justified,** as a numerical choice, not physics.
  - `gyre_friction` is documented as setting the western boundary width r/β to the grid. With
    β ∝ Ω, a fixed r would make the boundary layer narrower than a coarse cell at fast rotation
    (noise or under-resolution).
  - Consequence: the whole matrix in `ocean.rs::solve` scales by Ω, so ψ = ψ₀(curl τ)/ratio
    exactly. State this; it is a good unit test.
  - The matrix is rebuilt at every solve, so there is no caching problem.
- Ekman: f with the real Ω and `equatorial_friction` fixed is fine. The equatorial blend band
  narrows by 1/ratio, which is physical. Ekman and gyre heat transports both go ∝ 1/Ω, ×0.55 at
  13.2 h, on top of D × 0.62. Say so in the expected results, because this is the largest
  combined cut in tropical-to-subtropical transport.
- Not double-counted, nothing important missing:
  - ITCZ: an MSE maximum with a ±30° window is fine.
  - free_air_latitude: covered.
  - local diffusion: covered.
  - aerosol sea salt (`aerosol.rs:294`, geographic latitude with a global normalisation set at
    construction): leaving it unchanged is acceptable and documented. Mapping it as well would
    be more consistent but needs care with `salt_mean`. Optional.
- **Web math (required, small).** `ratio.powf(-0.8)` must be `crate::math::powf`; Clippy
  enforces this. `sqrt` is IEEE-exact, so Ω^(−1/2) can use it. Correct the plan's remark that
  "no transcendental math" applies only to the day-length interpolation.

## 3. Bit identity at 24 h

The approach is sound:
- `24.0/24.0 == 1.0` exactly, and an explicit early return for `ratio == 1.0` is needed:
  `φ*30/30` is not always exact in floating point. Also guard the gyre friction product and
  `2Ω` with the same early return, or compute Ω as `EARTH_ROTATION * ratio` (×1.0 is exact).
- Verify that `--set temperature.day_length=24` is applied **after** the `Start` preset sets 0.
  Otherwise the hash test silently tests the history.
- The web version must run the same preset path.
- Hash test against main: good. Add `Rotation::PRESENT` unit tests for each function, plus
  the gyre ψ ∝ 1/ratio test.
- Nothing is stored in the state, since the rotation derives from the time, so a resume from a
  snapshot needs nothing extra.

## 4. Risks and evaluation

- **Snowball / instability.** At the start the climate is warm (10 bar), so the risk lies in
  the mid-run (~1–2 Gyr in, ~16–18 h, D × 0.8) as CO₂ falls under the faint sun. Lower D makes
  EBM ice edges more stable, not less (weaker small-ice-cap instability), but at the same
  global mean it gives colder poles and more polar sea ice. Report the ice-fraction time series,
  and its minimum and maximum per seed.
- **Carbon cycle.** Warmer, wetter tropics with a sharper ITCZ raise weathering at a given CO₂,
  so the thermostat will lower pCO₂ and partly cancel the direct signal over long runs. The
  1000 Myr branch-vs-main comparison mixes the two (required to separate them):
  1. Add a direct-effect comparison: the same seeds over a short window (the first snapshots,
     before pCO₂ diverges), or with the CO₂ held fixed if a switch exists. Show 13.2 h vs 24 h
     zonal T and P profiles.
  2. Then the long run, with paired seeds, reported as mean ± spread of the paired
     differences: runs are chaotic, so single-seed differences are noise.
- **The future end is not covered (required, cheap).** 1000 Myr spans only 13.2→15.6 h. Add
  one short check at a fixed `day_length=29.4`, or one seed to 5900 Myr, to confirm stability
  at ratio < 1 (D × 1.17, wider cells, φ_H 33°, so the reference mapping stretches).
- Runtime: negligible (a few pow calls per update).
- Expected-results text: φ_H = 22.2° and D × 0.62 are computed correctly.

## Required changes

1. Fix the 3.2 Ga attribution (Eriksson & Simpson 2000 / de Azarevich & Azarevich 2017 via
   Farhat 2022). Cite Eulenfeld & Heubeck 2023 (~13 h) as the low alternative. Give the
   start's uncertainty.
2. Fix the stall-review citation (Laskar et al. 2024, Sedimentologika). Soften the GCM claim
   (Wu et al. 2023 disagree).
3. Fix the Hadley citations (Hill, Bordoni & Mitchell 2022 for the descending edge ∝ Ω^(−1/2);
   Mitchell & Hill 2021 give ≈Ω^(−1/3)). State the sensitivity at 13.2 h.
4. Specify the mapping's direction: forward for the table, fade-out and stress; inverse for
   `subduction_latitude` and `free_air_latitude`. Use one helper, and leave `zonal_mean_wind`
   unchanged.
5. Use `math::powf` for Ω^(−4/5).
6. Evaluation: add the direct-effect (fixed-CO₂ / early-window) comparison and paired-seed
   statistics, plus one future-end stability check.
7. Verify the order of `--set` after the preset, so that the 24 h hash test is meaningful.

## Optional

- A one-seed sensitivity run with a Hadley exponent of −1/3.
- Map the sea-salt latitude too (keeping Earth's normalisation), or document why not.
- Merge the three `EARTH_ROTATION` constants (temperature, climate, ocean) into `rotation.rs`.
- A follow-up issue: the pressure dependence of D (Vladilo: ∝ p) for the thick early
  atmosphere.
- Note in the docs that the Hadley transport inside D is scaled like the eddies (an
  approximation).

Sources checked: Farhat et al. 2022 (arXiv 2207.00438, Tables 2–3); Eulenfeld & Heubeck 2023
(arXiv 2207.05464); Vladilo et al. 2015 (arXiv 1504.07474); Hill, Bordoni & Mitchell (arXiv
2112.07731); Mitchell & Hill 2021 (JAS, omega governor); Laskar et al. 2024 (Sedimentologika).
