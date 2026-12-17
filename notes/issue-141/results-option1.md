# #141 option 1: results

Ridge crust thickness from the spreading rate, as in [plan.md](plan.md):

    H = 7 km · (1 − exp(−rate / 1 cm/yr))   [+ 80 m/K · ΔT_mantle, ΔT = 0 until #208 phase 3]

The carbon cycle's seafloor uptake and the escape's serpentinization H₂ and seafloor O₂ sink act
on the new sea floor's **area**; ridge degassing stays per kg.

**Runs.**
- Barren default, 8 seeds × 1000 Myr, cell dumps every 100 Myr.
- main a6e7c17 (`r1205-202823-9a73`) against the change 12cb352 (`r1205-203652-0b61`), all on
  GitHub runners.
- Analysed with [analyse.py](analyse.py) (cell dumps) and [compare.py](compare.py) (logs).

The runs diverge chaotically, so the comparisons are between two 8-seed ensembles. A
difference smaller than ~2 standard errors is noise.

## The thickness itself

**New sea floor** (the new log line, cumulative from the start):

| | 500 Myr | 1000 Myr |
| --- | --- | --- |
| mean thickness (km) | 6.82 ± 0.01 | 6.84 ± 0.01 |
| thinner than 5 km | 2.0% | 1.8% |
| thinner than 2 km | 0 | 0 |

New crust is never thinner than 2.8 km: spreading needs ≥ 0.5 cm/yr (`min_spreading_rate`).

**Young crust (< 5 Myr) within 2 cells of a ridge, by that ridge's full rate**, pooled over the
seeds at 1000 Myr, as p5 / p50 / p95 (mean) in km:

| rate (cm/yr) | main | change |
| --- | --- | --- |
| 0–1 | 6.86 / 7.00 / 7.56 (7.05) | 3.20 / 5.72 / 7.08 (5.51) |
| 1–2 | 7.00 / 7.00 / 7.31 (7.05) | 4.47 / 6.11 / 7.09 (6.03) |
| 2–3 | 7.00 / 7.00 / 7.29 (7.04) | 5.31 / 6.62 / 7.09 (6.51) |
| 3–5 | 7.00 / 7.00 / 7.22 (7.03) | 6.41 / 6.92 / 7.14 (6.87) |
| > 5 | 7.00 / 7.00 / 7.17 (7.03) | 6.97 / 7.00 / 7.17 (7.01) |

500 Myr is the same within ~0.3 km. The thinning is smeared, for two reasons:
- the rate comes from the boundary dump's smoothed relative speed, not from the opening at
  creation;
- the 2-cell attribution mixes neighbouring segments.

The law's own values are 2.8 / 4.4 / 6.1 / 6.7 / 7.0 km at 0.5 / 1 / 2 / 3 / 5 cm/yr.

**All oceanic crust** (class 2), p1 / p5 / p50 / p95 in km:

| | main 500 | change 500 | main 1000 | change 1000 |
| --- | --- | --- | --- | --- |
| oceanic | 5.3 / 6.3 / 7.0 / 9.1 | 4.4 / 5.9 / 7.0 / 9.0 | 5.6 / 6.9 / 7.0 / 9.3 | 5.0 / 6.2 / 7.0 / 9.1 |
| mean | 7.29 | 7.19 | 7.33 | 7.24 |
| 0–10 Myr floor p5 | 7.00 | 5.85 | 7.00 | 6.06 |

The thin tail now starts at the ridge: 0–10 Myr floor p5 is 5.9–6.1 km, against 7.0. The
median stays 7.0 km because most crust comes from ridges faster than 3 cm/yr: the model's
median full rate is 5.4–6.3 cm/yr, and ~2% of production is slower than 2 cm/yr. Continental
crust is unchanged within noise (p50 33.7–34.1 against 34.1–34.4 km).

## Side effects (8-seed means ± SD; difference ± standard error)

| | main 500 | change 500 | diff | main 1000 | change 1000 | diff |
| --- | --- | --- | --- | --- | --- | --- |
| land % | 21.7 ± 8.0 | 21.4 ± 5.7 | −0.2 ± 1.7 | 23.5 ± 2.1 | 25.1 ± 4.6 | +1.6 ± 1.4 |
| sea level, dry offset (m) | 814 ± 123 | 843 ± 183 | +28 ± 47 | 912 ± 204 | 893 ± 121 | −19 ± 95 |
| continental flooded % | 38.8 | 42.0 | +3.3 ± 5.1 | 37.0 | 34.6 | −2.4 ± 5.5 |
| global T (°C) | 17.7 | 17.9 | +0.2 ± 0.3 | 18.8 | 18.6 | −0.2 ± 0.6 |
| pCO₂ (bar) | 0.545 | 0.518 | −0.027 ± 0.038 | 0.382 | 0.399 | +0.017 ± 0.027 |
| ridge degassing (Tmol/yr) | 3.75 | 3.10 | −0.66 ± 0.23 | 2.76 | 2.59 | −0.17 ± 0.18 |
| seafloor sink (Tmol/yr) | 10.65 | 8.66 | −2.0 ± 0.7 | 7.70 | 7.45 | −0.25 ± 0.61 |
| serpentinization H₂ (Tmol/yr) | 0.84 | 0.66 | −0.18 ± 0.12 | 0.45 | 0.44 | −0.01 ± 0.08 |
| sea floor created (km²/yr) | 6.06 | 5.58 | −0.48 ± 0.37 | 4.83 | 4.48 | −0.36 ± 0.39 |
| new sea floor mass (Gt/yr) | 121 | 109 | −12 ± 7 | 97 | 88 | −9 ± 8 |
| mean ocean age (Myr) | 60.3 | 58.3 | −2.1 ± 1.8 | 61.4 | 66.1 | +4.6 ± 5.9 |
| mean plate speed (cm/yr) | 4.20 | 4.16 | −0.04 ± 0.29 | 4.29 | 4.16 | −0.13 ± 0.20 |

**Expected from the physics.**
- Mass per m² of new sea floor −2.3%, so ridge degassing −2.3% at the same area.
- A sea floor ~0.16 km × 0.121 × 1.45 ≈ 28 m deeper over the ocean: sea level a few tens of m
  lower relative to the continents.
- Seafloor sink and serpentinization unchanged at the same area and CO₂.

**Observed.**
- All differences at 1000 Myr are within noise.
- At 500 Myr ridge degassing (−17%) and the seafloor sink (−19%) are lower by ~3 SE. The sea
  floor *created* is lower by 8% (1.3 SE) at the same time. Ridge degassing per mass created
  (0.031 → 0.028 mol/kg) and seafloor sink per area (1.76 → 1.55 mol/m²/yr; the uptake per m²
  rises with CO₂, which was lower) are close.
- So the 500 Myr dip follows a slower-spreading ensemble at that snapshot, plus the expected
  −2% per m² of degassing. It is not a change in the per-area laws.
- The carbon cycle compensates: pCO₂ and temperature are unchanged within noise.

**Closure.**
- Carbon closure residual: (5–6) × 10⁻¹⁴ of the reservoirs in both, unchanged.
- Sea-level budget "unexplained" is 0.0000 m in every seed.
- The crust mass ledger (test `crust_mass_ledger_closes`, 40 steps with new sea floor) passes;
  the new crust's actual mass is recorded.

**Runtime.** 1009 s against 955 s mean on GitHub runners (+6%, within runner variance; the
law is one `exp_m1` per new cell).

## #241's alteration cap

- New crust is ≥ 2.8 km, so the cap `min(d_alt, H)` never binds at creation (d_alt was
  0.7–1.3 km in these runs).
- It binds on samples thinned later (sheet transport, see [results.md](results.md)):

| over 1000 Myr, 8 seeds | main | change |
| --- | --- | --- |
| steps with a thin sample | 487 of 8000 (6%) | 840 of 8000 (10.5%) |
| samples in those steps | 1.7 on average | 1.7 on average |
| carbon spilled to other samples | 0 | 3.8 × 10¹⁶ mol (~6 × 10⁻⁷ of the seafloor uptake) |

- Thin samples are ~1–2 cells of the ~23,000 oceanic cells, about 2 × 10⁴ km².
- More of them now, because the sheet thins crust that starts at 3–6 km. Negligible for the
  carbon cycle. The step warning still reports them.
- Exposed peridotite would carbonate further (Kelemen & Matter 2008); keeping the min() was
  Sebastian's decision.

## Grid effects

- A ~110 km cell shows the average of magmatic and amagmatic segments along strike.
- The thinnest real ultraslow crust (~0 km in amagmatic segments) is sub-grid; the law gives
  the cell average.
- Slow ridges are one-cell-wide stripes. Their thinner crust lies ~0.2–0.6 km deeper by
  isostasy, as on Earth.

## Independent evaluation

A separate agent analysed both ensembles with its own scripts, pooling 500–1000 Myr and using
Welch t across seeds. Its verdict: the change does what it claims, there is no correctness bug,
every ensemble difference is within seed noise (|t| ≤ 1.5), and closure is intact.

**Young crust at ridge cells, by the current rate** (formula in brackets):

| full rate (cm/yr) | 0.5–1 | 1–1.5 | 1.5–2 | 2–3 | 3–5 |
| --- | --- | --- | --- | --- | --- |
| H (km) | 5.27 (3.74) | 5.69 (5.02) | 6.03 (5.79) | 6.48 (6.44) | 6.86 (6.88) |

Slow ridges come out thicker than the formula. A 110 km cell takes ≥ 10 Myr to fill at slow
spreading, and the crust records the largest opening at its creation, which is often earlier or
faster. This is a grid effect.

**Per unit of created area** (100–1000 Myr pooled):

| | change | expected |
| --- | --- | --- |
| ridge degassing | −1.6% | −2% |
| crust mass | −2.3% | matches the thickness |
| seafloor sink | −2.2% | follows the 2.5% lower pCO₂ |

**Sea-floor production.** The ensemble totals are lower by ~9% because these seeds made less
sea floor (−7% area, t −1.15). The 500 Myr dip had recovered by 800 Myr.

**Watch item.** Production is −4.9% over 100–1000 Myr (t −0.9). That is not significant, and no
known mechanism would give more than ~2%.

**Alteration cap.** Not a problem:
- what is left in the reservoir is ≤ 1e7 mol per seed;
- oceanic cells thinner than 1 km are 23 of 1.89 M (change) against 14 of 1.92 M (main).

**Low-severity findings, and what was done:**
- The open-sea-floor branch counts its full area while the ledger books the net mass. This is
  intended: it is new surface. Now documented in the code.
- The "≥ 2.8 km" statements hold for the default `min_spreading_rate`: now stated in the code.
- The degenerate restart does not count area: negligible.
- No dedicated test of the gap fill: the crust mass ledger test and the law and carbon tests
  cover it.
- The share thinner than 2 km is 0 by construction: kept, because #141 asked for it.
