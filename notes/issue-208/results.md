# #208 phase 1 results: Korenaga's crust (40% at every epoch) under a larger young ocean

> **Updates 2026-12-05.** (1) The starting felsic offset was an artefact, now fixed (§ "Starting
> felsic mass"). (2) **Epoch 0 now starts without sediment** (Sebastian's decision; § "Epoch 0
> without sediment"). (3) **The cover's carbon starts as CO₂** (Sebastian's decision; § "The
> cover's carbon as start CO₂"). (4) **The start's sea floor is unaltered and its carbon is CO₂
> too** (Sebastian's decision; § "Unaltered start sea floor", the current state of the PR). The tables right below are of the runs
> before both (`1d31367`).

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

## Epoch 0 without sediment (Sebastian, 2026-12-05)

Decision: epoch 0 is "right after the oceans rained out"; the planet has had no erosion history,
so it starts without sediment (approximated as zero). `Epoch::is_rain_out` (epoch exactly 0)
turns the initial sediment off: no platform cover, margin prisms, pelagic sediment or their
carbonate. Later epochs keep the generated cover for now (#245 is to remove later-epoch starts,
and `initial_sediment.rs` with them if unused). `--no-initial-sediment` now only turns the cover
off. `--present-day-start` and epoch 4 (modern 4 × 1000 Myr) stay bit-identical to main.
Code `c34f3dd`; runs `~/tasks/issue-208/runs4/{barren,modern}` (GitHub runners).

### Carbon left out with the cover

The initial cover's carbonate (3% of the barren cover, #227) is **3.3 × 10²⁰ mol** (seed 0,
measured at 1 Myr with and without the cover: 329.9 vs 1.1 × 10¹⁸ mol of sediment carbonate).
That is **1.7× the exogenic carbon** at the start (1.9 × 10²⁰ mol, 0.54 bar) and **0.9× the altered
sea floor** at the start (3.6 × 10²⁰ mol). By default it is dropped: the planet starts with
~37% less surface carbon (8.8 → 5.5 × 10²⁰ mol in exogenic + altered + sediment). It matters for
the inventory but not for the CO₂ (0.524 vs 0.529 bar over 200–1000 Myr), which the start's
forcing and the fluxes set. The deficit lasts: the model precipitates new sediment carbonate (22
× 10¹⁸ mol at 20 Myr, 8-seed mean), but at 1000 Myr it holds 1.25 × 10²¹ mol against 1.56 × 10²¹
with the cover start, and all reservoirs together are still ~2.1 × 10²⁰ mol short, about two
thirds of the dropped carbon. **Decision for Sebastian:** drop it (now),
or add it to another start reservoir (atmosphere and ocean CO₂, or the altered crust).

### Barren default, 8 seeds × 1000 Myr

Mean (min–max). Sediment stock in 10⁸ Gt (continental crust / other crust); "sediment part" is
the sea-level rise caused by sediment (m).

| Myr | land % (#238 / cover start / **bare**) | flooded % of continental crust | felsic (10⁹ Gt) | continental sediment | other sediment | sediment part of sea level |
|---|---|---|---|---|---|---|
| 0 | 30.9 / 10.5 / **0.0** | 100 | 18.2 | 0 | 0 | 0 |
| 1 (seed 0) | – / – / **4.9** | | | | | |
| 20 | 31.4 / 18.1 / **9.5** (5–16) | 77 | 17.9 | 0.36 | 0.06 | 7 |
| 100 | 28.4 / 17.8 / **15.1** | 63 | 17.3 | 1.5 | 0.6 | 39 |
| 200 | 29.8 / 18.2 / **17.4** | 55 | 17.2 | 2.8 | 1.4 | 80 |
| 500 | 29.7 / 21.9 / **19.5** | 47 | 17.3 | 4.3 | 2.0 | 118 |
| 1000 | 30.1 / 18.7 / **24.7** (19–31) | 32 | 17.8 | 5.8 | 2.7 | 171 |

(#238 at t = 0: continental sediment 6.2, sediment part +60 m; at 1000 Myr continental ~5.9.)

- **Land and flooding.** The bare start is a water world at t = 0 (highest point −146 m, seed
  0): without the platform cover's lower density and the shelf fill, the bare continents stand
  ~0.6 km lower against the 1.5× ocean. Land appears in the first step (4.9%, seed 0), 9.5% at
  20 Myr, ~15–21% over 100–800 Myr with about 40–60% of the continental crust flooded,
  and 25% at 1000 Myr.
- **Sea level** (dry offset) stays ~740–860 m above #238's start datum throughout; the sediment
  part grows from 0 to +171 m in 1000 Myr (#238: +60 m at the start, +180–230 m over 500–1000 Myr).
- **Own sediment.** The model builds its continental cover from erosion at ~0.6 × 10⁸ Gt per 100
  Myr: 1.5 at 100 Myr, 2.8 at 200, 4.3 at 500, **5.8 × 10⁸ Gt at 1000 Myr**, about the generated
  cover of #238 (6.2) after ~1 Gyr. The sea floor's sediment grows to 2.7 × 10⁸ Gt.
- **Felsic mass** starts at 18.2 × 10⁹ Gt, the generator's full basement (the platform cover
  no longer replaces 3 km of it; #238: 17.4 with the cover), dips to 17.2 by 200–300 Myr and
  recovers to 17.8 (−2% over 1000 Myr; #238 −11%). The platform split (fix above) does not
  apply at epoch 0.

### Climate and carbon

| | #238 | cover start (`c52bd60`) | **bare start** |
|---|---|---|---|
| T 0–100 / 200–1000 Myr (°C) | 14.0 / 17.1 ± 0.7 | 17.5 / 19.0 ± 0.6 | **18.2 / 18.3 ± 0.8** |
| coldest step per seed (°C) | 8.8–12.3 | 14.7–17.0 | 15.5–16.6 |
| permanently frozen 200–1000 Myr (%) | 0.9 | 0.4 | 0.9 (max 8.8%, seed 6 at 961 Myr) |
| pCO₂ 0–100 / 200–1000 Myr (bar) | 0.538 / 0.529 | 0.588 / 0.529 | **0.584 / 0.524** |
| sinks land / sea floor 200–1000 (Tmol/yr) | 2.69 / 8.23 | 1.78 / 8.58 | **1.91 / 8.84** |
| sources 200–1000 (Tmol/yr) | 10.9 | 10.3 | 10.7 |
| exogenic / altered / sediment carbonate at 1000 Myr (10¹⁸ mol) | 130 / 611 / 1480 | 148 / 602 / 1560 | 156 / 664 / 1250 |
| closure (max, relative) | ~1e-14 | 2.3e-14 | **2.7e-14** |

No glaciation and no snowball in 8 of 8 seeds. The means are within the seed spread of the cover
start, but 7 of 8 seeds are cooler (−0.7 K over 200–1000 Myr) and the frozen share doubles
(0.4 → 0.9%): more of the continental crust is flooded and dark early on, but the bare crust
erodes less into the sea… the net is a little less warming; against #238 the bare start is 1.2 K
warmer. The carbon books close with the smaller initial inventory (the ledger starts from
the generated state).

## The cover's carbon as start CO₂ (Sebastian, 2026-12-05)

Decision: the carbon of the carbonate the initial cover would have held starts in the exogenic
reservoir (atmosphere + ocean, as CO₂): right after the oceans rained out the carbonate has not
formed yet. Code `37d092b`: at epoch 0 (`initial_sediment.dissolved`) the generator builds the
cover as it would have been, measures its carbonate (3.16–3.47 × 10²⁰ mol over the 8 seeds),
takes the cover off again (crust and sea level bit-identical to the bare start, test
`the_dissolved_cover_carbon_is_the_covered_starts_carbonate`), and `CarbonCycle::add_start_carbon`
adds it to the start's exogenic carbon; the CO₂ ratio follows from the larger inventory through
the atmosphere–ocean partition (dissolved CO₂ ∝ p plus bicarbonate ∝ r^⅓), and the forcing, the budget's initial carbon and
the temperature model's start forcing follow from it (test `start_carbon_raises_the_co2_and_the_inventory`).
Epoch 4 and `--present-day-start`: modern 4 × 1000 Myr bit-identical. Literature check:
[early-co2-and-escape.md](early-co2-and-escape.md).

### Start and drawdown (barren, 8 seeds × 1000 Myr, `~/tasks/issue-208/runs5/barren`)

- **Start: pCO₂ 1.66–1.77 bar** (from 0.54 bar), forcing +76 W/m² (from +62), global mean
  **25.6 °C** at t = 0 (equator 34 °C, poles 4 °C), no ice. Exogenic carbon 5.2 × 10²⁰ mol, ~60% of
  it in the air (at 1.7 bar the ocean's dissolved CO₂, 0.068 mol/kg, is about twice its
  bicarbonate, 0.036 mol/kg).
- **Drawdown** (mean, min–max): 1.70 bar at 1 Myr, 1.54 at 10, 1.37 at 20, 1.10 at 50, **0.90
  at 100**, 0.71 at 200 Myr; the excess over the bare start's ~0.6 bar falls with an e-folding
  time of ~70–80 Myr, and by ~300–400 Myr the run follows the bare start (0.63 vs 0.61 bar over
  300–400 Myr). T: 24.9 °C at 1 Myr, 23.6 at 20, 22.0 at 50, 20.3 at 100, 19.1 at 200 Myr.
  The sinks run ahead of the sources early (sinks 18.2 vs sources 14.1 Tmol/yr at 20 Myr).
- **Where it sits** (research notes, §A): ~2–3× above the 0.02–1 bar of carbon-cycle models for
  4.0 Ga (Krissansen-Totton et al., 2018), ~60× below the 100–200 bar right after condensation
  (Zahnle et al., 2010); the drawdown within ~100 Myr is of the order of Sleep & Zahnle's and
  Miyazaki & Korenaga's (≲10–160 Myr). On Earth "right after the oceans condensed" was ~4.4 Ga;
  the model's epoch 0 combines that moment with the 4.0 Ga Sun.
- **No moist greenhouse**: the stratosphere stays dry (H₂O 1.4–2.7 × 10⁻⁶), hydrogen escape is
  diffusion-limited at 0.6–1.1 × 10¹⁰ cm⁻² s⁻¹; water lost 0.2–0.3 × 10⁹ kg/yr, 2.6 × 10¹⁷ kg in
  1000 Myr (seed 0; ~0.01% of the ocean), as in the bare start.

### Long term

| | #238 | bare start (dropped carbon) | **carbon as CO₂** |
|---|---|---|---|
| pCO₂ 200–1000 / at 1000 Myr (bar) | 0.529 / 0.424 | 0.524 / 0.419 | **0.519 / 0.378** |
| T 200–1000 Myr (°C) | 17.1 ± 0.7 | 18.3 ± 0.8 | **19.0 ± 0.6** |
| coldest step per seed (°C) | 8.8–12.3 | 15.5–16.6 | 16.3–18.6 |
| permanently frozen 200–1000 Myr (%) | 0.9 | 0.9 | 0.5 |
| sinks land / sea floor 200–1000 (Tmol/yr) | 2.69 / 8.23 | 1.91 / 8.84 | 2.01 / 9.44 |
| land % at 100 / 500 / 1000 Myr | 28 / 30 / 30 | 15 / 20 / 25 | 15 / 20 / 21 |
| continental sediment at 1000 Myr (10⁸ Gt) | 5.6 | 5.8 | 6.5 |
| sediment carbonate at 1000 Myr (10¹⁸ mol) | 1480 | 1250 | **1380** |
| exogenic / altered at 1000 Myr (10¹⁸ mol) | 130 / 611 | 156 / 664 | 143 / 615 |
| closure (max, relative) | ~1e-14 | 2.7e-14 | **3.9e-14** |

The extra CO₂ is gone within ~300 Myr, mostly into the sea floor; the planet rebuilds more
sediment carbonate (1.38 × 10²¹ mol at 1000 Myr) and is 0.7 K warmer over 200–1000 Myr than the
bare start with the carbon dropped.

### Side effect: the start's altered sea floor

#236 seeds the start's sea floor with the seafloor law's uptake at the first step's CO₂ and
bottom water, over its age. At 1.7 bar and a warmer ocean that uptake is 0.162 instead of 0.065
mol/kg (8-seed means against the bare start), so the seeded altered crust is **9.1 × 10²⁰ mol**
instead of 3.6 × 10²⁰. The surface carbon at the start is then exogenic 5.2 + altered 9.1 =
**14.3 × 10²⁰ mol**, against 8.1 × 10²⁰ in #238 (1.9 + 2.9 + 3.3 in the cover): the carbon the
decision moves into the air is conserved, but the seeding rule adds ~6 × 10²⁰ mol to the crust. The books close (the ledger
starts from the seeded state). **Decision for Sebastian:** keep (the law at the start's CO₂, as
now); seed at the CO₂ before the cover's carbon is added (total = #238's); or, consistent with
"no history yet", start the sea floor unaltered and its carbon as CO₂ too.

## Unaltered start sea floor (Sebastian, 2026-12-05, option 3)

**What epoch 0 is now: early, after most of the steam-era CO₂ was gone.** The oceans have
condensed, but the start does not model the ~100–200 bar, ~200 °C phase right after
condensation. Its carbon inventory follows the model's budget: all surface carbon as CO₂, an
unaltered sea floor, no sediment. A true post-condensation start would need a far larger carbon
inventory and the radiation and pressure work of #243/#247.

**Code** (`1bff392`): at epoch 0 (`carbon.unaltered_start`) the start's sea floor is not seeded
with altered-crust carbon. The carbon the seafloor law would have given it, at the epoch's CO₂
(the faint-Sun forcing's 0.54 bar) and the reference bottom water
(`CarbonCycle::reference_seafloor_uptake`, 0.073 mol/kg) over the sea floor's age
(`Simulation::altered_carbon_for`, the non-placing twin of the seeding, tested equal), goes into
the exogenic reservoir together with the cover's carbonate. Epoch 4 and `--present-day-start`:
state hashes identical to main (checked locally, 2 Myr, modern and barren).

**Total carbon.** Start exogenic carbon 9.2 × 10²⁰ mol (8 seeds: 1.9 from the forcing + 3.2–3.5
cover + 4.0 sea floor), all of it CO₂; altered crust 0; sediment 0. #238's surface carbon was 8.1 ×
10²⁰ (1.9 + 2.9 altered + 3.3 cover), so this start holds ~14% more: the altered-crust carbon is
estimated with the reference bottom water (2 °C): 0.073 mol/kg against the 0.051 mol/kg that
#238's first step had (8-seed mean; carbon per unit uptake is the same in both), so the
reference bottom water gives more than the model's own first step. The exact #238 value is not available inside
a run; the estimate is documented and deterministic.

### Start and drawdown (barren, 8 seeds × 1000 Myr, `~/tasks/issue-208/runs6/barren`)

- **Start: pCO₂ 3.14–3.25 bar, forcing +83.8 to +84.2 W/m²**, global mean **29.3 °C** (equator 38,
  poles 8 °C; 29.2–29.4 °C over the seeds), no ice.
- **Forcing validity: extrapolated, not clamped.** `co2_forcing` is Myhre's `5.35 ln r` plus Byrne
  & Goldblatt's (2014) `0.39 ln² r`, fitted up to 10 000 ppmv (r ≈ 36); the start has r ≈ 11 300,
  ~300× beyond the fit, so the +84 W/m² is indicative only; how full radiative transfer with
  pressure broadening compares at bar levels is #243's question (the CLI already warns above
  r = 36 when `--co2` is given). The
  total surface pressure (1 bar N₂ + 3 bar CO₂) does not enter the climate model (heat capacity,
  lapse rate, pressure broadening): #243/#247.
- **Drawdown into fresh sea floor, faster than before:** 3.17 bar at 1 Myr, 3.0 at 5, 2.68 at 10,
  2.10 at 20, **1.22 at 50, 0.77 at 100**, 0.66 at 200 Myr; the excess over ~0.6 bar falls with an
  e-folding time of **~35 Myr** (with an altered start: ~75 Myr). The unaltered sea floor takes
  up carbon at the high CO₂: sinks 23 vs sources 9.6 Tmol/yr at 20 Myr. T: 28.6 °C at 1 Myr,
  26.2 at 20, 22.6 at 50, 19.5 at 100 Myr. By ~150 Myr the run follows the earlier starts.
- **No moist greenhouse:** the stratosphere stays dry (H₂O ≤ 2.75 × 10⁻⁶; the cold point moves
  down to ~380 hPa), hydrogen escape diffusion-limited; water lost 2.5 × 10¹⁷ kg in 1000 Myr
  (seed 0), as before.

### Long term

| | #238 | cover carbon as CO₂ (altered seeded) | **unaltered start** |
|---|---|---|---|
| pCO₂ 0–100 / 200–1000 Myr (bar) | 0.54 / 0.529 | 1.17 / 0.519 | **1.47 / 0.551** |
| T 0–100 / 200–1000 Myr (°C) | 14.0 / 17.1 | 21.7 / 19.0 | **22.3 / 18.6 ± 0.8** |
| coldest step per seed (°C) | 8.8–12.3 | 16.3–18.6 | 15.8–18.1 |
| sinks land / sea floor 200–1000 (Tmol/yr) | 2.69 / 8.23 | 2.01 / 9.44 | 1.94 / 9.05 |
| exogenic / altered / sediment carbonate at 1000 Myr (10¹⁸ mol) | 130 / 611 / 1480 | 143 / 615 / 1380 | 151 / 691 / 1180 |
| closure (max, relative) | ~1e-14 | 3.9e-14 | **3.7e-14** |

No glaciation or snowball in 8 of 8 seeds. The books close with the altered crust starting at
zero (the ledger's initial altered carbon is 0 and the carbon is in the exogenic initial).
