# #208 phase 2: results

Plan: [plan.md](plan.md), review: [review-plan.md](review-plan.md); independent evaluation
of these results: [review-results.md](review-results.md) (ready for PR; its text fixes are
applied below). Code: `src/rotation.rs`
(day length, scalings), `temperature.rs`, `climate.rs`, `ocean.rs`, `presets.rs` (the start
follows the history), viewer "Day" row.

## Day length (input)

Piecewise linear in age through geological constraints (sources in `src/rotation.rs` and the
plan); no resonance stall (proposed choice; the robust cyclostratigraphic points already give a
slow Proterozoic). Factors at that day: eddy diffusivity `(Ω/Ω₀)^(−4/5)`, Hadley edge
`30° (Ω/Ω₀)^(−1/2)`.

| run time (Myr) | age (Ma) | day (h) | eddy diffusivity × | Hadley edge |
|---:|---:|---:|---:|---:|
| 0 | 4000 | 13.2 | 0.62 | 22.2° |
| 200 | 3800 | 13.7 | 0.64 | 22.7° |
| 500 | 3500 | 14.5 | 0.67 | 23.3° |
| 1000 | 3000 | 15.7 | 0.71 | 24.3° |
| 2000 | 2000 | 17.7 | 0.79 | 25.8° |
| 3000 | 1000 | 20.1 | 0.87 | 27.4° |
| 4000 | 0 | 24.0 | 1 | 30° |
| 5000 | future | 26.9 | 1.09 | 31.7° |
| 5900 | future (1.2 S₀) | 29.4 | 1.18 | 33.2° |

## Bit identity at 24 h

- `rotation::tests::todays_rotation_is_exactly_neutral`: every factor and both latitude
  mappings return their input bit for bit at a 24 h day (fixed, or the history at 4000 Myr).
- `temperature::tests::faster_rotation_steepens_the_equator_to_pole_gradient`: a fixed 24 h
  day and the history at the present give bit-identical temperature fields.
- Planet run, seed 0, 10 Myr: main 5322e16 and this branch with
  `--set temperature.day_length=24` log the same state hashes (`dc7e45feb17f7c23`,
  `c374bb909924b559`).

## Evaluation (barren default, 8 seeds, paired against main 5322e16)

Means over seeds per time window; paired differences branch − main with [min, max] over the
seeds. Raw tables: [full.txt](full.txt) (1000 Myr, carbon cycle on), [fixed.txt](fixed.txt)
(200 Myr, `--no-carbon-cycle`: the direct effect at the start's 7.3 bar), [zonal.txt](zonal.txt)
(zonal profiles from cell dumps, 4 seeds × 100/200/300 Myr, carbon cycle on). Scripts:
[analyse.py](analyse.py), [zonal.py](zonal.py).

### Direct effect (fixed CO₂, 20–300 Myr; day 13.3–13.7 h)

| quantity | main | branch | difference [min, max] |
|---|---:|---:|---:|
| global mean | 33.1 °C | 33.1 °C | −0.1…+0.1 K [−0.6, +0.6] |
| equator (10°S–10°N) | 41.6 °C | 45.8 °C | +4.2 K [+3.5, +4.9] |
| poles (> 70°) | 12.9 °C | 6.7 °C | −6.2 K [−6.7, −5.4] |
| equator–pole gradient | 28.7 K | 39.1 K | +10.4 K [+9.5, +11] |
| atmospheric heat transport (peak, each hemisphere) | 3.3 PW | 2.6 PW | −0.67 PW |
| ocean heat transport at 20°N | 1.0 PW | 0.15 PW | −0.87 PW |
| gyres (max) | 13 Sv | 7.6 Sv | −5.4 Sv |
| global precipitation | 2.39 m/yr | 2.58 m/yr | +0.19 m/yr |
| seasonal swing of the ITCZ (range of the 4 months) | 22.5° | 14.7° | −7.7° |
| seafloor weathering sink | 72.5 | 50.3 Tmol/yr | −22 Tmol/yr [−35, −9] |
| land weathering sink | 4.0 | 4.1 Tmol/yr | +0.1 |

The global mean does not change (the transport only redistributes heat); the tropics warm and
the poles cool, as in GCMs of faster rotation (Kaspi & Showman 2015; Spiegl et al. 2015: a
larger equator–pole gradient). The ocean's transport at 20° nearly vanishes: the Ekman
transport falls as 1/f, and with the Hadley cell ending at 22° the subtropical cells close
just poleward of 20° (geometry of the band interfaces at 19.5° and 26.4°). The gyres follow
Sverdrup's 1/β. The colder high latitudes make the bottom water colder, which slows the
seafloor weathering (activation energy 92 kJ/mol): a carbon-cycle feedback of the rotation.

### Full run (carbon cycle on, 1000 Myr; day 13.2 → 15.7 h)

| window (Myr) | pCO₂ main / branch (bar) | global °C main / branch (Δ) | equator Δ | poles Δ | gradient main / branch | permanent ice main / branch |
|---|---|---|---:|---:|---|---|
| 20–100 | 2.08 / 3.24 | 25.0 / 27.9 (+2.9) | +7.2 K | −3.5 K | 28.6 / 39.3 K | 0.01 / 0.02% |
| 100–300 | 0.77 / 1.48 | 19.3 / 23.0 (+3.7) | +7.7 K | −2.7 K | 29.1 / 39.5 K | 0.38 / 1.36% |
| 300–600 | 0.58 / 0.98 | 17.9 / 21.2 (+3.3) | +7.5 K | −3.3 K | 28.6 / 39.3 K | 0.47 / 2.82% |
| 600–1000 | 0.42 / 0.68 | 18.9 / 21.1 (+2.2) | +5.7 K | −2.7 K | 29.7 / 38.1 K | 0.35 / 2.57% |

- **pCO₂ stays 1.6–1.9× higher** (every seed, [+0.2, +1.2] bar): the weaker seafloor sink
  (colder bottom water) lets less CO₂ go until the warmer climate restores the balance; after
  ~100 Myr the sinks equal the sources again in both (sources 9.6–16 Tmol/yr, land sink
  1.8–2.0 main vs 2.3–2.8 branch, seafloor 7.4–27 Tmol/yr, branch within ±4 of main). The
  higher CO₂ makes the planet 2–4 K warmer globally, so the poles cool by only ~3 K while the
  tropics warm by 6–8 K.
- **Ice**: 2.6–2.8% of the surface permanently frozen after 300 Myr (main 0.35–0.47%):
  colder polar caps, mostly winter sea ice and polar land snow; no snowball tendency.
- **Precipitation** (zonal profiles, 100–300 Myr): the ITCZ band is wetter (1.8 → 2.8 m/yr at
  5°S–5°N, partly the warmer, higher-CO₂ climate); the subtropical dry belt (P − E minimum)
  moves from 20–25° to 15–20°; the storm-track maximum from 45–50° to 40–45°; the polar caps
  are drier (70–75°: 0.45 → 0.31 m/yr; mean poleward of 70° ~0.30 → 0.19) under colder air. The share of dry land
  (< 0.25 m/yr) moves equatorward with the dry belt: at 25–35° it falls from ~40% to 5–25%,
  poleward of 75° it rises. Land precipitation +0.1…+0.25 m/yr; arid land share and Köppen B
  share are within the seed noise. The ITCZ's seasonal swing narrows by 4–8°.
- **Closure**: carbon closure residual ≤ 1e-13 of the reservoirs in every run; the water
  cycle's global precipitation equals evaporation (clipped < 0.07%); water lost to space after
  1000 Myr 2.45–2.63 × 10¹⁷ kg (main 2.48–2.61).
- **Runtime**: unchanged (GitHub runners, 1000 Myr: branch 930–1421 s, main 971–1393 s).

### Far future (29.4 h, 2 seeds, 200 Myr, early Sun)

Stable, no change in the numerics: gradient 26–27 K vs 29 K at 24 h (the slower rotation
widens the cells and strengthens the eddies, ×1.18), gyres 13–20 Sv.

## Caveats

- Earth's three-cell wind table is stretched, not re-derived: faster rotation would also give
  more jets and cells (Kaspi & Showman 2015), which a zonal table cannot show.
- The Ω^(−1/2) Hadley edge is the eddy-limited (winter, descending-edge) scaling; Mitchell &
  Hill (2021) find Ω^(−1/3) for the downdraft width (25° instead of 22° at the start).
- The diffusivity's dependence on surface pressure (Vladilo et al. 2015: D ∝ p, relevant for
  the 7–10 bar start) is not included; it is a separate question (suggested follow-up).
- The sea salt of the cloud correction (#204) keeps Earth's wind latitudes.
- The EBM's band diffusion is the whole meridional transport, the tropical Hadley transport
  included, so the Ω^(−4/5) of the eddies also weakens the Hadley part. GCMs show a weaker,
  narrower Hadley transport at faster rotation too, but its scaling is not separately derived.
- The collapse of the ocean transport at 20° (1.0 → 0.15 PW) overstates the change: with the
  subduction latitude at 22°, the subduction band becomes the band next to the 19.5°
  interface, so the temperature difference across it is near zero by construction; the
  ocean transport's peak moves to ~13° (independent evaluation).
- pCO₂ ×1.6–1.9 and the +2–4 K global warming come through the carbon cycle's bottom water,
  defined as the annual-mean SST poleward of a fixed 55° (with fixed CO₂: 17.3 → 12.1 °C, the
  seafloor sink ×0.69). In the branch the bottom water nears its −1.8 °C floor after 300 Myr
  (1.2 °C mean), so this feedback saturates on a colder planet; it depends on that diagnostic.
- Not scaled: `thermal_wind_equator` (thermally driven winds are off by default), the sea-salt
  and cloud-albedo latitude patterns.
- The hash check is 1 seed × 10 Myr; the unit tests cover the identity of the factors.
- Grid: the 18 band interfaces (6–7° apart) resolve the narrower Hadley cell only coarsely;
  the near-zero ocean transport at 20° is partly that.
