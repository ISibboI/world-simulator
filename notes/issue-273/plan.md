# #273: trench suction / slab rollback and runaway rifting: plan

Starting point: main 327ed3e (#275 merged: megathrust cap 2 × 10¹² N/m, `drag_viscosity` and
`lid_continents` off; #260 merged). Barren preset, epoch 0 (~4.0 Ga), 6 subdivisions
(~110 km cells). Goal: an Earth-like planet, not Earth; grid artefacts are accepted and named.

## 1. What the investigation (#214, `agent/plate-breakup`) found

- The plate that carries the most continent holds 52 % (main then) of all continental crust on
  average over 200–1000 Myr; Earth today ~25 %. Supercontinents last ~100–200 Myr in a
  400–700 Myr cycle. A plate of ~30 % of the sphere around assembly is plausible; the gap is
  persistence.
- Interior sections of large plates (parts ≥ 25 % on both sides) carry a median 13–16 % of
  their strength (p90 0.35–0.49, p99 0.8–1.4). Loads reaching the interiors (ridge push
  ~3 × 10¹² N/m, drag of the same order) are ~10× below the strength (0.63–1 × 5 × 10¹³ N/m).
  Deep breaks need ~2–3× more load in the upper tail.
- **No load pulls a continent-bearing, overriding plate apart**: in the code, the overriding
  side of a trench gets no force (`BoundaryKind::Other` → `boundary_force` = 0). Slab pull acts
  only on the subducting plate.
- Lithosphere with sheet strength ≥ 0.28 is rigid, so a continental interior loaded below its
  intact strength never starts to stretch, thin and weaken. The breakup test is one-shot:
  `S > 1` for 5 Myr, else nothing.

## 2. What is already in the model and why it does not do this

- The mantle flow (`mantle.rs`) has downwellings at trenches, which draw flow towards them
  (return flow fraction 0.5), felt through basal drag. That is the long-wavelength part of
  slab-induced flow ("slab suction" of Conrad & Lithgow-Bertelloni 2002/2004). But the
  downwellings sit on a coarse grid (subdivision 2, ~1800 km spacing) and the flow of each is
  softened within a core radius of 0.1 rad (~640 km), where it falls to zero at the sink. The
  traction of the slab on the overriding plate within a few hundred km of the trench (the
  mantle wedge and the retreating hinge) is not represented.
- `slab_pull` (2 × 10¹³ N/m) is documented as the *effective* pull: "the gross negative
  buoyancy of a slab is several times larger, but most of it is balanced by the viscous
  resistance of the mantle to the sinking slab". That mantle-supported part is what drives the
  slab-induced flow, including the near-trench suction and rollback. So a suction force on the
  overriding plate is not taken out of the transmitted pull; it is the reaction of part of the
  weight that the model so far leaves unaccounted for at the trench.

## 3. Part A: trench suction on the overriding plate (switch `trench_suction`)

**Physics.** A sinking slab whose hinge retreats (rollback) pulls the overriding plate towards
the trench: the low dynamic pressure and corner flow in the mantle wedge and the hinge's
retreat (Forsyth & Uyeda 1975 "trench suction"; Schellart 2004/2008; Conrad &
Lithgow-Bertelloni 2004). A supercontinent ringed by subduction is then under tension
(Bercovici & Long 2014, GRL 41), the mechanism of dispersal by peripheral subduction. Where the
overriding plate is weak, it stretches behind the arc (back-arc extension, #283).

**Implementation.**
- For every trench boundary cell (the subducting plate `p`'s cell, `kind = Trench`), a force on
  the overriding plate `q` at the trench cell's neighbour of `q` (`boundary.neighbor`),
  pointing towards the trench (`−normal`, the normal pointing from `p` to `q`):
  `F_su = f_su · slab_pull · b · ℓ`, with `b` the same net slab buoyancy that sets the pull
  (`trench_slab_buoyancy`, ≥ 0: age, slab length that has sunk, the #271 column) and `ℓ` the
  boundary length per cell. Buoyant slabs (b ≤ 0) give no suction.
- It enters both places that use the boundary forces: the torque balance
  (`update_plate_velocities`, as a driving torque on `q`) and the per-cell loads of the sheet
  and of the breakup analysis (`sheet.rs::cell_forces`). So a plate ringed by trenches gets no
  net force but internal tension, which the limit analysis of the sections sees, and a weak
  overriding margin stretches in the sheet.
- A plate pulled towards a trench on one side only moves towards it: the trench (the edge of
  the overriding plate) retreats in the mantle frame. That is rollback kinematics in a model
  whose trench is attached to the overriding plate.
- `f_su = 0` (default while measuring) reproduces main bit for bit.

**Magnitude (not tuned).** Conrad & Lithgow-Bertelloni (2004, JGR) find slab-suction tractions
totalling ~1.6 × 10²¹ N against ~1.9 × 10²¹ N of slab pull (0.84×), acting on both plates and
over the whole footprint of the slab-induced flow. Schellart's experiments put ~70 % of a
slab's buoyancy into rollback-induced flow. Half of the suction acts on the overriding side
(~0.4 × pull), and the model's long-wavelength return flow already carries the far part.
Central value `f_su = 0.25` (5 × 10¹² N/m for a full reference slab, ~1.7× ridge push and 2.5×
the megathrust cap); bracket `f_su = 0.5` (none of it represented by the return flow). Both
are run; the central value is the candidate default. Expected effect from #214's numbers: on a
section between trenches on two sides, ~5 × 10¹² N/m against 3–5 × 10¹³ N/m of strength adds
~0.1–0.17 to `S`, at 0.5 twice that, i.e. 2–3× the present median, as the investigation said
is needed in the upper tail. Whether that suffices is the experiment.

**Grid.** The force is applied in the first cell of the overriding plate (~110 km); in nature
the wedge traction spreads over ~100–300 km. For the sections through interiors this changes
nothing; in the sheet it puts the extension at the margin cell rather than a few hundred km
behind the arc.

## 4. Part B: rifting as a runaway: sub-yield creep along loaded sections (switch `breakup.creep`)

**Physics.** Lithosphere loaded below its intact (brittle-plastic) strength still creeps:
power-law creep of the ductile part, `ε̇ ∝ σⁿ`. Stretching thins and heats it (McKenzie
1978), which weakens it and raises the stress on what is left: necking runs away when the
weakening outpaces conductive cooling, and fails (a failed rift) when it does not (Kusznir &
Park 1987; Buck 1991, 2006). The model's one-shot test misses this for continental interiors,
which are rigid in the sheet.

**Implementation.** At every section analysis (every 2 Myr), for each analysed plate's most
overloaded section (the limit analysis's mechanism, which is where the deformation would
localise), on the continental-origin cells along it (the cells on both sides of the section):
- creep strain `Δε = Δt · ε̇_y · min(S, 1)ⁿ · max(opening, 0)`, with `n` = the sheet's stress
  exponent (3) and `ε̇_y = 1 / breakup.time` (a strain of order 1 over the 5 Myr in which a
  yielding zone localises into a boundary, ~6 × 10⁻¹⁵ s⁻¹, within the 10⁻¹⁵–10⁻¹⁴ s⁻¹ of active
  rifts). `opening` is the share of the mechanism that opens (`SectionRecord::opening`): only
  extension creeps here; shortening is the sheet's business.
- The strain does exactly what stretching does in the sheet's transport (`transport_crust`):
  McKenzie heating with `β = 1 + Δε` (the thermal age is reset to the one with the thinned
  lid) and the extension fabric `mark_extension(Δε · rift_fabric)`. It heals as before: the
  thermal age grows back, the fabric decays with the orogenic healing time (200 Myr).
- No mass moves: the crust is not thinned. The creep strain while rigid is small (≲ 0.1 per
  10 Myr below S ≈ 0.6) and the zone becomes non-rigid in the sheet once its strength drops
  below the sheet's rigid threshold; from there the sheet stretches it with mass transport.
- Rates: `S = 0.15` (median interior) → 0.07 % strain per Myr, negligible; `S = 0.5` → 2.5 %
  per Myr, a runaway within a few tens of Myr unless the load moves on. So the median state is
  untouched and the upper tail weakens, which is the physics of failed vs. successful rifts.

**Recalibrating the sheet on #256's strength scale** (its decision 1) is not done here: the
unified-sheet variant of #214 produced a plateau runaway, and it is calibration rather than a
mechanism. B gives continental interiors the missing path into the sheet instead. If A and B
do not disperse the supercontinent, the recalibration becomes the next lever (named in the
results).

## 5. Relation to #283 (thick continents, no upper-plate extension)

A pulls overriding margins towards their trenches. Where the margin is weak (thickened belts,
young arc crust), the sheet stretches it, which thins the crust that the megathrust's
compression thickened: back-arc extension. This serves #283, but #283 is not solved here (its
cause is not isolated; gravitational collapse and the foundering of thick columns are its
other levers). The results report median continental thickness and flooded share so that the
effect on #283 is visible.

## 6. Measurement

**Runs** (via `runs`, GitHub runners), all 16 seeds × 1000 Myr (see section 8),
`--duration 1000 --snapshot-interval 25 --cell-dump`, with
`RUST_LOG=info,world_simulator::tectonics::breakup=debug` (breakup events with the parent's
size; debug logging changes nothing in the state):

| label | switches |
|---|---|
| base | branch with both switches off (must reproduce main: state hashes checked on a short local run) |
| A | `--set trench_suction=0.25` |
| A2 | `--set trench_suction=0.5` (bracket) |
| B | `--set breakup.creep=1` |
| AB | `--set trench_suction=0.25 --set breakup.creep=1` |

**Metrics** (per seed, mean over snapshots 200–1000 Myr, 33 snapshots, from the cell dumps and
the log):
- Primary (fixed now): (P1) share of continental-origin crust area on the plate carrying the
  most of it; (P2) largest plate's share of the sphere.
- Dispersal: fraction of time with P1 > 50 %; longest stretch with P1 > 50 % (tenure, Myr);
  number of dispersal events (P1 falling below 40 % after having been above 60 %).
- Plate count; stress breakups of plates ≥ 15 % of the sphere and of those into parts ≥ 25 %
  of the parent (log).
- Plate speed (mean and max), T_p at 1000 Myr, oceanic heat loss, mean sea-floor age,
  continental area, felsic mass, land, median continental thickness and flooded share of
  continental crust (#283), net rotation.
- Stability: failed seeds, NaN, unsettled velocity solves, runtime.

**Statistics.** Unit: the seed. Paired exact sign-flip permutation test on per-seed
differences against base (seeds share their start, so pairing helps early and fades as runs
diverge); Mann–Whitney as a check. Holm over P1 and P2 per variant. With 8 seeds the smallest
two-sided p is 0.0078. No seeds added after the first look. Effects smaller than ~5 points are
not resolvable (per-seed s.d. of P1 ~15 points in #214).

**Success** (stated before the runs): P1 lower by ≥ 10 points with A or AB (towards ~25–40 %),
supercontinent tenures mostly ≤ ~200–300 Myr with at least one dispersal per seed, without
breaking the rest: T_p within ±30 K of base, sea-floor age within ±15 %, continental area
within ±3 points, plate speeds within the Earth-like 2–10 cm/yr, no failed seeds.

**Default.** If A (and/or B) meets the criteria, it becomes the default in the PR (off
reproduces main). Otherwise the switches stay off and the PR reports the result as a partial
step ("Part of #273").

## 7. Tests

- Unit: a two-plate trench puts the suction on the overriding plate towards the trench with
  `f_su · pull`; a plate between two trenches gets internal tension (sheet loads) and no net
  force; `trench_suction = 0` leaves forces unchanged.
- Unit: creep marks fabric and heat only on continental cells along an opening section, scales
  with `Sⁿ`, and does nothing with `breakup.creep = 0`.
- Regression: both switches off reproduce main's state hash.

## 8. After the plan review ([review-plan.md](review-plan.md))

Changes made before any run:
- **A1 (rollback has no limit):** the overriding plate's trenchward motion over the mantle is
  now resisted by the same fraction `f_su` of the slab's mantle resistance
  (`slab_resistances().0`). The retreating slab must move through the mantle, so suction alone
  moves the plate at most as fast as the slab's pull alone moves the subducting plate. This
  rules out runaway back-arc slivers.
- **A4 (load on one rim cell):** the suction and its resistance are spread evenly over the
  overriding plate's cells within 2 cell steps of the trench (~200–300 km, the wedge).
- **A3 (megathrust pair):** granted. The pair pushes the same margin the other way, so the net
  load is smaller than the plan's estimate. A new log line reports the mean suction, the net
  force (less resistance and pair) and the rollback rate. In a 60 Myr check at f_su = 0.25:
  mean 3.1–3.3 × 10¹² N/m, net 1.2 × 10¹² N/m, rollback 1.7–2.4 cm/yr.
- **A2 (magnitude):** granted that 0.25 is a choice within a literature range, not a derivation.
  The 0.5 bracket stays. The reviewer's alternative (move the return-flow sink 660 km under the
  overriding plate on a finer grid) is noted as a follow-up option. It would change the
  large-scale flow everywhere and needs its own calibration.
- **B1 (runaway threshold):** the creep now marks the extension fabric only at strain rates of at
  least the sheet's `RIFT_FABRIC_MIN_RATE` (10⁻¹⁵ s⁻¹), as the sheet does. With
  `ε̇_y = 0.2 /Myr` that means `min(S,1)³ · opening ≥ 0.16`, i.e. S ≳ 0.54 for pure opening.
  Slower creep only heats.
- **B2/B3 (heating):** the creep now resets only the strength's thermal age (`Crust::reheat`),
  not the crust's `birth`. With no crust thinned, nothing is lifted and no oceanic-type heat
  flow is added. Old lithosphere is hardly weakened by small β, so in practice B works through
  the fabric in the upper tail.
- **M1 (power):** 16 seeds (0–15) per variant instead of 8. The table in section 6 reports all
  16; P1 and P2 are the primaries, with Holm across them within a variant. The candidate default
  is **A** (f_su = 0.25), or **AB** if B adds to it. A2 and B are a bracket and an attribution,
  not candidates.
- Tenure is defined exactly in `plates.py`: the longest run of consecutive 25 Myr snapshots with
  P1 > 50 %.
- Default check: with the new default (`trench_suction = 0.25`) and no `--set`, seed 0 reproduces run A's state hash at 25 Myr (`8518c5b13a91fedc`).
- Off-switch regression: both switches off reproduce main's state hashes over 60 Myr
  (`e47fc9e0a7b86413` at 60 Myr, main 327ed3e and the branch).
- Not done: a per-breakup rim/depth probe like #214's (heavy). Mechanism metrics are the
  breakups of plates ≥ 15 % and the share of those with a piece ≥ 25 % of the parent.
