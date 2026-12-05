# Issue #215: supercontinent insulation, literature review

Request (Sebastian, [comment 7443607313](https://github.com/ISibboI/world-simulator/issues/215#issuecomment-7443607313)):
what does the research say, are there papers refuting the conjecture, is there a consensus on the
strength of the effect? Research only: no code, no runs.

Scope reminder: world-simulator models an Earth-like planet, not Earth. The question is whether the
mechanism is physically plausible and how strong it can be, not whether we match Pangaea.

**Sources and how they were checked.** I searched the web (December 2026) and read abstracts,
publisher and repository records, conference abstracts and citing papers. I read the full text only
for Coltice et al. 2009 (text extracted from the PDF). Many publisher pages and PDFs could not be
fetched, so most statements rest on abstracts or citing papers. These are flagged:
- *abs.*: from the abstract or a publisher/repository record;
- *cit.*: from how a later paper summarises it;
- *mem.*: from memory, not verified here.

## 1. The conjecture

**Claim.** Continental lithosphere is thick, is not recycled and conducts heat badly compared with
young oceanic lithosphere. Under a large, long-lived continent the mantle therefore loses heat more
slowly and warms up. The warming then helps break the continent up in three ways: dynamic uplift
and extension, thinning and weakening of the lithosphere from below, and partial melting or plumes
(flood basalts).

**Origin.**
- **Anderson (1982)**, *Nature* 297, 391, "Hotspots, polar wander, Mesozoic convection and the
  geoid" *abs.*: today's large geoid highs (Atlantic–Africa, where Pangaea sat, and the equatorial
  Pacific) hold most hotspots and Cretaceous volcanism, so he suggests they mark former
  supercontinent sites kept hot by insulation. His estimate: insulation can build a geoid anomaly of
  about 50 m in about 100 Myr.
- **Gurnis (1988)**, *Nature* 332, 695 *abs.*: the first time-dependent 2D convection models with
  continents. Continents gather over downwellings, the mantle beneath them then heats up, and they
  disperse again. Plate velocities are episodic.

**Magnitude and speed, as claimed by its proponents.**
- **Coltice et al. (2007)**, *Geology* 35, 391 *abs.*:
  - 3D spherical models, purely internally heated.
  - Forming a supercontinent lengthens the convective wavelength. Together with insulation, this
    raises the sub-continental temperature by **up to ~100 K**.
  - With moving continents the warming takes **more than 100 Myr**.
  - Their proposed outcome is widespread melting without a plume, with the Central Atlantic
    Magmatic Province (CAMP, about 201 Ma, just before Pangaea broke up) as the example.
- **Coltice et al. (2009)**, *Gondwana Research* 15, 254 (full text read):
  - The model has fixed continents covering 10, 20 and 30% of the surface, in an aggregated and a
    dispersed arrangement.
  - In the aggregated state, the mean sub-continental temperature is higher than in the dispersed
    state by **5%, 10% and 15%** of the mean sub-oceanic temperature (dimensionless), respectively.
  - These numbers are "not very sensitive" to the Rayleigh number.
  - With an Archaean temperature scale of 1500 K, 5% is about 75 K. They estimate **50–150 K** for
    aggregations since the Archaean.
  - They summarise the earlier work as ">70 °C in about 100 Myr". They also predict that the
    warming that causes melting "does not exceed 100 °C".
- **Phillips & Coltice (2010)**, *JGR* 115, B04408 *abs.*: the warming grows with continent size
  and with convective wavelength. This holds from Antarctica-sized to Pangaea-sized continents, for
  Ra = 10⁵–10⁷, and for both internal and partial core heating. Jain et al. note as caveats that
  the models had no oceanic plates and no temperature-dependent viscosity *cit.*.

So the 50–150 K over 100–200 Myr quoted in the issue is the **upper end, from proponents' models**
with favourable assumptions. It is not a consensus value.

## 2. Supporting evidence

**Numerical models.**
- Gurnis 1988 and Coltice 2007/2009, as above.
- **Lowman & Jarvis (1999)**, *JGR* 104, 12733 *abs. fragments*: 2D models with mobile plates.
  - With ≤40% internal heating, breakup is controlled by mantle upwellings, and supercontinents
    stay intact for a long time (~600–700 Myr).
  - With 80% internal heating, subduction at the continental margins drives breakup, and
    supercontinents last a geologically reasonable time.
- **Yoshida & Hamano (2015)**, *Sci. Rep.* *abs.*: a 3D spherical model reproduces the breakup of
  Pangaea and India's fast northward drift. The drift is driven by strong lateral flow away from the
  hot, insulated anomaly beneath Pangaea.
- **Jain et al. (2019)**, *G-cubed* 20, 1358 *abs.*: 2D parameter sweep with mobile continents.
  Continents and hot sub-continental mantle are correlated. Melting from upwelling mantle then
  emplaces dense basalt–eclogite that breaks the continents apart and ends the correlation.
- **Jellinek et al. (2020)**, *G-cubed* *abs.*: explain Rodinia- and Pangaea-era climate swings by
  thermal isolation of the sub-continental mantle. They state that the timing and size depend on
  mantle thermal mixing, "which is incompletely constrained".

**Geochemistry and petrology.**
- **Brandl et al. (2013)**, *Nature Geosci.* 6, 391 *abs.*:
  - Atlantic oceanic crust formed near the rifted margins records upper-mantle temperatures up to
    **~150 K above today's average** just after rifting. The excess decays over about 60–70 Myr.
  - Pacific crust formed more than 2000 km from any continent shows no such excess.
  - The authors attribute the Atlantic anomaly to Pangaean insulation. This is the strongest single
    observational argument for the effect.
- **CAMP**:
  - It has no hotspot track, no deep-mantle isotope signature, no domal uplift and covers more than
    10⁶ km². Coltice et al. 2009 cite this as fitting "global warming" better than a plume.
  - Its estimated mantle potential temperatures are only **modestly elevated**: about 1330–1500 °C
    across studies, for example below 1500 °C in Nature Comms 2020 and about 1430 °C for Moroccan
    lavas *abs./cit.*
  - That is consistent with tens of K of warming, with no warming at all, or with a weak plume.

**Geophysics.** The geoid and dynamic-topography highs over Africa and the former Pangaea (Anderson
1982) fit insulation. They fit subduction history equally well (next section).

## 3. Refuting or limiting work

No paper shows that insulation does not exist. A continental lid does reduce local heat loss. The
refutations are about **how large** the effect is and **whether it is what breaks continents**.

**(a) Models with only small warming.**
- **O'Neill et al. (2009)**, *Gondwana Res.* 15, 276 *abs.*:
  - Supercontinents larger than ~3000 km can change mantle temperatures, but the anomaly is
    "significantly smaller" with strongly temperature-dependent viscosity and mobile continents.
  - Plumes under the interior come mainly from slabs anchored at the continental margins.
  - Externally forced rifting does not produce much melt.
- **Heron & Lowman (2010)**, *GRL* 37, L22302 *abs.*:
  - 3D models with separate oceanic and continental plates. Insulation plays "only a minor role" in
    the growth of sub-supercontinent temperatures.
  - The mean temperature beneath the supercontinent exceeds the sub-oceanic one only if the
    continent is a perfect insulator.
  - A growing super-oceanic plate encourages upwellings just as much.
- **Heron & Lowman (2011)**, *Tectonophysics* 510, 28: on continent size and insulation in plume
  formation (full text not reached).
  - Lenardic et al. 2011 summarise this line of models as finding insulation effects "minor in
    comparison to temperature changes driven by upwelling plumes" *cit.*
- **Heron & Lowman (2014)**, *JGR* 119, 711 *abs.*:
  - The insulation effect **decreases as the Rayleigh number increases**.
  - Broad hot upper-mantle regions seen at low Ra disappear at high Ra.
  - At high Ra, sub-continental warming comes mainly from subduction starting at the margins.
  - In their 2012 GSA abstract, the most Earth-like runs (Earth-like Ra, isothermal base) show
    sub-continental temperatures that "do not exceed sub-oceanic temperatures" on aggregation
    timescales.
  - Caveat *cit.*: the supercontinent was stationary and the viscosity not fully
    temperature-dependent.
- **Rolf, Coltice & Tackley (2012)**, *EPSL* 351–352, 134 *abs.*:
  - Self-consistent plates with mobile continents, from one supercontinent up to six continents.
  - Sub-continental temperature changes over time by up to **~15%** (dimensionless), caused by the
    changing insulation efficiency of the continental convection cell. The effect is strongest for
    one supercontinent.
  - With several continents the sub-continental mantle is cooler and its temperature more
    variable. With dispersed continents it can be **colder than the sub-oceanic mantle**.
  - A "~140 K" figure circulates in connection with this paper, but I could not verify whose result
    it is.
- **Jain et al. (2019)** *abs.*: the continent–hot-mantle correlation **weakens** with higher core
  temperature, more continents, more internal heating, or lower reference viscosity.
- **Lowman et al. (2003 review)** *cit.*: 2D models may exaggerate sub-continental heating
  compared with 3D models.

**(b) Insulation is limited by the lithosphere and by mixing (Lenardic).**
- **Lenardic et al. (2005)**, *EPSL* 234, 317 *abs.*:
  - Insulation warms the mantle, which lowers its viscosity and speeds up oceanic plates, so the
    oceans lose more heat.
  - In some regimes more continental cover therefore leaves global heat flow unchanged or even
    raises it.
  - The global energy budget does not simply drop with continental cover.
- **Lenardic et al. (2011)**, *G-cubed* 12, Q10016 *abs./cit.*:
  - There are two regimes:
    - **Thermal mixing:** lateral flow wipes out the sub-continental anomaly. This is the case for a
      supercontinent that drifts freely relative to the mantle.
    - **Thermal isolation:** up to ~100 K with internal heating only, and the oceanic mantle cools at
      the same time.
  - Which regime applies depends on the continent's thickness and thermal conductivity and on the
    Rayleigh number.
  - Isolation is favoured when subduction zones surround the supercontinent or when the flow is
    locked to a stationary supercontinent.
  - They explain the Coltice vs O'Neill disagreement this way.
- **Vilella & Deschamps (2021)**, *JGR* (arXiv 2011.11163) *abs.*: if the heat-producing layer is
  thicker than the thermal boundary layer, its effect is modest. They conclude that continents
  should not change Earth's surface heat flow or cooling rate much.

**(c) Subduction and slab-driven flow, or deep plumes, as the main heat source under
supercontinents.**
- **Zhong et al. (2007)**, *EPSL* 261, 551 *abs.*:
  - Without continents, mantle convection settles into degree-1 (one upwelling hemisphere).
  - A supercontinent turns it into degree-2: return flow from subduction around the supercontinent
    builds a second major upwelling beneath it, and that upwelling breaks it apart (the "1-2-1"
    cycle).
  - The heat comes from reorganised flow, not from the lid.
- **Burke, Torsvik and coworkers** (Burke et al. 2008, *EPSL* 265, 49; Torsvik 2014 AGU/EGU
  abstracts) *abs.*:
  - LIPs and kimberlites of the last ~300 Myr erupted above the margins of the two LLSVPs, 28 of 30
    LIPs according to the EGU abstract.
  - All LIPs that helped break up Pangaea came from the margin of the African LLSVP.
  - In this view the plumes are deep, long-lived and fixed. A supercontinent sitting over an LLSVP
    is a coincidence of position, not the cause of the heat.
- **Hager (1984)** and **Richards & Engebretson (1992)** *abs.*: subduction history alone explains
  most of the long-wavelength geoid. The geoid high Anderson used therefore does not need
  insulation.
- **Geochemistry against insulation:**
  - The Nature Geoscience commentary on Brandl et al. accepts the temperature drop but notes that
    Pacific data show no trend, so other factors must also matter *abs.*.
  - Oceanic crustal thickness gives only **~50 K** of excess at breakup; excesses above 150 K occur
    only near plumes, with a ~10 Myr e-folding time (EGU 2016 abstract).
  - Brown & Lesher (2014, *Nat. Geosci.*) attribute the North Atlantic excess to a plume.

**(d) Breakup by plate-boundary and lithospheric forces.**
- **Capitanio, Dal Zilio & Faccenda** (EGU 2016; *Tectonophysics* 2017) *abs.*: once slabs reach
  the lower mantle, extensional stress concentrates in the continental lithosphere and can split
  it. Coupling subduction to whole-mantle flow is "the key ingredient".
- **Baumgardner (1993)** *abs.*: 3D model in which Pangaea breaks up mainly because of subduction at
  its margins.
- **Buiter & Torsvik (2014)**, *Gondwana Res.*, a review of the Wilson cycle *cit.*: frame the
  "active (plume push) vs passive (slab pull)" question as open. They note that rifts tend to follow
  old sutures and orogens.
- **Wolstencroft & Davies (2017)**, *Solid Earth* 8, 817 *abs.*: "no need to choose". Mass
  conservation in a spherical shell couples an upwelling under the supercontinent to lateral return
  flow that stretches the lithosphere, so global breakup always involves both.
- **Curtin geodynamics group** (web summaries): plume upwelling sets the stress inside the
  supercontinent, and weak orogens decide where it splits.

## 4. Is there a consensus?

**On the mechanism.** Yes. A thick continental lid reduces local heat loss, and the mantle beneath a
large continent tends to be warmer than average. Nobody disputes that this is physical.

**On the magnitude.** No. The published range spans the whole interval from ~0 to ~100 K in models,
and up to ~150 K in one geochemical reconstruction:

| Source | Warming under the supercontinent | Conditions |
| --- | --- | --- |
| Heron & Lowman 2010, 2014 (GSA 2012) | ≈ 0, "minor"; none above sub-oceanic at Earth-like Ra | 3D Cartesian, oceanic + continental plates, high Ra, partly bottom-heated, stationary continent |
| O'Neill et al. 2009 | "significantly smaller" than Coltice | strongly T-dependent viscosity, mobile continents, > 3000 km continent needed |
| Rolf et al. 2012 | up to ~15% (dimensionless) swings; less with more continents | 3D spherical, self-consistent plates, mobile continents |
| Lenardic et al. 2011 | mixing regime: small; isolation regime: up to ~100 K | depends on lid thickness, conductivity, Ra; isolation needs subduction around the continent or a stationary one |
| Coltice et al. 2007, 2009; Phillips & Coltice 2010 | 5/10/15% for 10/20/30% cover; ~70–100 K, 50–150 K estimated since the Archaean | purely or mostly internally heated, fixed or slowly moving continents, no oceanic plates, weak T-dependence |
| Brandl et al. 2013 (observation) | up to ~150 K at Atlantic rifting, decaying over 60–70 Myr | Pangaea; other data give ~50 K (crustal thickness) |
| CAMP petrology | Tp ≈ 1330–1500 °C, "moderately elevated" | Pangaea breakup |

Across the models, three things decide the magnitude:
- **Heating mode:** internal heating gives large warming; bottom heating or plumes give small.
- **Convective vigour and viscosity:** high Ra, low viscosity and strongly temperature-dependent
  viscosity give small warming.
- **How decoupled the continent is from the flow:** a stationary continent ringed by subduction
  gives large warming; a freely drifting one mixes the anomaly away.

Continent size matters too. Small continents do little, and a supercontinent needs to be more than
~3000 km across.

**On the timescale.** There is rough agreement on **~100–200 Myr to warm up** and **~60–100 Myr to
decay** after dispersal (Coltice 2007; Brandl 2013; EGU 2016).

**On the importance for breakup.** No consensus, and the trend since ~2010 runs against insulation
as the *primary* driver. In my reading of the recent literature (*judgment*):
- the heat under supercontinents is mostly attributed to subduction-driven flow reorganisation
  (Zhong 2007; O'Neill 2009; Heron & Lowman 2010–2014) and to deep plumes (Burke & Torsvik);
- insulation is a secondary contributor whose size depends on the model;
- breakup itself is seen as needing both an upwelling or plume and lithospheric extension driven by
  slabs or return flow, localised on weak inherited zones (Wolstencroft & Davies 2017; Buiter &
  Torsvik 2014).

## 5. Relevance for world-simulator

**Conditions under which it would matter here.**
- **A supercontinent must actually exist.** Our problem case qualifies: the largest plate holds
  34–59% of the surface and does not disperse. The default start (40% continental crust in several
  blocks) does not qualify until the blocks merge. With dispersed continents the literature even
  finds cooler sub-continental mantle (Rolf 2012).
- **Epoch 0 ≈ 4.0 Ga, with a hotter mantle.**
  - The arguments point both ways and nothing has been tested in that regime:
    - **Weaker:** higher Ra and lower viscosity weaken the effect (Heron & Lowman 2014; Jain 2019).
    - **About the same:** the Coltice group finds the dimensionless effect roughly independent of
      Ra, so the same fraction of a larger temperature scale gives *more* K.
    - **Stronger:** a hot early mantle is thought to be more internally heated *mem.*, which
      favours insulation.
    - **Weaker:** early continental lithosphere was probably thinner and less stable *mem.*, which
      weakens it.
  - Net: uncertain, plausibly 0–100 K.
- **Our mantle model already has the competing mechanism in a crude form.** `src/tectonics/mantle.rs`
  places plumes preferentially far from slab graveyards, and slab memory decays over time. A
  supercontinent ringed by trenches therefore already tends to get plumes underneath. This is the
  Zhong / Heron & Lowman route, which the literature currently rates higher than insulation.

**A cheap, physically grounded representation, if it is ever wanted.**
- **State:** one excess temperature ΔT per coarse mantle cell, in the mantle frame like the slab
  field. Assume the anomaly fills the upper mantle, H ≈ 660 km.
- **Evolution:**
  `dΔT/dt = f_c · q_def / (ρ c_p H) − ΔT / τ_mix − (advection by the existing mantle flow)`
  where
  - f_c is the continental cover fraction of the cell;
  - q_def is the deficit of mantle heat flow under continental lithosphere relative to oceanic.
    Today it is about 100 − (65 − ~35 crustal) ≈ 70 mW m⁻² *mem.*. Ideally it comes from the
    simulated lithosphere thickness and the mantle heat budget of #208, not from a constant.
  - τ_mix is the mixing time, ~60–100 Myr from Brandl 2013 and EGU 2016.
- **Check on the numbers:**
  - Upper mantle under a fully covered cell: ρ c_p H ≈ 3300 · 1250 · 6.6e5 ≈ 2.7e12 J m⁻² K⁻¹.
  - Without mixing, that gives ≈ **80 K per 100 Myr**. With τ_mix = 60–100 Myr the steady state is
    **≈ 50–80 K**.
  - Spread over the whole mantle depth it would be ≈ 20 K per 100 Myr.
  - These bracket the published model range without tuning, and the magnitude falls out of the
    energy balance as the issue proposes.
- **Feedbacks to include.** The Lenardic 2005 negative feedback means the energy taken from the
  continents shows up as higher oceanic heat loss. The global heat budget of #208 must stay
  conserved, so ΔT is a *redistribution*, not extra heat.
- **What ΔT would feed:**
  - lithosphere strength via the thermal-state strength of #214 (warmer base → thinner, weaker
    lid);
  - plume birth probability (a bias added to the slab-graveyard rule, not a separate trigger);
  - dynamic uplift through the existing kernels: thermal expansion α ΔT H ≈ 3e-5 · 50 K · 300 km
    ≈ 0.5 km of buoyancy-equivalent height before viscous filtering. The surface expression is a
    few hundred metres.

**Is it worth implementing now?**
- **Strength of evidence.** #215 is the weakest of the three levers.
  - #214 (weaker non-cratonic continental lithosphere) rests on well-established lithosphere
    rheology and on the robust observation that breakup follows old orogens and sutures (Buiter &
    Torsvik 2014; the Curtin models).
  - #216 rests on well-documented magma-assisted rifting: dike intrusion lowers the force needed to
    rift by roughly an order of magnitude (Buck 2004/2006 *mem.*; Ethiopia, Kendall et al. 2005
    *mem.*).
  - #215 is a real mechanism whose magnitude is disputed from ~0 to ~100 K, and its causal role in
    breakup is minority-to-contested.
- **Overlap.** Most of what #215 would do (weaken the lid, add plumes under the supercontinent)
  goes through the #214 and #216 channels anyway.
- **Recommendation:**
  - Finish #214 and #216 first.
  - Implement #215 only if a supercontinent still fails to disperse. If so, use the energy-balance
    ΔT above, which costs one scalar per coarse mantle cell.
  - Validate it against the 0–100 K range and the ~100 Myr timescale, not against a target number.
  - Expect it to add on the order of 10–50 K in our regime. It is unlikely to be decisive on its
    own.

## References (as identified; check DOIs before quoting)
- Anderson, D. L. (1982) Nature 297, 391–393, doi:10.1038/297391a0.
- Baumgardner, J. R. (1993) 3-D numerical investigation of the mantle dynamics associated with the breakup of Pangea (OSTI 6851770).
- Brandl, P. A., Regelous, M., Beier, C., Haase, K. M. (2013) Nature Geosci. 6, 391–394, doi:10.1038/ngeo1758.
- Brown, E. L., Lesher, C. E. (2014) Nature Geosci., doi:10.1038/ngeo2264.
- Buiter, S. J. H., Torsvik, T. H. (2014) Gondwana Res. 26, 627–653 *mem.* (pages).
- Burke, K., Steinberger, B., Torsvik, T. H., Smethurst, M. A. (2008) EPSL 265, 49–60.
- Coltice, N., Phillips, B. R., Bertrand, H., Ricard, Y., Rey, P. (2007) Geology 35, 391–394.
- Coltice, N., Bertrand, H., Rey, P., Jourdan, F., Phillips, B. R., Ricard, Y. (2009) Gondwana Res. 15, 254–266, doi:10.1016/j.gr.2008.10.001.
- Gurnis, M. (1988) Nature 332, 695–699, doi:10.1038/332695a0.
- Hager, B. H. (1984) JGR 89, 6003 *mem.* (pages); Richards, M. A., Engebretson, D. C. (1992) Nature 355, 437.
- Heron, P. J., Lowman, J. P. (2010) GRL 37, L22302, doi:10.1029/2010GL045136.
- Heron, P. J., Lowman, J. P. (2011) Tectonophysics 510, 28–38.
- Heron, P. J., Lowman, J. P. (2014) JGR Solid Earth 119, 711–733, doi:10.1002/2013JB010484.
- Lowman, J. P., Heron, P. J. (2012) GSA Abstracts with Programs 44(7), 294.
- Jain, C., Rozel, A. B., Tackley, P. J. (2019) G-cubed 20, 1358–1386, doi:10.1029/2018GC007586.
- Jellinek, A. M., Lenardic, A., Pierrehumbert, R. T. (2020) G-cubed 21, e2019GC008464.
- Lenardic, A., Moresi, L.-N., Jellinek, A. M., Manga, M. (2005) EPSL 234, 317–333.
- Lenardic, A., Moresi, L., Jellinek, A. M., O'Neill, C. J., Cooper, C. M., Lee, C.-T. (2011) G-cubed 12, Q10016, doi:10.1029/2011GC003663.
- Lowman, J. P., Jarvis, G. T. (1999) JGR 104(B6), 12733–12746, doi:10.1029/1999JB900108.
- O'Neill, C., Lenardic, A., Jellinek, A. M., Moresi, L. (2009) Gondwana Res. 15, 276–287.
- Phillips, B. R., Coltice, N. (2010) JGR 115, B04408, doi:10.1029/2009JB006600.
- Rolf, T., Coltice, N., Tackley, P. J. (2012) EPSL 351–352, 134–146, doi:10.1016/j.epsl.2012.07.011.
- Vilella, K., Deschamps, F. (2021) JGR Solid Earth, doi:10.1029/2020JB020695 (arXiv 2011.11163).
- Wolstencroft, M., Davies, J. H. (2017) Solid Earth 8, 817–825.
- Yoshida, M., Hamano, Y. (2015) Sci. Rep. 5, 8407.
- Zhong, S., Zhang, N., Li, Z.-X., Roberts, J. H. (2007) EPSL 261, 551–564.
- Capitanio, F. A., Dal Zilio, L., Faccenda, M. (EGU 2016 abstract; Tectonophysics 2017), "The role of deep subduction in supercontinent breakup".
- Rheological and topographic implications of thermal insulation created by supercontinents (2024) EPSL, doi:10.1016/j.epsl.2024.119201 (abstract not reached; reports that thick continental lithosphere produces positive asthenospheric anomalies that weaken the lithosphere's base).
