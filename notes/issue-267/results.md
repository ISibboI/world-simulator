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
  different either). K stays 2 in this round; **superseded: K = 4 is the default since
  2026-12-10 (§9).**

## 2. What does what (ablations)

| | #266 | melt0 | fmelt0b | lag0b | **k2b** |
|---|---|---|---|---|---|
| eclogite foundering, Gt/yr | 2.79 | 1.43 | 2.39 | 2.18 | 2.09 |
| … from continental crust | 2.62 | 1.20 | 2.20 | 2.08 | 1.87 |
| felsic melt moved up, Gt/yr | – | 0 | 0 | 12.8 | 5.1 |
| tonalitic melt of foundering eclogite, Gt/yr | – | 0 | 0.29 | 0.73 | 0.14 |
| bottom layer felsic (continental) | – | 0.37 | 0.38 | 0.31 | 0.31 |
| Moho of continental crust > 50 km (log; biased low, see note) | (steady) | 701 °C | 765 °C | 1020 °C | 690 °C |
| thickest column (mean per dump) | 55.6 km | 67.2 | 66.5 | **58.9** | 66.4 |
| foundered by column thickness < 40/40–45/45–50/50–55/55–65/> 65 km, Gt/yr | – | .00/.12/.44/.48/.30/.09 | .00/.10/.58/.93/.65/.12 | .01/.14/.67/.40/.73/.22 | .01/.15/.65/.76/.44/.08 |

- Note (2026-12-10, `evaluation-k4.md`): the log's "Moho > 50 km" prints 0 °C when no cell is
  thicker than 50 km, and the per-seed means included those zeros, so the log row above is biased
  low (k2b: 690 °C from the log, 745 °C from the dumps). The comparison with lag0b keeps its
  direction; `tools/analyse.py` now skips the zeros.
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
| bottom layer felsic (log; dumps) | – | – | 0.31; 0.30 | ~~0.15~~; 0.29 |

- The continental felsic fraction rises from 0.63 to ~0.64 and then stays flat (#266: 0.68 and
  still rising). Most of #266's rise was the erosion artefact (below).
- The layers blur with time (upper 0.905 → 0.82, lower 0.20 → 0.31 for K = 2): lateral
  mixing and the merges to two layers diffuse the boundary. ~~K = 3 keeps a sharper base
  (0.15).~~ Correction (2026-12-10): the log divided the bottom layer's felsic mass by all mass
  below the top layer, which is biased low for K > 2; the dumps give 0.29 for K = 3 against 0.30
  for K = 2 (p = 0.55), no sharper base. The log is fixed (§9).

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

## 9. K = 4 default and per-layer depletion (Sebastian 2026-12-10)

Sebastian accepted the −9% shrinkage of this PR, made **K = 4 the default** and asked for a
**per-layer depletion state** against the felsic melt churn (§2, §8). Plan, review and revision:
`depletion-plan.md`, `depletion-plan-review.md`. Implemented (3994c72): each layer carries the
melt it has given up, `e`; its depletion `δ = e / (e + φ)` (φ its fertile felsic mass left) stops
a residue from melting again at the same temperature; fertile felsic material mixed in dilutes
δ, basalt or granulite do not. No latent cooling of the Moho any more for melt that
crystallises in the same column (both melts). Switch: `eclogite.depletion=0`.

Runs (8 seeds × 1000 Myr, same arguments as k2b, GitHub runners):

| name | code | what |
|---|---|---|
| **`k4d`** | **3994c72** | **the new default: K = 4, depletion** |
| `k4` | 3994c72, `eclogite.depletion=0` | K = 4 without depletion |
| `k2d` | 3994c72, `crust_layers=2` | K = 2 with the new code (separates K from the other changes) |

(Evaluated independently: `evaluation-k4.md`; its findings are taken in.) All three also lack the latent cooling, so k4/k4d against k2b mixes K with that change; k2d
separates them. Per-seed means over 500–1000 Myr (log snapshots; dumps for volume, area,
thickest column, bottom layer), mean over seeds. Tests: exact two-sided Mann–Whitney U and
Wilcoxon signed-rank paired by seed (`tools/metric_tests.py`, `tools/volume_tests.py`), given as
MW / paired p.

| | k2b (PR, K = 2) | k3b | k2d | k4 | **k4d** | main |
|---|---|---|---|---|---|---|
| **continental volume at 1000 Myr** | 4.76e5 (−8.8%) | 4.59e5 (−12.1%) | 4.67e5 (−10.7%) | 4.65e5 (−11.0%) | **4.63e5 (−11.4%)** | 5.05e5 (−3.4%) |
| continental volume 500–1000 | 4.79e5 | 4.69e5 | 4.77e5 | 4.70e5 | **4.69e5** | 5.01e5 |
| continental area (cells %) | 36.0 | 36.5 | 35.9 | 35.3 | **35.2** | 36.9 |
| land % (dumps) | 22.0 | 20.3 | 22.0 | 22.1 | **22.7** | 21.4 |
| **felsic melt moved up, Gt/yr** | 5.1 | 9.0 | 7.4 | 11.4 | **12.7** | – |
| … from fully mobile layers (m = 1) | – | – | 6.8 | 8.3 | **11.5** | – |
| foundering (all / continental), Gt/yr | 2.09 / 1.87 | 2.25 / 2.10 | 2.47 / 2.31 | 2.19 / 2.00 | **2.53 / 2.37** | 1.36 / – |
| tonalitic melt of foundering eclogite, Gt/yr | 0.14 | 0.16 | 0.33 | 0.20 | **0.33** | – |
| bottom layer felsic (dumps, by column mass) | 0.297 | 0.288 | 0.339 | 0.247 | **0.278** | – |
| bottom layer depletion δ (log) | – | – | 0.23 | 0.34 | **0.30** | – |
| Moho of continental crust > 50 km (dumps, unweighted) | 745 °C | 737 | 844 | 826 | **824** | – |
| thickest column | 66.4 km | 64.2 | 64.6 | 66.3 | **65.8** | 58.6 |
| runtime (GitHub) | 1270 s | 1236 | 1245 | 1196 | **1212** | 1112 |

Tests (MW / paired p):
- **Volume**: k4d against k2b 0.33 / 0.15 (500–1000) and 1.0 / 0.64 (1000 Myr); against k2d
  0.51 / 0.55; against k4 0.96 / 0.84; against main 0.007 / 0.008. Neither K = 4 nor the
  depletion changes the continental volume detectably: all layered variants stay at −9…−12%.
- **Felsic melt flux**: k4d against k4 0.88 / 0.84; against k2d 0.44 / 0.55; against k2b
  0.19 / 0.078. **The depletion does not reduce the churn.** The point estimates are higher with
  K = 4 (12.7 against 7.4 Gt/yr at K = 2 with the same code), but the flux is episodic (single
  100 Myr intervals 0–63 Gt/yr; one or two seeds with long hot orogens dominate each run), so
  no difference is significant.
- **Bottom layer felsic**: depletion keeps it more felsic (k4d 0.278 against k4 0.247,
  paired p = 0.008, the clean test; k2d 0.339 against k2b 0.297, p = 0.008, mixes depletion with
  the latent-heat change); K = 4 makes it more mafic than
  K = 2 (0.278 against 0.339, MW 0.015, paired 0.008, lower in all 8 seeds): with more layers the bottom one is a thinner, purer
  slice of the lower crust.
- **Moho of thick continental crust** (unweighted mean over the cells > 50 km): k2d 844 against
  k2b 745 °C (paired p = 0.023, MW 0.16), but k4 and k4d against k2b are not significant
  (paired 0.078, 0.74; three seeds +250…+300 K, the rest −10…−110 K). The mean follows how much
  young, thick crust a seed has; at a fixed thickness k2d is only ~20–60 K hotter than k2b
  (p 0.08–0.3). Attributing it to the removed latent cooling rests on the mechanism (it was the
  only direct coupling of melt to the Moho temperature), not on a decisive test.
- **Partly mobile flux**: depletion cuts the melt from layers with m < 1 from 3.0 (k4) to
  1.2 Gt/yr (k4d; MW 0.050, paired 0.016), the only significant effect of the depletion on the
  flux.
- Foundering, land, area, thickest column: no significant difference (p ≥ 0.28).

**Why the churn did not drop** (the review's prediction, B1): 90% of k4d's flux (11.5 of
12.7 Gt/yr) comes from fully mobile layers, whose middle is above solidus + range (800 °C).
There the rule takes all fertile felsic material at once, whatever the depletion (it is
mathematically inert at m = 1: a layer heated past 800 °C gives up everything, depletion only
defers it). What returns is most likely fertile upper-crust material carried down by lateral
mixing (the deforming sheet and crustal flow, active exactly in thick, hot crust),
relative-depth re-cutting and Ward merges; no diagnostic separates that from new fertile crust
underthrust at the base (which should melt), so this is the likely cause, not a measured one.
Depletion acts only on partly mobile layers (3.0 → 1.2 Gt/yr, significant). Other sources and
changes that push the other way:
- the latent cooling is gone, so thick crust is likely somewhat hotter at its base (see above;
  the old cooling, though not physical for melt crystallising in the same column, acted as a
  brake on this flux);
- with K = 4 there are more layer boundaries to blur, and the bottom layer is thinner, so its
  middle (by which it is judged) sits closer to the Moho and is hotter;
- foundering removes mafic mass from a residue and so raises its felsic fraction above the
  floor, creating up to ~0.5 Gt/yr of new fertile material (named in the plan review).
- A minor inconsistency, not the cause: extracting pure felsic lowers φ by only (1 − f_res) per
  unit, so a partly mobile layer converges to ~m·φ₀ / (1 − m·f_res) instead of m·φ₀ (+11–22%);
  irrelevant at m = 1.

So the churn is set by how fast mixing re-fertilises hot lower layers, a resolution effect, and
by how much of the crust counts as fully mobile. A depletion state cannot remove it. Options,
not done here (no tuning): switch felsic melting off (fmelt0b changed no headline number); make
the melting less complete above 800 °C (the literature puts the bulk of fluid-absent melting of
fertile crust at 800–950 °C, with 20–50% melt, not all of the fertile part at 800 °C; Clemens &
Vielzeuf 1987, Vielzeuf & Montel 1994, Patiño Douce & Harris 1998); or keep layer boundaries
sharper when columns mix.

**Runtime.** On GitHub runners k4d against k2d (the same code) 1212 against 1245 s (p = 0.30);
runner batches dominate (seeds 0–3 and 4–7 differ by 100–250 s in every run set). Local, back to
back on tktie (seed 0, 300 Myr, the same binary, `cores run 1`): K = 2 363 s and 304 s, K = 4
293 s and 310 s (order K2, K4, K2, K4; the first run probably met other load): +2% without the
first run, −10% with it. **No runtime cost of K = 4 detected** (resolution ~10%).

**Caveats.** The runs differ from k2b in two ways at once (latent heat and depletion); k2d
separates K but not those two. The depletion's bottom-layer effect is significant, its flux and
foundering effects are not. Columns are ~110 km cell means.

## 10. Partial melting of felsic crust (Sebastian 2026-12-11, option a)

§9 found that 90% of k4d's 12.7 Gt/yr felsic melt came from the rule that a layer whose middle is
above 800 °C gives up all its fertile felsic material at once; mixing brought fertile material
back into hot layers and the same material cycled again and again. Sebastian chose to replace it
with a temperature-dependent melt fraction. Plan: `plan-partial-melt.md`; evaluation:
`evaluation-pm.md`; tables: `table-pm.md`.

**What changed** (351b524, 6e14d71)
- **Melt fraction of fertile felsic crust** `F(T)`: 0 at or below 800 °C, 20% just above,
  linear to 50% at 950 °C, constant above (`eclogite.felsic_solidus` 800, `felsic_melting_range`
  150, new `felsic_melt_onset` 0.2 and `felsic_melt_fraction` 0.5). Fluid-absent (dehydration)
  melting: muscovite breakdown near 800 °C gives little melt, biotite breakdown the bulk, at
  ~850–875 °C in pelites (Vielzeuf & Holloway 1988, ~40% within 25 K at 1 GPa), ~950 °C in
  metagreywackes (Vielzeuf & Montel 1994), progressively to 975 °C in a plagioclase-poor pelite
  (Patiño Douce & Johnston 1991), ~20% at 825–900 and ~35% by 1000 °C in tonalite (Rutter &
  Wyllie 1988); synthesis Clemens & Vielzeuf 1987. **Linear, not stepped:** each rock melts in
  steps, but the steps lie at different temperatures for different rocks and pressures, and a
  layer is the mean of a ~110 km cell and kilometres of mixed rock, so their sum is a ramp.
- **What F is a fraction of:** a layer of felsic fraction `f` is read as fertile source rock (the
  felsic end member) mixed with refractory granulite at the floor `f_res` = 0.2, so its fertile
  source is `P = (f − f_res)/(1 − f_res)`. Moving melt up lowers `P` by exactly the mass moved, so
  `S = P + e` (e: melt already given up) is the source before melting. The layer gives up
  `max(0, F(T)·S − e)`, with the 1 Myr segregation time. At constant T it gives up `F·S` once and
  then nothing; it melts again only when hotter or when fertile material is mixed in. The
  depletion is now `D = e/(e + P)`, on the scale of F (k4d's `e/(e + φ)` read higher: its 0.30 is
  ~0.25 on the new scale). `eclogite.depletion=0` still drains every step.
- **Foundering does not refertilise** (evaluation finding, 6e14d71): removing mafic mass raised
  `P` on the composition scale; that rise is now recorded as extracted (refractory). Basalt mixed
  in lowers `P` (clamped at 0), which only suppresses melting.
- Log: the "> 50 km" Moho prints `none` when there is no such crust (it printed 0 °C, which
  `analyse.py` skipped but `metric_tests.py` averaged in — six such snapshots in k4d seeds 2, 4
  and 7; §9's 824 °C is the dump value and was not affected; both scripts now skip them); the
  cell count is shown. The second melt figure is now the melt from layers at the
  largest melt fraction (≥ 950 °C).

**Runs:** 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 100 --cell-dump` (as k4d),
GitHub runners: `pm` (351b524), **`pm2` (6e14d71, the PR's code)**. Per-seed means over
500–1000 Myr; exact two-sided Mann–Whitney U and Wilcoxon signed-rank paired by seed, and Holm's
correction over the ~25 metrics of a comparison (with 8 seeds the smallest paired p is 0.0078,
i.e. all seeds the same sign).

| | main | k4d (all at once) | pm | **pm2 (PR)** |
|---|---|---|---|---|
| **felsic melt moved up, Gt/yr** | – | 12.7 | 1.3 | **2.1** |
| … all-at-once part (k4d, ≥ 800 °C) / at F = 50% (pm, ≥ 950 °C) | – | 11.5 | 0.7 | **1.3** |
| … the rest (k4d 700–800 °C; pm 800–950 °C) | – | 1.2 | 0.7 | **0.7** |
| **continental volume at 1000 Myr** | −3.4% | −11.4% | −10.4% | **−9.8%** |
| felsic crystalline mass 0→1000 Myr (all crust) | (−5.0%)¹ | −6.5% | −6.8% | **−6.0%** |
| felsic fraction of continental crust | 0.608¹ | 0.651 | 0.630 | **0.645** |
| eclogite foundering, Gt/yr | 1.36 | 2.53 | 1.42 | **1.90** |
| bottom layer felsic (dumps; by its mass) | – | 0.28 (0.26) | 0.36 (0.31) | **0.40 (0.35)** |
| bottom layer depletion (log; new scale) | – | 0.30 (~0.25) | 0.14 | **0.33** |
| continental crust > 50 km, % of cells | 0.82 | 0.65 | 0.43 | **0.52** |
| > 60 km / > 70 km / at the 75 km cap, % of cells | 0.028 / 0.0003 / 0 | 0.034 / 0.007 / 0.003 | 0.010 / 0.001 / 0.0002 | **0.028 / 0.010 / 0.004** |
| thickest column, km | 58.6 | 65.8 | 61.9 | **66.0** |
| highest land, m | 2903 | 3374 | 3231 | **3573** |
| sea level (dry offset), m | 836 | 766 | 817 | **785** |
| land % | 21.4 | 22.6 | 18.9 | **22.7** |
| Moho of continental crust / of crust > 50 km, °C | – | 586 / 824 | 573 / 798 | **600 / 826** |
| runtime (GitHub), s | 1112 | 1212 | 1375 | **1349** |

¹ main has no felsic fraction; its figures are the continental-type share × 0.63, not strictly
comparable.

**Results**
- **The churn is gone.** Felsic melt falls from 12.7 to 2.1 Gt/yr (pm2; pm 1.3), lower in all 8
  seeds (paired p = 0.0078, MW 0.015; pm MW 0.005); both runs replicate it. The remaining flux is
  episodic (per seed 0.2–5.6 Gt/yr): seeds 1 and 6 carry most of it while they build hot thick
  crust, i.e. crust that is newly thickened and heated, which should melt. In the dumps the hot
  bottom layers sit at their melt fraction: of 65,419 bottom layers above 800 °C (pm2, 500–1000 Myr)
  59% have `D` within 0.05 of `F(T)`, 28% above it (cooled since), and of the 14% below it most
  are at the floor (nothing to melt); in k4d the same layers were drained to the floor every step.
- **Nothing else changed detectably against k4d** (pm2 against k4d, after Holm's correction only
  runtime survives; the flux drop is clear from its size and from all 8 seeds, even though its MW
  p = 0.015 does not survive a correction over 25 metrics): continental volume (−9.8% against −11.4%, p = 0.96/0.74), felsic mass and fraction,
  foundering (1.9 against 2.5, p = 0.57), land, relief, sea level, thickness statistics and Moho
  temperatures. The layered crust still loses more volume than main (−9.8% against −3.4%, MW 0.028,
  paired 0.055; the shrinkage accepted on 2026-12-10).
- **The bottom layer becomes more felsic** (0.40 against 0.28, all 8 seeds; MW 0.007). Mostly
  the two-end-member scale: melting moves pure felsic material, so the residue of a felsic layer
  keeps nearly its felsic fraction (50% melting of f = 0.9 leaves f ≈ 0.82; a real restite is a
  granulite of ~0.4–0.6 on this scale). Before, the all-at-once rule drove the residue to the floor.
  Earth's lower crust would be ~0.2–0.3 here, so the bottom layer is now somewhat too felsic. It
  does not reach the heat budget: the Moho temperature uses the column's bulk felsic fraction.
- **pm against pm2** (the foundering fix): the depletion of the bottom layer rises (0.14 → 0.33,
  as intended: residues of foundering count as refractory); the flux (1.3 → 2.1), foundering and
  land differ within noise (p ≥ 0.06). pm's lower land (18.9%) was noise: pm2 is back at 22.7%.
- **No plateau runaway** (#256/#260): crust > 60 km stays at ≤ 0.03% of the cells, > 70 km at
  0.01% (a few cells), the thickest column at 66 km (k4d 66, main 59). Hot thick plateaus come and
  go in all variants (pm seed 6: 2211 cells > 50 km at 1000 Myr, Moho 1112 °C; k4d seed 1: 1156
  cells at 800 Myr; main seed 1: 1030 cells), so they are not caused by this change; Moho
  temperatures above ~1100 °C under thick crust are a pre-existing issue of the Moho temperature
  model.
- **Runtime: no cost.** GitHub 1349 against 1212 s (+11%, all seeds), but that is a runner batch
  effect: local, back to back, the same seed (0, 300 Myr, one core each, run side by side): pm 303.8
  and 383.8 s against k4d 303.1 and 380.4 s (+0.2%, +0.9%).

**Caveats**
- 20% at 800 °C is at the upper end of the literature for crust as a whole (muscovite melting
  gives ~5–15% in pelites, little in greywackes and tonalites before biotite breaks down at
  ≳ 850 °C); the jump at 800 °C also releases a burst when a layer's middle crosses 800 °C by a
  change of the layer geometry (a vertical-resolution effect of 4 layers, bounded by F·S). Kept as
  set by Sebastian. Migmatites retain ~5–10% of their melt (not modelled).
- The residue keeps a felsic composition (above). A fix would need a restite composition (a third
  end member or a separate refractory felsic quantity, which would also make the foundering
  bookkeeping exact).
- Lateral mixing by relative depth can still carry fertile material into hot lower layers; it is
  no longer amplified (each portion melts once per temperature) but not separately measured.
- Columns are ~110 km cell means; layer temperatures are judged at their middle on a linear
  geotherm.

## 11. Restite per layer, melt onset 10% (Sebastian 2026-12-11)

Sebastian decided: track the restite per layer, so that melting leaves a residue of the right
composition, make the foundering bookkeeping exact, and start the melt fraction at 10% at
800 °C. Plan (with its review): `plan-restite.md`; evaluation: `evaluation-rs.md`; tables:
`table-rs.md`.

**What changed** (bce6bd6)
- **Each layer carries its restite** `r` (part of its felsic fraction `f`) and the melt its
  restite has given up `e` (degree `D = e/(r + e)`); `f − r` is fertile felsic material. All
  extensive, carried by mixing, merges (Ward's criterion now in the felsic and restite
  fractions), placements and removal exactly like the felsic mass.
- **Melting** (`Layers::melt`): the share `1 − e^{−dt/t_seg}` of the fertile material is
  processed per step; of `q` processed, `F q` melts and `(1 − F) q` stays as restite of degree
  `F`; the restite gives up `max(0, F(r + e) − e)` more, i.e. only when heated past the
  temperature it last melted at. The melt rises into the top layer as fertile material.
  Literature: fluid-absent melts are granitic (~70–75 wt% SiO₂, little Fe–Mg; Clemens &
  Vielzeuf 1987; Vielzeuf & Holloway 1988; Patiño Douce & Johnston 1991; Vielzeuf & Montel 1994);
  residues are granulites (garnet ± sillimanite/kyanite or orthopyroxene, plagioclase, quartz),
  by mass balance ~61–64 wt% SiO₂ and Fe–Mg-rich.
- **How restite maps onto the model:** it counts as **felsic** for the classification, the
  felsic budget and the radiogenic heat (the melt carried its K, U, Th up within the same
  column, and the model's heat reads the column's bulk felsic mass), it **does not founder**
  (quartz- and plagioclase-bearing restites stay at or below mantle density; Jull & Kelemen
  2001, Behn & Kelemen 2006, Hacker et al. 2011), density is not composition-dependent in this
  model, and eroded restite becomes fertile sediment again (weathering rehydrates it; it does
  not regain its K, named).
- **Foundering is exact:** it removes mafic mass only and leaves the fertile material, the
  restite and `e` as they are, so it cannot make a layer fertile. The `f_res` floor, the
  `eclogite.residual_felsic` parameter, the 6e14d71 patch and the `eclogite.depletion` switch
  (with no memory it would have drained the start granulite) are gone.
- **Refractory crust by construction:** the start continents' lower layer and the lower part of
  arc crust (`Layers::differentiated`: cumulates of 0.2) have their felsic part as restite at
  degree 0.5 (`REFRACTORY_DEGREE`, the default largest melt fraction), so they never melt on
  the curve (they do if `felsic_melt_fraction` is raised above 0.5).
- **Melt fraction:** `felsic_melt_onset` 0.1 (was 0.2): 10% just above 800 °C, linear to 50% at
  950 °C.
- Log: bottom-layer restite, the restite's degree, the melt from restite; dump: `bottom_restite`,
  `layer_parts` (per layer share:felsic:restite:extracted); viewer "Crust layers" row shows the
  bottom layer's restite; history codec **v22** on this branch (main is at v22 too, so a merge
  with main needs renumbering to v23); state hash includes the restite.
- Tests: conservation of mass, felsic, restite and extracted melt through random mixing,
  placements, merges, erosion, thinning from below, foundering and melting
  (`restite_and_extracted_melt_are_conserved`); the residue after melting (`melting_leaves_restite`,
  `hot_layer_gives_up_its_melt_fraction_once`: a fertile layer of 0.9 at ≥ 950 °C ends as
  0.55 of its mass, all its felsic part restite of degree 0.5); no re-fertilisation
  (`foundering_and_basalt_do_not_refertilise`, `depleted_layers_do_not_melt_again`); the onset
  (`felsic_melt_fraction_curve`: 0.1 just above 800 °C, 0.3 at 875 °C); the refractory start
  crust (`refractory_granulite_does_not_melt`); metasediment taken from the fertile part.

**Run `rs`:** 8 seeds × 1000 Myr as pm2 (`--duration 1000 --snapshot-interval 100
--cell-dump`, GitHub runners), compared with pm2, k4d and main; per-seed means 500–1000 Myr,
exact Mann–Whitney U and Wilcoxon paired by seed, Holm over the ~25 metrics.

| | main | k4d | pm2 | **rs** |
|---|---|---|---|---|
| felsic melt moved up, Gt/yr | – | 12.7 | 2.08 | **2.08** |
| … at the largest melt fraction (≥ 950 °C) | – | – | 1.34 | **1.11** |
| … from restite melting again | – | – | – | **0.37** |
| continental volume at 1000 Myr | −3.4% | −11.4% | −9.8% | **−10.5%** |
| felsic fraction of continental crust | 0.608¹ | 0.651 | 0.645 | **0.642** |
| eclogite foundering, Gt/yr | 1.36 | 2.53 | 1.90 | **1.79** |
| bottom layer felsic (dumps; by its mass) | – | 0.28 (0.26) | 0.40 (0.35) | **0.40 (0.34)** |
| … of it restite / fertile (by mass) | – | – | – | **0.27 / 0.07** |
| bottom layer silica index (by mass) | – | – | – | **0.25–0.34**² |
| layers 1–4 of 4: felsic / restite | – | – | – | **0.81/0.11, 0.59/0.29, 0.53/0.33, 0.39/0.29** |
| restite in continental crust (0 / 500 / 1000 Myr) | – | – | – | **0.078 / 0.18 / 0.23** |
| continental crust > 50 km, % of cells | 0.82 | 0.65 | 0.52 | **0.40** |
| > 60 / > 70 km / at the 75 km cap, % of cells | 0.028 / 0.0003 / 0 | 0.034 / 0.007 / 0.003 | 0.028 / 0.010 / 0.004 | **0.018 / 0.005 / 0.001** |
| thickest column, km | 58.6 | 65.8 | 66.0 | **64.3** |
| plateau episodes: seeds with > 500 cells > 50 km in a dump | 8 | 4 | 5 | **6** |
| highest land, m | 2903 | 3374 | 3573 | **3437** |
| sea level (dry offset), m | 836 | 766 | 785 | **787** |
| land % | 21.4 | 22.6 | 22.7 | **21.8** |
| Moho of continental crust / of crust > 50 km, °C | – | 586 / 824 | 600 / 826 | **586 / 811** |
| runtime (GitHub), s | 1112 | 1212 | 1349 | **1340** |

¹ main has no felsic fraction (continental-type share × 0.63). ² Silica index: fertile felsic
at 1, mafic at 0, restite at its mass-balance silica for its degree (source 66.6 wt% SiO₂, melt
72.5); it scores the start granulite (which stands for 0.2 on the silica scale) at 0.13, so
0.25 is a lower bound and the felsic fraction 0.34 an upper bound.

**Results**
- **The residue is now labelled; the composition the model uses did not change.** The bottom
  layer is still 0.40 felsic (0.34 by mass, pm2 0.35, p = 0.96), but about 80% of that is now
  restite (0.27) and only 0.07 fertile. On a silica scale it is 0.25–0.34, at or somewhat above
  Earth-like lower crust (~0.2–0.3). The rest of the gap to Rudnick & Gao's 0.2 is the absence of
  mafic material, not the residue: a felsic restite is intermediate in silica (~61–64 wt%) and
  cannot make a lower crust of 53 wt% by itself. Since restite counts as felsic for density,
  heat and foundering (by physics, above), nothing else reads the label except melting and the
  merge order.
- **Nothing physical changed detectably against pm2.** Melt flux (2.08 against 2.08 Gt/yr,
  p = 0.65), volume, felsic fraction, foundering, land, relief, sea level, thickness
  statistics (> 70 km 0.005% against 0.010%, p = 0.13; at the cap 0.001% against 0.004%,
  p = 0.13), plateau episodes and Moho temperatures are within noise; after Holm only the
  bottom-layer "depletion" differs (0.47 against 0.33), a change of definition (it now includes
  the start granulite at 0.5 by construction). The power is low: per-seed trajectories
  decorrelate between the codes (seed 6's melt 5.6 → 2.0 Gt/yr, seed 4's 2.3 → 4.1), so the
  smallest detectable change in the flux is about ±100%. Main still keeps more volume
  (−3.4% against −10.5%, MW 0.007).
- **Two changes are confounded:** the lower onset (less melt at 800–950 °C) and dropping the
  floor (all felsic material of a mixed layer fertile, more melt) pull in opposite directions;
  the net flux is unchanged. 0.37 Gt/yr (18%) of the melt is restite melting again when heated.
- **Restite accumulates:** 0.078 of continental mass at the start (the start granulite), 0.18
  at 500 Myr, 0.23 at 1000 Myr, still rising but slower — about a third of the felsic-derived
  material. It lumps the start granulite (≤ 0.078), the felsic part of arc cumulates (refractory
  by construction; ~25% of the production by a rough estimate) and true melt residue (roughly
  10–15% of continental mass, the high end of plausible for crust that is hot and reworked).
  Stacking and merges bring ~0.10 restite into the top layer (which stands for upper and middle
  crust, ~45% of the mass), where it never melts.
- **Runtime:** unchanged (GitHub 1340 against 1349 s; runner batches vary).

**Caveats**
- One degree per layer for all its restite (conservative: never more melt than separately
  tracked restites); the start granulite at degree 0.5 suppresses the remelting of new restite
  mixed into the same layer below 950 °C.
- Arc cumulates are refractory by construction, so their dehydration melting (amphibolite →
  tonalite, 850–1000 °C; Rapp & Watson 1995) is not a source of felsic melt here (only
  foundering eclogite melts).
- Heat counts restite as felsic with a fixed depth profile, so melt moving up never cools the
  Moho (the stabilising effect of differentiation is missing; pre-existing).
- No global restite ledger; conservation is verified by unit tests.
- Columns are ~110 km cell means; layer temperatures at their middle on a linear geotherm.

## 12. Re-run after the merge with main (#269's hot early mantle; Sebastian 2026-12-12)

Main (e752a0b, with #269: mantle potential temperature 1550 °C at epoch 0, crust and mantle
radiogenic heat decaying from 3.70× today's at 4.0 Ga) was merged into #266 (6aa63d2) and #270
(206250c, codec v23). All tables above predate it. Evaluation: `evaluation-merged.md`; tables:
`table-merged.md`.

**Runs:** 8 seeds × 1000 Myr as rs (`--duration 1000 --snapshot-interval 100 --cell-dump`,
GitHub runners): **mg** = 206250c (#270 merged), **bm** = 6aa63d2 (#266 merged with main, the
baseline), **main-mm** = e752a0b (main now), against the pre-merge **rs** (bce6bd6) and the old
main of §11. For the hot early phase, 8 seeds × 300 Myr with snapshots and dumps every 25 Myr
(`mg-early`, `bm-early`, `rs-early`; same state hashes as the long runs at the shared
snapshots). Per-seed means over 500–1000 Myr, exact Mann–Whitney U and Wilcoxon paired by
seed, Holm over the metrics of one comparison (tools: `metric_tests.py`, `volume_tests.py`,
`analyse.py`, `restite_extra.py`, `early_phase.py`). No code changed: no merge bug was found.

| 500–1000 Myr | old main | main-mm | bm (#266+main) | rs (#270 before) | **mg (#270 after)** |
|---|---|---|---|---|---|
| felsic melt moved up, Gt/yr | – | – | – | 2.08 | **4.01** |
| … at the largest melt fraction / from restite | – | – | – | 1.11 / 0.37 | **3.07 / 0.71** |
| tonalite from foundering eclogite ("mafic melt"), Gt/yr | – | – | – | 0.19 | **0.77** |
| continental volume at 1000 Myr | −3.4% | −1.8% | −5.1% | −10.5% | **+0.7%** |
| felsic fraction of continental crust | 0.608¹ | 0.573¹ | 0.610 | 0.642 | **0.590** |
| eclogite foundering (of it continental), Gt/yr | 1.36 | 3.56 | 3.82 (2.47) | 1.79 (1.70) | **3.41 (2.42)** |
| bottom layer felsic (dumps; by its mass) | – | – | – | 0.40 (0.34) | **0.42 (0.41)** |
| … of it restite / fertile (by mass) | – | – | – | 0.27 / 0.07 | **0.39 / 0.03** |
| bottom layer silica index (by mass) | – | – | – | 0.25 | **0.28** (seeds 0.18–0.38) |
| restite in continental crust (0 / 500 / 1000 Myr) | – | – | – | 0.078 / 0.18 / 0.23 | **0.078 / 0.27 / 0.33** |
| top layer felsic at 1000 Myr | – | – | – | 0.81 | **0.75** |
| continental crust > 50 / > 60 km, % of cells | 0.82 / 0.028 | 0.86 / 0.033 | 0.45 / 0.009 | 0.40 / 0.018 | **0.81 / 0.014** |
| > 70 km / at the 75 km cap, % of cells | 0.0003 / 0 | 0.0001 / 0 | 0 / 0 | 0.005 / 0.001 | **0.005 / 0.001** |
| thickest column, km | 58.6 | 58.2 | 55.6 | 64.3 | **66.4** |
| plateau episodes: seeds with > 500 cells > 50 km | 8 | 8 | 7 | 6 | **8** |
| highest land, m | 2903 | 2237 | 2452 | 3437 | **2882** |
| sea level (dry offset), m | 836 | 1216 | 1217 | 787 | **1247** |
| land % | 21.4 | 18.8 | 21.2 | 21.8 | **19.4** |
| Moho of continental crust / of crust > 50 km, °C | – | – | – | 586 / 811 | **909 / 1176** |
| carbon closure residual, mol (snapshots with a ledger residual) | 1.3e8 (0) | 1.5e8 (0) | 1.5e8 (0) | 1.3e8 (0) | **1.7e8 (0)** |
| runtime (GitHub), s | 1112 | 1173 | 1360 | 1340 | **1429** |

¹ main has no felsic fraction (continental-type share × 0.63).

**Hot early phase (0–300 Myr, mg-early; rs-early and bm-early in `table-merged.md`)**

| t, Myr | 25 | 100 | 200 | 300 | (400) | (1000) |
|---|---|---|---|---|---|---|
| T_p, °C | 1551 | 1550 | 1547 | 1542 | 1538 | 1502 |
| Moho of continental crust, °C (rs) | 873 (512) | 971 (536) | 955 (544) | 988 (583) | 1027 | 827 |
| Moho of crust > 50 km, °C (rs) | 1031 (662) | 1222 (719) | 1257 (812) | 1284 (887) | 1316 | 1092 |
| felsic melt moved up, Gt/yr (rs) | 2.2 (0.0) | 4.5 (0.6) | 6.4 (1.8) | 9.9 (3.8) | 9.3² | 2.5² |
| tonalite from foundering eclogite, Gt/yr | 0.17 | 0.69 | 1.59 | 2.69 | 1.74² | 0.61² |
| eclogite foundering, Gt/yr (bm, rs) | 0.9 (0.6, 0.04) | 1.7 (3.3, 1.2) | 4.2 (5.7, 3.0) | 5.8 (9.5, 3.8) | 5.0² | 3.2² |
| continental volume vs t = 0 (bm, rs) | −0.1% | −1.3% (−1.6, −1.6) | −0.9% (−2.2, −3.7) | −0.6% (−3.5, −6.3) | −0.8% | +0.7% |
| bottom layer restite (cont., log) | 0.20 | 0.21 | 0.23 | 0.27 | 0.32 | 0.40 |

² From the 1000 Myr runs (rates over the last 100 Myr).

**Results**
- **The merge changed the thermal regime, not the mechanics.** All differences from rs that
  survive Holm are the Moho temperatures (+320 K for continental crust, +370 K for thick crust),
  the melt at the largest melt fraction, the tonalite from foundering eclogite, the bottom
  layer's fertile share, the felsic fraction, the volume and the sea level (main's). Against its
  own baseline (bm) #270 differs as before the merge: thicker columns (66 against 56 km;
  > 70 km 0.005% against 0) and more volume (+6%); foundering is the same (3.4 against 3.8
  Gt/yr, p = 0.65).
- **Where the heat comes from:** for 35 km of continental crust at 4.0 Ga the steady geotherm
  gives 10 + 483 K (basal heat flow scaled with T_p 1550 °C) + 422 K (crustal heat, 3.70×
  today's 114 K) ≈ 915 °C, as logged (873–971 °C); before the merge 10 + 420 + 114 ≈ 544 °C
  (logged 536 °C). The crustal heat factor is the larger part (+310 K), the mantle +60 K. The
  implied surface heat flow of normal continental crust is ~150 mW/m² at 4.0 Ga and ~110 at
  3.0 Ga.
- **The early phase is a self-limiting differentiation pulse, not a runaway.** Felsic melting
  rises to ~9–10 Gt/yr at 300–400 Myr and falls to 2.5 Gt/yr by 1000 Myr as the lower crust
  runs out of fertile material (bottom layer fertile 0.03, restite 0.20 → 0.40) and the heat
  decays. About 30% of the continental mass passes once through melt in 1 Gyr (13% before the
  merge). Foundering grows to 5–6 Gt/yr at 250–400 Myr and settles at ~3.4; the foundered
  eclogite gives back up to 2.7 Gt/yr of tonalite (~1 km³/yr, TTG-like: Rapp & Watson 1995;
  delamination-driven TTG recycling, Johnson et al. 2014). The volume does not collapse
  (−1.3% at worst at 100 Myr, largest drop of any seed in 25 Myr 1.5%, less than rs's 2.4% and
  bm's 2.0%) and ends +0.7% — #270 now keeps more continental volume than bm, main and old
  main. No plateau runaway: > 70 km stays ≤ 0.005% of cells, at the cap ≤ 0.002%.
- **But the temperatures are at or above the hot end.** A continental Moho of 870–1030 °C
  averaged over all continental crust for 600 Myr (and 1150–1320 °C under crust > 50 km) means
  granulite-to-UHT conditions in the whole lower crust, not only in orogens; Archean granulite
  terranes record mostly 750–950 °C, UHT only locally. Two missing processes would buffer it:
  (1) the heat-producing elements go up with the felsic melt (the heat here reads the column's
  bulk felsic mass with a fixed depth profile), which cools the Moho as crust differentiates
  (Sandiford & McLaren 2002; the stabilising mechanism of cratons); (2) the melt's latent and
  advected heat. In addition, main's crustal heat (#269) applies the bulk silicate Earth's
  factor 3.70 to crust of today's heat production (0.9 µW/m³ → 3.3 µW/m³ at 4.0 Ga); Archean
  provinces have ~0.5–0.6 µW/m³ today (Jaupart & Mareschal), ~1.2–1.5 µW/m³ at 3 Ga. Above
  950 °C the model's melt fraction stays at 0.5 and degree-0.5 restite does not melt further,
  so the hottest columns melt less than real crust would (they would be buffered by melting).
- **Restite:** a third of continental crust (0.33 by mass) is restite at 1000 Myr (half of its
  felsic part); the bottom layer is 0.41 felsic by mass, 0.39 of it restite, silica index 0.28
  — at the top edge of the accepted 0.34–0.40, still an Earth-like silica level. The top layer
  becomes less felsic (0.75 against 0.81) because more tonalite from foundering eclogite and
  more restite are stacked into it.
- **Conservation:** carbon closure ~1e8 mol, no snapshot with a crust-ledger residual ≥ 0.005
  Gt/yr, as before. Runtime +7% against rs (n.s.).

**Caveats**
- Grid: Moho temperatures are cell means of ~110 km columns on a steady geotherm with a lag;
  thick-crust statistics rest on 0.4–2% of the cells.
- The early-phase rates are averages over 25 Myr snapshots; the 1000 Myr runs average over 100
  Myr (consistent: identical state hashes).
- The heat model is shared by bm and main: the high temperatures are not specific to #270, but
  #270 is where they turn into melt.
