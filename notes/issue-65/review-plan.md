# Review of notes/issue-65/plan.md (tropical band coupling), 2026-12-10

I reviewed against HEAD 117a9d2, `src/temperature.rs` and `src/rotation.rs`. The uncommitted
implementation in the worktree was only glanced at; it follows the plan. Verdict: **sound, go
ahead after the "should fix" items.** I found no blocker. Zero-sum, booking and stability all hold
for the default configuration. The main open points are what the coupling target means physically
and the evaluation criteria for requirement (4).

## Verified (no action)

- **Zero-sum:** Σ_c w_c Σ_s f_s k(T̄_b − T_s) = 0 holds because land_fraction, ocean_fraction and
  lake_fraction sum to 1 (ocean_fraction = 1 − land − lake, l. 954). The coarse cells count with
  equal weight, as everywhere else in the model (`cell_area`, `band_area`). With
  `open_water_lakes = false`, lake_fraction is 0 (lake_cells is only counted when lakes are open
  water, l. 864), so no flux goes to a lake column that is never stepped.
- **Booking:** each surface receives its whole explicit F.
  - Land: F sits in the numerator of the implicit step, so C ΔT = dt(… + F − D T_new). There is no
    clamp.
  - Open water: the enthalpy update `next = c(t − freezing)` books F, including when the water
    freezes. Only the *returned surface temperature* is clamped (`t.max(freezing)`), not the
    enthalpy.
  - Ice: `enthalpy += dt(forcing − damping·t + currents)` books F in full, even when `t` is clamped
    at `melting`.
  - The only leak is the existing `enthalpy.max(limit)` cap at max_ice_thickness (see minor 3).
- **Stability (explicit F, implicit own damping D):**
  - For a surface's own mode, the gain is (1 − xk)/(1 + xD) with x = dt/C. This is stable for any
    C when D ≥ k.
  - D = b + local + exchange. `local` = coupling·n = 0.05·2/(3·s²)·6 with s ≈ 0.075 rad (2562
    coarse cells). That gives ≈ 35 W/m²/K today and ≈ 22 W/m²/K at a 13.2 h day (eddy factor
    1.82^−0.8 = 0.62), so D > 13 everywhere at the defaults.
  - Land: xk = 13·164 375 s/1e7 = 0.21. Mixed layer: 0.01.
  - Lakes: stable for any depth by the D ≥ k argument. The coupled checkerboard mode needs only
    x(k − b) < 2, i.e. C_lake > 9e5 J/m²/K (≈ 0.2 m), and that mode is irrelevant for a small lake
    fraction anyway.
  - Ice (C = 0): the fixed-point gain is k/(cond + D) ≈ 13/24 < 1. See minor 2 for the
    non-default case.
- **Width:** `reference_latitude`/`actual_latitude` give a half weight at the edge 30°·(Ω/Ω₀)^−½:
  25/35° today and 18.5/27.9° at 13.2 h, as stated in the plan.
  `tropical_coupling_weight(ref)` = clamp((35 − |ref|)/10) is consistent with
  `free_air_shift`/#255.
- **#33 free-air shift:** `previous_free_air_excess = band free air − annual coarse land`
  (l. 1558). The coupling warms the coarse land, so the shift shrinks by itself. This is no double
  count.

## Should fix

1. **The coupling target and #33 use different "free tropospheres".**
   - The plan relaxes to the *area mean of all surfaces*. The model already defines the tropical
     free troposphere as the band **SST**, with only a 5% weight for all surfaces (`AIR_SHARE`,
     l. 1527–1548, #33).
   - Physically, WTG/convective quasi-equilibrium sets the free troposphere from the convecting
     (ocean) boundary layer (Sobel & Bretherton 2000; Emanuel et al. 1994). In a land-heavy band
     the area mean drags the target down: a band with 40% land at −10 K has a target 4 K below the
     SST, so the land sees only ~60% of the intended forcing.
   - Fix while keeping exact zero-sum: let each surface use its own conductance and weight the
     target by it, T̄_b = Σ w_c Σ_s k_s f_s T_s / Σ w_c Σ_s k_s f_s, with F_s = k_s w_c(T̄_b − T_s).
     This is zero-sum for any k_s.
   - Physical basis for k_sea > k_land: the sea–air exchange includes the latent/moist-static-energy
     coupling, ρ L C_E U ∂q*/∂T ≈ 1.2·2.5e6·1.2e-3·5·1.1e-3 ≈ 20 W/m²/K at 28 °C. That gives
     k_sea ≈ 33 against k_land ≈ 13 (dry). Lakes take the sea value.
   - This puts the target near the band SST, consistent with #33. It is physics, not tuning. If you
     keep equal k, say explicitly in the notes that the target is not the #33 free air, and why.
2. **The justification of k needs to state what T is.**
   - The plan calls the land temperature "the air column" (C = 1e7 ≈ the whole atmospheric
     column). Yet k is a *surface–air* conductance (LW 4σT³ + bulk sensible).
   - Coherent version: the free troposphere is held by WTG (gravity-wave adjustment over hours,
     i.e. an effectively infinite conductance). Each surface reaches it through its boundary layer
     in series, so the surface-layer conductance limits the exchange and k ≈ LW + sensible.
     Write this series argument into the notes.
   - Give the plausible range, not just the point value:
     - over land: C_H 1–5e-3 (rough, unstable daytime desert), U 3–6 m/s;
     - LW: an air emissivity of ~0.8–1 gives 4.7–5.8;
     - result: k_land ≈ 8–25.
   - Cite the probe's flat response (−3.6 K at 10, −2.4 K at 20), so the choice of 13 visibly does
     not decide the result.
   - The current docstring cites Garratt for C_H 1.2e-3. That is the neutral, over-sea value; over
     land it is a lower bound.
3. **Requirement (4) has no acceptance criterion in the evaluation.**
   - The test planet checks a mid-latitude continent. The 8-seed evaluation lists only tropical
     metrics and global shares.
   - Add: the January–July range of lowland at |lat| 35–60°, the interior cells (≥ 1 coarse cell
     from the coast) and the Köppen C/D/BW shares poleward of 35°. Pre-state a tolerance, e.g.
     |Δ seasonal range| < 1 K, judged as non-inferiority rather than "no conclusion from
     p > 0.05".
   - Also state an expected range for the **tropical** seasonal cycle. Earth's dry interiors at
     15–25° have 10–20 K. The probe's 14.5 → 9 K at k = 10 risks over-damping the subtropical
     deserts, which matters for the Köppen classes and snow on plateaus. Report it against that
     range.
4. **Correct the claim "does not change the band's heat, so the 1-D meridional transport … stay as
   they are".**
   - The band's *energy* is conserved. Its *area-mean temperature* (`band_temperature`, l. 1324,
     which drives `meridional_transport` and the OLR) is not: the land (C = 1e7) warms ~20× more
     per joule than the mixed layer (2.09e8) cools. The band mean T therefore rises, and with it
     the band OLR and the poleward export.
   - This is physical (energy is redistributed), but the notes and docs should say so. It is also
     part of why the global mean moves (−0.2 … −0.7 K in the probe).
5. **The model-level conservation test is tautological.**
   - "Accumulated fluxes sum to zero per band" re-checks the same arithmetic as the
     `tropical_coupling_residual` diagnostic. It does not test the *booking* into the surfaces,
     which is the actual risk.
   - Instead: on a test planet, turn off insolation, OLR (radiation_a = radiation_b = 0), band and
     local transport, in-cell exchange and currents. Mix land, sea, lake and some ice cells in the
     tropics. Assert that the band heat content stays constant over a year to ~1e-10 relative.
     - Band heat content: Σ f·C_land·T_land + f_ocean·enthalpy_ocean + f_lake·enthalpy_lake, plus
       the latent heat of the ice.
   - This exercises the land step, the open-water, freezing and ice branches, and is exactly the
     check #265 will need.

## Minor

1. **Equal cell areas:** "exactly zero" holds in the model's bookkeeping. The icosphere cells
   actually vary in area by about ±10% (the pentagons are smaller). The #265 tracker must use the
   same equal weights as the coupling, or the coupling will show a spurious residual. Note this in
   the docs.
2. **The ice stability margin depends on the grid:** the gain k/(cond + D) exceeds 1 when D < k.
   That needs a coarser temperature mesh (`coarse_subdivisions` 3 gives local ≈ 9 today and ≈ 5.5
   at 13.2 h) together with thick tropical ice (cond = 2/h ≈ 0.2), i.e. a snowball on a coarse
   test mesh. Add a `debug_assert!`/test that b + local ≥ k on the coupled cells, or cap the
   explicit k at D.
3. **The ice cap leaks:** `enthalpy.max(limit)` at max_ice_thickness discards coupling flux that
   cools ice already at the cap. This is a pre-existing sink and is relevant only for tropical sea
   or lake ice, such as a snowball or lakes on high tropical plateaus. List it for #265 and don't
   claim the run is free of sinks.
4. **The other horizontal terms are not exactly zero-sum, contrary to the plan's #265 wording ("one
   more internal term … like the others").** They are implicit in each surface's own temperature
   and explicit or Gauss–Seidel in the partner's:
   - the in-cell exchange (the ocean and lake steps use the already-updated `self.land`);
   - the local 2-D diffusion.

   Reword the sentence, or open a follow-up for #265.
5. **The in-cell exchange and the coupling overlap partly:** both represent atmospheric mixing. In
   coastal tropical cells the land gets k_exchange·f_ocean + k_coupling. That is acceptable (the
   in-cell ocean is close to the band SST), but mention it.
6. **The taper rationale:** WTG in the strict sense holds in the deep tropics (≲ 15–20°). The
   flatness up to the Hadley edge is better cited to Held & Hou (1980) (weak gradients inside the
   angular-momentum-conserving cell). The 25–35° taper is fine. Note that it uses geographic
   latitude, not the seasonal thermal equator, which the ±5° spread covers.
7. **Division guard:** a band with Σw = 0 (the implementation returns 0) is fine. Make sure a band
   with a tiny Σw (e.g. 1e-6 at the taper end) is not numerically noisy. It isn't, since the
   target is a convex mean.
8. **Statistics:**
   - The sign-flip test with 8 seeds is exact, with a minimum two-sided p of 2/256 ≈ 0.008. Average
     the 6 snapshots *per seed first* and test the per-seed means; don't pool snapshots.
   - With ~10 metrics, apply Holm or label the side effects as descriptive.
   - The main effect (the gap) needs no test; report its per-seed range.
   - The pairing weakens over 1000 Myr through the carbon cycle (weathering → pCO₂ → erosion). The
     test stays valid, only with less power.
9. **Test 4 (k = 0 bit-identical):** with the current implementation, k = 0 gives w·k = 0, so the
   exchange is `0·(air − t)` = ±0.0 added to the forcing. That is bit-identical except for
   NaN/inf temperatures, so this is fine. Keep the test.
