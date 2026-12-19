# Issue #303: tiny plates that spike to extreme speeds under weak drag

Evaluation and proposal, 2026-12-19. Question (Sebastian): is this physical?

Short answer: **no, with one exception.** The extreme speeds come from three defects of the
numerical scheme and one of the model's formulation. None of them is how a small plate behaves
on an Earth-like planet. The exception is small plates driven by a trench (slab pull, trench
suction): they reach 1.0–1.4 m/yr over a 1600 °C mantle, which is what the model's own forces
give, and they never caused an abort.

Contents: [1 Verdict](#1-verdict) · [2 What is physical](#2-what-a-small-plate-does-physically) ·
[3 How the model moves a small plate](#3-how-the-model-moves-a-small-plate) ·
[4 Diagnosis](#4-diagnosis) · [5 Prototypes](#5-prototypes-and-what-they-change) ·
[6 Proposal](#6-proposal) · [7 For #302](#7-notes-for-302-speed-limit-and-abort) ·
[8 Runs and files](#8-runs-files-reproduction)

## 1 Verdict

Setting of all runs here: the configuration in which #300 saw the spikes, a mantle fixed at
1600 °C with the derived drag (`thermal.evolve=0`, `thermal.start_temperature=1600`,
`lithosphere.drag_derived=1`). The basal drag is then 0.046 times today's.

| # | What is fast | Speeds | Physical? | Cause |
| - | --- | --- | --- | --- |
| 1 | Single crust samples of the deforming sheet, in plates of every size | 5–68 m/yr, in 9 % of all steps | No | The sample has no mechanical connection to the plate it lies in. It moves against the basal drag alone. A defect of the discretisation. |
| 2 | Rotation of a plate for one step ("kick"), plates of 5–765 cells | 1–30 m/yr; all three aborts of #300 | No | The torque balance reads the sheet's velocities one step late, through couplings 20–10 000 times stiffer than a small plate's drag. Where it was traced, what it reads is a fast sample of row 1. |
| 3 | Rotation of a plate whose material hardly moves | 1–3 m/yr rotation, 0.1–1 m/yr material | No | Same lag. Rotation and deformation are two parts of one velocity; for plates without a large rigid block nothing ties the rotation to the material. |
| 4 | Remnants of 1–3 cells at a ridge, in their last step | 1.1–2.2 m/yr | No | The torque balance gives every ridge cell the full ridge push of 80 Myr of cooling plate, also on a remnant 100–300 km wide. |
| 5 | Small plates (2–16 cells) at a trench | 1.0–1.4 m/yr | Yes, in the model | Slab pull and trench suction against the hot mantle's low resistance. Earth's fastest plates are of this kind (Tonga, 24 cm/yr). |

Rows 1–3 are numerical, row 4 is a formulation issue, row 5 is physics of the model. The
perimeter/area scaling named in the issue is real but is not what produces the spikes (4.6).

Three small, physical changes remove rows 1–3 in the test runs. Each has a prototype on this
branch, off by default. Row 4 needs a change that also slows all plates over a hot mantle by a
quarter, so it should be its own decision. The lag itself (row 2) is only made harmless, not
removed; removing it means solving rotation and deformation together, a large change.
Section 6 has the options and the decisions.

## 2 What a small plate does physically

**Real microplates spin fast but do not move fast.** The numbers below were checked against
the cited abstracts where a web search could reach them; the rest is quoted from memory and
marked.

| Microplate | Size | Rotation | Speed at its rim |
| --- | --- | --- | --- |
| Easter (Naar & Hey 1991) | ~400 km | ~15°/Myr | ~5 cm/yr |
| Juan Fernández (Larson et al. 1992; Bird et al. 1998) | ~350 km | 90° in 4 Myr; phases of 9, 29 and 7°/Myr | 3–9 cm/yr |
| Manus (Martinez & Taylor 1996) | ~100 km | 51°/Myr, probably the fastest known | ~4.5 cm/yr |
| Galápagos (from memory) | ~120 km | ~6°/Myr | ~1 cm/yr |

They turn like roller bearings between the large plates that bound them (Schouten et al.
1993, from memory; tested for Juan Fernández by Searle et al. 1993 and Bird et al. 1998). The
drive is the shear of the bounding plates on their edges. A finite-element model of the Easter
microplate found that basal drag resists the rotation and carries at most 20 % of the
resisting force (Neves, Searle & Bott 2003). So:

- A block moved by its edges cannot be faster than the relative motion of the plates around
  it. Rim speeds are centimetres per year, at most the spreading rate of the ridge they sit on
  (~15 cm/yr at the East Pacific Rise).
- A block of 100–300 km is controlled by its boundaries, not by the mantle below it. With the
  model's own numbers: basal drag on one cell (1.2 × 10¹⁰ m²) at 10 cm/yr is 4 × 10¹⁶ N today
  and 2 × 10¹⁵ N with the weak drag used here. A fault zone through the lithosphere that
  carries 10–100 MPa over 100 km of boundary carries 10¹⁷–10¹⁸ N.
- Lithosphere is a stress guide. A piece of it, 110 km wide and attached to its plate, cannot
  move at metres per year relative to that plate. Stretching the connection at the sheet's
  lowest viscosity (10²⁷ Pa·s·m) with the force of a ridge (4 × 10¹⁷ N) gives ~0.5 cm/yr.

**The fastest real plates are slab-driven.** The Tonga arc converges with the Pacific plate at
24 cm/yr and its back-arc opens at up to 16 cm/yr (Bevis et al. 1995: "the fastest crustal
motions yet observed"). Plate reconstructions give RMS speeds up to ~20 cm/yr for plates that
are less than half continental and ~10 cm/yr for the others (Zahirovic et al. 2015); India
converged with Eurasia at up to 19 cm/yr. Speed goes with the share of trench in a plate's
boundary (Forsyth & Uyeda 1975, from memory). The physical bound for this class is the speed
at which the slab sinks through the mantle. Over a 1600 °C mantle the model's mantle
resistance is 0.023 times today's, so slab-driven motion of several times today's speeds is
consistent with the model's physics. Whether that resistance is right is the subject of
#297 and #302, not of tiny plates.

**Microplates end by capture.** When subduction below a small plate stalls (a ridge arrives,
the slab breaks off), the plate stops moving on its own and joins a neighbour: the fragments
of the Farallon plate off Baja California joined the Pacific plate (Lonsdale 1991; Nicholson
et al. 1994; Stock & Lee 1994, from memory).

**What this means for the model.** On an Earth-like planet a plate of 1–10 cells (110–350 km)
should (a) move with speeds between those of its neighbours unless a slab pulls it,
(b) not exceed the slab's sinking speed if one does, and (c) stop being a plate once its
subduction has ended. Speeds of 10–30 m/yr are 40–600 times what its neighbours do in these
runs (mean plate speed 5 cm/yr, fastest plate typically 25 cm/yr).

## 3 How the model moves a small plate

Each step does two solves, one after the other (`src/tectonics/mod.rs`, `begin_step`).

1. **Torque balance** (`dynamics.rs`, `update_plate_velocities`). One rotation per plate from
   all forces on it. Forces that depend on the motion of the material at a boundary cell
   (boundary shear, yielding collision contacts, and since #300 the trench resistances) use the
   plate's new rotation plus the **deformation velocity of the previous step** at that cell.
2. **Sheet** (`sheet.rs`, `deform_plates`). The deformation velocity `u` of every crust sample,
   so that the lithosphere moves with `v = ω × r + u`. Stiff samples are grouped into rigid
   blocks, soft ones are free nodes, joined by springs along the edges of the plate's own mesh.
   The same couplings act on `u`, with the coefficients the torque balance just used.

So the two solves alternate once per step. This is one sweep of a block iteration on the
coupled system; the part the torque balance sees of the deformation is one step old ("the
lag"). Numbers that matter (per cell, N·s/m):

| | Coefficient | Relative to an oceanic cell's drag here |
| --- | --- | --- |
| Basal drag, oceanic cell, 1600 °C derived (today: 1.2 × 10²⁵) | 5.7 × 10²³ | 1 |
| Basal drag, continental cell (×4) | 2.3 × 10²⁴ | 4 |
| Boundary shear coupling per entry (not scaled with the derived drag) | 1.1 × 10²⁵ | 19 |
| Trench resistances (slab, bending, megathrust) | 5 × 10²⁴–2 × 10²⁷ | 10–4000 |
| Sheet spring at the lowest viscosity | 2.3 × 10²⁷ | 4000 |
| Yielding contact when locked | up to 10²⁸ | 17 000 |

A plate of n cells has n drags but 3–4 √n boundary cells with one or more couplings each. For
ten cells and fewer the couplings exceed the drag by 20 to 10⁴.

Other facts used below:

- A sample is a free node only if it has at least three neighbours **in its plate's own
  mesh**. Otherwise it becomes a rigid block of its own. With no neighbour it has no spring at
  all; with one or two it has no resistance to shear. Adjacency in the world (the cell next to
  it shows the same plate) does not count.
- The plate's frame takes up the rigid motion of its largest rigid block, so the bulk does not
  move through the plate's mesh. Only a block of at least 410 cells and 20 % of the plate
  qualifies. A plate without one keeps the torque balance's rotation, whatever its material
  does.
- A plate under 123 cells is captured by a neighbour at the end of the step, unless it is the
  subducting side of a boundary segment that still has a slab. A slab decays for up to ~34 Myr
  after its trench has turned into a collision, so remnants of 5–10 cells bounded by
  collisions stay plates for that long.
- The torque balance pushes every ridge cell with the full ridge push (3 × 10¹² N/m). The
  sheet instead takes ridge push from the age gradient of the plate's own sea floor.
- A run stops when a plate's **rotation** gives more than 10 m/yr at its fastest cell (#300).
  Fast samples of the sheet do not stop it.

## 4 Diagnosis

Instruments: a temporary diagnostic module (`diag303.patch`, not for merging) that logs, when
a plate rotates faster than 1 m/yr or a sample deforms faster than 5 m/yr, the plate's
boundaries, each torque of the balance split into its part from the rotations and its lagged
part, the state of its yielding contacts, its fastest sample, and then repeats the two solves
20 times on the frozen state ("sweeps") to see where the alternation goes. A hash comparison
showed that the diagnostics do not change a run.

Two rounds: the base of #300 (545229f; seeds 0, 3, 6, 8, 10, 11, 15 for 300 Myr and seed 9
for 70 Myr), and after the coordinator's base change today's main (f457382, with #300 and
#301; seeds 0–7 for 300 Myr, arm "baseline" of section 5).

| | Steps | Aborts (>10 m/yr) | Steps with rotation >1 m/yr | Fastest deformation: median / 99 % / max (cm/yr) |
| --- | --- | --- | --- | --- |
| Base of #300, 8 seeds | 2053 | 3 (seeds 6, 8, 15 at 249, 280, 296 Myr) | 14 + the 3 aborts | 84 / 1604 / 6798 |
| Main, 8 seeds | 2355 | 0 | 7 | 92 / 1809 / 3966 |

Main does not abort in these eight seeds within 300 Myr, nor in seeds 8 and 15, which were
added because they aborted on the base of #300 (section 8). That base aborted in 3 of 16
seeds, so ten seeds without an abort are within chance (13 %); the three seeds that aborted
then follow other trajectories now. The spikes are there as before.

### 4.1 Fast samples: crust without a connection to its plate

On main, 210 of 2400 steps (9 %) have a sample faster than 5 m/yr. All 220 such samples (one
per plate and step):

- are blocks made only of samples with fewer than three mesh neighbours: 216 single samples,
  4 groups of two or more;
- 203 have **no** neighbour in their plate's mesh, 14 have one, 3 have two;
- 199 are shown at one to three cells and have one to five cells of their own plate next to
  them in the world; 21 are shown at no cell (hidden);
- sit in plates of every size (median 1793 cells, range 7–11 433; 22 of the 220 in plates
  under 123 cells);
- are mostly young sea floor at a plate edge (175 oceanic, median age 11 Myr; boundary kinds
  at their cells: ridge, transform/other, collision).

Their speed is their force divided by their own drag: median force/drag 1480 cm/yr, median
speed 840 cm/yr. The force is ordinary: the ridge push of one cell, the push of a thick belt
next door, or the coupling's reaction to the plate's rotation (3–5 × 10¹⁷ N, up to 4 × 10¹⁸ N).
The 20 sweeps leave them unchanged. They are converged solutions of the discretisation, not a
transient.

So this is a piece of crust that lies in its plate, next to its plate's material, and yet is
connected to it by nothing, because the springs follow the plate's mesh and the cells next to
it show samples that are not its mesh neighbours (probably new crust at a ridge and cells
filled by the resampling; how they arise was not traced). Its speed scales with 1/drag: 20 times faster here than with today's drag, which
is why #300 saw this only under weak drag. Physically (section 2) it would move within
~0.5 cm/yr of its neighbours.

Is this a grid effect to accept under #64? The cause is the grid, but the effect is not
confined to it: these samples are what kicks whole plates (4.2).

### 4.2 Fast rotations: the lag turns a sample's speed into a plate's kick

All plates that rotated faster than 1 m/yr, by what drove them. "Lag" means that the response
of the plate to the lagged terms alone equals its rotation, while its driving forces give the
speed in the last column.

Base of #300 (17 plates):

| Seed, time (Myr) | Cells (continental) | Trench / collision / ridge / other cells | Rotation (cm/yr) | Material (cm/yr) | Driver; old deformation at its contacts (cm/yr) | Drive alone gives (cm/yr) |
| --- | --- | --- | --- | --- | --- | --- |
| 0, 284 | 211 (72) | 13/45/45/26 | 234 | 32 | lag; 950 | 6 |
| 3, 278 | 39 (15) | 3/10/2/14 | 124 | 63 | lag; 1606 | 3 |
| 3, 279 | 16 (10) | 2/9/3/0 | 237 | 851 | lag; 835 | 1 |
| 3, 293 | 6 (5) | 0/8/1/0 | 505 | 104 | lag; 1323 | 9 |
| 6, 249 | 10 (8) | 0/12/0/2 | **1409, abort** | 395 | lag; 4100 | 0 |
| 8, 123 | 9 (6) | 1/7/2/1 | 304 | 282 | lag; 752 | 12 |
| 8, 280 | 5 (1) | 1/4/0/0 | **3072, abort** | 3049 | lag; 3780 | 0 |
| 9, 65 | 765 (759) | 1/213/0/4 | 150 | 17 | lag; 352 | 1 |
| 10, 224 | 34 (20) | 0/7/8/14 | 228 | 86 | lag; 799 | 12 |
| 11, 188 | 15 (6) | 1/7/2/8 | 198 | 62 | lag; 658 | 14 |
| 11, 218 | 14 (14) | 0/15/0/0 | 194 | 48 | lag; 423 | 0 |
| 15, 295 | 77 (72) | 1/35/0/8 | 111 | 47 | lag; 158 | 2 |
| 15, 296 | 9 (7) | 0/7/0/4 | **1025, abort** | 353 | lag; 2332 | 11 |
| 6, 39 | 1 (0) | ridge | 215 | 215 | ridge push | 216 |
| 6, 128 | 1 (0) | ridge | 166 | 166 | ridge push | 165 |
| 15, 244 | 3 (0) | ridge | 114 | 114 | ridge push | 115 |
| 8, 52 | 16 (0) | 2/0/7/11 | 103 | 103 | trench suction | 103 |

Main, baseline (11 plates; seeds 8 and 15 from the two extra runs):

| Seed, time (Myr) | Cells (continental) | Trench / collision / ridge / other cells | Rotation (cm/yr) | Material (cm/yr) | Driver; old deformation at its contacts (cm/yr) | Drive alone gives (cm/yr) |
| --- | --- | --- | --- | --- | --- | --- |
| 0, 88 | 6 (2) | 0/4/1/1 | 170 | 66 | lag; 259 | 12 |
| 3, 273 | 188 (156) | 3/51/5/26 | 319 | 31 | lag; 594 | 2 |
| 4, 232 | 27 (27) | 0/15/0/6 | 115 | 38 | lag; 623 | 0 |
| 6, 93 | 5 (5) | 0/4/0/4 | 351 | 351 | lag; 362 | 1 |
| 8, 173 | 46 (33) | 0/30/6/6 | 146 | 66 | lag; 763 | 10 |
| 15, 119 | 18 (4) | 2/5/5/4 | 105 | 54 | lag; 137 | 2 |
| 1, 220 | 2 (0) | ridge | 128 | 128 | ridge push | 128 |
| 3, 225 | 1 (0) | ridge | 106 | 106 | ridge push | 100 |
| 15, 35 | 1 (0) | ridge | 154 | 154 | ridge push | 156 |
| 15, 273 | 1 (0) | ridge | 175 | 175 | ridge push | 172 |
| 7, 222 | 6 (0) | 0/0/4/5 | 140 | 140 | trench suction and ridge push | 136 |

So 19 of 28 are kicks by the lag, including every abort. The chain, read off the logs:

1. In the step before, the material at one of the plate's boundary cells (its own sample or
   the neighbour's) has a deformation velocity of 1.4–41 m/yr. On main, where the samples
   were traced, it is an unconnected sample of 4.1 in four of the six kicks (in one of them
   the plate's only sample). In the other two (seed 0 at 88 Myr, seed 15 at 119 Myr) it is
   the plate's own rigid block of 6 and 12 samples, out of balance since the steps before.
   Every sample faster than 5 m/yr is of the kind of 4.1, so the larger kicks, those of the
   aborts among them, cannot have another source.
2. The torque balance of the next step takes that velocity as the motion of the material at
   the contact and multiplies it by the coupling there: the slab resistance of a trench cell
   (seed 8 at 280 Myr: a cell had just become a trench cell; seed 3 at 273 Myr on main), the
   megathrust, a yielding contact, the boundary shear (seed 6 at 249 Myr).
3. The plate's drag is far too small to matter, so the balance answers with a rotation that
   cancels the torque: about minus the sample's speed, for the whole plate.
4. The sheet then solves the deformation anew. If the plate still deforms, it cancels most of
   the rotation again (row 3 of the verdict, 4.3). If it has become rigid or has too few
   samples, the rotation stays: the material really moves at 3–30 m/yr for a step.

The driving forces have nothing to do with it: against the plate's couplings they give
0–14 cm/yr in all 19 cases.

What the sweeps on the frozen state show:

- A kick from a velocity that the sheet does not reproduce is gone after one sweep (main,
  seed 6 at 93 Myr: 351 → 25 → 6 cm/yr).
- Where rotation and deformation cancel, the alternation converges slowly, by 1–7 % per sweep
  (seed 9: 150 → 67 cm/yr in 20 sweeps). A toy model (hexagonal cells, linear couplings,
  `scripts/lag_toy.py`) gives the same: the alternation always converges, but its slowest
  mode decays by a factor of coupling/(coupling + drag) per sweep, 0.98–0.999 for 2–9 cells.
  With one sweep per step, a small plate under weak drag remembers a disturbance for tens to
  hundreds of steps.
- In 5 of the 19 lag cases the alternation does not go to the torque balance's solution at
  all. Base of #300: seed 8 at 123 Myr grows by 14.5 % per sweep (to 730 m/yr after 20) and
  seed 3 at 279 Myr grows by about 3 m/yr per sweep. Main: seed 15 at 119 Myr grows by 43 %
  per sweep (to 470 m/yr), seed 8 at 173 Myr drifts from 146 to 300 cm/yr, and seed 0 at
  88 Myr settles at 232 cm/yr rotation and 137 cm/yr material for a plate whose drive gives
  10 cm/yr. A sixth case, a plate of four samples flagged for its deformation (base of #300,
  seed 3 at 292 Myr), jumps erratically between 4 and 27 m/yr. In the runs themselves none of
  these grew: the next step starts from another state.
- The sheet's solver tolerance is not the reason: with the tolerance tightened from 10⁻³ to
  10⁻⁸ the sweeps are the same (`scripts/series.py`). Attaching the unconnected samples
  during the sweeps does not change them either. The linear toy model never diverges, with
  the code's conventions or with consistent ones, and its fixed point stays within 1.1 times
  the neighbours' speed (`scripts/lag_toy2.py`). What is left are the plastic terms, which
  the two solves treat differently. The torque balance iterates the yielding contacts and
  the megathrust as forces capped at a strength; the sheet takes the coefficients the balance
  ended with as linear springs. In three of the cases the sheet's contact forces reach 2–30
  times the strength, and contacts that can only push pull with 3–105 times their strength.
  In seed 15 at 119 Myr no yielding contact is out of range; the stiff terms there are the
  resistances of two trench cells (bending 2.4 × 10²⁷ N·s/m each, with the megathrust's capped
  share). The cause was not pinned down. That case is the one to start from: main, seed 15,
  119 Myr, with the diagnostic patch.

This is not an instability of time stepping. The model has no inertia; every step solves a
force balance. There is no step size below which the kicks vanish, because each step does one
sweep whatever its length. It is an iteration that is stopped after one sweep, on a system
whose slowest mode needs hundreds.

### 4.3 Rotation without motion: plates without a rigid core

The larger plates of the issue (77–765 cells, rotation 1–5 m/yr, material 9–100 cm/yr) are
the same kick (4.2, step 4, first case). They are weak plates, mostly continental, bounded by
many collision cells, without a rigid block of 410 cells. Their frame therefore stays with
the torque balance's rotation, and the sheet moves the material back through the plate's own
mesh. In main's seed 3 at 273 Myr one unconnected sample at a trench cell (594 cm/yr) kicked a
plate of 188 cells to 319 cm/yr; its material moved at 31 cm/yr.

The material's velocity is nearly right, so this looks harmless. It is not quite:

- The crust is carried through the plate's mesh at the difference of the two velocities, by
  first-order upwind transport, which smears crustal thickness and ages. In that step the
  difference was 3 m/yr, more than the plate's width in one step. How much it smears was not
  measured here.
- The step is cut into many more pieces: 54 substeps with 23 transport cycles in that step,
  against the usual 3–5 and 1. Over all steps the 99th percentile of the transport cycles is
  18 on main and 3 with the prototypes of section 5.
- The speed limit of #300/#302 looks at this rotation, not at what the material does.

It is not only the spikes. For the fastest plate of each step, the rotation is more than
twice the material's speed in 6 % of the steps (typically 390 cells at 19 cm/yr rotation and
4.5 cm/yr material).

### 4.4 Ridge push on remnants of one to three cells

Five plates in the arms on main and three on the base of #300: a remnant of 1–3 cells with a
ridge cell,
in its last step before it is captured, at 1.1–2.2 m/yr. The sweeps leave the speed unchanged:
it is the torque balance's solution. The full ridge push of one ridge cell (3.9 × 10¹⁷ N)
acts on a plate with a drag of 0.6–1.7 × 10²⁴ N·s/m; alone that would be 21 m/yr, the boundary
shear brings it down to 1–2 m/yr.

Ridge push is not a force at the ridge. It is the integrated effect of the plate cooling and
subsiding over its whole width, proportional to the age of the lithosphere at the far end
(3 × 10¹² N/m for 80 Myr). A remnant 110–330 km wide of young sea floor carries 1–3 % of
that. The sheet already computes ridge push this way; the torque balance does not.

### 4.5 Small plates at a trench: physical in the model

Base of #300, seed 8 at 52 Myr: 16 oceanic cells, 103 → 122 cm/yr. Main: 6 cells at 140 cm/yr
(suction and ridge push), 2 cells at 126 cm/yr (suction). The sweeps leave them unchanged, the
drive explains the speed. Trench suction has its own resistance in the model, a share of the
slab's mantle resistance, which over a 1600 °C mantle is 0.023 times today's; so the model's
bound for this motion is several m/yr, and these plates stay well below it. This is the
model's analogue of the Tonga arc. One can ask whether a plate of two cells should feel the
whole suction of its trench cells; that is the grid's resolution (#64).

### 4.6 The questions of the brief, one by one

- **Are real fast microplates a precedent?** No. They spin at 6–51°/Myr but their rims move at
  1–9 cm/yr, bounded by their neighbours. A 9-cell plate at 10 m/yr turns at ~3000°/Myr, 60
  times Manus, and moves 40–200 times faster than its neighbours.
- **Force scales with perimeter, drag with area?** True in the model, but it is not the cause.
  Force over drag is 10⁴–2 × 10⁵ cm/yr for these remnants, yet their couplings, not their
  drag, balance their driving forces: the drive gives 0–14 cm/yr in every lag case. A small
  plate in the model is already held by its edges, as in nature. The scaling matters only for
  ridge push (4.4), where the force is wrong rather than the scaling.
- **Lagged coupling with locked contacts stiffer than the sheet?** Yes, this is the mechanism
  of every abort (4.2). The stiffness ratio is what makes the slow mode nearly neutral.
- **Explicit versus implicit, a CFL-like limit?** No. See the end of 4.2.
- **Do the 77–765-cell plates share the cause?** Yes, the same kick; the sheet cancels it
  because they still deform (4.3).

## 5 Prototypes and what they change

Four switches, all off by default, on this branch (commits f68a009 and ad625d3). With all of
them off a 100 Myr default run has the state hash of main (see section 8), and
fmt, clippy and the tests pass. They are prototypes: no tests of their own yet, and checked
only in the weak-drag configuration.

| Switch | What it does | Lines |
| --- | --- | --- |
| `sheet.attach_slivers` | Samples that cannot resolve deformation (fewer than three mesh neighbours) and are not part of a larger rigid block take the motion of the material next to them: a soft neighbour in the mesh, else the sample shown at a neighbouring cell of the plate, else the plate's frame. Their force and drag act there. | ~160 |
| `sheet.mean_frame` | The frame of a plate without a large rigid block follows the mean rigid motion of its material (drag-weighted fit). The material's velocity is unchanged; the plate's rotation becomes what its material does. | ~25 |
| `events.capture_stalled` | A tiny plate is exempt from capture only while it has a trench cell now, not while an old slab decays below a boundary that has become a collision. | ~15 |
| `ridge_push_distributed` | The torque balance takes ridge push as the sheet does, from the age gradient of the plate's own sea floor, instead of the full line force at every ridge cell. | ~60 |

Arms on main, seeds 0–7, 300 Myr each, 1600 °C with derived drag (2355 steps per arm):

| Arm | Samples >5 m/yr (plate-steps) | Fastest deformation: median / 99 % / max (cm/yr) | Fastest rotation: median / 99 % / max (cm/yr) | Steps >0.5 / >1 / >3 m/yr | Substeps mean (max) |
| --- | --- | --- | --- | --- | --- |
| Baseline (main) | 220 | 92 / 1809 / 3966 | 24.7 / 74 / 351 | 153 / 7 / 2 | 5.1 (59) |
| `attach_slivers` | 0 | 13 / 57 / 435 | 24.4 / 66 / 174 | 124 / 3 / 0 | 5.0 (29) |
| + `mean_frame` + `capture_stalled` ("package") | 0 | 13 / 60 / 461 | 21.3 / 58 / 149 | 61 / 1 / 0 | 4.4 (25) |
| + `ridge_push_distributed` | 0 | 10 / 36 / 153 | 13.7 / 44 / 70 | 10 / 0 / 0 | 3.1 (12) |

Plates above 1 m/yr by cause:

| Arm | Lag kicks | Ridge-push remnants | Trench-driven |
| --- | --- | --- | --- |
| Baseline | 4 (6, 188, 27, 5 cells) | 2 | 1 |
| `attach_slivers` | 0 | 2 (1 cell each: 127, 174 cm/yr) | 1 (2 cells, 126 cm/yr) |
| Package | 0 | 1 (2 cells, 149 cm/yr) | 0 |
| + `ridge_push_distributed` | 0 | 0 | 0 |

The planet (means of the eight seeds; speed over 100–300 Myr, the rest at 300 Myr unless noted):

| Arm | Mean plate speed (cm/yr) | Plates | Tiny plates captured | Land (%) at 300 Myr / mean of 100–300 Myr | Mean ocean age (Myr) | Continental (%) |
| --- | --- | --- | --- | --- | --- | --- |
| Baseline | 5.0 | 30 | 60 | 24.5 / 20.8 | 51 | 31.9 |
| `attach_slivers` | 4.8 | 31 | 50 | 23.6 / 19.9 | 51 | 31.7 |
| Package | 4.7 | 32 | 189 | 20.8 / 19.6 | 49 | 32.2 |
| + `ridge_push_distributed` | 3.7 | 32 | 168 | 21.3 / 18.7 | 64 | 32.6 |

Reading:

- `attach_slivers` removes the fast samples completely and with them every lag kick of these
  runs. Speed, land and ocean age stay within the scatter of eight seeds (paired differences
  to the baseline: speed −0.26 cm/yr, 1.3 standard errors; land −0.9 points, 0.7–1.0). Run
  time is unchanged (741 s against 799 s per seed on the GitHub runners; the baseline's
  diagnostics cost a little).
- The package halves the steps above 50 cm/yr again. Part of that is bookkeeping (the rotation
  of weak plates is now their material's), part is the 130 additional captures of stalled
  remnants. Land at 300 Myr is 3.7 points below the baseline (2.2 standard errors of the
  paired difference); over 100–300 Myr it is 1.2 points below (1.3). Speed −0.29 cm/yr (1.9).
  Borderline with eight seeds: the usual 16 are needed before this is believed either way.
- `ridge_push_distributed` removes the last class, but it changes the planet: plates are a
  quarter slower (−1.3 cm/yr, 7 standard errors) and the sea floor 13 Myr older, because
  young sea floor now pushes with its age and not with the full 80 Myr. That is the
  physically consistent form, and it moves the calibration of plate speeds.

**Seeds 8 and 15**, which aborted on the base of #300, were run on main with and without the
package as a direct check. Without it they run through too (fastest rotation 146 and
175 cm/yr; two lag kicks, two ridge-push remnants, 41 samples above 5 m/yr, all unconnected).
With it the fastest rotation is 77 and 70 cm/yr and the fastest sample 1.4 m/yr.

**Limits of this evidence.** Main did not abort in any of the ten seeds, so "the package
prevents the aborts" is inferred from the mechanism (it removes what the kicks read), not
counted: lag kicks above 1 m/yr went from 6 in ten seeds to 0, samples above 5 m/yr from 261
to 0. The lag itself is still there with the package. In the frozen-state sweeps, attaching
the unconnected samples removes the fast samples but not the alternation of a plate that is
already in a kick (seed 0 at 88 Myr settles at 232 cm/yr either way). A state that excites it
without an unconnected sample would still kick; two of the six kicks on main were of that
kind, at 105 and 170 cm/yr.

## 6 Proposal

Rules followed: no artificial slowing, physics over tuning. None of the options below damps,
clamps or caps a speed.

**A. Connect every sample to its plate** (`sheet.attach_slivers`). Physical basis: lithosphere
transmits stress; a piece that lies in its plate moves with it (section 2). Removes row 1 and,
in these runs, row 2. Cost: small; the prototype needs tests, a default-setting check on 16
seeds and review. Risk: low to medium, trajectories change, statistics did not.

**B. A plate's rotation is the mean motion of its material** (`sheet.mean_frame`). Physical
basis: none needed, it is bookkeeping; the material's velocity is the same. Removes row 3 and
its side effects (transport through the mesh, substeps), and makes #302's check look at real
motion. Cost: small. Risk: low.

**C. A remnant ends when its subduction ends** (`events.capture_stalled`). Physical basis:
capture of microplates when subduction stalls, which is what the capture rule's comment
already says it does. Removes the remnants of 5–10 cells bounded only by collisions, the
population in which all three aborts happened. Cost: small. Risk: low; 130 more captures per
8 seeds × 300 Myr.

**D. Ridge push from the plate's own cooling in the torque balance**
(`ridge_push_distributed`). Physical basis: 4.4. Removes row 4 and one inconsistency between
torque balance and sheet. Cost: small to code, but it lowers plate speeds over young, hot
oceans by a quarter and so touches the speed calibration of #208/#297. It needs its own
evaluation at default settings. Not needed against aborts: the remnants stay below 2.2 m/yr
for one step and are gone.

**E. Solve rotation and deformation together.** One system for the velocity of all material:
the sheet's solve with the plates' rigid motions as a coarse space (which is the torque
balance's matrix), and the contacts treated the same way in both (pushing only, capped at
their strength). This removes the lag, the kicks and the alternation that does not converge;
B becomes part of it. Cost: large, the core of `dynamics.rs` and `sheet.rs` (5700 lines);
every trajectory changes; probably several solves per step for the plastic contacts. Risk:
high. It should start with a research and planning agent, like the other
`complexity: high` issues.

**F. Accept as physical.** Only row 5, the trench-driven small plates.

**Recommendation.** A, B and C together in one PR, on by default after the 16-seed check at
default settings and at weak drag. D as a separate issue if the −25 % in plate speed is
wanted. E as a planned issue, to be started if kicks still occur with A–C in place; #302's
abort will show that.

**Question 3 of the issue: what should happen to runs at weak drag that reach it?** They
should stop with #302's error, as now. A plate that has moved at 10 m/yr for a step has
overridden or torn its neighbourhood by 10 000 km of relative motion; nothing after that step
is worth keeping. With A–C none of the ten test runs came near the limit (fastest rotation
1.5 m/yr).

**Decisions for Sebastian**

1. A + B + C as one PR, default on after validation: yes or no?
2. D: open an issue for ridge push from the plate's own age structure, knowing that it slows
   plates over hot, young oceans by about a quarter?
3. E: plan the coupled solve now, or only if kicks survive A–C?

## 7 Notes for #302 (speed limit and abort)

- Check the material's speed, or adopt B. The rotation of a weak plate can be several times
  its material's speed (4.3), and a fast unconnected sample does not show in the rotation at
  all.
- A speed threshold cannot separate the two kinds at 1600 °C: trench-driven small plates reach
  1.0–1.4 m/yr legitimately, ridge-push remnants 1.1–2.2 m/yr wrongly. The kicks that ruin a
  run are above 3 m/yr.
- With A–C the fastest rotation in ten seeds × 300 Myr was 149 cm/yr and the 99th percentile
  of the fastest plate per step 58–62 cm/yr; with D also (eight seeds), 70 and 44 cm/yr.
- A limit that scales with the slab's sinking speed needs both resistances. On main at
  1600 °C the log gives mantle ×0.023 but bending ×3.45 of today's.
- The boundary shear coupling is built from today's basal drag and is not scaled with the
  derived drag (`0.5 · basal_drag · 200 km · length`): over a 1600 °C mantle it is 19 times
  an oceanic cell's drag, today 0.9 times. This may be intended (a fault zone is not the
  asthenosphere), but it is not stated. An observation for the work on #297.

## 8 Runs, files, reproduction

Seed runs used: 8 on the base of #300 (7 × 300 Myr, 1 × 70 Myr), 32 on main (4 arms × seeds
0–7 × 300 Myr), 4 on main for seeds 8 and 15 (baseline and package), 44 in total, plus local
checks of 30–100 Myr. Always 6 subdivisions.

Common arguments: `--duration 300 --snapshot-interval 10 --set thermal.evolve=0
--set thermal.start_temperature=1600 --set lithosphere.drag_derived=1`, with
`RUST_LOG=info,world_simulator::tectonics=debug WS_DIAG303=100 WS_DIAG303_DEF=500
WS_DIAG303_SWEEPS=20` (baseline also `WS_DIAG303_TIGHT=1e-8 WS_DIAG303_ATTACH=1`). The base
round also had `--set sheet.implicit_resistances=1`, the default since #300.

Files in this folder:

- `diag303.patch`: the diagnostic module, to apply on top of this branch (`git apply`).
  Temporary, not for merging.
- `scripts/arms.py` (table of section 5), `scripts/triggers.py` (tables of 4.2),
  `scripts/samples.py` (4.1), `scripts/series.py` (sweeps with the tolerance and the
  attachment varied), `scripts/diag.py` (one trigger in full), `scripts/fastest.py`,
  `scripts/stepstats.py`.
- `scripts/lag_toy.py`, `scripts/lag_toy2.py`: the toy model of the alternation.

Checks:

- Seeds 8 and 15 on main, 300 Myr, baseline and package (`m-base-815`, `m-pack-815`): all
  four finish; numbers in section 5.
- With all four switches off, seed 0 at default settings has the same state hashes as main's
  shared baseline (`~/baselines/runs/f457382-main-8x1000`): d9b790536cfca0af at 0 Myr and
  cd098c62acf72817 at 100 Myr. The binary was the one with the prototypes and the
  diagnostics, so neither changes a run while switched off.
- CI commands on the two prototype commits: `cargo fmt --check`, `cargo clippy --all-targets
  --all-features` and `cargo test --all-features` with `CARGO_BUILD_WARNINGS=deny`: clean,
  757 tests pass.

References checked today against abstracts or summaries: Bevis et al. 1995 (Nature 374);
Martinez & Taylor 1996 (Mar. Geophys. Res. 18); Larson et al. 1992 (Nature 356); Bird et al.
1998 (JGR 103); Searle et al. 1993 (J. Geol. Soc. 150); Neves, Searle & Bott 2003; Zahirovic
et al. 2015 (EPSL 418); Naar & Hey 1991 (JGR 96). Quoted from memory: Schouten, Klitgord &
Gallo 1993 (JGR 98); Forsyth & Uyeda 1975; Lonsdale 1991; Nicholson et al. 1994; Stock & Lee
1994; the Galápagos microplate's rate.
