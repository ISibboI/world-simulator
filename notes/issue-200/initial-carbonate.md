# #200: carbonate share of the initial cover (barren planet)

Question (Sebastian, 2026-11-30): what carbonate share could the sedimentary cover have had right
after the oceans rained out? The barren default starts at epoch 0 (4.0 Ga, #190) and stands for
that moment. #227 started the continental cover at 10% carbonate (`presets.rs`,
`tectonics.initial_sediment.platform_carbonate`); in the runs it settles at ~20%.

Goal: an Earth-like planet, not Earth. Earth's record gives the orientation and a plausible
range. It doesn't give a target.

## Three reservoirs

| Reservoir | In the model | Early planet |
|---|---|---|
| Carbonate in the sedimentary cover | `platform_carbonate` (this note) | minor |
| Carbonate in altered oceanic crust | booked with a fixed mean composition; per sample in #234 | **the main early sink** |
| Marble (metamorphosed carbonate) | one-way sink; tracer in #233 | negligible at the start: no older carbonate to metamorphose |

## Evidence

**Where the early CO₂ went.** A young planet's CO₂ (tens to ~100 bar after the magma ocean)
is removed by reaction with fresh basaltic and komatiitic sea floor. Within ~10–100 Myr, at the
pace of crust renewal and subduction, it goes into carbonated oceanic crust, which then subducts.
It does not go into sedimentary limestone (Sleep & Zahnle, 2001, *JGR* 106; Zahnle et al., 2010,
*CSH Persp. Biol.* 2, a004895; Kasting, 1993, *Science* 259: early pCO₂ ~0.1–10 bar).
Archean greenstones keep this record. In the 3.46 Ga Marble Bar basalts of the Pilbara, the
carbonation gives a CO₂ uptake of the order of 10× today's (Nakamura & Kato, 2004, *GCA* 68).
The 3.2 Ga Cleaverville MORB-type crust holds ~1.2×10⁷ mol CO₂/m² of sea floor (Shibuya et al.,
2013, *Precambrian Res.*; Shibuya et al., 2010, on the hydrothermal fluids). Xiang et al. (2024,
*Biogeosciences* 21, 5653) call the oceanic crust one of the three Archean "carbonate factories".
Their flux estimates are lower than Nakamura & Kato's, but the crust remains a main sink.

**Oceans and weathering in the Hadean.** δ¹⁸O of the Jack Hills zircons implies liquid water and
low-temperature alteration by ~4.4–4.3 Ga (Wilde et al., 2001; Mojzsis et al., 2001). The zircons
record water and weathering, but no sedimentary rocks of that age survive. Carbonate inclusions
give no evidence of a carbonate-rich cover.

**The oldest supracrustal successions.** At Isua (~3.8–3.7 Ga), the sedimentary rocks are mostly
BIF, chert and clastic/volcaniclastic schists. Metacarbonate forms thin units. Much of Isua's
carbonate is metasomatic, not sedimentary (Rose et al., 1996; Rosing et al., 1996), and the 3.7 Ga
stromatolites in dolomitic metacarbonate are disputed (Nutman et al., 2016; Allwood et al., 2018).
The Nuvvuagittuq belt (≥3.8 Ga) is amphibolite with BIF/jasper. Its carbonate is accessory
(Dodd et al., 2017). In the Pilbara, the Strelley Pool microbial carbonates (3.43 Ga) are "a minor
component" of the stratigraphy (Van Kranendonk et al., 2007).

**Platforms come late.** The first real carbonate platforms are ~3.0–2.9 Ga: Pongola, and the
Mosher carbonate of Steep Rock (~2.8 Ga). Large platforms such as Campbellrand–Malmani follow at
~2.6–2.5 Ga (Grotzinger & James, 2000, *SEPM Spec. Publ.* 67; Hofmann et al.). Archean seawater
was likely highly supersaturated, and carbonate precipitated directly on the sea floor
(Grotzinger & Kasting, 1993). Even so, little carbonate accumulated on the continents.

**Secular trend.** Ronov (1964) and Veizer & Mackenzie (2003, *Treatise on Geochemistry* 7)
show the carbonate share of the preserved sedimentary mass rising from a few percent in the
Archean to ~20–25% on Phanerozoic platforms (Ronov, 1980). Part of the trend is a preservation
bias, because carbonate is recycled and metasomatised preferentially. Husson & Peters (2026,
*EPSL* 677, 119810, Macrostrat and global maps) find continental carbonate low throughout the
Precambrian. They conclude that Precambrian carbonate was buried mainly on or in short-lived
oceanic crust, and moved onto the continents only in the early Paleozoic. Kump & Arthur (1999)
are no contradiction: carbonate was ~80% of the *carbon* burial through time (f_org ≈ 0.2), but
that says where the carbon went, not how much of the *sediment mass* on continents was carbonate.

## Value

The honest answer is "small and uncertain": **0–5%** of the cover's mass right after the oceans
rained out. 0% would be the literal "first rain" limit. A few percent allows for inorganic
precipitation in a supersaturated ocean and for what the preserved record undercounts.

**Chosen: 3%** (`platform_carbonate = 0.03` in the abiotic preset, was 0.10), the middle of the
range. The value was not fitted to the model's settled ~20%. The cover gains its carbonate over
time as the planet precipitates it on its shelves. A rise from a few percent to ~20% fits the
Archean-to-Phanerozoic trend, but in the model it happens much faster, within ~100 Myr (see the
runs below). That is a property of the model's precipitation and platform recycling. Life is not
involved.

The **modern preset stays at 20%**: Ronov (1980) gives 20–25% carbonate for Phanerozoic
platforms, and Husson & Peters (2026) agree with the Paleozoic peak.

The abiotic preset applies at any epoch, so an abiotic run at a later epoch also starts at 3%.
That is acceptable for a barren planet, which has no calcifiers that could build platforms.

## Runs

Barren default, 8 seeds × 1000 Myr (`--duration 1000 --cell-dump --snapshot-interval 100`), commit
e0d8c41 (3%) vs the head before it (8bb6d73 code, 10%; `default-merged` of [results](results.md)).
Seeds 4–7 ran with the first request; seeds 0–3 were rerun locally (cell-dump downloads from
GitHub failed). Means ± SD over seeds; arc CO₂ in Tmol/yr. The CO₂ is held during the ramp-up
(the first ~30–90 Myr), so pCO₂ at 0–50 Myr is the start value.

| | 10% (before) | 3% (now) |
|---|---|---|
| arc CO₂ 0–50 Myr | 6.14 ± 1.01 | 5.30 ± 0.86 |
| arc CO₂ 50–200 Myr | 6.61 ± 0.67 | 6.14 ± 0.88 |
| arc CO₂ 200–1000 Myr | 6.80 ± 0.80 | 6.27 ± 0.87 |
| metamorphic CO₂ 200–1000 Myr | 0.47 ± 0.11 | 0.30 ± 0.06 |
| pCO₂ 0–50 / 50–200 / 200–1000 Myr (bar) | 0.505 / 0.447 / 0.373 | 0.507 / 0.480 / 0.410 |
| φ | 1.50 ± 0.21 | 1.24 ± 0.17 |
| temperature at 0 / 100 / 200 Myr (°C) | 10.4 / 13.7 / 14.0 | 10.4 / 14.3 / 14.4 |
| temperature 200–1000 Myr (°C) | 15.1 ± 0.7 | 15.8 ± 1.1 |
| carbonate on continental cover, 100 / 200 Myr | 20.1 / 20.7% | 11.8 / 14.7% |
| … 200–1000 Myr / at 1000 Myr | 18.5 / 17.4% | 17.2 / 17.1% |
| carbonate in all sediment, 200–1000 Myr | — | 9.8% |
| closure residual (relative, max) | ~1e-14 | 9e-15 |

- **The cover gains its carbonate:** 3% at the start, ~12% at 100 Myr, ~15% at 200 Myr. From
  ~300 Myr on it is at the same ~17% as before, so the planet forgets the start value within a
  few hundred Myr.
- **Less carbonate returns early:** arc CO₂ in the first 50 Myr is −0.85 Tmol/yr (−14%), and
  metamorphic CO₂ is lower throughout. φ, calibrated at the end of the ramp-up against the lower
  degassing, is lower (1.24 vs 1.50). The weaker weathering then holds slightly more CO₂ later
  (+0.04 bar), so the run is +0.7 K warmer over 200–1000 Myr. That is within the seed spread, and
  it is an artefact of the calibration that #232 (φ = 1, no hold) removes.
- The books close (unit tests and run residual ≤ 1e-14).
