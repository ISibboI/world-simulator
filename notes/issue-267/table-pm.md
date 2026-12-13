# #267: partial melting round (pm, pm2) against k4d and main — tables

Generated with `tools/metric_tests.py` (exact two-sided Mann–Whitney U and Wilcoxon signed-rank paired by seed on per-seed means over 500–1000 Myr, plus Holm's correction over all metrics of one comparison), `tools/volume_tests.py` and `tools/analyse.py`. Runs: 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 100 --cell-dump`, GitHub runners. **pm2 = 6e14d71 (the PR's code)**, pm = 351b524 (before the foundering fix), k4d = 3994c72 (all-at-once rule), main.

Notes on reading: the "hottest part" row is the all-at-once part (layers ≥ 800 °C) for k4d but the part at the largest melt fraction (≥ 950 °C) for pm/pm2, two different quantities. Bottom-layer depletion is `e/(e+φ)` in k4d and `e/(e+φ/0.8)` in pm/pm2 (k4d's 0.297 is ~0.25 on the new scale). 75 km is the thickness cap (`max_crust_thickness`), so > 75/80 km are 0 by construction; > 70 km and > 74 km (at the cap) measure runaway. With 8 seeds the smallest paired Wilcoxon p is 0.0078 (all seeds the same sign).

## Per-seed metrics, reference k4d

| metric (per-seed means 500–1000 Myr) | k4d | pm2 | pm | main |
|---|---|---|---|---|
| log: felsic melt up Gt/yr | 12.68 | 2.084 (MW 0.015, paired 0.0078) | 1.344 (MW 0.0047, paired 0.0078) | – |
| log: felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr | 11.49 | 1.336 (MW 0.0047, paired 0.0078) | 0.6594 (MW 0.0011, paired 0.0078) | – |
| log: eclogite foundering Gt/yr | -2.529 | -1.896 (MW 0.57, paired 0.31) | -1.424 (MW 0.13, paired 0.0078) | -1.357 (MW 0.65, paired 0.11) |
| log: foundering continental Gt/yr | -2.37 | -1.715 (MW 0.51, paired 0.31) | -1.31 (MW 0.33, paired 0.11) | – |
| log: mafic melt Gt/yr | 0.3346 | 0.219 (MW 0.51, paired 0.38) | 0.1475 (MW 0.44, paired 0.2) | – |
| log: land % | 22.61 | 22.67 (MW 0.65, paired 1) | 18.89 (MW 0.038, paired 0.023) | 21.36 (MW 0.57, paired 0.55) |
| log: Moho °C (> 50 km) | 823.6 | 826.4 (MW 0.88, paired 1) | 798.4 (MW 0.88, paired 0.55) | – |
| log: bottom layer depletion (cont.) | 0.2968 | 0.3285 (MW 0.44, paired 0.46) | 0.1359 (MW 0.00062, paired 0.0078) | – |
| log: Moho °C (cont.) | 586.2 | 600 (MW 0.51, paired 0.84) | 573 (MW 0.8, paired 0.95) | – |
| log: sea level m | 765.5 | 784.8 (MW 1, paired 0.84) | 817.1 (MW 0.65, paired 0.55) | 836.4 (MW 0.51, paired 0.46) |
| log: highest land m | 3374 | 3573 (MW 0.72, paired 0.84) | 3231 (MW 1, paired 0.64) | 2903 (MW 0.33, paired 0.15) |
| dump: continental volume at 1000 Myr | 4.628e+05 | 4.711e+05 (MW 0.96, paired 0.74) | 4.681e+05 (MW 0.65, paired 0.74) | 5.047e+05 (MW 0.015, paired 0.016) |
| dump: continental volume (km·cells) | 4.692e+05 | 4.745e+05 (MW 0.8, paired 0.74) | 4.76e+05 (MW 0.38, paired 0.46) | 5.012e+05 (MW 0.007, paired 0.0078) |
| dump: continental cells % | 35.22 | 35.17 (MW 0.8, paired 1) | 37.18 (MW 0.28, paired 0.11) | 36.92 (MW 0.44, paired 0.055) |
| dump: land % | 22.68 | 22.67 (MW 0.65, paired 1) | 18.9 (MW 0.028, paired 0.023) | 21.37 (MW 0.57, paired 0.46) |
| dump: thickest km | 65.76 | 66.04 (MW 1, paired 0.95) | 61.87 (MW 0.083, paired 0.023) | 58.58 (MW 0.003, paired 0.0078) |
| dump: bottom layer felsic (cont., dumps) | 0.2779 | 0.397 (MW 0.007, paired 0.0078) | 0.3559 (MW 0.003, paired 0.0078) | – |
| dump: bottom layer felsic, by its mass (cont., dumps) | 0.2615 | 0.3487 (MW 0.021, paired 0.0078) | 0.3067 (MW 0.021, paired 0.039) | – |
| dump: Moho °C of continental > 50 km (dumps) | 823.6 | 826.5 (MW 0.88, paired 1) | 798.5 (MW 0.88, paired 0.55) | – |
| dump: felsic of continental (true units) | 0.6507 | 0.6452 (MW 0.72, paired 0.38) | 0.63 (MW 0.19, paired 0.2) | 0.6078 (MW 0.00016, paired 0.0078) |
| dump: continental > 50 km % | 0.6463 | 0.5157 (MW 0.96, paired 0.74) | 0.4348 (MW 0.38, paired 0.31) | 0.8193 (MW 0.8, paired 0.46) |
| dump: continental > 60 km % | 0.03362 | 0.02792 (MW 0.96, paired 0.64) | 0.01043 (MW 0.51, paired 0.25) | 0.02757 (MW 0.88, paired 1) |
| dump: > 70 km % | 0.007019 | 0.01038 (MW 0.23, paired 0.31) | 0.0009663 (MW 0.038, paired 0.047) | 0.0002543 (MW 0.015, paired 0.031) |
| dump: > 74 km (at the cap) % | 0.002797 | 0.003815 (MW 0.57, paired 0.46) | 0.0002034 (MW 0.1, paired 0.12) | 0 (MW 0.038, paired 0.062) |
| runtime s | 1212 | 1349 (MW 0.00062, paired 0.0078) | 1375 (MW 0.0047, paired 0.0078) | 1112 (MW 0.038, paired 0.15) |

- k4d vs pm2, Holm-corrected MW over 25 metrics, p < 0.05: runtime s (Holm p 0.016)
- k4d vs pm, Holm-corrected MW over 25 metrics, p < 0.05: log: bottom layer depletion (cont.) (Holm p 0.016); log: felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr (Holm p 0.026)
- k4d vs main, Holm-corrected MW over 15 metrics, p < 0.05: dump: felsic of continental (true units) (Holm p 0.0023); dump: thickest km (Holm p 0.041)

## pm against pm2 (the foundering fix)

| metric (per-seed means 500–1000 Myr) | pm | pm2 |
|---|---|---|
| log: felsic melt up Gt/yr | 1.344 | 2.084 (MW 0.44, paired 0.15) |
| log: felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr | 0.6594 | 1.336 (MW 0.28, paired 0.055) |
| log: eclogite foundering Gt/yr | -1.424 | -1.896 (MW 0.44, paired 0.055) |
| log: foundering continental Gt/yr | -1.31 | -1.715 (MW 0.44, paired 0.11) |
| log: mafic melt Gt/yr | 0.1475 | 0.219 (MW 0.51, paired 0.078) |
| log: land % | 18.89 | 22.67 (MW 0.1, paired 0.078) |
| log: Moho °C (> 50 km) | 798.4 | 826.4 (MW 0.57, paired 0.31) |
| log: bottom layer depletion (cont.) | 0.1359 | 0.3285 (MW 0.00062, paired 0.0078) |
| log: Moho °C (cont.) | 573 | 600 (MW 0.51, paired 0.11) |
| log: sea level m | 817.1 | 784.8 (MW 0.65, paired 0.31) |
| log: highest land m | 3231 | 3573 (MW 0.51, paired 0.15) |
| dump: continental volume at 1000 Myr | 4.681e+05 | 4.711e+05 (MW 0.8, paired 0.46) |
| dump: continental volume (km·cells) | 4.76e+05 | 4.745e+05 (MW 0.88, paired 0.84) |
| dump: continental cells % | 37.18 | 35.17 (MW 0.28, paired 0.11) |
| dump: land % | 18.9 | 22.67 (MW 0.1, paired 0.078) |
| dump: thickest km | 61.87 | 66.04 (MW 0.23, paired 0.039) |
| dump: bottom layer felsic (cont., dumps) | 0.3559 | 0.397 (MW 0.51, paired 0.2) |
| dump: bottom layer felsic, by its mass (cont., dumps) | 0.3067 | 0.3487 (MW 0.72, paired 0.46) |
| dump: Moho °C of continental > 50 km (dumps) | 798.5 | 826.5 (MW 0.57, paired 0.31) |
| dump: felsic of continental (true units) | 0.63 | 0.6452 (MW 0.44, paired 0.25) |
| dump: continental > 50 km % | 0.4348 | 0.5157 (MW 0.33, paired 0.38) |
| dump: continental > 60 km % | 0.01043 | 0.02792 (MW 0.38, paired 0.38) |
| dump: > 70 km % | 0.0009663 | 0.01038 (MW 0.0011, paired 0.016) |
| dump: > 74 km (at the cap) % | 0.0002034 | 0.003815 (MW 0.021, paired 0.047) |
| runtime s | 1375 | 1349 (MW 0.51, paired 0.26) |

- pm vs pm2, Holm-corrected MW over 25 metrics, p < 0.05: log: bottom layer depletion (cont.) (Holm p 0.016); dump: > 70 km % (Holm p 0.026)

## Reference main

| metric (per-seed means 500–1000 Myr) | main | pm2 |
|---|---|---|
| log: eclogite foundering Gt/yr | -1.357 | -1.896 (MW 0.51, paired 0.46) |
| log: land % | 21.36 | 22.67 (MW 0.96, paired 0.74) |
| log: sea level m | 836.4 | 784.8 (MW 0.33, paired 0.11) |
| log: highest land m | 2903 | 3573 (MW 0.1, paired 0.15) |
| dump: continental volume at 1000 Myr | 5.047e+05 | 4.711e+05 (MW 0.028, paired 0.055) |
| dump: continental volume (km·cells) | 5.012e+05 | 4.745e+05 (MW 0.01, paired 0.023) |
| dump: continental cells % | 36.92 | 35.17 (MW 0.19, paired 0.11) |
| dump: land % | 21.37 | 22.67 (MW 0.96, paired 0.74) |
| dump: thickest km | 58.58 | 66.04 (MW 0.021, paired 0.055) |
| dump: felsic of continental (true units) | 0.6078 | 0.6452 (MW 0.00062, paired 0.0078) |
| dump: continental > 50 km % | 0.8193 | 0.5157 (MW 0.51, paired 0.55) |
| dump: continental > 60 km % | 0.02757 | 0.02792 (MW 0.8, paired 0.74) |
| dump: > 70 km % | 0.0002543 | 0.01038 (MW 0.00031, paired 0.0078) |
| dump: > 74 km (at the cap) % | 0 | 0.003815 (MW 0.01, paired 0.031) |
| runtime s | 1112 | 1349 (MW 0.00016, paired 0.0078) |
| log: felsic melt up Gt/yr | – | 2.084 |
| log: felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr | – | 1.336 |
| log: foundering continental Gt/yr | – | -1.715 |
| log: mafic melt Gt/yr | – | 0.219 |
| log: Moho °C (> 50 km) | – | 826.4 |
| log: bottom layer depletion (cont.) | – | 0.3285 |
| log: Moho °C (cont.) | – | 600 |
| dump: bottom layer felsic (cont., dumps) | – | 0.397 |
| dump: bottom layer felsic, by its mass (cont., dumps) | – | 0.3487 |
| dump: Moho °C of continental > 50 km (dumps) | – | 826.5 |

- main vs pm2, Holm-corrected MW over 15 metrics, p < 0.05: runtime s (Holm p 0.0023); dump: > 70 km % (Holm p 0.0044); dump: felsic of continental (true units) (Holm p 0.0081)

## Continental volume

```
k4d: 1000 Myr 4.628e+05 (-11.4%), 500–1000 4.692e+05
pm2: 1000 Myr 4.711e+05 (-9.8%), 500–1000 4.745e+05 | 1000: MW p = 0.959, paired p = 0.742 | 500–1000: MW p = 0.798, paired p = 0.742
pm: 1000 Myr 4.681e+05 (-10.4%), 500–1000 4.76e+05 | 1000: MW p = 0.645, paired p = 0.742 | 500–1000: MW p = 0.382, paired p = 0.461
main: 1000 Myr 5.047e+05 (-3.4%), 500–1000 5.012e+05 | 1000: MW p = 0.015, paired p = 0.016 | 500–1000: MW p = 0.007, paired p = 0.008
```

## Felsic crystalline mass, all crust (change since 0 Myr; main: continental-type share × 0.63, not strictly comparable)

```
k4d -4.33% -6.46% -2.20% (0-500, 0-1000, 500-1000 change of felsic crystalline mass, all crust)
pm2 -3.85% -5.98% -2.22% (0-500, 0-1000, 500-1000 change of felsic crystalline mass, all crust)
pm -4.58% -6.83% -2.35% (0-500, 0-1000, 500-1000 change of felsic crystalline mass, all crust)
main -3.86% -4.97% -1.16% (0-500, 0-1000, 500-1000 change of felsic crystalline mass, all crust)
k4d vs pm2 0-500 MW 0.721 paired 0.945
k4d vs pm2 0-1000 MW 0.959 paired 0.945
k4d vs pm2 500-1000 MW 0.878 paired 0.945
k4d vs pm 0-500 MW 0.442 paired 0.547
k4d vs pm 0-1000 MW 0.798 paired 0.547
k4d vs pm 500-1000 MW 0.721 paired 0.844
k4d vs main 0-500 MW 0.878 paired 0.742
k4d vs main 0-1000 MW 0.505 paired 0.148
k4d vs main 500-1000 MW 0.878 paired 0.312
```

## Hot bottom layers (dumps 500–1000 Myr, middle above 800 °C): depletion D against F(T)

```
pm:  49871 {'D~F': 28354, 'D>F+0.05': 12629, 'D<F-0.05': 8888, 'botf<=0.2': 8654}
pm2: 65419 {'D>F+0.05': 18027, 'D<F-0.05': 9066, 'D~F': 38326, 'botf<=0.2': 6421}
```

## analyse.py (k4d, pm2, pm, main)

| metric | k4d | pm2 | pm | main |
|---|---|---|---|---|
| land % | 22.61 [17.6..26.5] | 22.67 [14.1..26.6] | 18.89 [15.8..26.1] | 21.36 [16.4..28.1] |
| continental % (log) | 33.3 [26.3..37.9] | 33.45 [29.1..37.4] | 33.69 [29..36.4] | 34.92 [33.1..38.5] |
| T °C | 21.56 [19.8..22.8] | 21.27 [19.9..23.2] | 21.63 [20.6..23.1] | 20.87 [19.1..22.7] |
| pCO2 bar | 0.8036 [0.716..0.89] | 0.8142 [0.742..0.879] | 0.7365 [0.649..0.847] | 0.6911 [0.539..0.841] |
| sea level m | 765.5 [452..905] | 784.8 [615..960] | 817.1 [630..919] | 836.4 [719..907] |
| plates | 16.23 [9.67..22.5] | 17.56 [9.5..26.2] | 19.1 [14.7..25.3] | 17.12 [14..23.3] |
| speed cm/yr | 4.358 [3.83..4.95] | 4.273 [3.13..5.18] | 3.948 [3.52..4.28] | 4.162 [3.83..5.12] |
| ocean age Myr | 64.47 [57.5..75.2] | 64.75 [56.5..79.5] | 60.26 [52.6..70.8] | 63.99 [56.1..74.9] |
| highest land m | 3374 [2.15e+03..5.36e+03] | 3573 [2.13e+03..5.3e+03] | 3231 [2.33e+03..4.32e+03] | 2903 [2e+03..3.36e+03] |
| land mean m | 539.4 [170..1.44e+03] | 604.4 [152..1.28e+03] | 457 [199..946] | 499.5 [244..910] |
| arcs Gt/yr | 6.872 [5.59..8.29] | 7.282 [5.75..9.15] | 7.614 [6.41..8.95] | 7.083 [6.11..8.74] |
| collision stacked Gt/yr | 21.28 [3.97..50.5] | 21.53 [4.14..50.3] | 14.25 [4.26..33.5] | 21.99 [4.57..38.7] |
| subducted transitional Gt/yr | -3.127 [-3.86..-2.5] | -3.187 [-4.62..-2.09] | -2.966 [-3.78..-1.89] | -3.19 [-4.62..-2.17] |
| eclogite foundering Gt/yr | -2.529 [-5.16..-0.783] | -1.896 [-4.05..-0.435] | -1.424 [-3.18..-0.707] | -1.357 [-2.01..-0.922] |
| additions lost Gt/yr | -0.01583 [-0.0283..-0.00667] | -0.01792 [-0.03..-0.00333] | -0.02 [-0.045..-0.00833] | -0.03729 [-0.0733..-0.015] |
| foundering continental Gt/yr | -2.37 [-5.08..-0.585] | -1.715 [-3.72..-0.355] | -1.31 [-3.12..-0.57] | – |
| arc cumulates (implied) Gt/yr | 8.072 [7.15..9.75] | 8.126 [7.05..9.04] | 8.156 [7.18..8.62] | – |
| felsic of continental (log) | 0.6506 [0.615..0.709] | 0.6452 [0.611..0.68] | 0.63 [0.613..0.678] | – |
| felsic of transitional (log) | 0.2208 [0.178..0.253] | 0.207 [0.148..0.322] | 0.2825 [0.185..0.387] | – |
| buoyant (is_continental) crust mass Gt | 1.505e+10 [1.33e+10..1.67e+10] | 1.529e+10 [1.47e+10..1.62e+10] | 1.496e+10 [1.35e+10..1.59e+10] | 1.617e+10 [1.54e+10..1.67e+10] |
| transitional crust mass Gt | 1.235e+09 [9.05e+08..1.49e+09] | 1.253e+09 [8.71e+08..1.66e+09] | 1.592e+09 [8.32e+08..2.61e+09] | 1.25e+09 [9.04e+08..1.57e+09] |
| crust lighter than 2850 kg/m³ Gt (log "felsic") | 1.564e+10 [1.38e+10..1.72e+10] | 1.582e+10 [1.48e+10..1.76e+10] | 1.599e+10 [1.4e+10..1.67e+10] | 1.684e+10 [1.65e+10..1.73e+10] |
| carbon closure mol | 1.176e+08 [7.6e+07..1.71e+08] | 1.212e+08 [7.78e+07..1.92e+08] | 1.27e+08 [5.2e+07..1.73e+08] | 1.251e+08 [6.04e+07..1.68e+08] |
| top layer felsic (cont.) | 0.8678 [0.835..0.895] | 0.8231 [0.794..0.866] | 0.8243 [0.792..0.866] | – |
| top layer share (cont.) | 0.541 [0.475..0.593] | 0.4783 [0.433..0.512] | 0.4927 [0.453..0.52] | – |
| bottom layer felsic (cont.) | 0.2615 [0.216..0.299] | 0.3487 [0.257..0.475] | 0.3066 [0.257..0.356] | – |
| bottom layer depletion (cont.) | 0.2968 [0.149..0.444] | 0.3285 [0.172..0.44] | 0.1359 [0.0943..0.22] | – |
| felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr | 11.49 [1.44..34.9] | 1.336 [0.0617..4.03] | 0.6594 [0.095..2.03] | – |
| Moho °C (cont.) | 586.2 [523..734] | 600 [540..723] | 573 [538..634] | – |
| Moho °C (> 50 km) | 823.6 [616..1.03e+03] | 826.4 [721..977] | 798.4 [691..958] | – |
| felsic melt up Gt/yr | 12.68 [1.73..37.3] | 2.084 [0.232..5.57] | 1.344 [0.417..3.77] | – |
| mafic melt Gt/yr | 0.3346 [0.02..0.902] | 0.219 [0.0217..0.622] | 0.1475 [0.0233..0.535] | – |
| foundered by column thickness <40/40-45/45-50/50-55/55-65/>65 km Gt/yr | 0.01/0.15/0.68/0.91/0.69/0.09 | 0.01/0.18/0.57/0.61/0.44/0.09 | 0.01/0.12/0.40/0.49/0.35/0.06 | – |
| runtime s | 1212 [1.05e+03..1.31e+03] | 1349 [1.29e+03..1.41e+03] | 1375 [1.27e+03..1.52e+03] | 1112 [1.06e+03..1.19e+03] |
| cap: additions over the cap per run (sum over seeds) | 374 (46.75 [22..92]) | 391 (48.88 [14..101]) | 308 (38.5 [20..54]) | 0 (–) |
| additions without receiving crust per run (sum) | 8077 | 8903 | 9075 | 0 |
| snapshots with a ledger residual ≥ 0.005 Gt/yr | 0 | 0 | 0 | 0 |
| felsic of continental (true units) (dumps 500–1000) | 0.6507 [0.608..0.741] | 0.6452 [0.601..0.687] | 0.63 [0.604..0.693] | 0.6078 [0.598..0.616] |
| continental cells % (dumps 500–1000) | 35.22 [24.5..40.9] | 35.17 [28.2..43.9] | 37.18 [30.5..42] | 36.92 [32.6..42.4] |
| continental volume (km·cells) (dumps 500–1000) | 4.692e+05 [3.8e+05..5.23e+05] | 4.745e+05 [4.32e+05..5.3e+05] | 4.76e+05 [4.18e+05..5.08e+05] | 5.012e+05 [4.84e+05..5.28e+05] |
| > 40 km mafic % (dumps 500–1000) | 0.04298 [0..0.134] | 0.07787 [0..0.342] | 0.04496 [0..0.154] | 0.01648 [0..0.0903] |
| continental > 50 km % (dumps 500–1000) | 0.6463 [0..3.99] | 0.5157 [0..4.95] | 0.4348 [0..5.4] | 0.8193 [0..5.58] |
| continental > 60 km % (dumps 500–1000) | 0.03362 [0..0.527] | 0.02792 [0..0.488] | 0.01043 [0..0.105] | 0.02757 [0..0.432] |
| > 70 km % (dumps 500–1000) | 0.007019 [0..0.0684] | 0.01038 [0..0.0879] | 0.0009663 [0..0.0122] | 0.0002543 [0..0.0122] |
| > 74 km (at the cap) % (dumps 500–1000) | 0.002797 [0..0.0366] | 0.003815 [0..0.0708] | 0.0002034 [0..0.00977] | 0 [0..0] |
| > 75 km % (dumps 500–1000) | 0 [0..0] | 5.086e-05 [0..0.00244] | 0 [0..0] | 0 [0..0] |
| > 80 km % (dumps 500–1000) | 0 [0..0] | 5.086e-05 [0..0.00244] | 0 [0..0] | 0 [0..0] |
| thickest km (dumps 500–1000) | 65.76 [48.4..75] | 66.04 [48.8..140] | 61.87 [47.8..74.8] | 58.58 [48.8..73.2] |
| land % (dumps 500–1000) | 22.68 [7.81..29.7] | 22.67 [8.01..29.1] | 18.9 [8.78..29.5] | 21.37 [9.54..29.9] |
| top layer felsic (cont., dumps) (dumps 500–1000) | 0.8678 [0.828..0.904] | 0.8232 [0.75..0.871] | 0.8243 [0.78..0.878] | – |
| bottom layer felsic (cont., dumps) (dumps 500–1000) | 0.2779 [0.206..0.364] | 0.397 [0.238..0.545] | 0.3559 [0.253..0.483] | – |
| bottom layer felsic, by its mass (cont., dumps) (dumps 500–1000) | 0.2615 [0.211..0.349] | 0.3487 [0.241..0.563] | 0.3067 [0.221..0.384] | – |
| bottom layer share (cont., dumps) (dumps 500–1000) | 0.1943 [0.111..0.239] | 0.1914 [0.12..0.234] | 0.197 [0.144..0.259] | – |
| bottom layer depletion (cont., dumps) (dumps 500–1000) | 0.2967 [0.101..0.689] | 0.3285 [0.116..0.444] | 0.1359 [0.0483..0.302] | – |
| Moho °C of continental > 50 km (dumps) (dumps 500–1000) | nan [527..1.2e+03] | nan [524..1.19e+03] | nan [523..1.11e+03] | – |
| transitional >15 km: median felsic (true) (dumps 500–1000) | 0.07621 [0..0.248] | 0.07525 [0..0.277] | 0.1406 [0..0.263] | 0.1049 [0..0.254] |
| land p50 m (pooled 500–1000) | 180 | 228 | 150 | 199 |
| land p90 m (pooled 500–1000) | 1716 | 2128 | 1523 | 1691 |
| land p99 m (pooled 500–1000) | 4227 | 3593 | 3571 | 2987 |


felsic of continental (true units) by time (mean over seeds)
| t | k4d | pm2 | pm | main |
|---|---|---|---|---|
| 0 | 0.63 | 0.63 | 0.63 | 0.63 |
| 100 | 0.6288 | 0.6288 | 0.6286 | 0.6264 |
| 200 | 0.631 | 0.63 | 0.6306 | 0.623 |
| 300 | 0.638 | 0.6381 | 0.6386 | 0.6198 |
| 400 | 0.6425 | 0.6428 | 0.639 | 0.6162 |
| 500 | 0.6425 | 0.6468 | 0.6349 | 0.6126 |
| 600 | 0.6467 | 0.6482 | 0.6319 | 0.6097 |
| 700 | 0.6501 | 0.6463 | 0.6288 | 0.609 |
| 800 | 0.6537 | 0.645 | 0.6274 | 0.6074 |
| 900 | 0.6565 | 0.6447 | 0.6282 | 0.6051 |
| 1000 | 0.6545 | 0.6403 | 0.6288 | 0.603 |

continental volume (km·cells) by time (mean over seeds)
| t | k4d | pm2 | pm | main |
|---|---|---|---|---|
| 0 | 5.224e+05 | 5.224e+05 | 5.224e+05 | 5.224e+05 |
| 100 | 5.127e+05 | 5.131e+05 | 5.136e+05 | 5.156e+05 |
| 200 | 5.04e+05 | 5.028e+05 | 5.022e+05 | 5.114e+05 |
| 300 | 4.938e+05 | 4.911e+05 | 4.899e+05 | 5.07e+05 |
| 400 | 4.865e+05 | 4.858e+05 | 4.838e+05 | 5.046e+05 |
| 500 | 4.795e+05 | 4.792e+05 | 4.844e+05 | 5.043e+05 |
| 600 | 4.734e+05 | 4.766e+05 | 4.806e+05 | 5.037e+05 |
| 700 | 4.691e+05 | 4.741e+05 | 4.772e+05 | 4.987e+05 |
| 800 | 4.666e+05 | 4.75e+05 | 4.743e+05 | 4.984e+05 |
| 900 | 4.64e+05 | 4.713e+05 | 4.712e+05 | 4.976e+05 |
| 1000 | 4.628e+05 | 4.711e+05 | 4.681e+05 | 5.047e+05 |

continental > 50 km % by time (mean over seeds)
| t | k4d | pm2 | pm | main |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 |
| 100 | 0.321 | 0.2951 | 0.3461 | 0.4938 |
| 200 | 0.5658 | 0.6424 | 0.6869 | 1.176 |
| 300 | 0.83 | 1.166 | 1.144 | 1.842 |
| 400 | 0.5584 | 0.9939 | 0.4681 | 0.809 |
| 500 | 0.6222 | 0.6653 | 0.1614 | 0.4077 |
| 600 | 0.9008 | 0.9689 | 0.0766 | 0.9793 |
| 700 | 0.7431 | 0.5511 | 0.2325 | 1.607 |
| 800 | 0.7071 | 0.3537 | 0.2826 | 0.9478 |
| 900 | 0.6418 | 0.361 | 0.9838 | 0.3918 |
| 1000 | 0.263 | 0.1941 | 0.8715 | 0.5819 |

> 75 km % by time (mean over seeds)
| t | k4d | pm2 | pm | main |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 |
| 100 | 0 | 0 | 0 | 0 |
| 200 | 0 | 0 | 0 | 0 |
| 300 | 0 | 0.0003052 | 0 | 0 |
| 400 | 0 | 0 | 0 | 0 |
| 500 | 0 | 0 | 0 | 0 |
| 600 | 0 | 0 | 0 | 0 |
| 700 | 0 | 0 | 0 | 0 |
| 800 | 0 | 0.0003052 | 0 | 0 |
| 900 | 0 | 0 | 0 | 0 |
| 1000 | 0 | 0 | 0 | 0 |

thickest km by time (mean over seeds)
| t | k4d | pm2 | pm | main |
|---|---|---|---|---|
| 0 | 35.5 | 35.5 | 35.5 | 35.5 |
| 100 | 65.2 | 60.41 | 64.06 | 60.47 |
| 200 | 62.77 | 61.37 | 63.63 | 63.75 |
| 300 | 65.08 | 65.67 | 68.04 | 65.03 |
| 400 | 66.93 | 64.59 | 63.31 | 57.88 |
| 500 | 68.68 | 66.29 | 66.49 | 59.82 |
| 600 | 65.01 | 64.24 | 64.31 | 59.19 |
| 700 | 65.5 | 64.05 | 59.84 | 59.28 |
| 800 | 69.71 | 70.33 | 61.12 | 60.55 |
| 900 | 64.18 | 64.55 | 61.21 | 54.82 |
| 1000 | 61.47 | 66.8 | 58.28 | 57.81 |

top layer felsic (cont., dumps) by time (mean over seeds)
| t | k4d | pm2 | pm | main |
|---|---|---|---|---|
| 0 | 0.9049 | 0.9049 | 0.9049 | – |
| 100 | 0.894 | 0.8911 | 0.8906 | – |
| 200 | 0.8838 | 0.8743 | 0.8726 | – |
| 300 | 0.8803 | 0.8602 | 0.8603 | – |
| 400 | 0.8769 | 0.8469 | 0.8502 | – |
| 500 | 0.8708 | 0.836 | 0.8388 | – |
| 600 | 0.8674 | 0.8298 | 0.8304 | – |
| 700 | 0.8681 | 0.8244 | 0.8211 | – |
| 800 | 0.8681 | 0.8214 | 0.8188 | – |
| 900 | 0.8686 | 0.8175 | 0.8176 | – |
| 1000 | 0.8639 | 0.8101 | 0.8193 | – |

bottom layer felsic (cont., dumps) by time (mean over seeds)
| t | k4d | pm2 | pm | main |
|---|---|---|---|---|
| 0 | 0.2 | 0.2 | 0.2 | – |
| 100 | 0.2101 | 0.2178 | 0.2164 | – |
| 200 | 0.2285 | 0.2494 | 0.2501 | – |
| 300 | 0.2454 | 0.292 | 0.295 | – |
| 400 | 0.253 | 0.333 | 0.3186 | – |
| 500 | 0.2654 | 0.3667 | 0.3319 | – |
| 600 | 0.2764 | 0.393 | 0.3472 | – |
| 700 | 0.2795 | 0.4031 | 0.3596 | – |
| 800 | 0.2834 | 0.4049 | 0.3627 | – |
| 900 | 0.2815 | 0.4077 | 0.3711 | – |
| 1000 | 0.2811 | 0.4064 | 0.3628 | – |

Mann-Whitney U (two-sided) on per-seed means, first run vs each other run
- continental volume (km·cells): k4d 4.692e+05 vs pm2 4.745e+05: U = 29, p = 0.7527
- continental volume (km·cells): k4d 4.692e+05 vs pm 4.76e+05: U = 23, p = 0.3446
- continental volume (km·cells): k4d 4.692e+05 vs main 5.012e+05: U = 7, p = 0.0087
- felsic of continental (true units): k4d 0.6507 vs pm2 0.6452: U = 36, p = 0.6744
- felsic of continental (true units): k4d 0.6507 vs pm 0.63: U = 45, p = 0.1722
- felsic of continental (true units): k4d 0.6507 vs main 0.6078: U = 64, p = 0.0008
- continental > 50 km %: k4d 0.6463 vs pm2 0.5157: U = 31, p = 0.9164
- continental > 50 km %: k4d 0.6463 vs pm 0.4348: U = 41, p = 0.3446
- continental > 50 km %: k4d 0.6463 vs main 0.8193: U = 29, p = 0.7527
- thickest km: k4d 65.76 vs pm2 66.04: U = 32, p = 1.0000
- thickest km: k4d 65.76 vs pm 61.87: U = 49, p = 0.0742
- thickest km: k4d 65.76 vs main 58.58: U = 59, p = 0.0046
- eclogite foundering Gt/yr: k4d -2.529 vs pm2 -1.896: U = 26, p = 0.5286
- eclogite foundering Gt/yr: k4d -2.529 vs pm -1.424: U = 17, p = 0.1152
- eclogite foundering Gt/yr: k4d -2.529 vs main -1.357: U = 27, p = 0.5995
- sea level m: k4d 765.5 vs pm2 784.8: U = 32, p = 1.0000
- sea level m: k4d 765.5 vs pm 817.1: U = 27, p = 0.5995
- sea level m: k4d 765.5 vs main 836.4: U = 25, p = 0.4622
- land %: k4d 22.61 vs pm2 22.67: U = 27, p = 0.5995
- land %: k4d 22.61 vs pm 18.89: U = 52, p = 0.0357
- land %: k4d 22.61 vs main 21.36: U = 38, p = 0.5286
- highest land m: k4d 3374 vs pm2 3573: U = 28, p = 0.6744
- highest land m: k4d 3374 vs pm 3231: U = 32, p = 1.0000
- highest land m: k4d 3374 vs main 2903: U = 42, p = 0.2936
