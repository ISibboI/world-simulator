# #251: weathering laws at bar-level CO₂ — research report

Question: are the model's weathering laws plausible from ~0.1 to ~10–100 bar of CO₂? This covers
the land law (CO₂ power, Arrhenius, runoff, supply limit) and the seafloor law (r^0.23, bottom-water
Arrhenius, alteration-depth cap). They control the early drawdown from the 7.2 bar (model reading)
start of #250.

Sources are marked: **[web]** means checked in this session (abstract, record or full text found
online). *mem.* means from memory and not checked; numbers marked *mem.* are good to a factor of
~2 at best. Physics framing: an Earth-like planet, not Earth; barren first; no tuning.

## 0. Short answer

**The laws are plausible over the range the model visits (7 → ~1 bar in the first ~500 Myr). No
change is proposed.**

- **Land (barren: `r^0.3`, not the `r^0.5` in the issue text).** The barren preset has used
  `r^0.3` since #154. This sits between the two physical limits:
  - the kinetic acid branch: rate ∝ a_H+^n with n ≈ 0.5, and open-system soil water has
    [H⁺] ∝ pCO₂^0.5, so rate ∝ r^0.25 (n = 1 gives r^0.5);
  - the thermodynamic limit: C_eq ∝ pCO₂^0.316 (Winnick & Maher 2018; Graham & Pierrehumbert
    2020).

  The supply limit `w_sup (1 − e^{−w_kin/w_sup})` is the standard West (2012) / Foley (2015)
  form. In the runs, land is supply-limited at the start (intensity 0.9–1.0) and still 20–50%
  limited at 1 bar. It is only ~15–20% of the sink. **Its exponent hardly matters for the
  drawdown.**
- **Sea floor (`r^0.23`, E = 92 kJ/mol, cap).** This is the sink that matters: ~85–90% of the
  drawdown.
  - r^0.23 is the pH law of basalt alteration (Brady & Gíslason 1997) written in pCO₂ for a
    calcite-buffered ocean. In that ocean [H⁺] ∝ pCO₂^~2/3, so r^0.23 ≈ [H⁺]^0.35, inside the
    γ = 0–0.5 range Krissansen-Totton et al. (2018) sample for the pH dependence (*mem.* for
    the range).
  - The lab pH dependence of basalt and its minerals is measured down to pH 2–3, so a pore-fluid
    pH of ~5 at 7 bar is not an extrapolation of the kinetics.
  - The uptake per m² at 1 bar (2.4 × 10⁶ mol/m², ~0.8 mol/kg in the altered top km) lies
    within the Archean greenstones' range: 2.0 × 10⁶ at Marble Bar / North Pole (3.46 Ga) and
    1.2 × 10⁷ at Cleaverville (3.2 Ga).
- **What stays uncertain is the steady state, not the shape.**
  - The effective CO₂ sensitivity of the sea floor in the runs is ~0.9 (0.23 from the law plus
    ~0.7 through the bottom-water warming).
  - The plausible pure-CO₂ exponent range 0.16–0.33 moves the ~500 Myr level from ~1.1 bar to
    ~2 bar or ~0.45 bar (§4 estimate).
  - The factor-3 uncertainty in today's seafloor uptake u₀ alone moves it about ×3.
  - Krissansen-Totton et al. (2018) have 0.006–0.6 bar at 4.0 Ga (2σ) with a different start and
    no supply limit.
- **The cap is what bounds the law at higher CO₂ (10–100 bar).** All sources agree that the
  carbonatable cations of the altered crust limit the sea floor there, not kinetics (Sleep &
  Zahnle 2001; Kite & Ford 2018 *mem.*; CarbFix: >95% of injected CO₂ mineralised in basalt
  within 2 yr, Matter et al. 2016 *mem.*). The model's cap is that limit. Its depth law is #240's
  invented, documented law and is not reopened here.

## 1. The model as it is (main f457382)

| Sink | Law | Default (barren) |
|---|---|---|
| Land | `w = w_sup (1 − e^{−w_kin/w_sup})`, `w_kin = φ k f_plant q^0.65 e^{−Ea/R(1/T−1/T₀)} r^e` | e = 0.3 (`presets::barren`; 0.4 with plants and soil saturation), Ea = 50 kJ/mol, f_plant = 0.25 |
| Sea floor | `u = u_max (1 − e^{−u_kin/u_max})` per m² of new sea floor, `u_kin = φ u₀ r^0.23 e^{−E/R(1/T_d−1/T_d0)}` | u₀ = 3.05 × 10⁵ mol/m² (0.015 mol/kg × 2.03 × 10⁷ kg/m²), E = 92 kJ/mol, T_d0 = 2 °C; `u_max = X_cat ρ d_alt(pCO₂)`, d_alt 500 m at 0.1 bar → 2000 m at 100 bar |

Note: the doc comment of `CarbonParams::seafloor_areal_carbon` says "~305 mol/m²". The value is
~3.05 × 10⁵ mol/m² (the code is right; only the comment is off by 10³).

**What the runs do.** These are #302's 8-seed default runs on a recent main
(`~/worktrees/issue-302/agent-scratch/runs/limit-default`). Values for seed 0; seed 3 is similar.

| t (Myr) | pCO₂ (bar) | land (Tmol/yr) | sea floor (Tmol/yr) | land intensity w/w_sup | bottom water (°C) | sea-floor uptake / cap |
|---|---|---|---|---|---|---|
| 2 | 7.19 | 0.40 | 4.1 | 0.93 | 12.7 | 0.62 |
| 27 | 4.97 | 2.1 | 29.6 | 0.54 | 10.8 | 0.47 |
| 102 | 2.23 | 2.5 | 16.0 | 0.48 | 6.3 | 0.29 |
| 202 | 1.71 | 2.2 | 12.3 | 0.19 | 4.5 | 0.23 |
| 502 | 1.22 | 4.0 | 10.4 | 0.39 | 4.0 | 0.22 |

So:
1. the sea floor carries the drawdown;
2. the land is partly supply-limited throughout;
3. the sea floor is near its cap only in the first ~30 Myr (u/u_max ≈ 0.5–0.6); later its
   kinetic law sets it (u/u_max ≈ 0.2–0.3).

The seafloor exponent and activation energy therefore set the drawdown rate after ~30 Myr and the
level it approaches.

## 2. Experimental kinetics at high CO₂

- **CO₂ acts through pH, not directly.**
  - Golubev, Pokrovsky & Schott (2005, Chem. Geol. 217:227) **[web]**: for Mg/Ca silicates
    (diopside, forsterite, wollastonite, hornblende) at 25 °C, "the direct effect of CO₂ on
    basic silicates dissolution rates is very weak". pH is the governing parameter.
  - Carroll & Knauss (2005, Chem. Geol. 217:213; labradorite, up to ~tens of bar CO₂) reach the
    same conclusion *mem.*.
  - So the CO₂ law of weathering is the pH law plus the pCO₂ → pH relation of the reacting fluid.
- **pH dependence (far from equilibrium).**
  - Rate ∝ a_H+^n in the acid branch, with n ≈ 0.5 for olivine (Pokrovsky & Schott 2000),
    ≈ 0.5–1 for plagioclase (rising with An content) and ≈ 0.7 for pyroxenes (Palandri &
    Kharaka 2004 compilation) *mem.*.
  - Basaltic glass follows `r ∝ (a_H+³ / a_Al³⁺)^{1/3}` from pH ~2 to 11 and 6–300 °C (Gíslason &
    Oelkers 2003) *mem.*.
  - Between pH ~5 and ~8 most silicates have a "neutral" mechanism with n ≈ 0. **This is why
    exponents measured near today's CO₂ are small.**
- **Where the fluids are at bar-level CO₂.**
  - *Open-system soil water* (no alkalinity, Henry + K₁), 25 °C: pH 5.7 at 280 ppm, 4.4 at
    0.1 bar, 3.9 at 1 bar, 3.5 at 7 bar.
    - Below pH ~5 the soil water is in the acid branch. There [H⁺] ∝ pCO₂^0.5 and the kinetic
      rate goes as r^{n/2} = r^0.25 (n = 0.5) to r^0.5 (n = 1).
    - At pH 3.5 the kinetics are still inside the measured range (down to pH ~2). The power law
      does not break down at 10 bar.
  - *Pore fluid of the sea floor*, buffered by a calcite-saturated ocean: [H⁺] ∝ pCO₂^{2/3} (see
    §3). pH 8.2 today → ~5.3 at 7 bar → ~6.6 at ~0.1 bar.
    - The latter matches Krissansen-Totton et al. (2018) at 4.0 Ga **[web]**: pH 6.6 (+0.6/−0.4).
- **Carbonic-acid saturation and non-ideality.**
  - Henry's law is close to linear up to a few tens of bar at surface temperatures. The CO₂
    fugacity coefficient is ~0.95 at 10 bar.
  - CO₂ liquefies only above ~64 bar at 25 °C, which matters only for a 50–100 bar case. The
    model's 7 bar start is well below.
  - The ocean side is a different issue: the model's trace-gas conversion and fixed solubility
    (#247, #252).
- **Passivation.**
  - Si-rich amorphous surface layers slow olivine carbonation by orders of magnitude at ~90 °C
    and ≥ 100 bar CO₂ (Béarat et al. 2006; Daval et al. 2011) *mem.*.
  - At low temperature and for basalt (CarbFix, 20–50 °C) carbonation stays fast (Matter et al.
    2016) *mem.*.
  - Passivation and pore clogging by carbonate both make weathering *less* responsive at high
    CO₂. In the model that is the cap's and the supply limit's role. They give no reason for a
    steeper law.

## 3. Supply, transport and thermodynamic limits (continents)

- **West, Galy & Bickle (2005, EPSL 235:211)** *mem.* and **West (2012, Geology 40:811)**
  *mem.*:
  - weathering is kinetically limited where erosion is fast and supply-limited where it is slow;
  - `W = W_sup (1 − e^{−W_kin/W_sup})` interpolates between the two;
  - Foley (2015, ApJ 812:36) *mem.* uses the same form for exoplanets.

  This is the model's land law.
- **Maher & Chamberlain (2014, Science 343:1502)** *mem.*:
  - solute fluxes are set by runoff × C_eq × a Damköhler factor;
  - at long fluid residence the concentration saturates at the thermodynamic C_eq.
- **Winnick & Maher (2018, EPSL 485:111)** **[web via Graham & Pierrehumbert]** and **Graham &
  Pierrehumbert (2020, ApJ 896:115)** **[web, full text]**:
  - `C_eq = Λ pCO₂^n` with `n = 2/(2 + a + b + c)` from the reaction stoichiometry;
  - **n = 0.316** for their reference (plagioclase An₂₀ → halloysite);
  - basalt, with more divalent cations, has larger n;
  - closed and open systems converge at pCO₂ ≳ 0.1 bar, so the power law is the right form for
    bar-level CO₂;
  - their model's range is 10⁻⁵–10 bar.
  - **The model's r^0.3 is this exponent.**
- Hakim et al. (2021, PSJ 2:49) *mem.*:
  - computed C_eq for many lithologies to high pCO₂;
  - mafic and ultramafic rock gives higher C_eq and a stronger CO₂ dependence than granite.

  The model handles the lithology through `basalt_reactivity` (5×), not through the exponent.
  That is a simplification, not an error.
- Abbot, Cowan & Ciesla (2012, ApJ 756:178) *mem.*: β ≈ 0.5 for land (GEOCARB-like). Kite & Ford
  (2018, ApJ 864:75) *mem.*: for waterworlds, seafloor weathering is limited by cation supply at
  high CO₂. Both bracket rather than contradict the model.

**Verdict, land.**
- Exponent 0.3: literature range 0.25 (acid kinetics, n = 0.5) to ~0.5 (GEOCARB pre-plant; acid
  kinetics with n = 1). The thermodynamic limit gives 0.32.
- The upper half of that range would only raise a sink that is already 40–90% supply-limited at
  ≥ 2 bar.
- At the start, r^0.5 instead of r^0.3 would raise w_kin by 25 700^0.2 ≈ 7.6×. The supply limit
  then caps the land sink at ≤ 1/0.93 ≈ 1.1× of today's value.
- Plausible; no change.

## 4. Sea floor at high CO₂

- **Origin of 0.23.** Brady & Gíslason (1997, GCA 61:965) *mem.*:
  - measured basalt dissolution versus pH and temperature;
  - expressed the seafloor sink as a function of pCO₂ through the seawater carbonate system,
    giving ≈ pCO₂^0.23.
  - Krissansen-Totton & Catling (2017) *mem.* adopted it.
- **pH formulation.** Krissansen-Totton, Arney & Catling (2018, PNAS 115:4105) **[web, abstract +
  earlier notes from full text]**:
  - they write the sink as ∝ ([H⁺]/[H⁺]_mod)^γ × Arrhenius(pore-fluid T) × spreading;
  - they compute [H⁺] from the ocean chemistry;
  - they say earlier power laws at fixed pH (Sleep & Zahnle 2001) overestimate the early
    drawdown.
  - Their 4.0 Ga result: pCO₂ 0.006–0.6 bar (95%), 0–50 °C, pH 6.6.
  - With seafloor weathering held constant, pCO₂ reaches up to 7 bar (notes/issue-208,
    early-co2-and-escape.md).
- **Equivalence.**
  - In a calcite-saturated ocean, `[Ca][CO₃] = K_sp`, `ALK ≈ [HCO₃⁻] ≈ 2[Ca]`,
    `[HCO₃⁻] ∝ pCO₂/[H⁺]` and `[CO₃²⁻] ∝ pCO₂/[H⁺]²` give `[H⁺]³ ∝ pCO₂²`, so `[H⁺] ∝ pCO₂^{2/3}`.
    This is the same buffer as the model's DIC ∝ r^{1/3}.
  - So `r^0.23 = [H⁺]^0.35`: γ = 0.35, inside the γ range KT18 sample (0–0.5, *mem.*).
  - KT18's pH from 8.2 (today) to 6.6 (4.0 Ga) at ~350× PAL gives [H⁺] ∝ r^0.63, close to 2/3.
  - The law is therefore the pH law in pCO₂ form, not a fixed-pH power law. The rate it gives
    is set by γ, and γ is uncertain over 0–0.5.
  - Without carbonate buffering (pure-water pH, [H⁺] ∝ r^0.5), the same γ gives r^0.18. That is
    also close.
- **Archean check (per m² of sea floor)** **[web]**:
  - Nakamura & Kato (2004, GCA 68:4595), Marble Bar 3.46 Ga: 1.4 mol C/kg in the altered crust
    × 500 m → ~2.0 × 10⁶ mol/m²; flux ~38 Tmol/yr.
  - Cleaverville 3.2 Ga (#240 research): 1.2 × 10⁷ mol/m².
  - The model gives 9 × 10⁶ mol/m² at 7 bar and 2.4 × 10⁶ at ~1 bar. Its seafloor flux is
    10–30 Tmol/yr in the first 500 Myr. **Both are inside the Archean record.**
- **Sensitivity of the level (estimate, not a run).**
  - In seed 0 the bottom water falls from 12.7 to 4.0 °C while ln r falls by 1.8. At 92 kJ/mol
    that is a factor 3.4, an effective exponent of ~0.7 through temperature. The total effective
    exponent is ~0.9.
  - Holding the degassing (~14 Tmol/yr) and the temperature–CO₂ relation fixed, the ~500 Myr
    level (1.1–1.2 bar) would move to **~2 bar with 0.16** and to **~0.45 bar with 0.33**.
  - It would move about ×3 for a ×3 change in u₀ (Alt & Teagle 1999 vs Krissansen-Totton &
    Catling 2017).
  - The temperature–CO₂ relation itself rests on the forcing fit far beyond its range (#243). That
    is a larger uncertainty than the exponent.
- **Higher CO₂ (10–100 bar).**
  - Kinetics would keep rising slowly (r^0.23). The cap rises with log pCO₂ (d_alt to 2 km) and
    bounds the uptake to ≤ 2.1 × 10⁷ mol/m² (the 2 km of carbonatable cations).
  - Sleep & Zahnle (2001) *mem.* and Kite & Ford (2018) *mem.* make the same physical point:
    cation supply limits the sea floor at high CO₂ (CarbFix shows carbonation itself is fast).
  - The model reaches this regime only in the first ~30 Myr.

**Verdict, sea floor.** The law has a physical basis (the pH law in a buffered ocean). Its
exponent is mid-range and its Arrhenius term is the Coogan & Dosso (2015) value. The cap provides
the high-CO₂ shape the literature expects. Plausible; no change.

## 5. Not covered by the model (for context, no proposal)

- **Impact-ejecta weathering** (Kadoya, Krissansen-Totton & Catling 2020, G³ *mem.*): it draws
  the Hadean CO₂ down fast and cools the surface. It matters at ≥ 4.2 Ga. At 4.0 Ga the impact
  flux is lower; it would be a new sink, not a change of these laws.
- **Pore-fluid temperature.** KT18 use the pore fluid (bottom water + a geothermal offset that
  depends on heat flow) for the Arrhenius term. The model uses the bottom water. A hotter early
  crust would make the early sea floor faster. Nothing calibrates the offset, and #208 phase 3 owns
  the heat flow.
- **Lithology-dependent CO₂ exponent** (Winnick & Maher 2018; Hakim et al. 2021): basalt has a
  larger n than granite. This is a second-order refinement.

## 6. Recommendation

Keep both laws. Options for Sebastian (none needed for plausibility):
1. Fix the "~305 mol/m²" doc comment (it should be ~3.05 × 10⁵).
2. Optionally, an 8-seed × 2-arm screening (`--set carbon.seafloor_co2_exponent=0.16` and `=0.33`,
   500 Myr) to replace the §4 estimate with runs: 16 runs.
3. The issue text says the land law is r^0.5. It has been r^0.3 on the barren planet since #154.
