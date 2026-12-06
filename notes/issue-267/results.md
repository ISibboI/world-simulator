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
| `lag0b`, `fmelt0b` | 8a38bcd | ablations after the evaluation: no thermal lag; no felsic melting |

Log metrics: per-seed means over 500–1000 Myr, then mean [min..max] over seeds; dump metrics
pooled over the 500–1000 Myr dumps. Tests: Mann–Whitney U, two-sided, on per-seed means. The
second round (`k2b`, `k3b`) was run after looking at the first and is tested as its own batch
against the references.

## 1. Continental volume (the key measure)

Continental crust (dump class 0, `is_continental_origin`), km × cells; start 5.22e5. Exact
tests (`tools/volume_tests.py`): two-sided Mann–Whitney U and Wilcoxon signed-rank paired by
seed (the seeds share their initial state), against k2b.

| | main | base | #266 | **k2b** | k3b | melt0 | lag0b | fmelt0b |
|---|---|---|---|---|---|---|---|---|
| at 1000 Myr | 5.05e5 (−3%) | 5.03e5 (−4%) | 4.40e5 (−16%) | **4.76e5 (−9%)** | 4.59e5 (−12%) | 4.66e5 (−11%) | 4.75e5 (−9%) | 4.63e5 (−11%) |
| mean of the dumps 500–1000 | 5.01e5 | 5.03e5 | 4.53e5 | **4.79e5** | 4.69e5 | 4.68e5 | 4.81e5 | 4.73e5 |
| vs k2b, 500–1000: MW / paired p | 0.007 / 0.008 | 0.007 / 0.008 | 0.038 / 0.008 | – | 0.72 / 0.25 | 0.23 / 0.08 | 0.57 / 0.95 | 0.96 / 0.84 |

(`lag0b`: k2b's code without the thermal lag; `fmelt0b`: k2b's code without felsic melting,
`eclogite.felsic_solidus=5000`, the tonalitic melt kept. Both were run after the evaluation.)

- **k2b keeps more continental crust than #266** (−9% against −16% at 1000 Myr; paired
  p = 0.008, Mann–Whitney p = 0.04) **and less than main** (−3…−4%; p = 0.007–0.008).
  Caution (evaluation finding 2): k2b's melting rule was chosen after the first round, and the
  other layered variants (k3b, melt0, fmelt0b, round-1 k2) do not differ significantly from
  #266 on their own; they do not differ significantly from k2b either. The honest summary is
  a **moderate improvement, −9…−12% instead of −16%**, shared by all layered variants.
- **K = 3 is not better** (p = 0.72; felsic fraction, foundering and relief not significantly
  different either). **K stays 2.** K = 4 (possible, `MAX_LAYERS = 4`) was not run.

## 2. What does what (ablations)

| | #266 | melt0 | fmelt0b | lag0b | **k2b** |
|---|---|---|---|---|---|
| eclogite foundering, Gt/yr | 2.79 | 1.43 | 2.39 | 2.18 | 2.09 |
| … from continental crust | 2.62 | 1.20 | 2.20 | 2.08 | 1.87 |
| felsic melt moved up, Gt/yr | – | 0 | 0 | 12.8 | 5.1 |
| tonalitic melt of foundering eclogite, Gt/yr | – | 0 | 0.29 | 0.73 | 0.14 |
| bottom layer felsic (continental) | – | 0.37 | 0.38 | 0.31 | 0.31 |
| Moho of continental crust > 50 km | (steady) | 701 °C | 765 °C | 1020 °C | 690 °C |
| thickest column (mean per dump) | 55.6 km | 67.2 | 66.5 | **58.9** | 66.4 |
| foundered by column thickness < 40/40–45/45–50/50–55/55–65/> 65 km, Gt/yr | – | .00/.12/.44/.48/.30/.09 | .00/.10/.58/.93/.65/.12 | .01/.14/.67/.40/.73/.22 | .01/.15/.65/.76/.44/.08 |

- **The thermal lag does not change the continental volume** (lag0b vs k2b p = 0.57/0.95) but
  it does change where and when crust founders: thickened crust keeps a Moho ~330 K cooler
  (690 against 1020 °C), founders less from > 55 km columns, and the thickest column is 66 km
  instead of 59 km (p = 0.002): freshly thickened crust stays thick for tens of Myr
  (Tibet-like). Most foundering comes from 45–55 km columns, whose time constant (27–39 Myr)
  is shorter than the time they stay thick, so the lag delays rather than prevents it.
- **No melting variant differs significantly in volume.** Without any melting (melt0)
  foundering is lowest (1.4 Gt/yr) but the volume is the same within noise; without the felsic
  melting (fmelt0b) foundering is 2.4 Gt/yr. So "the remaining loss is foundering" is not
  shown by these runs (evaluation finding 11): melt0 founders less but does not keep more.
- **Round 1 (k2, 7dfb9a5)** judged felsic melting by a layer's hot base: ~9 Gt/yr moved up,
  draining whole uniform lower layers that mixing refilled. 8a38bcd judges each layer by the
  temperature at its middle (5 Gt/yr). The remaining flux is still mostly this resolution
  effect (k3b: 9 Gt/yr, so it depends on the layering; evaluation finding 4): read it as
  numerical churn, not as a real melt production. The melt that changes mass, the tonalitic
  melt of foundering eclogite, is small (0.14 Gt/yr).
- What remains as the cause of the improvement over #266, by elimination: the layers with
  erosion from the top (the felsic upper crust erodes, the mafic lower crust stays unless it
  founders, sediment no longer turns mafic into felsic material) and foundering only of each
  layer's mafic part. No single run isolates this (it would need #266 with only erosion from
  the top).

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
composition (mean mafic fraction of the sediment on continental crust 0.11 at 1000 Myr), and surface processes convert
nothing within ±0.01 Gt/yr on average over 500–1000 Myr (single 100 Myr intervals ±0.2,
dissolution and carbonate included). Material in transit stays within 2×10⁻⁵ Gt (a slow
negative drift of rounding size).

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

- **Continents still shrink**: −9% over 1000 Myr against −3…−4% on main (significant), and
  the improvement over #266 is moderate (see §1). Foundering (1.9 Gt/yr from continental
  crust, mostly 45–55 km columns) is the largest sink, but the ablations do not show that it
  alone sets the volume. Likely next suspects, not part of this issue: all mafic crust below
  the transition counts as eclogite denser than the mantle (plagioclase-rich granulite stays
  lighter; Jull & Kelemen 2001), and the steady geotherm's half-space term makes stretched
  continental lithosphere hot.
- **Felsic melt is mostly numerical churn** (5 Gt/yr, ~30% of the continental mass per Gyr
  moved up): lateral mixing re-fertilises the lower layer and melting drains it again. It
  conserves mass but keeps the lower layer more mafic (more of it founders), and its latent
  heat cools the Moho although the melt crystallises in the same column (which damps
  foundering). A per-layer depletion state would remove it; switching felsic melting off
  (fmelt0b) changes no headline number significantly.
- Removing crust from the base (foundering, subduction erosion, the cap) keeps the Moho
  temperature of the old, deeper base; it relaxes to the steady value of the thinner column
  with the lag. Defensible as hot asthenosphere replacing a delaminated root, but up to
  ~150 K too hot for subduction erosion.
- `thin_from_below` (subduction erosion, cap overflow) now removes the bottom layers' mafic-rich
  composition instead of the column mean: these sinks keep more felsic crust than on #266.
- The thermal time constant uses the crust thickness only (the lithosphere would give longer
  lags): the lag is on the short side.
- The deposit composition is one planet-wide mean per step (rivers mostly stay on their plate,
  so mafic sediment from arcs can end up on continental shelves).
- No magmatic heat from arcs and plumes (as on #266); their additions take the receiver's Moho
  temperature. The arc cumulate base can founder again where arcs thicken (#266 caveat).
- Absolute Moho temperatures mix by mass when columns of different thickness mix (an
  approximation of their heat content).
- The plume crust is underplated at the base (flood basalts on top are left out).
- Runtimes mix GitHub runners and tktie (±10%).
- Grid: ~110 km cells; a layer is a cell mean.

Independent evaluation: `evaluation.md` (its findings are taken into §1, §2, §4 and §8).
