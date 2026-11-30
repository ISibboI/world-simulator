# #233 results: marble, carbonate kept in the crystalline crust

Model: [plan.md](plan.md), with the changes after the [plan review](review-plan.md) (§7).
Independent evaluation: [review-results.md](review-results.md) (no major findings; its
corrections are included below).
Code at `50df94b` (branch `agent/issue-233`, stacked on #236). Runs on GitHub runners:

- default barren, 8 seeds × 1000 Myr, against #236's head (`cb6ecbc` runs; the head adds only
  notes);
- the same with no renewed decarbonation of crust that was in an orogeny before
  (`--set marble_reheating_interval=1e9`), 4 seeds;
- `--biosphere modern --epoch 4`, 4 seeds, as a regression check against #236's modern runs.

Means of 200–1000 Myr per seed, then mean ± SD over seeds; numbers from
[`analyse.py`](analyse.py) (`analyse.py NEW_DIR BASE_DIR`).

Project goal: an Earth-like planet, not Earth; Earth values are orientation only (*mem.*: from
memory).

## 1. Barren planet (default)

### The marble reservoir

| 10¹⁸ mol C | #236 (booked sink) | #233 (in the samples) |
|---|---|---|
| "in crust" at 1000 Myr | 501 ± 142 | **325 ± 71** |
| share of the crust's carbonate (with the sediment) at 1000 Myr | ~29% | 21 ± 7% |
| on crust of continental origin | — | 86 ± 9% |

Over time (ensemble means; the full table is in `analyse.py`'s output):

| Myr | 100 | 200 | 300 | 500 | 700 | 900 | 1000 |
|---|---|---|---|---|---|---|---|
| #236 booked | 11 | 42 | 94 | 224 | 313 | 427 | 501 |
| #233 marble | 10 | 33 | 71 | 144 | 206 | 271 | 325 |

The reservoir grows the whole run, ~0.37 × 10¹⁸ mol/Myr after 200 Myr, against 0.57 for the
booked sink. It is not in steady state after 1 Gyr: its turnover time (reservoir / outflows over
500–1000 Myr) is **~970 ± 390 Myr**. A planet whose crust starts without marble builds it up over
billions of years, as Earth's continents did. At the present turnover it would level off near
~580 × 10¹⁸ mol.

### Its flows (Tmol C/yr, 200–1000 Myr)

| | |
|---|---|
| **formed** (carbonate that became crust without decarbonating) | **0.60 ± 0.12** |
| – burial metamorphism | 0.12 |
| – stacked in collisions | 0.29 |
| – accretionary wedges | 0.19 |
| **eroded** (weathers like limestone: dissolved, precipitated again) | **0.15 ± 0.04** |
| **subducted** (with the slab and by subduction erosion; half returns at arcs) | 0.05 ± 0.01 |
| **decarbonated when heated again** (metamorphic CO₂) | **0.031 ± 0.007** |
| marble in crust stacked in collisions (heated again) | 0.33 ± 0.13 |
| lost with crust by no counted process, at 1000 Myr | 0.53 ± 0.31 × 10¹⁸ mol (0.1% of the formed marble) |

- **Formation** equals #200's booked inflow (the same carbonate, now put on the samples).
- **Weathering**: the eroded marble is ~2.5% of the carbonate the surface processes dissolve and
  precipitate again (~6 Tmol/yr). It sits mostly on continental crust at ~0.010 mol/kg (0.1 wt%
  carbonate, 0.018 mol/kg at 1000 Myr), so it comes out slowly. The bedrock at the land surface
  is ~0.1% carbonate; the silicate supply is lowered by that much.
- **Renewed decarbonation** is small: 0.03 Tmol/yr, 7% of the metamorphic CO₂ (0.44). 0.33
  Tmol/yr of marble goes through collisions again, but ~80% of it within 50 Myr of its last
  orogeny (0.031 = 0.5 × 0.062 decarbonated): the grid's collision churn (review M1) restacks the same belt. Those passes do not
  decarbonate (`marble_reheating_interval`). With every pass decarbonating 0.5, renewed
  decarbonation would be ~0.16 Tmol/yr and mostly an artefact of the churn.
- **Subduction**: 0.05 Tmol/yr. The marble sits on continental crust, which seldom subducts;
  subduction erosion of the underside does not take it (it lies in the upper crust, review M2).

**Timing in orogenies.** Per snapshot (20 Myr, n = 328 after 200 Myr), the marble heated again
follows collision stacking (correlation 0.63), the renewed decarbonation less closely (0.21; per
seed −0.12 to 0.76): only crust whose last orogeny is older than 50 Myr decarbonates, so the CO₂
comes from orogenies that rework old belts, not from every collision. Example, seed 1: in
a collision episode at 560–680 Myr, 0.6–1.5 Tmol/yr of marble is restacked and 0.06–0.14 Tmol/yr
decarbonates (2–4× the mean); over 680–800 Myr the restacking goes on at ~1 Tmol/yr, but the
decarbonation drops to 0.02–0.04, because that belt's crust is now recently orogenic.

### Climate, φ, degassing

| 200–1000 Myr | #236 | #233 |
|---|---|---|
| pCO₂ (bar) | 0.422 ± 0.071 | 0.441 ± 0.078 |
| pCO₂ at 1000 Myr (bar) | 0.350 ± 0.051 | 0.336 ± 0.089 |
| temperature (°C) | 15.6 ± 0.8 | 15.7 ± 0.7 |
| φ | 1.21 ± 0.16 | 1.21 ± 0.17 |
| sources (Tmol/yr): ridges / arcs / plumes / metamorphic | 3.24 / 6.05 / 1.04 / 0.39 | 3.23 / 6.18 / 1.08 / 0.44 |
| sinks: land / sea floor | 2.64 / 8.12 | 2.61 / 8.36 |
| sediment carbonate at 1000 Myr (10¹⁸ mol) | 1210 ± 334 | 1282 ± 288 |
| exogenic carbon at 1000 Myr (10¹⁸ mol) | 111 ± 13 | 107 ± 23 |

- The climate is unchanged within the seed scatter: pCO₂ +0.02 bar, temperature +0.05 K, φ
  equal. Seed by seed the differences are +0.02 ± 0.05 bar and +0.05 ± 0.55 K (standard errors
  ~0.02 bar and ~0.2 K): smaller changes cannot be resolved. The runs are chaotic, so pairing
  the seeds does not reduce the noise. The extra degassing (metamorphic +0.05, arcs +0.13 including 0.025 of returned marble)
  is within the scatter, and the sinks follow.
- The review (M3) expected an upward drift after the calibration, because marble starts at 0
  and its CO₂ grows later. Per 100 Myr bin, pCO₂ is 0.01–0.05 bar higher over 100–800 Myr and
  equal or lower after it. The temperature is +0.9 K higher over 900–1000 Myr (6 of 8 seeds,
  seed 4 +4.1 K) while pCO₂ is lower there: not a CO₂ effect, and within the scatter. No drift
  beyond the scatter: the marble's CO₂ (0.03 + 0.025 Tmol/yr) is small against ~11 Tmol/yr.
- The ~176 × 10¹⁸ mol that the booked sink held more at 1000 Myr went back to the exogenic
  carbon through weathering and on into the other reservoirs; the differences of the sediment
  carbonate (+72), the altered sea floor (+22) and the exogenic carbon (107 vs 111) are all
  within the seed scatter.

### Without renewed decarbonation of orogenic crust (sensitivity, 4 seeds)

`marble_reheating_interval = 1e9`: crust that was in an orogeny never decarbonates again (crust
without an orogeny mark still decarbonates at its first stacking, its first metamorphism).
Renewed decarbonation 0.015 instead of 0.031 Tmol/yr; marble 292 ± 40 vs 325 ± 71 (the 4 seeds
vs 8); pCO₂ 0.42 ± 0.04, temperature 16.3 ± 0.5 °C, metamorphic 0.40. All within the
scatter of the default. So never decarbonating marble again does not change the result. The
opposite bound, decarbonating at every restacking (~0.16 Tmol/yr estimated, ~0.1 Tmol/yr more
CO₂), was not run; at ~1% of the degassing it would also be within the scatter.

### Closure and checks

- The carbon books close to **≤ 2 × 10⁻¹⁴** of the reservoirs in every snapshot of every seed
  (max 1.5 × 10⁻¹⁴ on average). For the marble this is partly by construction (the reservoir is
  the inventory, `lost` the rest); what it shows is that its outflows reach the carbon cycle in
  the right amounts. The marble budget rebuilt from the flows per 100 Myr gives 324 × 10¹⁸ mol
  against 325 in the samples (independent evaluation).
- Marble lost by no counted process (merges, removed plates, overwritten hidden samples,
  additions without room): 0.53 ± 0.31 × 10¹⁸ mol over 1000 Myr, 0.1% of the formed marble;
  it never decreases between snapshots in any run (no path creates marble); booked to the
  mantle.
- **Switch off** (`--set carbon.marble=0`): state hashes identical to #236's head over 30 Myr
  (held CO₂, seed 1) and 20 Myr with `carbon.phi=1` (seed 2).
- Unit tests: burial metamorphism forms exactly `carbonate (1 − d) / M`; a collision decarbonates
  exactly `d` of the stacked marble (ledger closes with the CO₂ mass), none if the last orogeny
  is recent, and forms `(stacked − decarbonated) / M` from the sediment; wedges take exactly the
  accreted carbonate and the lower plate's marble is conserved; thinning from below keeps the
  marble, from the top takes it; the planet's carbon books close over 8 steps (held and active)
  with marble eroded; off leaves no marble.
- Local CI (fmt, clippy, tests, doc, wasm32 clippy) clean with `CARGO_BUILD_WARNINGS=deny`.

### Runtime

On GitHub 1259 ± 205 s against 1084 ± 153 s (both split over two machine classes, run on
different days). Locally, the same machine at the same time over 100 Myr: 105.9 s (on), 107.8 s
(off), 105.1 s (#236's head): **no measurable cost**. The GitHub difference is machine
variance.

## 2. Modern biosphere (regression check)

`--biosphere modern --epoch 4`, 4 seeds, against #236's modern runs. Modern is a regression
check only (φ clamped at 3 in both, a known modern-only issue).

| 200–1000 Myr | #236 | #233 |
|---|---|---|
| temperature (°C) | 24.5 ± 0.7 | 24.6 ± 0.8 |
| metamorphic / arcs (Tmol/yr) | 0.42 / 7.10 | 0.49 / 7.28 |
| sinks: land / sea floor | 4.98 / 7.00 | 5.47 / 6.88 |
| "in crust" at 1000 Myr (10¹⁸ mol) | 652 (booked) | **465 ± 81** (marble) |
| closure | ≤ 3 × 10⁻¹³ | ≤ 3 × 10⁻¹³ |

Marble formed 0.76, eroded 0.16, subducted 0.10, renewed decarbonation 0.05 Tmol/yr; lost 0.8 ×
10¹⁸ mol. Sediment carbonate +315 × 10¹⁸ mol and land sink +0.49 Tmol/yr, within the scatter of
4 seeds. No regression. (The runtime is not comparable: #236's modern runs were local.)

## 3. Plausibility (orientation, *mem.*)

- Earth's metamorphic CO₂ is estimated at the order of 1 Tmol/yr, mostly from Cenozoic
  collision belts (Kerrick & Caldeira 1998), and marble is common in orogens of all ages. The
  model's metamorphic source is 0.44 Tmol/yr with 7% from marble heated again: the right order
  for a planet with a thin (3%) carbonate cover at the start, whose carbonate is still building
  up.
- 21% of the crust's carbonate is marble after 1 Gyr, still rising; ~0.02 mol/kg (0.2 wt%
  carbonate) in crust of continental origin. Earth's continents, with billions of years of
  carbonate history, hold more; this planet's crust is young in carbonate terms.

## 4. Caveats

- **Initial marble is 0.** The barren start has a 3% carbonate cover but no carbonate in its
  basement (#200's research; Sebastian's decision). The reservoir therefore grows over the whole
  run.
- **Where the marble sits in the column** is not resolved. Thinning from below keeps it (it lies
  in the upper crust); erosion takes it at the column mean, which delivers it somewhat late where
  it really sits near the top. Likewise the metasediment scraped into accretionary wedges takes
  the column's mean concentration, so slightly too much marble subducts there.
- **Renewed decarbonation** uses #200's share (0.5) once per orogeny (50 Myr since the crust's
  last one). The share is the same law as the first metamorphism; the purer surviving marble
  probably decarbonates less. The sensitivity run shows this choice does not matter for the
  climate.
- **Altered oceanic crust** stacked into orogens (#234) keeps its carbon; marble decarbonates
  there. An asymmetry within #234's scope.
- Carbonate weathering in place (karst) is not modelled; only eroded marble dissolves.
- Grid (#64): collision churn restacks the same belts every few Myr; the reheating interval
  keeps it from decarbonating marble repeatedly.

## 5. Decisions for Sebastian

None required. Possible follow-ups: initial marble in the start's basement (if the start should
look like an older planet), and a lower share for renewed decarbonation (no effect on the
climate here).
