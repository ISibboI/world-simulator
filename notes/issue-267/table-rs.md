# #267: restite round (rs) against pm2, k4d and main — tables

Generated with `tools/metric_tests.py pm2 rs k4d main` (exact two-sided Mann–Whitney U and Wilcoxon signed-rank paired by seed on per-seed means over 500–1000 Myr, Holm over the metrics of one comparison), `tools/volume_tests.py`, `tools/analyse.py` and `tools/restite_extra.py`. Runs: 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 100 --cell-dump`, GitHub runners. **rs = bce6bd6 (restite, onset 10%)**, pm2 = 6e14d71, k4d = 3994c72, main.

Reading notes: rs's bottom-layer "depletion" is the degree of all its restite, including the start granulite at 0.5 by construction; pm2's and k4d's are other definitions (not comparable). The silica index counts fertile felsic at 1, mafic at 0 and restite at its mass-balance silica for its degree (source 66.6 wt% SiO₂, melt 72.5): the start granulite, which already stands for 0.2 on the silica scale, reads lower in it (0.63 of its felsic part), so the index is a lower bound and the bottom layer's felsic fraction an upper bound.

## Per-seed metrics, reference pm2

| metric (per-seed means 500–1000 Myr) | pm2 | rs | k4d | main |
|---|---|---|---|---|
| log: felsic melt up Gt/yr | 2.084 | 2.075 (MW 0.65, paired 0.84) | 12.68 (MW 0.015, paired 0.0078) | – |
| log: felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr | 1.336 | 1.11 (MW 0.72, paired 1) | 11.49 (MW 0.0047, paired 0.0078) | – |
| log: eclogite foundering Gt/yr | -1.896 | -1.79 (MW 0.88, paired 0.84) | -2.529 (MW 0.57, paired 0.31) | -1.357 (MW 0.51, paired 0.46) |
| log: foundering continental Gt/yr | -1.715 | -1.699 (MW 1, paired 0.84) | -2.37 (MW 0.51, paired 0.31) | – |
| log: mafic melt Gt/yr | 0.219 | 0.1908 (MW 0.8, paired 0.95) | 0.3346 (MW 0.51, paired 0.38) | – |
| log: land % | 22.67 | 21.76 (MW 0.88, paired 0.55) | 22.61 (MW 0.65, paired 1) | 21.36 (MW 0.96, paired 0.74) |
| log: Moho °C (> 50 km) | 826.4 | 810.7 (MW 0.96, paired 0.84) | 823.6 (MW 0.88, paired 1) | – |
| log: bottom layer depletion (cont.) | 0.3285 | 0.4719 (MW 0.00016, paired 0.0078) | 0.2968 (MW 0.44, paired 0.46) | – |
| log: Moho °C (cont.) | 600 | 585.9 (MW 0.96, paired 0.74) | 586.2 (MW 0.51, paired 0.84) | – |
| log: sea level m | 784.8 | 786.5 (MW 0.96, paired 1) | 765.5 (MW 1, paired 0.84) | 836.4 (MW 0.33, paired 0.11) |
| log: highest land m | 3573 | 3437 (MW 0.8, paired 0.46) | 3374 (MW 0.72, paired 0.84) | 2903 (MW 0.1, paired 0.15) |
| dump: continental volume at 1000 Myr | 4.711e+05 | 4.678e+05 (MW 0.96, paired 0.84) | 4.628e+05 (MW 0.96, paired 0.74) | 5.047e+05 (MW 0.028, paired 0.055) |
| dump: continental volume (km·cells) | 4.745e+05 | 4.712e+05 (MW 0.88, paired 0.74) | 4.692e+05 (MW 0.8, paired 0.74) | 5.012e+05 (MW 0.01, paired 0.023) |
| dump: continental cells % | 35.17 | 35.31 (MW 0.8, paired 0.95) | 35.22 (MW 0.8, paired 1) | 36.92 (MW 0.19, paired 0.11) |
| dump: land % | 22.67 | 21.87 (MW 0.96, paired 0.64) | 22.68 (MW 0.65, paired 1) | 21.37 (MW 0.96, paired 0.74) |
| dump: thickest km | 66.04 | 64.26 (MW 0.8, paired 0.84) | 65.76 (MW 1, paired 0.95) | 58.58 (MW 0.021, paired 0.055) |
| dump: bottom layer felsic (cont., dumps) | 0.397 | 0.4045 (MW 0.8, paired 0.84) | 0.2779 (MW 0.007, paired 0.0078) | – |
| dump: bottom layer felsic, by its mass (cont., dumps) | 0.3487 | 0.3364 (MW 0.96, paired 0.84) | 0.2615 (MW 0.021, paired 0.0078) | – |
| dump: Moho °C of continental > 50 km (dumps) | 826.5 | 810.7 (MW 0.96, paired 0.84) | 823.6 (MW 0.88, paired 1) | – |
| dump: felsic of continental (true units) | 0.6452 | 0.6415 (MW 0.88, paired 0.74) | 0.6507 (MW 0.72, paired 0.38) | 0.6078 (MW 0.00062, paired 0.0078) |
| dump: continental > 50 km % | 0.5157 | 0.4045 (MW 0.88, paired 0.84) | 0.6463 (MW 0.96, paired 0.74) | 0.8193 (MW 0.51, paired 0.55) |
| dump: continental > 60 km % | 0.02792 | 0.01841 (MW 0.96, paired 0.84) | 0.03362 (MW 0.96, paired 0.64) | 0.02757 (MW 0.8, paired 0.74) |
| dump: > 70 km % | 0.01038 | 0.005289 (MW 0.13, paired 0.15) | 0.007019 (MW 0.23, paired 0.31) | 0.0002543 (MW 0.00031, paired 0.0078) |
| dump: > 74 km (at the cap) % | 0.003815 | 0.0009663 (MW 0.13, paired 0.062) | 0.002797 (MW 0.57, paired 0.46) | 0 (MW 0.01, paired 0.031) |
| runtime s | 1349 | 1340 (MW 1, paired 0.74) | 1212 (MW 0.00062, paired 0.0078) | 1112 (MW 0.00016, paired 0.0078) |
| log: bottom layer restite (cont.) | – | 0.2691 | – | – |
| log: felsic melt from restite Gt/yr | – | 0.3727 | – | – |
| dump: bottom layer restite, by its mass (cont., dumps) | – | 0.2691 | – | – |
| dump: bottom layer fertile, by its mass (cont., dumps) | – | 0.06726 | – | – |
| dump: bottom layer silica index, by its mass (cont., dumps) | – | 0.2486 | – | – |

- pm2 vs rs, Holm-corrected MW over 25 metrics, p < 0.05: log: bottom layer depletion (cont.) (Holm p 0.0039)
- pm2 vs k4d, Holm-corrected MW over 25 metrics, p < 0.05: runtime s (Holm p 0.016)
- pm2 vs main, Holm-corrected MW over 15 metrics, p < 0.05: runtime s (Holm p 0.0023); dump: > 70 km % (Holm p 0.0044); dump: felsic of continental (true units) (Holm p 0.0081)

## Continental volume

```
rs: 1000 Myr 4.678e+05 (-10.5%), 500–1000 4.712e+05
pm2: 1000 Myr 4.711e+05 (-9.8%), 500–1000 4.745e+05 | 1000: MW p = 0.959, paired p = 0.844 | 500–1000: MW p = 0.878, paired p = 0.742
k4d: 1000 Myr 4.628e+05 (-11.4%), 500–1000 4.692e+05 | 1000: MW p = 0.574, paired p = 0.945 | 500–1000: MW p = 0.959, paired p = 0.945
main: 1000 Myr 5.047e+05 (-3.4%), 500–1000 5.012e+05 | 1000: MW p = 0.007, paired p = 0.008 | 500–1000: MW p = 0.010, paired p = 0.016
```

## analyse.py (rs, pm2, k4d, main; mean [min..max] over seeds)

| metric | rs | pm2 | k4d | main |
|---|---|---|---|---|
| land % | 21.76 [12.8..27] | 22.67 [14.1..26.6] | 22.61 [17.6..26.5] | 21.36 [16.4..28.1] |
| continental % (log) | 32.99 [30.6..37.2] | 33.45 [29.1..37.4] | 33.3 [26.3..37.9] | 34.92 [33.1..38.5] |
| T °C | 21.48 [20.7..23.5] | 21.27 [19.9..23.2] | 21.56 [19.8..22.8] | 20.87 [19.1..22.7] |
| pCO2 bar | 0.8104 [0.738..0.902] | 0.8142 [0.742..0.879] | 0.8036 [0.716..0.89] | 0.6911 [0.539..0.841] |
| sea level m | 786.5 [682..939] | 784.8 [615..960] | 765.5 [452..905] | 836.4 [719..907] |
| plates | 19.42 [13.2..23.7] | 17.56 [9.5..26.2] | 16.23 [9.67..22.5] | 17.12 [14..23.3] |
| speed cm/yr | 4.108 [3.65..4.58] | 4.273 [3.13..5.18] | 4.358 [3.83..4.95] | 4.162 [3.83..5.12] |
| ocean age Myr | 64.01 [53.9..79.3] | 64.75 [56.5..79.5] | 64.47 [57.5..75.2] | 63.99 [56.1..74.9] |
| highest land m | 3437 [2.63e+03..4e+03] | 3573 [2.13e+03..5.3e+03] | 3374 [2.15e+03..5.36e+03] | 2903 [2e+03..3.36e+03] |
| land mean m | 570.8 [271..747] | 604.4 [152..1.28e+03] | 539.4 [170..1.44e+03] | 499.5 [244..910] |
| arcs Gt/yr | 7.731 [6.33..8.84] | 7.282 [5.75..9.15] | 6.872 [5.59..8.29] | 7.083 [6.11..8.74] |
| collision stacked Gt/yr | 21.93 [4.86..44.6] | 21.53 [4.14..50.3] | 21.28 [3.97..50.5] | 21.99 [4.57..38.7] |
| subducted transitional Gt/yr | -3.337 [-4.36..-2.38] | -3.187 [-4.62..-2.09] | -3.127 [-3.86..-2.5] | -3.19 [-4.62..-2.17] |
| eclogite foundering Gt/yr | -1.79 [-3.14..-0.618] | -1.896 [-4.05..-0.435] | -2.529 [-5.16..-0.783] | -1.357 [-2.01..-0.922] |
| additions lost Gt/yr | -0.01896 [-0.0267..-0.00667] | -0.01792 [-0.03..-0.00333] | -0.01583 [-0.0283..-0.00667] | -0.03729 [-0.0733..-0.015] |
| foundering continental Gt/yr | -1.699 [-3.07..-0.542] | -1.715 [-3.72..-0.355] | -2.37 [-5.08..-0.585] | – |
| arc cumulates (implied) Gt/yr | 8.491 [7.19..9.65] | 8.126 [7.05..9.04] | 8.072 [7.15..9.75] | – |
| felsic of continental (log) | 0.6415 [0.613..0.668] | 0.6452 [0.611..0.68] | 0.6506 [0.615..0.709] | – |
| felsic of transitional (log) | 0.2418 [0.175..0.312] | 0.207 [0.148..0.322] | 0.2208 [0.178..0.253] | – |
| buoyant (is_continental) crust mass Gt | 1.499e+10 [1.39e+10..1.65e+10] | 1.529e+10 [1.47e+10..1.62e+10] | 1.505e+10 [1.33e+10..1.67e+10] | 1.617e+10 [1.54e+10..1.67e+10] |
| transitional crust mass Gt | 1.376e+09 [9.85e+08..1.99e+09] | 1.253e+09 [8.71e+08..1.66e+09] | 1.235e+09 [9.05e+08..1.49e+09] | 1.25e+09 [9.04e+08..1.57e+09] |
| crust lighter than 2850 kg/m³ Gt (log "felsic") | 1.578e+10 [1.5e+10..1.75e+10] | 1.582e+10 [1.48e+10..1.76e+10] | 1.564e+10 [1.38e+10..1.72e+10] | 1.684e+10 [1.65e+10..1.73e+10] |
| carbon closure mol | 1.31e+08 [1.03e+08..1.75e+08] | 1.212e+08 [7.78e+07..1.92e+08] | 1.176e+08 [7.6e+07..1.71e+08] | 1.251e+08 [6.04e+07..1.68e+08] |
| top layer felsic (cont.) | 0.8217 [0.778..0.855] | 0.8231 [0.794..0.866] | 0.8678 [0.835..0.895] | – |
| top layer share (cont.) | 0.45 [0.415..0.52] | 0.4783 [0.433..0.512] | 0.541 [0.475..0.593] | – |
| bottom layer felsic (cont.) | 0.3364 [0.226..0.395] | 0.3487 [0.257..0.475] | 0.2615 [0.216..0.299] | – |
| bottom layer depletion (cont.) | 0.4719 [0.45..0.491] | 0.3285 [0.172..0.44] | 0.2968 [0.149..0.444] | – |
| bottom layer restite (cont.) | 0.2691 [0.195..0.312] | – | – | – |
| felsic melt from restite Gt/yr | 0.3727 [0.065..0.795] | – | – | – |
| felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr | 1.11 [0.275..2.12] | 1.336 [0.0617..4.03] | 11.49 [1.44..34.9] | – |
| Moho °C (cont.) | 585.9 [533..634] | 600 [540..723] | 586.2 [523..734] | – |
| Moho °C (> 50 km) | 810.7 [624..907] | 826.4 [721..977] | 823.6 [616..1.03e+03] | – |
| felsic melt up Gt/yr | 2.075 [0.382..4.12] | 2.084 [0.232..5.57] | 12.68 [1.73..37.3] | – |
| mafic melt Gt/yr | 0.1908 [0.0217..0.448] | 0.219 [0.0217..0.622] | 0.3346 [0.02..0.902] | – |
| foundered by column thickness <40/40-45/45-50/50-55/55-65/>65 km Gt/yr | 0.00/0.13/0.50/0.69/0.40/0.06 | 0.01/0.18/0.57/0.61/0.44/0.09 | 0.01/0.15/0.68/0.91/0.69/0.09 | – |
| runtime s | 1340 [1.15e+03..1.51e+03] | 1349 [1.29e+03..1.41e+03] | 1212 [1.05e+03..1.31e+03] | 1112 [1.06e+03..1.19e+03] |
| cap: additions over the cap per run (sum over seeds) | 357 (44.62 [19..69]) | 391 (48.88 [14..101]) | 374 (46.75 [22..92]) | 0 (–) |
| additions without receiving crust per run (sum) | 9106 | 8903 | 8077 | 0 |
| snapshots with a ledger residual ≥ 0.005 Gt/yr | 0 | 0 | 0 | 0 |
| felsic of continental (true units) (dumps 500–1000) | 0.6415 [0.609..0.679] | 0.6452 [0.601..0.687] | 0.6507 [0.608..0.741] | 0.6078 [0.598..0.616] |
| continental cells % (dumps 500–1000) | 35.31 [30.1..41.7] | 35.17 [28.2..43.9] | 35.22 [24.5..40.9] | 36.92 [32.6..42.4] |
| continental volume (km·cells) (dumps 500–1000) | 4.712e+05 [4.33e+05..5.29e+05] | 4.745e+05 [4.32e+05..5.3e+05] | 4.692e+05 [3.8e+05..5.23e+05] | 5.012e+05 [4.84e+05..5.28e+05] |
| > 40 km mafic % (dumps 500–1000) | 0.03987 [0..0.132] | 0.07787 [0..0.342] | 0.04298 [0..0.134] | 0.01648 [0..0.0903] |
| continental > 50 km % (dumps 500–1000) | 0.4045 [0..3.04] | 0.5157 [0..4.95] | 0.6463 [0..3.99] | 0.8193 [0..5.58] |
| continental > 60 km % (dumps 500–1000) | 0.01841 [0..0.264] | 0.02792 [0..0.488] | 0.03362 [0..0.527] | 0.02757 [0..0.432] |
| > 70 km % (dumps 500–1000) | 0.005289 [0..0.0684] | 0.01038 [0..0.0879] | 0.007019 [0..0.0684] | 0.0002543 [0..0.0122] |
| > 74 km (at the cap) % (dumps 500–1000) | 0.0009663 [0..0.0146] | 0.003815 [0..0.0708] | 0.002797 [0..0.0366] | 0 [0..0] |
| > 75 km % (dumps 500–1000) | 0 [0..0] | 5.086e-05 [0..0.00244] | 0 [0..0] | 0 [0..0] |
| > 80 km % (dumps 500–1000) | 0 [0..0] | 5.086e-05 [0..0.00244] | 0 [0..0] | 0 [0..0] |
| thickest km (dumps 500–1000) | 64.26 [48.3..74.8] | 66.04 [48.8..140] | 65.76 [48.4..75] | 58.58 [48.8..73.2] |
| land % (dumps 500–1000) | 21.87 [4.66..29.7] | 22.67 [8.01..29.1] | 22.68 [7.81..29.7] | 21.37 [9.54..29.9] |
| top layer felsic (cont., dumps) (dumps 500–1000) | 0.8217 [0.749..0.865] | 0.8232 [0.75..0.871] | 0.8678 [0.828..0.904] | – |
| bottom layer felsic (cont., dumps) (dumps 500–1000) | 0.4045 [0.243..0.544] | 0.397 [0.238..0.545] | 0.2779 [0.206..0.364] | – |
| bottom layer felsic, by its mass (cont., dumps) (dumps 500–1000) | 0.3364 [0.215..0.453] | 0.3487 [0.241..0.563] | 0.2615 [0.211..0.349] | – |
| bottom layer share (cont., dumps) (dumps 500–1000) | 0.1761 [0.127..0.22] | 0.1914 [0.12..0.234] | 0.1943 [0.111..0.239] | – |
| bottom layer depletion (cont., dumps) (dumps 500–1000) | 0.4787 [0.454..0.494] | 0.3285 [0.116..0.444] | 0.2967 [0.101..0.689] | – |
| bottom layer restite, by its mass (cont., dumps) (dumps 500–1000) | 0.2691 [0.19..0.354] | – | – | – |
| bottom layer fertile, by its mass (cont., dumps) (dumps 500–1000) | 0.06726 [0.0241..0.125] | – | – | – |
| bottom layer silica index, by its mass (cont., dumps) (dumps 500–1000) | 0.2486 [0.146..0.344] | – | – | – |
| layer 1 of 4 felsic (cont., dumps) (dumps 500–1000) | 0.8062 [0.741..0.848] | – | – | – |
| layer 1 of 4 restite (cont., dumps) (dumps 500–1000) | 0.1101 [0.037..0.188] | – | – | – |
| layer 2 of 4 felsic (cont., dumps) (dumps 500–1000) | 0.5881 [0.459..0.673] | – | – | – |
| layer 2 of 4 restite (cont., dumps) (dumps 500–1000) | 0.2857 [0.154..0.403] | – | – | – |
| layer 3 of 4 felsic (cont., dumps) (dumps 500–1000) | 0.5297 [0.372..0.651] | – | – | – |
| layer 3 of 4 restite (cont., dumps) (dumps 500–1000) | 0.3289 [0.165..0.451] | – | – | – |
| layer 4 of 4 felsic (cont., dumps) (dumps 500–1000) | 0.3867 [0.245..0.527] | – | – | – |
| layer 4 of 4 restite (cont., dumps) (dumps 500–1000) | 0.2915 [0.172..0.396] | – | – | – |
| Moho °C of continental > 50 km (dumps) (dumps 500–1000) | nan [552..1.15e+03] | nan [524..1.19e+03] | nan [527..1.2e+03] | – |
| transitional >15 km: median felsic (true) (dumps 500–1000) | 0.0895 [0..0.272] | 0.07525 [0..0.277] | 0.07621 [0..0.248] | 0.1049 [0..0.254] |
| land p50 m (pooled 500–1000) | 270 | 228 | 180 | 199 |
| land p90 m (pooled 500–1000) | 1827 | 2128 | 1716 | 1691 |
| land p99 m (pooled 500–1000) | 3243 | 3593 | 4227 | 2987 |


felsic of continental (true units) by time (mean over seeds)
| t | rs | pm2 | k4d | main |
|---|---|---|---|---|
| 0 | 0.63 | 0.63 | 0.63 | 0.63 |
| 100 | 0.6282 | 0.6288 | 0.6288 | 0.6264 |
| 200 | 0.6301 | 0.63 | 0.631 | 0.623 |
| 300 | 0.6398 | 0.6381 | 0.638 | 0.6198 |
| 400 | 0.6445 | 0.6428 | 0.6425 | 0.6162 |
| 500 | 0.6431 | 0.6468 | 0.6425 | 0.6126 |
| 600 | 0.642 | 0.6482 | 0.6467 | 0.6097 |
| 700 | 0.6393 | 0.6463 | 0.6501 | 0.609 |
| 800 | 0.6403 | 0.645 | 0.6537 | 0.6074 |
| 900 | 0.6413 | 0.6447 | 0.6565 | 0.6051 |
| 1000 | 0.6428 | 0.6403 | 0.6545 | 0.603 |

continental volume (km·cells) by time (mean over seeds)
| t | rs | pm2 | k4d | main |
|---|---|---|---|---|
| 0 | 5.224e+05 | 5.224e+05 | 5.224e+05 | 5.224e+05 |
| 100 | 5.138e+05 | 5.131e+05 | 5.127e+05 | 5.156e+05 |
| 200 | 5.029e+05 | 5.028e+05 | 5.04e+05 | 5.114e+05 |
| 300 | 4.893e+05 | 4.911e+05 | 4.938e+05 | 5.07e+05 |
| 400 | 4.806e+05 | 4.858e+05 | 4.865e+05 | 5.046e+05 |
| 500 | 4.772e+05 | 4.792e+05 | 4.795e+05 | 5.043e+05 |
| 600 | 4.726e+05 | 4.766e+05 | 4.734e+05 | 5.037e+05 |
| 700 | 4.697e+05 | 4.741e+05 | 4.691e+05 | 4.987e+05 |
| 800 | 4.704e+05 | 4.75e+05 | 4.666e+05 | 4.984e+05 |
| 900 | 4.697e+05 | 4.713e+05 | 4.64e+05 | 4.976e+05 |
| 1000 | 4.678e+05 | 4.711e+05 | 4.628e+05 | 5.047e+05 |

continental > 50 km % by time (mean over seeds)
| t | rs | pm2 | k4d | main |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 |
| 100 | 0.3033 | 0.2951 | 0.321 | 0.4938 |
| 200 | 0.9295 | 0.6424 | 0.5658 | 1.176 |
| 300 | 1.508 | 1.166 | 0.83 | 1.842 |
| 400 | 0.8862 | 0.9939 | 0.5584 | 0.809 |
| 500 | 0.2768 | 0.6653 | 0.6222 | 0.4077 |
| 600 | 0.3699 | 0.9689 | 0.9008 | 0.9793 |
| 700 | 0.3589 | 0.5511 | 0.7431 | 1.607 |
| 800 | 0.4043 | 0.3537 | 0.7071 | 0.9478 |
| 900 | 0.4916 | 0.361 | 0.6418 | 0.3918 |
| 1000 | 0.5255 | 0.1941 | 0.263 | 0.5819 |

> 75 km % by time (mean over seeds)
| t | rs | pm2 | k4d | main |
|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 |
| 100 | 0 | 0 | 0 | 0 |
| 200 | 0.003052 | 0 | 0 | 0 |
| 300 | 0 | 0.0003052 | 0 | 0 |
| 400 | 0 | 0 | 0 | 0 |
| 500 | 0 | 0 | 0 | 0 |
| 600 | 0 | 0 | 0 | 0 |
| 700 | 0 | 0 | 0 | 0 |
| 800 | 0 | 0.0003052 | 0 | 0 |
| 900 | 0 | 0 | 0 | 0 |
| 1000 | 0 | 0 | 0 | 0 |

thickest km by time (mean over seeds)
| t | rs | pm2 | k4d | main |
|---|---|---|---|---|
| 0 | 35.5 | 35.5 | 35.5 | 35.5 |
| 100 | 64.14 | 60.41 | 65.2 | 60.47 |
| 200 | 66.58 | 61.37 | 62.77 | 63.75 |
| 300 | 64.24 | 65.67 | 65.08 | 65.03 |
| 400 | 65.69 | 64.59 | 66.93 | 57.88 |
| 500 | 66.59 | 66.29 | 68.68 | 59.82 |
| 600 | 65.14 | 64.24 | 65.01 | 59.19 |
| 700 | 62.2 | 64.05 | 65.5 | 59.28 |
| 800 | 65.37 | 70.33 | 69.71 | 60.55 |
| 900 | 62.2 | 64.55 | 64.18 | 54.82 |
| 1000 | 64.03 | 66.8 | 61.47 | 57.81 |

top layer felsic (cont., dumps) by time (mean over seeds)
| t | rs | pm2 | k4d | main |
|---|---|---|---|---|
| 0 | 0.9049 | 0.9049 | 0.9049 | – |
| 100 | 0.8919 | 0.8911 | 0.894 | – |
| 200 | 0.8761 | 0.8743 | 0.8838 | – |
| 300 | 0.8629 | 0.8602 | 0.8803 | – |
| 400 | 0.8489 | 0.8469 | 0.8769 | – |
| 500 | 0.8398 | 0.836 | 0.8708 | – |
| 600 | 0.8311 | 0.8298 | 0.8674 | – |
| 700 | 0.8229 | 0.8244 | 0.8681 | – |
| 800 | 0.8173 | 0.8214 | 0.8681 | – |
| 900 | 0.812 | 0.8175 | 0.8686 | – |
| 1000 | 0.8069 | 0.8101 | 0.8639 | – |

bottom layer felsic (cont., dumps) by time (mean over seeds)
| t | rs | pm2 | k4d | main |
|---|---|---|---|---|
| 0 | 0.2 | 0.2 | 0.2 | – |
| 100 | 0.2195 | 0.2178 | 0.2101 | – |
| 200 | 0.2573 | 0.2494 | 0.2285 | – |
| 300 | 0.3097 | 0.292 | 0.2454 | – |
| 400 | 0.3499 | 0.333 | 0.253 | – |
| 500 | 0.3742 | 0.3667 | 0.2654 | – |
| 600 | 0.3925 | 0.393 | 0.2764 | – |
| 700 | 0.4002 | 0.4031 | 0.2795 | – |
| 800 | 0.4094 | 0.4049 | 0.2834 | – |
| 900 | 0.4214 | 0.4077 | 0.2815 | – |
| 1000 | 0.4296 | 0.4064 | 0.2811 | – |

Mann-Whitney U (two-sided) on per-seed means, first run vs each other run
- continental volume (km·cells): rs 4.712e+05 vs pm2 4.745e+05: U = 30, p = 0.8336
- continental volume (km·cells): rs 4.712e+05 vs k4d 4.692e+05: U = 31, p = 0.9164
- continental volume (km·cells): rs 4.712e+05 vs main 5.012e+05: U = 8, p = 0.0117
- felsic of continental (true units): rs 0.6415 vs pm2 0.6452: U = 30, p = 0.8336
- felsic of continental (true units): rs 0.6415 vs k4d 0.6507: U = 28, p = 0.6744
- felsic of continental (true units): rs 0.6415 vs main 0.6078: U = 64, p = 0.0008
- continental > 50 km %: rs 0.4045 vs pm2 0.5157: U = 34, p = 0.8336
- continental > 50 km %: rs 0.4045 vs k4d 0.6463: U = 32, p = 1.0000
- continental > 50 km %: rs 0.4045 vs main 0.8193: U = 26, p = 0.5286
- thickest km: rs 64.26 vs pm2 66.04: U = 29, p = 0.7527
- thickest km: rs 64.26 vs k4d 65.76: U = 22, p = 0.2936
- thickest km: rs 64.26 vs main 58.58: U = 56, p = 0.0117
- eclogite foundering Gt/yr: rs -1.79 vs pm2 -1.896: U = 34, p = 0.8336
- eclogite foundering Gt/yr: rs -1.79 vs k4d -2.529: U = 38, p = 0.5635
- eclogite foundering Gt/yr: rs -1.79 vs main -1.357: U = 29, p = 0.7527
- sea level m: rs 786.5 vs pm2 784.8: U = 31, p = 0.9164
- sea level m: rs 786.5 vs k4d 765.5: U = 29, p = 0.7527
- sea level m: rs 786.5 vs main 836.4: U = 18, p = 0.1415
- land %: rs 21.76 vs pm2 22.67: U = 30, p = 0.8336
- land %: rs 21.76 vs k4d 22.61: U = 30, p = 0.8336
- land %: rs 21.76 vs main 21.36: U = 34, p = 0.8336
- highest land m: rs 3437 vs pm2 3573: U = 29, p = 0.7527
- highest land m: rs 3437 vs k4d 3374: U = 35, p = 0.7527
- highest land m: rs 3437 vs main 2903: U = 53, p = 0.0274

## Restite of continental crust and plateau episodes (tools/restite_extra.py, run from agent-scratch/runs)

Restite and extracted melt as fractions of continental crust mass, mean over seeds (rs). At 0 Myr all of it is the start granulite (refractory by construction, its "extracted" fictitious).

```
00000 restite frac 0.0780 extracted frac 0.0780 restite mass rel 0.1141
00500 restite frac 0.1786 extracted frac 0.1449 restite mass rel 0.236
01000 restite frac 0.2262 extracted frac 0.1810 restite mass rel 0.2916
rs max cells >50km per seed [1562, 747, 363, 315, 562, 1244, 620, 1193] seeds with >500: 6
pm2 max cells >50km per seed [1798, 2026, 286, 290, 743, 273, 1432, 1106] seeds with >500: 5
k4d max cells >50km per seed [1633, 1520, 236, 490, 274, 375, 997, 1118] seeds with >500: 4
main max cells >50km per seed [1380, 1125, 528, 2286, 691, 865, 1708, 2881] seeds with >500: 8
```
