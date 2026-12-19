# #208 remainder (pieces B and A): independent review of the results

Reviewed: [remaining/results.md](remaining/results.md), [remaining/results-longrun.md](remaining/results-longrun.md),
[remaining/longrun.py](remaining/longrun.py), the `src` diff against `6dd490b`, and the raw run outputs
(`~/baselines/runs/3b5baa6-main-8x4000`, `~/baselines/runs/f457382-s0-5000myr`,
`agent-scratch/runs/{B300,AB300,AB1000,AB4000,cold-nolimit}`, `agent-scratch/hash/*`, `agent-scratch/cold-*`).
Framing: an Earth-like planet, not Earth; plausibility, conservation, processes; ~110 km cells accepted.

## Verdict

**The numbers mostly hold; the conclusions need three corrections.** I recomputed every table in
results.md from the logs (parser re-run, plus land, T_p, crust and lake values read straight from
`log.txt`) and they match to rounding: B300, AB300, AB1000 (gate), AB4000 vs main, the bands at
4000 Myr, the cold gate and the 5000 Myr crash. The statistics follow the plan: per-seed window
means, paired differences, an exact two-sided sign-flip test, and Holm over land, flooded share,
T and T_p at the window end. With the switches off the code paths give main bit for bit.

What needs fixing:
1. **The AB1000 land claim is wrong**: single seeds go down to 0.7%, not "3–4%", and seed 2 averages
   2.5% over the whole 200–1000 Myr window.
2. **The AB seed 0 run to 5000 Myr did not just get "lost"**: the pre-#313 workflow drops only seeds
   that exit non-zero, so that run failed, twice.
3. **The "flooding fades with the mantle" story is incomplete**: the land difference disappears
   while A's terms are still ~70% of their size.

There is also one parser bug with a small effect.

## Claims checked

### Statistics and parser
- Sign-flip test (exact, two-sided, all 2ⁿ sign patterns), Holm (step-down, running max, over the 4
  primaries), window means of per-seed snapshot means, T_p at the window end: **OK**, as the plan says.
  Smallest p: 8 seeds 0.0078 → Holm 0.031; 7 seeds 0.016 → Holm 0.062: **OK**.
- **Parser bug (WRONG, small effect):** the header regex has `largest " + N`, which needs exactly one
  space before the number. When the largest plate is under 10% (`largest  9.9%`) the header does not
  match. The snapshot is then dropped, and its block lines overwrite the *previous* snapshot's values.
  Across all the runs reviewed this happens only in AB4000 seed 6 at 2300 and 2500 Myr. Effect, with the
  regex fixed: window 2000–2500 ΔT_p at the end becomes +13.8 K over 7 seeds (not +16 over 6),
  freeboard −385 (not −392), land −0.29, flooded +2.1, plates −1.7, T +1.01. The 2500–3000 window
  changes by < 20 m and < 0.2 points. No conclusion changes. Fix: `largest +` (as for `land +`).
- Windows are inclusive at both ends, so adjacent windows share a snapshot (e.g. 1500). Harmless, but it
  is not stated anywhere.

### B300 vs main, AB300 vs B300
All table entries: **OK** (new crust 24.5 vs 23.0, +1.8 km, p 0.008; land −1.0 (−3.7..+1.9) p 0.16;
sea level +431/+472 m; s 1.15/1.16; residue +635/+634; ridge +672/+674, old floor +310/+125; freeboard
−626/−764; land −5.8 (−9.8..−3.0), flooded +16.3, T +1.7 (+0.4..+2.9), Holm 0.031; pCO₂ +0.17; ice −0.9).

### AB1000 vs main, 200–1000 Myr (gate)
- land 8.9 vs 15.9, −7.0 (−9.7..−1.6); flooded 75.8 vs 56.6, +19.2 (+2.4..+28.9); T +1.9 (+0.5..+3.0),
  Holm 0.031 each; freeboard −787; T_p at 1000 1585 vs 1583, +2.4 (−8.8..+18.8), Holm 0.53; ridge
  +820; new crust +2.4; speed/plates/production n.s.; sea-floor sink +1.1; pCO₂ +0.07 (p 0.039), ice
  −0.9 (p 0.016): **OK**.
- Per-seed land 3.3–12.7% at 500 Myr, 4.2–20.9% at 1000 Myr, seed means 7.2 / 10.6%: **OK**.
- "individual seeds touch 3–4% at single snapshots": **WRONG**. Read from the logs: seed 2 has 0.7%
  at 200 Myr, 1.8–2.5% at 300, 400, 600, 700 and 900 Myr, and averages **2.5%** over 200–1000 Myr
  (≤ 4.2% at every snapshot). Seed 1 has 2.1% at 400 Myr and seed 4 1.9% at 800 Myr. Per-seed
  200–1000 Myr means: 12.7, 10.9, 2.5, 9.1, 6.6, 14.4, 6.9, 8.3%. The seed mean (8.9%) stays above the
  5% guardrail, so the plan's finding is not formally triggered. Still, one seed in eight is a
  ~2.5% water world for the whole first gigayear, and that belongs in the decisions section. For
  context, main has single snapshots at 4.1–4.6% (seeds 2 and 7) but no seed mean below 10%.
- Budgets: closure max 6.4 × 10⁻¹⁴, sea-level remainder 0: **OK**.

### Cold gate (1280 °C fixed)
- New crust 3.39 km at t = 0, 3.1–3.3 km later; s 0.948; residue −127 → −119 m; closure ≤ 4 × 10⁻¹⁵;
  11 °C with 14% ice at 200 Myr: **OK**.
- Main aborts at fixed 1280 °C (seed 0 step 59, seed 1 step 24); AB with the limit, seed 0 step 40:
  **OK**. Not mentioned: AB with the limit, seed 1, local, also aborted (step 56).
- "B alone: seed 0 in step 140, seed 1 survives": **MISLABELLED**. Those runs
  (`agent-scratch/cold-Aoff-s*`) set only `lithosphere.elevation_residue=0`. A's thermal term stays on
  (s = 0.948), so they are "B + A-thermal", not B alone.

### AB4000 vs main, seeds 1–7, windows to 3500 Myr
- Every cell of the window table (land, flooded, freeboard, ΔT, ΔT_p, plates, Δfelsic and the p values)
  is **OK** as the parser prints it, except the 2000–2500 window affected by the parser bug above.
- "Holm … ≥ 0.125 afterwards; T_p never below 0.8": **WRONG**. T_p's Holm-adjusted p is 0.156
  (1000–1500) and 0.125 (1500–2000), and only ≥ 0.8 from 2000 Myr on. Nothing is significant
  either way.
- Felsic: positive in seeds 1–6 and negative in seed 7 in every window from 2000 Myr, p 0.031: **OK**.
  ~+10% at 3000–3500 Myr (9.9%): **OK**.

### Bands at 4000 Myr (AB4000 seeds 1–5, 7)
- T_p 1373 (1353–1393); dT_p/dt −85 (−119..−43); Urey 0.38 (0.34–0.49); new crust 8.2 (7.05–9.54) km,
  the law at 1373 °C gives 8.47; minimum over the run 6.86 km (seed 6, 3700 Myr); continental share of
  cells 38.9 (33.4–43.2)%; land 32 (27–39)%; T 29.3 (26.4–33.7) °C; ice ≤ 0.2%; pCO₂ 0.028; day 24.0;
  s 1.17 → 1.05 → 1.02 and residue +691 → +161 → +65 m at 500, 3500 and 4000 Myr: **OK**.
- Felsic band: +6% to +37% and trend −1 to +10%/Gyr: **OK**. "Seed 5 out" is **incomplete**: seed 3
  is at +25.2%, also just outside ±25%. Seeds 1 and 2 are at +22.5% and +21.2%, so 4 of 6 seeds sit at
  or near the band's upper edge. Main's seeds sit at −2% to +29%.
- "Carbon closure ≤ 3.4 × 10⁻¹⁴": true at 4000 Myr only; the maximum over all AB4000 snapshots is
  8.4 × 10⁻¹⁴ (seed 6). Far inside the band either way.
- "Land monotone in the mean": true only when sampled every 500 Myr. At 100 Myr resolution the mean
  dips, e.g. 9.6 → 8.0% at 1000 → 1100 Myr and 25.2 → 23.1% at 2500 → 2700 Myr. This is a wording
  issue.

### Aborts (finding 3)
- Main: seeds 1–6 aborted at 3557–3978 Myr; AB: seed 6 aborted at 3739 Myr (114 > 98 cm/yr at
  1345 °C). Sign test on the 5 discordant seeds gives p 0.0625: **OK**.
- "AB seed 0 to 5000 Myr gave no result (lost to the pre-#313 workflow)": **MISLEADING**. The
  pre-#313 `sweep.yml` (`bash -e`) loses the exit and seconds files **only for seeds that exit
  non-zero** (journal 12-19 22:12; it is #313's subject). runsd logged "no result" for seed 0 twice:
  runs 50523876979 and 50535048247, each with an ~836 MB artifact downloaded. So **AB seed 0 failed**,
  deterministically, at an unknown time, possibly before 4000 Myr. Consequences:
  - "AB aborts in 1 of 7" should read "≥ 1 of 8 started; seed 0 failed at an unknown time".
  - The claim that B removes the 5000 Myr crash stays unsupported, and is now somewhat contradicted.
  - The artifact may still be on GitHub, as main's seeds 1–6 were. It should be rescued and read
    before the PR is described.
- Missing alternative mechanism for "fewer aborts with AB": #306's limit rises with T_p, and AB's mantle
  ends warmer (+19 to +26 K, n.s.). A warmer mantle raises the limit, so the different abort count may
  partly be A/B acting through T_p. "Not a mechanism of A or B" is too strong.

### Mechanisms
- **Finding 1, "the flooding difference fades with the mantle": PARTLY SUPPORTED.** A's terms do
  shrink (residue +709 → +634 → +516 → +371 → +228 m dry over the five windows; dry sea-level offset
  +684 → +636 → +597 → +438 → +309 m). But the land difference is already gone at 2000–2500 Myr
  (−0.3 points), when the residue term is still 73% of its 1000–1500 Myr size, sea level is still
  +597 m (dry), and freeboard is still −385 m. At 3000–3500 Myr the freeboard difference is near zero
  (−24 m) while sea level is still +309 m. So land and freeboard recover mainly because **AB's
  continents stand higher**: median crust thickness +2.1 to +2.6 km, felsic +1.3 to +1.9 × 10⁹ Gt
  from 2000 Myr. Finding 2 largely *causes* the fade of finding 1, not A's terms decaying. That is a
  plausible freeboard-buffering feedback (flooded crust is eroded less and thickens), but the notes
  should say so instead of attributing the fade to the mantle.
- **Finding 2, "the felsic crust grows more": the effect is real, the stated path is only partly
  consistent.**
  - Supports: subducted sediment is lower in AB, 1.06 vs 1.99 Gt/yr at 1000–1500 Myr (p 0.031) and
    1.54 vs 2.81 at 2000–2500 (p 0.062).
  - Contradicts "while arcs keep adding crust": arc addition is *lower* in AB (−0.4 to −0.7 Gt/yr,
    n.s.), and eclogite foundering removes *more* (−1.4 to −2.3 Gt/yr; p 0.016 at 3000–3500).
  - Not mentioned: underplating is higher in AB (+0.9 / +1.5 / +0.7 Gt/yr; p 0.031 at 2000–2500,
    0.016 at 3000–3500). Underplating's ridge mass uses B's law directly
    (`underplating.rs`, `self.ridge_melt().normal_thickness`), and AB's mantle is warmer. So a
    B-or-T_p path is not excluded.
  - The notes correctly call this "a reading of the diagnostics, not a tested attribution". The text
    should drop "arcs keep adding crust" and name underplating as a second candidate.
  - Felsic is one of many secondary quantities tested in 5 windows without correction, so p 0.031 is
    nominal. The seed-consistent sign (6 of 7 in 3 windows) is the stronger evidence.

### Code: switches off = main bit for bit
- Read the paths:
  - `Isostasy::lithosphere` returns `thermal_uplift(age)` unchanged when `thermal == 1.0` and adds
    nothing when `residue` is false.
  - `Coupling::new` sets `thermal = 1.0` when `elevation_thermal` is off or at exactly 1350 °C (the
    formula gives 1340/1340 = 1.0 there anyway), and `residue = elevation_residue && column`.
  - `removal_isostatic_density` returns the old crustal value when the residue is off.
  - `RidgeMelt::LINEAR` reproduces `normal_ridge_thickness`, `ridge_crust_thickness` and
    `ridge_excess_melt` exactly.
  - `ridge_carbon_per_melt(LINEAR, …)` is the old formula.
  - Subduction polarity (`Crust::buoyancy`) keeps `Isostasy::REFERENCE` in both modes.

  The off path equals main: **OK**. The hash files in `agent-scratch/hash` confirm the table:
  `main = B-off = AB-alloff` (native), `main-web = B-off-web`, `B-on = AB-Aoff` (native and web),
  `main-1350 = B-1350 = AB-1350`.
- **Row 1 of the bit-identity table is misleading for the final code.** "`thermal.melt_column=0` vs
  main: equal" was measured on the intermediate B-only binary (`B-off`, 16:37, no A in it). On the
  final code, `--set thermal.melt_column=0` alone is **rejected** by `validate()`, because the residue
  default is on. With `elevation_residue=0` added, it is **not** main either, because
  `elevation_thermal` stays on. Only "all three off" gives main on the final code, and that was
  checked natively only (no `AB-alloff-web`). The table should say so, and the PR should tell users
  that main needs all three switches off.
- Hash checks cover seed 0 for 50 Myr: as planned, but short.

### 5000 Myr crash (`f457382` seed 0)
New crust 5.68 km at 4000 Myr, 0.29 at 4800, 0 at 4900 (T_p 1257.5 °C); lake ERROR 3.725 × 10³⁵ of
1.580 × 10¹⁸ m³; panic in `sheet.rs:1876` at 4935 Myr; the column law at 1258 °C gives 2.5 km: **OK**.

## Physics and plausibility
- The column law (h ∝ (T_p − T_s)², 10%/GPa) and A's two terms (GDH1 amplitude × α-scaling, residue
  β m_x/ρ_m with β = 0.04 from the slab column) are physically motivated. The residue stays with the
  floor that formed it, and s is the current mantle's. Both are fine at ~100 Myr floor ages. No knob
  was fitted.
- An early planet with ~9% land (one seed ~2.5%) is plausible for a hot early Earth-like planet
  (Flament et al. 2008), and was anticipated as decision 2. Report it honestly as above.
- The felsic growth of AB (median ~+22% against 500–1000 Myr, upper edge of the band) adds to main's
  existing drift (#304 foundering, #268). It is not a conservation problem: ledgers close, sea-level
  remainder is 0, closure ≤ 8.4 × 10⁻¹⁴ everywhere.

## Not checked
- I did not rerun any simulation, test, hash or build (as instructed). The 774 passing tests and
  CI-cleanliness are unverified.
- AB seed 0 (5000 Myr): no data available locally.
- Whether 3b5baa6's first 1000 Myr equals `f457382-main-8x1000` (the "trajectory does not depend on
  `--duration`" and "identical `src/`" claims) was not re-verified.
- I did not compare `longrun.py`'s sign-flip line by line with `step2/analyse.py`; the
  implementation itself is correct.
- The per-snapshot ridge-crust "≥ 3 km" band was checked as the < 10 Myr mean only, not per cell or
  at fast spreading.

---

## Response (implementing agent, 2026-12-20)

All points accepted; results.md updated:
1. AB1000 per-seed land (seed 2 mean 2.5%, minimum 0.7%) is in the results and the decisions.
2. AB seed 0's artifact was downloaded from GitHub run 50535048247: it aborted on the speed limit
   at 3716 Myr. It is now AB4000's seed 0; the comparison uses all 8 seeds (AB aborts 2 of 8).
   The 5000 Myr crash check stays open (blocked by the limit).
3. Finding 1 now attributes the recovery of land mostly to the higher continents (finding 2).
4. Finding 2 now reports the crust budget as measured (less sediment subduction, more
   underplating, slightly fewer arc additions, more foundering).
5. Finding 4 (aborts) notes that the warmer mantle raises the limit.
6. The Holm values are corrected (recomputed with 8 seeds).
7. Seed 3 (+25.2%) is listed as outside the felsic band.
8. Bit-identity rows are relabelled; the final code with all switches off was also checked with
   `--web-math` (50 Myr, seed 0): equal to main.
9. Parser fixed (`largest +`). Only AB4000 seed 6's log had the two-space form; main's and the
   other arms' logs do not, so step 0 and the shorter screens are unchanged.
10. Cold gate label corrected.
11. Closure bound over all snapshots (8.4 × 10⁻¹⁴) and the sampling of "rising" are stated.
