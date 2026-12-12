# #267 / #270: self-check of the post-merge re-run (results.md §12)

An adversarial review of my own re-run after the merge with main (206250c). No simulation code
changed in this round; the review covers the tooling, the claims in §12 and what they rest on.

## Code (tools only)

- `tools/early_phase.py` (new): per snapshot mean [min..max] over seeds; continental volume
  relative to t = 0 of the same seed; the largest volume drop between consecutive dumps of
  any seed. Checked: `vol0 = vol0 or vol` takes the t = 0 dump (dumps are sorted by time); the
  Moho of thick crust skips the old "0 °C when none" lines as in `analyse.py`; `main*` runs get
  the 0.63 felsic scaling (none used here). Logged rates are averages over the last snapshot
  interval, so the 25 Myr series is finer than the 100 Myr one; the means of four 25 Myr values
  reproduce the 100 Myr value (seed means 2.21, 3.77, 4.64, 4.48 → 3.78 against 3.777 logged).
- `tools/restite_extra.py`: run names from the command line (defaults unchanged).
- Main is named `main-mm` (a link to `mm`) so that the tools apply the continental-type share
  scaling; #266 (`bm`) has a true felsic mass fraction (CONTINENTAL_FELSIC 0.63 exists on
  6aa63d2), so it is not scaled. Checked in the source of both commits.

## Claims

1. **"No merge bug."** Evidence: (a) the Moho temperature at 25 Myr (873 °C logged, 843–916)
   matches the analytic steady geotherm of the merged code for 35 km of 0.63-felsic crust
   (10 + 1.15 × 420 + 3.70 × 114 ≈ 915 °C; the lag explains the lower logged value), and the
   pre-merge value matches its formula too (544 against 536 °C); (b) no snapshot with a
   crust-ledger residual ≥ 0.005 Gt/yr and the carbon closure as on every branch (~1e8 mol);
   (c) bm (main's heat without layers) founders as much as mg (3.8 against 3.4 Gt/yr, p = 0.65),
   so the doubled foundering is main's, not the merge's; (d) runs are deterministic across
   snapshot intervals (same state hash at 100 Myr in `mg` and `mg-early`, seed 0).
   *Weakness:* I did not re-read the merge diff line by line (the merge round did, with 689
   tests); a subtle error in the #269 extra-melt × layers code (`excess_melt` diluted by mafic
   mass) would not show in these aggregate metrics unless it broke conservation, which the
   ledger would catch only for mass, not for the layer distribution.
2. **"#270 now keeps more continental crust than its baseline."** Volume +6% against bm
   (Holm-significant), buoyant mass +4% (MW 0.16, paired 0.04: weaker). Explanation offered:
   foundered eclogite returns 0.77 Gt/yr as tonalite in mg (bm has no such return) and
   restite does not founder: net loss ~2.6 against ~3.8 Gt/yr, ~1e9 Gt over 1 Gyr, the order
   of the difference. Part of the post-merge gain against rs (1.68e10 against 1.50e10 Gt) is
   main's own (main-mm 1.66e10 against old main 1.62e10; transitional crust 2.2e9 against
   1.3e9: the hot mantle makes thicker arc and transitional crust). *Not shown:* a per-term budget split; collision stacking is also
   higher in mg (31.6 against 15.3 Gt/yr, MW 0.028, not Holm-significant, seeds 13–54), which
   thickens columns (thickest 66 against 56 km) and could add to the volume via less thinning.
3. **"Self-limiting pulse, not a runaway."** Solid: melt peaks at 300–400 Myr and falls 4×
   by 1000 Myr while T_p falls only 50 K, so fertile depletion (bottom fertile 0.03) does most
   of the limiting; volume and > 70 km statistics show no collapse or plateau growth in any
   seed (largest 25 Myr drop 1.5%). *Caveat:* 8 seeds; the thick-crust shares are ≤ 2% of cells.
4. **"Temperatures at or above the hot end."** This is a judgement. The numbers are robust
   (Holm, every seed 832–990 °C mean continental Moho over 500–1000 Myr). The literature
   ranges cited (granulites 750–950 °C, UHT local; Archean crustal heat production 1.2–1.5
   µW/m³ at 3 Ga from Jaupart & Mareschal's ~0.5–0.6 µW/m³ today) are from memory, not
   rechecked in this round. The attribution (crust heat factor +310 K, mantle +60 K) is from the
   formula, not from an ablation run; `--set thermal.crust_heat_decay=0` on mg would confirm it
   cheaply (not run: no tuning requested, and the formula check in 1(a) already matches).
5. **"Restite at the top edge of the accepted band."** By mass 0.41 (above 0.40), by cells 0.42;
   silica index 0.28 (seeds 0.18–0.38) within an Earth-like 0.2–0.3 range on average. Sebastian's
   decision (accept 0.34–0.40) is marginally exceeded; I report rather than revisit it.

## What could be wrong in the conclusion

- If the hot Moho is judged implausible, the melt fluxes (4 Gt/yr late, 10 early) and the
  restite shares are overestimates; the qualitative picture (pulse, restitic lower crust,
  delamination with TTG return) would remain with lower amplitudes.
- The 50% cap on fertile melting and the non-melting degree-0.5 restite understate melting in
  the hottest columns (1150–1320 °C), which partly offsets the missing latent-heat buffering;
  the net direction is unclear.
- Decorrelated seeds keep the power low (smallest detectable flux change ~±100%, §11).

## Verdict

Approve the merge state of #270 (no bug, conservation holds, no runaway). The open question is
thermal, not #270's mechanics: the crust is very hot for 600 Myr because heat-producing
elements don't move with the melt (#270) and because the crust's heat production is today's
composition times 3.70 (#269, main). That is a decision for Sebastian, not a fix for this round.
