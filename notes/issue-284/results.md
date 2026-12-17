# #284: heat-aware crust layer merges — results

Plan: [plan.md](plan.md), plan review: [review-plan.md](review-plan.md), independent evaluation:
[evaluation.md](evaluation.md), full metric table: [tests.txt](tests.txt), tools: [tools/](tools/).

## 1. What changed

- Ward's merge criterion compares a third coordinate, the layer's **heat anomaly**
  `η = h − f`: its felsic heat production per unit mass in units of new felsic crust's
  (`h = Σ wⱼ eⱼ`, element weights = their share of the crust's heat at the run time), less that of
  fertile new crust of its felsic fraction. η = 0 where the heat follows the composition, so the
  criterion is then exactly #282's; melt-enriched layers have η > 0, depleted restite and the
  refractory lower layer η < 0. Same scale as f and r, no fitted weight.
- Every merging path gets it (`layers::Merging { k, heat_weights }` replaces the bare `k`;
  placements, mixing by relative depth, the 8-layer mixing accumulator, gap healing, rifts, plate
  merges, crustal flow, the sheet, underplating, metamorphism).
- Switch `thermal.heat_aware_merges` (default on; only with `thermal.crust_heat_layers`).
- Diagnostic log line "crust layer merges": layers per continental column, the bottom layer's
  felsic, restite fraction and depletion, the heat-aware merges since the last log and the share
  whose pair the heat changed.
- No new state, no codec change.

## 2. Runs

8 seeds × 1000 Myr, barren default, `--duration 1000 --snapshot-interval 100 --cell-dump`:
**ref** = main b4b1c64 (#282 merged), **ham** = 9976eee. Early phase: 8 seeds × 300 Myr at 25 Myr
snapshots (ref-early, ham-early). Per-seed means over 500–1000 Myr, MW and Wilcoxon paired by
seed, Holm over 50 metrics (#278's `metrics278.py`); per-seed differences with
[tools/series284.py](tools/series284.py).

**Bit for bit** (state hashes, seeds 0 and 1, every 25 Myr to 100 Myr): `heat_aware_merges=0` =
main; `crust_heat_layers=0` = main with the same; `heat_aware_merges=0 crust_layers=2` = main with
`crust_layers=2`. All identical.

## 3. Key numbers (500–1000 Myr; ham − ref paired by seed: Hodges–Lehmann and exact 95% CI)

| | ref (main) | ham | HL [95% CI] | seeds up | p (paired) |
|---|---|---|---|---|---|
| Moho of continental crust, °C (log) | 1046 | 1084 | +16 [−39, +161] | 4/8 | 0.31 |
| … dumps | 1008 | 1060 | | | 0.25 |
| Moho of crust > 50 km, °C | 1248 | 1251 | | | 0.55 |
| heat production top / bottom layer | 4.09 | 4.03 | +0.06 [−1.0, +0.7] | 5/8 | 0.84 |
| bottom layer heat production, µW/m³ | 0.390 | 0.397 | −0.025 [−0.10, +0.14] | 2/8 | 0.64 |
| continental surface heat flow, mW/m² | 85.4 | 86.4 | +0.6 [−2.6, +5.0] | 4/8 | 0.64 |
| felsic melt moved up, Gt/yr | 5.37 | 5.11 | −0.32 [−2.5, +2.3] | 4/8 | 0.64 |
| … from restite | 1.27 | 1.19 | | | 0.55 |
| melt's heat per mass vs new crust | 2.30 | 2.21 | | | 0.15 |
| eclogite foundering (continental), Gt/yr | 6.44 (4.60) | 6.37 (4.61) | | | 0.95 |
| bottom layer felsic / restite | 0.470 / 0.456 | 0.485 / 0.472 | | | 0.74 / 0.95 |
| T_p, °C | 1591 | 1591 | | | 1 |
| land %, sea level (m) | 25.4, 1267 | 26.2, 1192 | | | 0.55, 0.11 |
| heat flow elsewhere (dumps), mW/m² | 116.3 | 111.4 | | 0/8 | 0.008 (Holm n.s.) |
| merges whose pair the heat changed | – | 3% (25 Myr) → 10% (1000 Myr) | | | |
| runtime, s (GitHub; local seed 0, 100 Myr) | 2060; 150.9 | 2127; 147.8 | | | 0.31 |

Nothing is Holm-significant. Budget closure as main: carbon closure ≤ 3e-14 of the reservoirs,
sea-level "unexplained" 0.0000 m, deformation ledger ≤ 2e-6 Gt, crust radiogenic 11.95 vs 11.96 TW.

**Early phase** (before the trajectories diverge): continental Moho 754/753, 822/821, 865/864,
891/888 °C at 25/50/75/100 Myr (ref/ham); over 25–100 Myr −1.4 K (CI −4.4 to +1.8). Cell by cell
at 25 Myr, columns of identical thickness and composition but different layering: −0.3 K on
average, ~90% unchanged at 0.1 K (evaluation §2). Over 100–300 Myr: −2.4 K, 4/8 up.

## 4. Findings

1. **The rule acts as designed.** It changes 3–10% of the merges, more as the crust
   differentiates; conservation holds; the switch off reproduces main bit for bit; runtime is
   unchanged.
2. **It has no measurable thermal effect.** The direct effect on the continental Moho is
   0.1–1 K (cooler, as intended). The late +38 K mean is chaos: seed 7 (+271 K) lost a third of its
   continental area in the ham run, an unrelated tectonic history; without it +5 K. Per-seed late
   differences have SD ≈ 107 K, 2–3 orders of magnitude above the direct effect; no feasible
   number of seeds resolves it.
3. **Why so small** (evaluation §5): the model concentrates each layer's heat towards the layer's
   top with the column's decay length (~11 km, comparable to a layer). So a merge warms the Moho
   only when the upper layer produces > ~2.5× the lower one; otherwise one thick layer has a
   *shallower* heat centroid than two thin ones and the merge cools. Merge errors have both signs
   and largely cancel (plan §1's +22 K is ~+7.5 K with the model's profile). The restite
   coordinate already kept depleted and fertile layers apart; metasediment returns with h = f
   (#285).
4. **#282's warm lower crust does not come from merges.** It comes from burial of fertile and
   enriched material by tectonics (#278 results §4.2), which the merge rule does not touch.
5. The top layer's share of the felsic heat and the top/bottom ratio are not good evidence under a
   changed merge rule: heat-aware merges keep the top layer thinner (8/8 seeds −0.01 at 25 Myr),
   which lowers its share without moving heat.
6. Oceanic ("elsewhere") heat flow is lower in all 8 seeds (−4%) only at 800–1000 Myr, mixed
   before; the rule acts only on continental layers. Most likely chance among 50 metrics plus
   autocorrelation; 8 more seeds would check it.

## 5. Caveats

- Main itself runs hot in these runs: continental Moho 1046 °C, T_p 1591 °C, felsic melt
  5.4 Gt/yr at 500–1000 Myr, against #282's own runs before its merge with #275 (830 °C, 1560 °C,
  3.4 Gt/yr, at b09f4dc). The code between those runs and main differs by the merge of #275
  (megathrust coupling), so the shift most likely comes from there; not part of this issue, but
  the relevant context for the warm lower crust.
- 1000 Myr from 4.0 Ga does not reach 2.8 Ga, so the old-versus-new-crust part of η
  (`rescale_elements`) is unit-tested only.
- Grid: Moho values are means over ~110 km cells; crust > 50 km is ~5% of the cells.
