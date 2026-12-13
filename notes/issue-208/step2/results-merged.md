# #208 step 2 (#275) after the merge with main: results

Branch 850b0e7 (main 6c7b55b merged in: #256, #260, #276, #266/#270), defaults as decided on
2026-12-12 (megathrust-limited A, `drag_viscosity` off, `lid_continents` off). Same methods as
[results-megathrust.md](results-megathrust.md): [analyse.py](analyse.py), [sweep.py](sweep.py);
8 seeds × 1000 Myr, means over 200–1000 Myr; paired sign-flip tests against main 6c7b55b, Holm
over the four primaries (8 seeds: p ≥ 0.0078, Holm ≥ 0.031). Raw output:
[analyse-merged.txt](analyse-merged.txt). No retuning.

## Answer

**The direction survives the merge: with the new defaults the model still leans Korenaga
against main** (T_p +40 K at 1000 Myr, sea floor +29 Myr, plates −0.9 cm/yr, loss −6 TW; all
Holm 0.031). The fixed-mantle sweep stays neutral (n ≈ 0). The cost to the continents grows
through the merge: continental area is −5.0 points against main (before the merge −1.9 against
the old main), and the continents are still thickened and hardly flooded. The drag-on bracket
stays classical and destroys continents, and one of its seeds blew up numerically.

| 8 seeds × 1000 Myr | main 6c7b55b | **default, merged** | default, pre-merge | drag on, merged (7) | drag on, pre-merge | old main |
|---|---|---|---|---|---|---|
| T_p at 1000 Myr (°C) | 1502 | **1542*** | 1557 | 1494 | 1503 | 1513 |
| oceanic loss (TW) | 45.1 | **38.8** | 37.7 | 47.5 | 47.6 | 45.0 |
| sea-floor age (Myr) | 58 | **87*** | 85 | 63 | 61 | 61 |
| mean speed (cm/yr) | 4.1 | **3.2*** | 3.0 | 5.7 | 5.3 | 4.0 |
| continental area (%) | 33.6 | **28.6** (p 0.008) | 32.3 | 23.0 | 24.4 | 34.2 |
| felsic crust (10⁹ Gt) | 16.5 | **15.9** (p 0.06) | 16.7 | 14.1 | 14.7 | 16.6 |
| land (%) | 18.6 | 25.0 | 22.4 | 21.9 | 20.5 | 17.6 |
| collision stacking (Gt/yr) | 35 | 35 | 29 | 225 | 234 | 40 |
| eclogite foundering (Gt/yr) | 3.8 | 6.7 | 5.0 | 16.0 | 13.4 | 3.6 |
| sheet deformation rms (cm/yr) | 0.73 | 0.90 | 0.69 | 5.8 | 5.5 | 0.78 |
| net rotation (cm/yr) | – | 0.48 | 0.48 | 1.22 | 1.05 | – |
| continental crust at 1000 Myr: flooded / thickness 10/50/90% (km) | 43% / 23/35/44 | **6% / 35/48/52** | 11% / 34/45/51 | 4% / 40/50/57 | – | 34% / 24/38/49 |

(* Holm 0.031 against main. "Drag on" = `--set lithosphere.drag_viscosity=1`; pre-merge
columns are `mt-nodrag-nolidc` and `mt-nolidc` from a0b45aa, run against the old main.)

## Direction (fixed-mantle sweep, 4 seeds × 300 Myr, means 200–300 Myr)

| default | 1350 °C loss / age / speed / cont. | 1450 °C | 1550 °C | n(Q) | n(Q per ocean area) |
|---|---|---|---|---|---|
| merged | 40.8 / 63.6 / 3.88 / 29.3% | 42.0 / 65.9 / 3.43 / 32.0% | 40.4 / 73.1 / 3.02 / 31.3% | −0.06 (−0.34…0.19) neutral | 0.14 (−0.18…0.44) |
| pre-merge | 40.5 / 56.9 / 3.92 / 34.7% | 40.4 / 67.6 / 3.27 / 34.3% | 40.7 / 72.0 / 3.00 / 33.4% | 0.03 (−0.15…0.29) neutral | −0.11 (−0.31…0.09) |

The loss is flat with T_p, the sea floor gets older and the plates slower in a hotter mantle:
unchanged by the merge.

## Present-day calibration (1350 °C)

Main itself moved at 1350 °C: the sea floor is 64.0 Myr old (old main 55.9, +14%), speed 3.62,
loss 40.2 TW (`sweep-main-1350`, 4 × 300 Myr). The merged default against the current main:
age 63.6 (−1%), loss 40.8 (+1.5%), speed 3.88 (+7%, just outside the plan's 5%), plates 25.8
(−4%). The age shift is main's, not #275's; C is not recalibrated.

**New at 1350 °C:** the merged default loses continental area even at today's mantle: 29.3%
against main's 34.1% (before the merge 34.7 against 35.4), felsic 15.6 against 16.5 × 10⁹ Gt,
eclogite foundering 4.7 against 2.5 Gt/yr. A's pair thickens the continents (~48 km, few
flooded); likely (not isolated) #267 makes thick continental columns founder and melt, so the thickening that cost
nothing before the merge now costs mass and area. The thickening is the known side effect of A
(results-megathrust: no upper-plate extension or back-arc spreading in the rigid-plate model).

## The drag-on bracket

Classical, as before the merge (T_p −8 K against main, speed +1.6 cm/yr, continental −10.7
points, stacking ×6, sheet deformation rms 5.8 cm/yr, 7.8 unconverged deformation solves per
run). **Seed 5 failed at 402 Myr** (panic `min > max, or either was NaN`): the deforming sheet
was already running away (deformation rms 9.8 cm/yr at 350 Myr, 98% of the continental crust
deforming), then at 396–400 Myr the plates ran away (mean speed 2753 cm/yr, mean sea-floor age
0.2 Myr, elevation up to 322 km, ridge CO₂ ×100), which blew up the climate and the hydrology
(runoff 5e68 km³/yr) and finally the NaN. **Not #280** (no lake-for-the-ocean step; the
hydrology is a consequence): a tectonic/velocity-solve runaway of the weak-drag bracket (drag
×0.083 at T_p 1530 °C). Before the merge the same bracket peaked at 25 cm/yr deformation rms
(mt-nolidc), merged 119 cm/yr in seed 6 at 250 Myr (recovered). Not reproduced (the seed needs
~4 h on one core to reach 400 Myr). Excluded; n = 7 for that column.

No #280 failures: 0 of 8 (default), 0 of 8 (main), 0 of 7 (drag on), 0 of 16 (sweeps).

## Runs

`agent-scratch/runs/`: `main-6c7b55b`, `merged`, `merged-drag` (8 × 1000 Myr), `sweep-merged-{1350,1450,1550}`,
`sweep-main-1350` (4 × 300 Myr at a fixed mantle).
