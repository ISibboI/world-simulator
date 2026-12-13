# #208 step 2, addendum A–B–C: bending on the convergence, Korenaga's plate thickness, a larger bending share

PR #275. Decision of Sebastian (2026-12-11), after [korenaga-vs-model.md](korenaga-vs-model.md):
implement **A**, **B** and **C** in this PR, each behind a switch, and measure again.
Project goal: an Earth-like planet, not Earth (physical plausibility, not Earth's numbers);
grid effects at ~110 km cells accepted. Direction: lean towards Korenaga where the physics is
open, but implement mechanisms, not targets, and report honestly if the model still goes the
classical way.

Base for the comparison: the branch as it is (no merge of main), so `base`, `step2`, `nodrag`
and `nolid` of [results.md](results.md) stay like-for-like.

## 0. Where the code is now

The slab resistance at a trench cell of the subducting plate p (`dynamics.rs:330–341`,
`sheet.rs:662`) is

    F_p = −k ((v_p − v_m) · n) n,   k = K₀ · [(1 − s) η + s λ³(a)],   K₀ = slab_pull · L · f_len / v_sink

with `s = bending_share = 0.4`, η the asthenosphere's relative viscosity, λ(a) the stiff lid's
thickness at slab age `a` relative to today's lid *of the same age*
(`lithosphere.rs:197–212, 263–268`), v_m the mantle flow at the cell. Nothing acts on the
overriding plate q. The basal drag `c (v_m − v_p)` per cell is `basal_drag × drag(η)`.

## A. Bending resists the convergence at the trench, on both plates

**Formulation.** The plate bends where it passes the hinge. The rate at which it is bent and
unbent is the rate at which it moves through the hinge, i.e. relative to the trench; with the
trench fixed to the overriding plate (no back-arc deformation on a rigid-plate grid), that is
the **convergence** `u = (v_p − v_q) · n`. Conrad & Hager (1999a) write the bending
dissipation as `Φ_b ∝ η_L (h/R)³ u²` with u the subducting plate's velocity relative to the
(fixed) overriding plate, i.e. the convergence; Korenaga (2003, 2006, eq. 17) uses one
velocity U that is plate speed, subduction rate and spreading rate at once. The dissipation is
a property of the relative motion, so the force pair is action–reaction:

    F_p = −k_b u n  (on p, at the trench cell),   F_q = +k_b u n  (on q, at its neighbouring cell)
    k_b = K₀ · s · S_b · B(a, T_p)

Power: `−F_p·v_p − F_q·v_q = k_b u² ≥ 0`; nothing goes to the mantle. In the torque balance
with `m = r × n` (so `(ω × r)·n = ω·m`):

    τ_p = −k_b R² m mᵀ (ω_p − ω_q),   τ_q = −τ_p

i.e. the blocks `+K` at (p,p) and (q,q) and `−K` at (p,q) and (q,p), `K = k_b R² m mᵀ`: the
same symmetric, positive semi-definite pattern as the boundary shear coupling and the
yielding contacts (`dynamics.rs:384–397, 503–513`). The system stays symmetric and stays
solvable (the regularisation is unchanged). The sheet's cell forces get the same pair at the
trench cell and its neighbour of q (`sheet.rs:662`), like the yielding contacts' (rotations
only, as the slab resistance had; no lagged deformation term).

It is linear in u, as the old term was linear in `v_p − v_m`: if a trench cell opened in a
solve, the coupling would resist the opening too. Trench cells are classified from converging
motion, so this is rare; the old term had the same property.

What it changes:
- the overriding plate's advance onto the trench (0.8 cm/yr at 1350 °C, 2.7 at 1550 °C in the
  diagnostic) now bends slab and costs bending power;
- the mantle flow no longer carries the subducting plate through the bending: the feedback of
  the slab-driven flow (`v_m,n / v_n` = 0.20–0.43, korenaga-vs-model §3) is gone for the
  bending part;
- the mantle-frame split between subducting and overriding plate no longer matters for the
  bending.

**Slab anchoring: left as it is.** The mantle's part of the slab resistance,
`k_m = K₀ (1 − s) η · S_m`, stays on `(v_p − v_m)·n` of the subducting plate. Reasons:
- `v_p − v_m` is the subducting plate's (and its slab's) motion through the mantle: the
  down-dip sinking `(v_p − v_q)` plus the lateral migration of the slab with the trench
  `(v_q − v_m)`. Both resist motion of slab material through mantle, and that force acts on the
  slab, which is part of p.
- Whether the "sea-anchor" force on a migrating slab (Scholz & Campos 1995) is transmitted to
  the overriding plate depends on the interplate coupling and back-arc strength (Lallemand et
  al. 2008, *mem.*), which the rigid-plate model does not resolve. Splitting the term into a
  sinking part on the convergence and an anchoring part on the overriding plate's motion
  against the mantle would need a split ratio without a constraint. Not well founded enough
  here; stated as a limitation.

Switch: `lithosphere.bending_convergence` (1 = A, default; 0 = the old term on `v_p − v_m`).

## B. Korenaga's plate thickness, absolute h³

**Old:** `λ³(a) = [max(h_th(a, T_p), z_dry(T_p)) / max(h_th(a, T_ref), z_dry(T_ref))]³`, with
h_th the uncapped half-space depth of the 1200 °C isotherm and z_dry the depth of the *dry*
solidus (62 km at 1350 °C).

**New** (`lithosphere.bending_absolute = 1`, default):

    h(a, T_p) = max( min(h_th(a, T_p), h_cap),  z_wd(T_p) )
    B(a, T_p) = [h(a, T_p) / h_ref]^n,   n = bending_exponent = 3,   h_ref = max(h_cap, z_wd(T_ref))

- **h_cap = 100 km**: the present-day plate at subduction, limited by small-scale convection
  (Parsons & McKenzie 1978; Korenaga & Jordan 2002, 2003; Korenaga 2006 uses 100 km as the
  present plate; plate models 95–125 km: Stein & Stein 1992, Parsons & Sclater 1977). It is
  held fixed with T_p: in a hotter mantle the convective cap alone would be thinner (~40 km at
  1600 °C without dehydration, Korenaga 2006 Fig. 5), but there the dry layer is deeper than
  100 km anyway, so the cap's T_p dependence does not matter for T_p ≥ ~1290 °C.
- **z_wd: the wet-to-dry transition**, taken as the depth where the upwelling mantle crosses the
  *wet* (water-undersaturated) solidus and starts to dehydrate: 50 km below the dry solidus
  (Hirth & Kohlstedt 1996: wet ~115 km, dry 60–70 km under ridges today; Korenaga 2003; Korenaga
  2006 Fig. 4 caption: "wet solidus is placed 50 km below dry solidus"):
  `z_wd = z_dry(T_p) + 50 km`, with the model's z_dry ∝ (T_p − 1120 °C) (62 km at 1350 °C).
  It gives **112 km at 1350 °C, 139 km at 1450 °C, 166 km at 1550 °C, 179 km at 1600 °C**
  (Korenaga 2006: ~170 km at 1600 °C; "plate thickness for T_p > 1350 °C roughly follows the
  wet-to-dry transition"). Above it the residue is ~10² times stiffer than wet mantle at the
  same temperature (Hirth & Kohlstedt 1996; Korenaga & Karato 2008's water exponent 1–2;
  Korenaga 2006: 100× across the transition).
- **R constant** (200 km; Bevis 1986, Levitt & Sandwell 1995, Korenaga 2006), so n = 3. Davies
  (2009) and Irvine & Schellart (2012) argue R grows with h (n ≈ 1); `bending_exponent` stays as
  the sensitivity parameter, not changed.
- **Calibrated only at 1350 °C:** h_ref = max(100, 112) = 112 km, so B = 1 for every slab age at
  1350 °C (z_wd exceeds the cap): the present-day dynamics is unchanged by B. At 1450 °C
  B = 1.9, at 1550 °C **B = 3.26 for every slab age** (the old law: ×6.5 for young slabs,
  ×0.77–1.08 for old ones). This is Korenaga's ~×3.4.
- The lithosphere's *strength* (the cold top, `Lid::strength_factor`) is not touched by B.
- With `lithosphere.lid=0` the thickness is held at today's (B = 1).

**A caveat (stated, and run as a sensitivity).** In Korenaga's own reasoning the dry layer does
not make the plate thick by itself: it *stops small-scale convection from eroding* the thermal
boundary layer, which then keeps growing ("depleted lithosphere becomes so thick that thermal
conduction does not fully propagate down to its base before subduction", Korenaga 2006 §2.5.3,
his Fig. 6b: the difference < 10% for his typical plate). A hot dry layer that has not cooled is
~10²× stiffer than wet mantle, but at T_p that is still ~10²⁰ Pa s, not lithospheric. For a young
slab the physically stricter thickness is therefore

    h_tl(a, T_p) = min( h_th(a, T_p),  max(h_cap, z_wd(T_p)) )      (thermal limit)

which makes young slabs thinner in bending at every T_p, also today. The decision text (h =
max(thermal, dry)) is the default; the thermal limit is the switch
`lithosphere.bending_thermal_limit = 1`, run in the fixed-mantle sweep at 1350 and 1550 °C (it
changes the 1350 °C state, because young slabs bend less: reported, not re-calibrated).

## C. A larger bending share at the present-day calibration

**Where the model is.** In the old calibration bending takes 16% of the resisting power at
1350 °C (diagnostic, korenaga-vs-model §3); with A alone it rises (it now also acts on the
overriding plates' advance and no longer on the mantle-carried part), expected to ~25–30%.

**Literature (all contested):**
| source | bending share | what |
|---|---|---|
| Irvine & Schellart 2012 (lab) | 4–10% | of the slab's buoyancy energy |
| Capitanio et al. 2007 | ~3–20% | numerical |
| Leng & Zhong 2010 | 10–20% | numerical, of the dissipation |
| Wu et al. 2008 | ~25% | of the forces, R ≈ 390 km |
| Conrad & Hager 2001 | up to 40% | of the mantle's total convective resistance |
| Buffett 2006 | ~40% | bending force / upper-mantle slab buoyancy (a force ratio) |
| Rose & Korenaga 2011 | 30–50% | global, "of little significance" by their own words |
| Conrad & Hager 1999a | ~60% | of one 100 km slab's energy release |
| Korenaga 2003, 2006 | ~70% | of the global dissipation (K06's coefficients, 100 km plate) |

The share is not well constrained, so C is a **bracket of three calibrations at 1350 °C**,
chosen from the literature before any run, not from a result:
- **low ≈ 25–30%**: A and B with the old coefficients (no re-calibration); the upper end of
  the numerical and laboratory models (Wu et al. 2008; Leng & Zhong 2010).
- **central 40%** (the default): Conrad & Hager 2001's "up to 40%" of the total convective
  resistance and Buffett 2006's ~40%; the middle of Rose & Korenaga's 30–50%.
- **high 60%**: Conrad & Hager 1999a's per-slab estimate, towards Korenaga's ~70%.

**How the resistance is moved.** In Korenaga's energy balance there are two sinks: bending and
the mantle's viscous dissipation (∝ η_M). The model's counterparts of the latter are the basal
drag and the mantle's part of the slab resistance; both follow η. C scales both of them by one
factor `S_m` and the bending by `S_b`:

- `lithosphere.bending_scale` = S_b (bending coefficient × S_b; old: 1);
- `lithosphere.mantle_scale` = S_m (basal drag coefficient, hence also the mantle flow's
  traction which uses the same coefficient, and the mantle part of the slab resistance × S_m;
  old: 1). The boundary shear coupling, collision and initiation resistances, which use
  `basal_drag` as a unit, are **not** scaled (they are fault and collision strengths, not mantle
  dissipation).

Two unknowns, two conditions **at 1350 °C only**: the bending's share of the resisting power is
the target f, and the plates' mean speed (and with it sea-floor age and heat loss) is unchanged
against the old calibration (4.0 cm/yr, 56 Myr, 41.5 TW in the 1350 °C sweep). Procedure:
1. Run A+B (S_b = S_m = 1) at a fixed 1350 °C, 2 seeds × 200 Myr, with the power diagnostic.
2. Linear estimate at fixed velocities: with P_b, P_d (drag), P_sm (slab mantle), T (traction,
   driving), P_o (shear, initiation), pull and push powers:
   `S_b P_b = f P`, `S_m (P_d + P_sm − T) = pull + push − P_o − S_b P_b`, P the total
   resisting power.
3. Run the estimate (2 seeds × 200 Myr, diagnostic); adjust once if speed is off by > 10% or the
   share by > 5 points. Then fixed: these are the calibrated defaults (central) and the
   bracket values. Every check is at 1350 °C; nothing is fitted at another temperature.
4. Verified in the 4-seed sweep at 1350 °C: speed, sea-floor age, oceanic heat loss within
   ~10% of the old calibration (Earth-like: Earth ~4–5 cm/yr, ~60 Myr mean age (~34–40 Myr
   for the area-weighted Earth ocean floor; the model's own 56 Myr is the comparison), loss
   ~32 TW for Earth, 41.5 TW the model's own #272 excess).

`slab_sinking_speed` keeps its meaning only for the mantle part (S_m = 1, s = 0.4); this is
documented in the parameter's doc comment.

## D. The pending decisions, run as variants

- **drag_viscosity** (undecided): the central ABC is run with it on (default) and off.
- **The lid strength factor on continents** (undecided, ×0.76 at 1550 °C, costs 15% felsic
  crust): new switch `lithosphere.lid_continents` (1 = old: the factor applies to continental
  lithosphere too; 0: continental-origin lithosphere keeps today's strength). One evolving
  variant, ABC central with drag on, `lid_continents=0`. Cheap (one more request).

## E. Switches (prefix `lithosphere.`) and the old behaviour

| switch | default | old |
|---|---|---|
| `bending_convergence` | 1 (A) | 0 |
| `bending_absolute` | 1 (B) | 0 |
| `bending_thermal_limit` | 0 | 0 (sensitivity) |
| `bending_scale` | central calibration | 1 |
| `mantle_scale` | central calibration | 1 |
| `lid_continents` | 1 | 1 |

`bending_share` (0.4) keeps its meaning (the split of K₀); `bending_exponent` (3) too.
`lithosphere.bending_convergence=0 lithosphere.bending_absolute=0 lithosphere.bending_scale=1
lithosphere.mantle_scale=1` reproduces step 2 exactly (checked with the state hash at 1550 °C,
seed 0, 20 Myr, against the commit before).

## F. Tests

1. **A acts on both plates:** two plates converging at a trench, no drag: the bending torque on
   q is minus that on p; a uniform translation of both plates (the same ω) gets no bending
   force; with A on, the overriding plate's advance is resisted (it slows when bending grows),
   with A off it is not.
2. **B:** h_ref = 112 km; at 1350 °C B = 1 for ages 5–150 Myr; at 1550 °C B = (166/112)³ ≈ 3.26
   for every age; with `bending_thermal_limit`, B for a 10 Myr slab < 1 at 1350 °C, = 1 for
   ≥ 100 Myr slabs; the cap: a cold mantle (1250 °C, z_wd < 100 km) gives B = (100/112)³ for an
   old slab (the thermal part capped at 100 km), less for a young one.
3. **The present-day total at 1350 °C:** with C's calibration the slab coefficient and drag at
   1350 °C are exactly `S_m (1 − s) K₀ + S_b s K₀` and `S_m c`; with `bending_scale=1
   mantle_scale=1` the total slab coefficient at 1350 °C is exactly the old K₀ (so A+B alone
   leave the reference coefficients unchanged); and the old switches reproduce the old
   `slab_resistance` at 1350, 1450, 1550 °C to 1e-12.
4. The existing dynamics tests keep passing (they run at 1350 °C; if A changes a test's
   expected motion, the test is reviewed, not loosened blindly).

## G. Runs (after commit; `runs submit`, same args as step2)

Evolving, 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 50 --cell-dump`:
`abc` (central, drag on), `abc-nodrag` (`drag_viscosity=0`), `abc-low` and `abc-high`
(bracket, drag on), `abc-nolidc` (`lid_continents=0`).

Fixed-mantle sweep, 4 seeds × 300 Myr, `--duration 300 --snapshot-interval 50 --cell-dump
--set thermal.evolve=0 --set thermal.start_temperature=T`, T = 1350, 1450, 1550:
`sweep-abc`, `sweep-abc-nodrag`, `sweep-abc-low`, `sweep-abc-high`; `sweep-abc-tl`
(thermal limit) at 1350 and 1550 °C.

Power diagnostic (local temporary branch, not pushed; 2 seeds × 200 Myr, fixed mantle) at
1350 and 1550 °C for central ABC with drag on and off, and the bracket at 1550 °C.

## H. Analysis

[analyse.py](analyse.py) as before: per-seed means over 200–1000 Myr (sweeps 200–300 Myr),
paired exact sign-flip tests against base, step2 and nodrag; Holm over the four primary
metrics (T_p at 1000 Myr, loss at T_ref, sea-floor age, speed) per comparison; everything else
exploratory. Apparent exponent n of `Q ∝ ΔT^n` by OLS over the sweep's seed values, and
β = the sign of `d ln Q / d T_p` (n < 0 ⇔ Korenaga's β < 0). Speed split from the diagnostic:
subducting plate towards the trench, overriding plate advance, convergence, bending share.

The direction is judged on: the speed and sea-floor age at 1550 against 1350 °C in the sweep
and T_p at 1000 Myr against base; "Korenaga" if the loss falls with T_p (n < 0), "neutral" if
|n| < 1 and within noise, "classical" if n > 1.

## Changes after the review

An independent review (fresh agent, code and plan only; findings M1–M2, S1–S9, N1–N6) found
A's derivation (signs, torques, power, symmetric blocks) and B's numbers correct and the
calibration non-circular. Taken in:

- **M1, S2 – the bracket is fixed beforehand and calibrated alike.** f = **20% / 40% / 60%**,
  each calibrated at 1350 °C with the same two conditions. 20% is the upper end of the
  numerical and laboratory estimates (Leng & Zhong 2010: 10–20%; near the old 16%); 40% is an
  upper bound in Conrad & Hager 2001 ("up to 40%") and the middle of Rose & Korenaga's
  30–50%; 60% is Conrad & Hager 1999a's per-slab figure, towards Korenaga's ~70%. The bracket
  deliberately spans the literature; the central value is not a best estimate but the middle
  of a contested range (Buffett 2006's 40% is a force ratio, not a dissipation share).
- **M2 – the thermal limit is live at 1350 °C.** The bending law keeps its own lid shapes and
  does not go through `Lid::REFERENCE` or the step-2 shortcut; a unit test checks B < 1 for a
  10 Myr slab at 1350 °C with the thermal limit.
- **S1 – the share's denominator:** f = P_b / (P_b + P_d + P_sm), the bending against the
  mantle's dissipation (basal drag power on the plates, gross, and the slab's sinking); fault
  shear, initiation and collision terms are excluded (Conrad & Hager 2001's "total convective
  resistance"). With this denominator the old calibration has 16/(16+54+24) ≈ 17%. The
  linear estimate first rescales the powers of the A+B run to the old speed (dissipation ∝ U²,
  pull and push ∝ U).
- **S3 – the thermal limit gets equal weight:** it is calibrated at 1350 °C like the default
  (central share) and run as one evolving variant (`abc-tl`) next to the sweep; both readings
  of Korenaga's plate thickness are reported side by side.
- **S4 – the mantle part's velocity:** the mantle flow at a trench is largely driven by the
  slabs themselves, so resisting `v_p − v_m` keeps a classical-direction feedback for the mantle
  part. Stated as a limitation; switch `lithosphere.slab_mantle_convergence` (the mantle part on
  the convergence too, as a pair) run in the fixed-mantle sweep at 1350 and 1550 °C
  (uncalibrated: reported, with its 1350 °C shift).
- **S5 – S_m reaches the sheet and the breakup:** intended (a weaker mantle drag is weaker for
  the deforming plates as well); the 1350 °C checks add the plate count and the continental
  area, with tolerances fixed now: speed, sea-floor age, loss within ±10%, plates within ±20%
  of the old calibration's 1350 °C sweep.
- **S6 – the bending does not scale with the slab's length** under A: the plate bends at the
  hinge however long the slab is (`Φ ∝ η_L (h/R)³ u²` per trench length). The mantle part keeps
  the length factor; the calibration absorbs the difference.
- **S7 – the log** now gives the mantle part, the bending for 20 and 80 Myr slabs and the drag
  factor separately.
- **S8 – direction rule:** n from OLS over the seed values, with a seed-blocked bootstrap 90%
  interval (seeds resampled with their temperatures). Korenaga if the interval is below 0,
  classical if it is above 1, neutral otherwise.
- **S9 – attribution:** `sweep-a` (A only: `bending_absolute=0`) and `sweep-b` (B only:
  `bending_convergence=0`), scales 1, at 1350 and 1550 °C, 4 seeds.
- **N1:** the old switches keep step 2's expression literally (`Coupling::slab_resistance`'s old
  path, `Simulation::slab_resistances` with `bending_convergence=0`); the state hash is checked
  for a default evolving run and a fixed 1350 °C run against e8e0ec3. The full list for the old
  behaviour: `bending_convergence=0 bending_absolute=0 bending_scale=1 mantle_scale=1
  bending_thermal_limit=0 lid_continents=1 slab_mantle_convergence=0`.
- **N2:** B at 1550 °C is (165.9/112.1)³ = 3.25; tests compute expected values from the
  formula.
- **N3, N4:** as for the shear and yielding contacts, the torque balance uses the trench
  cell's position for both plates; the sheet puts q's force on its neighbouring cell. u is the
  convergence of the rotations only (no lagged deformation), as the old term had.
- **N5:** diagnostic runs are submitted with `--placement local`.
- **N6:** Korenaga 2006 puts today's wet solidus at ~100 km in the text and "50 km below the
  dry solidus" in Fig. 4; with the model's 62 km dry depth, 112 km is at the upper end. h_max
  in K06 is a stability limit. "~×3.4" mixes references: against a 100 km plate (166/100)³ = 4.6,
  against 112 km 3.25.

Not taken: dropping S_m from the sheet and breakup (S5, see above).
