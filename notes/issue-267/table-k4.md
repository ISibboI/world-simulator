# #267: K = 4 and depletion runs, per-seed tables (`tools/metric_tests.py`, `tools/volume_tests.py`)

Note: the "log: Moho °C (> 50 km)" rows below include the 0 °C the log prints when no cell is thicker than 50 km (biased low; `tools/analyse.py` now skips them). Use the dump rows.

## All against k2b
| metric (per-seed means 500–1000 Myr) | k2b | k4d | k4 | k3b | main |
|---|---|---|---|---|---|
| log: felsic melt up Gt/yr | 5.079 | 12.68 (MW 0.19, paired 0.078) | 11.39 (MW 0.13, paired 0.039) | 9.005 (MW 0.44, paired 0.25) | – |
| log: eclogite foundering Gt/yr | -2.091 | -2.529 (MW 0.65, paired 0.64) | -2.192 (MW 0.8, paired 0.55) | -2.249 (MW 0.72, paired 1) | -1.357 (MW 0.33, paired 0.078) |
| log: foundering continental Gt/yr | -1.869 | -2.37 (MW 0.57, paired 0.55) | -1.999 (MW 0.8, paired 0.55) | -2.099 (MW 0.88, paired 1) | – |
| log: mafic melt Gt/yr | 0.1367 | 0.3346 (MW 0.38, paired 0.078) | 0.201 (MW 0.51, paired 0.078) | 0.1569 (MW 1, paired 0.84) | – |
| log: land % | 21.96 | 22.61 (MW 1, paired 0.74) | 22.11 (MW 1, paired 0.95) | 20.25 (MW 0.51, paired 0.38) | 21.36 (MW 0.8, paired 0.84) |
| log: Moho °C (> 50 km) | 690 | 730.2 (MW 0.72, paired 0.84) | 730.7 (MW 0.57, paired 0.55) | 629.6 (MW 0.65, paired 0.46) | – |
| dump: continental volume at 1000 Myr | 4.763e+05 | 4.628e+05 (MW 1, paired 0.64) | 4.647e+05 (MW 0.65, paired 0.31) | 4.59e+05 (MW 1, paired 0.31) | 5.047e+05 (MW 0.015, paired 0.039) |
| dump: continental volume (km·cells) | 4.785e+05 | 4.692e+05 (MW 0.33, paired 0.15) | 4.695e+05 (MW 0.44, paired 0.15) | 4.693e+05 (MW 0.72, paired 0.25) | 5.012e+05 (MW 0.007, paired 0.0078) |
| dump: continental cells % | 36.03 | 35.22 (MW 1, paired 0.84) | 35.25 (MW 1, paired 0.38) | 36.54 (MW 0.44, paired 0.46) | 36.92 (MW 0.51, paired 0.039) |
| dump: land % | 21.97 | 22.68 (MW 0.96, paired 0.74) | 22.11 (MW 1, paired 0.95) | 20.32 (MW 0.51, paired 0.38) | 21.37 (MW 0.8, paired 0.84) |
| dump: thickest km | 66.4 | 65.76 (MW 0.57, paired 0.74) | 66.33 (MW 0.96, paired 0.84) | 64.22 (MW 0.33, paired 0.38) | 58.58 (MW 0.00031, paired 0.0078) |
| dump: bottom layer felsic (cont., dumps) | 0.297 | 0.2779 (MW 0.33, paired 0.0078) | 0.2474 (MW 0.0019, paired 0.0078) | 0.2882 (MW 0.65, paired 0.55) | – |
| dump: Moho °C of continental > 50 km (dumps) | 745.2 | 823.6 (MW 0.28, paired 0.74) | 825.6 (MW 0.23, paired 0.078) | 736.6 (MW 0.88, paired 0.74) | – |
| runtime s | 1270 | 1212 (MW 0.33, paired 0.31) | 1196 (MW 0.13, paired 0.31) | 1236 (MW 0.51, paired 0.41) | 1112 (MW 0.0019, paired 0.0078) |
| log: felsic melt from fully mobile layers Gt/yr | – | 11.49 | 8.341 | – | – |
| log: bottom layer depletion (cont.) | – | 0.2968 | 0.3391 | – | – |
| dump: bottom layer felsic, by its mass (cont., dumps) | – | 0.2615 | 0.2362 | – | – |

## k4d against k4
| metric (per-seed means 500–1000 Myr) | k4 | k4d |
|---|---|---|
| log: felsic melt up Gt/yr | 11.39 | 12.68 (MW 0.88, paired 0.84) |
| log: felsic melt from fully mobile layers Gt/yr | 8.341 | 11.49 (MW 0.72, paired 0.55) |
| log: eclogite foundering Gt/yr | -2.192 | -2.529 (MW 0.88, paired 0.84) |
| log: foundering continental Gt/yr | -1.999 | -2.37 (MW 1, paired 0.74) |
| log: mafic melt Gt/yr | 0.201 | 0.3346 (MW 0.72, paired 0.46) |
| log: land % | 22.11 | 22.61 (MW 1, paired 0.95) |
| log: Moho °C (> 50 km) | 730.7 | 730.2 (MW 1, paired 0.55) |
| log: bottom layer depletion (cont.) | 0.3391 | 0.2968 (MW 0.38, paired 0.31) |
| dump: continental volume at 1000 Myr | 4.647e+05 | 4.628e+05 (MW 0.96, paired 0.84) |
| dump: continental volume (km·cells) | 4.695e+05 | 4.692e+05 (MW 0.96, paired 0.84) |
| dump: continental cells % | 35.25 | 35.22 (MW 1, paired 0.74) |
| dump: land % | 22.11 | 22.68 (MW 1, paired 0.95) |
| dump: thickest km | 66.33 | 65.76 (MW 0.96, paired 1) |
| dump: bottom layer felsic (cont., dumps) | 0.2474 | 0.2779 (MW 0.038, paired 0.0078) |
| dump: bottom layer felsic, by its mass (cont., dumps) | 0.2362 | 0.2615 (MW 0.065, paired 0.0078) |
| dump: Moho °C of continental > 50 km (dumps) | 825.6 | 823.6 (MW 0.88, paired 0.95) |
| runtime s | 1196 | 1212 (MW 0.57, paired 0.38) |

## k2d against k2b, k4d
| metric (per-seed means 500–1000 Myr) | k2b | k2d | k4d |
|---|---|---|---|
| log: felsic melt up Gt/yr | 5.079 | 7.447 (MW 0.65, paired 0.31) | 12.68 (MW 0.19, paired 0.078) |
| log: eclogite foundering Gt/yr | -2.091 | -2.467 (MW 0.8, paired 0.55) | -2.529 (MW 0.65, paired 0.64) |
| log: foundering continental Gt/yr | -1.869 | -2.314 (MW 0.8, paired 0.38) | -2.37 (MW 0.57, paired 0.55) |
| log: mafic melt Gt/yr | 0.1367 | 0.3337 (MW 0.28, paired 0.15) | 0.3346 (MW 0.38, paired 0.078) |
| log: land % | 21.96 | 21.81 (MW 0.72, paired 1) | 22.61 (MW 1, paired 0.74) |
| log: Moho °C (> 50 km) | 690 | 754.4 (MW 0.44, paired 0.46) | 730.2 (MW 0.72, paired 0.84) |
| dump: continental volume at 1000 Myr | 4.763e+05 | 4.665e+05 (MW 0.72, paired 0.46) | 4.628e+05 (MW 1, paired 0.64) |
| dump: continental volume (km·cells) | 4.785e+05 | 4.774e+05 (MW 0.96, paired 0.84) | 4.692e+05 (MW 0.33, paired 0.15) |
| dump: continental cells % | 36.03 | 35.92 (MW 0.8, paired 0.95) | 35.22 (MW 1, paired 0.84) |
| dump: land % | 21.97 | 21.95 (MW 0.88, paired 1) | 22.68 (MW 0.96, paired 0.74) |
| dump: thickest km | 66.4 | 64.57 (MW 0.57, paired 0.64) | 65.76 (MW 0.57, paired 0.74) |
| dump: bottom layer felsic (cont., dumps) | 0.297 | 0.3385 (MW 0.05, paired 0.0078) | 0.2779 (MW 0.33, paired 0.0078) |
| dump: Moho °C of continental > 50 km (dumps) | 745.2 | 843.8 (MW 0.16, paired 0.023) | 823.6 (MW 0.28, paired 0.74) |
| runtime s | 1270 | 1245 (MW 0.88, paired 0.38) | 1212 (MW 0.33, paired 0.31) |
| log: felsic melt from fully mobile layers Gt/yr | – | 6.758 | 11.49 |
| log: bottom layer depletion (cont.) | – | 0.2333 | 0.2968 |
| dump: bottom layer felsic, by its mass (cont., dumps) | – | 0.3439 | 0.2615 |

## Volume tests
```
k4d: 1000 Myr 4.628e+05 (-11.4%), 500–1000 4.692e+05
k4: 1000 Myr 4.647e+05 (-11.0%), 500–1000 4.695e+05 | 1000: MW p = 0.959, paired p = 0.844 | 500–1000: MW p = 0.959, paired p = 0.844
k2b: 1000 Myr 4.763e+05 (-8.8%), 500–1000 4.785e+05 | 1000: MW p = 1.000, paired p = 0.641 | 500–1000: MW p = 0.328, paired p = 0.148
k3b: 1000 Myr 4.59e+05 (-12.1%), 500–1000 4.693e+05 | 1000: MW p = 0.878, paired p = 0.844 | 500–1000: MW p = 1.000, paired p = 0.844
main: 1000 Myr 5.047e+05 (-3.4%), 500–1000 5.012e+05 | 1000: MW p = 0.015, paired p = 0.016 | 500–1000: MW p = 0.007, paired p = 0.008
k2b: 1000 Myr 4.763e+05 (-8.8%), 500–1000 4.785e+05
k4d: 1000 Myr 4.628e+05 (-11.4%), 500–1000 4.692e+05 | 1000: MW p = 1.000, paired p = 0.641 | 500–1000: MW p = 0.328, paired p = 0.148
k4: 1000 Myr 4.647e+05 (-11.0%), 500–1000 4.695e+05 | 1000: MW p = 0.645, paired p = 0.312 | 500–1000: MW p = 0.442, paired p = 0.148
k2d: 1000 Myr 4.665e+05 (-10.7%), 500–1000 4.774e+05
k4d: 1000 Myr 4.628e+05 (-11.4%), 500–1000 4.692e+05 | 1000: MW p = 0.959, paired p = 0.945 | 500–1000: MW p = 0.505, paired p = 0.547
k2b: 1000 Myr 4.763e+05 (-8.8%), 500–1000 4.785e+05 | 1000: MW p = 0.721, paired p = 0.461 | 500–1000: MW p = 0.959, paired p = 0.844
```
