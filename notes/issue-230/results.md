# #230: background strain of the deformable sheet — measurements

**Runs.** Barren default start, main 5322e16 plus a diagnostic that changes nothing in the
simulation (commit 87d44da: viscosity, per-sample strain integrals and #222's seismicity in the
cell dump). Seeds 0–3 × 1000 Myr at 4, 5 and 6 subdivisions (cells ~480, ~240 and ~120 km
apart), snapshots every 100 Myr. Statistics are pooled over seeds and the snapshots at
200–1000 Myr (36 per resolution).

Scripts: [strain.py](strain.py) (distributions, zones, strength terms, integrals, seismicity),
[net.py](net.py) (Q3), [maps.py](maps.py). Code trace and causes: [causes.md](causes.md).

**Zones.** By distance to the nearest cell of another plate:
- boundary: ≤ 300 km;
- transition: 300–600 km;
- interior: > 600 km.

At 4 subdivisions, "boundary" is only the boundary cell itself.

**Crust classes.** Continental (cls 0), transitional, young ocean (< 40 Myr), old ocean.

## Q1: how large, by crust type and resolution

Area shares (% of each group) by strain-rate class (s⁻¹), and the median and p90 of the non-zero
values:

| subdiv | group | % of surface | 0 | < 10⁻¹⁸ | 10⁻¹⁸–10⁻¹⁷ | 10⁻¹⁷–10⁻¹⁶ | 10⁻¹⁶–10⁻¹⁵ | > 10⁻¹⁵ | median ≠0 | p90 ≠0 |
|---|---|---|---|---|---|---|---|---|---|---|
| 6 | all | 100 | 86.1 | 2.0 | 1.6 | 4.4 | 5.8 | 0.1 | 7.1e-17 | 4.1e-16 |
| 6 | continental | 38.4 | 68.1 | 3.0 | 3.3 | 10.5 | 14.7 | 0.4 | 9.0e-17 | 4.3e-16 |
| 6 | cont. interior | 28.4 | 76.8 | 2.7 | 2.8 | 9.6 | 8.1 | 0.0 | 5.8e-17 | 2.6e-16 |
| 6 | cont. boundary | 6.2 | 38.1 | 3.9 | 4.8 | 13.0 | 38.3 | 2.0 | 1.9e-16 | 6.5e-16 |
| 6 | young ocean | 28.5 | 97.4 | 1.8 | 0.5 | 0.2 | 0.1 | 0.0 | 1e-19 | 1.3e-17 |
| 6 | old ocean | 28.8 | 99.1 | 0.6 | 0.2 | 0.2 | 0.1 | 0.0 | 2e-19 | 5.6e-17 |
| 5 | all | 100 | 80.4 | 1.7 | 2.0 | 6.6 | 8.8 | 0.4 | 9.0e-17 | 4.7e-16 |
| 5 | continental | 38.4 | 54.6 | 2.5 | 3.8 | 15.8 | 22.3 | 1.1 | 1.1e-16 | 5.0e-16 |
| 5 | cont. interior | 25.9 | 65.6 | 2.5 | 3.7 | 16.4 | 11.8 | 0.0 | 6.2e-17 | 2.4e-16 |
| 5 | young / old ocean | 27 / 30 | 97.3 / 98.3 | | | 0.5 / 0.5 | 0.3 / 0.1 | 0 | | |
| 4 | all | 100 | 73.2 | 1.8 | 2.9 | 8.4 | 12.9 | 0.8 | 1.1e-16 | 5.7e-16 |
| 4 | continental | 40.1 | 41.6 | 3.3 | 4.7 | 18.0 | 30.4 | 2.0 | 1.3e-16 | 6.1e-16 |
| 4 | cont. interior | 19.8 | 60.3 | 4.2 | 5.6 | 20.0 | 9.9 | 0.0 | 4.2e-17 | 1.9e-16 |
| 4 | young / old ocean | 27 / 29 | 95.1 / 97.3 | | | 1.2 / 1.1 | 1.0 / 0.4 | 0 | | |

**Area ≥ 10⁻¹⁶ s⁻¹** (% of the surface; in brackets ≥ 10⁻¹⁷ and ≥ 10⁻¹⁵):

| subdiv | ≥ 10⁻¹⁶ | ≥ 10⁻¹⁷ | ≥ 10⁻¹⁵ | share of continental crust ≥ 10⁻¹⁶ | on continental crust | in interiors | weak samples (η < 10²⁸) |
|---|---|---|---|---|---|---|---|
| 6 | **5.9** | 10.3 | 0.1 | 15 % | 98 % | 40 % | 9.3 % |
| 5 | **9.2** | 15.9 | 0.4 | 23 % | 97 % | 34 % | 13.1 % |
| 4 | **13.7** | 22.1 | 0.8 | 32 % | 95 % | 15 % | 17.2 % |

**Seed spread and trend.** The deforming area grows over the first 300–500 Myr, then fluctuates
strongly (seed means over 100–1000 Myr, ≥ 10⁻¹⁶ s⁻¹, % of the surface):

| subdiv | 100 | 200 | 300 | 500 | 700 | 1000 | per-seed means (200–1000 Myr) |
|---|---|---|---|---|---|---|---|
| 6 | 2.1 | 4.4 | 6.5 | 7.4 | 5.3 | 6.9 | 1.4, 4.0, 7.7, 10.7 |
| 5 | 4.8 | 7.7 | 7.3 | 9.7 | 10.9 | 7.9 | 4.2, 8.8, 10.6, 13.4 |
| 4 | 6.3 | 8.7 | 10.2 | 14.4 | 15.8 | 16.5 | 12.0, 12.4, 13.8, 16.8 |

Single snapshots reach 20% of the surface (46% of the continental crust) at 6 subdivisions
(seed 0, 1000 Myr; [maps-seed0-1000.png](maps-seed0-1000.png)). Others fall to 0.2% (seed 2).
This is the same variability as #249's "outlier seed with 10× continental strain".

**Against the GSRM** (Kreemer et al. 2014):
- **Oceans:** the plate interiors are rigid (95–99% exactly zero), but by construction (`oceanic_min_strength`), not as a result.
- **Stable continental interiors:** most continental crust is also exactly zero (68% at 6
  subdivisions). Where it is not zero, the strain rate is not a low background but a
  Tibet/Basin-and-Range level of 10⁻¹⁶–10⁻¹⁵ s⁻¹, in large contiguous patches (maps).
- **Area deforming ≥ 10⁻¹⁶ s⁻¹:** 6–14% of the surface. The GSRM's ~14% includes all plate
  boundary zones, oceanic ones too. Here the sheet's deformation is 95–98% continental.
- **Continental share:** 15% (6 subdivisions) to 32% (4 subdivisions) of the continental crust
  deforms. Earth's diffusely deforming continent is roughly 10–15% of the continental area: the
  Alpine–Himalayan belt, western North America, the Andes, East Africa.
- **Threshold caveat:** the GSRM's deforming zones include many at 10⁻¹⁷–10⁻¹⁶ s⁻¹, while
  the shares here are counted at ≥ 10⁻¹⁶. The comparison is approximate.
- **Verdict:** at 6 subdivisions the mean is at the high end of Earth-like, but with too much
  variance (runaway seeds). At 5 and 4 subdivisions it is too high.

## Q2: physical or numerical

See [causes.md](causes.md). In short:
- **Rigid blocks have exactly zero strain.** There is no numerical noise floor. 91 / 87 / 85% of
  the area at ≥ 10⁻¹⁶ s⁻¹ is weak samples; the rest is a one-cell rim of rigid samples next to
  them (6 / 5 / 4 subdivisions).
- **Weak samples sit at the viscosity floor.** The median viscosity at ≥ 10⁻¹⁶ s⁻¹ is exactly
  10²⁷ Pa·s·m at all resolutions. Floor viscosity × plate-scale stresses → 10⁻¹⁶–10⁻¹⁵ s⁻¹:
  the magnitude is physical.
- **What makes continents weak** (continental samples ≥ 10⁻¹⁶ s⁻¹ at 6 subdivisions, sheet
  strength p50 0.09):
  - orogenic term < 0.75 in 91% (p50 0.39);
  - thickness term < 0.75 in 49%;
  - thermal term < 0.75 in 54%;
  - rift fabric < 0.75 in 34%.

  At zero strain, the median continental sample has s = 0.50 (fully healed). The same holds at 4
  and 5 subdivisions.
- **Orogenic-weak continental area** (o ≥ 0.59, weak from that term alone): **16 / 22 / 32%** of
  the continental crust at 6 / 5 / 4 subdivisions. Crust > 47 km: 3.7 / 7.1 / 7.6%.

**Candidate fixes tested** (same seeds, same analysis; experiment switches on this branch, see
below):

| variant | subdiv | ≥ 10⁻¹⁶ (% surface) | continental ≥ 10⁻¹⁶ | weak | orogenic-weak cont. | cont. with any seismicity |
|---|---|---|---|---|---|---|
| main | 6 | 5.9 | 15.1 % | 9.3 | 15.6 % | 27.9 % |
| F1 rate threshold | 6 | **4.4** | 10.9 % | 7.6 | 9.5 % | 23.0 % |
| F3 proportional collision weakening | 6 | 6.3 | 16.2 % | 10.9 | 14.4 % | 32.6 % |
| F1 + F3 | 6 | 5.3 | 13.6 % | 8.2 | 9.6 % | 25.3 % |
| main | 4 | 13.7 | 32.4 % | 17.2 | 32.4 % | 57.8 % |
| F1 | 4 | 9.4 | 22.1 % | 12.5 | 19.0 % | 45.9 % |
| F3 | 4 | 9.8 | 22.3 % | 13.5 | 19.0 % | 48.5 % |
| F1 + F3 | 4 | **7.7** | 18.0 % | 10.7 | 14.0 % | 43.4 % |

- **F1** (`--set sheet.orogenic_min_rate=1e-15`): the sheet's shortening marks continental crust
  orogenic only at ≥ 10⁻¹⁵ s⁻¹, like the existing rift-fabric threshold.
  - It removes ~40% of the orogenic-weak continent and 25–30% of the deforming area at both
    resolutions.
- **F3** (`--set sheet.orogenic_proportional=1`): crust thickened in a collision band gets
  orogenic weakening in proportion to its thickening strain, instead of the full weakening for
  ≥ 1% thickening.
  - It helps only at 4 subdivisions (−30%, orogenic-weak 32 → 19%), not at 6 (within noise).
  - So it is the resolution part: at coarse cells the one-ring band of ~480 km cells is fully
    weakened by small strains.
- **F1 + F3:**
  - The resolution ratio of the deforming area (4 vs 6 subdivisions) falls from 2.3× to 1.45×.
  - The ratio of the orogenic-weak area falls from 2.1× to 1.5×.
- **Seed noise is large** (per-seed means 1–17%), and the runs diverge, so the variants are
  unpaired. Welch t on per-seed means:
  - only F1 + F3 at 4 subdivisions is clearly significant (5.4–10.6 vs 12.0–16.8 %, t ≈ 4);
  - F1 at 4 subdivisions t ≈ 1.7 (p ≈ 0.15), F3 at 4 t ≈ 1.8, F1 at 6 t ≈ 0.7.

  So "F1 helps at both resolutions" and "F3 only at coarse grids" are suggestive, not shown. The
  orogenic-weak area and the mechanism are the stronger evidence; a decision needs 8+ seeds.
- **Side effects**, not evaluated in depth: flooded continental crust 28 → 29–32% at 6
  subdivisions (within noise); collision length varies with seed.
- **Neither fix stops the late growth at 4 subdivisions** (F1 + F3 still reaches 9.5% at
  1000 Myr). The thickness and thermal terms (§3c of causes.md) and the binary rigid-or-floor
  behaviour remain.

## Q3: does it move mass?

**Yes: it is real, mostly coherent deformation, not noise around zero.**

Per sample, since its crust was placed: ∫ε̇ dt (gross strain), ∫dil dt (net areal strain ≈ −Δh/h
from strain), and the coherence |∫dil| / ∫|dil|. Samples tracked ≥ 100 Myr (median ~400 Myr)
with gross strain ≥ 0.02 ([net.py](net.py)):

| subdiv | group | share strained | gross strain p50 | \|net strain\| p50 | coherence p50 | thickened | \|net\| ≥ 0.1 |
|---|---|---|---|---|---|---|---|
| 6 | continental | 46 % | 0.44 | 0.15 | 0.69 | 53 % | 60 % |
| 6 | cont. interior | 43 % | 0.42 | 0.14 | 0.69 | 51 % | 59 % |
| 6 | cont. boundary | 59 % | 0.54 | 0.18 | 0.70 | 57 % | 63 % |
| 5 | continental | 64 % | 0.55 | 0.18 | 0.62 | 54 % | 65 % |
| 4 | continental | 76 % | 0.47 | 0.16 | 0.60 | 60 % | 60 % |

- The integrals are kept at a fixed local vertex in the plate frame, while material flows
  through it (they reset only when crust is newly placed). So ∫dil is the time-integrated
  divergence at a place, not the strain of one parcel. Persistent divergence still means a net
  crust flux, so "it moves mass" holds; in aggregate thickening and thinning cancel (Σnet/Σgross
  = +0.06 at 6, −0.15 at 4 subdivisions), so it redistributes crust.
- 64% of the strained samples are rigid now (their coherence is 0.77, the weak ones' 0.57): much
  of the integral is past deforming episodes.
- About half the continental samples (6 subdivisions) to three quarters (4 subdivisions) are
  strained over a few hundred Myr.
- Of those, 60% change their thickness by ≥ 10% net. Thickening and thinning are about balanced
  (51–60% thicken), so the sheet redistributes crust within the weak regions:
  - it thickens belts (pushing them to the thickness weakening);
  - it thins and heats others (pushing them to the thermal weakening).
- Coherence 0.6–0.7 is far above noise (~0.04 for random signs over ~400 steps). About 15–20% of
  the gross strain reverses and cancels as much again. Orogenic weakening counts the gross
  shortening, not the net. F1 is a rate filter: it removes all slow sheet-driven marking, not only
  the reversing part (see causes.md 3b).
- (The `d_thick` diagnostic, the thickness change by transport, also contains advection of
  thickness gradients by moving sub-blocks. Q3 therefore uses the strain integrals.)

## #222's seismic map per resolution

[maps-seed3-700.png](maps-seed3-700.png) and [maps-seed0-1000.png](maps-seed0-1000.png): the
strain rate and the seismic moment rate, same seed at 4 / 5 / 6 subdivisions (the runs diverge,
so the geography differs).

| subdiv | continental crust with any seismicity | cells dominated by intraplate deformation | their share of the planet's moment rate |
|---|---|---|---|
| 6 | 28 % | 9.2 % of the surface | 2.4 % |
| 5 | 43 % | 13.6 % | 4.0 % |
| 4 | 58 % | 16.2 % | 8.5 % |

- On Earth, intraplate seismicity is ~1% of the moment rate (`activity.rs`). The tinted area
  comes from the 10⁻¹⁷ threshold (`MIN_STRAIN_RATE`): the 10⁻¹⁷–10⁻¹⁶ band adds 4.4 / 6.6 / 8.4%
  of the surface.
- **Spikes (a separate numerical defect).** The moment-rate share is dominated by rare
  single-cell strain-rate spikes of 10⁻¹³–2·10⁻¹⁰ s⁻¹:
  - 6–18 cells in 40 snapshots per variant, ~10⁻⁵ of the cells;
  - continental samples at the viscosity floor, some with no viscosity yet (NaN: crust newly
    placed) or shown on two cells.
  - One such cell carries 45% of the planet's moment rate in one snapshot (F1 at 6 subdivisions,
    hence that variant's 18% pooled share).
  - They hardly affect area statistics, but they distort #222's global moment rate. They deserve
    a look (e.g. no strain estimate for samples without a solved viscosity, or with few
    neighbours in the plate), separately from the background question.
- Raising the display threshold to 10⁻¹⁶ would remove the faint tint but not the large patches at
  10⁻¹⁶–10⁻¹⁵, which are what the sheet actually does.
