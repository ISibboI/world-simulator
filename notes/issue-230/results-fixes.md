# #230 fixes: results

Plan: [plan-fixes.md](plan-fixes.md) (review: [review-plan-fixes.md](review-plan-fixes.md)).
Independent evaluation of these results: [review-results-fixes.md](review-results-fixes.md).
Analysis script: [fixes.py](fixes.py).

## What changed (three switches, defaults on)

| switch | old (main) | new |
|---|---|---|
| `sheet.strain_conditioning` (c) | strain estimate accepted any two neighbours (absolute determinant test in m⁴, never fired) | rejects neighbourhoods nearly on a line (det ≥ 0.1·(tr/2)², the test `gradient` already used) |
| `sheet.orogenic_min_rate` (b) | the sheet's shortening adds its strain to the thermotectonic deficit at any rate | only at ≥ 10⁻¹⁵ s⁻¹, the rift fabric's threshold and the sheet's reference strain rate; the logged sheet shortening still counts all of it |
| `collision_orogeny_strain` (a) | a collision band sets the deficit to 1 wherever a sample thickens by ≥ 1 % per addition (> 35 km) | the deficit grows by the thickening strain Δh/h of the substep (all additions summed), at most to 1, where it thickens at ≥ `orogenic_min_rate`; the orogeny record keeps the old rule |

`--set sheet.orogenic_min_rate=0 --set collision_orogeny_strain=0 --set sheet.strain_conditioning=0`
restores main bit for bit (same state hash, checked at 60 Myr on 327ed3e and at 100 Myr after
the merge of #282).

## Runs

Barren default start, 1000 Myr, snapshots every 100 Myr with the cell dump; statistics are
per-seed means over 200–1000 Myr, then means over seeds, with paired differences (± standard
error over seeds; "n/N" = seeds moving the same way).

- 6 subdivisions, 16 seeds, on main 327ed3e plus the switches and a diagnostic of the deficit
  added per source (commit 9ad8afa, reverted): off (= main), (c), (c)+(b), all three, all three
  with the threshold at 3·10⁻¹⁶. (c)+(b) seed 4 gave no result on the GitHub runner three times;
  re-run locally it stopped at 987 Myr with a NaN panic after the ocean dropped to 1 % of the
  planet's water in one step (the sea-floor carbonate sink and the saturation went NaN first).
  That is the signature of #280 (the hydrology takes the whole ocean for a lake), fixed in the
  open PR #289, not of this change. Re-run with #289's fix (commit e74815e) cherry-picked
  onto the same commit in a temporary local branch (not pushed), it is bit-identical up to
  900 Myr and finishes normally; that run is used for seed 4.
- 5 and 4 subdivisions, 8 seeds: main 327ed3e and all three.
- Confirmation after merging main with #282 (crust heat production): 8 seeds at 6
  subdivisions, main b4b1c64 vs the branch head (§5).
- Run times are not comparable between variants (some ran on GitHub, some locally).

## 1. Six subdivisions (16 seeds)

| metric | off (= main) | (c) | (c)+(b) | all | all, 3·10⁻¹⁶ |
|---|---|---|---|---|---|
| surface ≥ 10⁻¹⁶ s⁻¹ (%) | 11.3 | 11.4 | 10.2 | **8.6** | 9.9 |
| surface ≥ 10⁻¹⁵ s⁻¹ (%) | 0.44 | 0.43 | 0.43 | 0.32 | 0.44 |
| continental crust ≥ 10⁻¹⁶ (%) | 38.5 | 39.9 | 35.4 | **28.0** | 36.3 |
| worst snapshot per seed, mean (%) | 57.5 | 57.8 | 53.6 | 43.3 | 54.1 |
| deforming continent with deficit ≥ 0.59 (%) | 68.1 | 68.9 | 61.5 | **44.3** | 53.2 |
| continental crust with deficit ≥ 0.59 (%) | 34.7 | 37.0 | 28.5 | 16.9 | 26.5 |
| … with deficit ≥ 0.9 (%) | 15.7 | 17.2 | 15.2 | 7.9 | 13.3 |
| cells ≥ 10⁻¹³ s⁻¹ per snapshot | 0.80 | 0.03 | 0.007 | 0.014 | 0 |
| largest strain rate (s⁻¹) | 1·10⁻⁸ | 1.2·10⁻¹³ | 1.3·10⁻¹³ | 1.3·10⁻¹³ | 7·10⁻¹⁴ |
| T_p (°C) | 1553 | 1553 | 1554 | 1554 | 1555 |
| continental area (% of the surface) | 28.4 | 28.3 | 28.6 | 29.9 | 28.1 |
| flooded continental crust (%) | 13.9 | 10.6 | 18.2 | 18.9 | 16.2 |
| crust > 50 km (% of the continental crust) | 17.0 | 16.4 | 17.7 | 11.7 | 21.8 |
| … worst snapshot per seed, mean | 42.5 | 39.9 | 39.7 | 29.9 | 46.6 |
| mean plate speed (cm/yr) | 3.22 | 3.15 | 3.17 | 3.09 | 3.31 |
| RMS of plates > 1 % (cm/yr) | 3.72 | 3.68 | 3.64 | 3.67 | 3.70 |
| continental speed (cm/yr) | 1.06 | 0.95 | 1.13 | 1.01 | 1.10 |

Paired differences:

| comparison | surface ≥ 10⁻¹⁶ | continent ≥ 10⁻¹⁶ | deforming with deficit ≥ 0.59 | deficit ≥ 0.59 | spikes |
|---|---|---|---|---|---|
| (c) − off | +0.1 ± 0.6 | +1.5 ± 2.5 | +0.8 ± 1.3 | +2.2 ± 2.1 | −0.77 ± 0.10 (16/16) |
| (c)+(b) − (c) | −1.2 ± 0.7 | −4.6 ± 3.3 | −7.4 ± 2.2 (12/16) | −8.5 ± 3.2 | |
| all − (c)+(b) | −1.6 ± 0.7 (11/16) | −7.4 ± 2.7 (12/16) | −17.2 ± 2.9 (14/16) | −11.5 ± 2.6 | |
| **all − off** | **−2.7 ± 0.8 (14/16)** | **−10.5 ± 2.4 (14/16)** | **−23.7 ± 1.8 (16/16)** | **−17.8 ± 2.0 (16/16)** | −0.79 ± 0.10 (16/16) |
| all 3·10⁻¹⁶ − off | −1.4 ± 0.8 | −2.2 ± 4.0 | −14.8 ± 2.4 | −8.2 ± 3.7 | |

Reading:
- **(c)** removes the spikes and changes nothing else measurable (its flooded −3.4 ± 1.3 is
  most likely one of the false positives expected among ~30 metrics × 4 comparisons; it does not
  recur elsewhere). The remaining cells ≥ 10⁻¹³ s⁻¹ are genuinely fast, well-conditioned samples.
- **(a) and (b) work together.** (b) alone lowers the deficit but not significantly the
  deforming area: the full collision marks fill the belts back up. Most of the area reduction
  appears when (a) is added on top of (b). (a) shares (b)'s rate and was not measured alone.
- The headline is the overlap: on main, 68 % of the deforming continent is weak through the
  deficit; with the fixes 44 %. The weak → creep → weaker feedback through the sheet's own
  marking is cut. The deficit numbers themselves fall partly by construction.
- What still deforms is weak mostly through the other terms of `sheet_strength` (thick crust,
  young thermal age, rift fabric, magma weakening) and the remaining full marks (below). That is
  #214's territory (material law), not this fix's.

**Deficit added per source** (diagnostic, % of the surface fully weakened per 100 Myr, mean
over seeds; the amounts are capped at the remaining room 1 − deficit, so they depend on the
state, and in variants where a source is switched off the line shows what it would add):

| source | off (= main) | all |
|---|---|---|
| sheet shortening ≥ 10⁻¹⁵ s⁻¹ (weak + rigid samples) | 0.36 | 0.37 |
| sheet shortening < 10⁻¹⁵ s⁻¹ (marked on main only) | **3.74** | (3.39, not marked) |
| collision band, full mark (old law) | 2.39 | — |
| collision band by strain (new law) / below the rate | — | 1.66 / (0.30, not marked) |
| lower-plate fronts (one ring, full mark) | 1.20 | 2.79 |
| sutures | 0.06 | 0.14 |
| rejected strain estimates (count per 100 Myr) | — | ~100 |

With the fixes, the lower-plate fronts are the largest source (56 % of what is applied). Their
rise from 1.2 to 2.8 mostly means that they now hit crust with less deficit (the cap), not that
they mark more. The fast/slow split in the diagnostic is at 10⁻¹⁵ in every run, also in the
3·10⁻¹⁶ run.

## 2. Threshold sensitivity

With the threshold at 3·10⁻¹⁶ s⁻¹ only ~20 % of the area effect remains (continent ≥ 10⁻¹⁶
−2.2 ± 4.0, not significant), and two seeds run away to 85–94 % of the continent deforming in
single snapshots. The result depends on where the step sits. 10⁻¹⁵ was chosen before the runs,
for physical reasons: the same step the rift fabric uses, the sheet's own reference strain rate
(where its power-law creep starts to soften and localise), and ε̇τ ≈ 6 against the 200 Myr
healing (at 3·10⁻¹⁶, ε̇τ ≈ 2 and the slow creep still keeps belts weak). At 10⁻¹⁵ the sheet's own
marking is almost switched off: only 0.3–0.4 % of the surface shortens that fast, mostly next to
collisions; the sheet now supplies ~7 % of the applied deficit. Slow coherent shortening still
weakens the lithosphere through its thickened crust.

## 3. Resolution (8 seeds at 5 and 4 subdivisions)

| | s6 main → all | s5 main → all | s4 main → all |
|---|---|---|---|
| surface ≥ 10⁻¹⁶ (%) | 11.3 → 8.6 | 14.2 → 10.5 | 18.3 → 16.2 |
| continental crust ≥ 10⁻¹⁶ (%) | 38.5 → 28.0 | 55.6 → 36.3 (−19.3 ± 5.5, 8/8) | 69.6 → 60.7 (−8.9 ± 3.9, 7/8) |
| deforming with deficit ≥ 0.59 (%) | 68 → 44 | 74 → 55 | 85 → 73 |
| crust > 50 km (%) | 17.0 → 11.7 | 27.2 → 13.1 | 16.9 → 13.2 |
| flooded continental crust (%) | 13.9 → 18.9 | 11.8 → 19.1 | 14.1 → 22.9 |
| applied deficit (% of the surface per 100 Myr) | 5.0 | 6.0 | 10.8 |
| … of it lower-plate fronts | 56 % | 50 % | 50 % |

The fixes help most at 5 subdivisions (the web), still well at 6, and little at 4, where the
deforming share still climbs to 77 % by 1000 Myr (main 86 %). The remaining resolution
dependence is a coarse-grid effect (#64): the lower-plate fronts mark one whole ring fully
(~110 km at 6 subdivisions, which is about the width of a real thrust belt such as the Lesser
and Sub-Himalaya, but ~440 km at 4), and the collision band is whole rings wide. Marking the
fronts by the share of the cell the thrust belt covers (min(1, ~125 km / spacing)) is the
obvious next step; it is not in this PR (decision for Sebastian).

## 4. Side effects and stability

On the old base 327ed3e, consistent at all three resolutions (but not reproduced on the new main,
§5):
- Continents get thinner, wider and more flooded: continental area +1.5 points (s6, 12/16),
  flooded continental crust +5 to +9 points, crust > 50 km −4 to −14 points. Fewer weak belts
  concentrate less thickening. Crust > 50 km moves towards Earth's few per cent; the flooding
  difference is mostly slower emergence in the first 400 Myr (by 1000 Myr both variants are at
  5–8 % flooded, which is main's behaviour, not the fix's). One s4 seed reaches 61 % flooded.
- Plate speeds ~0.1 cm/yr slower (not significant at any single resolution, same sign at all).
- T_p unchanged (±1 °C). All other runs exited normally; (c)+(b) seed 4 hit #280 (see Runs).
- Runaway seeds: in this sample the fix removes the late runaways at 6 subdivisions (worst seed
  62 % of the continent deforming vs 76 % on main), but not at 5 (one seed at 91 %) or 4.

## 5. Confirmation after merging #282

Main moved on while the runs ran: #282 (crust heat production by composition and epoch) merged.
8 seeds at 6 subdivisions, main b4b1c64 vs the branch head 086839a (main merged in, diagnostic
reverted, defaults on). Switches off reproduce main's state hash (seed 0, 100 Myr).

| metric | main b4b1c64 | branch | paired difference |
|---|---|---|---|
| surface ≥ 10⁻¹⁶ s⁻¹ (%) | 11.3 | 7.6 | −3.7 ± 0.8 (8/8) |
| continental crust ≥ 10⁻¹⁶ (%) | 36.8 | 26.4 | −10.4 ± 2.5 (8/8) |
| deforming continent with deficit ≥ 0.59 (%) | 63.9 | 38.4 | −25.4 ± 3.8 (8/8) |
| continental crust with deficit ≥ 0.59 (%) | 31.4 | 15.4 | −16.0 ± 2.4 (8/8) |
| cells ≥ 10⁻¹³ s⁻¹ per snapshot (largest rate) | 0.54 (1.8·10⁻¹⁰) | 0 (7·10⁻¹⁴) | −0.54 ± 0.11 (8/8) |
| T_p (°C) | 1590 | 1593 | +3 ± 2 |
| continental area (%) | 30.0 | 28.8 | −1.1 ± 0.7 |
| flooded continental crust (%) | 19.9 | 19.6 | −0.3 ± 4.5 |
| crust > 50 km (%) | 13.3 | 13.3 | 0.0 ± 2.1 |
| mean plate speed (cm/yr) | 2.83 | 2.98 | +0.15 ± 0.04 (7/8) |
| RMS of plates > 1 % (cm/yr) | 3.36 | 3.47 | +0.10 ± 0.08 |

The main effect holds on the new main with the same size: about 10 points less deforming
continent, the deficit-weak share of the deforming continent from 64 to 38 %, no spikes. The
side effects of §4 did not recur: continental area, flooding and thick crust are unchanged
here, and the plate speeds moved the other way (+0.15 cm/yr, against −0.1 on the old base). So
those side effects are not robust; on the new main the fixes change plate speeds, T_p,
continental area and thickness by less than the seed scatter. All 16 runs exited normally.

## 6. Remaining

- Lower-plate fronts and the collision band's whole rings: the resolution term (§3).
- The material law of the sheet (`sheet_strength`: continental strength 0.5 with the exponent
  6, thick crust, young thermal age): #214.
- #222's display threshold is unchanged; with the spikes gone, its moment total is no longer
  dominated by single cells.
