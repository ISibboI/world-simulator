# #285 tables (8 seeds × 1000 Myr, per-seed means 500–1000 Myr)

Runs: ref = main b4b1c64, sed = e4219ec default, sed-noinv = e4219ec with thermal.sediment_in_inventory=0. Args: --duration 1000 --snapshot-interval 100 --cell-dump. MW = exact Mann–Whitney U, paired = exact Wilcoxon signed-rank by seed. Runtime here is GitHub-runner wall time (mixed hardware, not comparable; see results.md for the local measurement).

| metric (per-seed means 500–1000 Myr) | ref | sed | sed-noinv |
|---|---|---|---|
| log: felsic melt up Gt/yr | 5.366 | 5.522 (MW 0.65, paired 1) | 6.803 (MW 0.51, paired 0.84) |
| log: felsic melt, hottest part (k4d: all-at-once ≥ 800 °C; pm: ≥ 950 °C) Gt/yr | 3.74 | 3.974 (MW 0.57, paired 0.95) | 5.013 (MW 0.51, paired 0.84) |
| log: eclogite foundering Gt/yr | -6.444 | -6.002 (MW 0.8, paired 0.84) | -7.126 (MW 0.72, paired 0.74) |
| log: foundering continental Gt/yr | -4.595 | -4.422 (MW 0.96, paired 0.84) | -5.255 (MW 0.44, paired 1) |
| log: mafic melt Gt/yr | 2.307 | 2.284 (MW 0.8, paired 0.84) | 2.673 (MW 0.57, paired 0.95) |
| log: land % | 25.44 | 25.82 (MW 0.72, paired 0.74) | 26.67 (MW 0.19, paired 0.25) |
| log: Moho °C (> 50 km) | 1248 | 1267 (MW 0.13, paired 0.25) | 1262 (MW 0.38, paired 0.64) |
| log: bottom layer depletion (cont.) | 0.4861 | 0.4858 (MW 1, paired 0.81) | 0.4871 (MW 0.57, paired 0.52) |
| log: bottom layer restite (cont.) | 0.4564 | 0.435 (MW 0.72, paired 0.74) | 0.4769 (MW 0.51, paired 0.55) |
| log: felsic melt from restite Gt/yr | 1.266 | 1.205 (MW 0.72, paired 0.95) | 1.386 (MW 0.51, paired 0.84) |
| log: Moho °C (cont.) | 1046 | 1076 (MW 0.57, paired 0.46) | 1112 (MW 0.16, paired 0.15) |
| log: sea level m | 1267 | 1245 (MW 0.65, paired 0.74) | 1224 (MW 0.44, paired 0.38) |
| log: highest land m | 3650 | 3634 (MW 0.96, paired 0.95) | 3832 (MW 0.72, paired 0.64) |
| log: T_p °C | 1591 | 1591 (MW 0.38, paired 0.95) | 1587 (MW 0.16, paired 0.0078) |
| log: mantle radiogenic TW | 35.65 | 35.58 (MW 0.72, paired 0.84) | 35.31 (MW 0.038, paired 0.078) |
| log: crust radiogenic TW | 11.95 | 12.32 (MW 0.00062, paired 0.0078) | 12.41 (MW 0.0019, paired 0.0078) |
| log: withheld in the mantle TW | 7.694 | 7.758 (MW 0.33, paired 0.64) | 7.47 (MW 0.065, paired 0.11) |
| log: surface heat flow mW/m² (log) | 107.1 | 107.2 (MW 1, paired 1) | 108.1 (MW 0.8, paired 0.84) |
| log: Urey ratio | 0.8394 | 0.8429 (MW 0.72, paired 0.74) | 0.8281 (MW 0.65, paired 0.55) |
| log: top layer share of felsic heat (log) | 0.5805 | 0.5764 (MW 0.96, paired 1) | 0.5562 (MW 0.88, paired 0.46) |
| log: top layer heat production µW/m³ (log) | 1.471 | 1.459 (MW 0.96, paired 0.84) | 1.51 (MW 0.19, paired 0.55) |
| log: bottom layer heat production µW/m³ (log) | 0.3901 | 0.3723 (MW 0.72, paired 0.74) | 0.4149 (MW 0.51, paired 0.74) |
| log: bottom layer middle °C (log) | 796.5 | 818 (MW 0.44, paired 0.38) | 838.9 (MW 0.19, paired 0.078) |
| log: top layer heat per felsic mass vs new crust | 1.215 | 1.22 (MW 0.96, paired 0.71) | 1.263 (MW 0.16, paired 0.078) |
| log: crust heat per felsic mass vs new crust | 0.9329 | 0.94 (MW 0.65, paired 0.74) | 0.9387 (MW 0.44, paired 0.46) |
| log: felsic melt heat per mass vs new crust | 2.296 | 2.361 (MW 0.57, paired 0.64) | 2.389 (MW 0.28, paired 0.25) |
| dump: continental volume at 1000 Myr | 5.135e+05 | 5.226e+05 (MW 0.57, paired 0.64) | 5.165e+05 (MW 0.65, paired 0.84) |
| dump: continental volume (km·cells) | 5.152e+05 | 5.213e+05 (MW 0.65, paired 0.46) | 5.179e+05 (MW 0.65, paired 0.64) |
| dump: continental cells % | 29.68 | 28.79 (MW 0.65, paired 0.84) | 27.69 (MW 0.28, paired 0.078) |
| dump: land % | 25.43 | 25.83 (MW 0.65, paired 0.64) | 26.74 (MW 0.16, paired 0.2) |
| dump: thickest km | 65.61 | 66.27 (MW 0.65, paired 0.74) | 67.73 (MW 0.19, paired 0.31) |
| dump: bottom layer felsic (cont., dumps) | 0.4689 | 0.458 (MW 0.8, paired 0.84) | 0.4951 (MW 0.51, paired 0.55) |
| dump: bottom layer felsic, by its mass (cont., dumps) | 0.4695 | 0.4469 (MW 0.72, paired 0.84) | 0.4882 (MW 0.65, paired 0.64) |
| dump: bottom layer restite, by its mass (cont., dumps) | 0.4565 | 0.4349 (MW 0.72, paired 0.74) | 0.4769 (MW 0.51, paired 0.55) |
| dump: bottom layer fertile, by its mass (cont., dumps) | 0.01307 | 0.01198 (MW 0.51, paired 0.46) | 0.0113 (MW 0.51, paired 0.25) |
| dump: bottom layer silica index, by its mass (cont., dumps) | 0.3108 | 0.296 (MW 0.72, paired 0.84) | 0.3221 (MW 0.65, paired 0.74) |
| dump: Moho °C of continental > 50 km (dumps) | 1248 | 1267 (MW 0.13, paired 0.25) | 1262 (MW 0.38, paired 0.64) |
| dump: felsic of continental (true units) | 0.6267 | 0.6164 (MW 0.8, paired 0.64) | 0.6328 (MW 0.88, paired 0.74) |
| dump: continental > 50 km % | 4.411 | 4.406 (MW 0.72, paired 0.95) | 5.119 (MW 0.33, paired 0.74) |
| dump: continental > 60 km % | 0.1709 | 0.1094 (MW 0.96, paired 0.64) | 0.1665 (MW 0.88, paired 0.84) |
| dump: > 70 km % | 0.003662 | 0.01353 (MW 0.65, paired 0.92) | 0.004577 (MW 0.88, paired 0.84) |
| dump: > 74 km (at the cap) % | 0.0004577 | 0.005035 (MW 0.44, paired 0.84) | 0.0008138 (MW 0.44, paired 0.38) |
| dump: heat flow continental mW/m² (dumps) | 85.41 | 86.73 (MW 0.28, paired 0.46) | 88.37 (MW 0.083, paired 0.15) |
| dump: heat flow other mW/m² (dumps) | 116.3 | 115.7 (MW 0.51, paired 0.84) | 115.8 (MW 0.88, paired 0.38) |
| dump: Moho °C of continental (dumps) | 1008 | 1048 (MW 0.51, paired 0.38) | 1091 (MW 0.083, paired 0.039) |
| dump: restite of continental crust (dumps) | 0.3238 | 0.3216 (MW 0.8, paired 1) | 0.3554 (MW 0.65, paired 0.55) |
| dump: top layer share of felsic heat (dumps) | 0.5804 | 0.5764 (MW 0.96, paired 1) | 0.5562 (MW 0.88, paired 0.46) |
| dump: heat production top/bottom (dumps) | 4.087 | 4.224 (MW 0.88, paired 0.74) | 3.91 (MW 0.8, paired 0.74) |
| dump: bottom layer middle °C (dumps) | 796.5 | 818 (MW 0.44, paired 0.38) | 838.8 (MW 0.19, paired 0.078) |
| dump: continental sediment km (dumps) | 0.9566 | 0.7507 (MW 0.38, paired 0.38) | 0.6707 (MW 0.16, paired 0.11) |
| runtime s | 1519 | 2050 (MW 0.00016, paired 0.0078) | 1733 (MW 0.0019, paired 0.0078) |
| log: sediment heat TW | – | 0.2396 | 0.2536 |
| log: continental sediment µW/m³ (log) | – | 1.254 | 1.36 |
| log: sediment heat per felsic mass vs new crust | – | 1.203 | 1.223 |
| log: withheld for sediment TW | – | 0.1712 | -0.2536 |
| log: felsic sediment 1e9 Gt | – | 0.3657 | 0.3809 |
| dump: continental sediment µW/m³ (dumps) | – | 1.254 | 1.36 |

- ref vs sed, Holm-corrected MW over 51 metrics, p < 0.05: runtime s (Holm p 0.0079); log: crust radiogenic TW (Holm p 0.031)
- ref vs sed-noinv, Holm-corrected MW over 51 metrics, p < 0.05: none

[exited with code 0]

## Element books (last snapshot, cumulative, as heat at the step's production, TW)

```
== sed
  seed-0: inventory 0.1267, transit 0.0004, eroded 2.9264, buried 0.2919, stacked 0.2604, accreted 0.6482, subducted 1.4831, subduction-eroded 0.1156, lost 0.0000 | residual/eroded -1.54e-4/-1.53e-4/-1.56e-4
  seed-1: inventory 0.1538, transit 0.0005, eroded 3.6233, buried 0.2898, stacked 0.3176, accreted 0.9389, subducted 1.8067, subduction-eroded 0.1163, lost 0.0000 | residual/eroded -5.12e-5/-5.08e-5/-5.41e-5
  seed-2: inventory 0.3289, transit 0.0019, eroded 2.5784, buried 0.1650, stacked 0.4246, accreted 0.4331, subducted 1.1131, subduction-eroded 0.1136, lost 0.0000 | residual/eroded -1.30e-5/-1.31e-5/-1.27e-5
  seed-3: inventory 0.2336, transit 0.0005, eroded 2.5013, buried 0.2337, stacked 0.1686, accreted 0.5003, subducted 1.2510, subduction-eroded 0.1136, lost 0.0000 | residual/eroded -1.56e-4/-1.56e-4/-1.53e-4
  seed-4: inventory 0.1373, transit 0.0005, eroded 3.7038, buried 0.2329, stacked 0.3482, accreted 0.9847, subducted 1.8756, subduction-eroded 0.1248, lost 0.0000 | residual/eroded -7.29e-5/-7.36e-5/-7.17e-5
  seed-5: inventory 0.4121, transit 0.0011, eroded 4.0032, buried 0.4018, stacked 0.6143, accreted 0.7464, subducted 1.6880, subduction-eroded 0.1406, lost 0.0000 | residual/eroded -1.20e-5/-1.19e-5/-1.25e-5
  seed-6: inventory 0.0970, transit 0.0004, eroded 3.9051, buried 0.4230, stacked 0.3986, accreted 0.9574, subducted 1.9097, subduction-eroded 0.1191, lost 0.0000 | residual/eroded -7.50e-5/-7.52e-5/-7.16e-5
  seed-7: inventory 0.1358, transit 0.0004, eroded 3.6537, buried 0.4109, stacked 0.3062, accreted 0.9200, subducted 1.7742, subduction-eroded 0.1063, lost 0.0000 | residual/eroded -1.20e-4/-1.19e-4/-1.25e-4
== sed-noinv
  seed-0: inventory 0.0990, transit 0.0004, eroded 3.5849, buried 0.3038, stacked 0.3013, accreted 0.9406, subducted 1.8236, subduction-eroded 0.1164, lost 0.0000 | residual/eroded -1.29e-5/-1.30e-5/-1.28e-5
  seed-1: inventory 0.0969, transit 0.0005, eroded 3.7771, buried 0.3835, stacked 0.4478, accreted 0.8703, subducted 1.8458, subduction-eroded 0.1322, lost 0.0000 | residual/eroded -1.65e-4/-1.66e-4/-1.60e-4
  seed-2: inventory 0.4489, transit 0.0009, eroded 3.8829, buried 0.4736, stacked 0.7355, accreted 0.7581, subducted 1.3722, subduction-eroded 0.0945, lost 0.0000 | residual/eroded -4.55e-5/-4.43e-5/-5.06e-5
  seed-3: inventory 0.2654, transit 0.0005, eroded 2.8953, buried 0.2915, stacked 0.3571, accreted 0.5372, subducted 1.3095, subduction-eroded 0.1346, lost 0.0000 | residual/eroded -4.06e-5/-4.06e-5/-4.00e-5
  seed-4: inventory 0.1350, transit 0.0004, eroded 3.6814, buried 0.2181, stacked 0.3960, accreted 0.9196, subducted 1.8730, subduction-eroded 0.1396, lost 0.0000 | residual/eroded -2.35e-5/-2.35e-5/-2.31e-5
  seed-5: inventory 0.1644, transit 0.0004, eroded 3.4691, buried 0.3986, stacked 0.2794, accreted 0.8372, subducted 1.6847, subduction-eroded 0.1047, lost 0.0000 | residual/eroded -7.41e-5/-7.39e-5/-7.47e-5
  seed-6: inventory 0.1778, transit 0.0004, eroded 3.7802, buried 0.2989, stacked 0.4373, accreted 0.9220, subducted 1.8249, subduction-eroded 0.1189, lost 0.0000 | residual/eroded -6.84e-5/-6.79e-5/-6.82e-5
  seed-7: inventory 0.1238, transit 0.0005, eroded 3.2164, buried 0.2700, stacked 0.2744, accreted 0.7788, subducted 1.6531, subduction-eroded 0.1160, lost 0.0000 | residual/eroded -6.02e-5/-6.02e-5/-5.98e-5
== sed-long
  seed-0: inventory 0.0711, transit 0.0003, eroded 4.0601, buried 0.3674, stacked 0.2152, accreted 1.0748, subducted 2.2034, subduction-eroded 0.1279, lost 0.0000 | residual/eroded -8.87e-5/-8.87e-5/-8.76e-5
  seed-1: inventory 0.0716, transit 0.0004, eroded 4.6696, buried 0.4529, stacked 0.2762, accreted 1.2306, subducted 2.4892, subduction-eroded 0.1489, lost 0.0000 | residual/eroded -3.33e-5/-3.32e-5/-3.33e-5
```
