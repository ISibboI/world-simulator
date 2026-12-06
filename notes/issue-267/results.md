# #267: results — layered crust

Barren default start (epoch 0), 8 seeds × 1000 Myr, snapshots and cell dumps every 100 Myr
(`--duration 1000 --snapshot-interval 100 --cell-dump`). Project goal: an Earth-like planet,
not Earth; columns are ~110 km cell means. Plan and review: `plan.md`, `plan-review.md`.
Tool: `tools/analyse.py`; full tables: `table-round1.md`, `table-round2.md`, `table-vs-k2b.md`.

## Runs

| name | code | what |
|---|---|---|
| `main` | 2ec91d0 (new runs) | current main (includes #257, which this branch does not have) |
| `base` | ee19ea7 (#266's runs) | main 8972099 + counters: the code base of #266 and this branch |
| `final` | ff6b274 (#266's runs) | #266 (its head 51a95f3 differs only in a log line) |
| **`k2b`** | **8a38bcd, K = 2** | **this PR** |
| `k3b` | 8a38bcd, `crust_layers=3` | K = 3 |
| `k2`, `k3` | 7dfb9a5 | first round: felsic melting judged by a layer's hot base (see §4) |
| `melt0` | 7dfb9a5, `eclogite.basal_melting=0` | ablation: no basal melting (the change of 8a38bcd does not act without melting) |
| `lag0` | 7dfb9a5, `eclogite.thermal_lag=0` | ablation: no thermal lag (first-round melting rule) |
| `k2bmb` | 8a38bcd, seeds 0–1, `--material-budget` | felsic budget |

Log metrics: per-seed means over 500–1000 Myr, then mean [min..max] over seeds; dump metrics
pooled over the 500–1000 Myr dumps. Tests: Mann–Whitney U, two-sided, on per-seed means. The
second round (`k2b`, `k3b`) was run after looking at the first and is tested as its own batch
against the references.

## 1. Continental volume (the key measure)

Continental crust (dump class 0, `is_continental_origin`), km × cells; start 5.22e5.

| | main | base | #266 | **k2b** | k3b | melt0 | lag0 | k2 |
|---|---|---|---|---|---|---|---|---|
| at 1000 Myr | 5.05e5 (−3%) | 5.03e5 (−4%) | 4.40e5 (−16%) | **4.76e5 (−9%)** | 4.59e5 (−12%) | 4.66e5 (−11%) | 4.51e5 (−14%) | 4.52e5 (−13%) |
| dumps 500–1000 | 5.01e5 | 5.03e5 | 4.53e5 | **4.79e5** | 4.69e5 | 4.68e5 | 4.68e5 | 4.58e5 |

- k2b keeps significantly more continental crust than #266 (p = 0.036) and significantly less
  than main (p = 0.009 against main 2ec91d0; p = 0.009 against `base`). Over time it loses
  ~1% per 100 Myr in the first 500 Myr and almost nothing after 700 Myr (4.78 → 4.76e5), while
  #266 keeps losing (4.56 → 4.40e5).
- K = 3 is not better (4.69e5, p = 0.67 against k2b); the felsic fraction, foundering and relief
  do not differ significantly either. **K stays 2.**

## 2. Where the improvement comes from (ablations)

| | #266 | k2 (round 1) | lag0 | melt0 | k2b |
|---|---|---|---|---|---|
| eclogite foundering, Gt/yr | 2.79 | 2.56 | 2.91 | 1.43 | 2.09 |
| … from continental crust | 2.62 | 2.35 | 2.82 | 1.20 | 1.87 |
| felsic melt moved up, Gt/yr | – | 9.0 | 20.9 | 0 | 5.1 |
| mafic (tonalitic) melt, Gt/yr | – | 0.17 | 0.96 | 0 | 0.14 |
| bottom layer felsic (continental) | – | 0.30 | 0.28 | 0.37 | 0.31 |
| Moho of continental crust > 50 km | (steady) | 712 °C | 1157 °C | 701 °C | 690 °C |
| foundered by column thickness < 40/40–45/45–50/50–55/55–65/> 65 km, Gt/yr | – | .01/.15/.92/.94/.46/.08 | .00/.13/1.06/.51/.96/.24 | .00/.12/.44/.48/.30/.09 | .01/.15/.65/.76/.44/.08 |

- **The thermal lag works as intended** (thick continental crust has a Moho ~450 K cooler than
  its steady value: 690–710 °C against 1157 °C without the lag), but on its own it did not save
  much volume in round 1 (k2 −13% vs lag0 −14%): most foundering comes from 45–55 km
  columns, whose time constant (27–39 Myr) is shorter than the time they stay thick.
- **Basal melting worked against the continents in round 1.** Judged by a layer's hot base, the
  felsic melting drained whole uniform lower layers, mixing refilled them, and ~9 Gt/yr of felsic
  material moved up: the lower crust became more mafic and foundered more (melt0 founders
  half as much). 8a38bcd judges each layer by the temperature at its middle: felsic melt
  5 Gt/yr, foundering 2.1 Gt/yr, continental loss −9%. The remaining felsic melt is mostly the
  same resolution effect (a layer re-fertilised by lateral mixing, then partly drained) and
  should be read as an upper bound; the melt that matters for mass, the tonalitic melt of
  foundering eclogite, is small (0.14 Gt/yr).
- melt0 (no melting) and k2b do not differ significantly in volume (p = 0.21). So: layers +
  erosion from the top + lag reduce #266's loss from −16% to about −10%; melting with the
  mid-depth rule is roughly neutral for volume (it raises the top layer's felsic fraction and
  keeps a little more crust through the tonalitic melt, but still drains lower layers).

## 3. Composition

| | main | #266 | k2b | k3b |
|---|---|---|---|---|
| felsic fraction of continental crust (dumps 500–1000) | 0.608 | 0.673 | **0.642** | 0.638 |
| … at 1000 Myr | 0.603 | 0.681 | **0.643** | 0.646 |
| top layer: felsic, share of the mass | – | – | 0.82, 0.65 | 0.84, 0.58 |
| bottom layer felsic | – | – | 0.31 | 0.15 |

- The continental felsic fraction rises from 0.63 to ~0.64 and then stays flat (#266: 0.68 and
  still rising). Most of #266's rise was the erosion artefact (below).
- The layers blur with time (upper 0.905 → 0.82, lower 0.20 → 0.31 for K = 2): lateral
  mixing and the merges to two layers diffuse the boundary. K = 3 keeps a sharper base (0.15).

## 4. The mafic↔felsic conversion (felsic budget, seeds 0–1, 500–1000 Myr)

Felsic crust + felsic clastic sediment (+ material in transit), Gt/yr:

| phase | #266 (from `felsic-budget.md`) | k2b seed 0 | k2b seed 1 |
|---|---|---|---|
| surface processes | +1.4 … +1.8 (artefact) | **+0.01** | **−0.01** |
| metamorphism | 0 (carbonate counted as felsic) | +0.04 | +0.06 (carbonate becoming crust) |
| deep (melting) | – | +0.20 | +0.22 (tonalitic melt) |
| substeps (arcs − subduction) | | −0.91 | −1.13 |

**The erosion artefact is gone**: erosion takes the top layer, sediment carries the eroded
composition (mean mafic fraction of the sediment on continental crust 0.24 at 1000 Myr), and surface processes convert
nothing within ±0.01 Gt/yr. Material in transit stays below 10⁻⁵ Gt.

## 5. Thick crust, relief

| | main | base | #266 | k2b | k3b |
|---|---|---|---|---|---|
| continental > 50 km (% of cells) | 0.82 | 0.91 | 0.38 | 0.33 | 0.37 |
| continental > 60 km | 0.028 | 0.14 | 0.006 | 0.013 | 0.019 |
| > 75 km | 0 | 0 | 0 | 0 | 0 |
| thickest column (mean per dump) | 58.6 km | 59.6 | 55.6 | **66.4** | 64.2 |
| highest land | 2.90 km | 3.04 | 3.49 | 3.27 | 3.26 |
| land p50 / p90 / p99 | 199 / 1691 / 2987 m | 224 / 1648 / 3629 | 187 / 1658 / 3995 | 155 / 1610 / 3349 | 133 / 1565 / 4141 |

- The thickest column is higher than on main and #266 (66 km, p = 0.001 against both): with
  the lag, freshly thickened crust stays thick for tens of Myr before its root founders
  (Tibet-like plateaus). Crust > 75 km stays absent (single samples in round 1).
- Highest land and land percentiles are within seed noise of main and #266.

## 6. Sea level, climate, plates, runtime

| | main | #266 | k2b | k3b |
|---|---|---|---|---|
| sea level (dry offset) | +836 m | +741 | +818 | +784 |
| land | 21.4% | 20.1 | 22.0 | 20.3 |
| T | 20.9 °C | 21.9 | 21.8 | 21.8 |
| pCO₂ | 0.69 bar | 0.80 | 0.81 | 0.77 |
| plates | 17.1 | 19.2 | 17.7 | 18.3 |
| runtime | 1112 s | 1148 | 1270 | 1236 |

All within seed noise (sea level k2b vs #266 p = 0.29). T and pCO₂ differ between main 2ec91d0
and this branch's base because main has #257 (deep ocean). Runtime +10% against #266 (the
deep-crust pass over all samples, the larger `Crust`, the layer mixing; GitHub runners, ±10%).

## 7. Conservation

- Crust mass ledger: no snapshot with a residual ≥ 0.005 Gt/yr (all runs).
- Carbon closure residual ~1.2e8 mol, as on main and #266.
- Felsic mass: every layer operation conserves mass and felsic mass (unit tests with random
  stacks, mixing, removal; `erosion_and_metamorphism_conserve_the_felsic_mass`); the budget
  above shows no conversion by surface processes.

## 8. Caveats

- **Continents still shrink**: −9% over 1000 Myr against −3…−4% on main (significant). The
  remaining loss is eclogite foundering from 45–55 km continental columns (1.9 Gt/yr). Two
  likely causes, both not part of this issue: all mafic crust below the transition counts as
  eclogite denser than the mantle (plagioclase-rich granulite stays lighter; Jull & Kelemen
  2001), and the steady geotherm's half-space term makes stretched continental lithosphere hot.
- **Felsic melt is partly a resolution effect.** With two layers, lateral mixing re-fertilises
  the lower layer and melting drains it again (5 Gt/yr moved up). It does not change mass,
  but it keeps the lower layer more mafic than it would be with finer layering. K = 3 shows
  the same flux, so more layers do not remove it; a per-layer melt depletion state would.
- The deposit composition is one planet-wide mean per step (rivers mostly stay on their plate,
  so mafic sediment from arcs can end up on continental shelves).
- No magmatic heat from arcs and plumes (as on #266); their additions take the receiver's Moho
  temperature. The arc cumulate base can founder again where arcs thicken (#266 caveat).
- Absolute Moho temperatures mix by mass when columns of different thickness mix (an
  approximation of their heat content).
- The plume crust is underplated at the base (flood basalts on top are left out).
- Grid: ~110 km cells; a layer is a cell mean.
