# #229 results: plume-tail CO₂ from the tail magma

Commit 4849d31 (branch `agent/issue-229`), barren default, 6 subdivisions, seeds 0–7 × 1000 Myr,
`--duration 1000 --snapshot-interval 100 --cell-dump`.

- **main / off**: the registered baseline `~/baselines/runs/f457382-main-8x1000` (#298, same args).
  `--set carbon.tail_magma_carbon=0` on this branch reproduces main's state hash at 100 Myr
  (seed 0: `cd098c62acf72817`), so the baseline is the off arm.
- **on** (default): `tail_carbon` = 0.5 wt% CO₂ = 0.114 mol/kg of tail crust; 8 runs (GitHub).

Runs used: 8 (plus one local 100-Myr hash check).

## Means over steps per window, then mean ± sd over 8 seeds

Units: pCO₂ bar; sources Tmol/yr; T global mean °C; redgas = forcing of the reduced gases (W/m²);
aerosol = volcanic aerosol source (× Earth); tails = tail magmatism km³/yr (snapshots);
volc_o2 = volcanic O₂-sink capacity Tmol/yr (snapshots, #223's reductants).
`notes/issue-229/analyze.py main=<baseline dir> on=<runs dir>` makes these tables.

### 0–100 Myr

| quantity | main (n=8) | on (n=8) |
|---|---|---|
| pco2 | 3.88 ± 0.22 | 3.63 ± 0.21 |
| src | 12 ± 1.2 | 11 ± 1.4 |
| plumes | 1.04 ± 0.38 | 0.188 ± 0.1 |
| arcs | 6.38 ± 0.72 | 6.31 ± 0.84 |
| ridges | 4.57 ± 0.48 | 4.47 ± 0.58 |
| T | 29.9 ± 0.74 | 30 ± 0.81 |
| redgas | -0.445 ± 0.035 | -0.442 ± 0.041 |
| aerosol | 1.08 ± 0.23 | 0.625 ± 0.088 |
| tails (snapshots) | 0.321 ± 0.13 | 0.304 ± 0.14 |
| volc_o2 (snapshots) | 0.19 ± 0.026 | 0.118 ± 0.012 |

### 100–500 Myr

| quantity | main (n=8) | on (n=8) |
|---|---|---|
| pco2 | 1.28 ± 0.17 | 1.04 ± 0.16 |
| src | 13.3 ± 1.1 | 12 ± 1.3 |
| plumes | 1.01 ± 0.14 | 0.219 ± 0.068 |
| arcs | 7.16 ± 0.7 | 6.67 ± 0.9 |
| ridges | 4.84 ± 0.4 | 4.81 ± 0.49 |
| T | 23.3 ± 1.2 | 22.3 ± 1.5 |
| redgas | -0.341 ± 0.058 | -0.316 ± 0.057 |
| aerosol | 1.2 ± 0.078 | 0.796 ± 0.064 |
| tails (snapshots) | 0.323 ± 0.1 | 0.349 ± 0.11 |
| volc_o2 (snapshots) | 0.209 ± 0.024 | 0.131 ± 0.014 |

### 500–1000 Myr

| quantity | main (n=8) | on (n=8) |
|---|---|---|
| pco2 | 0.852 ± 0.12 | 0.689 ± 0.064 |
| src | 12.8 ± 1.5 | 12 ± 1 |
| plumes | 0.994 ± 0.24 | 0.24 ± 0.033 |
| arcs | 6.32 ± 0.65 | 6.03 ± 0.57 |
| ridges | 4.82 ± 0.42 | 5.06 ± 0.27 |
| T | 23.6 ± 0.79 | 21.7 ± 0.78 |
| redgas | -0.299 ± 0.037 | -0.285 ± 0.042 |
| aerosol | 1.19 ± 0.15 | 0.842 ± 0.049 |
| tails (snapshots) | 0.312 ± 0.093 | 0.387 ± 0.08 |
| volc_o2 (snapshots) | 0.211 ± 0.05 | 0.136 ± 0.0084 |

Per seed, 500–1000 Myr (pCO₂ bar, plumes Tmol/yr, T °C):

    main [(0.787, 0.88, 23.01), (0.944, 1.146, 24.87), (0.749, 0.933, 23.12), (0.994, 1.293, 23.14), (0.724, 0.761, 23.09), (0.791, 1.042, 22.87), (1.043, 1.272, 24.09), (0.783, 0.624, 24.56)]
    on   [(0.689, 0.254, 21.61), (0.783, 0.31, 21.17), (0.639, 0.198, 21.93), (0.754, 0.235, 23.06), (0.714, 0.225, 20.61), (0.592, 0.225, 22.09), (0.701, 0.247, 22.25), (0.637, 0.225, 21.01)]

The runs diverge chaotically after the first steps, so the arms are compared as distributions.

## Findings

- **Plume source**: 1.0 → 0.19–0.24 Tmol/yr (−0.75 to −0.85). Of the late 0.24, ~0.13 Tmol/yr
  are the tails (0.39 km³/yr × 2950 kg/m³ × 0.114 mol/kg) and the rest the LIPs (unchanged;
  an approximate split inferred from the logged tail magma, as the log shows only the sum, and
  the LIPs are pulses). With
  the literature range 0.3–1 wt% the tails would give 0.08–0.26 Tmol/yr (linear; not run). The
  plume source now follows the tail magma; its seed scatter falls from ±0.24 to ±0.03 late.
- **Total degassing**: −0.8 to −1.3 Tmol/yr (−6 to −10 %; the arcs fall a little too, as less
  carbon cycles through the altered sea floor).
- **pCO₂** −6 % in the first 100 Myr, −19 % at 100–500 Myr and −19 % at 500–1000 Myr
  (0.85 ± 0.12 → 0.69 ± 0.06 bar; Welch t ≈ 3.4). **Global mean temperature** −1.9 K late
  (23.6 ± 0.8 → 21.7 ± 0.8 °C; t ≈ 4.8); at 100–500 Myr −1.0 K is not significant (t ≈ 1.5;
  pCO₂ there t ≈ 2.9). Conclusive late at 8 seeds; no further seeds run.
- **φ** stays 1: since #232 nothing calibrates it; the CO₂ re-balances instead (the issue's
  "φ re-calibrates" no longer applies).
- **#223's volcanic gases** scale with the arc + plume mantle CO₂: the volcanic O₂-sink capacity
  falls ~35 % (0.21 → 0.13–0.14 Tmol/yr); the reduced gases' forcing barely changes
  (−0.30 → −0.29 W/m²). **#204's volcanic aerosol source** falls ~30 % (1.19 → 0.84 × Earth) for
  the same reason. Both are side effects of scaling H₂, S and aerosol per mol of mantle CO₂: the
  plume share of H₂/S/aerosol falls with the CO₂ per kg of magma, although S and H₂ per kg of
  basalt do not follow its CO₂ enrichment. Main's ~3.5 wt% CO₂ in the tail magma inflated the
  plume share of H₂, S and aerosol too, so these drops largely remove a main artifact. Not changed
  here; a possible follow-up is to scale them
  per kg of magma.
- **Tail magma cap**: over all 16 runs the emplaced tail mass is 98 % of the nominal tail volume
  (the 2 % include the rounding of the logged numbers), so booking the emplaced mass loses next to
  nothing.
- **Earth comparison** (plausibility, not a target): hotspot CO₂ estimates are ~0.3–3 Tmol/yr
  (Marty & Tolstikhin 1998). The model's ~0.13 Tmol/yr of tail CO₂ is low because its tail
  magmatism (0.3–0.4 km³/yr) is at the low end of Earth's intraplate magmatism, not because of
  the CO₂ content. Not tuned.
- The mantle temperature does not enter the plume flux; the tail magma (and now its CO₂) depends
  on it only through the lid factor. Any future dependence of the tail magma carries over.
