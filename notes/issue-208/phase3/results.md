# #208 phase 3 results: radiogenic heat, the mantle temperature and its feeds (core)

Plan: [plan.md](plan.md) (with the review's changes at the end; review:
[review-plan.md](review-plan.md)). Independent evaluation: [evaluation.md](evaluation.md).

Runs: barren default, 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 50 --cell-dump`,
all on GitHub runners through `runs`:

| label | code | args |
|---|---|---|
| main | `2ec91d0` | — |
| **v1** (1.5× ocean, the default) | `74c3737` | — |
| v1-ocean1 (today's ocean) | `74c3737` | `--set ocean_volume=1.335e18` |
| v1-nodecay (ablation) | `401037f` (same simulation code) | `--set thermal.crust_heat_decay=0` |

Numbers from [analyse.py](analyse.py): per snapshot mean (min–max over seeds); "200–1000" are
per-seed means of the snapshots 200–1000 Myr, compared with main by the paired per-seed
difference (seed n against seed n; spread over seeds) and Welch's t on the per-seed means
(8 vs 8, |t| > 2.1 ≈ p < 0.05).

**Plumbing check.** `--set thermal.start_temperature=1350 --set thermal.evolve=0 --set
thermal.crust_heat_decay=0` reproduces main's state hashes (seed 0, t = 0 and 50 Myr: `00a48293…`,
`a8e9dd91…`), so at the reference mantle the change is exactly neutral.

## The mantle

| Myr | 0 | 50 | 100 | 200 | 500 | 1000 |
|---|---|---|---|---|---|---|
| T_p (°C), v1 | 1550 | 1553 | 1555 | 1558 (1553–1561) | 1558 (1548–1564) | 1549 (1541–1570) |
| T_p (°C), v1-ocean1 | 1550 | 1553 | 1555 | 1558 | 1555 | 1537 (1517–1557) |
| mantle heat loss through the sea floor (TW), v1 | 38.4 | 44.2 | 44.9 | 45.3 | 43.8 | 43.1 |
| Urey ratio of the mantle, v1 | 1.09 | 0.95 | 0.91 | 0.86 | 0.77 | 0.64 |
| mean surface heat flow (mW/m²), v1 | 139 | 148 | 148 | 147 | 138 | 129 |

- The mantle's radiogenic heat falls from 48 TW to 30 TW over the run (×3.70 → ×2.35 of
  today's 13 TW). With the core's 10 TW and a loss of ~44 + 5 TW, the mantle warms by ~8 K in the
  first 200 Myr and then cools slowly: **1550 → ~1558 → ~1540–1550 °C** at 1000 Myr (seeds
  1517–1570). The offline reference history ([history.py](history.py)) warms to 1586 °C at
  ~3.3 Ga; the model's plates lose more heat than Earth's: the model's sea floor at the reference
  temperature would lose ~40–41 TW (main and v1 alike, `loss_ref` in the tables), Earth's ~32 TW.
  Its sea floor is about as old (mean 61–67 Myr), so the difference is the age distribution's
  shape on the grid and the larger ocean area (60% vs Earth's ~60% incl. margins; the model counts
  transitional crust as sea floor). Emergent, not tuned: with this loss the Archean mantle
  stays at ~1550 °C, inside Herzberg's 1500–1600 °C.
- Surface heat flow 70 TW (139 mW/m²) at the start, 64–70 TW later: 1.5× today's, of which the
  crust's radiogenic heat is 20–27 TW (×3.7 → ×2.35 of today's). The continental heat flow at
  t = 0 is 145 mW/m² (seed 0; 111 at 1000 Myr). That is high for continents: Archean crust was
  less enriched or differentiated its heat producers upward (§ caveats, plan §11).

## The sea floor

| | main | v1 | v1-ocean1 |
|---|---|---|---|
| oceanic crust (km), 200–1000 | 7.16 | **23.06** (22.2–23.7) | 22.68 |
| new sea floor (Gt/yr) | 105 | 344 (×3.3) | 380 |
| depth of < 5 Myr sea floor below sea level (m) | −4112 | −3477 | **−2099** |
| depth of ≥ 100 Myr sea floor (m) | −6530 | −6243 | −4418 |
| sea level (m, dry offset) | 830 | 1811 | 842 |
| mean ocean age (Myr) | 62.6 | 67.2 (54–82) | 60.5 |
| oceanic / transitional / continental share of cells at 1000 Myr (%) | 58.3 / 4.4 / 37.4 | 59.7 / 5.1 / 35.2 | 57.1 / 5.3 / 37.6 |

- New ridge crust is 23 km thick and 2972 kg/m³ at 1550 °C; the mean oceanic crust stays at
  22.6–23.2 km (slow ridges make thinner crust). Its extra-melt tracer is 0.70 on young sea floor,
  as designed.
- **The tectonics runs as before** (the relative classification works): oceanic, transitional
  and continental shares, plate speed (4.03 vs 4.04 cm/yr, t −0.06), plate count (19.3 vs 19.8),
  largest plate (32 vs 28%, t +1.8, n.s.) and continental area (34.6 vs 34.9%) are within seed
  noise of main.
- **The sea floor stands ~2.0 km higher** relative to the continents (v1-ocean1, where the sea
  level is main's: young floor −2099 vs −4112 m, old floor −4418 vs −6530 m), as estimated in the
  plan (2.06 km). With the 1.5× ocean the water rises with it: the sea level is +980 m and the
  depths below sea level differ by only 300–600 m.

## Freeboard, land and the start ocean (decision)

| | main (1.5×, 1350 °C) | **v1 (1.5×, hot)** | v1-ocean1 (1.0×, hot) |
|---|---|---|---|
| land at t = 0 / 50 / 100 / 200 Myr (%) | 0 / 11.3 / 14.9 / 16.6 | **0 / 1.6 / 2.8 / 5.1** | 0 / 13.3 / 14.8 / 16.2 |
| land at 500 / 1000 Myr (%) | 19.1 / 22.3 | 14.6 / 14.8 (6.9–20.3) | 23.7 / 23.0 |
| land 200–1000 (%) | 20.5 | **13.1** (10.1–17.2), Δ −7.4, t −4.3 | 22.4, Δ +1.9, t +1.1 |
| freeboard 200–1000 (m) | −278 | −1186, Δ −909 | −200, Δ +77 |
| flooded continental crust 200–1000 (%) | 44 | 63 | 40 |
| freeboard at t = 0 (m) | −936 | −2191 | −882 |

At t = 0 (seed 0, `--duration 0`) the hot mantle with ocean factors 0.75 / 1.0 / 1.25 / 1.5 gives
land 23.5 / 0 / 0 / 0%, freeboard −193 / −873 / −1527 / −2181 m (main: 1.5×, −927 m).

- With the 1.5× ocean the continents are **almost all flooded for the first ~200 Myr** (1.6–5%
  land) and two thirds flooded after that (13% land at 200–1000 Myr against main's 20.5%). Not a
  water world by the plan's guardrail (< 5% land over 200–1000 Myr), but close at the start.
  Interestingly near Flament et al. (2008)'s 2–3% emerged land before 2.5 Ga.
- With today's ocean (1.0×) the hot mantle gives main's freeboard and land (22% vs 20.5%, n.s.).
- **The double count** that phase 1 warned of is real: phase 1 chose 1.5× partly so that the
  continents would be largely submerged; the hot mantle now does that by itself (it takes ~0.65 ×
  10¹⁸ m³, half of today's ocean, out of the basins).
- **Decision for Sebastian** (the code keeps phase 1's 1.5×):
  1. keep 1.5× (water-inventory evidence: Korenaga et al. 2017, Dong et al. 2021 give 1–2×):
     a nearly submerged early planet, 13% land later;
  2. 1.0× (today's water; the 1.5× was partly a freeboard proxy, which the hot mantle now
     supplies): main's land fraction;
  3. something between (1.25×: freeboard −1530 m at t = 0).
  Not modelled and of order ±1 km of freeboard together (review): a thicker, buoyant depleted
  residue (raises the sea floor), a larger thermal subsidence (lowers old floor), slower plates
  in a hot mantle (Korenaga: older, deeper sea floor; step 2).

## Climate and carbon

| 200–1000 Myr | main | v1 | v1-ocean1 |
|---|---|---|---|
| T (°C, steps) | 20.8 | **25.7** (24.7–27.0), Δ +5.0, t +12.7 | 22.9, Δ +2.1, t +6.3 |
| coldest step (°C) | 19.3 | 23.7 | 21.1 |
| pCO₂ (bar) | 0.79 | **1.50**, Δ +0.70, t +9.9 | 1.20, Δ +0.40, t +7.5 |
| sources (Tmol/yr): ridges / arcs / total | 3.1 / 6.5 / 11.0 | 5.8 / 8.8 / 16.1 | 6.4 / 9.5 / 17.4 |
| sinks (Tmol/yr): land / sea floor | 2.1 / 9.1 | 2.1 / 14.2 | 3.3 / 14.4 |
| carbon closure (max relative) | 9.2e-14 | 1.2e-13 | 1.4e-13 |

- **More degassing**: the ridges degas 1.85× per area (the hotter mantle's taller melting column,
  plan §6; an upper bound — ×1.1–1.9 is the plausible range, since CO₂ is also extracted by
  deeper carbonated melting that depends less on T_p) and the arcs return more altered-crust
  carbon (the larger seafloor sink's carbon comes back). The wedge's own carbon is per subducted
  area (the extra melt is booked off). Total sources +46–58%.
- The sinks balance it at a higher CO₂: the seafloor sink takes most (+56%); the land sink is
  unchanged with 1.5× (less land, higher CO₂ and T) and +53% with 1.0×.
- **Warmer**: +5.0 K with 1.5× (more CO₂ and a darker, more flooded planet), +2.1 K with 1.0× (CO₂
  only). No runaway, no snowball (warmest step 35 °C at t ≈ 0 as before).

## Crust budgets and the eclogite step

| 200–1000 Myr | main | v1 | v1-ocean1 |
|---|---|---|---|
| eclogite foundering (Gt/yr) | 1.28 | **3.01**, t +5.0 | 3.04, t +6.5 |
| arcs (Gt/yr) | 7.44 | 7.05 | 7.94 |
| felsic mass (10⁹ Gt) | 16.88 | 16.86 (Δ −0.02) | 16.21 (Δ −0.67, t −5.2) |
| continental crust (% of the surface) | 34.9 | 34.6 | 34.8 |

- Foundering of thick mafic crust is 2.4× main's: the hotter mantle (lighter, so a larger density
  contrast, and a hotter Moho of young lithosphere) and the crust's 2.4–3.7× radiogenic heat. The
  ablation without the crust's decay attributes it (below).
- Continental crust is near-steady in all three (40% → 34–35%); with 1.0× the felsic mass falls
  4% more than main's (16.2 vs 16.9 × 10⁹ Gt, t −5.2): more land (erosion) at a higher
  CO₂/temperature, not analysed further.

## Runtime

GitHub runners: v1 1122 s (881–1376), v1-ocean1 1398 s, main 1265 s: within the runners' spread.

## Ablation: the crust's radiogenic decay off

(Filled in below when the runs are in.)

## Caveats

- **Relative classification** (plan §5): normal crust of any mantle temperature subducts. The
  extra buoyancy of 23 km crust does not slow the plates (no change of slab pull or of the
  neutral-buoyancy age) — the model has no slab eclogite to balance it either. Step 2.
- **Plate speed does not depend on T_p** (step 2): the heat loss scales only with the
  temperature contrast (β = 0); the model's hot sea floor is as young as main's.
- **Crust heat ×3.7 at the start** gives continental heat flow ~145 mW/m² and hot continental
  Mohos; Archean crust was less enriched (TTG are K-poor) or differentiated upward: composition,
  plan §11, on top of #263.
- Plume crust (LIPs, tails) does not follow the ambient mantle (its 2950 kg/m³ is now lighter than
  hot ridge crust); #141 option C.
- GDH1's subsidence curve and the isostatic mantle density are unchanged with T_p (plan §4).
- Grid: ~110 km cells average magmatic and amagmatic ridge segments; the model's sea floor loses
  ~25% more heat than Earth's at the same temperature (above).
