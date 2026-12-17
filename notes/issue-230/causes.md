# #230: where the sheet's intraplate strain comes from (code trace)

Main at 5322e16 (#182's sheet in `src/tectonics/sheet.rs`). Numbers from [results.md](results.md).

## 1. There is no background strain inside strong lithosphere

The sheet is not a continuum with a noise floor. Every sample whose viscosity is at least
`sheet.rigid_viscosity` = 10²⁸ Pa·s·m is rigid, and connected rigid samples form blocks with one
rotation each (`deform_plates`). A block's velocity is a rigid rotation, so its strain rate is
exactly zero (to ~10⁻¹⁹ s⁻¹ from the sphere's curvature). Strain rates are only computed for
samples near moving ones; all others are reset to 0.

- Old ocean, young ocean beyond the ridge flank and full-strength continent are rigid: 95–99% of
  the ocean has exactly zero strain at every resolution.
- Non-zero strain is found only in **weak** samples (η < 10²⁸) and in a one-cell **rim** of rigid
  samples next to them. The strain at a rim sample is the least-squares gradient over its
  neighbours, some of which are weak. Rims carry 10–15% of the area at ≥ 10⁻¹⁶ s⁻¹ (9% at 6
  subdivisions, 15% at 4) and a good part of the 10⁻¹⁷–10⁻¹⁶ band (26–43% of it is rigid).

So the question is not "why is there a background strain rate everywhere?" but "why is so much
continental lithosphere weak, and why is that resolution-dependent?".

## 2. Inside weak lithosphere the strain rate is set by the viscosity floor

`sheet_viscosity` = `strong_viscosity` (2·10³¹) × s⁶, softened by power-law creep (at most ×5), and
floored at `min_viscosity` = 10²⁷ Pa·s·m. With s = 0.5 for healed continent, η = 3·10²⁹ (rigid).
Any of the weakening terms quickly drops s below the rigid threshold (s < 0.28, or < 0.37 when
fully softened):

| weakening term in `sheet_strength` | alone makes continent weak when |
|---|---|
| orogenic `1 − 0.75·o` | o ≥ 0.59 |
| thickness `(35 km / h)²` | h ≥ 47 km |
| thermal `√(age/100 Myr)` | strength age ≤ 31 Myr |
| rift fabric `1 − 0.5·r` | r ≥ 0.87 (≥ 0.53 when fully softened) |
| magma weakening (×0.1 on the viscosity above a plume) | healed continent 3·10²⁹ → 3·10²⁸: any further weakening reaches the floor; the only way young ocean (s ≥ 0.35, η ≥ 3.7·10²⁸) becomes weak |

Because of the sixth power, a weak sample usually drops straight to the floor. The median
viscosity of the samples at ≥ 10⁻¹⁶ s⁻¹ is exactly 10²⁷ at all three resolutions (p90
3–11·10²⁷). In practice the *deforming* set is close to **two states: rigid, or at the floor** (28–34% of the weak samples lie between the floor and 10²⁸, and 5–7% of them strain at < 10⁻¹⁷ s⁻¹).

At the floor, the strain rate is roughly the force per length divided by the floor viscosity. The
forces are boundary forces of ~10¹² N/m, the potential energy of thick crust (`gpe_factor` 2), and
basal drag on a weak patch of width W (c·Δv·W with c = 4·10¹⁵ Pa·s/m under continents). These give
10⁻¹⁶–10⁻¹⁵ s⁻¹ (median of the non-zero values 0.7–1·10⁻¹⁶, p90 4–6·10⁻¹⁶). The sheet's
deformation length √(η/c) is ~500 km at the floor, so weak patches larger than that are dragged
along by the mantle flow and deform internally.

**This part is physical.** 10²⁷ Pa·s·m is the depth-integrated viscosity of the weakest
continental lithosphere on Earth (~10²² Pa·s over ~100 km, Tibet; England & Molnar 1997; Flesch
et al. 2001). Belts with that viscosity do deform at 10⁻¹⁶–10⁻¹⁵ s⁻¹ (Tibet, Basin and Range,
Aegean in the GSRM). Neither the viscosity floor, nor smoothing, nor the 1 Myr step creates the
strain:
- Ocean rigidity is by construction (`oceanic_min_strength` 0.35 gives η ≥ 3.7·10²⁸ > rigid; 0.1% of the ocean is weak, 90% of its strain ≥ 10⁻¹⁶ is rim), not a result.
- The velocity solve is instantaneous (a Stokes-like balance). Its strain rate does not depend on
  the time step.
- The only lag is the under-relaxed viscosity (the geometric mean with the last step). It
  converges and does not oscillate.
- The 1 Myr step does enter in one place: the collision band's `MIN_OROGENIC_STRAIN` (1%) is applied per step and per addition, i.e. a rate threshold of ~3·10⁻¹⁶ s⁻¹ at dt = 1 Myr (see 3a).
- Rigid sub-blocks moving through their plate's frame get a least-squares strain estimate with a small curvature error (non-rim rigid median 5·10⁻¹⁹ at 4 subdivisions, 2·10⁻²¹ at 6): negligible. A few non-rim rigid cells reach 3·10⁻¹⁴ (0.3–0.6% of the ≥ 10⁻¹⁶ area), probably cells showing duplicate samples.
- The floor holds the weak samples together: without it they would be far weaker still
  (s ≈ 0.05 gives 3·10²³).

## 3. What is wrong is the *extent* of weak continental lithosphere

At 6 subdivisions, 15% of the continental crust deforms at ≥ 10⁻¹⁶ s⁻¹ (seed means 1–28%; up to
46% in single snapshots), 23% at 5 and 32% at 4. In 90% of these samples the orogenic term is
below 0.75 (median o ≈ 0.8). The weakening comes mostly from the orogenic weakening, and three
mechanisms keep too much of it alive:

### a) Collision belts are fully weakened over a band whose width is in cells (numerical, resolution)

`apply_additions_inner` (boundaries.rs) spreads crust stacked in a collision over a band of
`collision_band_width` = 500 km, rounded to whole rings (`band_rings`: 4 rings at 6 subdivisions,
2 at 5, 1 at 4). Every continental sample in it that thickens by ≥ 1% (`MIN_OROGENIC_STRAIN`)
gets `mark_orogeny` → o = 1, the full weakening, whatever the strain (if it is thicker than `OROGENIC_THICKNESS` = 35 km afterwards). The 1% is per step and per addition, so it also depends on the step length.
- The band covers the contact cell plus N rings, so its width is ~(N+1)·L: 600, 720 and 960 km
  at 6, 5 and 4 subdivisions.
- Because the 1% threshold is easily met, the whole band ends up fully weak.
- At o = 1 the belt stays at the floor for ~105 Myr of healing (τ = 200 Myr) before s exceeds
  0.28.

Continental area with o ≥ 0.59 (weak from this term alone): **16 / 22 / 32%** at 6 / 5 / 4
subdivisions. This is the main source of the resolution dependence. It is a discretisation
choice: a 1% thickening should not weaken a 500–1000 km band as much as a fresh orogen.

### b) The sheet's own shortening ratchets the orogenic weakening (numerical)

`transport_crust` adds every shortening strain of continental crust to `orogenic`
(`orogenic += −dilatation·dt`), with no rate threshold. Stretching does not take it back (it heats
instead, which is also one-way via `birth.max`). The same code already excludes slow creep from
the *rift* fabric (`RIFT_FABRIC_MIN_RATE` = 10⁻¹⁵ s⁻¹: "slower creep of the sheet, which oscillates
in sign, would otherwise add up to a fabric everywhere over the healing time"). Shortening has no
such threshold.

Creep at 10⁻¹⁶ s⁻¹ is 0.3% per Myr. Over the 200 Myr healing time that is a steady-state o ≈ 0.6,
enough to keep the sample weak (a positive feedback: weak → creeps → orogenic → stays weak). The
measured coherence (|∫dil|/∫|dil|) is 0.6–0.7, so ~15–20% of the gross strain reverses and
cancels as much again; the gross count overstates the net shortening. Note that a 10⁻¹⁵ s⁻¹ rate
threshold (F1) is a rate filter, not a net filter: since only 0.1–0.8% of the surface strains
that fast, it practically switches off sheet-driven orogenic marking, coherent slow shortening
included (10⁻¹⁶ s⁻¹ over 100 Myr is ~30% real thickening, which then weakens only through the
thickness term). A criterion on net (time-averaged) shortening would fit the rationale better.

### c) Thick crust and young thermal age (physical, partly grid-smeared)

- In about half of the deforming continental samples, h ≥ 40 km or the strength age is young
  (rift heating, plume reheating, accreted arcs). These terms are physical (hot, thick
  lithosphere is weak).
- The collision band also smears the thickness over 500 km+ (more at coarse grids).
- The continental strength of 0.5 with the exponent 6 leaves healed continent only 31× above the
  rigid threshold, so any moderate weakening reaches the floor. This is the material law #214
  replaces.

### d) Display: the 10⁻¹⁷ threshold of #222

`activity.rs` counts all strain ≥ `MIN_STRAIN_RATE` = 10⁻¹⁷ s⁻¹ as seismic. The 10⁻¹⁷–10⁻¹⁶ band
adds 4–8% of the surface (mostly rims and the fringes of weak patches). The tinted continental
area in the seismic map: 28 / 43 / 58% of the continental crust at 6 / 5 / 4 subdivisions.

## 4. Why it is strongest at 4 subdivisions

All of it scales with the cell size L:
1. The collision band and its full weakening are ~(N+1)·L wide (a).
2. The rim of rigid samples with a strain estimate is one cell (§1).
3. The thickness spread by stacking and spill rings is in cells.
4. First-order upwind transport mixes `orogenic`, `birth` and thickness by mass (`Mixture`), so
   the weak state diffuses numerically into neighbours at a rate ~u·L.
5. A weak patch must be ≥ 3 neighbours wide to count, and the drag-driven strain grows with the
   patch width (§2).

At 4 subdivisions (~480 km cells) a single collision belt is ~1000 km wide and fully at the
floor. This is the coarse-grid effect of #64. It is accepted, but (a) and the rims make it
larger than it needs to be.

## 5. Interaction with #214

- #214 (branch `agent/issue-214`) as shipped keeps main's `sheet_strength` for the sheet. Its
  "unified sheet" variant was rejected after a plateau runaway in seed 6. So #214 does not change
  these findings yet, except that its new initial belts give 9% deforming area instead of 6%
  (its results.md).
- A strength from elastic thickness / thermal state with strong cratons (#214's direction) is the
  physical answer to §3c. Strong keels would stay rigid, and only genuinely young or thick belts
  would reach the floor.
- Fixes (a) and (b) are independent of #214 and needed either way. With main's binary
  rigid-or-floor behaviour, any recipe that leaves a band fully weak for ~100 Myr will make it
  deform at 10⁻¹⁶–10⁻¹⁵ s⁻¹. #214's unified-sheet runaway is the same feedback (weak → strain →
  weaker) on thick crust. Fixing (a) and (b) first should make a unified strength safer.
