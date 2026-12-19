# #208 remainder: pieces B and A, results

Plan: [../remaining-plan.md](../remaining-plan.md) (review: [../review-remaining-plan.md](../review-remaining-plan.md)).
Step 0 (main to the present day): [results-longrun.md](results-longrun.md). Independent review of
these results: [../review-remaining-results.md](../review-remaining-results.md). Script:
[longrun.py](longrun.py) (`compare NEW BASE --windows …`: per-seed window means, paired
differences, exact sign-flip test, Holm over land, flooded share, T and T_p).

Framing: an Earth-like planet, not Earth; plausibility, conservation and processes, not Earth's
numbers; ~110 km cells accepted (#64). No parameter was fitted: B uses the code's 7 km at 1350 °C
and the 1120 °C solidus; A uses the slab column's β = 0.04 and the plates' `α ΔT` factor.

## What changed

- **B, `thermal.melt_column` (on).** New ridge crust `7 km × ((T_p − 1120)/230)²`
  (`RidgeMelt`, `crust.rs`) instead of the provisional line `7 km + 80 m/K × (T_p − 1350)`. 24.5 km
  at 1550 °C (line 23.0), 27.4 at 1575, 14.4 at 1450 (15.0), 4.3 at 1300 (3.0), 0.8 at 1200 (0);
  zero only at the dry solidus, 1120 °C. Implied productivity 10%/GPa (test). The extra-melt
  tracer, the CO₂ per melt (per area unchanged: ∝ column), the underplating's ridge mass and the
  deep slab use the same law. `SURFACE_SOLIDUS` is in one place.
- **A, `lithosphere.elevation_thermal` and `lithosphere.elevation_residue` (on).** The dry
  elevation of oceanic and arc lithosphere (`thermal_weight`) is
  `crust + sediment + w (s × thermal_uplift(age) + β m_x/ρ_m) − COMPENSATION`, with `s = (T_p − 10)/1340`
  and `m_x` the signed extra-melt mass (`depletion_column`; −β H₀ρ₀/ρ_m ≈ −250 m where ridges stop
  melting). `removal_isostatic_density` follows the residue term (erosion's isostasy; test). The
  subduction polarity keeps today's isostasy. Residue needs B (`validate()` rejects A-residue with
  the line). Log: `mantle:` line ends with `sea-floor isostasy: thermal ×s, residue … m dry`.
- Readers of the elevation that change with A: sea level and everything on the surface (land,
  erosion, climate, carbon), crustal flow and hole flow between samples
  (`boundaries.rs`), distinct-sample matching (`matching.rs`), sea-floor alteration capacity by
  submergence (`mod.rs`). No plate force reads it.

## Checks (bit identity, tests)

State hashes, seed 0, t = 0 and 50 Myr (native and `--web-math`):

| comparison | result |
|---|---|
| B's commit with `thermal.melt_column=0` vs main | equal (native, web-math) |
| B on at 1350 °C fixed (`start_temperature=1350, evolve=0, crust_heat_decay=0`) vs main's same | equal |
| A off (`elevation_residue=0, elevation_thermal=0`) vs B on | equal (native, web-math) |
| A and B on at 1350 °C fixed vs main's same | equal |
| final code, all three switches off vs main | equal (native, web-math) |

Tests (774 pass; CI-clean with `CARGO_BUILD_WARNINGS=deny`, clippy incl. wasm32, doc): the
column law's values, convexity and crossing with the line; productivity 10 ± 1%/GPa; CO₂ per area
= column for both laws; the tracer `1 − H₀ρ₀/(Hρ)`; cold-mantle audit at 1100–1300 °C (crust,
coupling, lid, bending, a 20-step planet at 1250 and 1100 °C); residue rise `β m_x/ρ_m` at +225 K
(745 m dry); `(s − 1) × thermal_uplift(200)` on 200 Myr hot floor; continental columns unmoved;
continuity through 1350 °C and to `−β H₀ρ₀/ρ_m`; `depletion_buoyancy == depletion_column.max(0)`;
the isostasy with `lithosphere.column=0`; removal density vs `dry_elevation` for hot oceanic, arc
and thick columns; a 20-step planet: sea-level remainder < 10⁻⁶ m, mass ledger closes, sea level
higher with A. Three tests changed their setup: the 1550 °C start crust is 24.47 km (was 23); the
cover-cohort bookkeeping test needs land at 4 Myr and runs with A off; the 1100 °C smoke test
disables #306's speed limit (2 cm/yr at 1100 °C, exceeded at once).

## Runs

| arm | model | seeds × Myr | runs | result dir |
|---|---|---|---|---|
| M | main `3b5baa6` (= `251f63e`) | 8 × 4000 | 8 (6 aborted 3557–3978 Myr, step 0) | `~/baselines/runs/3b5baa6-main-8x4000` |
| B300 | B on, A off | 8 × 300 | 8 | `agent-scratch/runs/B300` |
| AB300 | B and A | 8 × 300 | 8 | `agent-scratch/runs/AB300` |
| AB1000 | B and A | 8 × 1000 | 8 | `agent-scratch/runs/AB1000` |
| cold gate | B and A, 1280 °C fixed, `speed_limit=0` | 2 × 200 | 2 (+2 lost, below) | `agent-scratch/runs/cold-nolimit` |
| AB4000 | B and A | 7 × 4000 (seeds 1–7) + seed 0 to 5000 | 8 (seed 0 aborted at 3716 Myr, seed 6 at 3739 Myr) | `agent-scratch/runs/AB4000` |

M1000 is M's first 1000 Myr (the trajectory does not depend on `--duration`: the hashes of
`f457382`'s 1000 and 5000 Myr runs agree snapshot by snapshot), so no separate 1000 Myr baseline
was run. Runs executed: 44 (all on GitHub runners); the first cold gate ×2 gave no result (below). AB
seed 0 (to 5000 Myr) failed twice with "no result" in runsd (the sweep workflow's `bash -e` bug,
fixed by #313); its second attempt's artifact was downloaded from GitHub (run 50535048247): it
aborted on #306's speed limit at 3716 Myr (sheet 88.5 > 85 cm/yr at T_p 1335 °C) and is AB4000's
seed 0 (valid data to 3700 Myr).
8 reruns were cancelled before they started, because the orchestrator recovered the artifacts of
main's seeds 1–6. Within the approved 41 (58 with reserves).

## B alone (B300 vs main, 8 seeds)

| | t = 0 | 100–300 Myr |
|---|---|---|
| new crust < 10 Myr (km) | 24.5 vs 23.0 | 24.4 vs 22.6 (+1.8, p 0.008) |
| ridge depth (m) | +85 | +57 (n.s.) |
| freeboard (m) | −127 | −6 (n.s.) |
| land (points) | 0 | −1.0 (−3.7..+1.9, p 0.16) |
| T, pCO₂, T_p, speed, plates | = | all n.s. (|ΔT| 0.1 K, ΔT_p −0.9 K) |

Screen passed: no failures; crust thicker as the law says; the sea floor slightly shallower; land and climate move in the direction thicker crust implies but
within the seed spread; ridge CO₂ unchanged (per area ∝ column for both laws).

## A on top of B (AB300 vs B300, 8 seeds)

| | t = 0 | 100–300 Myr |
|---|---|---|
| sea level (dry offset) | +431 m | +472 m |
| `s` / residue term (oceanic mean, dry) | 1.15 / +635 m | 1.16 / +634 m |
| ridge depth / old floor (m) | +672 / +310 | +674 / +125 |
| freeboard (m) | −626 | −764 (all seeds, p 0.008) |
| land (points) | 0 (no land either way) | **−5.8 (−9.8..−3.0), Holm p 0.031** |
| flooded continental crust (points) | 0 | +16.3 |
| T (K) | 0 | +1.7 (+0.4..+2.9), Holm p 0.031 |
| pCO₂ (bar) / ice (points) | 0 | +0.17 / −0.9 |
| T_p, speed, plates, production | = | n.s. (ΔT_p −0.7 K) |

Prediction (plan): land −2 to −8 points, sea level up 0.3–0.6 km against the continents at
t = 0. Both met; sign and size as predicted. Screen passed.

## B and A over 1000 Myr (AB1000 vs main, 8 seeds)

| 200–1000 Myr | AB | main | AB − main (range) | p |
|---|---|---|---|---|
| land (%) | 8.9 | 15.9 | **−7.0 (−9.7..−1.6)** | Holm 0.031 |
| flooded continental crust (%) | 75.8 | 56.6 | +19.2 (+2.4..+28.9) | Holm 0.031 |
| freeboard (m) | −1360 | −573 | −787 | 0.008 |
| global T (°C) | 24.6 | 22.7 | +1.9 (+0.5..+3.0) | Holm 0.031 |
| T_p at 1000 Myr (°C) | 1585 | 1583 | +2.4 (−8.8..+18.8) | Holm 0.53 |
| ridge depth (m) | −2218 | −3038 | +820 | 0.008 |
| new crust < 10 Myr (km) | 26.1 | 23.7 | +2.4 | 0.008 |
| speed (cm/yr) / plates / production | 2.80/30.5/4.26 | 2.76/31.0/4.40 | n.s. | |
| sea-floor CO₂ sink (Tmol/yr) | 10.1 | 9.0 | +1.1 | 0.008 |
| pCO₂ (bar) / ice (%) | 0.90/1.1 | 0.82/2.0 | +0.07/−0.9 | 0.04/0.02 |

Land over 200–1000 Myr: 8.9% on average (seed mean 7.2% at 500 Myr, 10.6% at 1000 Myr). The
seed mean stays above phase 3's 5% guardrail, **but single seeds do not**: per-seed means over
200–1000 Myr are 2.5% (seed 2), 6.6, 6.9, 8.3, 9.1, 10.9, 12.7 and 14.4%; minima 0.7% (seed 2 at
200 Myr), 1.9% (seed 4), 2.1% (seed 1). As the plan says, this is a finding for decision 2, not a
reason to change β or the ocean. The early planet is a near-water world with archipelagos, emerging as the mantle cools
(results below), as decision 2 anticipated. The tectonics do not move beyond the seed spread.
Budgets: carbon closure ≤ 6 × 10⁻¹⁴, sea-level remainder 0.000 m, no failures. AB1000 passed the
gate for AB4000.

## Cold gate (1280 °C fixed, 2 seeds × 200 Myr)

The first submission (with #306's speed limit) failed on GitHub without logs (the pre-#313
workflow). Locally, seed 0 aborted in step 40 on the speed limit (sheet 68 cm/yr, limit 37 cm/yr at
1280 °C). **Main aborts too at a fixed 1280 °C** (seed 0 in step 59, seed 1 in step 24; B with A's thermal
term but no residue term:
seed 0 in step 140, seed 1 survives 200 Myr): the speed limit, not B or A. Rerun with
`speed_limit=0` (the check for non-finite speeds stays): both seeds finish 200 Myr; new crust
3.39 km at t = 0 (`= 7 km × (160/230)²`), 3.1–3.3 km < 10 Myr later (finite, > 0);
`s` = 0.948, residue −119 to −127 m (a cooler mantle's floor lies deeper, as it should);
budgets close (closure ≤ 4 × 10⁻¹⁵, sea-level remainder 0); the climate cools to 11 °C with 14% ice at 200 Myr (fixed cold mantle and the
faint early Sun, a plausibility check only; no snowball). Passed (plumbing check).

## B and A to the present day (AB4000 vs main)

AB: seeds 1–5 and 7 reached 4000 Myr; seed 0 aborted on #306's speed limit at 3716 Myr, seed 6
at 3739 Myr (sheet 114 > 98 cm/yr at T_p 1345 °C). Main: seeds 0 and 7 reached 4000 Myr, 1–6
aborted on the speed limit at 3557–3978 Myr. Paired comparison over all 8 seeds (both arms valid
to 3500 Myr; smallest possible p 0.008; `~/tasks/issue-208-remaining/cmp-AB4000-M-s0-7.md`):

| window | land (points) | flooded (points) | freeboard (m) | sea level (m) | ΔT (K) | ΔT_p at end (K) | Δ felsic (10⁹ Gt) |
|---|---|---|---|---|---|---|---|
| 1000–1500 | −6.5 (p 0.016) | +17.5 | −706 | +695 | +1.24 (0.008) | +5.6 | +0.6 |
| 1500–2000 | −4.7 (0.039) | +13.3 | −595 | +651 | +0.86 (0.023) | +10.2 (0.047) | +0.8 |
| 2000–2500 | +0.1 | +0.6 | −275 | +603 | +0.9 | +11.8 | +1.6 (0.016) |
| 2500–3000 | +1.3 | −2.7 | −13 | +414 | +0.2 | +15.4 | +1.9 (0.016) |
| 3000–3500 | +2.4 | −4.3 | +132 | +258 | −0.5 | +19.8 (−30..+96) | +1.7 (0.016) |

Holm over land, flooded, T and T_p: 0.03–0.05 for the three surface quantities in 1000–1500 Myr
(T_p 0.20), 0.09–0.12 in 1500–2000 Myr (all four), ≥ 0.94 afterwards.

AB4000 at 4000 Myr (seeds 1–5, 7) against step 0's bands
([results-longrun.md](results-longrun.md)):

| quantity | band | AB4000 | |
|---|---|---|---|
| T_p | 1250–1450 °C, falling after the peak | 1373 (1353–1393) °C, falling since ~1000 Myr | ✓ |
| dT_p/dt | −30 to −150 K/Gyr | −85 (−119..−43) | ✓ |
| Urey ratio | 0.2–0.5 | 0.38 (0.34–0.49) | ✓ |
| new ridge crust | ≥ 3 km at every snapshot | min over all runs 6.9 km, 8.2 (7.1–9.5) km at 4000 Myr; the law at 1373 °C gives 8.5 km | ✓ |
| felsic crust | ±25% of its 500–1000 Myr mean; trend 2000–4000 within ±5%/Gyr | last snapshot +7% to +37% (seed 5 +36.7%, seed 3 +25.2%); trend −1 to +10%/Gyr (seed 5 +10%) | seeds 5 and 3 out (finding 2) |
| continental share | 20–45% | 39 (33–43)% | ✓ |
| land | expected to rise | 7% (500 Myr) → 31% (3500) → 32 (27–39)% (4000), rising at every 500 Myr step of the mean | ✓ |
| climate | — | T 29.3 (26.4–33.7) °C, ice ≤ 0.2%, pCO₂ 0.03 bar, day 24.0 h | as main (results-longrun finding 4) |
| budgets | — | carbon closure ≤ 8.4 × 10⁻¹⁴ over all runs, sea-level remainder 0.00 m | ✓ |

A's terms fade with the mantle: `s` 1.17 → 1.04 → 1.02 and the residue term +694 → +146 → +65 m
(dry) at 500, 3500 and 4000 Myr.

Findings:

1. **The flooding difference disappears by ~2000 Myr, earlier than A's terms.** Land −6.5
   points at 1000–1500 Myr, zero at 2000–2500 Myr, although sea level is still +600 m higher
   then. The continents stand higher in AB (median continental column +1.4 → +2.9 km thicker,
   continental mass +0.8 → +1.8 × 10⁹ Gt over 1000–2500 Myr), so the freeboard recovers
   before A's terms fade: finding 2 causes most of the recovery, the fading of A's terms the rest.
2. **The continental and felsic crust grows more with A and B**: felsic +0.6 → +1.9 × 10⁹ Gt
   (+10%), positive in 7 of 8 seeds from 2000 Myr (p 0.016, a secondary quantity, not
   Holm-adjusted); seeds 5 and 3 leave the felsic band. In the crust budget (AB − main, Gt/yr):
   less sediment is subducted (+1.0 to +1.25 over 1000–2500 Myr, p ≤ 0.047), more ridge melt is
   underplated (+1.0 to +1.7, p 0.008–0.062; the underplating's ridge mass follows B's law and the
   slightly warmer mantle), arcs add slightly less (−0.3 to −0.6, n.s.), and more crust founders
   (−1.4 to −2.9). The first follows from A's flooding (less exposed crust, less erosion and
   sediment to subduct); the second from B. Neither is a plate force. This is a reading of the
   budget diagnostics, not a tested attribution.
3. **The mantle ends warmer** (+6 → +20 K, Holm p ≥ 0.2 except an unadjusted 0.047 at 2000 Myr),
   with plate count and speed unchanged; the plan's "find the path" rule (Holm p < 0.05 for speed,
   plates or T_p) is not triggered.
4. **Aborts on the speed limit**: before 4000 Myr AB aborted in 2 of 8 seeds (0, 6; at 3716 and
   3739 Myr), main in 6 of 8 (1–6). Suggestive only; the limit is #306's and its spikes are
   #302/#303's sheet. AB's warmer mantle raises the limit (it grows with T_p), so A and B can
   contribute through the temperature.

## The 5000 Myr crash (`f457382` seed 0, 4934 Myr)

What its log shows: with the linear law, new ridge crust (< 10 Myr) falls from 5.7 km at
4000 Myr to 0.29 km at 4800 Myr and zero at 4900 Myr (T_p 1258 °C, below the law's 1262.5 °C
zero). From 4921 Myr 755 → 519 samples (9.4 → 6.5 × 10⁶ km²) of sea floor are thinner than the
500 m alteration depth and spill 2.4 → 6.8 × 10¹⁸ mol of carbon per step. At 4934 Myr the lakes
report 3.7 × 10³⁵ m³ of the planet's 1.6 × 10¹⁸ m³ of water (#280's hydrology taking the ocean
for a lake), the climate mean goes to −6 × 10¹⁴ °C and the sheet panics (`sheet.rs:1876`). The
column law gives 2.5 km of new crust at 1258 °C instead of zero, so B removes the zero-crust state.
**Whether B removes the crash is not shown**: the AB run of seed 0 to 5000 Myr aborted on #306's
speed limit at 3716 Myr, before reaching the cold mantle. Testing it needs a run past 4934 Myr,
i.e. a decision on how to run with the speed limit (orchestrator/Sebastian). The impossible lake
volume is a hydrology bug (#280) and is not fixed here.

## Decisions / caveats for Sebastian

- A floods the early planet further: land 8.9% instead of 15.9% over 200–1000 Myr, +1.9 K; one
  seed of eight averages 2.5% (minimum 0.7%), below phase 3's 5% guardrail. Gone by ~2000 Myr.
  On by default (decision 2); the alternatives are decision 2's other options.
- B's crust reaches zero only at 1120 °C; ridge crust ~8.2 km at 4000 Myr (T_p ~1373 °C).
- With A and B the continental and felsic crust grows ~10% more by 3500 Myr; two seeds of eight
  leave the felsic band.
- #306's speed limit aborts main in 6 of 8 seeds before 4000 Myr and AB in 2 of 8; at a fixed
  1280 °C it aborts main within 60 Myr. The 5000 Myr check of B is open (blocked by the limit).
