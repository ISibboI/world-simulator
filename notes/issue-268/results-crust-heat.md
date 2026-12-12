# #268 (part): crust heat production by composition and epoch — results

Plan: [plan-crust-heat.md](plan-crust-heat.md), review: [review-plan.md](review-plan.md),
evaluation: [evaluation-crust-heat.md](evaluation-crust-heat.md), tables:
[table-crust-heat.md](table-crust-heat.md), tools: [tools/](tools/).

## 1. What changed

- Felsic crust produces today's 1.31 µW/m³ × **enrichment E** × **its own isotope decay**:
  E = 0.465 up to 2.8 Ga (Reimink & Smye 2024: Archean felsic rocks, median 1.28 µW/m³ at
  2.8 Ga), rising linearly to 1 at 2.0 Ga (Hasterok et al. 2019); decay with bulk continental
  crust's Th/U 4.3, K/U 11 600 (Huang et al. 2013): 3.54× at 4.0 Ga (the bulk silicate Earth's
  3.70). At 4.0 Ga: 2.16 µW/m³ instead of #269's 4.84.
- What the felsic crust does not hold stays in the mantle and heats it (10.2 TW at the start,
  6.4 TW at 1000 Myr). Planet inventory per isotope = the model with today's crust.
- Mafic crust unchanged (0.2 µW/m³ × the bulk silicate Earth's factor). Depth distribution
  unchanged (#263's exponential profile in the felsic part); restite vs fertile is #278's
  (conserving HPE when melt moves needs per-layer state).
- `thermal.crust_heat_composition=0` restores main bit for bit (state hashes checked);
  `thermal.archean_felsic_enrichment`, `thermal.crust_deficit_to_mantle` for sensitivity and
  ablation. A new log line: felsic/mafic factors, withheld TW, continental and other surface
  heat flow. No new state, no codec change (main's v23).

## 2. Runs

8 seeds × 1000 Myr, barren default, `--duration 1000 --snapshot-interval 100 --cell-dump`
(GitHub runners): **ref** = main 6c7b55b, **ch** = this branch 902c56d, **ch-nm** = ch without
the withheld heat in the mantle, **ch-e60** = ch with E = 0.6 (upper end of the anchor's
uncertainty, review §1). Early phase: 8 seeds × 300 Myr, snapshots and dumps every 25 Myr
(ref-early, ch-early). Per-seed means over 500–1000 Myr, exact Mann–Whitney U and Wilcoxon
paired by seed, Holm over 39 metrics per comparison.

## 3. Key numbers (500–1000 Myr; * = survives Holm)

| | ref (main) | **ch** | ch-nm | ch-e60 |
|---|---|---|---|---|
| Moho of continental crust, °C (log) | 909 | **785*** | 775* | 806 |
| … dumps (all continental cells) | 860 | **758*** | 738* | 766 |
| Moho of crust > 50 km, °C | 1176 | **1032** (MW 0.028) | 1057 | 1055 |
| T_p, °C | 1517 | **1556*** | 1519 | 1549* |
| crust / mantle radiogenic heat, TW | 18.6 / 29.1 | **11.5 / 35.5*** | 11.0 / 29.1 | 13.1 / 34.0 |
| withheld in the mantle, TW | – | 7.0 | 0 | 5.3 |
| Urey ratio | 0.60 | **0.73*** | 0.61 | 0.70* |
| surface heat flow, mW/m² | 132 | **119*** | 116* | 121* |
| … continental / other cells, mW/m² | 120 / 139 | **81* / 140** | 80* / 136 | 90* / 139 |
| felsic melt moved up, Gt/yr | 4.01 | 2.93 (n.s.) | 3.39 | 2.66 |
| … from restite | 0.71 | 0.51 | 0.58 | 0.51 |
| tonalite from foundering eclogite, Gt/yr | 0.77 | 0.59 | 0.55 | 0.67 |
| eclogite foundering (continental), Gt/yr | 3.41 (2.42) | 3.92 (2.83) | 3.53 (2.61) | 3.75 (2.71) |
| continental volume at 1000 Myr vs start | +0.7% | +1.2% | −0.8% | −0.3% |
| felsic fraction of continental crust | 0.590 | 0.586 | 0.596 | 0.596 |
| restite in continental crust | 0.31 | 0.27 | 0.27 | 0.26 |
| bottom layer felsic / restite / fertile (by mass) | 0.41 / 0.39 / 0.026 | 0.38 / 0.34 / 0.043 (MW 0.015) | 0.38 / 0.33 / 0.046 | 0.38 / 0.34 / 0.037 |
| continental > 50 / > 60 km, % of cells | 0.81 / 0.014 | 0.55 / 0.010 | 0.52 / 0.014 | 0.65 / 0.012 |
| thickest column, km | 66.4 | 64.5 | 66.5 | 64.6 |
| sea level (dry offset), m | 1247 | **1398*** | 1252 | 1341 |
| land % | 19.4 | 20.2 | 20.0 | 19.6 |
| carbon closure (largest per seed, mean), mol | 2.1e8 | 2.0e8 | 2.1e8 | 1.9e8 |
| snapshots with a crust-ledger residual | 0 | 0 | 0 | 0 |
| runtime (GitHub), s | 1696 | 1834 | 1764 | 1729 |

**Early phase (0–300 Myr), ch (ref):**

| t, Myr | 25 | 100 | 200 | 300 |
|---|---|---|---|---|
| T_p, °C | 1552 (1551) | 1556 (1550) | 1559 (1547) | 1561 (1542) |
| withheld, TW | 10.1 | 9.5 | 8.9 | 8.5 |
| Moho of continental crust, °C | 727 (873) | 822 (971) | 813 (955) | 863 (988) |
| Moho of crust > 50 km, °C | 877 (1031) | 1070 (1222) | 1057 (1257) | 1186 (1284) |
| continental heat flow, mW/m² | 97 (149) | 94 (147) | 93 (142) | 91 (141) |
| felsic melt moved up, Gt/yr | 0.4 (2.2) | 4.4 (4.5) | 4.9 (6.4) | 9.2 (9.9) |
| tonalite from foundering, Gt/yr | 0.09 (0.17) | 0.68 (0.69) | 1.0 (1.6) | 1.7 (2.7) |
| eclogite foundering, Gt/yr | 0.7 (0.9) | 2.9 (1.7) | 5.0 (4.2) | 6.0 (5.8) |
| continental volume vs t = 0 | −0.1% (−0.1) | −1.5% (−1.3) | −1.5% (−0.9) | −1.4% (−0.6) |
| restite in continental crust | 0.078 (0.082) | 0.099 (0.100) | 0.130 (0.133) | 0.180 (0.183) |

## 4. Findings

- **The crust's heat budget at 4.0 Ga is ~45% of #269's, and the continental Moho ~120–150 K
  cooler** (873 → 727 °C at 25 Myr; 909 → 785 °C over 500–1000 Myr). Continental surface heat
  flow 91–97 mW/m² early (main 145–149), 81 over 500–1000 Myr.
- **The heat the crust does not have keeps the mantle warm**: T_p stays at 1550–1562 °C for the
  whole 1000 Myr (main cools to 1502 °C), +39 K over 500–1000 Myr, Urey ratio 0.73. Inside the
  Archean range (Herzberg et al. 2010: 1500–1600 °C) and close to #269's own reference history
  (peak ~1590 °C at ~3.3 Ga). The ablation ch-nm (deficit dropped) has main's T_p and a Moho
  only 10 K cooler than ch: the crust's cooling is the crust's own; the mantle effect shows in
  the sea level (+150 m, follows T_p through the ridge crust) and nowhere else significant.
- **The melt pulse is not driven by the crustal heat production.** Felsic melt is 2.9 against
  4.0 Gt/yr (n.s.); the 300–400 Myr peak is 8–9 Gt/yr in both. The melt comes from thick
  columns (still > 1000 °C at the Moho) and from normal columns whose Moho climbs to the 800 °C
  solidus as they thicken and lag-warm (ch: 727 → 888 °C over 0–400 Myr). The lower crust still
  sits around its solidus for ~500 Myr. Vanderhaeghe et al. (2019) argue Archean crust did
  exactly that (Moho ~900 °C at 3.5 Ga, partly molten for ~1 Gyr), with 2.04 µW/m³ at 3.5 Ga,
  close to this PR's 2.16 at 4.0 Ga.
- **Nothing else changes significantly**: foundering, tonalite from foundering, continental
  volume, felsic fraction, restite, thickness distribution, land. Bit-for-bit with the switch
  off; ledger and carbon closure as in main.
- **Sensitivity:** E = 0.6 gives a Moho 20 K warmer than E = 0.465 and the same picture.

## 5. Caveats

- E is anchored to a median of outcrop samples (Reimink & Smye); the mean and the model's
  crust-average felsic definition move it within ~0.45–0.6 (review §1). The run with 0.6 shows
  the result does not hinge on it.
- One E for all felsic crust of an epoch: exact for the first 1.2 Gyr (all of it is Archean);
  from 2.8 Ga on old and new felsic crust enrich together. #278's per-layer state can carry E.
- Restite has the same heat production per felsic mass as fertile crust (its depletion moves the
  HPE up with the melt: #278).
- Mafic crust unchanged; the dilution of HPE in thick hot-mantle ridge crust is not modelled.
- Grid: Moho values are cell means of ~110 km columns; > 50 km crust is < 1% of the cells.
