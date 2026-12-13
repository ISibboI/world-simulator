# #230 fixes: plan

Sebastian (2026-12-11): fixes (a) and (b) of the investigation ([results.md](results.md),
[causes.md](causes.md)) become a PR to main; also look at the strain-rate spikes. Re-measure
on the current main first (#256, #260, #266, #270, #275 and #214 merged since).

## 1. Re-measurement on main 327ed3e

Barren default start, 8 seeds × 1000 Myr, snapshots every 100 Myr with the cell dump, at 6, 5
and 4 subdivisions. Means over seeds of the per-seed means at 200–1000 Myr
([fixes.py](fixes.py)). F1 and F3 are the investigation's experiment switches on the same code
(`sheet.orogenic_min_rate=1e-15`, `sheet.orogenic_proportional=1`).

| | s6 main | s6 F1 | s6 F3 | s5 main | s4 main | s4 F1 | s4 F3 |
|---|---|---|---|---|---|---|---|
| area ≥ 10⁻¹⁶ s⁻¹ (% surface) | 12.1 | 9.7 | 10.8 | 14.2 | 18.3 | 15.0 | 19.7 |
| continental crust ≥ 10⁻¹⁶ (%) | 40.6 | 34.3 | 38.0 | 55.6 | 69.6 | 54.1 | 73.4 |
| continental crust with deficit ≥ 0.59 (%) | 35.6 | 27.0 | 27.8 | 50.2 | 68.3 | 46.8 | 71.0 |
| … with deficit ≥ 0.9 (%) | 16.3 | 14.4 | 12.1 | 33.4 | 52.8 | 30.5 | 55.3 |
| cells ≥ 10⁻¹³ s⁻¹ per snapshot | 0.74 | 0.67 | 0.82 | 0.33 | 0.24 | | |

Paired differences (8 seeds): F1 at s6 −2.4 ± 1.2 points of the surface ≥ 10⁻¹⁶ (7/8 seeds),
deficit ≥ 0.59 −8.6 ± 4.6 (7/8); at s4 −3.3 ± 1.0 and −21.5 ± 5.5 (8/8). F3 alone is not
significant at either resolution (s6 −1.2 ± 1.5; s4 +1.4 ± 0.7).

**The problem is still there and larger than in the investigation** (continental crust
≥ 10⁻¹⁶: 15 / 23 / 32 % then, 41 / 56 / 70 % now at 6 / 5 / 4 subdivisions). The deforming
continent is still almost exactly the continent with a large thermotectonic deficit
(`orogenic`, which #214 turned into the deficit of the lithosphere's thickness and which the
initial continents now start with: 41 % of the continental crust at ≥ 0.59 at t = 0). It stays
at 35–40 % for 700 Myr, so it is kept up by processes, not inherited.

**Spikes are still there** (~0.7 cells ≥ 10⁻¹³ s⁻¹ per snapshot at 6 subdivisions, up to
10⁻⁸ s⁻¹). A diagnostic build (not committed) logged every strain rate ≥ 10⁻¹³ s⁻¹ in the
strain estimate of `deform_plates` for seed 3, 0–110 Myr: 38 of 39 come from samples with only
**two** neighbours in the plate, nearly on a line (det(ΣxxT) / (tr/2)² = 10⁻¹⁶–10⁻⁴), all
rigid samples at the edge of a block next to a weak node. The least-squares gradient across the
line is undetermined, and the check `|det| < 1e-6` (in m⁴, where det ~ 10²⁰) never fires. The
remaining one is a real fast weak sample (1.2·10⁻¹³, three neighbours, well conditioned).

The spikes are not only cosmetic: the dilatation × 1 Myr is the strain the transport uses, so a
spike of 10⁻¹⁰ s⁻¹ is a strain of ~3000. A shortening spike sets the deficit to 1, a stretching
spike resets the thermal age to zero (McKenzie β) and sets the rift fabric to 1, at one sample.

## 2. Fixes (each behind a switch; defaults on)

### (b) Orogenic marking by the sheet only where it deforms like an orogen

Now: every shortening increment of continental lithosphere adds its strain to the deficit,
at any rate. Fix: only where the shortening rate is at least `sheet.orogenic_min_rate`
(new default 10⁻¹⁵ s⁻¹; 0 restores the old behaviour). The experiment switch becomes the fix.

Physics:
- It is the threshold the same code already uses for the rift fabric (`RIFT_FABRIC_MIN_RATE`):
  deformation fabric and lithospheric disruption form where deformation localises, not in slow
  distributed creep, which on the sheet also oscillates in sign (measured |net| / gross 0.6–0.7)
  and would add up over the healing time.
- 10⁻¹⁵ s⁻¹ is also the sheet's `reference_strain_rate`, above which power-law creep softens and
  localises the deforming zone; below it the sheet creeps linearly.
- Against healing: the deficit grows by ε̇ and heals with τ = 200 Myr, so creep at ε̇ holds it at
  ε̇τ. At 10⁻¹⁶ s⁻¹, ε̇τ ≈ 0.6: re-thickening by conduction keeps pace with the deformation; at
  10⁻¹⁵, ε̇τ ≈ 6 and the deformation clearly outruns it (a thermal Péclet argument: removal of
  thickened lithosphere needs thickening faster than diffusion can stabilise it, Conrad & Molnar
  1997; Molnar, Houseman & Conrad 1998).
- Slow coherent shortening still weakens the lithosphere, through the crustal thickness term
  `(h₀/h)²` of `sheet_strength` (hot thick crust), and fast shortening near collisions (where
  the sheet takes up ~40 % of the convergence at ≥ 10⁻¹⁵ s⁻¹) still marks it.
- The orogeny record and the sheet statistics: the `orogeny` time stamp stays as it is (inside
  the marked branch); the logged sheet shortening keeps counting all shortening (the counters
  move above the rate test).

Alternative considered: a net (time-averaged) shortening criterion. It needs a new per-sample
state carried with the crust (mixing, splitting), and at the measured coherence it would remove
only ~1/3 of the marking; coherent creep at 10⁻¹⁶ s⁻¹ would still hold the deficit at ~0.6 and
keep the weak → creep → weaker feedback. Not chosen.

### (a) Collision weakening in proportion to the thickening strain

Now (`apply_additions_inner`): every continental sample of a collision band that thickens by
≥ 1 % of its column (`MIN_OROGENIC_STRAIN`) and is thicker than 35 km gets the full deficit 1
(`mark_orogeny`). The band is ~(N+1) cells wide (600 / 720 / 960 km at 6 / 5 / 4 subdivisions).

Fix (switch `collision_orogeny_strain`, default 1; 0 restores): the same law as the sheet's own
shortening after (b). Per call of `apply_additions` (one substep of length dt), the crust each
sample receives from collisions is summed over all additions and band passes; the deficit then
grows by the thickening strain ε = Δh / h (thickness before the call), at most to 1, **where
ε / dt ≥ `sheet.orogenic_min_rate`** (10⁻¹⁵ s⁻¹ = 3.2 % per Myr). A column doubled at the
contact is fully reworked; an outer ring thickening by 1 % per Myr gets nothing (it weakens
through its thicker crust). The rate test matters: without it, outer rings thickening by
~2 %/Myr would still saturate against the 200 Myr healing (ε̇τ ≈ 4) in any collision longer
than ~50 Myr, which is probably why F3 alone did nothing. (F3 also divided by the thickness
after the addition, so its numbers do not stand for this law.) The old rule's 1 % per addition
is a rate threshold that depends on the substep length (~3·10⁻¹⁶ s⁻¹ at 1 Myr, lower with
substeps); the new one does not. The orogeny time stamp (`orogeny`, the record used for marble
reheating and the display) is still set under the old conditions (≥ 1 % in a band, > 35 km).
The 35 km condition is dropped for the deficit, as in the sheet's marking (review). Within a
call, later additions no longer see the deficit of earlier ones in their band weights (one
substep; no order dependence). The lower plate's leading edge (`mark_lower_plate_fronts`,
one ring) and sutures keep the full mark: there the lithosphere is bent, thrust and underthrust
(large strain). Both are one or two cells wide, so their marked width grows with the cell size
(review); the diagnostic below measures how much they add before deciding whether to mark
them by cell average.

Physics: the thermotectonic deficit stands for lithosphere reworked by deformation (thinned,
heated, delaminated mantle lithosphere, fabrics); strain softening saturates over strains of
~0.5–1 (Huismans & Beaumont 2003), and the band's taper already puts the strain near the
contact (England, Houseman & Sclater 1985). The grid term: the band stays whole rings wide, but
its outer rings, which take a small share, are no longer fully weakened, so the weak belt's width
follows the strain, not the cell size. Accepted coarse-grid effect (#64): the band itself.

On the current main, F3 alone did not reduce the deforming area. It is still the right law, and
the investigation found it effective together with (b) (sheet marking otherwise refills the
belt); the attribution runs below check this.

### (c) Strain-rate spikes

In `deform_plates`, the strain estimate requires at least three neighbours in the plate and a
well-conditioned normal matrix: det ≥ 0.1·(tr/2)², the test `gradient` already uses (switch
`sheet.strain_conditioning`, default 1). Samples failing it get no strain rate (like slivers,
which the code already treats as having "no meaningful strain"). Two neighbours 60° or 120°
apart still pass, so no extra neighbour rule is needed. It is a numerical fix, but the spikes
fed back into the physics (power-law softening of the next step's viscosity, the deficit, the
heating by stretching and the rift fabric at single samples, the seismicity and the area
statistics), so it is measured as a variant of its own and (a), (b) against it.

## 3. Measurement

- A temporary diagnostic commit (reverted before the PR) logs the deficit added per source per
  snapshot interval (sheet shortening below / above 10⁻¹⁵ s⁻¹, collision band, lower-plate fronts,
  sutures), so the "collision weakening extent" is measured directly. It changes nothing in the
  simulation (state hash checked against main on a short run).
- Barren default start, 1000 Myr, snapshots every 100 Myr with the cell dump:
  - s6, 16 seeds: main (all switches 0), (c), (c)+(b), all three, and all three with
    `orogenic_min_rate` 3·10⁻¹⁶ (threshold sensitivity). (a)'s share is all − (c)+(b), since
    (a) shares (b)'s rate;
  - s5 and s4, 8 seeds: main and all three (resolution dependence).
- Primary outcome: the deforming area (≥ 10⁻¹⁶ s⁻¹, of the surface and of the continent) and
  its overlap with the high-deficit continent; the deficit metrics fall partly by construction.
- Guards: crust > 50 km (mean and per-seed maximum: #214's plateau failure was one seed),
  flooded continental crust, the largest continental share deforming per seed (runaways).
- Metrics ([fixes.py](fixes.py)): area ≥ 10⁻¹⁶ and ≥ 10⁻¹⁵ s⁻¹; continental share ≥ 10⁻¹⁶;
  continental area with deficit ≥ 0.59 and ≥ 0.9, mean deficit; deficit added per source
  (diagnostic); cells ≥ 10⁻¹³ s⁻¹ and the largest strain rate; T_p; continental area; plate
  speeds (mean, RMS of plates > 1 %, continental); run time and exit codes. Paired by seed.
- Watch for side effects: fewer weak belts mean a stiffer sheet. Check continental thickness
  (crust > 50 km), flooded continental crust, collision convergence partitioning, breakup
  counts (stronger continents rift less?) and plate speeds.

## 3b. Review

Independent review: [review-plan-fixes.md](review-plan-fixes.md). Folded in: (a) uses (b)'s
rate and the strain of the whole call, thickness before; 35 km dropped for the deficit;
statistics count all shortening; (c) measured as its own variant; 16 seeds at s6; threshold
sensitivity run; guards on thick crust and runaway seeds; diagnostic split into weak and rigid
samples (rigid edge samples next to weak ones can strain ≥ 10⁻¹⁵ and still be marked). Not
taken: a log ramp instead of the step at 10⁻¹⁵ (the rift fabric uses the same step; the
sensitivity run checks the choice); cell-average marks for fronts and sutures (decided after
the diagnostic).

## 4. Tests

- (b): a sheet test like `rifting_marks_an_extension_fabric_but_creep_does_not` for shortening:
  slow convergence leaves the deficit unchanged, fast convergence adds its strain.
- (a): band test: a ring with a small share gets a deficit equal to its strain, the contact
  saturates at 1, the orogeny record still set; switch 0 restores the full mark.
- (c): a sample with two collinear neighbours gets no strain rate (unit test on the estimate,
  factored into a small function).

## 5. Interaction with #273

#273 works on breakup and sheet recalibration in the same files. Keep the change local to the
marking lines in `transport_crust`, `apply_additions_inner` and the strain estimate; no
renaming, no change to `sheet_strength`.
