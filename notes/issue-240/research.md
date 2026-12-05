# Seafloor alteration depth, crust heat and the cap of the seafloor uptake: research report

Question (Sebastian): how does the heat of the crust relate to the alteration depth? Can the
maximum (`seafloor_max_carbon`, c_max) be set from the crust heat per step or per sample?

Sources are marked: **[web]** means checked in this session (abstract or record found online).
*mem.* means from memory and not checked. Numbers marked *mem.* are good to a factor of ~2 at
best.

## 0. Short answer

- **No quantitative law links heat to the depth of carbonating alteration.** The depth is set
  mainly by two things:
  1. how deep the crust stays permeable (the extrusive lavas, the "layer 2A", ~0.3–0.6 km today);
  2. how deep carbonate is stable. This is the depth where the fluid's CO₂ is high enough and
     the rock is cool enough.

  Heat acts on both, but in opposite directions (§3). The literature has no usable relation of
  the form depth = f(heat flow) or f(T_p).
- **Archean sections were carbonated deeper and more completely than modern crust.** The
  likely cause is a CO₂-rich ocean and fluid, not the heat:
  - North Pole, 3.5 Ga: ~30 vol% carbonate in the upper ~1000 m, ~0 below;
  - Cleaverville, 3.2 Ga: carbonate through the upper ~2200 m, 1.2×10⁷ mol CO₂ per m² of
    sea floor.
  
  Converted to the model's 7 km column, that is **~0.4–0.6 mol/kg**, 1.5–2.3× today's c_max.
- **The physically meaningful quantity is a capacity per area of sea floor, not per kg of
  column:**
  `C_area = ρ · d_alt · X_cat`, with X_cat ≈ 3.7 mol/kg of carbonatable Ca + Mg in basalt. The
  cap per kg is then `c_max = X_cat · d_alt / H`. Today H = 7 km everywhere, so per kg and per
  area are the same thing. Once #208 phase 3 makes the oceanic crust thicker on a hotter
  mantle, they stop being the same. This, not a heat → depth rule, is where the heat enters
  physically.
- **Recommendation: (c) now.** Keep a constant cap, but derive it from parameters:
  - `seafloor_alteration_depth` (m), default 500;
  - `alterable_cations` (mol/kg), default 3.7;
  - the ridge crust thickness.

  This gives c_max = 0.264 mol/kg today: no change on the barren default.

  **After phase 3:** use the step's ridge crust thickness (and, if phase 3 makes it, its MgO)
  in the same formula. That turns it into a physically based per-step cap, i.e. option (a),
  without any heat → depth tuning rule.

  **Not recommended:** a per-sample cap (b), or a heat → depth law. A CO₂ → depth dependence
  (carbonate stability) is the one physically motivated extension, but it is not well
  constrained (§5).

## 1. What controls how deep alteration reaches

### 1.1 Permeability structure (the first-order control)

- **The extrusive section carries the flow.**
  - Pillow lavas, flows and breccias are 0.3–1 km thick. Borehole permeabilities in the upper
    few hundred metres are 10⁻¹⁴–10⁻¹² m².
  - Permeability falls by roughly 3 orders of magnitude into the transition zone and the
    sheeted dikes (≤10⁻¹⁷ m²).
  - Sources: Fisher 1998, Rev. Geophys. 36, 143; Becker 1989 for Hole 504B; Becker & Davis 2004
    (*mem.*).
- **Low-temperature, carbonating alteration** (carbonate veins, celadonite, Fe-oxyhydroxide;
  < ~100–150 °C) is concentrated in the upper ~300–600 m. Examples:
  - ODP/DSDP 504B: the pillow section to ~575 m below the top of the basement; low-T
    "oxidative" alteration mostly in the upper ~300 m;
  - 417/418;
  - 801C: 170 Ma Pacific;
  - 1256D: 15 Ma, superfast spreading.

  Sources: Alt et al. 1986/1996; Alt & Teagle 1999, GCA 63, 1527; Alt 2004 (*mem.*).

  Below this zone, alteration is greenschist-facies, axial and high-temperature. That zone loses
  CO₂ (vent fluids are CO₂-enriched) rather than storing it.
- **Crack closure with depth.**
  - Seismic layer 2A (Vp < ~4 km/s) is high-porosity extrusive rock, ~200–600 m thick.
  - Its base is partly an alteration or porosity front, not a lithological boundary.
  - Crack porosity closes with confining pressure and with precipitates.
  - Sources: Carlson 2010/2011 for 504B and 1256D; Grevemeyer & Weigel 1996 (*mem.*).
- **Sealing by precipitates.**
  - Layer 2A velocities rise within ~5–10 Myr as cracks fill with clays and carbonate (*mem.*).
  - Most carbonate forms early: Sr-isotope modelling puts >80% of the carbonate within 20 Myr of
    crust formation (Gillis & Coogan 2011, EPSL 302, 385 **[web]**; Coogan & Gillis 2018,
    Annu. Rev. Mar. Sci., *mem.*).
  - That is the model's `alteration_time` τ = 10 Myr.

### 1.2 Thermal state

- **At the axis, high-T circulation reaches down to the axial magma chamber (AMC).**
  - The AMC lies at ~1–1.5 km at fast ridges (EPR) and ~2.5–3.5 km, or only transiently, at slow
    ridges (Purdy et al. 1992, Nature 355, 815; *mem.*).
  - Its depth is set by the balance between magma supply (latent and sensible heat) and
    hydrothermal cooling (Phipps Morgan & Chen 1993, JGR 98, 6283; Chen & Morgan 1990; *mem.*).
  - **More heat supply puts the AMC shallower.**
- **Off axis, circulation goes on until ~65 ± 10 Myr.** Until then the measured heat flow lies
  below the conductive (GDH1) prediction. About 1/3 of the oceanic heat loss is advective,
  mostly at < 1 Myr (Stein & Stein 1994, JGR 99, 3081; *mem.*).
  - The circulating upper basement is nearly isothermal (well-mixed aquifer; Davis et al. 1997,
    Juan de Fuca ridge flank; *mem.*).
  - Its temperature rises with sediment thickness and age, but its depth extent is the permeable
    layer, not an isotherm.
- **No paper I know gives a quantitative heat → carbonation-depth relation.** The only
  physically derived dependence is that the high-T reaction zone sits at the depth of the AMC.
  That zone decarbonates.
- **Heat enters the carbonation itself through the rate.** Low-T alteration temperature in the
  upper crust: E_a ~ 40–110 kJ/mol (Coogan & Dosso 2015, EPSL 415, 38; *secondary*). The model
  already has this, through the bottom-water temperature.

### 1.3 Spreading rate and crustal thickness

- **Slow-spreading (Atlantic) crust holds more CO₂ than fast-spreading (Pacific) crust of the
  same age** (Gillis & Coogan 2011 **[web]**). This points to tectonic permeability (faults, a
  rougher basement, more exposure), not heat.
- Fast-spreading crust has a thinner extrusive layer and a shallower AMC. Superfast 1256D shows
  relatively little low-T alteration (*mem.*).
- Crustal thickness (~6–7 km on today's Earth) barely affects the altered depth. A thicker crust
  therefore lowers the altered fraction of the column, and with it the uptake per kg.

### 1.4 Sediment cover

- Sediment of ~100–200 m with low permeability hydraulically seals the basement against
  seawater exchange.
- Circulation can go on below sediment, between basement outcrops tens of km apart (Fisher et
  al. 2003, Nature 421, 618; *mem.*). It is then warmer and more reactive, but supplied with
  less seawater (DIC).
- In the model, sediment cover is per sample. It could modulate the rate, not the depth (§5).

## 2. A hotter early planet, and what the Archean sections show

### 2.1 Expected differences

- **Mantle potential temperature** T_p ~150–250 K higher at 3–3.5 Ga (Herzberg et al. 2010,
  EPSL 292, 79; *mem.*).
  - More melting gives thicker oceanic crust, often estimated at ~15–25+ km (Sleep & Windley
    1982; Herzberg 2010; *mem.*).
  - The melts are more MgO-rich: picritic to komatiitic, 15–18 wt% MgO against ~8% today.
  - Ca + Mg per kg: ~3.9 mol/kg in MORB (7.5% MgO, 11.5% CaO) against ~6 mol/kg in picrite (18%
    MgO, 9% CaO). The capacity per kg is ~1.5× higher.
- **Heat flow:**
  - **If spreading was faster:** 2–3× today.
  - **If plate tectonics was sluggish** (Korenaga 2006/2008): not much higher (*mem.*).
- **Bottom water** was probably warmer (the model computes this). The rate is higher; the depth
  is not directly affected.
- **Ocean DIC and pCO₂** were much higher, and the hydrothermal fluids had high XCO₂.

### 2.2 Archean evidence (Pilbara)

All four sections are carbonated deeper than modern low-T crust, and more completely.

| Section | Carbonated depth | Content | Per area (mol CO₂/m²) | ≈ mol/kg of a 7 km column |
|---|---|---|---|---|
| North Pole Dome, 3.5 Ga (Kitajima et al. 2001, 2005 abstract **[web]**) | upper ~1000 m (zone A); ~0% below | mean ~30 vol% carbonate, up to 90% | ~8×10⁶ (my conversion: 30 vol% calcite over 1 km) | ~0.4 |
| Cleaverville, 3.2 Ga (Shibuya et al. 2005 abstract, 2007 JMG 25, 751, 2012 EPSL 321–322, 64 **[web]**) | carbonate in all zones of a >2.6 km pile, the upper ~2.2 km carbonated, decreasing downward | mean 9.7 vol% | 1.2×10⁷ (Shibuya 2012) | ~0.6 |
| Marble Bar, 3.46 Ga (Nakamura & Kato 2004, GCA 68, 4595 **[web]**) | altered upper crust (depth not in the abstract) | 1.4 mol/kg mean in the altered crust | — | ≤ 1.4 × d/7 km |
| Modern (Alt & Teagle 1999; Gillis & Coogan 2011; *mem.*) | upper ~0.3–0.6 km | a few 0.1 wt% CO₂ (Cenozoic) to ~1–2 wt% (Cretaceous) | ~0.5–0.8×10⁶ (1.5–2.4 Tmol/yr over ~3 km²/yr) | ~0.03–0.04 |
| **Model, barren default** (#234) | well mixed | 0.075 mean, 0.156 max | 1.5×10⁶ mean | 0.075 |
| Model cap today | "500 m fully carbonated" | — | 5.4×10⁶ | 0.26 |

Notes on these sections:
- **North Pole (Kitajima):**
  - The fluid inclusions show phase separation at ~150 °C at ~1 km depth.
  - The fluid XCO₂ was 0.027–0.044, 5–9× that of modern vent fluids.
  - Ca-Al silicates are replaced by carbonate. Carbonate is stable deeper and hotter because the
    fluid was CO₂-rich.
- **Cleaverville (Shibuya):**
  - The authors interpret the carbonation as **axial** (ridge-axis hydrothermal), seawater-
    derived. Their flux is 1.5×10¹⁴ mol/yr, assuming 3× faster spreading.
  - The calcite δ¹⁸O falls with depth, so the temperature rose with depth.

Key points:
- **The Archean values are upper-section values.**
  - Converted to a whole column of 7 km they are ~0.4–0.6 mol/kg.
  - Over a 20 km Archean column they would be only ~0.15–0.2 mol/kg.
- **The deeper Archean carbonation goes with a CO₂-rich ocean and fluid, not with the heat.** It
  even reaches into rock that was hotter (greenschist zone B/C at Cleaverville). The thermal
  structure was "consistent with modern MOR" (Shibuya 2005). A hotter mantle did not visibly
  make the carbonating zone shallower.
- The model's barren default (~0.4 bar) holds ~2× Earth's bulk and ~1/5–1/8 of the Archean
  section's CO₂ per area. That fits a pCO₂ well below the Archean 1–several bar estimates. Nothing
  here says the barren default is wrong.

## 3. More heat: deeper or shallower alteration?

The effects compete; honestly, the net sign is unknown.

| Effect of more heat | Direction for the depth of carbonate storage | Strength / evidence |
|---|---|---|
| Higher Rayleigh number and fluid throughput (Lowell 1991; *mem.*) | none on depth (depth is set by permeability); more reactant supply, so faster | well established |
| Shallower AMC at higher magma supply (Purdy 1992; Phipps Morgan & Chen 1993) | **shallower**: the decarbonating >250 °C zone moves up near the axis | robust at the axis; off axis it cools within ~1 Myr and low-T alteration overprints |
| Steeper conductive geotherm, so the carbonate-stability isotherm is shallower | **shallower** | weak: the upper basement is advectively cooled while it is altered |
| Thicker and more voluminous volcanic pile (more melt) | **deeper** in absolute terms (Cleaverville >2.6 km of lavas) | plausible, poorly constrained |
| Thicker crust overall (H 7 → 15–25 km) | depth about the same; **altered fraction and cap per kg lower** | follows from geometry |
| More Mg-rich crust (picrite, komatiite) | capacity per kg ×~1.5; olivine carbonates fast (Kelemen & Matter 2008; *mem.*) | robust chemistry |
| Warmer bottom water | faster, not deeper (sealing could even be faster) | Coogan & Dosso 2015 |
| Higher pCO₂ / DIC (correlated with the early, hot planet, not caused by it) | **deeper**: carbonate replaces Ca-Al silicates to higher T (Kitajima 2001/2005) | the Archean sections |

Net result: the heat itself has no clear sign. What the record shows is deeper carbonation at
high CO₂. A heat → depth law would be a rule chosen to make the model look physical, which
Sebastian wants to avoid.

## 4. The code: what "crust heat" information exists

Checked on main (worktree alteration-depth, e56f00a), on PR #236 (issue-234) and on PR #239
(issue-208).

**Per sample** (`tectonics/crust.rs`, `struct Crust`):
- `birth`, and from it `age(time)`;
- `thermal_fraction(age)` and the GDH1 depth `oceanic_depth(age)` (Stein & Stein 1992 half-space
  and plate branches). These give the sample's thermal state, i.e. its heat flow ∝ age^-1/2,
  implicitly;
- `thickness` (new oceanic crust: `OCEANIC_THICKNESS` = 7000 m, constant) and `density` (2900);
- `felsic` and `metasediment` fractions (mafic = 1 − felsic);
- `sediment` (rock-equivalent m);
- `reheated`, `rifted`;
- with #236: `carbon.altered` (mol/kg).

**There is no sample temperature, heat flow, MgO, or crust-thickness variation at the ridge.**

**Per step** (`carbon.rs`, the carbon cycle inputs and drivers):
- the ridge production `rates.ridge` (kg/yr; barren default 108 Gt/yr ≈ 1.7× Earth's 65);
- `plume_flux` and LIP crust;
- `deep_water_temperature` (mean surface ocean T poleward of 55°);
- the CO₂ ratio x;
- the epoch / sun age (`presets::Epoch`).

**There is no mantle potential temperature or heat flow.** #208 phase 1 (PR #239) sets only the
initial continental crust and ocean volume. Phase 3, planned and `complexity: high`, would
add:
- radiogenic heat;
- the mantle temperature as state;
- from them, the ridge melt (oceanic crust thickness, ridge depth) and plate speed.

**How the uptake is applied:**
- `seafloor_uptake()` (carbon.rs ~l.1036) gives mol per kg of new crust. It uses a soft cap,
  `c = c_max(1 − e^{−c_kin/c_max})`.
- `sinks()` multiplies it by `ridge_crust`.
- φ is calibrated so that the sinks balance degassing.
- In #236, `Planet::alter_sea_floor` places the step's `seafloor_burial` into submerged
  oceanic samples, weighted by mass × e^{−age/τ} (`Simulation::alter_sea_floor`,
  tectonics/mod.rs ~l.1525).
- The start is seeded by `initialize_altered_carbon(uptake, τ)`.

So the cap acts on the **global** law at the ridge. The samples have no capacity of their own.

## 5. Options

### (a) Per-step cap from a global heat measure
- **Physics:**
  - **As a heat → depth law: not physical.** No such relation is established, and the sign is
    unclear (§3). It would be tuning.
  - **Physical form:** a cap per step through the **ridge crust thickness and composition**
    (`c_max = X_cat(MgO) · d_alt / H_ridge`). It is geometry plus chemistry, with the heat
    entering through the melt production.
- **Inputs now:** ridge rate, plume and LIP flux, epoch only. H_ridge is constant at 7 km, so
  the physical form gives nothing new today. H_ridge(T_p) and MgO(T_p) need #208 phase 3.
- **Effect on the barren default:** none with the physical form (H = 7 km). A heat law would
  change the cap at epoch 0, but the cap does not bind there. Through the soft cap it would only
  shift the uptake by a few %, and φ recalibrates.
- **Effort:** small (½ day) once phase 3 provides H_ridge. Today, only the plumbing.

### (b) Per-sample cap from the sample's own heat, age, thickness or lithology
- **Physics:**
  - **The sample's age/heat** controls *when* it takes up carbon. That is already in the
    e^{−age/τ} weights. It does not control how much it can hold. A cap from age or heat would
    double-count the timing.
  - **The sample's thickness** is the right normaliser: a capacity per area spread over the
    sample's column. Only oceanic plateaus and stacked or thinned oceanic crust differ from
    7 km today.
  - **Lithology** (mafic fraction) matters little, because only oceanic samples take uptake.
- **Inputs now:** age, thickness and felsic fraction exist.
- **Effort: medium–high.**
  - The sink is computed globally *before* placement. A sample capacity needs either the sum of
    the remaining capacity fed back into the carbon cycle, or a spill to other samples with a
    flux that is no longer what the law says.
  - Conservation tests and the start seeding must change too.
  - New grid artifacts: healed gaps, merged samples.
- **Effect on the barren default:** none. Max 0.156 < 0.26, so no sample would hit its capacity.
- **Not recommended now.** It may become relevant if phase 3 makes the crust thickness vary per
  sample, or if a hard sample-level saturation is wanted.

### (c) Constant cap derived from a physical alteration depth (recommended)
- `c_max = X_cat · d_alt / H`:
  - `seafloor_alteration_depth` d_alt = 500 m (modern low-T zone 300–600 m);
  - `alterable_cations` X_cat = 3.7 mol/kg (basalt Ca + Mg);
  - H = OCEANIC_THICKNESS (7000 m).
  
  This gives 0.264 mol/kg (today 0.26). Also log the per-area value (mol/m²) for comparison
  with the sections.
- **Physics:**
  - It turns a tuned-looking constant into two measurable parameters.
  - It keeps the "fully carbonated upper layer" meaning.
  - It extends naturally to H_ridge (and X_cat from MgO) in phase 3.
- **Inputs:** all exist.
- **Effect on the barren default:** with d_alt = 500 m none (0.26 → 0.264, <1% change of the
  uptake).
  - d_alt = 1000 m (Archean-like, Kitajima) gives c_max 0.53. The soft cap then cuts the uptake
    by ~7% at today's values instead of ~15%. φ recalibrates, so the pCO₂ change is expected to
    be small, ≲ a few %. Untested.
- **Effort:** small (½ day): two params, the doc, and one test that c_max = X·d/H.
- **Optional extension: a CO₂-dependent d_alt** (carbonate stability deepens at high fluid
  XCO₂).
  - **Physics:** the one dependence the Archean record supports.
  - **Problem:** no calibrated relation. It would be a two-point interpolation: ~0.5 km at
    ~10⁻³ bar, ~1–2 km at Archean CO₂ of ~0.1–several bar.
  - It overlaps with the kinetic law's r^0.23, which already raises the uptake with CO₂.
  - Only worth it if a high-CO₂ scenario makes the cap bind. Present it as a decision for
    Sebastian, not as a default.

## 6. Caveats for #208 phase 3 (important)

- With H_ridge = 20 km and d_alt = 0.5 km, c_max per kg falls to ~0.09. **The cap would then
  bind** on the barren default's uptake (0.075 mean, 0.156 max).
- With Archean-like d_alt ~1–2 km and picritic X_cat ~6 mol/kg, it is ~0.3–0.6.
- So phase 3 must decide d_alt (and X_cat) together with the crust thickness. Otherwise thicker
  crust silently halves the seafloor sink.
- Another option is to make the sink per area, rather than per kg of ridge crust: c₀ itself is
  calibrated per kg of a 7 km crust. Physically, the low-T uptake scales with the sea-floor area
  produced, not with the crust mass.
- Recommendation for phase 3: express both c₀ and c_max per m² of new sea floor (× spreading
  area). Then a thicker crust does not change the sink by itself.
- Grid (#64): none of this is affected by the ~110 km cells, except the known healed-gap ages.

## Sources

- **Checked in this session (abstracts and records):**
  - Kitajima, Omori, Maruyama 2005, JpGU abstract p074-034, North Pole Dome:
    https://www2.jpgu.org/meeting/2005/pdf/p074/p074-034_e.pdf
  - Shibuya, Kitajima, Komiya, Maruyama 2005, JpGU abstract p074p-006, Cleaverville:
    https://www2.jpgu.org/meeting/2005/pdf/p074/p074p-006_e.pdf
  - Shibuya et al. 2012, EPSL 321–322, 64–73, doi:10.1016/j.epsl.2011.12.034:
    1.2×10⁷ mol CO₂/m², flux 1.5×10¹⁴ mol/yr (via the GSJ GEOLIS record and secondary
    summaries)
  - Shibuya et al. 2007, JMG 25, 751; 2003 Goldschmidt abstract (upper ~2200 m carbonated)
  - Nakamura & Kato 2004, GCA 68, 4595: Marble Bar 1.4×10⁻³ mol/g, 3.8×10¹³ mol/yr
  - Gillis & Coogan 2011, EPSL 302, 385: PANGAEA 10.1594/PANGAEA.786469/786470
- **From memory (*mem.*):** Fisher 1998; Becker 1989; Becker & Davis 2004; Alt & Teagle 1999;
  Alt 2004; Carlson 2010/2011; Purdy et al. 1992; Phipps Morgan & Chen 1993; Stein & Stein
  1994; Davis et al. 1997; Fisher et al. 2003; Herzberg et al. 2010; Sleep & Windley 1982;
  Korenaga 2006/2008; Kelemen & Matter 2008; Lowell 1991; Coogan & Gillis 2018; Coogan & Dosso
  2015 (secondary).
