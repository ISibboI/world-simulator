# Independent evaluation of `notes/issue-208/step2/results.md` (#208 step 2, #271)

Evaluator: independent subagent, 2026-12-11. Inputs: plan.md (incl. "Changes after the review"),
review-plan.md, results.md, analyse.py, `git diff 30b2763..HEAD -- src`, and the raw outputs in
`agent-scratch/runs/*`. I wrote my own parser (`~/tasks/issue-208-step2/tmp/eval/{parse,ana,sw,felsic}.py`):
log lines `t = … Myr`, `mantle:`, `lithosphere:`, `crust mass (Gt)`, `closure residual … (x of the
reservoirs)`, sea-level `unexplained`, and the `cls == 2` cells of the dumps (`age` and `floor_age`).
No builds, no simulations.

## Verdict

The headline is reproduced and holds: in this model, coupling the plates to the mantle
temperature goes the **classical** way (faster plates, younger sea floor, more heat loss, a
cooler mantle), and the whole effect disappears when the basal drag does not follow the
asthenosphere's viscosity (nodrag). #272 is not touched. All primary numbers re-derive exactly
for the evolving runs; the budgets close. Three things must be fixed before this goes to
Sebastian: one factual claim is contradicted by the dumps (felsic mass is lost), the "loss at the
1350 °C equivalent" is not what its name says for the coupled runs, and the β comparison with
classical scaling mixes two definitions. Several interpretations should be softened, mainly
that "drag dominates" is partly inherited from the present-day calibration, and that the "lid"
bundle contains a classical-direction term (weaker strength) next to Korenaga's bending.

## 1. Re-derived numbers

Evolving runs (8 seeds, per-seed means 200–1000 Myr; t = 0 state hashes identical across all six
labels for seeds 0, 3, 7, so the pairing is valid):

| | base | step2 | visc | column | nolid | nodrag |
|---|---|---|---|---|---|---|
| T_p at 1000 Myr (°C) | 1513 | 1424 | 1429 | 1517 | 1425 | 1511 |
| T_p 0/100/200/500 Myr | 1550/1552/1551/1541 | 1550/1544/1535/1496 | 1550/1541/1532/1496 | 1550/1553/1552/1543 | 1550/1541/1530/1489 | 1550/1552/1550/1541 |
| loss oceanic (TW) | 45.0 | 59.6 | 58.3 | 44.1 | 58.3 | 44.9 |
| loss × 1340/(T_p − 10) | 39.5 | 54.3 | 53.1 | 38.7 | 53.3 | 39.5 |
| sea-floor age, dumps (Myr) | 61.3 | 32.1 | 34.4 | 61.3 | 32.6 | 58.4 |
| … log "mean ocean age" | 62.3 | 33.0 | 35.0 | 63.0 | 33.2 | 60.1 |
| speed (cm/yr) | 4.03 | 6.97 | 8.10 | 3.78 | 7.90 | 3.97 |
| plates | 22.3 | 26.2 | 19.6 | 24.4 | 22.6 | 22.8 |
| buoyant trench (%) / slab B | – | 13.3 / 0.371 | 3.7 / 0.420 | 12.8 / 0.504 | 10.6 / 0.375 | 12.3 / 0.478 |
| resisting / absolute (%) | – | 26 / 68 | 29 / 29 | 25 / 91 | 34 / 69 | 23 / 91 |
| continental (%) | 34.2 | 30.5 | 32.1 | 33.4 | 34.0 | 34.9 |

Paired sign-flip p against base (two-sided, exact, 256): step2 all four primaries p = 0.0078
(Holm 0.031), every seed the same sign; column 0.27/0.24/0.99/0.21 (Holm ≥ 0.84); nodrag
T_p 0.77, loss_ref 1.00, age 0.45, speed 0.63. Continental −3.7 (p 0.0078), plates p 0.047, T
−1.26 K p 0.0078. **All as in results.md.**

Fixed-mantle sweep: the table in results.md reproduces exactly **only with the window 200–300
Myr** (3 snapshots), not "100–300 Myr" as stated (with 100–300: step2 40.7/52.8/61.9/77.5 TW).
OLS fit of ln Q on ln(T_p − 10) over all 16 seed values (200–300 Myr): exponent 3.28 / 3.52 /
0.79 / 0.77 for step2 / visc / column / off → β = 2.3 / 2.5 / −0.2 / −0.2 as stated. Sensitivities
(bend1 67.9, share 0.8 55.5/50.5, share 0.95 57.6/51.8 TW) reproduce at 200–300 Myr. The sweeps
are not stationary: the loss still rises by 2–5% between the 100–300 and 200–300 windows.

Budgets: carbon closure max over every snapshot of every run ≤ 1.9e-13 (nolid); the sea-level
`unexplained` is 0.0000 m in every snapshot of all 136 seeds. Confirmed.

## Must

**M1. "Without felsic mass being lost" is contradicted by the dumps.** The log's `felsic` is
indeed the mass of crust with density < 2850 (statistics.rs:488), so the reinterpretation of the
metric is right. But the felsic *tracer* (Σ felsic × thick × dens over the cells of the dumps, a
visible-crust estimate) changes from t = 0 to 1000 Myr by **−15%** in step2 (−18 … −10%, all 8
seeds) against −4% in base, −11% in visc and **+2% in nolid**. Paired step2 vs nolid: light-crust
mass −3.0 × 10⁹ Gt, continental area −3.5 points, both p = 0.0078. So felsic crust is lost (or
hidden), and the loss goes with the lid's strength factor (see S3). Text fix (Budgets, "Crust"):
replace "…so that number falls (step2: 14.6 against 16.6 × 10⁹ Gt) without felsic mass being
lost" with: "…so that number falls (step2: 14.6 against 16.6 × 10⁹ Gt). The felsic tracer in the
cell dumps also falls more than in base (−15% against −4% over 1000 Myr; nolid +2%): felsic
crust is consumed faster (subduction of transitional crust and subduction erosion are ~2× base's)
when the lid factor weakens the lithosphere. Not yet traced through the felsic budget." Better:
confirm with the felsic budget output (`--felsic-budget`-type flag at main.rs:175) on one seed.

**M2. The "loss at 1350 °C equivalent" is not the loss at 1350 °C for the coupled runs.**
analyse.py normalises linearly, `Q × 1340/(T_p − 10)`, i.e. it assumes Q ∝ ΔT. That is close for
base/off (exponent 0.8), but step2's own sweep gives 41.5 TW at 1350 °C, not 54.3. The metric is
a heat-loss *efficiency* Q/ΔT. Text fixes: in the table, "… at 1350 °C equivalent (TW)" →
"Q × (1350−10)/(T_p−10) (TW; Q/ΔT, not the loss the model would have at 1350 °C)"; in the
Caveats, keep "39.5 TW … in base" but add: "step2's loss at a fixed 1350 °C is 41.5 TW (sweep),
the same as off: the coupling does not change the loss at today's mantle; its 54.3 is the
higher Q per ΔT at the hotter mantle." The primary-metric result (Δ +14.8, Holm 0.03) stays valid
as a test of efficiency.

**M3. β is compared across two definitions.** The summary says "Q ∝ ΔT^3.3 (β ≈ 2.3)" and then
"the classical boundary-layer scaling (β ≈ 0.3 …) would give ×2.7 at 1550 °C; the model ×1.5".
The model's β is an *apparent* exponent of Q against ΔT with the viscosity folded in; the
classical β is the exponent on the Rayleigh number. Side by side, "2.3 vs 0.3" reads as if the
model were far *more* classical than classical theory, the opposite of the truth. Fix: report
the apparent exponent `n` in `Q ∝ ΔT^n` for both: model n ≈ 3.3 (step2), 3.5 (visc), 0.8
(column, off); classical (β = 1/3, 300 kJ/mol) n ≈ 7.2 (×2.7 at 1550 °C); Korenaga's regime
n < 1. Then: "the model lies between: about half the classical temperature sensitivity, with
the sign of the classical view". Drop "β = 2.3" from the headline, or define it explicitly.

## Should

**S1. Sweep window.** "Per-seed means over … (sweeps: 100–300 Myr)", the sweep table heading
"4 seeds × 100–300 Myr" and the plumbing numbers (4.01/3.79, 56.3/55.9, 41.5/41.6) are all
200–300 Myr values. Change the text to 200–300 Myr (deviation from plan §Evaluation 1, which
said 100–300), and add: "the sweeps are not yet stationary (loss +2–5% from the 100–300 to the
200–300 window); β is insensitive to this (2.1 vs 2.3 for step2)."

**S2. "Basal drag dominates" is partly inherited from the present-day calibration.** At today's
mantle, basal_drag = 1e15 Pa·s/m (≈ 10²⁰ Pa·s over ~100 km) × ~4 cm/yr over the plates is of
the same order as the total slab pull (7.9e20 N in the log), while a full slab sinks alone at
`slab_sinking_speed` 10 cm/yr: the calibrated plates are drag-limited. Any η scaling of the drag
then decides the speed. Earth's share of basal drag in the plate resistance is debated (small in
Forsyth & Uyeda 1975-type torque balances; bending/mantle resistance dominant in Conrad & Hager
1999). Add to "Why faster plates": "In the model's present-day calibration the basal drag is the
largest resistance; scaling it by the wet-olivine viscosity therefore sets the speed. A
calibration with less drag and more slab/bending resistance would shift the result towards
Korenaga's; this is a modelling choice from phase 3, not tested here."

**S3. The "lid" bundle contains a classical-direction term.** Per S1 of the plan review, the
strength (weak zones, sheet, breakup) is scaled by the thermal lid's factor (×0.76–0.81: a
*weaker* lithosphere in a hotter mantle), while only the bending carries Korenaga's dry lid.
The data show the weakening matters: step2 vs visc +6.6 plates (p 0.008) and step2 vs nolid
+3.6 plates (p 0.02), −3.5 points continental area (p 0.008); the "column" sweep has more plates
than off (28 vs 24 at 1550 °C), which results.md itself uses to explain its younger sea floor.
So "Korenaga's mechanisms … alone leave the plates and the loss unchanged" is "Korenaga's
mechanisms plus a weaker plate". Text fix in the sweep bullets: "column bundles the slab column,
the lid (bending stiffer, strength weaker) and arcs; the weaker strength adds plates and young
sea floor, which offsets the slower plates." Note too that the lid factor (an oceanic
half-space isotherm) is applied to continental/cratonic lithosphere, whose depleted keel would
not thin this way; this is the likely cause of the continental and felsic loss (M1, S4).

**S4. Explanation of the continental area loss.** "More mafic stacking and arc crust on
continents at the faster convergence, more foundering" is not what the ablations show: nolid
(speed 7.9, faster than step2) keeps 34.0% (Δ −0.2, p 0.77), and nodrag 34.9%. The loss needs
the lid's strength factor (with fast plates). Fix: "The continental area falls 3.7 points (30.5
against 34.2%); it comes with the lid's weaker strength (nolid: 34.0%, p 0.008 against step2),
which lets more continental margin be thinned and consumed."

**S5. The decision for Sebastian is framed as a physical alternative but is a bracket.**
`drag_viscosity=0` keeps the drag exactly at today's value at every T_p; it is not a model of a
thicker dehydrated residue (which could make the coupling weaker, equal or stronger than today's,
depending on where the shear localises). Fix: "…or not (`drag_viscosity=0`: a bracket that keeps
today's drag; it stands in for Korenaga's view that the dry residue offsets the softening, but
the model has no mantle water (#235) to derive the drag of the residue)." Also the nodrag
paragraph's "the slab's faster sinking … and Korenaga's mechanisms cancel" is an inference:
nodrag sits at base, but no run separates "cancel" from "both negligible" (a nodrag run with
`column=0 lid=0 arc_melt=0` would). Use "together leave the plates at base".

**S6. Small factual ranges.** "The share of the lower-plate boundary cells that resist is 25–34%
in all runs" → "23–34%" (nodrag 22.6%). "11× less viscous at 1550 °C" in the summary: the
evolving step2 mantle is at 1424–1550 °C (mean T_p over 200–1000 Myr 1481 °C, mean logged η
factor 0.21, i.e. ~5× less viscous): say "up to 11×".

## Optional

- **O1.** The basal drag also multiplies the mantle-flow traction (`c A (v_mantle − v_plate)`,
  dynamics.rs:312–321), while the slab-induced mantle velocity does not scale with 1/η. In a
  less viscous mantle the return flow would speed up; the model weakens the active traction
  instead. Small next to the resisting part, but worth one sentence.
- **O2.** The continental drag (×4, keels) is scaled by the same wet-olivine η. Dry keels would
  arguably not soften; keeping it fixed would slow continental plates in a hot mantle (Korenaga
  direction). A one-line caveat.
- **O3.** `threshold_for` switches at felsic = 0.5 between ~4000 m (mafic: normal hot crust +
  1152 m × r at 1550 °C) and 2000 × s_T ≈ 2300 m (felsic). At the reference both are 2000 m; in
  a hot mantle mixed columns near 50% felsic jump. Physically defensible (felsic crust does not
  eclogitise), but state the discontinuity.
- **O4.** step2 vs visc at 1550 °C (4 seeds): speed −2.3 cm/yr in all four seeds, but "the loss
  2% lower" is within seed noise (per-seed −4.6 … +1.5 TW, min p 0.125). Say "unchanged within
  noise".
- **O5.** analyse.py's docstring says the sea-floor age is area-weighted; it is an unweighted
  mean over oceanic cells (icosphere cells are near-equal area, so fine; fix the docstring).
  The `age` and `floor_age` columns agree. Table row "carbon closure (max)" is the seed mean of
  per-seed maxima (my maxima: 1.2/1.6/1.6/0.8/1.9/1.3e-13); label it so.
- **O6.** The eclogite-foundering and runtime rows were not re-derived here.

## Code review (no bugs found that change the conclusions)

- **Reference neutrality:** `Coupling::new` returns all factors 1 and `SubductionCriterion::REFERENCE`
  at exactly 1350 °C; the near-reference limit is continuous (pull → reference_pull, normal
  buoyancy → 848 m, felsic threshold → 2000 m). Ridge push (torque balance and sheet), slab
  pull, sinking-slab mass all × s_T only with `column` on. Tests cover this.
- **Units:** `column_shallow`/`column_deep` in kg/m², divided by `unit` (kg/m²) → θ units;
  `criterion.buoyancy` adds `depletion/MANTLE_DENSITY` (m dry) ✓. `eclogite_depth`: Pa/(g ρ) +
  30 km/Myr × τ (Myr) → m; at 1499 °C gives L_u ×0.64 as logged ✓. Reference deep column
  7 km × (3450 − 3300) − P₀ = 0 ✓.
- **Lid:** strength factor = erf⁻¹ ratio (age-independent), bending = max(h_th, h_dry) ratio^n ✓;
  at the reference h_dry (62 km) exceeds h_th below ~25 Myr, so λ is 1 there by construction ✓.
- **Unscaled terms** (by design, stated): boundary shear and collision couplings, the
  regularisation, `statistics.rs:270` and `sheet.rs:925` use `params.basal_drag`; consistent with
  plan §2 (faults, not asthenosphere).
- **Determinism:** new code uses `math::exp`, `math::powf`, `math::erfc` (bisection inverse);
  only `sqrt` and the pre-existing `powi` from std ✓.
- **Diagnostic `absolute`** counts `resists ||` the absolute rule, with the residue; with
  `column=0` it equals `resisting` (visc 29/29) ✓.

## Do the conclusions follow?

- Classical direction: **yes**, robust (all seeds, sweep and evolving runs).
- Basal drag decisive: **yes within this model** (nodrag back at base on all primaries; bending
  share 0.95 still +35%), but see S2 for why that is partly a calibration property.
- Korenaga mechanisms weak: **partly**; the bundle slows plates (step2 vs visc −1.1 cm/yr,
  p 0.008) but also weakens them (S3), so its net is ~0. "Weak" is fair for the loss, not for
  each mechanism.
- #272 not solved: **yes**; with M2's wording the reason is clearer (the loss at a fixed
  1350 °C is unchanged, 41.5 vs 41.6 TW).
- Plausibility statement (1424 °C at 3.0 Ga below Herzberg 2010's 1500–1600 °C) is fair.

## Response (author, 2026-12-11)

All Must and Should findings are taken in [results.md](results.md):

- **M1** checked with the felsic budget per step phase (`--material-budget`, seed 0, 300 Myr,
  step2 / nolid / base): the budget closes; only the tectonic substeps change the felsic mass.
  The loss is real and tectonic: more transitional (thinned-margin) crust subducted and fewer
  arcs than nolid, with the lid's strength factor (×0.76 at 1550 °C, cratons included). No bug;
  no rerun. Stated in the headline, the Budgets section and as a decision (should the lid's
  weakening apply to cratons?).
- **M2** the normalised loss is relabelled as efficiency `Q/ΔT`; the loss at a fixed 1350 °C
  (41.5 against 41.6 TW) is stated as unchanged.
- **M3** apparent exponents `Q ∝ ΔT^n` for all: model 3.3 (step2), 3.5 (visc), 0.8 (column,
  off); classical ~7.2; Korenaga n < 1. "β = 2.3" removed.
- **S1** sweep window corrected to 200–300 Myr, non-stationarity stated.
- **S2** the drag's dominance as a property of the present-day calibration, stated.
- **S3/S4** the lid bundle's classical term (weaker strength) and its link to the continental
  and felsic loss, stated.
- **S5** `drag_viscosity=0` framed as a bracket; "cancel" replaced.
- **S6** 23–34%; "up to 11×".
- **O1, O2, O3, O4, O5** taken as text (caveats, the felsic threshold's jump, "unchanged within
  noise", analyse.py's docstring, the closure row's label). O6 not done.
