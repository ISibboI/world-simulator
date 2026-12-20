# #235: mantle reservoirs for carbon and water — research

Physics basis for [plan.md](plan.md). Written 2026-12-19.

**How to read the sources.** Each number carries its status:
- **[F]** read in the paper's full text (publisher PDF, accepted manuscript or arXiv version);
- **[A]** read in the official abstract only;
- **[S: X]** not opened; quoted from paper X, which was read;
- **[U]** from memory, not checked: orientation only, not used for a parameter.

Not opened at all, and therefore not used for any parameter: Hirschmann 2018 (EPSL 502), the
full text of Korenaga, Planavsky & Evans 2017, Syracuse et al. 2010, Molnar & England 1990, the
full text of Magni et al. 2014, Rüpke et al. 2004's formula, Dasgupta 2013 (RiMG 75), the
carbonated-eclogite solidus papers, Rosenthal et al. 2015 and Langmuir et al. 1992.

Units: 1 ocean mass (OM) = 1.4 × 10²¹ kg; mantle mass 4.0 × 10²⁴ kg (the model's heat capacity
uses the same), so 1 OM in the mantle is 350 ppm H₂O; 1 Mt C/yr = 0.0833 Tmol C/yr;
10⁸ Tg/Myr = 10¹¹ kg/yr.

**Framing.** The planet is Earth-like, not Earth. Earth's numbers below are the source of the
laws' parameters and a plausibility range for the results, not targets.

## 1. Carbon

### 1.1 Inventories

| quantity | value | source |
|---|---|---|
| mantle C if the whole mantle is like the MORB source (10–30 ppm C) | (0.8–1.2) × 10²³ g = 0.7–1.0 × 10²² mol | Dasgupta & Hirschmann 2010 [F] |
| mantle C with enriched domains (60% of the mantle at 50–500 ppm C) | (2.7–12.5) × 10²³ g = 2.3–10 × 10²² mol | Dasgupta & Hirschmann 2010 [F] |
| mantle C, high end from ⁴⁰Ar | 2.5 ± 1.0 × 10²³ mol | Marty 2012 [F] |
| mantle C used by box models | 2.5 × 10²² mol | Höning et al. 2019 [F], after Sleep & Zahnle 2001 |
| MORB-source C | 16 ± 9 ppm; 20 ± 8 ppm (N-MORB source 30 ± 10) | Hirschmann & Dasgupta 2009 [F]; Marty 2012 [F] |
| OIB/plume-source C | 33–500 ppm | Hirschmann & Dasgupta 2009 [F] |
| surface C today (crust, ocean, air) | 9.3 ± 0.9 × 10²² g = 7.75 × 10²¹ mol | Hirschmann & Dasgupta 2009 [F] (mean of Holser 1988, Sleep & Zahnle 2001, Hayes & Waldbauer 2006) |
| mantle C residence time | > 1 Gyr, up to 4.6 Gyr | Dasgupta & Hirschmann 2010 [F] |

The mantle inventory is uncertain by a factor of ~30 (0.7–25 × 10²² mol). The MORB source, which
the ridges sample, is the best-known part.

### 1.2 Fluxes on Earth today

| flux | value | source |
|---|---|---|
| ridges | 1.32 (+0.77/−0.85) Tmol/yr on 16.5 ± 1.6 km³/yr of magma; MORB glass is 80–90% degassed and the CO₂ dissolves in sea water | Le Voyer et al. 2019 [A] |
| ridges | 1.2–6.0 × 10¹³ g C/yr (1–5 Tmol/yr) | Dasgupta & Hirschmann 2010 [F] |
| arcs | 18–43 Mt C/yr (1.5–3.6 Tmol/yr); 80–95% of it is slab carbon | Kelemen & Manning 2015 [F]; Plank & Manning 2019 [F] |
| plumes | 10–50% of the ridge flux (an assumption) | Dasgupta & Hirschmann 2010 [F] |
| subduction input | 40–66 Mt C/yr: sediment 13–23, altered crust 22–29, serpentinised mantle 4–15 | Kelemen & Manning 2015 [F] |
| subduction input, revised | altered crust 18, sediment ~57–60 Mt C/yr (biogenic carbonate) | Plank & Manning 2019 [F] |
| to the convecting mantle | 0.0001–52 Mt C/yr (0–4.3 Tmol/yr): "what goes down, mostly comes up" | Kelemen & Manning 2015 [F] |
| net ingassing, upper bound | 3.1 × 10¹³ g C/yr (2.6 Tmol/yr) | Dasgupta & Hirschmann 2010 [F] |
| arc return as a share of the input | 40–70%; 18–70%; 27 (+16/−23)% | Dasgupta & Hirschmann 2010 [F]; Johnston et al. 2011 [S: Kelemen & Manning]; Plank & Manning 2019 [F] |

The model's ridge coefficient (0.03 mol C per kg of new crust, #154) equals Le Voyer et al.'s
flux per magma mass (1.32 Tmol/yr on ~4.6 × 10¹³ kg/yr = 0.029 mol/kg).

**Barren planet.** Plank & Manning tie most of today's subducted sediment carbonate to
calcifying plankton. On a barren planet carbonate forms on shelves, and the slab's carbon is
mostly that of the altered crust, as in the model (altered crust 4–7 Tmol/yr against sediment
carbonate 0.03–0.5 Tmol/yr on main).

### 1.3 How much subducted carbon reaches the deep mantle, and its dependence on temperature

- **Fixed share.** Box models use a fixed arc share f = 0.5 (Foley 2015 [F], range 25–70%;
  Oosterloo et al. 2021 [F]; Miyazaki & Korenaga 2022 [F]). The model does the same
  (`slab_return`, `slab_carbonate_return` = 0.5).
- **Hot slabs decarbonate.** Dasgupta & Hirschmann 2010 [F]: in the hotter subduction zones of
  the Hadean to Paleoproterozoic "carbonate likely was released at shallow depths and may have
  returned to the exosphere", so ingassing was inefficient and the old mantle may have been
  carbon-poor. Today the solidus of carbonated eclogite is hotter than the slab top of all
  subduction zones except the hottest (Cascadia, Mexico). They give no threshold T_p and list
  caveats: cold old slabs, carbon in the slab's peridotite, carbon trapped in the upper plate.
  Kerrick & Connolly 2001 [A]: carbonate-bearing marls devolatilise completely on hot
  geotherms and hardly at all on cold ones. Gorman et al. 2006 [A]: CO₂ returns to the deep
  mantle "particularly in cool and intermediate subduction zones".
- **Published parameterisation: Höning, Tosi & Spohn 2019 [F].**
  `F_ingas = F_subd · f · φ`, with f = 0.5 the share that arc volcanism does not remove (fixed)
  and φ the share that survives metamorphic decarbonation:
  - decarbonation of metabasalt at `T_decarb = A z + B`, A = 3.125 × 10⁻³ K/m, B = 835.5 K
    (Foley & Smye 2018, from Kerrick & Connolly 2001), i.e. 812 °C at 80 km and 953 °C at 125 km
    (Höning's Table 1 swaps the units of A and B; the text is consistent);
  - the slab-top temperature at 80 km is `T_s + c (T_m − T_s)`, c spread uniformly over
    0.3–0.6 between subduction zones (5–10 K/km today), T_s = 285 K, T_m = 1650 K today;
  - `φ = (c_crit − 0.3)/0.3` clamped to 0–1, `c_crit = (A z + B − T_s)/(T_m − T_s)`.
  - Evaluated: φ = 0.95 today, 0.79 at +123 K, 0.68 at +223 K. The deep share f·φ falls from 0.48
    to 0.34 in a mantle as hot as the model's start. It never shuts off below ~2950 K.
- **Why the slab top scales with the mantle temperature.** England & Wilkins 2004 [F]: the
  slab-top temperature under the wedge is `T_s ≈ T₁/(1 + √π α/(2β))` with the wedge's maximum
  temperature `T₁ ∝ T_a` (the mantle's); T_s/T₁ ≈ 0.32–0.41, nearly independent of the
  convergence rate and dip for old slabs. Both scale linearly with the mantle temperature.
  Slabs thinner than ~40 km (young) are much hotter.

### 1.4 Degassing and the mantle's concentration

- The standard law is `F = (mantle processed by melting) × concentration × efficiency`:
  Foley 2015 [F] `F_ridge = f_d · 2vL · d_melt · R_man/V_man` (d_melt = 70 km, f_d = 0.32);
  Höning et al. 2019 [F] scale the degassing with the crust production and the mantle
  reservoir.
- Carbon is highly incompatible (D_C ~5 × 10⁻⁴ [U]), so melt takes essentially all the carbon of
  the mantle it is extracted from; MORB loses 80–90% of it on eruption (Le Voyer et al. 2019
  [A]).
- Carbonated peridotite starts to melt at 300–330 km under ridges (solidus
  `T = 0.0238P³ − 2.2084P² + 73.7991P + 830.38` °C, P in GPa; Dasgupta & Hirschmann 2010 [F]), at
  melt fractions of 0.01–0.02 wt%. Whether this deep carbonatite melt is extracted to the ridge
  is open. If it is, carbon is taken from a column several times taller than the 60–70 km of
  silicate melting, and the source concentration implied by a given ridge flux is lower.
- Mean extent of melting: Marty 2012 [F] uses 12 ± 3%; 7 km of crust from a 60 km column
  (Cowan & Abbot 2014 [F]) is 10%.

## 2. Water

### 2.1 Inventories

| quantity | value | source |
|---|---|---|
| ocean | 1.4 × 10²¹ kg | Kurokawa et al. 2018 [F] |
| MORB source | 50–200 ppm; 50–150 ppm; 150 ± 50 ppm | Hirschmann 2006 [A]; Hirschmann & Dasgupta 2009 [F]; Marty 2012 [F] |
| enriched MORB and plume sources | 350–900 ppm | Hirschmann & Dasgupta 2009 [F] |
| whole mantle | 0.2–1.6 OM preferred (end-members 0.12–2.2) | Hirschmann & Dasgupta 2009 [F] |
| water bound in crust | oceanic ~0.1 OM, continental ~0.2 OM (model assumptions) | Kurokawa et al. 2018 [F] |
| mantle storage **capacity** | 2.29 OM (1.86–4.41) at T_p 1600 K, 0.72 OM (0.52–1.69) at 1900 K | Dong et al. 2021 [A] |

A mantle that is everywhere like the MORB source holds 0.14–0.57 OM (0.36 OM at 125 ppm).

### 2.2 Subducted water and its return

- **Input.** van Keken et al. 2011 [F]: 1.0 × 10¹² kg/yr of mineral-bound water enters at 15 km
  depth: sediment 7%, upper crust (volcanics and dikes) 35%, lower crust (gabbro) 28%, slab
  mantle 31% (base case: 2 km with 2 wt%). Hacker 2008 [F]: 2.4 × 10¹² kg/yr including pore
  water; sea floor subducts at ~2.7 km²/yr. So the bound water is ~3.7 × 10⁵ kg per m² of sea
  floor: **1.3 × 10⁵ in the top ~2 km, 1.0 × 10⁵ in the gabbro, 1.15 × 10⁵ in the slab mantle,
  0.26 × 10⁵ in the sediment.** Other layerings give 3–4 × 10⁵ (Rüpke et al. 2004 [S: Hacker]),
  and the slab mantle's share is the least known (dry: −60% of the deep flux; saturated: +25%;
  van Keken et al.).
- **Return by depth.** van Keken et al. 2011 [F]: 6.8 × 10¹¹ kg/yr remain below 100 km, 5.4 at
  150 km, **3.4 × 10¹¹ kg/yr beyond 230 km: 32% of the input.** The upper crust loses 89%; what
  passes is in the gabbro (54%) and the slab mantle (36%). Hot slabs (Cascadia) dehydrate
  almost completely, old fast ones pass most. Hacker 2008 [F]: 35% of 2.4 × 10¹² kg/yr passes
  the arc. Magni et al. 2014 [A]: 26% (7 × 10¹¹ kg/yr). Schmidt & Poli 2003 [S: Hacker]: 21–52%.
  Rüpke et al. 2004 [S: Hacker]: 77–89%.
- **Slab temperatures at 125 km depth** as a function of the thermal parameter Φ (km) = slab
  age × convergence speed, from 56 subduction-zone models at T_p = 1420 °C (van Keken et al.
  2011 [F]), in °C:
  - top of the sediment: `1331 − 58.6 ln Φ`;
  - top of the volcanic crust: `1303 − 60.23 ln Φ`;
  - 7 km below it (the Moho of normal crust): `1622 − 132.5 ln Φ`.
  Hacker 2008 [F] gives similar fits at 4 GPa with Φ = age × descent rate.
  Their models use T_p = 1421.5 °C for today's mantle. Varying it, "the effect is strongest at
  the top of the slab, which sees a change of ΔT_p/2 with a strong further reduction in
  temperature change as one descends into the slab crust" (their §4.1).
- **Retained share by slab temperature** (their Table 2: 56 zones over 2.40 km²/yr, i.e.
  4.2 × 10⁵ kg of bound water per m²; weighted by input; computed for the plan's review): by
  the temperature 7 km below the slab top at 125 km, 0.02 at 700–900 °C (6 zones), 0.10 at
  600–700 (9), 0.24 at 500–600 (25), 0.60 at 400–500 (13), 0.68 below 400 (3); 0.34 overall.
  The water still in the slab at 125 km is mostly lost before 230 km, so a dehydration
  threshold at 125 km overstates the retention.
- **Dehydration temperatures.** Gabbro at 4 GPa holds `9.7 − 0.01 T` wt% water below 750 °C and
  0.03 wt% above (Hacker 2008 [F]). Serpentine is stable up to ~700 °C (973 K) below ~3 GPa
  (Ulmer & Trommsdorff 1995 [S: Schaefer & Sasselov 2015]); at 4 GPa antigorite breaks down
  somewhat colder (~620–650 °C [U]).
- **Dependence on the mantle temperature.** Magni, Bouilhol & van Hunen 2014 fitted their
  subduction models with `W = 1.06 v + 0.14 a − 0.023 T_m + 17` (W: water carried deep, 10⁵ kg
  per m²; v cm/yr; a Myr; T_m potential temperature °C) [A: the formula is from the authors'
  Goldschmidt 2015 abstract; the paper's abstract shows it as an image; validity range not
  checked]. +100 K is worth −15 Myr of age or −2 cm/yr. Before 2.8 Ga only 3–13% of the input
  was recycled, against 26% today. The fit is negative for ordinary slabs (−1.8 at 1350 °C,
  5 cm/yr, 50 Myr) and must be clamped. van Keken et al. 2011 [F]: averaged over Earth's
  history the efficiency must have been ~9% if all the upper mantle's water is recycled water;
  "secular cooling made the recycling of water far less efficient".

### 2.3 Degassing

- Box models: `w↑ = x ρ_m d_melt f_d` per m² of new sea floor, d_melt = 60 km, f_d = 0.9
  (Cowan & Abbot 2014 [F]); `ρ_m ⟨F⟩⟨X_melt⟩ D_melt S χ_d` with batch melting, D_H₂O = 0.01 and
  χ_d = 0.02 (Schaefer & Sasselov 2015 [F], after Sandu et al. 2011). The efficiency is the weak
  point: 0.02–0.9.
- Ridge degassing today 1.1–3.2 × 10¹¹ kg/yr (Parai & Mukhopadhyay 2012 [S: Kurokawa]); MORB
  erupted at depth degasses little water (Marty 2012 [F]): it stays in the crust, is taken up
  by hydrothermal fluids or subducts with the crust's bound water.
- Arc output ~3 × 10¹¹ kg/yr (Wallace 2005 [S: van Keken]): the slab's own water coming back.

### 2.4 Net flux and its bounds

| constraint | net regassing | source |
|---|---|---|
| slab models less ridge degassing | ~1–3 × 10¹¹ kg/yr | van Keken 2011, Parai & Mukhopadhyay 2012 |
| Phanerozoic sea level (< ~100 m change) | < ~1 × 10¹¹ kg/yr | Parai & Mukhopadhyay 2012 [S: Kurokawa] |
| D/H of the reservoirs | < 3.9 × 10¹¹ kg/yr | Kurokawa et al. 2018 [F] |
| thermal history with a hydrating mantle | 2–3 × 10¹¹ kg/yr | Korenaga 2011 [A] |
| constant freeboard since the early Proterozoic | 3–4.5 × 10¹¹ kg/yr, "dominated by regassing" | Korenaga, Planavsky & Evans 2017 [A] |

1 × 10¹¹ kg/yr is 0.07 OM per Gyr. The sign is agreed (net regassing today); the size is
uncertain by a factor of ~5, and the slab studies conflict with the sea-level bound.

### 2.5 Box-model laws in the literature

- **Cowan & Abbot 2014 [F]:** regassing `w↓ = x_h ρ_b d_h χ` per m² of sea floor (x_h = 0.05,
  d_h = 3 km, χ = 0.23), both fluxes depending on the pressure at the sea floor (μ = σ = 1).
  Steady state at a mantle water fraction of 5.8 × 10⁻⁴.
- **Schaefer & Sasselov 2015 [F]:** regassing `f_bas ρ_bas D_hydr S χ_r`, the hydrated layer
  reaching down to the serpentine isotherm, `D_hydr = k (T_serp − T_s)/q_m` (thinner over a
  hotter mantle), χ_r = 0.03.
- **Komacek & Abbot 2016 [F]** compare pressure-dependent, temperature-dependent and hybrid
  laws: with both fluxes temperature-dependent, regassing wins as the mantle cools.
- **Sandu et al. 2011 [A]:** the net flow reverses from degassing to regassing as the mantle
  cools.

These laws carry efficiencies (χ) that are fitted to today's Earth. The plan uses the slab
models behind them directly (§2.2), because the model has what the box models lack: the age
and speed of every slab.

### 2.6 Water and the mantle's viscosity

`η ∝ C_OH^−r`, r = 0.7–1.2 (Hirth & Kohlstedt 2003 [S: Schaefer & Sasselov]; 0–0.33 in some
single-crystal work). ±50% water changes the viscosity by ×0.67–2; 100 K changes it by ×4.
Only a nearly dry mantle matters (dry olivine is 140–500× stiffer, Hirth & Kohlstedt 1996 [S];
a dry early mantle ~50× stiffer, Miyazaki & Korenaga 2022 [F]). Korenaga 2011 [A]: a drier
Hadean and Archean mantle, hydrated continuously since.

## 3. Freeboard and the ocean's volume through time

- Volume evidence (already used for #239, `notes/issue-208/phase3/ocean-volume.md`): Pope et
  al. 2012 [A], at most 26% more water at 3.8 Ga; Dong et al. 2021 [A], a hot mantle stores
  less; Kurokawa et al. 2018 [F], 2–3× only if all mantle water was regassed.
- Freeboard: Korenaga et al. 2017 [A] infer a larger early ocean from constant freeboard;
  Flament et al. 2008 [S], 2–3% emerged land until ~2.5 Ga; Bindeman et al. 2018, land emerges
  at ~2.5 Ga; Johnson & Wing 2020 [S], little emerged land at 3.2 Ga.
- **The state right after the magma ocean** (Miyazaki & Korenaga 2022 [F]): ~80% of the carbon
  is in the air (110–290 bar CO₂), but ~99% of the water is still in the mantle (0.04–0.1 wt%,
  1.2–3 OM); the surface starts with 0.01–0.06 OM. The wet Hadean mantle then degasses and
  "would have dried out in approximately 500 Myr", while fast plates bury the CO₂ within
  ~160 Myr (half of the subducted carbonate returning). **So at the model's epoch 0 (4.0 Ga,
  after ~500 Myr of this) the expected state is: most carbon already in the mantle, the mantle
  largely degassed of water, the ocean at or above today's volume.**
- In the model (#299): 24% of the continental crust lies within ±50 m of sea level, so −20 m
  of sea level uncovers ~6 points of it and −300 m ~24 points. 0.1 OM is ~370 m of water over
  the ocean's area, ~250 m of sea level after isostasy.

## 4. What a coarse model can represent (#64)

- **Can:** global reservoirs (well mixed over the mantle's ~Gyr turnover); fluxes from what the
  tectonics resolves per 110 km cell: area, age and convergence speed of each subducting
  sample, new sea floor, plume and LIP magma, the mantle temperature.
- **Cannot, and parameterises:** the slab's thermal structure (taken from published fits to
  2-D models), its dip (not simulated; Φ uses the convergence speed, as van Keken et al. do),
  fracture zones and bending faults that hydrate the slab mantle (a global mean per m²),
  along-strike variation below a cell, melt extraction.
- **Grid effects to expect:** a subducting cell is all-or-nothing against a dehydration
  threshold, so the retained share of a step is noisy (~1000 trench cells smooth it; the
  reservoirs integrate it). Sea-floor ages at trenches are resolved to ~1 cell / speed
  (~3 Myr). Slow, diffuse convergence at the grid scale gives small Φ (hot slabs); such
  samples are counted like any other.
- **One box or several.** Ridges sample the depleted upper mantle, plumes an enriched source
  (33–500 ppm C, 350–900 ppm H₂O). A two-box mantle needs an exchange time between the boxes,
  which nothing in the model constrains: it would be a tuning knob. One well-mixed box with
  the concentration that the ridges see is the defensible coarse choice. Its inventory is then
  the low, MORB-source end of the literature range (carbon ~1 × 10²² mol, water ~0.4 OM), and
  hidden enriched stores (transition zone, deep mantle) are outside the model.

## 5. Consequences for the design

1. Degassing = mantle processed × concentration, for carbon and water alike; the model's own
   ridge law already scales the processed mantle with T_p.
2. The deep share of subducted volatiles should follow the slab's temperature, which the model
   can compute per subducting sample from Φ and T_p with van Keken et al.'s fits, their
   retained shares and their sensitivity to T_p. Höning et al.'s and Magni et al.'s global laws
   are cross-checks.
3. The outcome for water is uncertain in size, and in a hot mantle in sign, with literature
   values (§2.4). The model
   must report it with its sensitivities, not be tuned to a freeboard.
4. The start partition matters more than any rate: the planet's totals and how much of them is
   in the mantle at epoch 0.

## Sources

- Bindeman, I. N. et al. (2018). Nature 557, 545–548. doi:10.1038/s41586-018-0131-1
- Cowan, N. B. & Abbot, D. S. (2014). ApJ 781, 27. doi:10.1088/0004-637X/781/1/27
- Dasgupta, R. & Hirschmann, M. M. (2010). EPSL 298, 1–13. doi:10.1016/j.epsl.2010.06.039
- Dong, J. et al. (2021). AGU Advances 2, e2020AV000323. doi:10.1029/2020AV000323
- England, P. & Wilkins, C. (2004). GJI 159, 1138–1154. doi:10.1111/j.1365-246X.2004.02419.x
- Flament, N., Coltice, N. & Rey, P. F. (2008). EPSL 275, 326–336. doi:10.1016/j.epsl.2008.08.029
- Foley, B. J. (2015). ApJ 812, 36. doi:10.1088/0004-637X/812/1/36
- Foley, B. J. & Smye, A. J. (2018). Astrobiology 18, 873–896 (via Höning et al. 2019).
- Gorman, P. J., Kerrick, D. M. & Connolly, J. A. D. (2006). G3 7, Q04007. doi:10.1029/2005GC001125
- Hacker, B. R. (2008). G3 9, Q03001. doi:10.1029/2007GC001707
- Hirschmann, M. M. (2006). Annu. Rev. Earth Planet. Sci. 34, 629–653.
- Hirschmann, M. M. & Dasgupta, R. (2009). Chem. Geol. 262, 4–16. doi:10.1016/j.chemgeo.2009.02.008
- Höning, D., Tosi, N. & Spohn, T. (2019). A&A 627, A48. doi:10.1051/0004-6361/201935091
- Johnson, B. W. & Wing, B. A. (2020). Nat. Geosci. 13, 243–248. doi:10.1038/s41561-020-0538-9
- Kelemen, P. B. & Manning, C. E. (2015). PNAS 112, E3997–E4006. doi:10.1073/pnas.1507889112
- Kerrick, D. M. & Connolly, J. A. D. (2001). Nature 411, 293–296. doi:10.1038/35077056
- Komacek, T. D. & Abbot, D. S. (2016). ApJ 832, 54. arXiv:1609.04786
- Korenaga, J. (2011). JGR 116, B12403. doi:10.1029/2011JB008410
- Korenaga, J., Planavsky, N. J. & Evans, D. A. D. (2017). Phil. Trans. R. Soc. A 375, 20150393. doi:10.1098/rsta.2015.0393
- Kurokawa, H. et al. (2018). EPSL 497, 149–160. arXiv:1806.03792
- Le Voyer, M. et al. (2019). G3 20, 1387–1424. doi:10.1029/2018GC007630
- Magni, V., Bouilhol, P. & van Hunen, J. (2014). G3 15, 4203–4216. doi:10.1002/2014GC005525
- Marty, B. (2012). EPSL 313–314, 56–66. doi:10.1016/j.epsl.2011.10.040
- Miyazaki, Y. & Korenaga, J. (2022). Nature 603, 86–90. doi:10.1038/s41586-021-04371-9
- Oosterloo, M. et al. (2021). A&A 649, A15. doi:10.1051/0004-6361/202039664
- Plank, T. & Manning, C. E. (2019). Nature 574, 343–352. doi:10.1038/s41586-019-1643-z
- Pope, E. C., Bird, D. K. & Rosing, M. T. (2012). PNAS 109, 4371–4376. doi:10.1073/pnas.1115705109
- Sandu, C., Lenardic, A. & McGovern, P. (2011). JGR 116, B12404. doi:10.1029/2011JB008405
- Schaefer, L. & Sasselov, D. (2015). ApJ 801, 40. doi:10.1088/0004-637X/801/1/40
- Sleep, N. H. & Zahnle, K. (2001). JGR 106, 1373–1399. doi:10.1029/2000JE001247
- van Keken, P. E., Hacker, B. R., Syracuse, E. M. & Abers, G. A. (2011). JGR 116, B01401. doi:10.1029/2010JB007922
