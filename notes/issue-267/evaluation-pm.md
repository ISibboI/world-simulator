# #267: independent evaluation of the partial-melting round (pm, 351b524)

A fresh general-purpose agent got the plan (`plan-partial-melt.md`), the code diff and the run
data (`pm`, `k4d`, `main`) with `table-pm.md`, not the author's conclusions. Its report, condensed,
followed by what was done about each point.

**Verdict: no blocker.** The code does what the plan says and conserves mass, felsic and mafic
mass. The churn is largely gone (12.7 → 1.34 Gt/yr). In the dumps the hot bottom layers sit at a
depletion near the melt fraction of their temperature: they have given up their melt and stopped.
All key table numbers were reproduced from the raw logs and dumps.

## Findings and what was done

1. **Should fix: foundering refertilised depleted layers.** `remove_mafic` removed mafic mass and
   kept the felsic mass and `e`, so the fertile source `P = (f − f_res)/(1 − f_res)` rose by
   `f_res/(1 − f_res)` = 0.25 per unit foundered and the layer melted again (≤ 0.18 Gt/yr upper
   bound, up to ~13% of the flux). **Fixed (6e14d71):** the apparent rise of `P` is recorded as
   extracted melt (refractory), which never adds melt for F ≤ 1/2 (it lowers the potential by at
   most `(1 − 2F)` times the rise). Exact bookkeeping would need a separate refractory felsic
   quantity; noted in the doc. Test `foundering_and_basalt_do_not_refertilise` (fails without
   the fix). Re-run as `pm2`.
2. **Should fix: the doc claim "basalt mixed in changes neither e nor P" was false for f < f_res**
   (`P` is clamped at 0, so basalt lowers it: harmless in sign, it suppresses melting), and the
   layers test used floor granulite, not basalt. **Fixed:** docs corrected; the new test mixes
   basalt (f = 0) in and checks that the depletion does not fall and nothing melts.
3. **Misleading tables.** (a) Depletion was compared across two definitions (k4d `e/(e+φ)`,
   pm `e/(e+φ/0.8)`; k4d's 0.297 is ~0.25 on the new scale). (b) The "fully mobile" row is
   ≥ 800 °C for k4d and ≥ 950 °C for pm. (c) > 75 / > 80 km are 0 by construction (75 km is the
   thickness cap). **Done:** rows relabelled and explained in `table-pm.md`; > 70 km and
   > 74 km (at the cap) added.
4. **Multiple comparisons.** ~25 metrics, two tests each, duplicates; with 8 seeds the smallest
   paired Wilcoxon p is 0.0078. With Holm only the flux, its hot part, the bottom-layer depletion
   and felsic fraction (and runtime) survive; land % (pm 18.9 against 22.6), foundering and the
   thickest column do not. **Done:** `metric_tests.py` prints a Holm-corrected list; results are
   worded accordingly. (The pm2 re-run confirmed it: land % is back at 22.7, so pm's lower land was
   noise.)
5. **Physics: 20% at 800 °C is high for crust as a whole** (muscovite melting gives ~5–15% in
   pelites, almost nothing in greywackes and tonalites before biotite breaks down ≳ 850 °C); the
   jump from 0 to 20% releases a burst when a layer's middle crosses 800 °C by geometry changes
   (merges, splits) — a vertical-resolution effect of 4 layers, bounded by F(hottest T)·S. The
   950 °C / 50% end and the plateau are defensible. Not modelled: migmatites retain ~5–10% melt
   (connectivity threshold). **Kept** (Sebastian's end points); named as caveats.
6. **The residue stays felsic** on the two-end-member scale (50% melting of f = 0.9 leaves
   f ≈ 0.82), so the bottom layer becomes more felsic (0.36 against 0.28) than Earth's lower crust
   (~0.2–0.3 on this scale). The plan's heat-production caveat does not apply as written:
   `moho_temperature` uses the column's bulk felsic fraction with a fixed decay profile, so the
   layer order does not matter for heat (nor does melt carrying K, U, Th upward cool the base).
   **Named** in the results as the main cost; a fix would need a third end member or a separate
   restite composition (decision for Sebastian).
7. **Mechanisms:** less foundering in pm (1.31 against 2.37 Gt/yr continental, 8/8 seeds lower)
   probably because felsic material stays at depth, leaving less mafic below the eclogite
   transition; land % unsure. (pm2: foundering 1.72, not significant against k4d.)
8. **No thickness runaway** (> 60 km ≤ 0.1%, thickest column per seed ~62 km, max 74.8), but
   episodic hot plateaus: pm seed 6 had 1867 → 2211 cells > 50 km at 900–1000 Myr with a mean
   Moho of 1112 °C; main and k4d show the same kind of episode (main seed 1: 1030 cells at
   800 Myr; k4d seed 1: 1156 cells at 1166 °C). Moho temperatures of 1100–1300 °C under thick
   crust are pre-existing.
9. **Churn not moved elsewhere** as far as measurable: of 49,871 hot bottom layers (pm, dumps
   500–1000 Myr) 57% have D within 0.05 of F(T), 25% above, the rest almost all at the floor.
   Unquantified paths: foundering (item 1, fixed) and lateral mixing by relative depth.

Code checks the evaluator found fine: `amount ≤ P·share` (no clamping in `move_felsic_up`),
`S = P + e` conserved by extraction, layers at the floor do not melt, `f_res ≥ 1` guarded,
segregation factor, stale bounds only within a step, `depletion=0` drains as documented, the
`≥ 950 °C` diagnostic, the "> 50 km: none" log line parses. Small gap: `set` allowed
`felsic_melt_onset > felsic_melt_fraction` (a falling curve) — **fixed**: the largest fraction is
at least the onset.
