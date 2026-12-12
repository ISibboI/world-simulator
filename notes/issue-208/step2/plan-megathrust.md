# #208 step 2, A–B–C follow-up 1(b): A limited by the megathrust

PR #275. Sebastian's decision on the A–B–C results (2026-12-12): "Re-evaluate with 1(b)": keep
the A–B–C switches, but the force that A passes across the trench to the overriding plate must
not exceed what the plate interface (the megathrust) can transmit. Then re-run the A–B–C
evaluation. Project goal: an Earth-like planet, not Earth; grid effects (~110 km cells)
accepted; lean Korenaga where the physics is open, report honestly otherwise.

## Why

A ([plan-abc.md](plan-abc.md)) makes the bending a force pair `∓k_b u n` on the subducting plate p
and the overriding plate q, `u = (v_p − v_q)·n`, `k_b = K₀ s S_b B`. At today's calibration the
pair's force per trench length is `k_b u / L ≈ slab_pull × 0.84 × u / (10 cm/yr)`, ~5.5 × 10¹² N/m
at 3.3 cm/yr, ×3.25 more at 1550 °C. That force reaches q only through the megathrust. Real
subduction interfaces are weak:

- mean shear stress on megathrusts of order 10 MPa (force balance of the upper plate's relief:
  Lamb 2006, *JGR* 111, B07401: ~7–15 MPa, *mem.*), heat-flow estimates of effective friction
  0.02–0.13, i.e. some tens of MPa at seismogenic depths (Gao & Wang 2014, *Science* 345, 1038,
  *mem.*; Wang & He 1999);
- the coupled down-dip width is ~50–150 km (seismogenic zone widths, Hyndman & Wang 1993;
  Heuret et al. 2011, *mem.*);
- so the trench-normal force an interface transmits is ~10¹²–10¹³ N/m, of the same order as the
  model's subduction initiation resistance (3 × 10¹² N/m) and below the pair's force with A.

**Value used: τ̄ = 20 MPa over W = 100 km, `megathrust_strength` = 2 × 10¹² N/m**, the middle of
both ranges, chosen from the literature before any run and held constant with T_p (no
constraint on how the interface's strength changes in a hotter mantle; a hotter, wetter
interface would be weaker, not stronger). Not calibrated.

## The model

Per trench cell, cap `F = megathrust_strength × L` (L the trench length per cell). The bending
coefficient `k_b` is split into a pair part `k_pair` and a rest:

    k_pair = k_b                 if k_b |u| ≤ F
           = F / |u|             otherwise          (plastic interface)
    on p:  −k_pair u n − (k_b − k_pair) ((v_p − v_m)·n) n
    on q:  +k_pair u n

- **The pair** transmits at most F: a plastic interface (it slides at its strength), iterated in
  the torque balance like the yielding contacts (Picard, damped, tolerance 2% of F; started from
  the last step's rotations). The deformation sheet uses the same pair coupling, clipped to F
  at the final rotations, so there the force never exceeds F.
- **The rest goes to the mantle, on p:** once the interface slides, the upper plate no longer
  holds the hinge; the hinge is held by the slab in the mantle (the trench migrates with the
  slab — roll-back or advance, Scholz & Campos 1995; Schellart 2008; Lallemand et al. 2008,
  *mem.*), so the plate is bent as it moves past a hinge fixed in the mantle: `(v_p − v_m)·n`,
  the old one-sided form of step 2 (Conrad & Hager 1999's bending rate with the plate's
  velocity in the mantle frame). Both parts dissipate (`k_pair u² ≥ 0`, the rest as the slab's
  mantle part); the total bending coefficient stays `k_b`, so B and C keep their meaning.
- Limits: an unlimited interface (`F → ∞`) is A as before; `F → 0` is step 2's one-sided bending
  (without the slab-length factor of the old law, review S6). In between, splitting by the
  coefficient is a simplification: a full treatment would make the hinge's velocity an unknown
  between the interface and the slab's anchoring; on a rigid-plate grid without back-arc
  deformation there is no separate hinge. Stated as a limitation.
- Switches: `lithosphere.megathrust` (1 default; acts only with `bending_convergence`),
  `lithosphere.megathrust_strength` (N/m, 2e12). `megathrust=0` is A as first implemented, bit
  for bit (the old code path; state hash checked). All older switches unchanged.

## Diagnostics (log line `lithosphere:`)

Share of the bending trench cells at the cap, the pair's share of the bending coefficient, the
bending's share of the resisting power (`P_b / (P_b + P_drag + P_slab mantle)`, as the A–B–C
diagnostic), and the lithosphere's net rotation (cm/yr, equatorial). These make the net
rotation and the bending share available in every run (they were from a 2-seed diagnostic
before).

## Tests

- `megathrust_pair_never_exceeds_the_cap`: `k_pair |u| ≤ F`, `0 ≤ k_pair ≤ k_b`, the whole bending
  below the cap.
- `megathrust_limits_the_pair`: two plates at a trench: an unlimited interface reproduces A's
  velocities (1e-9); a weak one pushes the overriding plate less and converges faster; every
  trench cell's transmitted force ≤ F; the diagnostics see capped cells. The pair's
  action–reaction is by construction (the same symmetric blocks as A, the sheet's `±` forces);
  A's own test (`bending_resists_the_convergence_on_both_plates`) runs with the limit off.

## Calibration (C) at 1350 °C

The limit changes today's state (the cap is expected to bind at most trenches). Check first,
with the 1350 °C fixed-mantle sweep (4 seeds × 300 Myr): speed, sea-floor age and oceanic loss
within ±10% and plates within ±20% of step 2's 1350 °C sweep (plan-abc's tolerances). If they
hold, keep C's central scales (2.1 / 0.75) and report the bending share the log gives. If not,
recalibrate S_b/S_m with plan-abc's two conditions (share 40%, speed unchanged) at 1350 °C only,
documented.

## Runs (after commit; `runs submit`, args as A–B–C)

- Evolving, 8 seeds × 1000 Myr (`--duration 1000 --snapshot-interval 50 --cell-dump`):
  `mt` (ABC + megathrust, drag on), `mt-nodrag` (`drag_viscosity=0`). If the continents survive:
  `mt-nolidc` (`lid_continents=0`) and, for the pair, `mt-nodrag-nolidc`.
- Fixed-mantle sweep, 4 seeds × 300 Myr at 1350/1450/1550 °C: `sweep-mt`, `sweep-mt-nodrag`.
- Reused: `base`, `step2`, `nodrag`, `abc`, `abc-nodrag` and their sweeps (same commits).

## Analysis

As A–B–C ([analyse.py](analyse.py), [sweep.py](sweep.py)), plus the new log fields and collision
stacking and the sheet's deformation rms from the log. Paired sign-flip tests vs base, step 2
and abc; Holm over the four primaries. Seeds hit by the known hydrology bug (ocean taken as a
lake for a step, carbon NaN) are excluded and counted, not fixed here.
