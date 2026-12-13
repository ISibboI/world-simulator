# Review of `notes/issue-208/step2/plan.md` (#208 step 2, #271, #272)

Reviewer: independent subagent, 2026-12-10. Read: plan.md, phase3 plan §5/§10 and review S5/S6,
issues #271/#272, and the code at the worktree's HEAD. That HEAD is e3e3f4a, not 30b2763; please
confirm it is the same tree. The worktree also holds the uncommitted draft
`src/tectonics/lithosphere.rs` and the call-site diff, which I read for implementation risks.
Nothing was edited or built.

## Verdict

The plan is well structured. The mechanisms are the right ones for the Korenaga/classical
question, and most numbers check out. Five problems need fixing before it runs:

- The decision of whether *normal* hot sea floor subducts at the start temperature sits on a
  knife edge. Three modelling choices, each made differently in different sections, decide it
  (M1, M2).
- The deep slab is taken from the arriving sample. That changes the reference and makes the pull
  jump (M3).
- The relative formulation cannot touch #272's reference excess, and the plan does not say so
  (M4).
- β and the dominant mechanism cannot be read cleanly from evolving runs (M5).

## Numbers recomputed

| quantity | plan | recomputed | note |
|---|---|---|---|
| η/η_ref at 1550 °C (300 kJ/mol) | 0.087 | 0.0873 | ok |
| η/η_ref at 1450 °C | 0.30 | **0.275** | minor |
| s_T at 1550 °C (T_s = 10 °C as in the code) | 1.142 | 1.142 | ok |
| U = D₀/θ(a_n) | 8.85e6 kg/m² | 8.85e6; half-space check `ρα ΔT·2√(κ·100 Myr/π)` = 8.5e6 | consistent; put this check in the plan |
| S, hot normal crust (23 km, 2972, excess 0.70) | 7.08 + 1.91 = 9.0e6 | 7.09 + 1.91 | ok |
| S/U | 1.02 (ref 0.316) | 1.017 | ok |
| shallow neutral age, with / without residue | ~80 / ~49 Myr | 79.8 / 49 | ok |
| deep: eclogite 3423 kg/m³ → (P − P₀)/U | +0.04 | 3.29e6 − 1.91e6 − 1.05e6 → +0.037 | ok |
| full 60 Myr slab, B·N | 0.75 vs 0.70 | 0.748 vs 0.696 | ok (both before ÷N = 0.921) |
| z_e reference / 1550 °C | ~70 / ~47 km | 67.1 / 43.6 km (1.2 and 1.4 GPa over ρg = 32.4 MPa/km; wτ 30 km and 0.37 km) | L_u ≈ 97 km; ok |
| τ at 1000 °C (250 kJ/mol) | 0.012 Myr | 0.0123 | ok |
| h_dry at 1550 °C | 115 km | 62 × 430/230 = 116 | ok, see S2 |
| λ at 20 / 50 / 100 Myr | 1.85 / 1.28 / 0.91 | 1.85 / 1.28 / 0.906; λ³ 6.4 / 2.1 / 0.745 | ok |
| slab resistance at 20 / 50 / 100 Myr | 2.6 / 0.88 / 0.34 | 2.61 / 0.89 / 0.35 | ok |
| Cloos decision, hot normal crust | 2160 vs 2285 m | 2286 − 138 = 2148 vs 2284 | ok, but see M2 |
| arc factor | 1.87 | 1.87 | physics: see S4 |

Useful identity: the 2000 m dry threshold is 2000 × 3300 = 6.6e6 kg/m² = **0.745 U**. In the
model's units, Cloos's jam is therefore `S/U ≥ 0.745 s_T`, the same S and U as §3. This makes the
two sections directly comparable.

## Must

**M1. The residue convention differs between §3 and §4, and §3's justification contradicts its
own numbers.**

§3 says "the reference residue is in the calibration (a_n)". But U = D₀/θ(a_n) uses the crust's
deficit alone, and it agrees with the half-space thermal deficit (8.85e6 vs 8.5e6). So a_n = 10 Myr
is the neutral age of the **crust alone**. With the reference residue (~0.8–1.0e6, the plan's own
P₀ discussion), the neutral age would be ~17–18 Myr (Davies 1992 gives ~20 Myr, Oxburgh & Parmentier
more). The two sections then use opposite conventions:

- §3 adds the *extra* residue explicitly. This implies "the calibration is crust-only".
- §4 leaves it out because "plateaus carry their own residue in proportion". This implies "the
  residue is implicit in a crust-only threshold".

Applied to the same hot crust, the two conventions give opposite answers: with the residue, hot
normal crust jams above ~1500 °C (S/U = 1.02 ≥ 0.745 × 1.142 = 0.85); without it, it subducts.

*Change:* choose one convention, state it, and use it in both places.

- My preference is "residue explicit, extra only" in both §3 and §4. This is Korenaga's mechanism,
  and the reference stays untouched because only the extra counts. Then face the consequence
  (normal crust jams at ≳1500 °C) as a result.
- Alternatively, use "proportional, implicit" in both. Then §3 drops β_d M_x from S and P, and the
  extra residue becomes a sensitivity variant.

Either way, correct the a_n sentence.

**M2. The binary jam of normal hot sea floor is a knife edge decided by modelling choices, and it
flips the whole ocean floor at once.**

At 1550 °C the margin is 2148 vs 2284 m (5%, ~135 m). Each of the following moves the decision
across it:

- (a) Counting the extra residue (+580 m dry): jams (M1).
- (b) The plate thickness. §4 keeps the 95 km plate when it scales the threshold. §5 makes the
  thermal lid ×0.76 thinner in a hotter mantle (fixed isotherm). With §5's assumption the
  threshold is 2000 × 1.142 × 0.76 ≈ 1740 m, and hot crust jams. The two sections must use one
  lid model.
- (c) The temperature at which densities are compared. `h(ρ_a(T_p) − ρ_c)` compares cold crust
  with hot asthenosphere. But s_T's half-space thermal deficit already includes the crust layer's
  own contraction relative to T_p, so that part is counted twice (~20 kg/m³ × h; 0.05 U for 23 km).
  If compositional contrasts are taken at a common temperature (ρ₀ − ρ_c), with s_T carrying all
  of the thermal effect, it is 2286 vs 2284 m: exactly on the threshold. The same double count is
  in the deep term (ρ_e − ρ_a).

All normal sea floor has nearly the same column, so it flips at one T_p (~1560 °C, or ~1500 °C with
the residue). The model would switch regime at a temperature set by these choices: tuning in
disguise, even though nobody tuned anything.

*Change:*
1. Make (a), (b) and (c) consistent across §3, §4 and §5. I suggest: compositional contrasts at a
   common temperature; one plate-thickness assumption, also used for s_T and the threshold.
2. Write §4 in §3's terms (`S/U ≥ c·s_T`, c = 0.745 from GDH1). The jam and the slab force then
   share one column.
3. Consider limiting the binary jam to crust that stands out above the normal ridge crust of the
   current T_p (plateaus, arcs, margins). That is where Cloos calibrated it. Normal crust's fate
   would then be decided by the continuous B (§3), with `initiation_strength = slab_pull·(−B)`
   already resisting.
4. Before any runs, compute offline on phase 3's `--cell-dump`s the share of trench and convergent
   crust that jams under each variant (a), (b), (c) at 1450/1550/1650 °C. §4 already plans this for
   (a); extend it to all three.

**M3. "Deep slab = arriving sample" changes the reference and lets the pull jump.**

The deep term multiplies the arriving cell's P by `f(L) − f(L_u)`, up to 0.83 of the full slab.

- At the reference mantle with `column=1`, many trench samples are not the 7 km/2900 reference.
  Ridge crust is thinner at slow spreading (6.1 km at 2 cm/yr, `ridge_crust_thickness`), and
  intra-oceanic arcs (felsic 0.4), accreted/stacked crust and sediment-wedge margins below the jam
  threshold also arrive. Example: a 15 km arc sample, felsic 0.4, ~2850 kg/m³. Its deep term
  changes by −0.2 U and its shallow term by −0.11, so a 60 Myr full slab pulls ~0.38 instead of
  0.70.
- One such cell arriving at an established 600 km oceanic slab instantly removes half of that
  slab's pull. Physically, the deep slab is what subducted over the last ~10 Myr.

*Change:* give each polarity segment a memory of its deep column. Keep a convergence-weighted
running mean P̄ of the subducted samples' P, relaxed over the time the slab takes to reach
`max_slab_length`. Segments already carry `slab_length`, so this is cheap and deterministic.
Minimal fallback: the deep part uses the normal ridge crust of the current T_p, and only the
shallow part (≤ L_u, ~3 Myr of convergence) uses the arriving sample.

Either way, quantify the reference change: see S8.

**M4. The relative formulation cannot address #272's reference excess; state this, and keep it out
of the success criterion.**

#272's core finding is that at 1350 °C the model's sea floor loses 37–42 TW against Earth's ~32 TW,
because it produces ~1.6× the ridge area. Every step 2 factor is exactly 1 at the reference, so
that excess is untouched by construction. If T_p warms in step 2, the reason is a T_p-dependence
(β < 0) that compensates an unrelated bias. Reading that as "#272 solved" would be tuning by
mechanism choice.

*Change:*
- Say in §0/§8 that step 2 addresses the T_p-dependence of the loss, not its reference level.
- Report Q at the reference (from fixed-T_p runs, M5) next to Q(T_p).
- Keep #272's grid and ridge-production question open as a separate item.

**M5. β and "which mechanism dominates" need fixed-T_p runs, and the plan needs a stability
argument.**

"Effective β from d ln Q / d ln ΔT across runs" (§7) is confounded: in evolving runs, Q sets T_p,
and the age distribution lags T_p by ~100 Myr. The feedback also matters for the outcome:

- The classical term is a strong negative feedback. A rough per-plate force balance shows why.
  Drag and slab resistance are comparable for a ~6000 km plate: basal drag 1e15 × L against
  slab_pull/v_sink = 6.3e21 per metre of trench. At 1550 °C (η × 0.087, resistance 0.35× for old
  slabs) old-slab plates speed up ~3–5× (v ∝ (0.75/0.70)/(0.35 + 0.087·L/6300 km) × 10 cm/yr
  ≈ 20+ cm/yr), while young-slab plates slow down. Since #272's loss is already high, a classical
  outcome cools the mantle fast.
- β < 0 with fixed H(t) makes the equilibrium Q(T_p) = H unstable in forward time (runaway warming
  if Q(1550) < H(4 Ga)).

*Change:* add a fixed-mantle sweep (`thermal.evolve=0`, T_p = 1350/1450/1550/1650 °C, 4 seeds ×
~300 Myr, metrics after a 100 Myr transient) for `step2`, `visc` and `nolid`/`column`. From it:

- Q(T_p), v(T_p), mean sea-floor age and trench share give β and the dominant mechanism directly.
- A 0-D integration of `C dT/dt = H(t) − Q(T_p)` with that Q(T_p) predicts the 1000 Myr histories
  before they are run. The evolving 8 × 1000 Myr runs then check that prediction.

It is cheap (quick runs through `runs`) and is the honest way to answer §8's main question.

## Should

**S1. The lid factor for strength should not include the dry layer, or the plan should justify it.**

- The model's reference strength is `√(age/100 Myr)`, which goes to 0 at age 0. That implies a
  mechanical lithosphere ∝ √age with no 62 km dry floor. The ratio of maxima
  λ = max(h_th, h_dry)/max(h_th,ref, h_dry,ref) is neither "strength ∝ h" (that would make
  young hot floor ~0.9× fully strong) nor the reference's √age.
- Physically, the dry residue near T_p is ~100× stiffer than wet olivine (Hirth & Kohlstedt 1996),
  × 0.087 Arrhenius. That is ~10× the reference asthenosphere: it matters for viscous bending and
  coupling (Korenaga's argument), not for the depth-integrated brittle/plastic yield strength of
  weak zones, which the cold top dominates.
- Using λ = 1.85 for young lithosphere strength (`lithosphere_strength`, sheet, swell, breakup) will
  suppress rifting and breakup. That is an unannounced side effect on plate count.

*Change:* use the thermal-only factor `h_th(t,T_p)/h_th(t,T_ref)` (0.76) for strength and the full
λ for bending. Or keep one factor, but justify it and ablate it (`lid` split into `lid_strength` /
`lid_bending` for the ablation only).

**S2. The bending exponent and the lid viscosity are assumptions; state the range.**

λ³ assumes a fixed bending radius and a T_p-independent (yield-limited) lid viscosity (Conrad &
Hager 1999; Korenaga 2003). If the bending radius scales with h, dissipation goes ∝ h (Buffett
2006; Ribe 2010; Capitanio et al. 2009 find bending a smaller share, *mem.*). At 20 Myr this is
×6.4 vs ×1.85. Also, h_dry from a linear solidus to 3.7 GPa overestimates slightly (the dry
solidus is concave; Hirschmann 2000).

*Change:* state these as the main uncertainties of §5 and add one sensitivity run with λ¹ for
bending. This is not a tuning knob: report it only.

**S3. Ridge push is not scaled by s_T.** Ridge push ∝ g ρ α ΔT κ t (Turcotte & Schubert), the same
thermal contraction as slab pull and `sinking_slabs`, which are scaled. *Change:*
`ridge_push × s_T` (1 at the reference).

**S4. The arc throughput factor borrows the wrong physics.** Arc melting is flux melting, limited
by the slab's water supply and the wedge temperature above the *wet* solidus. Hot slabs dehydrate
earlier, in the forearc, and some melt themselves (Archean TTG). Dry decompression productivity
`(T_p − 1120)/(T_ref − 1120)` has no basis for the wedge. More arc crust also feeds jams (M2).
*Change:* off by default (ablation only), until a wet-solidus/water-flux argument with a source is
written; or derive it with a wet solidus (~1000 °C, ×~1.5) and cap it by the slab water flux.

**S5. Use the paired test for the ablations too, and fix the multiplicity.**

- All configurations start from the same seed-generated planet; verify the t = 0 state hash.
  Chaotic divergence later does not break pairing, it only costs power. So pairing holds for the
  ablations as well; drop the unpaired test unless generation differs.
- With 8 seeds the smallest two-sided p is 2/256 = 0.0078. Name 3–4 primary metrics beforehand
  (T_p at 1000 Myr, oceanic Q normalised to T_ref, mean sea-floor age, plate speed). Apply Holm to
  those and mark everything else exploratory.

**S6. The failure criterion "plates > 15 cm/yr" is mis-framed.**

The plan's risk note ("> 10 cm/yr moves more than a cell per step") is wrong: `move_plates`
substeps with `max_substep_movement` = 0.5 cell. The real risks are runtime (substeps ∝ speed) and
GitHub's 6 h job limit. Classical coupling can legitimately give 10–20 cm/yr.

*Change:*
- Watch substep counts and seconds per Myr.
- Treat fast plates as a result if the budgets close.
- Run a 1-seed, 100 Myr smoke test at fixed 1650 °C first.
- Also add "share of trench cells with B < 0 ≈ 1 / no subduction for > 200 Myr" as a declared
  *regime* outcome (stagnant/episodic), not a failure.

**S7. Plan for the outcome that young hot slabs are buoyant up to ~200 km.** At 1550 °C a 30 Myr
slab has B < 0 until L ≈ 200 km. At the reference it pulls from the first metre. Because slabs grow
only by convergence on localised segments, trench establishment may collapse. Measure it in the
fixed-T_p sweep (trench share, mean slab length) and say beforehand how it is interpreted.

**S8. The plumbing test with `column=1` at the reference is weak; replace it with a measured
reference change.** At 1350 °C almost every trench sample differs from 7 km/2900 (M3), so "hash
differences only from non-standard samples" says little. *Change:* keep the hash test with
`column=0`. Add a paired run at fixed 1350 °C, `column=1` vs `column=0` (4 seeds × 300 Myr):
plate speed, trench share and Q at the reference must not change materially. This is the real
"reference preserved" check.

**S9. Decide the frame for `crust_resists_subduction` callers.** `is_continental_origin(_column)`
(strength thinning, the orogeny mark, rifting, crustal flow) calls the private
`crust_resists_subduction()`, which stays on the relative 2000 m test. At hot T_p a thinned margin
can then be "continental origin" while it subducts under the absolute criterion. List every caller
in §4's table with its frame, as phase 3 review S6 asked for `thermal_weight`.

## Optional

- **O1.** Fixed w = 3 cm/yr is fine: the kinetic term vanishes in hot slabs (wτ = 0.4 km at
  1550 °C), and using the actual convergence would break exact reference preservation per cell.
  Say so.
- **O2.** At > 100 km, felsic crust densifies (coesite, jadeite) to near-neutral (Hacker *mem.*);
  surface density overstates its deep buoyancy. This matters little once M3's memory exists.
- **O3.** The existing `slab_buoyancy` lets θ = √(age/100) grow to 1.095 (120 Myr), while Cloos's
  threshold saturates at the plate value (0.745 U). If §4 is unified with §3 (M2), use the
  plate-model saturation there and note the inconsistency of the half-space θ.
- **O4.** Implementation: the draft recomputes `Coupling` once per step from state (good, and it
  uses `math::exp`/`math::erfc`). Make sure snapshot restore recomputes it, and that
  `polarities.criterion` is set before the first `boundary_cells`. The basal-drag scaling must not
  reach the boundary-coupling and collision terms in `dynamics.rs`, `sheet.rs` and
  `statistics.rs`, which use `params.basal_drag` directly. Breakup (`breakup.rs:547`) and the
  sheet drag (`sheet.rs:638,862,919`) must get it.
- **O5.** The mantle flow is kinematic (return flow ∝ subduction), so no η scaling is needed there.
  Plume flux ∝ 1/η is out of scope; mention it.
- **O6.** Reuse existing 30b2763 base runs if args are identical, and check that step 2 with all
  switches off reproduces base hashes (1 seed, 50 Myr) instead of running base again.

## Summary of the requested checks

1. **Physics and numbers.** Correct apart from η(1450 °C) = 0.275. The questionable parts are the
   dry layer in strength (S1), the arc factor (S4) and the bending exponent (S2).
2. **Relative formulation.** Sound for the factors. It is broken at the reference by the column
   and deep-sample choice (M3), and it cannot fix #272's reference excess (M4).
3. **Consistency.** The residue is counted in the slab force but not in the jam (M1). The plate
   thickness differs between §4 and §5 (M2b). The crust's thermal contraction is counted twice
   (M2c). One λ for strength and bending is not physically required (S1). Ridge push is not
   scaled (S3).
4. **Tuning in disguise and missing mechanisms.** The jam flip of all normal crust at a T_p set by
   these choices (M2). The classical speed-up of old-slab plates and the strong negative feedback;
   with β < 0, runaway warming (M5).
5. **Evaluation.** Add fixed-T_p sweeps and a 0-D prediction (M5). Paired tests throughout with
   primary metrics (S5). Reframe the speed criterion (S6). Run the reference-change check (S8) and
   the offline jam-share check (M2).
