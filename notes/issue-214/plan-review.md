# #214 plan review (independent)

Reviewed: `plan.md`, `te.py` (run once, single core), the issue text, #144 `causes.md`, and the
code at c98cd1a (`weak_zones.rs`, `sheet.rs`, `crust.rs`, `deformation.rs`, `breakup.rs`,
`generation.rs`, `mod.rs`). Note: `weak_zones.rs` and `mod.rs` were being edited while I read
them. I reviewed the plan, not that diff.

**Verdict: go with changes.** The direction is right and well grounded: there is one strength
recipe, continental strength comes from a geotherm, the initial continents no longer all start
at full strength, and the `basement/35 km` coast artefact goes away. Two physics points need to
be settled before implementing (R1, R2), because they decide whether the expected result
(breakups move from ridge flanks to belts) comes from the physics or from a normalisation
artefact. The sheet side effects (R3) also need a plan.

## Required changes

**R1. Normalisation: continent vs ocean is inconsistent by a factor of ~1.5–2.**
`C = Te/Te_craton` is set to 1 for a craton, while the ocean's thermal term is 1 at 100 Myr. By
the plan's own `te.py`, old ocean has Te ≈ z700 ≈ 50 km (L 95 km) to 66 km (L 125 km), so
0.51–0.67 of a craton. Measured in one unit (Te), the comparison that matters for #214 is:
- fresh belt 18 km
- ~11 Myr ridge flank ≈ 0.33 × 50–66 km ≈ 17–22 km (#144: stress breakups sit on s ≈ 0.33, ~11 Myr)
- old ocean 50–66 km
- craton 98 km

So in Te a fresh belt is about as weak as the ridge flanks it should take breakups from. Yet the
plan gives it 0.18 against the flanks' 0.33. Normalised to old ocean (the reference of
`breakup.strength`, "old lithosphere, s = 1"), C would be 0.27–0.36 fresh and ≥ 1 (capped) from
L ≈ 150–180 km on, i.e. after only ~100–150 Myr. Pick the reference explicitly and justify it.
Options:
- (a) Normalise to old ocean and cap at 1. Physically consistent, but the effect is weaker.
- (b) Keep craton = 1 and scale the oceanic thermal term to Te_ocean/Te_craton. Consistent, but
  it weakens every ocean and would need `breakup.strength` re-derived. Probably wrong for #214.
- (c) Measure s by integrated strength instead of Te (R2). Then contrasts are larger.

Whichever you choose, state where old ocean, 11 Myr flanks and belts sit on the same scale, in
`plan.md` and in the `lithosphere_strength` docs. The docs currently say "old cratons and old
ocean are equally strong". That is no longer true under a craton-normalised Te.

**R2. Which quantity is s? Te vs integrated strength.** `breakup.rs` uses `F·s` as a
depth-integrated yield force (N/m), not as a flexural Te. The plan cites strength ratios of
~0.1: 10¹²–10¹³ vs 10¹³–10¹⁴ N/m, and the issue asks for s ≈ 0.05–0.3. But it implements
Te = (Σh³)^{1/3}, which compresses contrasts. A brittle–ductile layer's integrated strength
grows ~h² (Byerlee: ∫kz dz). With decoupled layers, s ∝ Σh_i² gives:
- belt/craton ≈ 0.03 (fresh), 0.32 (100 Myr), 0.63 (300 Myr)
- belt/old-ocean ≈ 0.13 (fresh)

That matches the cited N/m ranges better. Te is defensible only as "the existing proxy is
linear in mechanical thickness (√age), so stay linear". If that is the argument, say so, and
note that it under-predicts the cited strength ratios. Either way, decide R1 and R2 together,
and add the alternative columns to `te.py` so the choice is documented with numbers.

**R3. Sheet: rigid threshold, thick crust and rifts.** With `B = 2e31·s⁶` and rigid at
≥ 1e28, cells are rigid for s ≥ 0.28. Dropping `continental_strength` = 0.5 doubles every
continental s in the sheet, so the deforming threshold moves from s_proxy < 0.56 to < 0.28.
The plan only lists the craton (rigid either way) and fresh-belt (0.125 → 0.18, ~9× stiffer)
cases. The bigger changes are in between:
- *Belt after ~100 Myr:* 0.27 (deforming) → ~0.50 (rigid).
- *Post-rift continent at thermal 0.5:* 0.25 → 0.5 (rigid), so gradual rifting in the sheet is
  much stiffer.
- *Old thickened crust:* 50 km at d = 0 was 0.245 (deforming, gravitational collapse) and becomes
  0.49 (rigid). With today's sheet, crust > ~47 km always deformed. Now it freezes once healed.
  This hits the `gpe_factor` = 2 calibration (flooded continental crust 18 %, crust > 50 km 8 %),
  as well as land, sea level and hypsometry.

"Same physics everywhere" is a good goal, but this is a large, unquantified change to the sheet.
Either quantify it before the 8-seed run (one quick single-seed check of the sheet deforming
share and crust > 50 km), or phase it: land the proxy change first and unify the sheet in a
second step with its own comparison. If R1 resolves to an ocean normalisation, the old 0.5
factor was roughly "non-cratonic continent vs old ocean". Then part of its role survives
naturally, and the sheet shift is smaller.

**R4. Thick crust: avoid double counting with the Te model.** The closed form already contains
h_crust. By `te.py`, at L = 250 it gives 0.89 for 50 km and 0.85 for 70 km crust, and at
L = 60 it gives 0.18 regardless of h. The plan then multiplies by `(35/h)²` (0.49, 0.25) on
top. Either:
- compute C(L, h) from the closed form with the actual basement thickness. This handles thick
  and thin crust in one formula and drops the extra term from the proxy. Heat production of
  thickened crust, which `te.py` does not stack, is the physical reason thick crust is weaker:
  model it if you want the effect.
- or justify `(35/h)²` as something outside Te (GPE, hot radiogenic lower crust) and keep it
  out of the C model's own derivation.

Note also that `band_strength` (s⁻³ weights) now sees `(h/35)⁶` extra softness on thick crust:
×8.5 at 50 km, ×25 at 60 km, cut only by the 0.5 floor. This is a new localisation feedback in
collision bands, on top of `thickening_room` (the sheet's GPE term). Check the test
`a_collision_band_spreads_the_belt_and_conserves_mass` and update the `MIN_BAND_STRENGTH` docs,
which quote "0.25 in fresh orogenic belts".

**R5. State what `orogenic` now means and where it is set.** It is set to 1 by `mark_orogeny`
(collision, suture, accretion). The sheet adds strain: `orogenic += shortening`, so a 10 %
shortening removes ~19 km of L. Mixing by mass is fine, since L is linear in d. Shortening
physically *thickens* the lithosphere. The hot, thin 50–60 km state of Hyndman/Currie comes from
back-arc convection, delamination and the radiogenic heating of thickened crust. The proxy is
acceptable as "thermotectonic reworking", but write that interpretation down rather than
"exactly the normalised thermal deficit". Also note that L(t) of conductive re-equilibration is
not exactly linear in the first-mode heat deficit; that is a minor approximation.

## Recommended (should do)

**O1. Thermal × C double counts thin lithosphere.** For accreted young arcs (young `birth`
*and* d = 1) and stretched belts, the two terms describe the same thing, a thin L, and multiply:
0.3 × 0.18 hits the 0.05 floor. A cleaner model takes `L_eff = min(L_thermal, L_orogenic)` and
then C(L_eff, h). At least report how many continental cells sit at `MIN_STRENGTH`.

**O2. Stretching should feed the thermotectonic deficit.** Currie & Hyndman's thermotectonic age
includes extension. Today a rifted craton recovers fully with `FULL_STRENGTH_AGE` = 100 Myr (a
plate-model ~100 km thickness), not with the 200 Myr τ of a 250 km keel. Adding
`d += 1 − 1/β` in `stretch_rift` (and in the sheet's extension, next to `mark_extension`) would
make stretching and orogeny consistent. This also replaces the removed thinning term
physically. If skipped, list it under "Not done".

**O3. Healing everything to craton.** This is justified for 4.0–3.0 Ga in principle, but
conductive re-thickening beyond ~100–150 km needs a depleted, buoyant keel. Fertile accreted arc
lithosphere is convectively limited, like the plate model. Over 1000 Myr every belt returns to
s = 1, so the largest-plate problem may come back late in runs. Track it (E1). If it does, the
keel tracer is the fix. Keep it in "Not done" with that trigger.

**O4. Initial field.**
- `a = 400 Myr · n` reuses a generation artefact. A_MAX has a physical basis (planet age); the
  linear mapping to n does not. Say so.
- Report the share of initial continental cells by d. fBm-only land, seams and microcontinents
  all start at d ≈ 1 at the same moment, which may replace the full-strength start transient
  with an early fragmentation pulse.
- Supercontinent configuration: check that the bowl term does not distort n. n is taken before
  the bowl is added, which is good; keep it that way.

**O5. Breakup calibration.** `breakup.strength` = 5e13 was scanned with continents at s ≈ 1.
Say in advance that F stays fixed. If plate counts jump, report that rather than re-tuning.

## Evaluation: adequate in scope, add these

- **E1.** Distribution of continental s (and d) at 0, 100, 300, 600, 1000 Myr, plus the share at
  the floor (healing back towards craton).
- **E2.** Breakups in the first 100 Myr reported separately (start transient).
- **E3.** Sheet: deforming-cell share, sheet splits, crust > 50 km share, flooded continental
  crust (the `gpe_factor` targets), land, hypsometry.
- **E4.** Attribution: one extra 8-seed set with the initial field off (or the sheet unchanged,
  if R3 is not phased). GitHub runners make this cheap.
- **E5.** Success criteria stated up front: the largest plate against #195 (~34 % physics-only,
  ~18 % old rule), the share of stress breakups through continental belts, plate count.
- **E6.** Unit tests:
  - C(d) and C(L, h) values
  - initial d monotonic in n
  - sheet regression with the new strengths
  - the band test
  - `orogenic_lithosphere_is_weak_in_proportion_to_its_share` rewritten for the nonlinear C

Plume rifts, `reheated` and `magma_weakening` are untouched and unaffected beyond the larger
share of weak continental cells. That is fine.
