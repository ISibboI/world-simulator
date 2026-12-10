# #267: evaluation of results.md §9 (K = 4, depletion) and the 2026-12-10 corrections

Independent check against the run data (`agent-scratch/runs/{k2b,k3b,k2d,k4,k4d,main}`, per-seed
values recomputed with `tools/metric_tests.py`'s functions plus own scripts), the timing logs and
the code of 3994c72. Exact two-sided Mann–Whitney (MW) and Wilcoxon signed-rank paired by seed,
8 seeds, 500–1000 Myr. Important findings are marked **[!]**.

## Numbers and tests (question 1)

1. **Table of §9 and the quoted p-values: correct.** Every cell of the §9 table matches
   `table-k4.md` (volume, area, flux, m = 1 flux, foundering, tonalitic melt, bottom felsic, δ,
   Moho, thickest, runtime). Recomputed: volume k4d vs k2b 0.33/0.15 and 1.0/0.64, vs k2d
   0.51/0.55, vs k4 0.96/0.84, vs main 0.007/0.008; flux k4d vs k4 0.88/0.84, vs k2d 0.44/0.55,
   vs k2b 0.19/0.078; bottom felsic k4d vs k4 0.038/0.008, k2d vs k2b 0.050/0.008; Moho k2d vs
   k2b 0.16/0.023, k4d vs k2d 0.80/0.84. The one test not in `table-k4.md`, "K = 4 makes the
   bottom layer more mafic (0.278 vs 0.339, p = 0.008)", is right: k4d vs k2d MW 0.015, paired
   0.008 (all 8 seeds lower). Minor: the land-% row mixes log (k2b, k2d) and dump (k4d) values;
   they differ by ≤ 0.15 points. Suggest: one source.
2. **[!] Missed significant effect: depletion does cut the partly-mobile flux.** "Their flux
   falls from 3.0 (k4) to 1.2 Gt/yr (k4d)" is stated without a test; it is the only melt-flux
   effect of the depletion that is significant: per seed k4 [3.4, 6.7, 0.8, 1.5, 1.7, 1.5, 5.5,
   3.4] vs k4d [2.4, 2.4, 0.5, 1.7, 0.6, 0.6, 1.1, 0.3], MW 0.050, paired 0.016. Suggest adding
   it: the depletion works where it can act (m < 1) and is swamped by the m = 1 part.
3. **Bottom-layer effect attributed to depletion from k2d vs k2b: confounded, but
   conservatively.** k2d differs from k2b in depletion and in the removed latent cooling. The
   clean contrast is k4d vs k4 (+0.030, paired 0.008). A hotter base would drain the bottom layer
   more, i.e. act against the observed rise, so the k2d result is not over-read; say that k4d vs
   k4 is the clean test and k2d vs k2b mixes both changes.
4. **Tonalitic melt of foundering eclogite roughly doubles** (k2b 0.14 → k2d 0.33, k4d 0.33;
   paired 0.15 / 0.078). Not significant, but consistent with a hotter base
   (`mafic_melt_fraction` rises with T). Worth one line as supporting, not proof.
5. The flux range "single 100 Myr intervals 0–63 Gt/yr" is right (k4d 0.04–62.7); the episodic,
   seed-dominated character is real (k4d per-seed means 1.7–37 Gt/yr). The claim "no difference
   in flux is significant" is correct.

## Why the churn did not drop (question 2)

6. **The m = 1 diagnostic is computed as described.** `melt_felsic` adds the moved amount to
   `full` when `mobile >= 1.0` (layer middle ≥ solidus + range = 800 °C), it goes through
   `Foundered::felsic_melt_full` → `ledger.felsic_melt_full` → the "(x fully mobile)" log rate.
   90% is right (11.49/12.68 = 0.906; per seed 0.78–0.93). Note k4 (no depletion) is 73%, k2d 91%.
7. **The core argument is supported by the code.** With depletion,
   `amount = fertile·(m − δ)·rise/(1 − δ)`, which at m = 1 is `fertile·rise` independent of δ:
   the depletion is mathematically inert for fully mobile layers. So with 90% of the flux at
   m = 1, the depletion cannot reduce it much. A complementary reading the text could add: the
   depletion bounds extraction only at intermediate temperatures; any layer later heated past
   800 °C gives up all its fertile material regardless of history, so the depletion defers
   rather than prevents melt in heating orogens (consistent with the m = 1 flux rising 8.3 →
   11.5, n.s., and the bottom layer staying more felsic).
8. **"Re-fertilisation by mixing" is plausible but not shown.** No run or diagnostic separates
   fertile material returned by numerical mixing/re-cutting/Ward merges from genuinely new
   fertile crust placed at the base (underthrusting, `Placement::Bottom`/`Wrapped`), which
   *should* melt (leucogranites). The episodic, orogen-tied flux fits both. Suggest wording it as
   the likely cause, not a finding ("numerical churn" remains an inference).
9. **Not mentioned: two further K- and code-dependent sources.**
   - **Foundering re-fertilises residues.** `remove_mafic` keeps `e` and the felsic mass, so the
     layer's felsic fraction rises above the floor: φ = F − rM grows by r = 0.2 per unit of
     foundered mafic mass and δ falls. At 2.4 Gt/yr foundering that is ≤ ~0.5 Gt/yr of new
     "fertile" material in exactly the hot columns — small against 12.7, but comparable to the
     1.2 Gt/yr partly-mobile flux. Already named in `depletion-plan-review.md` §1; mention it.
   - **The layer-middle rule is itself K-dependent.** With K = 4 the bottom layer is thinner
     (bottom felsic by its own mass 0.26 vs 0.34), so its middle lies closer to the Moho and is
     judged hotter: more layers reach m = 1 at the same Moho temperature. This is at least as
     direct an explanation of the higher K = 4 point estimate as "more boundaries to blur".
10. **No bug found that would explain the result.** Checked in 3994c72: `e` is carried as a
    mass through `profile`/`to_layers`, `push_top/bottom`, Ward `merge_to` (summed), relative-depth
    `mixed` (interpolated per unit mass, total restored on the largest layer), `LayerMix`,
    `remove_top/bottom` (proportional), `remove_felsic_from_top` (proportional to mass removed),
    `move_felsic_up` (recorded on the residue; the melt arrives with e = 0). Fresh crust
    (`Layers::uniform/continental/differentiated/from_parts`) starts at e = 0, which is correct
    for new material. k4's `depletion=0` really takes the old branch (log "Overrode
    eclogite.depletion=0"), and k4/k4d have no `crust_layers` override (default 4).
    **One inconsistency (minor):** extracting a units of pure felsic lowers φ = F − rM by only
    a(1 − r) (the residue's floor shrinks with its mass), so δ' = (e + a)/(e + φ + r·a) instead
    of the planned (e + a)/(e + φ). A layer at constant m therefore converges to
    e = m·φ₀/(1 − m·r) instead of m·φ₀ (r = 0.2: +11% at m = 0.5, +22% at m = 0.9); the degree of
    melting vs temperature is slightly distorted, but this is far too small to explain the churn
    and does not act at m = 1. Suggest a sentence in the doc comment or defining φ as the
    removable melt (F − rM)/(1 − r).

## Hotter Moho and the latent cooling (question 3)

11. **[!] "~100 K hotter without the latent cooling" is over-read.** It rests on one of three
    contrasts: k2d vs k2b +99 K (MW 0.16, paired 0.023); k4 vs k2b +80 K (0.23/0.078); k4d vs k2b
    +78 K (0.28/**0.74**; seeds 0–2 +250…+300 K, seeds 3–7 −10…−110 K). The metric is an
    unweighted mean over the few continental cells > 50 km per dump, so it follows how much and
    how young thick crust a seed has at the dump times: e.g. k2d seed 6 has 2000–2500 such cells
    at 1137–1251 °C late on, k2b seed 2 has 0–12. In thickness bins (pooled cells, 500–1000 Myr)
    k2d's Moho is hotter by +11 K (40–45 km), +13 K (45–50), +95 K (50–55), but per seed the
    differences are +18/+33/+56 K with paired p = 0.31/0.078/0.078, and k2d has ~2× (50–55 km)
    and ~6× (55–60 km) as many cells, younger ones. Suggest: "the base of thick crust is hotter by
    some tens of K (≈ 30–60 K at fixed thickness, up to ~100 K in the > 50 km mean; significant
    only in the k2d paired test)".
12. **Attribution to the latent cooling: mechanistically sound, statistically weak.** In the
    code the Moho temperature (`moho_temperature`) depends on thickness, age and the *bulk*
    felsic fraction only, not on how felsic mass is distributed among layers, and
    `melt_felsic` keeps the bulk felsic mass. So depletion can change the Moho only indirectly
    (foundering, tonalitic melt, thickness), while `cool_by_melting` was the one direct thermal
    coupling and it was removed. The k4 vs k4d comparison (825.6 vs 823.6 °C) is consistent with
    no depletion effect, but its per-seed differences scatter ±250 K, so it cannot exclude an
    effect of the size claimed. Suggest saying the attribution is by mechanism (code), with the
    data consistent but not decisive. Likewise "more layers are fully mobile (k2d against k2b)"
    has no data behind it (k2b has no m = 1 diagnostic; flux k2d vs k2b p = 0.65/0.31).
13. **[!] The log metric "Moho > 50 km" is biased low** (affects `table-k4.md`'s log Moho rows
    and the §2 table/text, e.g. "690 against 1020 °C"). `log_composition` prints
    `thick_moho.0 / max(count, 1)`, i.e. **0 °C** when no continental cell is > 50 km, and the
    tools average these zeros (k2b seed 2: 0 at 900 and 1000 Myr; k2d seed 7: zeros in 4 of 6
    snapshots, seed mean 226 °C against 679 °C from the dumps). This is why §2 (log) gives 690 °C
    for k2b and §9 (dumps) 745 °C. Suggest: skip zero/absent snapshots in `analyse.py`, re-state
    the §2 Moho row and the "330 K cooler" sentence, or print NaN in the log.

## Runtime (question 4)

14. **[!] "K = 4 costs nothing measurable (≲ 5%)": "no cost detected" is supported, the bound
    is not.** Timing logs confirm 363 s, 293 s, 304 s, 310 s (K2, K4, K2, K4; identical state
    hashes within each K, so the same binary and deterministic runs). Without the first run the
    difference is +2%; with it −10%. Two runs per arm with a 20% outlier cannot bound the cost at
    5%; runsd was building other commits (22:57/23:02 local) shortly before the series, so other
    load is plausible. On GitHub the per-seed runtimes split by runner batch (seeds 0–3 vs 4–7
    differ by 100–250 s in every run set, e.g. k3b 1062–1116 vs 1339–1409 s), larger than any K
    effect, and the text compares k4d with k2b (different code); the cleaner pair is k4d vs k2d
    (same code): 1212 vs 1245 s, paired 0.30, again batch-structured. At 300 Myr already 66% of
    the cells have 4 layers (74% at 1000 Myr), so the local test is representative. Suggest:
    "no runtime cost detected (local 2 + 2 runs: K = 4 within −10…+2% of K = 2; GitHub k4d vs
    k2d −3%, p = 0.3; resolution ~10%)".
15. Not in §9, but relevant to the table: layering itself costs ~14% against main (k2b 1270 vs
    main 1112 s, p = 0.002/0.008), though 4 of main's 8 seeds ran locally (faster here).

## k3b bottom-layer correction (question 5)

16. **Correct.** Before 3994c72 the log divided Σ m·share(bottom)·felsic(bottom) by
    `mass − share` (all non-top mass), which equals the bottom-layer mass only for K = 2; for
    K = 3 it includes the middle layers and is biased low. Recomputed log means: k3b 0.147 (the
    struck 0.15), dumps 0.288 vs k2b 0.297 (MW 0.65, paired 0.55; the text's p = 0.55 is the
    paired one). The fix works: k4d's new log value 0.262 equals the dump value by the bottom
    layer's own mass (0.2615). Caveat worth one clause: the "dumps" bottom-felsic row weights by
    column mass, not by the bottom layer's mass (k4d 0.278 vs 0.262), which is fine for
    comparisons between runs but not an absolute bottom-layer composition.

## Summary of suggested corrections

- Add the significant partly-mobile flux cut (3.0 → 1.2 Gt/yr, p = 0.05/0.016).
- Tone down "~100 K hotter" to tens of K (fixed-thickness bins) and state that the latent-cooling
  attribution is by mechanism; drop "more layers are fully mobile (k2d vs k2b)" as a finding.
- Fix or caveat the zero-biased log "Moho > 50 km" metric (§2, `table-k4.md`).
- Runtime: "no cost detected" instead of "≲ 5%"; compare k4d with k2d.
- Name foundering re-fertilisation and the K-dependence of the layer-middle rule among the
  churn sources; call "mixing re-fertilisation" the likely, not demonstrated, cause.
- Minor: δ definition lags the planned path by a factor (1 − m·r); land-% row mixes sources.
