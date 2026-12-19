# #208 remainder, step 0: does main reach the present day plausibly?

Plan: [../remaining-plan.md § Step 0](../remaining-plan.md). Runs: 8 seeds × 4000 Myr of main
`3b5baa6` (= main `251f63e`/`6dd490b` after #308 and #313: identical `src/`), `--snapshot-interval 100
--cell-dump`, 6 subdivisions, on GitHub runners. Results: `~/baselines/runs/3b5baa6-main-8x4000`
(registered in `~/baselines/INDEX.tsv`). Table: `longrun.py series <dir> --every 500`
([longrun.py](longrun.py)).

Framing: an Earth-like planet, not Earth; the bands below are plausibility bands, stated in the
plan before the runs, not targets.

## What happened to the runs

- Seeds 0 and 7 reached 4000 Myr (7315 s and 9108 s on a runner, 4 seeds per runner).
- **Seeds 1–6 aborted between 3557 and 3978 Myr on #306's speed limit**, always "by its
  deforming sheet at one of its samples", in a cooling mantle:

  | seed | abort at | T_p | sheet speed | limit (free-sinking speed at T_p) |
  |---|---|---|---|---|
  | 1 | 3751 Myr | 1326 °C | 77 cm/yr | 74 cm/yr |
  | 2 | 3560 Myr | 1408 °C | 278 cm/yr | 238 cm/yr |
  | 3 | 3978 Myr | 1331 °C | 137 cm/yr | 80 cm/yr |
  | 4 | 3557 Myr | 1333 °C | 91 cm/yr | 83 cm/yr |
  | 5 | 3761 Myr | 1350 °C | 144 cm/yr | 106 cm/yr |
  | 6 | 3818 Myr | 1343 °C | 100 cm/yr | 96 cm/yr |

  The runs' data up to the abort is valid (last snapshot 3500–3900 Myr). The aborts are the
  sheet-speed spikes of #302/#303 meeting #306's limit; nothing in them points at the ridge crust
  (5.5–11.7 km of new crust at that time, far from the linear law's zero at 1262.5 °C). The
  question of the limit is with Sebastian (orchestrator); this task does not change it.
- The runs were first reported as "no result" because of the sweep workflow's `bash -e` bug
  (fixed by #313); the orchestrator recovered the artifacts.

## Series (mean (min..max) over the seeds; from 4000 Myr only seeds 0 and 7)

| | 0 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 | 3500 | 4000 [2] |
|---|---|---|---|---|---|---|---|---|---|
| T_p (°C) | 1550 | 1582 | 1583 | 1565 | 1532 | 1490 | 1440 | 1385 (1338..1455) | 1373 (1334..1411) |
| dT_p/dt (K/Gyr, last 100 Myr) | – | +30 | −15 | −49 | −74 | −84 | −105 | −106 | −93 |
| mantle radiogenic heat (TW) | 51.2 | 40.0 | 32.6 | 27.3 | 23.2 | 20.1 | 17.8 | 16.0 | 14.4 |
| loss oceanic / continental (TW) | 38.4/3.7 | 41.6/4.2 | 41.0/4.9 | 41.6/5.0 | 40.2/5.3 | 38.9/5.0 | 39.0/5.1 | 37.5/4.7 | 33.3/4.7 |
| mantle Urey ratio | 1.22 | 0.88 | 0.71 | 0.59 | 0.51 | 0.46 | 0.40 | 0.38 | 0.38 |
| new oceanic crust, < 10 Myr (km) | 23.0 | 23.8 | 23.9 | 22.8 | 20.3 | 17.5 | 13.8 | 9.6 (5.9..14.9) | 8.6 (5.6..11.6) |
| depth < 5 Myr / ≥ 100 Myr (m) | −2726/−5152 | −3013/−5249 | −3176/−5157 | −3152/−5179 | −3316/−5226 | −3407/−5163 | −3536/−5304 | −3769/−5095 | −4291/−5804 |
| sea-floor production (km²/yr) | – | 4.6 | 4.2 | 4.4 | 4.5 | 4.4 | 4.9 | 5.0 | 4.5 |
| mean plate speed (cm/yr) | 0 | 2.7 | 2.8 | 2.7 | 3.1 | 3.2 | 3.0 | 2.9 | 2.5 |
| plates / largest (%) | 21/27 | 32/25 | 31/31 | 29/32 | 33/32 | 25/36 | 26/40 | 26/44 | 24/66 |
| continental share of cells (%) | 40.0 | 35.5 | 36.0 | 36.6 | 37.0 | 37.0 | 37.7 | 38.8 (32..49) | 46.0 (42..50) |
| felsic crust (10⁹ Gt) | 18.2 | 15.8 | 15.8 | 16.7 | 17.0 | 17.3 | 17.5 | 17.9 (16.5..19.7) | 19.4 (18.3..20.4) |
| crust thickness 10/50/90% (km) | 25/34/35 | 24/35/42 | 26/37/43 | 25/36/45 | 24/37/45 | 23/36/46 | 22/35/44 | 20/33/41 | 21/34/39 |
| arcs / eclogite foundering (Gt/yr) | – | 10.6/−5.8 | 10.0/−6.7 | 10.0/−8.6 | 9.6/−8.3 | 8.5/−7.4 | 8.6/−6.5 | 7.7/−2.0 | 6.8/−1.2 |
| land (% of the surface) | 0 | 14.3 | 18.0 | 20.1 | 20.2 | 23.4 | 25.6 | 26.5 (13..33) | 21.8 (9.6..34) |
| flooded continental crust (%) | 100 | 62 | 52 | 48 | 49 | 41 | 37 | 40 | 55 |
| freeboard (m) | −1537 | −736 | −423 | −442 | −249 | −22 | +18 | −201 | −570 |
| global temperature (°C) | 34.3 | 22.4 | 23.9 | 24.8 | 25.4 | 25.5 | 27.3 | 27.3 | 28.8 |
| permanent ice (%) | 0 | 2.6 | 0.5 | 0.1 | 0.7 | 0.6 | 0.9 | 0.2 | 0 |
| pCO₂ (bar) | 7.2 | 0.82 | 0.67 | 0.47 | 0.28 | 0.18 | 0.11 | 0.04 | 0.01 |
| CO₂ sources / sinks (Tmol/yr) | – | 13.0/11.7 | 11.9/12.3 | 12.7/12.8 | 11.9/12.0 | 11.6/11.7 | 11.5/11.6 | 9.6/9.6 | 7.1/7.2 |
| solar constant (W/m²) / day (h) | 1008/13.2 | 1042/14.4 | 1078/15.7 | 1117/16.9 | 1158/17.7 | 1203/18.5 | 1252/20.1 | 1304/21.8 | 1361/24.0 |
| carbon closure (relative) | – | 2e-14 | 2e-14 | 1e-14 | 1e-14 | 1e-14 | 1e-14 | 1e-14 | 2e-14 |
| sea-level budget remainder (m) | – | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 | 0.000 |
| unsettled velocity solves (per 100 Myr) | 0 | 9 | 14 | 23 | 29 | 33 | 38 | 39 | 55 |
| wall time per 100 Myr (s, runner) | – | 168 | 181 | 176 | 202 | 186 | 187 | 160 | 154 |

## Against the bands

Per seed at its last valid snapshot (3500–4000 Myr), and the seed mean:

| quantity | band | result | |
|---|---|---|---|
| T_p | 1250–1450 °C, falling after the peak | 1332–1413 °C (mean 1373 at 4000, 1385 at 3500); peak ~1585 °C at ~800–1000 Myr, then monotone | ✓ |
| dT_p/dt | −30 to −150 K/Gyr | −93 to −106 K/Gyr over 3000–4000 Myr | ✓ |
| mantle Urey ratio | 0.2–0.5 | 0.38 | ✓ |
| new ridge crust at fast spreading | ≥ 3 km | 5.5–11.7 km (< 10 Myr crust) in every seed | ✓ (gate B below) |
| felsic crust | ±25% of its 500–1000 Myr mean (15.8 × 10⁹ Gt); trend 2000–4000 within ±5%/Gyr | last snapshot −2% to +29% (seed 7 +29%, seed 0 +16%); per-seed change since 2000 Myr −13% to +17%, mean +3% in ~1.7 Gyr (~+2%/Gyr) | ✓ mean, seed 7 out (below) |
| continental share | 20–45% | 29–50% (seed 7 49.7%, mean 37–46%) | ✓ mean, seed 7 out (below) |
| land | 5–40%, expected to rise | 9.6–35.8%; mean rises 18 → 26% from 1000 to 3500 Myr | ✓ |
| global temperature | 0–40 °C, ice < 50% | 22–32 °C, ice ≤ 4% | ✓ |
| day | 24.0 h at 4000 | 24.0 h | ✓ |
| plate speed | 1–10 cm/yr, no runaway abort | mean 2.5–3.2 cm/yr; **6 of 8 seeds abort** (above) | ✗ (finding 1) |
| budgets | closure < 10⁻⁹, sea-level remainder < 10⁻³ m | ≤ 7 × 10⁻¹⁴; 0.000 m | ✓ |
| runtime | ≤ 2× the first 1000 Myr | 154–202 s per 100 Myr throughout | ✓ |

**Gate B.** All 8 seeds still make ≥ 5.5 km of new crust at their last snapshot (3500–4000 Myr,
T_p ≥ 1326 °C). The linear law's zero (1262.5 °C) is reached only later, as in the single 5000 Myr
seed (`f457382`), which aborted at 4934 Myr with zero-thickness new crust. B is required for runs
past the present day, as planned.

## Findings

1. **Runaway aborts late in the run (6 of 8 seeds, 3557–3978 Myr).** Mechanism: single-sample
   sheet speeds of 77–278 cm/yr (#302/#303's spikes) above #306's limit, which falls with T_p
   (74–106 cm/yr at 1326–1350 °C). Not a ridge-melt effect. It is with Sebastian; existing issues
   #302/#303/#306. With #208's pieces A and B, 6 of the 7 AB4000 seeds that ran reached 4000 Myr
   (results.md), which is suggestive but not a mechanism.
2. **The felsic crust is near-steady on average but drifts per seed** (−13% to +17% over
   2000–3500/4000 Myr; seed 7 +29% against its 500–1000 Myr level, with 49.7% continental cells).
   Mechanism: eclogite foundering falls from −8.6 Gt/yr at 1500 Myr to −1.2 Gt/yr at 4000 Myr as
   the mantle cools and the lower crust gets colder (#298's geotherm), while arc production falls
   less (10 → 6.8 Gt/yr); subduction erosion and sediment subduction stay at 2–4 Gt/yr each. So a
   seed whose arcs stay active grows. Within the scope of #304 (foundering) and #268; no new issue.
3. **The sea floor deepens as the mantle cools** (ridge −2.7 → −4.3 km, old floor unchanged):
   in main only through the thinner ridge crust; piece A adds the thermal amplitude and residue.
4. **The climate warms slowly to 29 °C at 4000 Myr** while pCO₂ falls to 0.01 bar: the Sun
   brightens by 35% and the carbonate–silicate cycle draws CO₂ down to near its floor. Not a band
   violation (0–40 °C); the remaining CO₂ leverage is small at the present day. A biotic planet
   would differ (biotic weathering), deferred by decision (barren first).
5. **Mantle heat loss** stays ~38–42 TW oceanic for 3500 Myr and falls only late (33 TW): the
   model's loss depends weakly on T_p (Korenaga-like sluggish plates, #275), so the mantle cools by
   its falling radiogenic heat; the 4–5 TW of the margin cells (#272) are an accepted grid effect
   (#64) and part of the undershoot of the Urey ratio's lower end is theirs.
