# #208 phase 1, first version (superseded): 8% continents at epoch 0 (Dhuime)

> Superseded by Sebastian's decision on #239 (Korenaga, 40% at every epoch); see [results.md](results.md).

Plan: [plan.md](plan.md), reviewed in [review-plan.md](review-plan.md). Independent evaluation
(its corrections are applied below):
[review-results-v1-dhuime.md](review-results-v1-dhuime.md). Code at `5c2279a` (branch `agent/issue-208`, stacked
on #238). Numbers from [`analyse.py`](analyse.py) (`analyse.py NEW BASE [END]`).

Project goal: an Earth-like planet, not Earth. Earth values are orientation only.

## What changed

| | epoch 0 (default) | epoch 1 | epoch 2 | epoch ≥ 4 |
|---|---|---|---|---|
| continental crust (share of the surface) | **8%** | 26% | 31% | 40% |
| ocean volume (× today's 1.335×10¹⁸ m³) | **1.5** | 1.375 | 1.25 | 1 |

`--present-day-start` gives 40% and 1× at every epoch. `--continental-fraction` and `--set
ocean_volume=` still override. The CO₂ at the start (0.54 bar at epoch 0), the seeding of the
altered sea floor and the cover's carbonate (3% barren, 20% modern) are unchanged; the CO₂ of
epoch 0 is now documented as the atmosphere after the early drawdown, not at rain-out.

## Bit identity (local, 6 subdivisions, 20 Myr, state hashes at 0/10/20 Myr)

| run | #238 head `37f687f` | this branch | |
|---|---|---|---|
| default, seed 0 / seed 1 | `05a5acd7…` / `06aa91da…` | with `--present-day-start`: same | identical |
| default `--web-math`, seed 0 | `e5289de7…` | with `--present-day-start`: same | identical |
| `--biosphere modern --epoch 4` | `66082107…` | same (no switch) | identical |
| barren `--epoch 4` | `20d5d779…` | same (no switch) | identical |

All three snapshots match in every pair (`hash-checks` in the task dir). The modern 4 × 1000 Myr
runs reproduce #232's results exactly (pCO₂ 200–1000 Myr 0.0067 bar, T 30.4 ± 1.0 °C).

## Initial state (`--duration 0`, seed 0 unless noted)

| start | land | continental crust flooded | freeboard | continent bodies |
|---|---|---|---|---|
| today's (40%, 1×) | 31.2% | 22% | 768 m | 19 (13 specks) |
| 8%, 1× ocean | 8.0% | 0% | 1460 m | 6 |
| 8%, 1.25× | 7.0% | 13% | 951 m | 6 |
| **8%, 1.5× (epoch 0)** | **5.1%** (8 seeds: 5.2, 4.7–5.6) | 37% (8 seeds: 36, 30–41) | 500 m (8 seeds: 518, 409–634) | 6 |
| 8%, 2× | 1.1% | 87% | −48 m | 6 |
| 8%, 1.5×, supercontinent | 6.7% | 16% | 899 m | 1 |

The generator handles 8%: 7 requested continents give 6 bodies (two merge), no specks, 21 plates.
The ocean volume sets the freeboard strongly: 1× leaves the young continents dry and high, 2×
drowns them. 1.5× comes from the regassing literature (plan §2); the review asked to say plainly
that the dry continents at 1× were part of the reason for picking within the 1–2× range.

## Barren default (epoch 0), 8 seeds × 1000 Myr, against #238

### Tectonics

Mean (min–max over seeds).

| Myr | continental % #238 → new | land % | flooded % | freeboard (m) | felsic (10⁹ Gt) | plates | speed (cm/yr) |
|---|---|---|---|---|---|---|---|
| 0 | 40 → 8.0 | 30.9 → 5.2 | 23 → 36 | 756 → 518 | 17.4 → 3.30 | 21 → 21 | – |
| 100 | 37.1 → 7.7 | 28.4 → 3.9 (2.6–6.0) | 30 → 55 | 211 → −255 | 16.4 → 3.37 | 23.5 → 22.8 | 3.6 → 5.0 |
| 200 | 36.7 → 7.9 | 29.8 → 4.6 (1.6–6.4) | 27 → 49 | 217 → −411 | 16.2 → 3.57 | 25.2 → 30.8 | 3.8 → 5.4 |
| 500 | 35.8 → 9.2 | 29.7 → 8.6 | 25 → 17 | 405 → 420 | 15.9 → 3.92 | 21 → 26.6 | 4.1 → 5.6 |
| 1000 | 33.8 → **10.2** (8.5–12.0) | 30.1 → 9.8 | 24 → 19 | 542 → 276 | 15.5 → **4.35** | 16.1 → 17.5 | 3.9 → 5.5 |

- **The continental crust grows.** From 8% to 10.2% of the surface, its felsic mass by +32% in
  1000 Myr (#238: −11%). Every seed grows (8.5–12.0% at 1000 Myr). +1.05 × 10⁹ Gt of felsic crust
  is ~3.7 × 10⁸ km³ in a Gyr, 0.37 km³/yr: an eighth of Dhuime's ~3 km³/yr before 3 Ga. With today's ocean (attribution runs below)
  the 8% shrinks instead (6.7% at 500 Myr, felsic −4%). So the larger ocean is what lets it grow:
  it floods the young continents (55% at 100 Myr), which then erode less, and the arcs that
  ring a 92% ocean add crust faster than erosion and trench losses remove it. This is a
  measured association; the logged crust budget (evaluation, matched seeds 0–3 against the
  today's-ocean runs) supports the erosion part only: arcs (+11.4 vs +11.7 Gt/yr) and
  subduction erosion (−4.3 vs −4.2) are the same, while continental denudation (4.9 vs 6.4
  Gt/yr) and subducted sediment (−2.6 vs −5.0) differ, and the denudation gap matches the felsic
  gap of ~1.5 Gt/yr. The arcs explain only why an 8% planet loses less than a 40% one. The
  growth also follows partly from the ~300 Myr flooded transient; phase 3's hotter mantle could
  shift it either way.
- **The first 200 Myr are a flooded transient.** The initial highlands erode and the freeboard
  goes negative (−255 m at 100 Myr, −411 m at 200 Myr): half the continental crust is under
  water and land falls to 2–6% of the surface. From ~300 Myr on the growing crust emerges again:
  9–10% land by 500–1000 Myr, about 80% of the continental crust above water (Flament et al.
  2008 argue for ~2–3% emerged land in the Archean; the model's 4–9% is of that order).
- **Faster plates and more of them**: 5.5 instead of 3.9 cm/yr from ~100 Myr on, 31 plates on
  average at 200 Myr (up to 37). With 4× basal drag under continents (#1), a planet with a fifth of the continental
  area has less drag. #213's steady start was set up at 40%; the plate count still settles to the
  same ~17 by 1000 Myr. Not retuned (as planned).

### Climate and carbon

| | #238 | new |
|---|---|---|
| T at 0 / 20 / 100 / 200 Myr (°C) | 10.4 / 13.2 / 14.6 / 15.2 | **18.1 / 18.8 / 19.7 / 20.1** |
| T 200–1000 Myr (°C) | 17.1 ± 0.7 | **20.8 ± 0.3** |
| permanently frozen 200–1000 Myr (%) | 0.9 ± 0.4 | 0.1 ± 0.1 |
| coldest step (°C) | 8.8–12.3 (step 1) | 17.7–18.4 (step 1) |
| pCO₂ 0–100 / 200–1000 Myr (bar) | 0.538 / 0.529 ± 0.063 | 0.572 / 0.538 ± 0.020 |
| pCO₂ at 1000 Myr (bar) | 0.424 ± 0.075 | 0.399 ± 0.065 |
| sources 200–1000 (Tmol C/yr): ridges / arcs / plumes / metamorphic | 3.25 / 6.10 / 1.14 / 0.39 | 4.24 / 9.06 / 1.06 / 0.26 |
| sinks 200–1000: land / sea floor | 2.69 / 8.23 | **1.92 / 12.8** |
| exogenic carbon at 1000 Myr (10¹⁸ mol) | 130 ± 19 | 150 ± 19 |
| altered sea floor at the start (8-seed mean) / 1000 Myr (10¹⁸ mol) | 298 / 611 | **596** / 1010 |
| sediment carbonate at 1000 Myr (10¹⁸ mol) | 1480 ± 330 | 440 ± 85 |
| closure residual (relative, max) | ~1e-14 | 7e-14 |
| runtime (GitHub runners, s) | 1222–1617 | 1264–1342 |

- **A warmer planet at the same CO₂.** The CO₂ stays where it was (0.54 bar over 200–1000 Myr),
  but the planet is 3.7 K warmer: 92% ocean instead of 69% makes it darker (the model's planetary
  albedo with clouds is 0.37 over barren land and 0.31 on average over open ocean, and less land
  carries less snow and ice), and the epoch's greenhouse forcing was set for Earth's Bond
  albedo. The start is no longer the cold low point (#232: 8.8–12.3 °C at step 1): 18 °C from the
  first step, almost no permanent ice, no glaciation in 8 of 8 seeds. That the start is warm
  and out of balance was expected (the review) and is not tuned away.
- **The sea floor carries the thermostat.** The land sink falls by 30% (1.9 Tmol/yr, from 5% to
  10% land), the seafloor sink rises by 55% to 12.8 Tmol/yr, because the faster plates make more
  sea floor and degas more at arcs (9.1 vs 6.1 Tmol/yr) and ridges. Sources and sinks balance at
  the same CO₂ as before, now 35% higher fluxes.
- **The early reservoirs look like an early planet's.** The start's altered sea floor holds
  6.0×10²⁰ mol (more sea floor), ~3× the exogenic carbon; continental carbonate stays small
  (sediment carbonate at 1000 Myr 0.44 vs 1.48 ×10²¹ mol, less shelf for the precipitation). That
  matches #227's picture of a 4.0 Ga planet (most carbon in the altered crust, little on the
  continents).

## Attribution: 8% continents with today's ocean, 4 seeds × 500 Myr

`--set ocean_volume=1.335e18` against the epoch-0 runs, matched seeds 0–3 (numbers corrected by
the evaluation; the first draft mixed the 8-seed means in).

| | #238 (40%, 1×) | 8%, today's ocean | epoch 0 (8%, 1.5×) |
|---|---|---|---|
| continental % at 100 / 500 Myr | – | 7.3 / **6.7** | 7.7 / **9.5** |
| felsic at 0 / 500 Myr (10⁹ Gt) | – | 3.24 / 3.11 | 3.30 / 3.92 (8 seeds) |
| land % at 100 / 500 Myr | – | 7.0 / 9.2 | 4.5 / 8.6 |
| flooded % at 100 / 500 Myr | – | 23 / 12 | 48 / 17 |
| T 200–500 Myr (°C) | 16.0 | 19.8 | 20.6 |
| pCO₂ 200–500 Myr (bar) | – | 0.594 | 0.653 |
| land / seafloor sink 200–500 (Tmol/yr) | – | 2.6 / 14.4 | 1.6 / 15.1 |

- **The small continents give most of the warming: +3.8 K** (16.0 → 19.8 °C over the same window
  and seeds). The logged planetary albedo falls from 0.318 to 0.295 over 200–1000 Myr (0.326 →
  0.286 at the start), ~10 W/m² more absorbed sunlight; snow on land reflects 1.39 → 0.35 W/m².
- **The larger ocean adds +0.8 K, mostly through CO₂**, not albedo (the albedo differs by only
  0.0014, ~0.35 W/m², while the CO₂ forcing is ~1.1 W/m² higher): less land weathers less.
- The continental growth comes with the larger ocean (above).

## Mid epoch: `--epoch 2`, 4 seeds × 1000 Myr, against `--epoch 2 --present-day-start`

| | present-day start (40%, 1×) | epoch start (31%, 1.25×) |
|---|---|---|
| continental % at 0 / 500 / 1000 Myr | 40 / 36.1 / 33.6 | 30.7 / 27.6 / 28.9 |
| land % at 0 / 1000 Myr | 31.1 / 32.9 | 21.2 / 25.4 |
| felsic at 0 / 1000 Myr (10⁹ Gt) | 17.4 / 14.8 | 13.4 / 12.1 |
| T 200–1000 Myr (°C) | 21.9 ± 0.7 | 23.4 ± 0.4 |
| pCO₂ 200–1000 Myr (bar) | 0.093 | 0.107 |
| land / seafloor sink 200–1000 (Tmol/yr) | 2.8 / 8.0 | 2.6 / 9.7 |
| frozen 200–1000 (%) | 0.8 | 0.1 |
| closure (max) | – | 2.2e-14 |

At epoch 2 the continents lose as at today's start (area −6% vs −16%, felsic mass −10% vs
−15%), so the net growth is specific to a small-continent, large-ocean planet. The epoch start
is 1.5 K warmer: pCO₂ is 15% higher (roughly 2/3 of it) and the planet darker (1/3).

## Failure criteria (stated beforehand)

No snowball, no runaway (warmest global mean of any step 23.3 °C at epoch 0, 25.3 °C at epoch
2), continental crust never below 7.1% (barren, snapshots) or 6.3% (today's ocean), all carbon budgets close (≤ 7e-14 relative).

## Caveats

- **The model has no hotter mantle yet (phase 3).** A 4.0 Ga mantle 100–200 K hotter would make
  thicker oceanic crust and shallower ridges, which floods the continents further; the 1.5× ocean
  must be revisited then, or the effect is counted twice.
- **Growth of the continents** in the barren default is an outcome of erosion, flooding and arcs
  at 1.5× ocean, not of a crust-production law tied to mantle heat. Earth-like growth to ~26% by
  epoch 1 does not happen (10% at 1000 Myr); with a hotter mantle (phase 3) arcs and plumes would
  make more crust.
- **The planet is warmer than #238's** (20.8 vs 17.1 °C), mostly because a 90%-ocean planet is
  darker. The carbon cycle does not draw the CO₂ down to compensate within 1000 Myr (its sinks
  balance near the old CO₂).
- Not reported (review items): the margin share of the 8% continents; a native vs `--web-math`
  check at a non-integer epoch (the start values are plain arithmetic, so low risk; the hash
  check with `--web-math` at epoch 0 with `--present-day-start` passed).
- 6 subdivisions (~110 km cells): the 8% continents are 6 bodies of ~500 cells; narrow shelves
  and island arcs are sub-grid (#64).

## Decisions for Sebastian

1. **Is 8% continental crust at 4.0 Ga the wanted start?** It is Dhuime et al. (2012)'s net-growth
   curve; Korenaga-type models would start near 40% (`--continental-fraction 0.4`).
2. **Is the warmer start acceptable?** The epoch's forcing offsets the faint Sun with Earth's
   albedo (61.8 W/m²); with the planet's own albedo (0.286) it would be 63.0 W/m², slightly
   warmer, so the albedo does not explain it away. Cooling the start by 3–4 K would need ~−6 W/m²,
   i.e. ~0.3 bar CO₂ instead of 0.54 (still within the 0.1–1 bar for 4.0 Ga), but that means
   aiming the start at a temperature. Default here: keep the forcing rule, accept ~20 °C.
