# #216: independent review of the results

Reviewed: [results.md](results.md) against the raw runs (`agent-scratch/runs-216`, `runs-off`,
`runs-bound`, #214's `runs-b` and `runs-main2`), the scripts in this folder, and the diff
`origin/agent/issue-214..agent/issue-216 -- src`. No builds or simulation runs. Own checks: state
hashes per snapshot, a line-by-line diff of the `split_boundary` lines and full logs (timings
and diagnostic strength sums masked), per-seed 200–1000 Myr means from the snapshot lines,
and a rerun of `splits.py` and `cells.py`.

**Verdict:** the conclusion holds. The melt term is wired in as described, I found no bug in the
simulation code, and the effect on the planet is negligible: 6 of 8 seeds are bit-identical,
and the rest is chaotic divergence that starts at initiation splits. One factual error: the
divergence of seed 6 starts at **521 Myr, not 640 Myr**, at a split with **0** melt-flagged
cells. That makes the result stronger, not weaker. There are also a few small miscounts.

## (a) off = #214 — confirmed

The state hashes of all 11 snapshots (0–1000 Myr) are identical between `runs-off` and #214's
`runs-b` in all 8 seeds. With `pervasive_melt_strength = 1`, `melt_strength_at` returns 1 before
it does anything else, so `cell_strength` gives `(s, max(s, 0.05) = s, min(dyked(s), s))`, which
is #214's `(s, dyked(s))`, because `dyked` is never above `s`.

## (b) 6 of 8 identical; how the divergences start — confirmed for seed 1, wrong for seed 6

- Snapshot hashes of 216 vs off: identical for every snapshot in seeds 0, 2, 3, 4, 5, 7. They
  first differ at 100 Myr (seed 1) and 600 Myr (seed 6). ✓
- **Seed 1:** the first state difference is the initiation split at 13 Myr (a=0 b=22). The two
  versions have the same category counts, plume-reset cells on the boundary 188 vs 187,
  `melt=27/190`. ✓ (27 cells, as stated.)
- **Seed 6: the first divergence is at 521 Myr**, the initiation split a=0 b=34: oc50-100
  63→65, oc>100 89→87, plume 30→32 boundary cells. **Its 216 line logs `melt=0/0`**: no cell on
  either plate is weakened by more than 5 %. Every earlier split line is identical apart from
  the diagnostic strength sums, and so are the snapshot hashes at 0–500 Myr. The 640 Myr split
  (`melt=37/240`) in results.md comes *after* the divergence, so it is a consequence. In
  `runs-bound` the same 521 Myr split shows `melt=28/233`, so the same head was there. In 216
  its tail (factor between 0.95 and 1, i.e. the pulse at |age − 10| ≳ 8 Myr or the edge of the
  taper) was enough to move the minimum cut by about 2 cells. So the minimum cut is
  near-degenerate: a sub-5 % change flips it. That supports the "chaotic, not a melt effect"
  reading. But the text ("37 boundary cells inside the melt zone", "seed 6 at 640 Myr") should
  be corrected.
- 216 seed 3 has one split line (798 Myr) that differs: one cell is classed c_full in off and
  c_thermal in 216. This is only diagnostic: `log_split_boundary` now classifies with the
  melt-including strength. The state hashes stay identical.
- **bound** first divergences (split lines): seed 1 at 13 Myr, seed 3 at 175, seed 0 at 250,
  seed 4 at 292, seed 6 at 521, seed 5 at 850 Myr. All six are initiation splits. Two of them
  have no melt on the new boundary: seed 3 `melt=0/221` and, in 216, seed 6 `0/0`.
  results.md says "100–900 Myr", which are snapshot times; the true range is 13–850 Myr.
- Side finding: **216 seed 1 and bound seed 1 are bit-identical over all 1000 Myr.** The
  0.3 → 0.05 change and τ 3 → 10 Myr flip the same 13 Myr cut and nothing else. This is more
  evidence that the factor's size barely matters.

## (c) No stress breakup decided by melt — confirmed

Every first divergence (216: 2, bound: 6) is an `Initiation` split. The breakups whose new
boundary crosses melt all happen either after their seed diverged (216 seed 1 at 47 and 85 Myr,
seed 6 at 985 Myr; bound seed 1 at 47 and 85 Myr) or identically in off (bound seed 6 at 149 Myr,
`melt=60/104`; bound seed 7 at 49 Myr).

## (d) Tables — reproduced, with small miscounts

- `splits.py` reproduces the split table: splits 79/401, 80/440, 80/475; opening 96/124/150;
  other 40/45/44; initiation 235/239/233; plume rifts 5/6/5; initiation after 200 Myr crossing
  melt 3 of 239 (216) and 13 of 233 (bound). The extra plume rift of 216 (0–100 Myr) is in
  seed 1.
- **Miscounts:**
  - "Splits crossing melt" is **16 for 216** (11 in 0–200 Myr, 5 in 200–1000 Myr), not 15, and
    **30 for bound** (13 + 17), not 28.
  - "causal: 2" is right in substance, but only one of the two causal splits (seed 1) crosses
    melt by the logged definition.
  - Of the 16, 9 are in seeds that stayed identical and 7 are in the diverged seeds 1 and 6.
    The sentence "the splits that cross melt in the seeds that stayed identical (216: 15 in
    all)" mixes these up.
- The `melt=b/p` flag is `terms.melt < 0.95`, i.e. `m·g > 0.071` at 0.3 but `> 0.053` in bound.
  The plan said `m·g > 0.05`. So the 216 and bound crossing counts use slightly different
  thresholds. This is minor, but worth stating.
- Planet table (5-snapshot means, 200–1000 Myr): my own script reproduces every entry to the
  stated precision. For example, plates 19.0/20.8/21.7/22.0; largest plate 30.1/27.5/26.3/24.1 %
  with maxima 49/56/56/45 %; collisions 27.4k/33.1k/38.8k/43.5k km; crust > 50 km
  3.35/3.9/6.3/7.0 %; sea level 879/863/844/844 m. Runtimes are 1159 s (runs-b) vs 1342 s (off)
  for identical work, so the runtime differences are runner speed. ✓
  - Small error: bound's largest-plate maximum is **45 %**, not 47 %.
- **"Every difference between off and 216 is two seeds": confirmed.** The per-seed means of
  seeds 0, 2, 3, 4, 5, 7 are equal in every metric.
- **Interpretation, a caveat.** In bound, the diverged seeds move mostly in one direction.
  Bound − off collisions, per diverged seed (200–1000 Myr means): +2.7k, +29.3k, +39.6k,
  +12.7k, −2.7k, +0.9k km (mean +13.8k, paired t ≈ 2). Thick crust: 4 of 6 seeds up. With n = 6
  this is borderline, not significant. Through which split it happens is chaotic, so it is not
  a direct melt effect. "Cannot be told from chance" is fair, but "borderline" would be more
  accurate than "noise".

## (e) Plateau episodes of the #214 base — confirmed, but understated for 216 seed 1

- Mean land elevation in off: seed 0 reaches 2399 m at 300 Myr and falls to 591 m at 700 Myr;
  seed 6 reaches 1927 m at 400 Myr and falls to 662 m at 900 Myr. Main's maximum is 1489 m. ✓
- The "crust > 50 km" numbers in the bullets (216 seed 1: 25 %, seed 6: 18 %; bound seeds 3 and
  4: 9 % vs 0.4–1 %) are means over **all nine** snapshots 200–1000 Myr. The table uses five.
  The two are consistent but not the same definition.
- **216 seed 1 is not an episode but a runaway at the end of the run.** The share of
  continental crust thicker than 50 km is 50/61/67 % at 800/900/1000 Myr. At 1000 Myr the
  median continental thickness is 55 km, the freeboard 2.8 km, the mean land elevation 2965 m,
  and collisions are still rising (103k km). Bound seeds 3 and 4 also reach 24–28 %.
  - This is the #214 base's sensitivity, not #216. For an Earth-like planet, two-thirds of the
    continental crust above 50 km is implausible and not a grid effect.
  - Agree with routing it to #214, but results.md should state the end state, not only the
    25 % average, so Sebastian sees how large it is.

## (f) Physics and code

- **Breakup:** applied as described. In `cell_strength`, shear is `max(s·melt, 0.05)`.
  Closing uses `compression · shear` (`SectionEdge::halves`, built from `strength.shear`).
  Opening is `min(dyked(s, magma), shear)`. The refined cut (`refined_side`) runs on
  `strength.tension`, so it sees the melt. `s` is already ≥ 0.05 (`combine_strength` floor), so
  `MIN_STRENGTH.min(s)` is always 0.05, which is harmless.
- **Rift dyking on the intact strength:** `rift_tension` uses `dyked(intact, magma)`, so there
  is no 0.3 × 0.1 stacking (review point 8). ✓
- **Minimum-cut splits** (`weak_zone_cut`: initiation, plume rifts, sheet splits) now call
  `Simulation::lithosphere_strength(cell)`, which includes melt and the floor. ✓ Plume-rift
  minimum cuts get the melt term but no dyking, as before.
- **Frame and units:** melt is evaluated at the world vertex, as `magma_weakening_at` already
  is, with the plumes in the same frame. `melting_depth` (180e3 m), `PLATE_THICKNESS` (110e3 m)
  and the continental thicknesses are all in metres. No sign error: `g` falls from 1 to 0 as
  `L` grows from 110 to 180 km. Factor bounds are [0.3, 1], and [0.05, 1] for bound. The
  largest weakening seen in the dumps is 0.386, below 0.7 (`cells.py`). The melt area is
  0.457 % of the planet (> 0.01 weakening) and 0.106 % (> 0.1), as stated, consistent with
  about 0.4 heads in their pulse × 3.1·10⁶ km² × the taper.
- **Keel gate:** it uses `Crust::age` (`time − birth`), not `strength_age` (which includes
  `reheated`), so the plume's own reheating does not open a keel (the test
  `factor(&heated, 1.0) == 1` covers it). ✓
- **Determinism:** `melt_supply` takes a max over the plumes (independent of order) and is a
  pure function of state, so the identical seeds and the bound/216 seed-1 identity confirm it
  empirically.
- **Minor points (no effect on results):**
  1. The pulse `exp(−|age − 10|/τ)` is symmetric, so melt starts ~2τ before the head arrives
     (supply 0.14 at age 4 Myr, while `head_growth` is still rising). This is defensible
     (pre-LIP melting), but worth a sentence.
  2. `log_split_boundary` now classifies cells with the melt-including strength. This makes the
     category counts differ from off (seed 3, 798 Myr) without a state change.
  3. The `CHANNELS` doc says "the attributes of CellInfo in its order", but `strength_melt` sits
     after `strength_continental` in `CellInfo` and is channel 43 (last). Functionally
     consistent (encode and decode both use index 43); only the comment is inaccurate. The
     format VERSION is bumped. ✓
  4. The UI change is one more choice entry. No layout impact on touch or phone.

## Requested corrections to results.md

1. Seed 6 diverges at **521 Myr** through a sub-5 % melt tail (`melt=0/0` in the 216 log,
   28 cells in bound), not at 640 Myr with 37 cells. Say that the minimum cut is near-degenerate.
2. Bound first divergences are at 13–850 Myr (splits), not 100–900 Myr.
3. Splits crossing melt: 216 is 16 (9 in identical seeds), bound is 30. Bound's largest plate
   maximum is 45 %.
4. State 216 seed 1's end state (50–67 % of continental crust > 50 km at 800–1000 Myr, still
   growing), and that the "crust > 50 km" bullets use 9-snapshot means.
5. Optionally, mention that 216 seed 1 and bound seed 1 are bit-identical, and the borderline
   one-sided shift (collisions, thick crust) in bound's diverged seeds.
