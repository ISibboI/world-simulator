# #208 phase 1: independent evaluation of the results

Checked against: `results.md`, `plan.md`, `review-plan.md`; the code diff `37f687f..5c2279a`
(src, README); the raw logs of all five run sets and #238's barren/modern runs; `analyse.py`
re-run on matched seed subsets; extra per-snapshot extraction of `planetary albedo`, snow
reflection, `crust mass budget`, `continental denudation`, trench length. Nothing built or run.

Project goal: an Earth-like planet at 4.0 Ga, not Earth; ~110 km grid artefacts accepted (#64).

## What holds

- **Code.** Small and as planned: piecewise-linear `continental_volume`, `continental_fraction`,
  `ocean_volume_factor`; `apply_start` returns early from epoch 4 (bit identity by construction);
  `--continental-fraction` overrides via `if let Some`; `--present-day-start` next to `epoch` in
  the panel; presets log line carries the start values. Logs confirm the inputs: epoch 0
  `continental_fraction=0.08 ocean_volume=2.0025e18`, today-ocean `1.335e18`, epoch 2
  `0.3067 / 1.669e18`, epoch2-present `0.4 / 1.335e18`, cover carbonate 0.03 everywhere.
- **Bit identity.** `hash-checks.txt`: all 5 pairs identical at 0/10/20 Myr (default seeds 0/1
  and `--web-math` with `--present-day-start`; modern and barren `--epoch 4` without it). The
  modern 4 × 1000 Myr runs match #232's `modern` runs in **all 51 state hashes** per seed.
- **Tectonics table and growth.** Every number in the barren tectonics table matches
  `analysis-barren.txt`. Felsic +32% (3.30 → 4.35 × 10⁹ Gt) vs #238 −11%; every seed grows
  (8.5–12.0% at 1000 Myr); 1.05 × 10⁹ Gt ≈ 3.7 × 10⁸ km³ ≈ 0.37 km³/yr, an eighth of Dhuime's
  rate. Flooded transient (−255 / −411 m freeboard at 100/200 Myr) confirmed.
- **Climate and carbon table.** All values match (T, frozen, coldest step incl. #238's
  8.8–12.3 °C at step 1, pCO₂, sources/sinks, reservoirs). Land sink −29%, seafloor +56%,
  total flux +34%.
- **Conservation.** All 24 runs exit 0. Max relative closure residual: epoch 0 7.3e-14,
  today-ocean 3.8e-14, epoch 2 2.2e-14, epoch2-present 1.2e-14 (modern 3.5e-13, identical to #238).
- **Failure criteria.** Warmest step 23.26 °C (epoch 0), 25.33 °C (epoch 2); continental
  minimum 7.1% (epoch 0), 6.3% (today-ocean). Confirmed.
- **Warming caused by a darker planet: confirmed** (see corrections for the share of the ocean).
  Logged planetary albedo, 200–1000 Myr, 8 seeds: #238 0.318, new 0.295; at t = 0 (seed 0)
  0.326 → 0.286, i.e. ~10 W/m² more absorbed sunlight at S = 1008 W/m², which matches the
  +7.7 K at the start. Snow on land reflects 1.39 → 0.35 W/m² (part of the albedo change).
- **Growth caused by the larger ocean: confirmed as a matched comparison** (seeds 0–3, 500 Myr):
  felsic +19% at 1.5× vs −4% at 1×.
- **Plausibility for an Earth-like planet at 4.0 Ga.** ~5% land with 35–55% of the continental
  crust flooded is "largely submerged", in line with Flament et al. (2008)'s ~2–3% emerged land
  before 2.5 Ga; 0.4–0.65 bar CO₂ is within the 0.1–1 bar of Kasting (1993) / Krissansen-Totton
  et al. (2018); 18–22 °C with almost no permanent ice is a plausible temperate Archean
  (no faint-young-Sun paradox in the model). Plate speeds 5.5 cm/yr and up to 37 plates are
  plausible for a planet with little continental drag. The altered sea floor holding ~3.4× the
  exogenic carbon at the start fits #227's picture.

## Wrong or overstated in results.md, with corrections

1. **Attribution table mixes seed sets.** It says "same seeds 0–3 of 8", but `analysis-today-ocean.txt`
   compares the 4 today-ocean seeds with **all 8** epoch-0 seeds. Matched seeds 0–3 (re-run of
   `analyse.py` on symlinked subsets):

   | | epoch 0 (1.5×), seeds 0–3 | 8%, 1×, seeds 0–3 | #238, seeds 0–3 |
   |---|---|---|---|
   | continental % 100 / 500 Myr | 7.72 / 9.47 | 7.3 / 6.7 | – |
   | felsic 0 / 500 Myr (10⁹ Gt) | 3.30 / 3.92 | 3.24 / 3.11 | – |
   | land % 100 / 500 | 4.5 / 8.6 | 7.0 / 9.2 | – |
   | flooded % 100 / 500 | 48 / 17 | 23 / 12 | – |
   | T 200–500 (°C) | 20.6 ± 0.5 | 19.8 ± 0.4 | 16.0 ± 0.5 |
   | pCO₂ 200–500 (bar) | 0.653 | 0.594 | 0.610 |
   | forcing 200–500 (W/m²) | 64.9 | 63.8 | 64.1 |
   | planetary albedo 200–500 | 0.2948 | 0.2962 | 0.3214 |
   | land / seafloor sink 200–500 | 1.6 / 15.1 | 2.6 / 14.4 | 2.7 / 8.8 |

   The conclusions survive; the numbers in the table should be replaced.

2. **"19.8 °C with today's ocean vs 17.1 °C in #238" compares different windows** (200–500 vs
   200–1000 Myr). Same window, same seeds: #238 16.0 °C → 8%/1× 19.8 °C (**+3.8 K**, at slightly
   lower CO₂; albedo −0.025 ≈ −6.6 W/m²) → epoch 0 20.6 °C (+0.8 K). The small continents carry
   ~4/5 of the warming, more clearly than stated.

3. **"The larger ocean adds ~0.7 K (less land)" — the mechanism is wrong.** Between 1× and 1.5×
   the planetary albedo differs by only 0.0014 (~0.35 W/m²), while the CO₂ forcing is +1.1 W/m²
   higher (0.653 vs 0.594 bar). The ocean's +0.8 K comes mostly from higher CO₂ (smaller
   early land sink during the flooded transient), not from less land. Same at epoch 2: "1.5 K
   warmer (more ocean), with the same CO₂ regime" — pCO₂ is 15% higher (forcing +1.4 W/m²) and
   the albedo only 0.003 lower (~0.8 W/m²): roughly 2/3 CO₂, 1/3 albedo. Reword both.

4. **"The felsic budget per process was not logged in these runs" is wrong.** Every snapshot
   logs `crust mass budget (Gt/yr)` (arcs, subduction erosion, subducted sediment/transitional,
   accretion, collision, LIPs) and `continental denudation`. Means 200–500 Myr, seeds 0–3:

   | Gt/yr | epoch 0 (1.5×) | 8%, 1× | #238 |
   |---|---|---|---|
   | arcs | +11.4 | +11.7 | +8.2 |
   | subduction erosion | −4.3 | −4.2 | −3.0 |
   | subducted sediment | −2.6 | −5.0 | −6.9 |
   | continental denudation | 4.9 | 6.4 | 14.9 |
   | trench length (10³ km) | 131 | 130 | 107 |

   This supports the erosion half of the explanation (flooded continents erode ~1.5 Gt/yr less;
   the felsic difference between the two 8% runs is ~0.75 × 10⁹ Gt / 500 Myr = 1.5 Gt/yr) but
   **not** the arc half: arcs and subduction erosion are the same at 1× and 1.5×. Arc production
   (longer trenches around a 92% ocean) explains why an 8% planet loses less than a 40% one
   relative to its size, not why the larger ocean makes it grow. Correct the bullet and drop
   "not a budget-by-term analysis"; cite these lines instead. (LIPs also differ, 5.0 vs 3.3 Gt/yr;
   whether LIP crust counts as felsic was not checked.)

5. **Decision 2 / climate caveat: the "forcing set for Earth's albedo" explanation is wrong.**
   The faint-Sun offset is `(S₀ − S)(1 − 0.3)/4` = 61.8 W/m² at S = 1008. With the planet's
   actual albedo (0.286 at the start) it would be `(S₀ − S)(1 − 0.286)/4` = 63.0 W/m², i.e.
   **1.2 W/m² warmer, not 3–4 K cooler.** The warming is simply that a 92%-ocean planet absorbs
   ~6–10 W/m² more sunlight than #238's bright barren 40%-continent planet (0.32–0.33, which is
   itself brighter than Earth's 0.30, so #238's start was the under-compensated one). Cooling the
   epoch-0 start by ~3–4 K would need ~−6 W/m² of forcing, ~0.3 bar CO₂ instead of 0.54 (still
   within 0.1–1 bar): a choice to make the start's CO₂ depend on the start's surface, i.e. a
   temperature target, which the project has so far avoided. Rephrase decision 2 that way.

6. **Initial-state table, 8%/1.5× row** is labelled "seed 0" but mixes values: 518 m is the
   8-seed mean (seed 0 is 500 m in `gen-checks.txt`, 503 m in plan.md), 37% is seed 0 (8-seed
   mean 35.6%). Give either seed 0 (5.1%, 37%, 500 m) or the 8-seed mean (5.15%, 36%, 518 m).

7. **Smaller wording issues.**
   - "From ~300 Myr … nearly all continental crust above water": 17–19% stays flooded at
     500–1000 Myr (#238: 24%); say "~80%".
   - "Up to 31 plates at 200 Myr": 30.8 is the mean; the maximum is 37.
   - Altered sea floor "at the start 336 / 603" are seed 0 values next to 8-seed means at
     1000 Myr; the 8-seed start means are 298 / 596 (×2.0).
   - Epoch 2 "−6% of the crust vs −15%" is area; felsic mass falls −10% vs −15%. Epoch-2
     closure max 2.2e-14, not 3e-14.

## Missing

- **Tests promised in plan §5 are not in the diff:** a CLI test that `--continental-fraction`
  overrides the epoch's value, a generator smoke test at 8%, and a planet closure test at epoch 0
  with the new start. Existing tests that parse default CLIs now run the 8% start implicitly,
  but nothing asserts closure or the override. Add at least the override test (cheap, and the
  `Option` change is where a regression would hide).
- **Start-vs-run inconsistency (review-plan suggestion 3)** is only in the caveats, not in
  `presets::Epoch` docs / CLI help: an epoch-0 run reaches 10% at 1000 Myr while an `--epoch 1`
  start has 26%. One sentence in the docs.
- Review-plan items not reported: margin share of the 8% continents (generator), an epoch-0.5
  native vs `--web-math` check (no transcendental math was added, so low risk), and the Flament
  et al. comparison line (above).
- A caveat worth adding: the 1.5× ocean's large effect on growth is partly a transient effect
  of the eroded initial highlands (freeboard negative for ~300 Myr); with phase 3's thicker
  oceanic crust the flooding, and therefore this growth, could change in either direction.

## Verdict

Code, bit identity, conservation and the main tectonic/climate numbers are sound; the start is
physically plausible for an Earth-like planet at 4.0 Ga. Fix the attribution table (seed
mismatch, window mismatch), the mechanism of the ocean's extra warming (CO₂, not albedo), the
"not logged" claim (the budget is logged and supports only the erosion part), and decision 2,
whose premise about the albedo in the forcing is wrong.
