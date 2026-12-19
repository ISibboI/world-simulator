# #277: independent evaluation of the implementation and results

Evaluated: `git diff 8698799..HEAD -- src` (HEAD 6d89a9b; the runs used 12636f3, and the only
later source change, 71f791c, is `cargo fmt` in tests), `plan.md` (§8–9), `review-plan.md`,
`results.md`, both tables, `tools/metrics277.py`, `tools/depth.py`, and the 2 × 16 runs in
`agent-scratch/runs/{main,up}`. Frame: an Earth-like planet, not Earth; physical plausibility,
conservation, plausible ranges; ~110 km grid accepted; barren planet first; no fitted knobs.

**Verdict.** The code is correct and conservative in what it books. The off switch is exact,
and the main conclusion (the lower crust does not change, Δ −0.008, 95% CI ≈ ±0.04) follows
from the data. Two explanations in results.md do not hold up when checked against the same
data. (a) "Where the basalt goes" misses the largest sink: subduction of transitional crust
goes up by ~2.8 Gt/yr. (b) The depth profile is read as "mafic gain in the upper and middle
crust", but it comes from a change in which columns count as continental. Neither changes the
primary result, but both change the story told to Sebastian and the decision text. Nothing is
blocking for correctness. Items 1–2 should be fixed in results.md before the PR.

## Should

1. **The basalt budget does not close; the main sink is missing.** Over 100–1000 Myr,
   underplating adds +4.93 Gt/yr and extra eclogite foundering removes 1.24 Gt/yr. That
   leaves ~3.7 Gt/yr net, yet continental mass grows only ~1.4 × 10⁹ Gt (≈ 2 Gt/yr
   integrated). The budget lines show where the rest goes: **subducted transitional crust
   −11.23 against −8.43 Gt/yr (+2.8 Gt/yr; higher in 16/16 seeds over 600–1000 Myr, per seed
   −8.9…−15.2 against −5.7…−11.4)**. Arcs add 0.44 Gt/yr less. Transitional cells grow from
   5.9% to 6.8% of the surface. So about half the underplate ends up on margins and other
   non-oceanic crust that falls below the continental classification and then subducts. Some
   of it may be oceanic plateaus and arcs: the foundered-roots hook acts on all crust. §2 of
   results.md should state this sink with its number; it is a bigger fate than "foundered
   again" or "moved up by stacking".

2. **The depth profile is a population shift, not mafic material in the upper crust.**
   `depth.py` averages over all cls-0 columns, and up has many more mafic-rich continental
   columns: bulk felsic < 0.5 makes up 4613 against 2938 cells per dump (+57%). I split the
   same dumps (500–1000 Myr) by bulk felsic, with the script at
   `~/tasks/issue-277/tmp/depthabs.py`. **Within each class the profile is unchanged.** Felsic ≥ 0.5,
   0–25 / 25–50 / 50–61 / 61–80 / 80–100%: main 0.780/0.727/0.656/0.436/0.425, up
   0.773/0.718/0.649/0.440/0.429. Felsic < 0.5: 0.592/0.445/0.367/0.344/0.327 against
   0.587/0.444/0.369/0.344/0.315. The extra mafic mass (~1.0 × 10⁹ Gt per dump) is spread
   about in proportion to the bin sizes (0.21/0.28/0.13/0.17/0.20), not concentrated at the
   top. So the text "the mafic gain sits in the upper and middle crust … stacking moves the old
   underplate up the column" is not supported. What the data show: the underplate makes more
   columns that are continental but mafic-rich (underplated margins), and normal continental
   columns keep their lower crust (even +0.004 more felsic). The claim that the erupted part
   is "about half of the upper crust's extra mafic mass" should be dropped. The same
   population shift affects the flooded-share comparison (#299), since more thin, underplated
   margins now count as continental. Say so next to "flooded unchanged".

3. **Rift melt by hook and by rate is still not diagnosed (review B1(iii)).** The log merges
   rift-gap donors, gap samples and the sheet into one "rifts" number. §9 removes pumping by
   healing. It does not remove pumping by (a) sign-alternating sheet dilatation above
   1e-15/s, (b) numerical mixing that re-thickens a thinned sample which is then stretched
   again, or (c) thinning by other routes (erosion, foundering) read as lithospheric thinning.
   With L = L_c h/h_c, any continental crust under ~33 km (at T_p ≈ 1575 °C) melts at its first
   stretch, whatever thinned it. A rough check suggests the rift gaps alone can supply the
   observed ~4 Gt/yr: stretched opening 0.29–0.43 km²/yr × M(15–20 km) ≈ 1–2 × 10¹³ kg/km².
   So the sheet share is probably minor, but this is not shown. A split of the ledger by hook
   is a cheap fix. Also list as a caveat that gap rifts melt at any opening rate (the model's
   own ridge rate factor `1 − exp(−rate/1 cm/yr)` is not applied). For slow rifts this is an
   upper bound (plan §7; it dropped out of results.md §6).

4. **The foundered-roots source works in practice as a tonalite pump; discuss it as such.**
   The root basalt goes in below the transition of a column that keeps its felsic root, so
   essentially all of it founders again: +1.17 Gt/yr continental foundering against
   1.15 Gt/yr intruded. Tonalite (mafic melt) rises from 1.66 to 2.86 Gt/yr (+72%, p 3e−6).
   That is more than 0.4/0.6 × the extra foundering, likely because of hotter foundering and
   non-continental columns. A 72% rise in tonalite production is a first-order side effect.
   Physically it is defensible: TTG from eclogitised basalt on a hot planet. But it comes from
   #270's mafic-only foundering, and it is an important input to decision 2. Results §2 already
   hints at this; state the number in the decision text. (Minor tool bug: "eclogite foundering
   Gt/yr" is NaN for main because the regex expects "underplating|surface" after the term, so
   foundering over all crust is not compared.)

5. **Plates −11% is suggestive, not established.** MW p = 0.0026 is one of ~45 secondaries.
   Holm over the secondaries would put it near 0.1. Per seed: main 28–37, up 26–39, lower in
   12/16 seeds, and no change over 0–500 Myr (−0.6). Decision 1 states "it costs 11% of the
   plates" as a fact, and the mechanism is not isolated. Soften it to "likely fewer plates
   (−3.7, not corrected for multiplicity; cause unknown)". If the decision hinges on it, the
   planned rift-only ablation would help. The transitional-subduction change (item 1) is a
   candidate link.

6. **#298 wording.** Underplating makes the hot lower crust slightly *hotter*: +27–47 K under
   crust > 50 km, p 0.008 over 0–500 Myr; bottom layer middle +34 K. "Does not fix #298"
   reads as if it were neutral; say "worsens it slightly".

## Minor

7. **Two pictures of the lithosphere base.** The rift hook uses L = L_c h/h_c. The root hook
   uses L_c(1 − φ(strength age)). For thick foundering crust both give z_s as the source, so
   the effect is small, but the inconsistency should be stated.
8. **Heat diagnostic.** `heat * intruded` is booked even when the Moho is capped at 1250 °C,
   so the 0.09 TW slightly overstates what was applied. The mantle's heat budget does not
   lose this heat (plan §7 caveat, missing from results §6). It is negligible (0.09 TW), but
   T_p is +3 K (paired p 0.044).
9. **Tests.** The unit tests cover the formulas, telescoping, the I/E split and mass/felsic
   conservation of `underplate`. Missing: a test that the gap hook (`stretch_rift_marking`
   with `Some(melting)`) and the sheet hook keep the ledger closed, and an automated off ==
   main check (it is only a manual hash). One existing test
   (`oceanic_crust_shortens_on_its_own_side…`) now switches underplating off instead of
   adapting its assertion; acceptable, but note it.
10. **Rebase.** origin/main has moved to 9fe8062 (#292/#296). The branch conflicts in
    `boundaries.rs` around `mark_lower_plate_fronts` (a trivial, adjacent-lines conflict).
    #292 changes reworking, so a quick re-check after the merge is needed. The results stand
    on 8698799.
11. **A-priori expectation missed.** The plan §8.9 box model expected −0.05…−0.15. The result
    is −0.008. Results should say in one sentence that the expectation failed and why: the
    sinks in items 1, 2 and 4.

## Verified (no finding)

- Ledger: one `Term::Underplating` per hook instance (gap, sheet, eclogite), recorded once.
  The sheet subtracts exactly the `underplate()` mass change. The deformation ledger stays at
  ~1e-7 Gt in both arms. No crust budget line in any of the 32 logs shows a residual
  (≥ 0.005 Gt/yr). Thickness cap: intrusive part first, lavas only into the remaining room,
  net mass booked.
- Off switch: `melting()` returns `None`, and every hook skips. The quick off run reproduces
  main's hashes (d9b79…, cb40c…) at 0 and 100 Myr. The GitHub main seed 0 matches the local
  run. All hooks are serial, with no RNG.
- Telescoping of rift melt: donor h → h − given, and the gap sample from the donors' mean
  post-stretch thickness to its own. No double counting between donors and the new sample.
- Formulas: z_s(1350) = 61.8 km, z_s(1575) ≈ 122 km. M at 1590 °C gives ~6 km at β = 2,
  consistent with volcanic margins. F(50 km, 1590 °C) ≈ 0.22, i.e. ~0.24 kg of melt per kg of
  residue: plausible (~10%/GPa). The rates (5.3 Gt/yr ≈ 1.8 km³/yr at T_p ≈ 1575 °C) are
  plausible for a hot Earth-like planet.
- Primary table, Holm over two metrics, 0–500 Myr window, continental mass +7.7%, felsic
  −0.021, sea level +70 m, breakups unchanged: the numbers match the logs and dumps.
