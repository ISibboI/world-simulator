# #285 evaluation (independent)

Scope: e4219ec vs main b4b1c64, runs `ref`, `sed` (default), `sed-noinv`
(`thermal.sediment_in_inventory=0`), 8 seeds × 1000 Myr, per-seed means over 500–1000 Myr; `sed-long`
and `ref-long` (2 seeds × 2200 Myr). I re-parsed every number below from the `log.txt` files and
cell dumps with my own script (not `metrics285.py`). Where both agree they match `tables.md` exactly.
Frame: Earth-like planet, not Earth; physical plausibility and conservation; ~110 km grid effects
accepted. GitHub runtimes are ignored.

## Findings

1. **Conservation: achieved.** The sediment ledger (inventory + transit = eroded − buried − stacked
   − accreted − subducted − subduction-eroded − lost) closes to 1e-5 to 1.7e-4 of the eroded
   bedrock, for U, Th and K alike, in every run. That includes the two seeds that run through the
   2.8–2.0 Ga rescale (−3e-5 and −9e-5 at 2200 Myr), so the rescale of the sediment and the books is
   consistent. The residual is not a drift:
   - It is zero to rounding (≈1e-14) until a discrete jump, always negative (elements lost). After
     the jump it shrinks only because the cumulative eroded flux keeps growing.
   - The jumps fall in the same snapshot intervals as the carbon cycle's "lost with crust" counter:
     seed 1 at 300 Myr, seed 3 at 500, seed 6 at 300 and 600, seed 0 at 100 Myr.
   - So the residual is sediment on crust samples that the model removes (hidden samples of merged
     or removed plates). That path has a counter for carbon but none for the elements.

   Its size, ≲0.5 % of the standing inventory and ~1e-4 of the throughput, is acceptable. A `lost
   with crust` element counter, like carbon's, would close the books exactly. That would be nice to
   have, not a blocker.

   Caveat: the closure checks the sediment side only. The crust side (that stacked and accreted
   elements arrive in the crust's layers) is covered by unit tests. The per-phase transfer checks of
   plan §6 are not in the log, and the runs did not use `--material-budget`.

2. **Real effects (mechanistic, sign-consistent):**
   - **Crust radiogenic heat:** +0.37 TW (sed) and +0.45 TW (noinv), 8/8 seeds each, MW p ≈ 0.002
     (Holm-significant for sed). Of this, about 0.24 TW is the new sediment heat, which is counted in
     the crust's heat. The crystalline crust gains +0.13 and +0.20 TW, which is not significant
     (6/8 and 7/8 seeds).
   - **Withheld for sediment:** sed books +0.17 TW into the mantle for the felsic sediment's
     complement, noinv −0.25 TW (= −sediment heat, by construction).
   - **Total withheld (time series):** at 100–300 Myr, before the seeds have diverged much, the
     total differs from ref by almost exactly that term: sed +0.18 to +0.23 TW, noinv −0.22 to
     −0.35 TW. Over 500–1000 Myr it is sed +0.06 TW (4/8 seeds, p 0.33, noise) and noinv −0.22 TW
     (2/8 seeds, MW p 0.065). noinv minus sed is −0.29 TW (0/8 seeds, MW p 0.015).
   - **T_p:** noinv −3.9 K against ref (8/8 seeds lower, Wilcoxon p 0.008, MW 0.16; not
     Holm-significant). sed: +0.05 K. The sign and size fit ~0.3–0.4 TW less mantle heat over
     ~1 Gyr. I count it as real but tiny.

3. **Seed noise (no mechanism, or mechanism ≪ spread):**
   - **Continental surface heat flow:** sed +1.3 and noinv +3.0 mW/m², against an across-seed SD of
     about 3.6 in the paired differences. Expected about +1.6 mW/m²: 41 % of the sediment heat lies
     on continental cells, and the crystalline gain also adds to it. The observed values are
     consistent with that but not resolved.
   - **Continental Moho:** main itself is at 1046 °C (> 50 km: 1248 °C), which reproduces #284's hot
     main. sed is at +30 K and noinv at +66 K, against paired SDs of about 85 K. The result is
     driven by ref's cold seeds: seed 2 at 925 °C and seed 7 at 965 °C, with noinv − ref at +211 K
     for seed 2.
   - **Melt budget:** felsic melt +0.16 and +1.4 Gt/yr (SD ≈ 4; noinv has one seed at 15 Gt/yr).
   - Land, continental area, sediment stock (−15 %, 3/8 seeds) and crustal thickness show no
     effect.

4. **Plausibility:**
   - **Continental sediment heat production:** 1.25 µW/m³ (sed) and 1.36 µW/m³ (noinv) at
     3.5–3.0 Ga. That is 0.85 of the top layer's 1.46 µW/m³ per volume, diluted by the mafic and
     carbonate parts.
   - **Per felsic mass:** 1.20× new crust, equal to its source, the top layer at 1.22×. That is
     right for a model without grain-size or weathering fractionation of Th, U and K.
   - **Comparison with Earth:** this sediment holds about half the HPE of modern GLOSS (≈1.0 µW/m³
     today, ≈2× that at 3.2 Ga), because the model's Archean crust enrichment is E = 0.47. That
     consistency is inherited from #268, not a #285 issue.
   - **After the rescale:** the sediment drops to 0.56–0.58× new crust, tracking the top layer
     (0.58–0.63×) as it should: new crust became richer.
   - **Sediment stock:** 5e8 Gt, 2.2 % of the felsic mass. That is low against Earth's
     sedimentary shell (~10 % of continental crust mass), but the model turns buried sediment into
     metasediment crust. This is main's routing.
   - **Fate of eroded elements (cumulative, sed):**

     | fate | share |
     |---|---|
     | subducted | 48 ± 3 % |
     | subduction-eroded | 3.6 % |
     | accreted into wedges | 22 ± 3 % |
     | stacked | 10 ± 3 % |
     | buried | 9 ± 2 % |
     | still in sediment | 6 ± 4 % |

     So about 52 % returns to the mantle and about 41 % to the crust. That is plausible for a
     fast-plate, shelf-poor Archean planet, though on the high side compared with modern Earth
     (sediment subduction ≈ 20–30 % of the erosion flux, with much stored on passive margins). It
     follows main's sediment routing: 68 % of denudation goes to ocean basins.

5. **#282's "+0.5 TW sediment gap" is mostly not a gap.** The crystalline crust's heat per felsic
   mass against new crust barely moves: 0.933 (ref) to 0.940 (sed) and 0.939 (noinv). Only the
   ~41 % of eroded elements that return to the crust come back richer (1.2 instead of 1.0). The rest
   of the crust's deficit is real: preferential erosion of the HPE-rich top followed by sediment
   subduction returns those elements to the mantle, which is an Earth-like flux. The write-up must
   say this, and must not claim that #285 removed #282's +0.5 TW. In the default variant the total
   withheld is unchanged within noise.

6. **Choice of variant.** The only physical difference between the variants is the mantle booking:
   ±0.2 TW of mantle heat against ref (0.4 TW between them), worth about 4 K of T_p.
   - **Default (felsic sediment in the inventory)** is the more defensible one. It extends #268's
     own convention: every kg of felsic material implies C per kg in the planet's inventory, of
     which the crust holds P·w. The planet's HPE total then no longer depends on whether felsic
     material is rock, sediment or in transit. Erosion cannot change a planet's element budget.
   - **noinv** keeps main's quirk: the planet's inventory falls while felsic material sits as
     sediment and rises again on burial. A transient storage state then controls mantle heating.
     Its appealing outcome (heat moved one for one from the mantle to the surface, matching #282's
     original expectation) comes from that shrinking reference, not from physics.

   I recommend the default. The choice is a model convention with small consequences, so it is fine
   to make it with this justification and to tell Sebastian. It is not a blocking decision. Keeping
   the switch as a sensitivity option is reasonable.

7. **Suspicious or to note:**
   - **Moho warmer in both variants:** the two variants are compared against the same 8 ref seeds,
     several of which happen to be cold, so both look warmer together. sed vs noinv is +36 K, also
     not significant. There is no strong mechanism:
     - sediment heat is excluded from the Moho by design;
     - noinv's mantle is cooler, which would cool the Moho;
     - collision-stacked metasediment is underthrust (`Placement::Bottom`), so its extra 0.2× heat
       per felsic mass does reach mid- or lower-crust depth, but that is ≲10 % of the eroded flux,
       and it amounts to a few K at most.

     If the Moho matters for the PR, use more seeds; otherwise report it as not significant.
   - **sed-noinv's larger effects** in Moho, melt, land and heat flow are chaos. Only withheld,
     mantle radiogenic heat and T_p are mechanistically expected to differ between the variants.
   - The across-seed spread of crust heat in sed is small (SD 0.06 against ref's 0.24 TW). This is
     probably chance with n = 8; noinv's spread is 0.21 TW.
   - The table's runtime row (sed +35 %) is GitHub hardware and must not be quoted. Rely on the
     separate local check.
   - Main's quirk that eroded carbonate counts as felsic transit mass dilutes the sediment's ratio
     by ≤2 % (1.20 vs the top layer's 1.22). It is negligible.

## What the results write-up must say

- The element books close to ≤1.7e-4 of the eroded flux. The residual is crust lost with removed
  samples (the same events as carbon's "lost with crust"), negative and step-like, not a drift.
- What is real: crust heat +0.37/+0.45 TW, which includes 0.24 TW of sediment heat; the mantle
  booking ±0.2 TW by variant; T_p −4 K for noinv only.
- Moho, continental heat flow, melt and land are within seed noise. Main's continental Moho itself
  is 1046 °C.
- The #282 deficit is mostly a physical erosion → subduction return flux, not a sediment gap; the
  crust's ratio moves only 0.933 → 0.940.
- The sediment HPE (1.25 µW/m³, 1.2× new crust) and the fate shares (≈52 % to the mantle) are
  plausible for this model and planet.
- The variant choice is a convention: the default is recommended, with the reasoning in finding 6.

## Verdict

The implementation does what #285 asks: the elements follow the sediment through every path and are
conserved to ~1e-4. The heat effects are small and physically consistent. The default variant is the
defensible one. The only significant change in the planet's heat budget is that ~0.24 TW of
radiogenic heat now sits in the sediment at the surface. Main's own hot Moho is unrelated. Ready for
a PR, provided the write-up states finding 5 and treats the Moho and heat-flow differences as noise.
