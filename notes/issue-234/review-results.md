# #234 results: independent evaluation

Reviewer: independent subagent, 2026-12-01. Read-only; no builds or runs. Inputs: the code diff
`dc2e905..cb6ecbc -- src`, [plan.md](plan.md) §7, the draft [results.md](results.md), and the
run logs in `~/tasks/issue-234/runs/` (`barren-new2` = cb6ecbc, `barren-base` = dc2e905,
`barren-new` = earlier seeding, `modern-new` = 8c70727, `modern-base`; `modern-new2` was
incomplete at ~100–200 Myr and is ignored). I recomputed the numbers with my own parsers
(`~/tasks/issue-234/tmp/eval/*.py`) as well as with `analyse.py`. The two agree.

Project goal: an Earth-like planet, not Earth. Earth values below are for orientation only.
Grid effects (~110 km cells) are accepted (#64).

## Verdict

The change does what it should. The altered-crust reservoir is non-negative by construction
and in every seed. The books close to ~1e-14. `lost` is never negative and grows monotonically
in all 12 new seeds, so no path creates carbon. The arc split sums correctly and the mantle
gets exactly (1 − 0.5) of the released altered carbon. The ensemble climate is unchanged
within scatter, and the scatter is smaller. The code paths I checked carry the tracer
consistently, and the off switch looks clean.

There are **no major physics or code bugs**. One **major wording/interpretation error** must be
fixed in results.md: it explains the reservoir growth wrongly. Several numbers or claims are
also slightly off (minor).

## Major

**M1. The reservoir "growth" is spin-up plus the uptake history, not a steady ~0.4/Myr
excess. The stated cause has the wrong sign.**
results.md §1 says the reservoir "grows by ~0.4 × 10¹⁸ mol/Myr: the uptake (8.13) exceeds what
subducts (7.87) plus what is stacked (0.19)… The crust that subducts today was altered at the
higher CO₂ of 100–200 Myr earlier." Three things are wrong:

- **The stacked carbon is not a loss from the reservoir.** `altered_carbon_inventory()` sums
  all samples, including upper-plate crust that received stacked carbon (collision or
  shortening additions carry it). The balance is therefore
  `Δinventory = uptake − subducted − surface-eroded − lost`. The snapshot rates give
  8.13 − 7.87 − 0.04 ≈ **0.22 × 10¹⁸ mol/Myr** (per-seed mean 0.217). That matches the
  measured 200–1000 Myr slope of **0.20** (per seed 0.05–0.36). The ~0.4 figure is only the
  whole-run mean (622 − 287)/1000 = 0.335.
- **Most of the growth is spin-up.** The slope from the seeded start to 200 Myr is
  0.53–1.22/Myr (mean ~0.87). Over 500–1000 Myr it is −0.23 to +0.29 (mean 0.08). Ensemble
  means: 306 (20 Myr) → 460 (200) → 581 (500) → 576/546/541 (600/700/800) → 622 (1000).
  The reservoir plateaus at ~540–620. It is not drifting.
- **The causes are the under-seeded start and a rising uptake.** The start's crust holds
  0.051 mol/kg, while later mid-age and old crust holds 0.085–0.09 mol/kg. The uptake also
  rose from 6.0 (20 Myr) to 9.4 Tmol/yr (500 Myr) once φ was calibrated and degassing grew.
  The crust subducting at any time was altered at the lower uptake of ~60 Myr earlier, so it
  carries less than the current uptake. When the uptake fell again (600–800 Myr: 8.3 → 6.9),
  subduction exceeded uptake and the reservoir shrank (581 → 541). "Higher CO₂ earlier" would
  have made the reservoir shrink, so the text has the sign backwards.
- **Plausibility check: inventory / uptake ≈ 580 / 8.5 ≈ 68 Myr.** This matches the mean ocean
  age (58–71 Myr in the logs), as a steady reservoir should. Suggested text: "After a ~300–500
  Myr spin-up from the under-seeded start, the reservoir levels off at ~550–620 × 10¹⁸ mol
  (inventory / uptake ≈ mean ocean age). It then follows the uptake with a lag of about one
  crust lifetime."

## Minor

**m1. The "minimum over the run" row reports the first snapshot (20 Myr), not the minimum.**
In every seed the per-seed values 347, 424, 258, 260, 266, 286, 298, 309 are the 20 Myr
snapshot. The true minimum is the seeded initial value: 321, 399, 248, 248, 249, 249, 287, 295
× 10¹⁸ mol (mean 287 ± 50). The table itself shows this contradiction: the initial value (287)
is lower than the "minimum" (306). Both are ≥ 0, so the conclusion stands. Relabel the row
"lowest snapshot (20 Myr)" and give the initial as the true minimum. The same applies to the
modern line ("92–190" are 20 Myr values; the initial values on 8c70727 are 36–81). The
sentence "Its minimum is the initial value or just after" is right.

**m2. Closure: the bound is ≤ 2 × 10⁻¹⁴, not ≤ 1 × 10⁻¹⁴.**
The per-seed maxima of |residual|/reservoirs are 9.4, 14, 9.6, 17, 8.2, 8.5, 12 and
20 × 10⁻¹⁵. Base: 9.8 ± 2.7 × 10⁻¹⁵, the same order. Modern ≤ 4 × 10⁻¹³ ✓ (max 3.7e-13 new,
4.2e-13 base).

**m3. "Metamorphic CO₂ +0.09 is not an effect of the change" is not shown.**
Both independent new ensembles show the shift: barren-new2 0.39 ± 0.12 and barren-new
0.40 ± 0.14, against 0.30 ± 0.06 for base (Welch t ≈ 2 each). The difference appears only
after ~400 Myr (400–700 Myr: 0.24 → 0.33; 700–1000 Myr: 0.29 → 0.44). The given explanation
also does not fit the data. The new runs have **less** sediment carbonate (1210 vs 1416) but
**more** "in crust (marble, wedges)" (500 vs 413 × 10¹⁸ mol at 1000 Myr). One possible path is
that eroded altered carbon is reprecipitated as carbonate and can later be buried and
metamorphosed, but its 0.04 Tmol/yr is too small to explain the whole difference alone.
Because base is the off switch (bit-identical by the hash check), the difference is caused by
the change, directly or through chaotic divergence. Suggested wording: "+0.09 Tmol/yr (≈1% of
the budget), seen in both new ensembles; the cause is not identified (chaotic divergence or
indirect via the reprecipitated eroded carbon)." It does not affect the conclusions.

**m4. Early-time numbers.**
Arc deficit against base, ensemble means per bin: 1–10 Myr −1.37; 10–30 −0.58; 30–60 −0.84;
60–100 −0.84; 100–150 −0.72; 150–200 −0.55; 200–400 −0.22 Tmol/yr. results.md says
"0.4–0.8 for ~150 Myr". It is closer to 0.55–0.85 up to 200 Myr, with −1.4 in the first
10 Myr. That first-10-Myr deficit is partly the 3 Myr `degassing_smoothing` buffer filling up;
#227's booked return has no buffer. Step 1: arc altered 0.00 (carbon-free first slab, as
stated); step 2: 1.23. pCO₂ at 60–150 Myr: base 0.475–0.488, new 0.446–0.458 ✓ (approximately
as stated). The earlier seeding (`barren-new`, 0.025 mol/kg) had twice the deficit (−0.9 to
−1.6 up to 200 Myr), so the final seeding is a clear improvement.

**m5. The initial seeding depends on one spin-up step's bottom water.**
The initial uptake is 0.044–0.071 mol/kg (±17%) and follows the first step's bottom water:
−3.8 to +1.8 °C. Four seeds sit at the freezing clamp in `seafloor_uptake` and all give
0.0443. Sub-freezing bottom water at step 1 is a climate spin-up artefact outside this change.
Using φ = 1 rather than the calibrated φ ≈ 1.2 is stated. Acceptable, but worth one sentence
in the caveats.

**m6. Runtime: "no measurable cost" is not shown either way.**
The numbers are right (1084 ± 153 vs 1186 ± 138 s). But both ensembles are split between two
machine classes: new seeds 0–3 ≈ 1240 s and 4–7 ≈ 935 s; base seeds 0–3 ≈ 1055 s and 4–7 ≈
1330 s. The difference is therefore machine noise. The uniform-looking modern runs show
+7% (1403 ± 6 vs 1310 ± 13 s, on 8c70727). Suggested wording: "not resolvable on mixed GitHub
machines". The per-step work (one pass over shown samples plus a `Vec<bool>` of
plates × cells) should be cheap.

**m7. The cap is soft and already acts at this uptake.**
`seafloor_uptake` is `max · (1 − e^{−k/max})`. At U ≈ 0.073 mol/kg, k/max ≈ 0.33, so the
saturation already lowers the law by ~15%. φ absorbs this in calibration. "The cap does not
bind" is true for the samples (max 0.156 < 0.26, and the samples are not capped) but not
entirely for the law.

**m8. Concentration vs ridge production.**
For the age-weighted placement, the saturated concentration is F / (production of new crust).
results.md divides by the **subducted** mass (111 Gt/yr). Mid-age crust at 0.088 vs 0.073 is
also affected by the rising uptake over 0–500 Myr. The grid explanation (healed gaps) may still
be part of it, but it is not the only factor. Low priority.

**m9. Not verifiable from the logs:**
- "#227: 114 Gt/yr subducted crust": the base logs have no such line.
- "No sample ever had a negative or non-finite value": the logs only give the maximum sample.
  Non-negativity follows from construction (only non-negative additions, mass-weighted mixing
  of non-negative values, proportional removal) and the unit tests.

**m10. results.md §2 still says "See §2 below (filled after the run on cb6ecbc)".**
The modern numbers are for 8c70727, which used the old initial seeding (0.0117 ± 0.003
mol/kg). The modern regression on the final code is still missing (modern-new2 is running).

## Verified as stated (barren, 200–1000 Myr means, 8 seeds)

- **Reservoir ≥ 0:** reservoir ≥ 248 × 10¹⁸ mol at all times in all seeds; base minima −306 …
  +7 ✓. At 1000 Myr: 622 ± 95 ✓.
- **Arcs:**
  - total 6.05 ± 0.33 vs 6.27 ± 0.87 ✓;
  - split: wedge 1.67, carbonate 0.44, altered 3.94 ✓; they sum to the arc source ✓;
  - "altered to the mantle" equals "arc altered" in every snapshot line (`slab_return` 0.5) ✓.
- **Subduction and mantle:**
  - subducted 7.87 Tmol/yr, 111 ± 7 Gt/yr at 0.071 mol/kg ✓;
  - into the mantle 4.39 ± 0.26, from the mantle 5.94 ± 0.23 ✓ (= ridges 3.24 + wedge 1.67 +
    plumes 1.04) ✓; net crustal gain ~1.55 Tmol/yr ✓.
- **Climate:**
  - pCO₂ 0.422 ± 0.071 vs 0.410 ± 0.092 ✓; at 1000 Myr 0.350 vs 0.299 ✓;
  - temperature 15.6 ± 0.8 vs 15.9 ± 1.0 °C ✓;
  - φ 1.21 ± 0.16 (1.02–1.53) vs 1.24 ✓.
- **Fluxes:** sources and sinks rows ✓; exogenic carbon at 1000 Myr 111 ± 13 vs 97 ± 21 ✓.
- **Concentrations:** < 20 Myr 0.053, 20–60 0.088, ≥ 60 0.084, max 0.156 ✓. The < 20 Myr value
  matches the expected partial fill with τ = 10 Myr: 0.568 × 0.088 ≈ 0.050.
- **Lost carbon:** 0.31 ± 0.09 × 10¹⁸ mol ✓. That is 0.05% of the reservoir and ~0.004% of the
  ~7900 × 10¹⁸ mol subducted ✓. It never decreases and is never negative ✓.
- **Modern (8c70727):**
  - 24.2 ± 0.5 vs 24.2 ± 0.2 °C ✓;
  - arcs 7.15 vs 7.00 ✓ (altered 3.57, carbonate 1.81, wedge 1.82 ✓);
  - seafloor 7.0 vs 6.5 ✓; φ clamped at 3 in both ✓; lost 0.18 ✓.

## Physical plausibility

- **Concentrations against Earth** (from memory, not checked against sources this session):
  - Earth's global altered-crust carbon uptake is ~1.5–3 Tmol/yr (Alt & Teagle 1999; Gillis &
    Coogan 2011).
  - Earth subducts ~55–70 Gt/yr of oceanic crust, so the bulk column holds roughly
    **0.03–0.05 mol/kg** (~0.15–0.2 wt% CO₂).
  - The upper few hundred metres of lavas hold several times more (~0.1–0.5 mol/kg).
  - The brief's "~0.05–0.1 mol/kg" is at or above the upper end of that bulk range.
- **The model's crust:**
  - It holds **0.07–0.09 mol/kg**, ~2× Earth's bulk. That is plausible for an Earth-like planet
    at ~0.4 bar CO₂ with a φ-calibrated sink of 8 Tmol/yr (~3× Earth's).
  - It stays well under the 0.26 mol/kg cap and far under the Archean greenstone values cited on
    the issue (0.6–1.4 mol/kg in the upper crust).
  - The model subducts more crust (111 vs ~60 Gt/yr), which comes from the existing tectonics,
    not from this change.
  - Inventory ~600 × 10¹⁸ mol vs Earth's ~200–300 × 10¹⁸ (memory) is consistent with 2× the
    concentration.
- **Reservoir:** see M1. It levels off at a residence time equal to the mean ocean age, which is
  physically right.
- **Early time:**
  - The initial crust at φ = 1 is ~0.8× later loading, which gives the ~150–200 Myr arc deficit
    and a pCO₂ dip of ~0.03 bar.
  - The calibration (2e) assumes the steady return `slab_return × seafloor sink`, while the real
    return during the calibration window is still lower. This explains part of the post-ramp
    dip.
  - It is a transient and acceptable, but it should be described as such.
- **Deep mantle return of 50%:** a parameter carried over (Kelemen & Manning 2015 put most
  subducted carbon back to the surface or the overriding lithosphere). It is stated correctly as
  including overriding-plate storage.

## Code review (diff dc2e905..cb6ecbc)

**Conservation.** I checked every carrying path:
- `add_crust_with_carbon` mixes by mass, and the cap removes carbon in proportion;
- `Mixture` and `add_crystalline` (merges, transport);
- the crustal-flow `carbon_in` is weighted by `scaled · density`, the same mass as `incoming_mass`;
- `heal_gap` and `stretch_rift_marking` weight by `given · density`;
- the collision addition is rescaled by `m_crust / m_addition`, so the amount is conserved;
- shortening keeps the concentration at the same mass;
- `thin_from_top` and `thin_from_below` keep density and concentration, so carbon leaves with
  the mass.

Further points:
- **Copies:** I found no `Crust` copy outside tests (`..*self` in `basement()` is only used for
  elevation calculations).
- **Surface erosion:** it only thins (`thin_from_top` clamps), so `eroded` ≥ 0.
- **Reprecipitation:** the eroded mol × `CARBONATE_MOLAR_MASS` is added to `recycled` in kg; the
  units are right.
- **Partition:** `lost = initial + deposited − subducted − eroded − inventory`. The new terms
  enter `to_mantle` and `initial` consistently, as the closure confirms.
- **Rates:** `subducted_altered` combines slab and subduction-erosion carbon in one cumulative
  counter. The `.max(0.0)` on its increment is harmless.
- **Naming:** two "eroded" quantities exist, `TrenchSediment::altered_eroded` (subduction
  erosion, goes into the slab) and `AlteredCarbonFlows::eroded` (surface erosion, goes to
  carbonate). They are booked correctly, but the names invite confusion. Consider renaming the
  first to `altered_subduction_eroded`.
- **Possible path:** `seafloor_burial.max(0.0)`. If the cycle ever booked a negative seafloor
  burial, the samples would not reflect it. That would show up as a closure residual, and the
  residual is ~1e-14, so it does not happen in practice.

**Off switch.**
- `alter_sea_floor` returns early, and the booked reservoir and `returning = rates.subducted`
  branches are unchanged.
- The tracer is hashed only when on, and all additions carry `CrustCarbon::NONE`, so
  `recycled += 0`.
- The new state fields (`arc_*`, `seafloor_uptake`, `wedge_arcs`) are diagnostics only.
- Consistent with the reported bit-identical hashes; I did not re-run that check.

**Determinism.**
- Placement iterates `owners` in cell order and initialisation iterates plates and local
  indices; sums run in a fixed order.
- `erode_overriding_samples` sorts before applying; `exp` and `exp_m1` come via `crate::math`.
- I found no hash-map iteration that feeds results.

**Tests.** They cover exact placement, initial seeding, `add_crust` carrying, the tectonic
tracer balance (lost ≥ 0, ≤ 2%), the cycle buffer, book closure (held and active, with and
without carbonate), and the off switch. Adequate.

## Requested edits to results.md

1. Rewrite the growth paragraph (M1).
2. Relabel the minimum row and state the initial value as the true minimum (m1).
3. Closure ≤ 2e-14 (m2).
4. Soften the metamorphic claim (m3).
5. Adjust the early-time numbers (m4).
6. Runtime "not resolvable" (m6).
7. Optionally m5, m7 and m8.
8. Fill §2 once modern-new2 finishes.
