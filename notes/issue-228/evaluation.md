# #228: independent evaluation (2026-12-05)

An independent agent evaluated the v2 runs (8 seeds × 1000 Myr, `agent-scratch/runs/v2`) against main. It re-ran the tools and recomputed the Moho temperature per dumped cell. It did not run cargo or simulations.

**Verdict: mergeable with caveats.** The code is clean and conservative, the books close, and the target is met: cells with > 40 km of mafic crust fall from 0.090% to 0.009%, and no column exceeds 50 km. Every number in `results.md` (v2) reproduces.

## Findings
1. **Ledger and carbon.**
   - The crust ledger residual is never printed, so it stays below 0.005 Gt/yr.
   - Foundering is steady: 0.2–3.3 Gt/yr per 100 Myr window, no drift.
   - The halving of the altered carbon "lost" is seed noise (main's seeds 6 and 7).
   - The thickness-cap term "additions lost" falls slightly (−0.050 → −0.036 Gt/yr) as foundering takes over.
   - Runtime: runner groups swap order between runs; "runner noise" is credible.
2. **The remaining > 40 km columns are mostly cold, not hot.** Median thermal age 230 Myr, median Moho 618 °C, median transition depth 35 km; only ~4–5% are young or hot. They persist because the reaction is slow in cold crust (~600 Myr at 600 °C). That is defensible (dry granulite stays metastable, Holsnøy), but `results.md` gave the hot case as the main reason.
3. **Most foundering is under continental crust carrying arc material.**
   - ~88% of the foundered mass comes from continental columns (median felsic 0.8, 37–45 km); 53% lies under land.
   - Continental crust > 50 km falls 1.07% → 0.47% of cells; pooled land p90 falls 1495 → 1230 m.
   - Likely cause: the felsic heat production was uniform over the felsic layer (bulk 0.9 µW/m³), which makes the Moho of continental columns ~150–250 K too hot. Suggested: concentrate it towards the top (exponential, h_r ≈ 10 km).
4. **Smaller points.**
   - A small pile-up of mafic thickness at 38–40 km (trimming to the transition; artefact).
   - Removal at max(2950, ρ) gives the correct end state under the documented isostasy simplification.
   - The mass-fraction-as-thickness and mean-density approximations are fine at grid scale.
5. **Physics and parameters** are defensible for an Earth-like planet.

## Response
- **Point 3:** fixed in the code. Felsic heat production now decays exponentially (h_r = 10/35 of the felsic layer, total heat unchanged), which halves its warming of the Moho. Rerun as v3; `results.md` reports v3.
- **Point 2:** the explanation in `results.md` is corrected, with the age and Moho distribution of the remaining columns recomputed on v3.
