# #267: independent evaluation of the results (layered crust)

Evaluator: independent subagent, 2026-12-06. Code at 8a38bcd (diff against #266: `51a95f3..HEAD`),
notes at a77b1ea. Numbers below are recomputed from the logs and dumps with my own scripts
(single pass over `cells_*.csv` / `log.txt`; exact Mann–Whitney and paired Wilcoxon from SciPy),
not with `tools/analyse.py`. Project goal: an Earth-like planet, not Earth; ~110 km cells.

Severity: **major** (changes a conclusion or its strength), **moderate** (a claim needs
rewording or a caveat), **minor**.

## Summary

The headline numbers reproduce exactly. Conservation is sound. I found no bug in the layer
code that would bias the results. The direction of the main result holds: k2b loses less
continental crust than #266 (−9% against −16% at 1000 Myr). It is weaker than §1–§2 make it
sound, though. Only one of the five layered configurations differs significantly from #266,
and that one was picked after round 1. The attributions in §2 are mostly not significant. Two
statements contradict the data: "K = 3 shows the same flux" and "lag0 ≈ k2". Keeping K = 2 is
justified.

## Findings

### 1. Headline numbers are correct (confirmation)
Recomputed, mean over 8 seeds:
- Continental volume at 1000 Myr: main 5.05e5, base 5.03e5, #266 4.40e5, k2b 4.76e5, k3b
  4.59e5, melt0 4.66e5, lag0 4.51e5, k2 4.52e5.
- Mean over the 500–1000 Myr dumps: 5.01 / 5.03 / 4.53 / 4.79 / 4.69 / 4.68 / 4.68 / 4.58e5.
  All match the results.
- Felsic fraction over 500–1000 Myr: main 0.608 (0.965 × 0.63), #266 0.673, k2b 0.642, k3b
  0.638. Correct.
- Thickest column: k2b 66.4 km, main 58.6, #266 55.6. Correct.
- Continental cells > 50 km: 0.33% / 0.82% / 0.38%. Correct.
- Log means over 500–1000 Myr:
  - Foundering: k2b 2.09, #266 2.79, melt0 1.43, lag0 2.91 Gt/yr.
  - Felsic melt: k2b 5.08, k2 9.0, lag0 20.9 Gt/yr.
  - Mafic melt: k2b 0.137 Gt/yr.
  - Moho of crust > 50 km: k2b 690 °C, lag0 1157 °C.
  - Bottom layer felsic: k2b 0.315.
  - All correct.
- Conversion budget, seeds 0–1, mean over the snapshots 500–1000: surface +0.012 / −0.007,
  deep +0.20 / +0.21, substeps −0.91 / −1.13. Correct.
- Sediment mafic fraction on continental crust at 1000 Myr: 0.113 (seeds 0.05–0.17). Correct.
- Crust ledger: 0 snapshots with a residual in any run. Correct.

### 2. "Significantly more than #266" rests on one post-hoc configuration (major)
Exact two-sided Mann–Whitney tests on the 500–1000 Myr per-seed means:
- k2b vs #266: p = 0.038 (results: 0.036; the normal approximation, fine).
- No other layered configuration differs significantly from #266:
  - k3b: p = 0.28. This is the same code as k2b, only K = 3.
  - melt0: p = 0.16.
  - lag0: p ≈ 0.6.
  - k2: p = 0.72.

The round-2 rule (felsic melting by a layer's mid-depth temperature) was introduced after round
1 looked bad. k2b is therefore a selected configuration with p just under 0.05. Testing it "as
its own batch" separates the seeds but not the selection.

The seeds share their initial state, so a paired test is legitimate and stronger:
- Paired Wilcoxon, k2b vs #266: p = 0.008 over 500–1000, p = 0.023 at 1000 Myr.
- Paired, k3b vs #266: p = 0.08; melt0 vs #266: p = 0.08.

My reading: the improvement over #266 is probably real but moderate. Its size is uncertain:
somewhere between −9% (k2b) and −12% (k3b) against −16%. Suggested wording: "k2b keeps
significantly more continental crust than #266 (Mann–Whitney p = 0.04; paired by seed
p = 0.008). The other layered variants (K = 3, no melting) lie in between and are not
significant on their own." Report the paired test next to the unpaired one.

### 3. The §2 attributions are not supported statistically, and the lag is not identified (major)
- **Volume differences between variants are all within noise.** The 500–1000 means give:
  melt0 vs k2 p = 0.44, lag0 vs k2 p = 0.57, melt0 vs k2b p = 0.23 (paired 0.08). So
  "basal melting worked against the continents in round 1" is a mechanism story. The volume
  data do not support it.
- **Foundering differences are not significant either:**
  - k2 vs melt0: 2.56 vs 1.43 Gt/yr, p = 0.083. "melt0 founders half as much" is
    descriptive only.
  - k2b vs #266: 2.09 vs 2.79 Gt/yr, p = 0.28.
- **The lag statement contradicts the table.** §2 says the lag "on its own did not save much
  volume in round 1 (k2 −13% vs lag0 −14%)". That uses the single 1000 Myr snapshot. Over
  500–1000 Myr (the stated key measure), lag0 keeps more crust than k2: 4.68e5 against 4.58e5.
  Round 1 therefore shows no volume benefit from the lag at all.
- **lag0 is confounded with round-1 melting.** Without the lag, the hot Moho drives 20.9 Gt/yr
  of felsic melt against 9.0 with the lag. So lag0 − k2 mixes the lag's effect with the melting
  artefact. For the final configuration (lag with mid-depth melting) the lag's contribution is
  not measured at all. There is also no "layers only" run (lag0 + melt0).
- **What the lag does show** is a significant effect on relief:
  - Thickest column: k2b 66.4 km vs lag0 60.8 km, p = 0.005.
  - Moho of crust > 50 km: 690 °C vs 1157 °C.

  The sentence "layers + erosion from the top + lag reduce #266's loss from −16% to about
  −10%" (from melt0) is fair only as a description of melt0's mean. melt0 vs #266 is p = 0.16
  (paired 0.08), and the split between layers and lag is unknown.

Suggestion: say so explicitly. If the attribution matters, run lag0 on 8a38bcd, or lag0 with
`basal_melting=0`, as a separate batch.

### 4. "K = 3 shows the same flux" is wrong as written (moderate)
- Felsic melt over 500–1000 Myr: k3b 9.0 Gt/yr (2.1–25.8 over the seeds) against k2b 5.1
  (0.1–12.7). That is 1.8× k2b, though not significant (p = 0.44; huge seed spread).
- Round 1 shows the same pattern: k3 12.6 vs k2 9.0.

So the flux does not fall with finer layering. If anything it rises. The mid-depth rule depends
on the layer thicknesses: a thinner fertile deep layer has a deeper, hotter middle. This
supports the caveat's conclusion ("more layers do not remove it; a per-layer depletion state
would"). But the text should give the numbers and call the flux resolution-dependent, not "the
same".

### 5. The felsic melt is a numerical churn of ~30% of the continental mass per Gyr and feeds two biases (moderate)
- 5 Gt/yr over 1 Gyr is about 5e9 Gt, roughly 30% of the continental crust mass (1.6e10 Gt).
  results.md correctly calls it largely a resolution effect: lateral mixing and Ward merges to
  K = 2 refertilise the lower layer, and melting drains it again. melt0's bottom layer (0.37)
  is more felsic than k2b's (0.31), which shows the drain.
- Two side effects are not stated:
  - (a) Draining makes the lower layer more mafic, so more eclogite (k2b founders 2.09 Gt/yr
    against melt0's 1.43, not significant).
  - (b) `cool_by_melting` lowers the Moho temperature by the latent heat of every felsic melt
    increment. That melt crystallises again within the same column (layer 0), so the column as
    a whole does not lose that heat. It only moves upward. Applying the full latent cooling to
    the base for a churn flux makes the base systematically too cold, which damps foundering.
    The size is probably small, but it acts in the favourable direction.
- Physically, only the tonalitic melt of foundering eclogite (0.14 Gt/yr) and fertile crust
  carried down (underthrust upper crust) should melt. Consider disabling felsic melting by
  default until a depletion state exists. melt0's volume is not distinguishable from k2b's, so
  nothing headline-relevant is lost. At least list (a) and (b) as caveats.

### 6. Removal from the base does not lower the Moho temperature (moderate, undocumented)
`moho_temperature` is changed only by relaxation, by-mass mixing on additions, and latent
cooling (`grep moho_temperature src/tectonics`). After foundering, subduction erosion from
below, or the thickness cap removes the base, the column keeps the base temperature of the
deeper, old Moho.

In a linear geotherm the new base should be colder by about `ΔT·Δh/h` at first: tens of K, up to
~150 K for a 10 km drip from 65 km at 1000 °C. It then relaxes toward the (lower) steady value
of the thinner column with τ. This favours repeated foundering and melting of the same column
(positive feedback).

One can argue that asthenosphere welling up after delamination heats the new Moho (Puna, Tibet
post-delamination magmatism), so this may be acceptable. It should then be a stated choice, in
the caveats next to "Moho temperatures mix by mass".

### 7. The lag's time constant uses the crust only (minor, conservative)
`τ = 4h²/(π²κ)` with h = the crust thickness gives 16–54 Myr. Thermal re-equilibration of
thickened lithosphere (England & Thompson 1984) is governed by the thickness of the thermal
lithosphere and is slower (≳ 50–100 Myr for 60–70 km crust). The model's lag is therefore on
the short side, which makes the lag's benefit, if anything, underestimated. Worth one sentence.

Related: the explanation that 45–55 km columns founder because "τ is shorter than the time they
stay thick" is plausible but not shown. The mean Moho of > 50 km columns is 690 °C against a
steady ~1150 °C, which says most thick columns are young (survivorship).

### 8. "Almost nothing after 700 Myr" (minor)
- Mean slope over 700–1000 Myr: k2b −0.07e4 per 100 Myr. The seeds range from −0.8e4 to
  +0.56e4, so the slope is flat within noise.
- k3b (same physics) still loses −0.40e4 per 100 Myr, driven by two seeds.
- melt0 is flat (+0.03e4); #266 −0.52e4.

"Stabilises" is true of the k2b mean, but not robust across the layered variants. Most of the
difference to #266 arises before 500 Myr (k2b −7% at 500 Myr, #266 −10%).

### 9. Material in transit, and eroded carbonate (minor)
- results.md says the transit pool "stays below 10⁻⁵ Gt". In k2bmb seed 1 it drifts steadily
  negative to −1.67e-5 Gt at 1000 Myr (−1.2…−1.7e-5 from 700 Myr on). This is negligible in
  size, but the claim is inaccurate. A monotonic negative drift suggests a tiny systematic
  imbalance: the deposits take slightly more than was eroded, for example where a sample both
  receives a deposit and loses sediment in the same step, and `compose_deposits` applies the
  full deposit amount.
- `apply_surface_change` counts eroded carbonate sediment in `eroded.felsic`
  (`sediment_removed` includes the carbonate), and deposits carry no carbonate. Eroded carbonate
  rock mass therefore becomes felsic clastic sediment: a small carbonate → felsic conversion
  inside "surface processes". Physically, eroded limestone mostly dissolves.
- The surface conversion is +0.01 / −0.01 Gt/yr as a 500–1000 Myr mean, but single 100 Myr
  intervals reach −0.18…+0.20 Gt/yr. "Converts nothing within ±0.01 Gt/yr" should say "mean
  within ±0.01 (single 100 Myr intervals ±0.2)". This is still an order of magnitude below
  #266's +1.4…1.8, so the main conclusion holds.

### 10. Code review: no bias-relevant bugs found in the layer algebra (confirmation)
- `layers.rs`: the relative-depth union mix, Ward merging, top/bottom removal,
  `remove_mafic`, `move_felsic_up` and the rounding fix-up in `mixed` conserve mass and felsic
  mass. The clamp in the fix-up could break this only in degenerate cases.
- `Crust::remove_mafic` walks from the bottom, so emptied layers do not shift indices.
- `melt_felsic` cannot empty a layer in one step at dt = 1 (rise = 0.63 < 1), so its
  precomputed bounds stay valid.
- Placements are sensible: collision and diffuse shortening Bottom, arcs Wrapped
  (`differentiated`), metasediment and accreted wedges Top, plume Bottom, lateral mixing Mixed.
- Behaviours worth knowing:
  - (a) With K = 2, collision stacking puts the loser's whole 2-layer stack at the base, and
    Ward merges 4 → 2 layers. This creates the fertile (~0.45) lower layer that then melts:
    the main source of the churn in finding 5.
  - (b) `thin_from_below` now removes the bottom layer's (mafic-rich) composition. In #266 it
    removed the bulk composition. Subduction erosion of the underside and cap overflow
    therefore preferentially remove mafic crust, which favours keeping felsic material. This is
    plausible for basal subduction erosion but is a behaviour change against #266, and it is
    not mentioned.
  - (c) An addition placed on top of a column at the cap pushes out the receiver's base.
  - (d) The deposit composition is one planet-wide mean per step. This is already in the
    caveats.

### 11. Missing or understated caveats (moderate)
- The volume improvement is about half of #266's deficit, and the continents still lose −9%
  against −3% on main, a significant difference (exact p = 0.007). This is stated. But §8
  attributes the remaining loss to foundering alone ("The remaining loss is eclogite
  foundering"). That is not shown: melt0 founders 1.43 Gt/yr and k2b 2.09, yet their volumes do
  not differ. Other terms (subduction erosion from below, collisions, reclassification into
  class 0) must matter too. Soften to "mostly" or quantify it.
- K = 4 was promised in the plan (§11, "K = 3 and K = 4 can be compared") and was not run.
- Runtime compares hosts: k2b ran 8/8 on GitHub, #266 `final` 4 GitHub + 4 local, main 4 + 4.
  The +10% is within the stated ±10%; say "not resolved".
- Felsic melt per seed spans 0.1–12.7 Gt/yr (k2b) and 2.1–25.8 (k3b). It is episodic and
  seed-dominated, which a mean alone hides.

### 12. K = 2 as default (justified)
By the plan's own decision rule (K = 3 only if a headline metric changes by more than the seed
spread), K = 3 does not qualify:
- volume 4.69e5 vs 4.79e5, p = 0.72;
- felsic fraction p = 0.38;
- foundering p = 0.72;
- thickest column p = 0.33.

K = 3 keeps a sharper base (bottom layer 0.15 vs 0.31). It shows more felsic melt and a
continuing late loss, so it is not obviously better. K = 2 is cheaper. **Keep K = 2.**

## Recommended changes to results.md (no code changes needed for the PR to be honest)
1. §1: add the paired test. State that k3b and melt0 are not significant against #266 on their
   own, and that k2b was selected after round 1.
2. §2: use the 500–1000 Myr means (lag0 ≥ k2). Say that neither the lag's volume effect nor the
   melting effect is significant, and that the lag is not measured in the round-2
   configuration. Keep the lag's significant effect on the thickest column.
3. §8: fix "K = 3 shows the same flux" (9.0 vs 5.1, resolution-dependent). Add the latent-heat
   point and the lower-layer drain (finding 5), the Moho temperature after basal removal
   (finding 6), the new `thin_from_below` composition (finding 10b), and soften "the remaining
   loss is eclogite foundering".
4. §4: give the per-interval range of the surface conversion. Fix the transit statement
   (≤ 1.7e-5 Gt, drifting negative).
5. Optional, for the attribution: a batch of `eclogite.thermal_lag=0` on 8a38bcd, and/or K = 2
   with felsic melting off but mafic melting on, as the candidate physical default.

## Response (after the evaluation)

- Ran the two attribution runs suggested: `lag0b` (8a38bcd without the lag) and `fmelt0b`
  (8a38bcd without felsic melting). Neither differs in continental volume from k2b
  (p = 0.57 and 0.96); the lag changes the relief (thickest column 66 vs 59 km, p = 0.002).
- results.md §1, §2, §4 and §8 rewritten: exact and paired tests, the improvement stated as
  moderate (−9…−12% vs −16%) and shared by the layered variants, the attributions of §2
  corrected (the lag does not change the volume; foundering alone is not shown to set it),
  "K = 3 shows the same flux" corrected (9 vs 5 Gt/yr), the felsic melt called numerical churn,
  the transit pool drift, the base-removal Moho temperature, the `thin_from_below` change and
  the short time constant listed as caveats. K = 4 was not run (said so).
- Felsic melting stays on by default (Sebastian asked for basal melting); whether to switch it
  off until a depletion state exists is a decision for him, since it changes no headline number.
