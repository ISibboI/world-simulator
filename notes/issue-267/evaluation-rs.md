# #267: independent evaluation of the restite round (rs, bce6bd6)

A fresh general-purpose agent got the request, the code diff, the plan and the run data (`rs`,
`pm2`, `k4d`, `main`) with the raw tables (`table-rs.md`), not the author's conclusions. Its
report, condensed, and what was done about each point.

**Verdict: approve the code; fix the reporting.** The restite bookkeeping is exact under every
operation checked (melting, mixing, merges, `LayerMix`, removal from top and bottom, foundering,
metasediment removal, zero-mass fallbacks) and replaces the floor and the 6e14d71 patch cleanly;
lumping restites into one degree per layer is conservative. The tracer mapping (felsic for
classification, heat and budgets; not foundering; fertile again after erosion) is defensible for
an Earth-like planet at this resolution. The runs show no detectable change in any physical
output; the bottom layer is relabelled, not less felsic.

## Findings and what was done

1. **Bookkeeping exact** (no action). No production path rebuilds layers from `(share, felsic)`;
   no ledger residual ≥ 0.005 Gt/yr in any run.
2. **Tests weaker than their docstrings in places:** the random-stack melt check reduces to
   "Δe = melt" (the q/F split is checked by the deterministic tests in `eclogite.rs` and
   `melting_leaves_restite`); the Ward cost with restite and the rounding clamps are not tested
   directly; no global restite ledger. **Named** (results §11); a ledger diagnostic is a possible
   follow-up.
3. **Two changes confounded:** the onset (20 → 10%, less melt at 800–950 °C) and dropping the
   floor (more fertile material in mixed layers) pull in opposite directions; the net flux is
   unchanged (2.08 against 2.08 Gt/yr). **Named**; separating them would need an onset-only
   run (not done; the result is a null either way).
4. **Low power, decorrelated seeds:** per-seed melt flux diverges (seed 0 1.25 → 0.38, seed 4
   2.32 → 4.12, seed 6 5.57 → 2.00), so the paired test adds little; the smallest detectable
   change in flux is about ±100%. All physical metrics are within noise (table in §11). The
   only Holm-significant difference, the bottom-layer "depletion" (0.47 against 0.33), is a
   change of definition. **Worded accordingly.**
5. **The complaint is relabelled, not changed:** the bottom layer is 0.40 felsic (0.336 by
   mass) as in pm2 (0.397, 0.349); by mass it is now 0.269 restite and 0.067 fertile. Nothing
   but melting and merge order reads the label. **Stated plainly** in §11 and the PR.
6. **Silica index only a bracket:** it scores the start granulite's felsic part at 0.63 (so the
   start layer reads 0.13 instead of the 0.2 it stands for). **Reported as 0.25–0.34** (index as
   the lower bound, felsic fraction as the upper).
7. **How much restite:** 0.078 of continental mass at 0 Myr (start granulite, by construction),
   0.179 at 500 Myr, 0.226 at 1000 Myr, still rising (slower). About a third of the
   felsic-derived material; the top layer of 4-layer columns holds ~0.10 (by stacking and
   merges). The label lumps the start granulite, the felsic part of arc cumulates
   (`differentiated`, ~25% of production by a rough estimate) and true melt residue (roughly
   10–15% of continental mass: high end but plausible for a hot reworked crust). Labelling
   cumulates refractory also rules out their dehydration melting (amphibolite → tonalite,
   Rapp & Watson 1995) as felsic melt. **Named and split** in §11. The broken `restite_extra`
   section of `table-rs.md` (run from the wrong directory) was regenerated.
8. **Minor:** heat counted by the bulk felsic mass with a fixed profile means moving melt up
   never cools the Moho (pre-existing); restite-derived sediment is fertile with full heat
   production (named in the plan); codec v22 collides with main's v22 (noted for the merge).
