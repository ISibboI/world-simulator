# #273 plan review (independent)

I checked the plan (`notes/issue-273/plan.md`) against the code in `src/tectonics/` on main
327ed3e, plus the uncommitted Part A/B diff already in the worktree. Severity: **blocker** means
fix it before the runs, **major** means fix it or answer it explicitly in the plan, **minor** is
an improvement or a check to add.

## Part A: trench suction

**A1 (major, close to blocker before A can become a default). Nothing limits how fast the
overriding plate rolls back.**
- The plate's speed towards the trench is limited by the slab's mantle resistance. That
  resistance acts only on the subducting plate `p` (`dynamics.rs` `slab_resistances` and
  `update_plate_velocities` ~l.357–366). The "rest" of the bending also acts on `p` only (~l.554–574).
- The overriding plate `q` is held back only by:
  - its basal drag;
  - the megathrust pair, which is capped at 2 × 10¹² N/m (`megathrust_pair`).
- Once the pair is at its cap, `q` takes `(f_su·b·2×10¹³ − 2×10¹²)` N/m of trench, held back only
  by drag (`basal_drag` 10¹⁵ Pa·s/m, ×4 under continents, less in a hot early mantle). With
  f = 0.25 and b = 1 that is 3 × 10¹² N/m net:
  - an oceanic sliver 220 km wide reaches ~40 cm/yr;
  - a continental plate 500 km wide reaches ~5 cm/yr.
- `q` is attached to the trench in this model (`polarity.rs` anchors the slab to the overriding
  plate), so its trench-normal motion over the mantle is the trench's migration. In nature that
  migration is resisted by the slab in the mantle (the "sea anchor"; Scholz & Campos 1995;
  Schellart 2008: rollback is mostly < 5–10 cm/yr). The model has no such resistance.
- The breakup code detaches pieces of ≥ 1 % as plates, so small back-arc plates will appear, and
  they are the ones that would run away.
- Recommendation: give the suction its anchor. Add a resistance on `q`,
  `−k_r ((v_q − v_mantle)·n) n` at the trench, with `k_r` taken from the same terminal-speed
  calibration as the slab's mantle part (`slab_resistances`, `slab_sinking_speed`). Suction then
  becomes a pull towards a finite rollback speed. The term is linear, so it fits the existing
  system.
- Add to the metrics: the trench-normal speed of `q` over the mantle at trench cells (p50/p99),
  and the number of plates < 1 %.

**A2 (major). The magnitude argument maps onto the wrong mechanism.**
- In Conrad & Lithgow-Bertelloni (2002, 2004), "slab suction" is the traction from the mantle
  flow driven by slabs detached into the lower mantle. It acts on both plates over thousands of km.
- The model already has that: `mantle.rs` downwellings with a 100 Myr memory (slab graveyards)
  and return flow, felt through drag.
- So "0.84× pull, half on the overriding side, minus the far part" does not derive 0.25. It
  starts from a quantity the model mostly has already.
- Schellart's ~70 % goes into flow around the slab (largely toroidal), which moves the slab and
  trench, not into traction on the overriding plate.
- The near-trench wedge suction of Forsyth & Uyeda is a different, smaller and poorly
  constrained term.
- Recommendations:
  - present 0.25 as a choice inside a plausible bracket, not as a derived value;
  - measure what the model already supplies: the drag of the return flow on overriding-plate
    cells within ~1000 km of trenches, as a fraction of the local slab pull, in base runs (no new
    run needed, it can come from the force balance at a snapshot). If it is already ~0.1–0.3×
    pull, A double-counts.

**A3 (major). The expected effect leaves out the megathrust pair on the same cell.**
- The pair already pushes `q` away from the trench at `boundary.neighbor`: `sheet.rs`
  `cell_forces` `force[boundary.neighbor] += resisting`, plus the pair blocks in the torque
  balance. Today it is up to 2 × 10¹² N/m of compression.
- The net trench load on `q` is therefore `suction − pair`:
  - f = 0.25: ~3 × 10¹² N/m net tension at full slabs. That adds ~0.06–0.1 to `S`, not 0.1–0.17;
  - f = 0.5: ~8 × 10¹² N/m.
- The plan's "~5 × 10¹² N/m adds 0.1–0.17" and "1.7× ridge push, 2.5× the cap" should be
  restated as net values.
- Consequence: with f ≥ 0.1·(cap/pull)/b, every overriding margin with a mature slab is in net
  tension. Andean-type compression of the upper plate could then come only from far-field forces
  (drag, ridge push behind it). Say this, and watch #283's thickness both ways. It may over-thin
  margins.

**A4 (major). Putting the whole load on the rim cell invites the failure mode #214 found.**
- #214: 62–67 % of new boundaries lie within 3 cells of the old one, and the rim yields first.
- Concentrating 5 × 10¹² N/m on the first overriding cell, which is often weak arc or thinned
  crust, makes the sheet stretch and split right behind the trench (`split_deforming_plates`).
  The result would be slivers (see A1), not a load carried into the interior.
- The plan's "for the sections through interiors this changes nothing" holds only if the rim
  does not yield first.
- Recommendations:
  - spread the force over the overriding cells within ~100–300 km (2–3 rings, weighted by
    distance). This is also closer to the wedge traction;
  - add #214's breakup-location metric (share of new boundary within 3 cells of an old one) and
    the parent/part sizes, so a rim-sliver outcome is visible as such.

**A5 (minor). Feedback loops to watch.**
- Suction raises convergence. Convergence feeds:
  - the downwellings (`subduction_rates` → `mantle.step`, kinematic, ×0.5 return flow), which
    drag both plates trenchward;
  - slab growth (`update_slab_lengths`), which raises `b` and so the suction.
- Both loops already exist for slab pull; A strengthens them.
- Report the total downwelling flux and the slab-length distribution against base.
- Continents mostly override and carry ×4 drag, so also watch net rotation (already in the
  metrics).

**A6 (minor, verified OK). Geometry and bookkeeping.**
- Sign: `BoundaryCell::normal` points from `plate` (here the subducting `p`) to `other`
  (`dynamics.rs` l.67–68, built from the direction to the other plate's neighbours, smoothed
  only if it stays on the same side, l.177–181). So `−normal` points from `q` into the trench.
  Correct.
- `neighbor` is always a cell of `other` at classification time (l.144–153).
- A trench cell gets `Trench` only if the segment's `overriding == other` (l.198–199), so `q` is
  the overriding plate.
- Triple junctions: each other plate gets its own entry, so there is no double suction.
- `q`'s own boundary cells are `Other` and get nothing, so there are no duplicates.
- Two things to note:
  - several `p` cells can share one `neighbor`. At convex trench bends the load per `q` cell is
    then 2–3× higher (fixed by spreading, A4);
  - hysteresis: `Trench` persists for a decaying slab while convergence > −min_convergence
    (l.200–204), so suction continues while the slab decays. That is physically right (free
    rollback after convergence stops is when suction matters most). Say so.
- The force is projected onto the neighbour's tangent plane in the diff, which is fine.
- The sheet uses `balance.boundaries` from the same step, and `trench_suction` re-evaluates
  `b`, as `boundary_force` does. Consistent.

**A7 (minor). Diagnostics will be incomplete.**
- `statistics.rs` l.282 (`pull_power`) and l.510 sum only `boundary_force`.
- `megathrust_and_power` has no suction term.
- Add the suction's power and its total, so that the driving-power budget stays comparable to
  base.

## Part B: sub-yield creep

**B1 (major). "Exactly what the sheet's stretching does" is false, and the runaway threshold is
far lower than the plan states.**
- `transport_crust` marks the extension fabric only where dilatation ≥ `RIFT_FABRIC_MIN_RATE` =
  10⁻¹⁵ s⁻¹ ≈ 0.032/Myr. The comment at `sheet.rs` l.1747–1749 gives the reason: "slow background
  creep does not (it would add up over time)".
- The creep marks fabric at any rate (`creep_sections`).
- The fabric heals over 200 Myr (`OROGENIC_HEALING_TIME`) and halves the strength at
  `rifted` = 1 (`RIFT_FABRIC_WEAKENING` 0.5). The steady fabric of a persistent section is
  therefore `r ≈ 0.2/Myr · 200 Myr · S³ · opening = 40 S³·opening`, where
  `S = S₀/(1 − 0.5 r)`.
- With opening 0.5 this converges for S₀ ≲ 0.2 and runs away to `S → 1` for S₀ ≳ 0.22–0.25.
- B creeps the most overloaded section of every analysed plate, which by construction sits in
  the upper tail (#214: interior p90 0.35–0.49). So "the median state is untouched; S = 0.5 runs
  away in tens of Myr" understates it. Any plate whose top section stays at S ≳ 0.25 for
  ~50–100 Myr would eventually break there.
- That may be the intent, but the plan must state the threshold and decide between two options:
  - keep the sheet's gate. Fabric then starts only at S ≳ 0.54/opening^⅓, and below that only
    heating acts (see B2);
  - drop the gate deliberately and argue why the 200 Myr memory of sub-yield strain is physical.
    Healing of fabric from tiny strains is likely faster than 200 Myr, and the sheet's own comment
    argues against it.

**B2 (minor, but it changes the mechanism). Below β ≈ 1.05 the heating does nothing to the
strength of old continents.**
- `thermal_strength = √(age/100 Myr)`, capped at 1 (`FULL_STRENGTH_AGE` 100).
- The McKenzie reset of fully cooled lithosphere gives:
  - β = 1.025: age 126 Myr;
  - β = 1.053: age 100 Myr.
- So small creep strains leave `lithosphere_strength` and `sheet_strength` (both use
  `strength_age`) unchanged, and the cooling resumes at once.
- Below S ≈ 0.5, B therefore works through the fabric alone, which makes B1 the core of Part B.
  The plan's physics paragraph (thinning, heating, necking) does not match what the code will do
  at those loads.

**B3 (minor; major on thinned margins). Resetting `birth` without thinning the crust is half of
McKenzie.**
- `birth` also drives:
  - the thermal uplift in `dry_elevation` (`crust.rs` l.543–547), weighted by `thermal_weight`,
    which is 0 for normal continental crust and > 0 for thinned/margin crust;
  - the oceanic-type heat flow in `thermal.rs` l.315, which feeds the T_p budget;
  - `unheated_lithosphere_thickness` (`weak_zones.rs` l.300–305).
- With the crust unthinned, B heats and lifts thinned margin and rim cells (sections end at
  plate edges, so rims are always on them) with no compensating subsidence. That gives spurious
  flank uplift and extra heat loss.
- Options:
  - use `Crust::reheat` (strength-only, like plumes). Then subsidence and heat flow stay
    untouched, but note that `reheated` takes the latest value in mixtures, not a heat-weighted
    one;
  - or restrict B to cells with `thermal_weight` = 0;
  - or justify the uplift as mantle-lithosphere thinning.
- Either way, report the change in mean continental elevation and heat flow for B against base.

**B4 (minor). Two strength scales for one material.**
- The creep rate uses `S` from the breakup's `lithosphere_strength` (healed keels at 1).
- Whether a sample is rigid uses `sheet_strength` (× `continental_strength` 0.5, the
  `rigid_viscosity` cutoff at s ≈ 0.28).
- The hand-off ("non-rigid in the sheet once weak enough") therefore depends on two
  calibrations that #256 left unreconciled.
- Fine as an interim step, but list it as a caveat, and check in the runs how often crept cells
  actually become weak sheet nodes.

**B5 (minor). Choosing the section.**
- Only one section per plate is crept, and it is re-chosen every 2 Myr with no hysteresis.
  Near-equal candidates can alternate, so fabric spreads over several bands instead of
  localising.
- The band includes the rim cells at both ends (weak already).
- Log the section's identity or overlap from one analysis to the next, and the share of creep
  strain on interior cells (more than 3 cells from a boundary).
- The 2-cell band with Δε per cell implies an opening speed ε̇·2ℓ. Say so, as a grid choice.

## Measurement

**M1 (major). Eight seeds cannot resolve the success criterion.**
- The plan's own per-seed s.d. of P1 is ~15 points.
- The runs diverge from the shared start within ~100 Myr, so pairing adds little over
  200–1000 Myr. The s.e. of a mean difference over 8 seeds is then ~7 points.
- A true 10-point drop is detected with only ~30–40 % power. The plan's "effects < 5 points not
  resolvable" understates this: about 15 points is the resolvable size.
- GitHub runners are free for this repository, so use 16 seeds (or 24) for A, AB and base, fixed
  now.

**M2 (minor). Make the criteria and the decision rule exact before looking.**
- "Tenures mostly ≤ 200–300 Myr" is vague. Write, for example, "median over seeds of the longest
  P1 > 50 % stretch ≤ 300 Myr".
- Name the one variant that is the candidate default (A at 0.25, or AB) and the rule if A2 or B
  alone wins.
- Quote base's expected values from #214/#275 next to each criterion.
- Holm only within a variant leaves a forking path across 4 variants. Either apply Holm over all
  variant × primary pairs, or label the non-candidate variants as exploratory.

**M3 (minor). Attribution metrics are missing.**
- Add:
  - breakup location (A4);
  - for the sections that broke, the share of their limit-analysis load from suction against
    drag, ridge push and pull (decomposed `load` in `analyse_sections`);
  - the rollback speeds and small-plate count (A1);
  - the back-arc extension behind trenches (sheet dilatation within ~300 km of trench cells) for
    #283;
  - creep strain on interior cells and the crept cells' sheet state (B4, B5).
- Without these, a lower P1 cannot be told apart from faster churn of slivers.

**M4 (minor). Controls.**
- A sensitivity run of B with the sheet's fabric gate, or with ε̇_y ÷ 10, would show whether B's
  effect hinges on the fabric memory (B1).
- The base-reproduces-main hash check is good. Also check that `trench_suction` = 0 and
  `creep` = 0 give the hash of main with breakup debug logging on.

## Simpler or more physical alternatives

**S1. Get the near-trench suction from the existing return flow first.**
- `subduction_rates` puts the downwelling sink at the trench cell (`dynamics.rs` l.1140–1159)
  and snaps it to a subdivision-2 grid (~1800 km).
- `sinking_slabs` already places the slab's mass `slab_offset` = 660 km under the overriding
  plate.
- Moving the sink to the same offset, on a finer downwelling grid (subdivision 3–4, core radius
  scaled down), would make the return flow pull the overriding plate trenchward. That is
  physically what wedge and slab suction is, it costs no new parameter, and it scales with
  subduction and conserves the mantle flux.
- Worth at least one variant before adding a free fraction of the pull.

**S2.** If A stays, couple it to a rollback anchor (A1) and spread it (A4). Then it is a hinge
that retreats at a finite speed rather than a free force.

**S3.** For B, the sheet already has power-law creep. Continental interiors are "rigid" only
because of the `rigid_viscosity` cutoff (s ≥ 0.28). A creep law inside the breakup module
duplicates that. A narrower step than the full recalibration that #214 tried is to treat
loaded, near-rigid continental samples on an overloaded section as weak nodes, so the sheet
strains them at its own viscosity, with its own heating, fabric gate and mass transport. That
keeps one creep law. If this is too costly, keep B but apply the sheet's fabric gate (B1).

## Summary

The plan is well grounded in #214's diagnosis, and switching both parts off for the base run is
right. Before the runs:
- (A1) bound the overriding plate's rollback speed with an anchor;
- (A2) re-derive, or honestly bracket, `f_su` against what `mantle.rs` already supplies;
- (A3) state the effect net of the megathrust pair;
- (A4) spread the force over 2–3 rings and measure where breakups happen;
- (B1) decide on the fabric rate gate and state the real runaway threshold (~0.22–0.25 at
  200 Myr healing);
- (B3) avoid uplift and heat flow from heating without thinning;
- (M1) use 16+ seeds.
