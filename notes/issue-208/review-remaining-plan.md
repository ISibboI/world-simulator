# Review of remaining.md and remaining-plan.md (#208 remainder)

Reviewer: independent agent, 2026-12-19, code at `f457382`. Review only: no code, no runs.

## Verdict

Most of the code claims hold (file:line below). The plan is a usable work order: steps can be
checked one by one, the switch design can be exactly bit-identical, and the run count adds up.
Two things should be fixed before the owner sees it. remaining.md promises a cold-mantle spot
check that was never filled in. And the main literature support for piece A (Korenaga, Planavsky
& Evans 2017) is described in the opposite sense to the repo's own earlier note. Several
should-fix items concern piece B's cold end (it reaches zero inside the run lengths), piece A's
residue term (it shrinks when crust is eroded), and a few overclaims.

## Findings

### 1. Unfilled "Cold mantle: does the code survive?" section — blocker (for posting)
- remaining.md says "A cold-mantle spot check is recorded in § …" and the section says "*(filled
  in from the spot check; see the end of this file)*". The file ends without any such check.
- What the code does below 1262.5 °C, from reading it: `normal_ridge_thickness` clamps to 0
  (crust.rs:55). `ridge_excess_melt` then divides by `.max(1.0)` (crust.rs:99–100), so new
  crust gets a tracer of 1 − 2.03×10⁷ ≈ **−2×10⁷** on zero thickness. That is finite, and its
  mass is 0 because `excess_melt_mass` multiplies by the thickness, so mixing stays guarded
  (`FloorMix::excess`, crust.rs:466–472; crust.rs:867–871). `ridge_carbon_per_melt` becomes
  ~10⁷ per kg (thermal.rs:473–474), but it multiplies zero new mass. So I expect no panic, but
  nothing tests this. Zero-thickness crust also drops out of every `thickness * density <= 0`
  filter, for example the sea-floor alteration capacity at mod.rs:2003.
- **Change:** either delete the sentence and the heading, or fill them with the reading above and
  label it "reading only, not run". Do not post a promise of a check.

### 2. KPE 2017 is cited in the opposite sense to notes/issue-208/phase3/ocean-volume.md — blocker (for decision 2)
- remaining.md § A and plan § A(1) say: "the basin-geometry half of Korenaga, Planavsky & Evans's
  (2017) freeboard argument (shallower basins over a hot mantle …)". The plan adds "Korenaga
  (2006) and KPE (2017) use exactly this pair".
- ocean-volume.md §2 (lines 19–28) reads KPE 2017 the other way. There, the continents were
  relatively *more* buoyant in the past (slow plates, older and deeper sea floor), so a constant
  freeboard needs *more* water. That note says this model's basins "do the opposite".
- At least one of the two readings is wrong. The owner already decided the 1.25× ocean on
  ocean-volume.md's reading.
- **Change:** re-read KPE 2017 §§ on the freeboard and basin volume (and Korenaga 2006 on the
  depleted lid). Then cite it only for what it says. Justify A by the physics alone: the
  residue buoyancy and α ΔT are both already in the model's forces. That argument is enough by
  itself.

### 3. Piece B still reaches zero crust within the run lengths — should fix
- The column law is zero at 1120 °C. remaining-history.py (rerun, output identical to the note)
  gives 1179 °C at 4500 Myr and 1102 °C at 5000 Myr for the "flat" law. The flat law is #275's
  own measured loss. So with that law, 1120 °C is crossed near **~4900 Myr**. remaining.md says
  runs may go on to 5900 Myr.
- Plan Risks ("with B the crust stays physical") and Decision 3 ("crust stays > 0 in a cold
  mantle") are therefore overclaims for long runs.
- The cold gate (1280 °C) and the audit (1250/1300 °C) do not test 1100–1150 °C.
- **Change:** say that B moves the zero from ~3900 to ~4900 Myr under the flat law. Add 1150
  and 1100 °C to the audit's unit tests. Make the smoke test assert "finite, no panic" at
  1100 °C with B on. That a real mantle this cold would still melt a little (wet melting; the
  code's `WET_SOLIDUS_OFFSET`, lithosphere.rs:70) belongs in the text, not in the code.

### 4. B is *thinner* than main's line between 1350 and ~1495 °C — should fix (owner's framing)
- Solving 7(1+x/230)² = 7 + 0.08x gives x = 144.6 K, i.e. T_p = 1494.6 °C.
- Below that the column law gives less crust: 14.4 km against 15.0 at 1450 °C. It therefore also
  gives less extra melt, less residue (A), a deeper sea floor and less ridge CO₂ per area. By
  the offline history the mantle is in this range from ~1600 Myr to ~2600–2700 Myr.
- Decision 3 mentions only the hot end ("24.5–27.4 instead of 23–25").
- **Change:** add the crossover to Decision 3 and to B's expected results. In the 4000 Myr
  analysis, compare the arms in 500 Myr windows so that the sign change is visible.

### 5. The residue term shrinks when crust is eroded or thinned, and erosion's isostasy does not know it — should fix
- In the plan, m_x = `excess_melt × thickness × ρ × (1−felsic)`. The tracer is "kept where crust
  is removed" (crust.rs:181–186), so removing crust from the top removes residue buoyancy in
  proportion. Physically the residue sits in the mantle lithosphere and stays.
- Erosion predicts the surface response from `removal_isostatic_density` (crust.rs:586–594, via
  mod.rs:2574 → erosion.rs:345). With A on, the true response per metre of hot crust removed is
  larger by β·tracer·ρ/ρ_m. At the 1575 °C ridge that is 0.04·0.73·2980/3300 ≈ 0.026 m/m against
  dry_response 0.097: about 27% off for thermal_weight = 1 columns that erode (arcs above sea
  level).
- **Change:** either add the residue derivative to `removal_isostatic_density` when the switch is
  on (the simplest consistent fix), or state the approximation. In both cases, add a unit test:
  "removing Δh from the top changes `dry_elevation` by what `removal_isostatic_density`
  predicts", for a hot oceanic and a hot arc sample.

### 6. "Elevation does not enter the plate forces" hides other paths — should fix
- `dry_elevation` drives several processes: crustal flow (boundaries.rs:233, 249), hole flow
  (boundaries.rs:1200), sample matching by height tolerance (matching.rs:498, 527, 851), and
  sea-floor alteration capacity and weathering, through submergence (mod.rs:2004, 3190). Erosion
  and climate respond through the land area.
- The acceptance item "tectonics does not change beyond the seed spread" can still hold. But the
  sentence "elevation does not enter the plate forces; if speed … move, find the path" should list
  these paths. `Isostasy` must also reach matching.rs, which runs per plate.
- **Change:** list the paths in A § Design and in the acceptance criteria.

### 7. `Coupling::thermal` is 1.0 whenever `lithosphere.column=0` — should fix
- lithosphere.rs:799–806 returns early before `coupling.thermal` is set. That happens when
  `params.column` is off, and also at exactly 1350 °C (`reference`, line 735).
- With `column=0`, A's `elevation_thermal` silently does nothing.
- **Change:** say so in the design, or compute s for A from T_p directly with an exact
  `T_p == 1350` branch. Add a test for the combination.

### 8. A with B off has a jump at zero crust — should fix
- With the linear law, crust that is 10 m thick gives m_x = Hρ − H₀ρ₀ ≈ −20.3×10⁶ kg/m², i.e.
  **−246 m** dry. Crust that is exactly 0 m thick gives m_x = 0 (tracer × 0). Under B the same
  jump appears at ≤ 1120 °C.
- **Change:** either forbid A without B (document it, assert it in `set`), or define the residue
  from the mantle excess at formation rather than from the current crust. At least add a
  continuity test near the zero.

### 9. Physics of the column law: fair, but the uncertainty should be stated — should fix (text only)
- Arithmetic checked: P₀ = 230/115 = 2.0 GPa; dF/dP = 2·7000·2900·9.81/(2×10⁹)² = 9.96×10⁻¹¹
  Pa⁻¹ = **10%/GPa**. Table values: 0.85 / 2.67 / 4.29 / 14.4 / 24.5 / 27.4 / 30.5 km, all
  correct. The slope at 1350 °C is 61 m/K.
- Hot end:
  - At 1550 °C, F_max ≈ 10%/GPa × 3.7 GPa ≈ 37%. That is past cpx-out (~20–25%), where the
    productivity drops (Asimow et al. 2001). This pushes h down.
  - The column's top is the base of a 25 km crust (~0.8 GPa), not the surface. This also pushes
    h down.
  - Hirschmann's solidus is concave (−5.1 P² term), so P₀ grows faster than linearly with T_p.
    This pushes h up.
  - The net is unknown. Herzberg et al.'s 25–35 km is the right outside check.
- Cold end: the 1120 °C intercept is the dry solidus at the surface. Fine for a dry law.
- "No free parameter" is true *given* the 1120 °C intercept and the 7 km / 2 GPa reference pair.
  The 10%/GPa is a consistency check of that pair, not an independent test.
- **Change:** one sentence each on these three effects. Report the hot-end crust as "±~20%
  (law form)".
- Point in favour of B: underplating.rs:17–25 already assumes a triangular column,
  F(z) = (2 h_r ρ_r/(z_s ρ_m))(z_s−z)/z_s. Its implied productivity is constant only if
  h ∝ z_s², i.e. with B. Under the line it varies by ~0.7–0.94×. Mention this.

### 10. `SURFACE_SOLIDUS` has three copies, not two — minor
- thermal.rs:75, lithosphere.rs:58, **underplating.rs:44**. **Change:** fix the plan's sentence
  and include underplating.rs in the move.

### 11. Piece A's arithmetic and sign — checked, with two corrections — should fix / minor
- Residue: 25 000·2980 − 7000·2900 = 54.2×10⁶ kg/m²; × 0.04 / 3300 = **657 m** dry; × 1.4537
  (`WATER_LOADING`, isostasy.rs:42) = 955 m. With B: 61.4×10⁶ kg/m², 744 / 1081 m. Correct.
- Thermal: `thermal_uplift(0)` = 3051/1.4537 = 2099 m; × 0.167 = 351 m dry, 510 m wet. Correct.
- Displacement: 1.1 km × 65% oceanic cells × 5.1×10¹⁴ m² = 3.6×10¹⁷ m³ = **0.27** of today's
  ocean. Correct. With water loading, raising the floor moves the shoreline by ~0.76 km (dry);
  adding 0.27 oceans moves it by ~0.69 km. So the 1.25×→1.5× analogue is fair, within ~10%.
- Sign of the thermal term: right. The model compensates against fully cooled floor
  (crust.rs:150–154), and continents have `thermal_weight` 0. A hotter mantle increases the relief
  of young floor relative to both, so `s × thermal_uplift(age)` is the consistent choice.
- Omitted and should be named: the model's own lid gets thicker in a hot mantle (`LidShape.dry`
  ∝ T_p − 1120: 62 → 116 km at 1550 °C, lithosphere.rs:462). A thicker plate deepens the old floor
  beyond α ΔT. Korenaga's point is that its depletion largely offsets this. Name it as not
  modelled, with that reason.
- No double count found: the reference residue is in GDH1; the extra crust is in
  `crustal_buoyancy`; dynamic topography has zero mean (mod.rs:995–997).
- **Minor:** "the mantle temperature changes by < 3 K per 100 Myr" is wrong late in a run: 10–14 K
  per 100 Myr at 4000 Myr. The conclusion still holds: ~1% of s, < 10 m.
- **Suggested check:** compare the ridge-crest shallowing per kelvin of A+B (my estimate at
  +100 K with B: crust 719 + residue 267 + thermal 157 = 1143 m dry ≈ **17 m/K** wet; without A
  ≈ 10 m/K) with the global MORB axial-depth systematics (Klein & Langmuir 1987; Dalton et al.
  2014). The implementer must read the literature value from the papers; I did not verify it. This
  is a physics check that is not a target, and it is the best available one for β.

### 12. Offline integration: reproduced, reading slightly too reassuring — should fix
- Rerun gives the note's table exactly. Inputs checked: H(1000) = 13·2.346 + 7.03 − 4.9 = 32.6 TW
  (thermal.rs:740–783); core 10 TW constant (thermal.rs:176, 742); C = 5×10²⁷ (thermal.rs:177);
  isotopes as in thermal.rs:84–97. "4 TW over 3 Gyr = 75 K": 75.7 K, correct.
- The model's two measurements disagree: #275 says the loss is flat with T_p, #272 says 36–39.5 TW
  at 1350 °C. The flat law is the one measured with the full model, and it gives the cold end
  (1253 °C, −140 K/Gyr). Calling 1250 "at the edge" understates that.
- "Cools … by ~260–320 K in 3 Gyr in every case" is not true of the classical row (125 K).
- **Change:** say that the model's own fixed-mantle sweep points to the cold end and that step 0
  decides. Drop "in every case".

### 13. Step 0 bands were set knowing the prediction — minor
- The T_p band 1250–1450 °C starts exactly at the flat-law value (1253). The cooling band
  (−30 to −150 K/Gyr) ends just beyond it (−140). The text says "stated beforehand".
- **Change:** take the band from the cited range (1280–1400 °C) and report 1250–1280 as "below
  Earth's ridges, explained by #272's margin cells" if it occurs. Or say openly that the band was
  widened to the prediction.

### 14. Acceptance items that read like targets — should fix
- "The land share **rises** from 1000 to 4000 Myr" is a prediction. Continental area drift, #235
  or #304 could break it without A being wrong. Make it an expected direction: if it fails,
  explain it by its mechanism.
- "The cold gate makes ridge crust of 3–4 km" is a unit consequence of the law (3.39 km × the
  slow-spreading factor). Keep it as a plumbing check, not physics acceptance.

### 15. Runs — count right, one gating change suggested — should fix
- 7+8+8+8+2+8 = 41. Reserves give 57, or **58** if main has moved: then M4000 is 8 runs, not 7.
  In 1000 Myr units: 28+2.4+2.4+8+0.4+32 = 73.2. At 31–41 min each that is ~38–50 h of runners,
  as stated.
- AB4000 is 32 of the 73 units and is submitted together with AB1000. **Change:** submit AB4000
  only after AB1000 passes. If AB1000 fails, that saves ~44% of the plan's runner time.
- State of the inputs at review time:
  - `~/baselines/runs/f457382-main-8x1000` is registered (INDEX.tsv line 5) but still empty: it
    is being produced.
  - The 5000 Myr seed 0 run is `r1219-124535-9a9a-issue-299`. It is placed **local**
    (INDEX.tsv line 4) and was still queued. Locally at low priority it may take much longer
    than a runner.
  - Name the full request id, and add "if it has not finished when step 0 starts, submit seed 0
    as well".

### 16. Ocean volume "only falls by escape" — minor
- `remove_water` also takes negative volumes ("#202: water made by the chemistry of the air",
  mod.rs:1752). Lakes hold water away from the ocean (mod.rs:1741–1745).
- **Change:** "changes only by escape and #202's water from air chemistry (and lake storage)".

### 17. Gaps against #208 and the earlier notes — minor
- #208 says tidal braking is "rate-dependent". The day is a fixed table (rotation.rs:62–90; 24.0 h
  at 4000 Myr confirmed, +2.85 h/Gyr after). It does not follow this planet's ocean basins or
  continents. remaining.md treats it as an input by decision, which is fine. The closing comment
  on #208 should name that decision explicitly.
- The phase-1 follow-ups (initial cover by epoch, net continental growth) are settled: the barren
  epoch 0 start has no sediment (presets.rs:285), and the crust is near-steady per #239. Nothing
  else unassigned was found.
- Phase 3's "±1 km freeboard" list (phase3/results.md:120) had three items. The third, slower
  plates, is now emergent through #275. remaining.md could say so in one line.

### 18. Verified as stated (no change needed)
- `dry_elevation` = buoyancy + sediment + `thermal_weight × thermal_uplift(age)` − COMPENSATION.
  It has no residue term and no T_p scaling (crust.rs:553–558). The forces do have both:
  `depletion_buoyancy` in `column_shallow` and `column_deep` (lithosphere.rs:930–949); ridge push
  × thermal (dynamics.rs:890); slab suction (dynamics.rs:1343); the criterion (lithosphere.rs:819–834).
- Linear law, zero at 1350 − 7000/80 = 1262.5 °C (crust.rs:31, 55); marked "provisional"
  (crust.rs:29–31).
- Plume parameters are constant (mantle.rs:135–137; volcanism.rs:104–111). volcanism.rs does not
  read the mantle temperature.
- Bit identity is feasible:
  - At excess = 0, r = 230/230 = 1.0 exactly, so h = 7000.0.
  - `ridge_excess_melt`, `ridge_crust_density` and `ridge_carbon_per_melt` return early at 0.
  - At 1350 °C every tracer is +0.0, and `thermal` is 1.0 via the early return.
  - The `x + 0.0` caution is right.
- Call-site counts match grep within a few. The sea-level budget claim is right: `evolve_mantle`
  runs before the tectonics solve (mod.rs:1694–1698). Note that a `mantle` term already exists
  for dynamic topography; name a new term distinctly.

### 19. Citations (from memory, low confidence; for the implementer to check)
- Urey ratio "0.2–0.5, Korenaga 2008": the 0.21–0.49 range is, as far as I remember, Jaupart et
  al. (2007/2015). Korenaga 2008 gives a lower central value (~0.2–0.3). Check it.
- "50–190 K/Gyr from the heat budget (Jaupart et al. 2015)": I could not confirm the range.
- "Q_c within 1–2× today's (O'Rourke, Korenaga & Stevenson 2017)": plausible, but unverified.
- All other references look correctly placed (journals, volumes, pages).

## Work-order clarity (could another agent execute it?)
Yes, mostly. Ambiguities to resolve:
- which `excess` builds `RidgeMelt` in `Coupling::new` (the step's, or the reference's for
  `Coupling::deep`);
- where `Isostasy` lives for `matching.rs` (it runs per plate, without the `Simulation`);
- whether A without B is a supported combination (finding 8);
- whether a viewer checkbox is in scope (it reads as optional; say "no UI change" or decide).
