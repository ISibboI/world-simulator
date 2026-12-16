# #284 results evaluation

An independent evaluator (fresh subagent) analysed the runs from the data and the code, without
my conclusions; read-only. Its scripts are in [tools/](tools/) (`cellcmp*.py`, `perseed.py`,
`logts.py`, `stats.py`, `topshare.py`; they read `agent-scratch/runs/` of the issue-284 worktree,
path at their top). Results: [results.md](results.md).

## Bottom line

- **The mechanism works.** The heat-aware criterion changes which pair merges in 3–5% of merges
  early on and ~10% late (log line "crust layer merges": 0.031 at 25 Myr, 0.047 at 100, 0.086 at
  500, 0.10 at 1000 Myr). Conservation holds; the switch off reproduces main exactly.
- **The intended thermal effect is not measurable.** The direct effect on the continental Moho
  is below 1 K. The late +38.6 K is trajectory chaos carried by one outlier seed.
- **#282's warm lower crust is not caused by merges.** Nothing else moves implausibly.

## 1. Effect sizes, 500–1000 Myr, paired by seed (ham − ref)

Bootstrap 95% intervals on the mean, HL = Hodges–Lehmann, exact Wilcoxon p.

| metric | mean [95% CI] | median / HL | seeds up | p | without seed 7 |
|---|---|---|---|---|---|
| Moho, continental (log), °C | +38.6 [−23, +116] | +9 / +16 | 4/8 | 0.31 | +5.4 |
| felsic melt, Gt/yr | −0.26 [−1.7, +1.3] | −0.29 / −0.32 | 4/8 | 0.64 | −0.89 |
| continental heat flow, mW/m² | +1.0 [−1.4, +3.9] | +0.13 / +0.56 | 4/8 | 0.64 | −0.1 |
| bottom layer heat production, µW/m³ | +0.006 [−0.075, +0.107] | −0.032 / −0.025 | 2/8 | 0.64 | −0.035 |
| top/bottom heat production | −0.06 [−0.70, +0.51] | +0.17 / +0.06 | 5/8 | 0.84 | +0.19 |
| bottom layer felsic fraction | +0.015 [−0.07, +0.12] | −0.004 | 3/8 | 0.74 | −0.027 |
| heat flow other (dumps), mW/m² | −4.9 [−6.2, −3.5] | −5.75 / −5.0 | 0/8 | 0.008 | −4.8 |
| continental cells, % | −2.5 [−5.0, −0.3] | −1.75 | 3/8 | 0.15 | −1.5 |

- Seed 7 is the outlier (+271 K Moho, +4.2 Gt/yr melt, +9 mW/m², −9.3 points of continental
  cells): in the branch run it lost a third of its continental area, so its crust is thicker and
  hotter. Divergence, not the merge rule; it already dominates 100–300 Myr (+5.8 Gt/yr melt).
- Nothing survives Holm over the 50 metrics ([tests.txt](tests.txt)).
- Budget closure clean in both: carbon closure ≤ 3e-14 of the reservoirs, sea-level
  "unexplained" 0.0000 m, deformation ledger |residual| ≤ 2e-6 Gt, crust radiogenic 11.95 vs
  11.96 TW.
- Runtime (GitHub) +67 s (+3%, p 0.31): seeds 0–3 faster, 4–7 slower, a runner split.

## 2. Chaos versus direct effect

Cell-by-cell comparison of the dumps at 25 Myr, before the trajectories diverge: continental
columns with identical thickness and felsic fraction but different layering, 600–3500 cells per
seed. Their Moho changes by −0.32 K on average (per seed −1.8 to +0.05 K); ~90% do not change at
the dumps' 0.1 K. At 50 Myr: +0.14 K. Log Moho over 25–100 Myr: −1.4 K (95% CI −4.4 to +1.8,
2/8 up, p 0.46). So the direct effect is 0.1–1 K, cooler as intended but tiny. By 100 Myr
2800–6500 cells per seed have another crust class and per-seed Moho differences reach ±70 K; late
per-seed differences have SD ≈ 107 K, two to three orders of magnitude above the direct effect.
No feasible number of seeds resolves it.

## 3. Suspicious items

- **Heat flow other 0/8 up (−4%)**: most likely chance plus autocorrelation. The rule acts only on
  continental layers; the per-snapshot difference is +0.1, +3.3, +1.3, +0.9, −1.2, +1.0 at
  100–600 Myr and turns 7/8–8/8 negative only at 800–1000 Myr; single seeds differ by −8 mW/m²
  already at 50 Myr (divergence). One p ≈ 0.008 among 50 metrics is expected at ~30%. Mean ocean
  age is older late in the branch (+9 to +14 Myr) but mixed across seeds; plate speed is 0/8 lower
  at 500–600 Myr, the same kind of late coincidence. 8 more seeds would settle it.
- **Top layer share of felsic heat drops systematically** (8/8 seeds at 25 and 50 Myr, −0.01;
  −0.029 late), but it is geometry: with the heat anomaly in the criterion the top layer stays
  thinner (`upper_share` 0.02–0.04 lower in the affected cells at 25 Myr). A thinner top layer
  holds a smaller share of the heat without heat moving; ∫zH (the Moho) barely changes. The top
  share and top/bottom ratio are not evidence either way under a changed merge rule.
- **Bottom-layer composition**: felsic and restite fraction identical within 0.004 up to 100 Myr,
  +0.005 to +0.009 at 100–400 Myr (mostly seed 7's extra melting), +0.015 late (p 0.74–0.95). No
  visible blurring of the compositional stratification.
- The changed-pair share grows smoothly with differentiation (3% → 10%), as expected.

## 4. Bit-for-bit hashes: verified

hash-off (heat_aware_merges=0) = ref-early (main) at 0–100 Myr, seeds 0 and 1; hash-layers0 =
hash-layers0-base; hash-k2 (heat_aware_merges=0, crust_layers=2) = hash-k2-base (crust_layers=2,
main). Determinism across machines: the 100 Myr hashes of ref equal ref-early and of ham equal
ham-early for all 8 seeds (local and GitHub mixed).

## 5. Why the effect is so small

**The plan's bias estimate is ~3× too high and its sign is not fixed.** The plan's
ΔT = d_a d_b ΔH/2k assumes uniform heat within a layer. `layered_radiogenic_heating`
(src/tectonics/eclogite.rs) concentrates each layer's heat towards its top with the column's decay
length (0.45 h f, ~11 km for 40 km of crust at f ≈ 0.6), comparable to a layer's thickness. Two
10 km layers merged (k = 2.5):

| heat production above / below, µW/m³ | ΔT with the model's profile | plan's formula |
|---|---|---|
| 1.4 / 0.3 | +7.5 K | +22 K |
| 1.0 / 0.4 | +0.1 K | +12 K |
| 0.8 / 0.4 | −2.2 K | +8 K |
| 0.5 / 0.5 | −8.5 K | 0 K |

A merge only warms the Moho when the upper layer produces more than ~2.5× the lower one;
otherwise it moves heat up (one thick layer has a shallower exponential centroid than two thin
ones). Merge errors are of either sign and largely cancel. Also: the restite coordinate already
separates most depleted from fertile layers (HT restite η ≈ −0.2 r, small next to Δr); metasediment
returns with h = f (#285); only 3–10% of merges change, each worth a few K at most, of mixed sign.

## 6. Recommendation

Keep the switch on by default (weak preference) and merge: the criterion is better posed (equal
to #282 wherever heat follows composition, no fitted weight, no new state, clean off switch) and
meets the plan's acceptance test. But do not present it as a fix for the warm lower crust. Look
for that elsewhere; one candidate: the per-layer exponential concentration makes the Moho depend
on the layer count by up to ±8 K per merge.
