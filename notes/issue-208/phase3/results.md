# #208 phase 3 results: radiogenic heat, the mantle temperature and its feeds (core)

Plan: [plan.md](plan.md) (with the review's changes at the end; review:
[review-plan.md](review-plan.md)). Independent evaluation of the first version:
[evaluation.md](evaluation.md); its findings are taken in v2 (§ "From the evaluation").

Runs: barren default, 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 50 --cell-dump`,
all on GitHub runners through `runs`:

| label | code | args |
|---|---|---|
| main | `2ec91d0` | — |
| **v2** (1.5× ocean, the default; final code) | `5557ee1` | — |
| v2-ocean1 (today's ocean) | `5557ee1` | `--set ocean_volume=1.335e18` |
| v1, v1-ocean1 (first version, evaluated) | `74c3737` | as above |
| v1-nodecay (ablation of v1) | `401037f` (v1's simulation code) | `--set thermal.crust_heat_decay=0` |
| **v3** (the chosen 1.25× ocean, final default) | `d51c3ef` | — |

v2 differs from v1 in two corrections from the evaluation: the mafic crust's radiogenic heat is
taken from the mantle's share (it was counted on top, ~5 TW at the start), and the ridge CO₂ per
melt uses the melt's mass (×1.87 per area instead of ×1.92).

Numbers from [analyse.py](analyse.py): per snapshot mean (min–max over seeds); "200–1000" are
per-seed means of the snapshots 200–1000 Myr. Against main: the paired per-seed difference
(seed n against seed n) with its range over seeds, and Welch's t on the per-seed means (8 vs 8,
|t| > 2.1 ≈ p < 0.05). The evaluation also ran the paired t-test and the exact Wilcoxon
signed-rank test on v1 and found the same conclusions.

**Plumbing check.** `--set thermal.start_temperature=1350 --set thermal.evolve=0 --set
thermal.crust_heat_decay=0` reproduces main's state hashes (seed 0, t = 0 and 50 Myr: `00a48293…`,
`a8e9dd91…`): at the reference mantle the change is exactly neutral.

## The mantle

| Myr | 0 | 50 | 100 | 200 | 500 | 1000 |
|---|---|---|---|---|---|---|
| T_p (°C), v2 | 1550 | 1552 | 1552 | 1552 (1548–1555) | 1542 (1533–1551) | **1514** (1506–1527) |
| T_p (°C), v2-ocean1 | 1550 | | | 1552 | 1543 | 1513 (1500–1523) |
| mantle radiogenic heat (TW; less the mafic crust's) | 42.8 | 42.0 | 40.9 | 38.8 | 33.5 | 27.2 |
| crust radiogenic heat (TW) | 26.8 | 26.1 | 25.5 | 24.4 | 21.3 | 17.1 |
| Urey ratio of the mantle | 0.98 | 0.85 | 0.81 | 0.78 | 0.66 | 0.55 |
| surface heat flow (TW) | 70.8 | 75.6 | 76.1 | 74.5 | 72.1 | 67.3 |
| mean surface heat flow (mW/m²) | 139 | 148 | 149 | 146 | 141 | 132 |

- The radiogenic heat falls with the half-lives (×3.70 → ×2.35 of today's). The mantle's input
  (its heat less that of the mafic crust melted out of it, plus the core's constant 10 TW) about
  balances its loss through the plates (~45 + 5 TW) for the first ~200 Myr, then the mantle cools:
  **1550 → 1552 → 1514 °C** at 1000 Myr (seeds 1500–1527), −36 K in 800 Myr. Inside Herzberg's
  1500–1600 °C for the Archean.
- The offline reference history ([history.py](history.py)) warms to 1586 °C at ~3.3 Ga with
  Earth's loss (38 TW at 1350 °C). The model's plates lose more: its sea floor at the reference
  temperature would lose ~37–42 TW (GDH1 of the cell ages; 37–40 with oceanic cells only, 41–42
  with transitional ones; main alike) against Earth's ~32 TW, at a similar mean sea-floor age
  (61–67 Myr): the shape of the model's age distribution on the grid. With this emergent loss the
  mantle stays near its start for 200 Myr and then cools; not tuned.
- The interior's surface heat flow is 70–76 TW (1.5–1.6× today's 46 TW), 132–149 mW/m², of
  which the crust's radiogenic heat is 17–27 TW. Through continents it is 145 mW/m² at t = 0 and
  113 at 1000 Myr (8-seed mean of the cells): high for continents (see caveats).
- The mantle step conserves energy: the evaluation re-derived the temperature change from the
  logged flows (v1; correlation 0.991, mean difference ~0.01 K per 50 Myr).

## The sea floor

| 200–1000 Myr | main | v2 | v2-ocean1 |
|---|---|---|---|
| oceanic crust (km) | 7.16 | **21.6** (21.0–22.4) | 21.6 |
| … at 0 / 500 / 1000 Myr | 7.0 / 7.2 / 7.2 | 23.0 / 22.1 / 20.1 | 23.0 / 22.0 / 20.0 |
| new sea floor (Gt/yr) | 105 | 354 (×3.4) | 363 |
| depth of < 5 Myr sea floor below sea level (m) | −4112 | −3519 | **−2147** |
| depth of ≥ 100 Myr sea floor (m) | −6530 | −6353 | −4258 |
| plate speed (cm/yr) | 4.04 | 4.07 (t +0.2) | 3.85 (t −1.4) |
| largest plate (%) | 28.4 | 26.6 (t −0.7) | 28.0 |
| continental crust (% of the surface) | 34.9 | 34.9 | 34.2 |

- New ridge crust is 23 km thick and 2972 kg/m³ at 1550 °C, 20 km at 1514 °C; its extra-melt
  tracer is 0.70 on young sea floor.
- **The tectonics runs as before** (the relative classification works): plate speed, count,
  largest plate and continental area are within seed noise of main; the oceanic, transitional and
  continental shares of the cells too (v1 at 1000 Myr: 59.7 / 5.1 / 35.2% vs main's 58.3 / 4.4 /
  37.4%). Without the relative classification, 89–93% of the sea floor would resist subduction
  (evaluation).
- **The sea floor stands ~2.0–2.3 km higher** relative to the continents (v2-ocean1, at main's
  sea level: young floor −2147 vs −4112 m, old floor −4258 vs −6530 m), as estimated in the plan
  (2.06 km). With the 1.5× ocean the water rises with it (sea level +980 m), and the depths below
  sea level differ by only 200–600 m.

## Freeboard, land and the start ocean

> **Chosen: 1.25×** (Sebastian asked on #269 for the value from the water-volume evidence):
> [ocean-volume.md](ocean-volume.md), results in § "The chosen start ocean" below. The tables in
> this section compare 1.5× and 1.0× (v2).

| | main (1.5×, 1350 °C) | **v2 (1.5×, hot)** | v2-ocean1 (1.0×, hot) |
|---|---|---|---|
| land at 50 / 100 / 200 Myr (%) | 11.3 / 14.9 / 16.6 | **1.7 / 2.9 / 4.1** | 13.5 / 14.8 / 16.5 |
| land at 500 / 1000 Myr (%) | 19.1 / 22.3 | 14.0 / 14.5 (7.6–22.7) | 22.5 / 25.9 |
| land 200–1000 (%) | 20.5 | **12.5** (8.5–18.5), Δ −8.0, t −4.1 | 21.9, Δ +1.4, t +0.8 |
| freeboard 200–1000 (m) | −278 | −1178, Δ −900 | −126, Δ +151 |
| flooded continental crust 200–1000 (%) | 44 | 65 | 42 |
| freeboard at t = 0 (m) | −936 | −2191 | −882 |

At t = 0 (seed 0, `--duration 0`) the hot mantle with ocean factors 0.75 / 1.0 / 1.25 / 1.5 gives
land 23.5 / 0 / 0 / 0% and freeboard −193 / −873 / −1527 / −2181 m (main at 1.5×: −927 m).

- With the 1.5× ocean the continents are **almost all flooded for the first ~200 Myr**: land
  averages ~2.6% over 0–200 Myr, below the plan's 5% "near water world" guardrail (which was
  stated for 200–1000 Myr, where land is 12.5%). That is close to Flament et al. (2008)'s 2–3%
  emerged land before 2.5 Ga.
- With today's ocean (1.0×) the hot mantle gives main's freeboard and land (21.9% vs 20.5%, n.s.).
  The hot ridge crust takes ~0.65 × 10¹⁸ m³ out of the basins, almost exactly the extra half
  ocean (0.67 × 10¹⁸ m³).
- **The double count is real.** Phase 1 chose 1.5× partly so that the continents would be largely
  submerged; the hot mantle now does that by itself.
- Choices as first posted (since replaced by the volume-based 1.25×, below):
  1. **keep 1.5×** (water-inventory evidence alone: Korenaga et al. 2017, Dong et al. 2021, 1–2×):
     a nearly submerged planet for ~200 Myr, then 12–15% land;
  2. **1.0×** (today's water; the 1.5× was partly a freeboard proxy, which the hot mantle now
     supplies): main's land fraction;
  3. in between (1.25×: freeboard −1530 m at t = 0).
  Not modelled, together of order ±1 km of freeboard (±0.23× today's ocean): a thicker, buoyant
  depleted residue (raises the sea floor), a larger thermal subsidence (lowers old floor), slower
  plates in a hot mantle (Korenaga: older, deeper sea floor; step 2). The 1.0×-vs-1.5× choice is
  about twice that uncertainty.

## The chosen start ocean: 1.25× (v3)

> **Since v3 (Sebastian on #269, 2026-12-10):** the start carbon is recomputed for the 1.25×
> ocean, so that it is again exactly 10 bar of CO₂ by the real laws: `START_CARBON` = 1.884 ×
> 10²¹ mol (was 2.02 × 10²¹, derived for 1.5×; the model reads it as 7.20 bar instead of 7.74).
> Not rerun: the runs below start with 2.02 × 10²¹ mol (7 % more carbon; the CO₂ is set by the
> sinks within ~100 Myr). The mantle's early cooling (1550 → 1522 °C instead of warming, because
> the model's sea floor loses 20–30% more heat than Earth's) is recorded in #272.

The volume evidence alone (Pope et al. 2012: ≤ 1.26×; Dong et al. 2021 at the model's 1550 °C:
~1.0–1.3×; Chotalia et al.: < 1.5× even with today's basins) clusters at 1.0–1.3×; 1.5× and above
rest on freeboard inferences with another basin model (Korenaga et al. 2017). Details and the
check of the "no double count" argument: [ocean-volume.md](ocean-volume.md).

| 200–1000 Myr unless stated | main | v2 (1.5×) | **v3 (1.25×)** | v2-ocean1 (1.0×) |
|---|---|---|---|---|
| land at 50 / 100 / 200 Myr (%) | 11.3 / 14.9 / 16.6 | 1.7 / 2.9 / 4.1 | **4.1 / 6.6 / 10.6** | 13.5 / 14.8 / 16.5 |
| land 0–200 Myr, mean of snapshots (%) | ~12 | ~2.5 | **~5.7** | ~12 |
| land 200–1000 (%) | 20.5 | 12.5 | **17.4** (11.6–22.3), Δ −3.1, t −1.7 | 21.9 |
| land at 500 / 1000 Myr (%) | 19.1 / 22.3 | 14.0 / 14.5 | 19.2 / 19.4 | 22.5 / 25.9 |
| freeboard (m), t = 0 / 200–1000 | −936 / −278 | −2191 / −1178 | **−1537 / −666** | −882 / −126 |
| flooded continental crust (%) | 44 | 65 | 54 | 42 |
| T_p at 1000 Myr (°C) | – | 1514 | 1522 | 1513 |
| oceanic crust (km) | 7.16 | 21.6 | 21.9 | 21.6 |
| T (°C) / pCO₂ (bar) | 20.8 / 0.79 | 25.5 / 1.39 | **24.2 / 1.29** | 22.5 / 1.09 |
| sources / land sink / seafloor sink (Tmol/yr) | 11.0 / 2.1 / 9.1 | 16.7 / 2.3 / 14.9 | 15.5 / 2.3 / 13.4 | 17.0 / 3.4 / 13.9 |
| eclogite foundering (Gt/yr) | 1.28 | 3.51 | 2.68 (t +4.2) | 3.26 |
| plate speed (cm/yr), largest plate (%) | 4.04, 28.4 | 4.07, 26.6 | 3.90, 32.3 (n.s.) | 3.85, 28.0 |
| continental crust (%), felsic (10⁹ Gt) | 34.9, 16.88 | 34.9, 16.91 | 35.7, 16.76 (n.s.) | 34.2, 16.25 |
| carbon closure (max), runtime (s) | 9.2e-14, 1265 | 1.2e-13, 1332 | 1.0e-13, 1251 | 9.9e-14, 1104 |

- With 1.25× the continents start flooded (t = 0: no land, freeboard −1537 m), emerge slowly
  (~6% land over the first 200 Myr, between Flament et al.'s ≤ 2–3% and Roerdink et al.'s ≤ 12%
  at 3.7 Ga) and reach main's land fraction by ~500 Myr (19%); over 200–1000 Myr 17% (main 20.5%,
  n.s.).
- The climate lies between the 1.0× and 1.5× runs (+3.4 K, pCO₂ 1.29 bar against main's 0.79).
- The mantle and the tectonics behave as in v2.

## Climate and carbon

| 200–1000 Myr | main | v2 | v2-ocean1 |
|---|---|---|---|
| T (°C, steps) | 20.8 | **25.5** (24.0–26.1), Δ +4.7, t +12.1 | 22.5, Δ +1.7, t +4.6 |
| coldest step (°C) | 19.3 | 23.8 | 21.0 |
| pCO₂ (bar) | 0.79 | **1.39**, Δ +0.59, t +11.2 | 1.09, Δ +0.29, t +6.0 |
| sources (Tmol/yr): ridges / arcs / total | 3.1 / 6.5 / 11.0 | 6.0 / 9.4 / 16.7 | 6.1 / 9.4 / 17.0 |
| sinks (Tmol/yr): land / sea floor | 2.1 / 9.1 | 2.3 / 14.9 | 3.4 / 13.9 |
| carbon closure (max relative) | 9.2e-14 | 1.2e-13 | 9.9e-14 |

- **More degassing**: the ridges degas 1.87× per area at 1550 °C (the taller melting column of a
  hotter mantle, plan §6; an upper bound: ×1.1–1.9 is the plausible range, since CO₂ also leaves
  in deeper carbonated melts whose depth depends less on T_p). The arcs' rise is the returned
  carbon of the altered crust (the larger seafloor sink's carbon comes back); the wedge's own
  carbon is per subducted area and unchanged (v1: 1.56 vs 1.64 Tmol/yr, n.s., although 3.3× more
  crust mass is subducted). Total sources +52–55%.
- The sinks balance it at a higher CO₂: the seafloor sink takes most; the land sink is unchanged
  with 1.5× (less land at a higher CO₂ and temperature) and +56% with 1.0×.
- **Warmer**: +4.7 K with 1.5× (more CO₂ and a darker, more flooded planet), +1.7 K with 1.0× (CO₂
  only). No runaway, no snowball.

## Crust budgets and the eclogite step

| 200–1000 Myr | main | v2 | v2-ocean1 |
|---|---|---|---|
| eclogite foundering (Gt/yr) | 1.28 | **3.51**, t +5.2 | 3.26, t +6.5 |
| felsic mass (10⁹ Gt) | 16.88 | 16.91 (Δ +0.04) | 16.25 (Δ −0.63, t −4.2) |
| continental crust (% of the surface) | 34.9 | 34.9 | 34.2 |

- Foundering of thick mafic crust is 2.5–2.7× main's. **Ablation** (v1 with
  `thermal.crust_heat_decay=0` against v1, both 1.5×): without the crust's radiogenic decay the
  foundering is 3.8 vs 3.0 Gt/yr (Δ +0.8, t +1.95, n.s.), the crust's heat 7.4 vs 20.7 TW and the
  surface heat flow 112 vs 135 mW/m²; T_p, land, T and pCO₂ do not change (|t| < 0.4). So the
  extra foundering is not the crust's radiogenic heat but the hot mantle's thick mafic crust:
  stacked, accreted or arc-thickened 20–23 km crust reaches the eclogite transition (~42 km) much
  more easily, and the lighter hot mantle raises the density contrast.
- Continental crust is near-steady in all runs (40% → ~35%); with 1.0× the felsic mass falls 4%
  more than main's (more land, so more erosion, at a higher CO₂ and temperature; not analysed).

## Runtime

GitHub runners: v2 1332 s (1216–1446), v2-ocean1 1104 s, main 1265 s (1127–1421): within the
runners' spread.

## From the evaluation (of v1)

[evaluation.md](evaluation.md) re-derived the numbers from the raw outputs with its own scripts
(they matched), checked the energy balance, closure and the tracer's mixing sites, and found no
bias-causing bug. Taken in v2:

- the mafic crust's heat (0.2 µW/m³ × 23 km × 3.7, ~5 TW at the start) was added on top of the
  mantle–crust split: now taken from the mantle's share (T_p is ~30 K lower at 1000 Myr than in
  v1, 1514 vs 1549 °C);
- the ridge CO₂'s dilution was thickness-based on a mass driver (×1.92 per area): now mass-based
  (×1.87);
- text: the heat-flow ranges, the guardrail over 0–200 Myr, the constant core heat flow, the
  tests used.

Not changed: the mafic heat production itself (0.2 µW/m³, #228's plateau-basalt value, ~5× MORB),
which also enters the eclogite step's Moho temperature (the ablation shows the crust heat is not
what raises the foundering).

## Caveats

- **Relative classification** (plan §5): normal crust of any mantle temperature subducts. The
  extra buoyancy of 20–23 km crust does not slow the plates (no change of slab pull or of the
  neutral-buoyancy age; the model has no slab eclogite to balance it either). About 3% of the
  surface (main 0.2–0.7%) is ~30 km arc or stacked crust on hot crust that would be continental by
  its absolute buoyancy and is judged transitional (subductable) instead (evaluation). Step 2.
- **Plate speed does not depend on T_p** (step 2): the heat loss scales only with the temperature
  contrast (β = 0).
- **Crust heat ×3.7 at the start** gives continental heat flow ~145 mW/m²; Archean crust was less
  enriched (TTG are K-poor) or differentiated its heat producers upward: composition, plan §11,
  on top of #263.
- The core's heat flow is a constant 10 TW (not coupled to the mantle temperature); plume crust
  (LIPs, tails) does not follow the ambient mantle (its 2950 kg/m³ is now lighter than hot ridge
  crust; #141 option C); GDH1's subsidence curve and the isostatic mantle density are unchanged
  with T_p (plan §4).
- Grid: ~110 km cells average magmatic and amagmatic ridge segments; the model's sea floor loses
  more heat than Earth's at the same temperature (above).
