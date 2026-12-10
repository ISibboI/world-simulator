# How much water at epoch 0 (~4.0 Ga)? The start ocean for #208 phase 3

Sebastian asked on #269 (2026-12-06) for a short check of the literature on the water amount at
~4.0 Ga, and for the start value to be chosen from it. Phase 1 had chosen 1.5× today's ocean;
phase 3's results ([results.md](results.md)) showed that the hot mantle's thick sea floor floods
the continents by itself.

## 1. Volume evidence (independent of freeboard)

| source | what it constrains | ocean at ~4 Ga (× today's) |
|---|---|---|
| Pope, Bird & Rosing 2012, PNAS 109, 4371 (Isua serpentinites, 3.8 Ga) | seawater δD at most 25 ± 5‰ lighter than today; hydrogen lost to space since then ≤ ~1.8 × 10²² mol | **≤ 1.26** ("up to 26% more voluminous"; an earlier abstract: 1.09–1.26). An upper bound: all of the δD shift is attributed to escape. |
| Dong, Fischer, Stixrude & Lithgow-Bertelloni 2021, AGU Adv. 2, e2020AV000323 | mantle water storage capacity vs potential temperature: 2.29 ocean masses (1.86–4.41) at today's 1600 K, 0.72 (0.52–1.69) for a mantle 300 K hotter | a larger early ocean **only if** today's mantle holds > 0.3–0.8 ocean masses **and** the early Archean mantle was ≥ 1900 K. The model starts at 1550 °C ≈ 1820 K (+220 K). Interpolating linearly, the capacity there is ~1.1 ocean masses, about what today's mantle is thought to hold (0.2–1.6 in Korenaga et al.'s Monte Carlo; ~0.5–1 in most estimates). So at the model's start this argument gives **~1.0–1.3×**. It reaches 1.5× only for a hotter mantle or a wetter present mantle. |
| Chotalia, Brodholt & Lithgow-Bertelloni (UCL preprint, accepted manuscript; parametrised convection + present-day hypsometry) | how much water the mantle can take back while land stays exposed through most of Earth's history | initial ocean **< 1.5** "even if only the highest peaks are exposed", with ≤ 0.5 ocean masses ever returned to the mantle. They use today's hypsometric curve and note that hot-mantle basins were shallower, which tightens this bound. |
| Kurokawa, Foriel, Laneuville, Houser & Usui 2018, EPSL 497 (D/H water-cycle model) | present D/H of the reservoirs needs early escape, net regassing or faster early tectonics | **2–3** only if all of today's mantle water came from regassing. The other two explanations need no larger ocean. |

## 2. Freeboard-based estimates (not volume evidence for this model)

- **Korenaga, Planavsky & Evans 2017** (Phil. Trans. A 375, 20150393) infer a net regassing of
  3–4.5 × 10¹⁴ g/yr since the early Proterozoic, hence a larger early ocean (1.55–1.8× at
  2.5 Ga, phase 1's notes). The inference comes **from constant continental freeboard**: in their
  mantle model the continents were relatively more buoyant in the past (slow, sluggish plates and
  older sea floor; Kurokawa et al. 2018 summarise it this way), and keeping freeboard constant
  then needs more water.
  - This model's hot mantle does the opposite. Its thick ridge crust makes the basins ~2 km
    *shallower* (results.md), and its plates are not slower.
  - So taking Korenaga's volume together with this model's basins combines two incompatible
    freeboard models.
- **Flament, Coltice & Rey 2008** (EPSL 275, 326): from mantle temperature, continental area and
  hypsometry, emerged land was only ~2–3% of the surface until ~2.5 Ga (< 5% in Flament's
  thesis). This combines an ocean volume with a basin model, so it constrains the combination,
  not the volume.
- **Other exposure evidence pulls the other way:**
  - strontium isotopes suggest up to ~12% exposed land at ~3.7 Ga (Roerdink et al. 2022);
  - paleosols suggest subaerial weathering at 3.87–3.2 Ga (Retallack & Noffke 2019);
  - oxygen isotopes put near-modern exposure by the end of the Archean (Bindeman et al. 2018).
  - Exposure at ~4.0–3.0 Ga is therefore anywhere between ~2 and ~12%.

## 3. Is 1.5× a double count? (the orchestrator's argument, checked)

Claim: the water volume and the hot crust's shallower basins are independent physics, and the
model's ~2.6% early land at 1.5× matches Flament et al.'s 2–3%, so 1.5× is not a double count.

- **Right:** the two are physically independent. Flooding from both is not counted twice in the
  physics; each is real if its input is right.
- **Not right as a justification for 1.5×:**
  1. Phase 1 picked 1.5× partly for its freeboard: the continents should start largely
     submerged ([../plan.md](../plan.md) §2, "the freeboard is part of the reason"). Part of
     that freeboard argument is now supplied by the hot crust. Keeping a volume chosen partly for
     freeboard is the double count. It is in the reasoning, not in the physics.
  2. The match with Flament holds only for the first ~200 Myr. At 1.5× the model has 12–15%
     land from ~500 Myr (3.5 Ga) on, while Flament's 2–3% holds until 2.5 Ga.
  3. Exposure evidence spans ~2–12% at that time (above), so it cannot pick the volume. At
     1.0× the model has ~14% land in the first 200 Myr, also inside that span (Roerdink's ≤ 12%
     at 3.7 Ga).
  4. The upper volume estimates (Korenaga's 1.5–2×) come from a freeboard model that this
     model's basins contradict (§2).

## 4. Choice: **1.25×**

The volume-only evidence clusters at **1.0–1.3×**:
- Pope et al. give ≤ 1.26 (an upper bound).
- Dong et al. give ~1.0–1.3 at the model's 1550 °C.
- Chotalia et al. give < 1.5, stricter with shallow hot-mantle basins.

Values of 1.5× and above rest on freeboard inferences with another basin model (Korenaga) or on
an end-member scenario (Kurokawa: all mantle water regassed). **1.25×** is the middle of that
range and equals Pope et al.'s upper bound. It still gives a larger early ocean for the two
reasons in the literature: a hotter mantle stores less water, and hydrogen escapes over time.

- `presets::EARLY_OCEAN_FACTOR` = 1.25 (was 1.5). At t = 0 (seed 0): freeboard −1527 m,
  land 0%. With 1.0×: −873 m; with 1.5×: −2181 m.
- The start carbon is recomputed (Sebastian on #269, 2026-12-10) so that it is again exactly
  10 bar of CO₂ by the real laws with the 1.25× ocean: 1.884 × 10²¹ mol (was 2.02 × 10²¹ for
  1.5×; `notes/issue-245/start_carbon.py`); the model reads it as 7.20 bar.
- Results of the 8-seed rerun at 1.25×: [results.md](results.md), § "The chosen start ocean".

## Sources

- Pope, E. C., Bird, D. K. & Rosing, M. T. (2012). Isotope composition and volume of Earth's
  early oceans. PNAS 109, 4371–4376. <https://www.pubmed.gov/22392985/>
- Dong, J., Fischer, R. A., Stixrude, L. P. & Lithgow-Bertelloni, C. R. (2021). Constraining the
  volume of Earth's early oceans with a temperature-dependent mantle water storage capacity
  model. AGU Advances 2, e2020AV000323. <https://news.agu.org/press-release/early-earths-hot-mantle-may-have-led-to-achean-water-world/>,
  <https://doaj.org/article/d73c4e2bfbf9444aa2acfa8169d63eef>
- Korenaga, J., Planavsky, N. J. & Evans, D. A. D. (2017). Global water cycle and the
  coevolution of the Earth's interior and surface environment. Phil. Trans. R. Soc. A 375,
  20150393. <https://ui.adsabs.harvard.edu/abs/2017RSPTA.37550393K>
- Kurokawa, H., Foriel, J., Laneuville, M., Houser, C. & Usui, T. (2018). Subduction and
  atmospheric escape of Earth's seawater constrained by hydrogen isotopes. EPSL 497, 149–160.
  <https://arxiv.org/abs/1806.03792>
- Chotalia, K., Brodholt, J. & Lithgow-Bertelloni, C. Surface exposure constraints on the mantle
  water budget (accepted manuscript, UCL Discovery).
  <https://discovery.ucl.ac.uk/id/eprint/10185387/>
- Flament, N., Coltice, N. & Rey, P. F. (2008). A case for late-Archaean continental emergence
  from thermal evolution models and hypsometry. EPSL 275, 326–336.
  <https://ro.uow.edu.au/smhpapers/4538>
- Roerdink et al. (2022), Retallack & Noffke (2019), Bindeman et al. (2018): exposure evidence,
  as cited by Chotalia et al. (not read directly).
