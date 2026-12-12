# Review of notes/issue-65/results.md (branch agent/issue-65, 65bfcd9)

Independent evaluation of the write-up against the run data (agent-scratch/runs/base-main,
coupled), eval65.py / eval-runs.txt, the probe (probe-coupling.diff, probe.sh, probe_sum.py,
probe-runs.txt) and `git diff a305a00 HEAD -- src`. Recomputation scripts:
~/tasks/issue-65/tmp/rev.py, ~/tasks/issue-65/tmp/rev2.py (1 core, read-only on the data).

Verdict: the main claim holds. The gap goes from −11.8 K to −2.7 K in every seed, and the
coupling is zero-sum by construction and by the model-level test. Most table numbers reproduce.
The write-up misses one sizeable physics side effect: the coupling flattens the tropical
**zonal SST structure** about fivefold. It also misreports the probe baseline (the "dumped gap"
column is computed wrongly), and parts of the statistics wording and the attribution of the
remainder need correcting. "Closes #65" is defensible on the gap itself. Sebastian should still
see the SST flattening and the borderline inland numbers before merging.

## Must fix

1. **Unreported side effect: tropical zonal SST contrasts collapse.** Every sea surface in the
   coupled belt relaxes towards the *band mean* air with 13 + 18,000·dq_s/dT ≈ 21–45 W/m²/K. That
   damps the east–west structure the gyres, Ekman upwelling and coasts create, not only the
   land–sea contrast. Recomputed from the dumps (ocean cells, |lat| < 25°, std within each 5°
   band, snapshots 500/700/1000, per seed, then the mean):

   | | main | branch |
   |---|---|---|
   | zonal SST std, all ocean cells | 2.19 K (1.90 … 2.69) | 0.45 K (0.44 … 0.48) |
   | same, non-coast ocean cells | 1.91 K | 0.44 K |
   | p5–p95 spread within the band | 6.9 K | 1.4 K |

   The drop is the same in all 8 seeds. Main's ~2 K std and ~6 K spread are Earth-like
   (warm pool against cold tongue, upwelling coasts). 0.4 K is implausibly flat for an Earth-like
   ocean. The WTG argument covers the *free troposphere*. The boundary-layer air over a cold
   tongue is itself cool (trade inversion), so SST anomalies are not relaxed to the band mean at
   ~30–45 W/m²/K. Part of the "tropical sea −2.3 K" also comes from this redistribution, not only
   from heat given to land. Consequences that may already show: cold west coasts, and with them
   B climates and coastal aridity, now depend on a much flatter SST field.
   - Correction: report it in §2 (Side effects) and §5 (Not done / caveats), and add the metric to
     eval65.py.
   - Preferable physics fix (keeps zero-sum, no tuning): couple only land (and lakes) to the
     band's sea-set air. Spread the compensating flux over the band's open ocean per unit area
     instead of relaxing each sea cell to the band mean. Equivalent alternative: give the ocean
     only the share of the exchange needed to balance land and lakes. A cheaper check first:
     rerun the probe with the sea–sea part removed and see whether the gap result stays at ~−2.7 K.
     It should, since the band air is set by the sea mean either way.

2. **The probe's "dumped gap" column is computed wrongly, so the baseline offset is misstated.**
   In probe-coupling.diff the "dumped gap" is `gap(model) + mean(dumped − model)` over lowland,
   i.e. *dumped land − probe sea*. It is not dumped land − dumped sea. That is why the column
   differs between k = 0 and k = 13 for the same dump (seed 0: −10.36 vs −8.76). The true
   dumped gap at 1000 Myr (main dumps, #33 definition, recomputed) is **−12.4 K**. Per seed:
   −11.1, −11.2, −11.6, −10.8, −14.4, −11.5, −14.4, −14.6. The write-up gives −11.6 K. The
   probe baseline (−9.3 K) is therefore ~3.1 K too warm, not ~2.3 K. That matches the write-up's
   own component numbers (land +2.5 K, sea −0.3…−0.8 K → 2.8–3.3 K).
   - Correction: "Its gap is −9.3 K instead of the run's −12.4 K at 1000 Myr (a ~3 K offset: land
     ~2.5 K warmer, sea 0.3–0.8 K colder)". Fix or drop the "dumped gap" column.
   - The component numbers come from the `PROBE dumped-model` lines, which probe.sh filters out
     (`grep "PROBE k"`). They are not in probe-runs.txt, so either keep those lines in the output
     or say where the numbers come from.

## Should fix

3. **The statistics wording understates the robust side effect.** With 8 seeds the smallest
   two-sided sign-flip p is 2/256 = 0.0078. Holm over 17 metrics therefore cannot go below
   17 × 0.0078 = 0.133, so "no side effect is significant after the correction" holds whatever
   the data are and says nothing.
   - Say so explicitly. Then state that the tropical seasonal range falls in 8/8 seeds (−4.3 …
     −7.0 K) and in 16/16 probe cases on fixed geography, so it is a real effect, not noise.
   - The plan said Holm over "~10 metrics". Splitting Köppen into 5 metrics pushes the count to 17.
     That is not wrong, because Holm is valid under any dependence, but note it.
   - The paired sign-flip itself is valid with diverging geography (it only needs independent
     seeds). Pairing just buys little, and the write-up already says so.

4. **Attribution of the remaining −2.7 K.** "Mostly the missing latent heat of wet land" is not
   shown and is partly backwards: wet land that evaporated would be *cooler*.
   - The direct reading is a finite dry conductance against the albedo contrast. Barren land
     (0.37) absorbs tens of W/m² less than the sea, and gap ≈ ΔQ / (k + B) ≈ 25–40 / 15 ≈
     2–3 K. The k-sensitivity (k = 10: −3.6 K, 20: −2.4 K) shows the same thing.
   - Suggested wording: the remainder is what a dry exchange of 13 W/m²/K leaves of the albedo
     deficit. On a barren planet, bare rock without evaporation would on Earth run warmer than
     the sea, because the sea loses latent heat. The model's A/B treat land and sea alike in
     that respect, which a soil-moisture/latent split (#132) would fix. Also say that the value
     depends on k: 13 is at the low end of the plan's 8–25 range.

5. **Acceptance criterion and borderline inland numbers.** The plan's pre-stated criterion was
   "within ~±3 K, inland included". The write-up does not quote it.
   - Inland mean is −2.9 K, and 3 of 8 seeds lie beyond −3 K (−3.10, −3.10, −3.18).
   - At 1000 Myr alone, one seed's overall gap is −3.9 K (per-seed 1000-Myr gaps on the branch:
     −2.1 … −3.9).
   - Quote the criterion and say it is met on the mean and borderline inland. With that, "Closes
     #65" is justified.

6. **Width of the coupled belt in the evaluated window.** "Zero beyond 35° (24 h day; ~28° at
   13.2 h)" does not describe the runs. At 500–1000 Myr the day is 14.5–15.7 h (Hadley edge
   23.3–24.3°), so the coupling is full only to ~19.5–20° and zero from ~29–30°.
   - The gap mask (|lat| < 25°) therefore partly sits in the fade-out.
   - The "subtropical belt 25–40°" with +2 K annual mean and −2…−3 K range is **mostly outside**
     the coupling. Its warming is largely indirect (band transport, the 10° model bands
     straddling the edge, the sea, coarse-cell interpolation), not "lies in the fade-out zone".
   - Restate. It is also a fair counterexample to "outside the coupled belt nothing changes":
     the indirect effect is +2 K at 25–40° and +0.4…0.6 K at 40–60°.

7. **The tropical seasonal range for a barren planet.** The comparison "Earth humid 3–5 K, dry
   interiors 10–20 K; 6 K plausible as an average" leans on humid regions a barren planet does
   not have. All its land is bare and dry, so the relevant Earth analogue is the dry interior
   (10–20 K). 6 K is below that, so the cost is larger than "low end of Earth's range".
   - Also: one probe case (seed 2, 1000 Myr) is 4.57 K, below the pre-stated 5 K flag. The flag
     is "not reached" only on the mean.
   - Labels: the probe's 10–25° range uses elevation < 500 m (eval: < 300 m) and
     warmest − coldest month (eval: |Jul − Jan|).

8. **Table rows not reproducible from the shipped script.** The rows "tropical sea 38.8 → 36.4
   (−2.3)" and "tropical lowland 26.8 → 33.5 (+6.7)" are not produced by eval65.py and are not
   in eval-runs.txt. Recomputed with the gap's masks: sea 38.80 → 36.34 (−2.5), lowland
   0–300 m 27.1 → 33.7 (+6.6). Close, but add them to the script or state the mask.

## Minor

9. The logged residual (~1e-14) is computed from the same `conductance·(air − T)` values that
   are booked, so it checks the `tropical_band_air` identity, not that the columns received the
   heat. The model-level test `the_tropical_coupling_keeps_the_heat_of_every_band` is the real
   conservation evidence. Its ice branch is untested; the plan says it was checked by reading
   only. Say this in §4.

10. Permanent ice (0.39 → 0.18 %) and perennial snow (0.78 → 0.08 % of land) both fall in most
    seeds (raw p 0.09, nearly the smallest possible). These are large relative changes that go
    unmentioned. A likely cause is tropical high ground warmed by the coupling, which also acts
    on high cells. One sentence is enough.

11. The write-up says coast cells "still read a little cold" because of the grid, but the coast
    gap (−1.7) is *smaller* than inland (−2.9). Clarify, or drop the grid explanation for coast
    cells.

12. Probe baseline cause: list the concrete differences from the run instead of "state the dump
    does not hold":
    - the probe passes no monthly precipitation (`&[]`; snow only, so not the tropical cause);
    - the view lacks the lake load correction;
    - a 30-year spin-up plus one update versus the run's persistent state;
    - the greenhouse forcing is read from the log line at the snapshot time (after the step).

    It does not undermine the conclusions. The run-based gap does not use the probe. The coupled
    absolute gap agrees (−2.6 vs −2.7/−2.8), as expected, because the coupling pins land to the
    band air. The only consequence is that the probe's k = 0 → 13 deltas, including the side
    effects, are probably ~25 % smaller than in a faithful baseline (6.7 K vs 9.1 K for the gap).

13. Numerical stability (checked, no issue): the explicit coupling gain dt·k/C is 0.21 for land.
    For lakes (C ≥ 1e7, 2.4 m) it is 0.8 at 38 °C and up to 1.3 at the 50 °C clamp. The lakes'
    implicit damping (B + local diffusion ≥ 22 + in-cell exchange) keeps the update
    non-oscillating, |1 − rk| / (1 + rD) ≈ 0.2. The plan's stability note covers land and the
    mixed layer but not lakes; one line would close that.

## Checked and correct

- Gap, coast and inland numbers and per-seed ranges match eval-runs.txt and my recomputation:
  −11.81 → −2.68, change +7.4 … +11.2.
- The eval masks implement the #33 definition: fine land 0–300 m, no lakes, |lat| < 25°, minus
  the mean ocean t_annual of its 5° band, bands with more than 5 sea cells.
- Holm is implemented correctly over 17 metrics.
- Weathering intensity is higher in 7/8 seeds (seed 6 lower).
- e55bf1d −10.9 K matches check-2026-11-27.md.
- The probe block order is right: the first 16 lines are 1000 Myr (forcing 67.19 = 67.72 − 0.53),
  the last 16 are 500 Myr.
- Probe means recomputed by hand: gap −9.35 → −2.62; 10–25° range 12.36 → 6.38; interior 40–60°
  range −0.49 (−0.13 … −0.78); A-temperature share 0.243 → 0.418; global mean −0.12; into land
  2.63 / 2.33 W/m².
- Code: the band air weighted by share × conductance is exactly zero-sum per band. The fluxes
  are booked into land (explicit part of the implicit step), ocean and lake forcing. A
  lakes-off run has lake_fraction = 0, so there is no leak. k = 0 is bit-identical apart from
  the logging.

## Re-check of the revised write-up (5d0dccd; code c2ffbc6 + 1c88f64)

**Verdict:** the revised write-up is sound and much more honest than the first one. Sections 2–4
reproduce. The "Part of #65" verdict fits the data: the criterion is missed, no seed is inside
−3.0 K, and the closest is −3.06 K. Earlier findings 2–8 and 9–12 are addressed. One claim
about the SST spread is not shown, and one k-sensitivity figure comes from an older design.

**Code.** `tropical_exchange` is exactly zero-sum per band:
- the land and lake gain is Σ share·k·(air − T);
- each coupled cell gives −w·gain/Σw on all of its surfaces, and the shares sum to 1;
- the sea's conductance is 0, so its pattern changes only by the uniform, weight-scaled offset;
- k = 0 now zeroes the weights, lakes included.

That also explains the old probe offset: the first design's latent coupling of sea and lakes
stayed on at k = 0. The new probe baseline reproduces the dumps to 0.0–0.4 K.

**Recomputed and correct:**
- eval-runs-16.txt against the tables in §2 and §3:
  - gap −12.42 → −3.40, per seed −3.06 … −3.87, change +6.8 … +12.1, 73%;
  - sea −2.1, lowland +6.6;
  - SST std 2.15 → 0.99;
  - tropical seasonal range −5.2 in 16/16 seeds;
  - weathering intensity +27% (Holm 0.023), Köppen A +5.7 (Holm 0.032);
  - Holm over 21 metrics.
- Global-mean split by seed batch: seeds 0–7 +0.80 K, seeds 8–15 −0.31 K.
- Section 1 table against sst-spread.txt.
- Every row of the §4 probe table, split by time from probe-runs.txt:
  - gap −12.5 → −3.3 and −11.5 → −3.2;
  - |Jul−Jan| 11.0 → 6.5 (lowest 4.42) and 11.0 → 6.3 (lowest 5.32);
  - interior 40–60° −0.37 (−0.07 … −0.64);
  - 25–40° annual +2.3 / +2.2;
  - A share 0.21 → 0.41 and 0.29 → 0.51;
  - SST spread 2.19 → 0.96 and 2.26 → 0.99;
  - global −0.17 / −0.09;
  - into land 2.6 / 2.4 W/m²;
  - dumped-model offsets: sea +0.03, lowland +0.11 (1000 Myr).

**Should fix**

R1. **"Far from land the spread still drops a little (1.06 → 0.73 K), through the local
diffusion and the currents" is understated, and its cause is not shown.** That is −31%. I
recomputed seeds 0–3 at 600 and 1000 Myr, sea more than 1000 km from land, with 1° bins
(so latitude changes within a bin don't count) and only |lat| < 15°, where w = 1 and the
design gives the sea only a uniform offset. Main 0.71 K, branch 0.40 K (−44%). At 15–25°:
1.06 → 0.76.
- So the far-field pattern does change by about a third to a half, and the design does not
  cause that directly.
- Possible causes: currents carrying the warmer coastal water, or different geography, since the
  runs diverge.
- To settle it, add the far-from-land spread to the fixed-geography probe. Otherwise say
  "drops by a third; cause not isolated (runs diverge geographically)" and drop the mechanism.
- The same goes for "Most of that spread was cold sea next to cold land" in the short answer.
  That is right for the near-land part (excess over far-field 1.05 → 0.26 K), but not for all of
  the halving.

R2. **The k-sensitivity figures come from an older design.** "k = 10: −3.6 K, k = 20: −2.4 K"
are from the 2026-11-27 probe. §2 and §6 use them for "a larger k would reach it". The current
design gives −3.4 K at k = 13, already worse than the old −3.6 K at k = 10. So the old curve does
not transfer, and "k = 20 → −2.4 K, inside ±3 K" is not shown for this design. Either label it as
the old design and unverified, or run the probe once at k = 20. That is cheap: the fixed-geography
probe on 8 seeds. Sebastian's decision about k depends on this number.

**Minor**

R3. The "land evaporation would not close the gap" paragraph is muddled. It says wet land would
sit closer to the sea, then that the model cannot show deserts being warmer. Suggested wording:
"Without land evaporation, the model cannot make dry land warmer than the sea, as real deserts
are. Adding soil moisture (#132) would mostly affect wet land."

R4. "Those first-batch differences were tectonic chance" should read "most likely tectonic
chance". Batch 2 not repeating batch 1 is consistent with noise but does not prove it.

R5. The test `tropical_land_is_about_as_warm_as_the_sea_of_its_latitude` now accepts −7 K (it
was −5 K before) plus a ≥ 4 K warming. The write-up states this honestly. Rename the test or
adjust its doc comment so the name does not overclaim.

R6. The mechanism given for the +0.5–0.6 K at 40–60° ("band means raise the meridional
transport") is plausible but asserted. Write "likely".

The probe also shows the coupled tropical sea at fixed geography 2.4–2.7 K colder than the
dumps (dumped − model +2.66 / +2.35 K at k = 13). That matches the runs' −2.1 K and the 2.5 W/m²
moved into land. The write-up reports the runs' figure, which is enough.
