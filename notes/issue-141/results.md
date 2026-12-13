# #141: crustal thickness on current main

Re-measurement for [#141](https://github.com/ISibboI/world-simulator/issues/141). The options
are in [options.md](options.md).

**Setup.**
- main at 875afa7 (after #239, #241, #248/#249): barren default start (epoch 0, 40% continents,
  1.5× ocean, no initial sediment);
- 8 seeds (0–7) × 1000 Myr, `--snapshot-interval 100 --cell-dump`;
- run request `r1205-185605-150f-issue-141`, all 8 ok;
- analysed with [analyse.py](analyse.py), pooled over seeds per snapshot (8 × 40,962 cells).

Numbers are per cell, so area-weighted.

**Classes** (as in the dump):
- *oceanic*: thinner than 12 km and denser than 2850 kg/m³;
- *transitional*: neither oceanic nor continental origin, i.e. arcs and plateaus thicker than
  12 km;
- *continental origin*: felsic > 0.5 and too buoyant to subduct, stretched margins included.

"thick" is the crystalline crust; "+sed" adds the bulk sediment (Moho depth, as measured on
Earth).

## Summary

| | t = 0 | 100 Myr | 500 Myr | 1000 Myr | issue (4 seeds, 500 Myr, old main) |
| --- | --- | --- | --- | --- | --- |
| oceanic p5 / p50 / p95 (km) | 7.0 / 7.0 / 7.0 | 6.5 / 7.0 / 8.4 | 6.5 / 7.0 / 9.0 | 6.2 / 7.0 / 9.1 | 7.0 / 7.0 / 7.6–8.3 |
| oceanic mean (km) | 7.00 | 7.18 | 7.26 | 7.29 | – |
| oceanic + transitional, share > 12 km / > 15 km | 0 / 0 | 2.2% / 0.7% | 4.8% / 2.8% | 6.7% / 3.5% | – |
| continental p5 / p50 / p95 (km) | 24.8 / 33.8 / 35.4 | 16.9 / 33.3 / 38.1 | 19.2 / 34.1 / 46.5 | 17.1 / 33.6 / 52.1 | – / ~30 / ~45 |
| continental mean (km) | 31.9 | 31.3 | 34.1 | 34.0 | – |
| continental + sediment, p50 / mean (km) | 33.8 / 31.9 | 33.6 / 31.7 | 35.2 / 35.4 | 34.8 / 35.5 | – |

The continental time series is flat after ~300 Myr:
- median 33.5–34.1 km;
- mean 33.0–34.6 km;
- with sediment, mean 34.5–35.7 km.

## Oceanic crust

**The bulk is still exactly 7 km.** The median is 7.0 at every time, and 0–10 Myr-old floor has
p5/p50/p95 = 7.00 / 7.00 / 7.33 km. Every ridge makes 7 km; nothing depends on the spreading
rate.

**Both tails grow with age.** They come from processes acting on the crust after it formed,
not at the ridge.

| sea-floor age (Myr) | cells | p5 / p50 / p95 (km), 1000 Myr | mean |
| --- | --- | --- | --- |
| 0–10 | 27,880 | 7.00 / 7.00 / 7.33 | 7.04 |
| 10–30 | 42,510 | 7.00 / 7.00 / 7.90 | 7.12 |
| 30–60 | 41,635 | 6.88 / 7.00 / 8.64 | 7.21 |
| 60–100 | 30,568 | 6.13 / 7.05 / 9.05 | 7.29 |
| 100–200 | 26,431 | 5.98 / 7.14 / 10.03 | 7.50 |
| > 200 | 15,145 | 5.88 / 7.24 / 11.68 | 8.07 |

(500 Myr is the same within ±0.2 km per bin.)

**Thick tail (> 7.5 km, ~16% of oceanic cells at 1000 Myr).**
- 46% have felsic > 0.02: arc crust and accretion behind trenches, mixing at margins.
- 39% are denser than 2905 kg/m³: plume crust (#106, 2950 kg/m³).
- 22% lie within 3 cells of a trench.

The plateaus proper are thicker than 12 km and so are counted as transitional:
- 20–30 km transitional columns have felsic ≈ 0, density 2932 kg/m³ and median elevation
  −3.0 km, so they are #106's oceanic plateaus;
- 12–20 km columns are mostly arcs (felsic 0.38).

Oceanic plus transitional crust thicker than 15 km covers 2.7–3.5% of the surface after 400 Myr.

**Thin tail (< 6.9 km, ~7% of oceanic cells; p1 ≈ 5.2–5.5 km).**
- Mostly old floor: only ~30% lie within 5 cells of a ridge.
- 36% carry some felsic material.
- None are marked rifted.

The likely cause is the sheet transport (#70), which thins crust where the deformation
velocity diverges, plus mixing at margins. It is not a ridge process.

**Spreading rates** (ridge-flank records in the boundary dump, full rate):

| t | p10 / p50 / p90 (cm/yr) | < 1.2 cm/yr: length / production | 1.2–2 cm/yr: length / production | > 8 cm/yr: length / production |
| --- | --- | --- | --- | --- |
| 100 Myr | 1.17 / 4.41 / 8.38 | – | – | – |
| 500 Myr | 1.77 / 5.83 / 11.20 | 6.2% / 0.6% | 5.6% / 1.4% | 31% / 53% |
| 1000 Myr | 1.67 / 6.38 / 11.11 | 6.5% / 0.7% | 6.2% / 1.6% | 33% / 53% |

About 12% of the model's ridge length spreads slower than 2 cm/yr, but it makes only ~2% of the
new crust.
- Earth (*mem.*): ultraslow and slow ridges are roughly a third or more of the ridge length,
  with a length-weighted median of ~3–4 cm/yr.
- The model's ridges are faster, which fits an early hot planet with fast plates. A
  spreading-rate law would therefore thin only a narrow band along ~12% of the ridges.

## Continental crust

**At t = 0** (`tectonics/mod.rs`, `Simulation::new`; not `generation.rs`):
- thickness rises from 22 km at the coast to 35 km inland, quadratically over 1000 km, ±0.5 km
  noise;
- nothing starts thicker than 35.5 km;
- p50 is 33.8 km and the mean 31.9 km, because ~45% of the continental cells lie within
  5 cells of the coast, where the margin ramp is.

| cells from non-continental crust | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10+ |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| median at t = 0 (km) | 24.9 | 27.0 | 29.1 | 30.8 | 32.3 | 33.5 | 34.3 | 34.8 | 35.0 | 35.0 |
| median at 1000 Myr (km) | 21.3 | 28.2 | 31.5 | 32.8 | 33.5 | 33.8 | 34.0 | 34.3 | 34.4 | 34.6 |
| p90 at 1000 Myr (km) | 41.7 | 42.6 | 42.3 | 42.8 | 44.1 | 44.8 | 45.2 | 45.9 | 46.6 | 51.8 |

**Over time.**
- The interior stays at ~34.5 km.
- The margins thin, so the first ring falls from 25 to 21 km.
- Orogens build the thick tail:
  - p95 rises from 35 to 46–52 km;
  - > 45 km covers 6–12% of the continental cells after 300 Myr, more than 99% of them marked
    orogenic;
  - the tail is capped by collapse and lower-crustal flow above 40 km and the 75 km cap.

**Thin tail (< 20 km, p5 ≈ 17–19 km).**
- It covers 5–10% of the continental cells.
- 74–96% of it lies within 2 cells of non-continental crust.
- 30–85% of it is marked rifted, most in the first 200 Myr.
- So it is stretched passive margins and rift flanks.

**Why the median is higher than in the issue.** The issue measured ~30 km on the main of
#99, with fewer, smaller continents and more margin per area. The current start has 40%
continents in larger blocks, so more interior. The whole difference is in how much of the
continental area lies in the margin ramp. There is no drift over time.

**Model reference.** 35 km is the model's "normal" continental crust: zero excess potential
energy in `deformation.rs` (`REFERENCE_THICKNESS`), crustal flow above 40 km, and stretching
preferring thicker crust. Interiors stay at it because nothing thickens them except
collisions.

## Grid effects

- At ~110 km cells:
  - a ridge is one or two cells wide;
  - passive margins (on Earth 50–300 km wide) are one or two rings;
  - the initial 1000 km quadratic ramp is a resolved but deliberately wide margin.
- The thinnest continental crust (stretched margins, < 20 km) sits in exactly those rings, so
  its share depends on the resolution.
- A spreading-rate law would thin one-cell-wide stripes along slow ridges. A real ultraslow
  ridge alternates, along strike, magmatic segments with 4–7 km crust and amagmatic segments
  with ~0 km, over tens of km. A cell would show only the segment average (2–4 km).

## Independent check

A separate agent wrote its own script on the same dumps. Its numbers agree with the tables to
within rounding:
- oceanic p5 / p50 / p95 at 1000 Myr: 6241 / 7000 / 9121 m;
- continental: 17067 / 33650 / 52051 m, mean 33951 m;
- slower than 2 cm/yr: 12.7% of the ridge records and 2.2% of the production.

It also reviewed option A's couplings; its additions are in [options.md](options.md), A item 7.
