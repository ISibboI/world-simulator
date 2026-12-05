# #208 phase 1 results: Korenaga's crust (40% at every epoch) under a larger young ocean

> **Update 2026-12-05: the starting felsic offset was an artefact, now fixed** (§ "Starting
> felsic mass" at the end). The tables below are of the runs before the fix (`1d31367`); the
> fixed runs (`c52bd60`) are summarised in that section.

Decision (Sebastian on #239): the continental crust starts at ~40% at every epoch (see
[plan.md](plan.md), top). The first version (8% at epoch 0, Dhuime) is archived in
[results-v1-dhuime.md](results-v1-dhuime.md). Independent evaluation: [review-results.md](review-results.md).

Code at `1d31367` (the viewer-test commit after it changes no simulation code). Runs on GitHub
runners: barren default 8 seeds × 1000 Myr (`--duration 1000 --snapshot-interval 20`), modern
`--biosphere modern --epoch 4` 4 seeds. Baseline: #238 (= `main` at `cedef3e`, same code as
`37f687f`), its runs in `~/tasks/issue-232/runs/barren`. Numbers from [`analyse.py`](analyse.py).

## What the start is now

| | epoch 0 (default) | epoch 2 | epoch ≥ 4 |
|---|---|---|---|
| continental crust | 40% | 40% | 40% |
| ocean (× today's) | 1.5 | 1.25 | 1 |

`--present-day-start` keeps today's ocean at every epoch; `--continental-fraction` (default 0.4
again) and `--set ocean_volume=` override.

**Why the ocean ramp stays.** Korenaga et al. (2017) pair a full early crust with a larger early
ocean (net regassing since); a hotter mantle stores less water (Dong et al., 2021). With today's
crust the 1.5× ocean covers all of the generator's continents at t = 0 (0% land, the flooded
crust filled to the shelf, −120 m). The tectonics raises land at once (seed 0: 12% after the
first 1 Myr step, checked locally) and 9–24% by 20 Myr, with about half the continental crust
under water for ~500 Myr: in the direction of Flament et al. (2008)'s mostly submerged Archean
continents, though with more land than their ~2–3%. Phase 3's hotter mantle
(ridge depth, continental buoyancy) must revisit this start value.

## Barren default, 8 seeds × 1000 Myr, against #238

Mean (min–max over seeds).

| Myr | continental % #238 → new | land % | flooded % of continental crust | freeboard (m) | felsic (10⁹ Gt) |
|---|---|---|---|---|---|
| 0 | 40 → 40 | 30.9 → **0.0** | 23 → 100 | 756 → −120 | 17.4 → 18.2 |
| 20 | 38.4 → 38.5 | 31.4 → 16.1 (9–24) | 23 → 61 | 433 → −450 | 17.1 → 18.0 |
| 100 | 37.1 → 37.1 | 28.4 → 17.8 | 30 → 56 | 211 → −567 | 16.4 → 17.6 |
| 300 | 36.0 → 35.7 | 30.9 → 21.0 | 24 → 44 | 372 → −201 | 16.1 → 17.7 |
| 500 | 35.8 → 36.8 | 29.7 → 19.9 | 25 → 49 | 405 → −293 | 15.9 → 18.0 |
| 1000 | 33.8 → **36.3** (31–40) | 30.1 → **26.1** (14–31) | 24 → 32 | 542 → 72 | 15.5 → **18.4** |

- **Continental crust is near-steady**, as in Korenaga's picture: 40% → 36% (#238: 40% → 34%).
  The felsic mass changes by +1% (#238 −11%), but it also starts 5% higher (below, not
  understood), so the difference is not claimed as a physical effect.
- **Land: about half the continental crust under water** for the first ~500 Myr (16–21% land),
  rising to 26% by 1000 Myr as the tectonics builds relief: with 1.5× the water the long-term
  land is only ~4 points below #238's, so the tectonics sets it more than the ocean. The seeds
  spread widely at 1000 Myr (land 14–31%, freeboard −1160 to +1360 m). The 0% land at t = 0 is
  the generator's continents meeting the larger ocean, not a state the planet passes through.
- The logged "ocean volume" is the water in the basins (open water and pores), not the ocean
  parameter: it is 1.44× #238's at t = 0 and grows 2–7% over a run as the basins change; the
  parameter is exactly 1.5× and the sea-level budget closes (unexplained term 0.0000 m).
- Plates, plumes and speeds are as in #238 (e.g. 4.05 vs 3.9 cm/yr, 15 vs 16 plates at 1000 Myr).
- The initial felsic mass is 5% higher (18.2 vs 17.4 ×10⁹ Gt) at the same 40%. Not analysed;
  likely the initial sediment cover (emplaced at the Moho depth, with flooded crust filled to
  the shelf) is counted partly as felsic.

### Climate and carbon

| | #238 | new |
|---|---|---|
| T at 0 / 20 / 100 / 200 Myr (°C, snapshots) | 10.4 / 13.2 / 14.6 / 15.2 | 19.0 / 17.4 / 17.9 / 17.9 |
| T 200–1000 Myr (°C) | 17.1 ± 0.7 | **18.4 ± 0.8** |
| coldest step per seed (°C) | 8.8–12.3 (step 1) | 14.7–16.6 |
| permanently frozen 200–1000 Myr (%) | 0.9 ± 0.4 | 0.8 ± 0.6 |
| pCO₂ 0–100 / 200–1000 Myr (bar) | 0.538 / 0.529 ± 0.063 | 0.603 / **0.536 ± 0.047** |
| pCO₂ at 1000 Myr (bar) | 0.424 ± 0.075 | 0.435 ± 0.066 |
| sources 200–1000 (Tmol C/yr) | 10.9 | 10.9 |
| sinks 200–1000: land / sea floor | 2.69 / 8.23 | **2.02 / 8.94** |
| altered sea floor at the start (10¹⁸ mol, 8 seeds) | 298 | 320 |
| exogenic / sediment carbonate at 1000 Myr (10¹⁸ mol) | 130 / 1480 | 160 / 1380 |
| closure residual (relative, max) | ~1e-14 | **2.6e-14** |
| runtime (s, GitHub) | 1222–1617 | 998–1478 |

- **1.3 K warmer at the same CO₂** over 200–1000 Myr: less land (20–26% vs 30%) means a darker
  planet (planetary albedo 0.310 vs 0.318, ~2 W/m² more sunlight, against +0.2 W/m² of CO₂
  forcing; part of it is darker clouds over the ocean, 0.462 vs 0.470); the land sink is 25% smaller and the sea floor takes over (the same total sink at the
  same degassing). The CO₂ rises a little early (0.60 vs 0.54 bar over 0–100 Myr, while land is
  scarce), then follows #238's.
- **The cold start is gone**: #238's start was the coldest state (8.8–12.3 °C, up to 20% frozen,
  bare highlands); here t = 0 is a 19 °C water world (albedo 0.282 vs 0.32–0.35), and no seed falls below 14.7 °C.
  No glaciation, no snowball; at most 4.4% of the surface permanently frozen.
- Sebastian accepted the ~20 °C barren start (decision 2); this start is cooler than the first
  version's (20.8 °C) and close to #238's long-term state.

## Modern regression (`--biosphere modern --epoch 4`, 4 seeds × 1000 Myr)

All state hashes identical to the first version's modern runs, which matched #232's (#238's)
in all 51 hashes per seed: pCO₂ 200–1000 Myr 0.0067 bar, T 30.4 ± 1.0 °C. Closure ≤ 3.5e-13 (as
#238).

## Caveats

- **The initial state has no land** (the generator's continents under the 1.5× ocean). It is
  visible as a water world in the 3D view at t = 0. A generator that builds the relief for the
  larger ocean would avoid it; the first step already raises ~12% land.
- The ocean stays at 1.5× for the whole run (only escape removes water); regassing is #235.
- The land fraction is not a prediction until phase 3 adds the hotter mantle.
- **No hotter mantle yet (phase 3)**: thicker oceanic crust and shallower ridges would flood the
  continents further, a more buoyant continental lithosphere less; the start ocean must be
  revisited with them.
- Throughput (fast early production and recycling with a hotter mantle) and composition (TTG,
  more mafic early crust) are phase 3, per Sebastian.
- The viewer's smoke tests now start with `--present-day-start` (they need land at t = 0).

## Starting felsic mass (Sebastian, 2026-12-05)

**Cause.** At the same 40% continental fraction, #239 started with 4.8% more continental crust
mass (1.826 vs 1.743 ×10¹⁰ Gt, seed 0) and 25% more sediment. Bisected at t = 0:
`--present-day-start` and `--set ocean_volume=1.335e18` give main's values exactly; main with
`--set ocean_volume=2.0025e18` gives #239's; `--no-initial-sediment` gives 1.826 in both. So
it came from the initial sediment, on main's code too: `add_initial_sediment` puts the platform
cover, which **replaces basement** of the same thickness (`PlatformEmplacement::MohoDepth`),
only on continental cells whose bare surface lies above the shelf (−120 m) of the **actual**
sea; the others get a shelf prism on top of unthinned basement. Under the 1.5× ocean every
continental cell lay below that shelf (100% flooded at t = 0), so none got platform cover: no
basement was thinned (+5% felsic), and the 3 km cratonic cover was missing, replaced by
shelf fill. Not a conservation error (the ledger starts from the generated mass), but the
generated continents depended on the ocean that fills them.

**Fix** (`c52bd60`). The split into platform interior and margins now uses the sea level of the
bare planet with today's ocean (`initial_sediment.platform_ocean_volume`, 1.335×10¹⁸ m³); the
prisms still fill to the shelf of the actual sea. With today's ocean nothing changes (state
hashes of `--present-day-start` and of modern epoch 4 identical to main). Test:
`a_larger_ocean_keeps_the_platform_cover_and_the_basement` (the basement of every continental
cell is bit-identical under 1× and 1.5×). At t = 0 the felsic mass is now main's at every
epoch (1.743 ×10¹⁰ Gt, seed 0), and the start has 10.5% land (three quarters of the continental
crust flooded) instead of 0%: the platform interiors stand higher than the prism-filled margins.

**Effect** (barren, 8 seeds × 1000 Myr, `~/tasks/issue-208/runs3/barren`):

| | #238 | before the fix | **fixed** |
|---|---|---|---|
| felsic at 0 / 1000 Myr (10⁹ Gt) | 17.4 / 15.5 | 18.2 / 18.4 | **17.4 / 17.9** (+3%) |
| continental % at 1000 Myr | 33.8 | 36.3 | 36.8 |
| land % at 0 / 100 / 500 / 1000 Myr | 30.9 / 28.4 / 29.7 / 30.1 | 0.0 / 17.8 / 19.9 / 26.1 | **10.5 / 17.8 / 21.9 / 18.7** |
| flooded % of continental crust at 1000 Myr | 24 | 32 | 53 |
| T 200–1000 Myr (°C) | 17.1 ± 0.7 | 18.4 ± 0.8 | **19.0 ± 0.6** |
| pCO₂ 200–1000 Myr (bar) | 0.529 | 0.536 | 0.529 |
| sinks land / sea floor 200–1000 (Tmol/yr) | 2.69 / 8.23 | 2.02 / 8.94 | 1.78 / 8.58 |
| coldest step (°C) | 8.8–12.3 | 14.7–16.6 | 14.7–17.0 |
| closure (max, relative) | ~1e-14 | 2.6e-14 | 2.3e-14 |

The continents now stay about half flooded for the whole 1000 Myr (land ~18–22%), the planet is
0.6 K warmer than before the fix at the same CO₂, and the felsic crust grows by 3% from the same
start as #238 (#238: −11%), so the near-steady crust under a larger ocean is now a result, not
an offset.
