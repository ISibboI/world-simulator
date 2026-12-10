# #208 step 2 (+ #271) results: the plates respond to the mantle temperature

Plan: [plan.md](plan.md) (the section "Changes after the review" is what was implemented);
review: [review-plan.md](review-plan.md). Analysis script: [analyse.py](analyse.py).
Independent evaluation: [evaluation.md](evaluation.md).

**Answer to the main question.** No. Coupling the plates to the mantle temperature makes the
sea floor lose *more* heat, not less, and the mantle cools faster. In the default coupling the
mantle goes 1550 → 1424 °C in 1000 Myr (base: 1513 °C). The plates are 1.7× faster (7.0 against
4.0 cm/yr), the mean sea-floor age halves (32 against 61 Myr), and the oceanic heat loss rises
from 45 to 60 TW. The model goes the **classical** way: at a fixed mantle temperature, the loss
scales as `Q ∝ ΔT^3.3` (β ≈ 2.3). The **asthenosphere's viscosity** dominates: 11× less
viscous at 1550 °C, mostly through the **basal drag** of the plates. Korenaga's mechanisms
(thick buoyant crust and residue, the stiff dehydrated lid in bending, eclogite) are in and
act in his direction, but they are weak against it in this model: alone they leave the plates
and the loss unchanged within seed noise (β ≈ −0.2, as without coupling). Without the
drag's viscosity (the asthenosphere's softening acting only on the sinking slab) the model
stays at base: the plates' speed is then set by the lithosphere, and the mantle cools as in
phase 3 (1550 → 1511 °C). Neither variant warms the mantle: #272's excess at today's mantle
temperature is not touched by step 2.

**Decision for Sebastian:** whether the basal drag follows the asthenosphere's viscosity
(default now, classical: fast plates, a mantle ~1424 °C at 3.0 Ga, below the petrological
1500–1600 °C) or not (`drag_viscosity=0`, Korenaga-leaning: the dry residue under the plates
offsets the softening; plates and loss as in phase 3).

## Runs

All through `runs` on GitHub runners, barren default start (epoch 0, 1.25× ocean,
`START_CARBON` 1.884e21 mol).

| label | code | args | seeds × Myr |
|---|---|---|---|
| base | main 30b2763 | — | 8 × 1000 |
| **step2** (all on) | 6a951db | — | 8 × 1000 |
| visc (viscosity only) | 6a951db | `lithosphere.column=0 lid=0 arc_melt=0` | 8 × 1000 |
| column (all but viscosity) | 6a951db | `lithosphere.viscosity=0` | 8 × 1000 |
| nolid (all but the lid) | 6a951db | `lithosphere.lid=0` | 8 × 1000 |
| nodrag (basal drag without viscosity) | 81dacd0 | `lithosphere.drag_viscosity=0` | 8 × 1000 |
| sweep-{step2, visc, column, off}-T | b584a4f | `thermal.evolve=0 thermal.start_temperature=T` (+ switches; off = all four off) | 4 × 300, T = 1350/1450/1550/1650 |
| sweep-bend1-1550, sweep-share{0.8,0.95}-{1450,1550} | b584a4f, 8e07c91 | `bending_exponent=1`, `bending_share=…` | 4 × 300 |

Common args `--duration … --snapshot-interval 50 --cell-dump`. All 136 seeds exited 0. The
simulation code of 6a951db, 8e07c91 and 81dacd0 is b584a4f's with test-only changes and two
added sensitivity parameters at their defaults (same default dynamics).

**Statistics.** Per-seed means over 200–1000 Myr (sweeps: 100–300 Myr). Comparisons are paired
(seed n against seed n: the same generated planet), with the exact sign-flip permutation test
of the mean difference (two-sided, 2⁸ = 256 permutations; the smallest possible p is 0.0078).
Primary metrics, declared in the plan: T_p at 1000 Myr, the oceanic loss normalised to the
reference temperature, the mean sea-floor age, the plate speed; Holm over these four. All
other p-values are exploratory. The seeds are the replicates; no seeds were added after a
look. The sweeps have 4 seeds (smallest p 0.125); they are read as point estimates of
`Q(T_p)`, with the seed range.

**Plumbing.** `thermal.start_temperature=1350 thermal.evolve=0 thermal.crust_heat_decay=0
lithosphere.column=0` reproduces main's state hashes (seed 0, t = 0, 10, 20 Myr). At today's
mantle with everything on (sweep 1350 °C, step2 against off, 4 seeds × 300 Myr) the per-sample
slab column changes nothing measurable: speed 4.01 vs 3.79 cm/yr, sea-floor age 56.3 vs 55.9
Myr, loss 41.5 vs 41.6 TW, all p ≥ 0.75 (review S8).

## Heat loss against the mantle temperature (fixed-mantle sweep)

Oceanic loss (TW), mean sea-floor age (Myr), plate speed (cm/yr), 4 seeds × 100–300 Myr:

| T_p (°C) | step2 | visc | column | off |
|---|---|---|---|---|
| 1350 | 41.5 / 56 / 4.0 | 41.6 / 56 / 3.8 | = step2 | = visc |
| 1450 | 53.4 / 38 / 6.2 | 53.7 / 39 / 6.2 | 44.3 / 55 / 3.7 | 44.6 / 56 / 4.2 |
| 1550 | 63.7 / 32 / 7.7 | 65.1 / 30 / 10.0 | 45.2 / 53 / 3.7 | 45.3 / 59 / 4.0 |
| 1650 | 81.8 / 30 / 10.3 | 85.7 / 21 / 14.8 | 49.2 / 52 / 3.3 | 49.0 / 59 / 3.8 |
| fit `Q ∝ ΔT^(1+β)` | **β = 2.3** | β = 2.5 | β = −0.2 | β = −0.2 |

(At 1350 °C every factor is 1, so column = step2 and off = visc there.)

- **The viscosity decides.** With it (step2, visc) the loss rises steeply with T_p; without it
  (column, off) it stays flat. The classical boundary-layer scaling (β ≈ 0.3 with an Arrhenius
  viscosity) would give ×2.7 at 1550 °C; the model gives ×1.5: in between, because the plates
  are also held by resistances that do not follow the mantle (boundary coupling, collisions,
  bending, initiation).
- **Korenaga's mechanisms act, but weakly.** At 1550 °C, step2 against visc: 7.7 against 10.0
  cm/yr, the loss 2% lower; column against off: 3.7 against 4.0 cm/yr, the loss the same
  (younger sea floor from more plates: 28 against 24). The slab's column makes 15–19% of the
  trench cells buoyant (off: 3%), the lid makes young slabs resist 2.7× more in bending, but
  the old slabs, which do the pulling, pull as before (§ "The slab's column" below).
- "off" is phase 3 at a fixed mantle; its slight β < 0 comes from the hot thick crust's effect
  on the sea-floor ages (phase 3's caveat), not from any coupling.

**Sensitivity of the dominant term** (step2 at 1550 °C, 4 seeds): with a bending exponent of 1
instead of 3 the loss is 67.9 TW (63.7); with the bending as 80% or 95% of the slab resistance
(instead of 40%) the loss is 55.5 / 57.6 TW and the speed 6.5 / 5.9 cm/yr (at 1450 °C: 50.5 /
51.8 TW against 53.4). So even a slab resistance almost all in the stiff lid leaves the loss
~35% above that of today's mantle at 1550 °C: what remains is the **basal drag**, which follows
the asthenosphere's viscosity in full. The run without it (nodrag) is below.

## The evolving runs (8 seeds × 1000 Myr)

| per-seed means, 200–1000 Myr | base | **step2** | visc | column | nolid |
|---|---|---|---|---|---|
| T_p at 1000 Myr (°C) | 1513 | **1424** (1412–1434), Δ −89, Holm p 0.03 | 1429 | 1517 (n.s.) | 1425 |
| T_p at 0 / 100 / 200 / 500 Myr | 1550 / 1552 / 1551 / 1541 | 1550 / 1544 / 1535 / 1496 | 1550 / 1541 / 1532 / 1496 | 1550 / 1553 / 1552 / 1543 | 1550 / 1541 / 1530 / 1489 |
| oceanic loss (TW) | 45.0 | **59.6**, Δ +14.6 | 58.3 | 44.1 | 58.3 |
| … at 1350 °C equivalent (TW) | 39.5 | **54.3**, Δ +14.8, Holm p 0.03 | 53.1 | 38.7 (n.s.) | 53.3 |
| surface heat flow (mW/m²) | 137 | 163 | 161 | 136 | 165 |
| mean sea-floor age (Myr) | 61.3 | **32.1**, Δ −29, Holm p 0.03 | 34.4 | 61.3 (n.s.) | 32.6 |
| plate speed (cm/yr) | 4.03 | **6.97**, Δ +2.9, Holm p 0.03 | 8.10 | 3.78 (n.s.) | 7.90 |
| plates | 22.3 | 26.2 (p 0.05) | 19.6 | 24.4 | 22.6 |
| trench cells buoyant (%) | – | 13.3 | 3.7 | 12.8 | 10.6 |
| mean slab buoyancy (full reference slab = 1) | – | 0.37 | 0.42 | 0.50 | 0.38 |
| lower-plate cells resisting (%), absolute rule (%) | – | 26 / 68 | 29 / 29 | 25 / 91 | 34 / 69 |
| oceanic crust (km) | 21.5 | 17.8 | 17.7 | 21.6 | 17.4 |
| new sea floor / arcs (Gt/yr) | 361 / 8.0 | 534 / 19.9 | 527 / 14.1 | 326 / 11.2 | 549 / 20.4 |
| eclogite foundering (Gt/yr) | 3.6 | 20.9 | 11.2 | 7.3 | 18.4 |
| continental crust (% of the surface) | 34.2 | 30.5 (Δ −3.7, p 0.008) | 32.1 | 33.4 | 34.0 |
| land (%) | 17.6 | 19.2 (n.s.) | 18.3 | 19.1 | 21.5 |
| T (°C) / pCO₂ (bar) | 23.9 / 1.24 | 22.6 / 1.20 | 22.9 / 1.23 | 23.3 / 1.13 | 22.1 / 1.26 |
| carbon closure (max), runtime (s) | 8e-14, 1210 | 1.4e-13, 1690 | 1.3e-13, 1345 | 6e-14, 1341 | 1.5e-13, 1503 |

All four primary metrics of step2 differ from base with p = 0.0078 each (Holm 0.031); every
seed moves the same way. column is within seed noise of base on all four (Holm ≥ 0.84).

- **T_p course.** step2 cools from the start, slowly at first (−6 K in 100 Myr) and faster as
  the radiogenic heat decays: 1535 °C at 200 Myr, 1496 at 500, 1424 at 1000 Myr (3.0 Ga). The
  0-D prediction from the sweep's `Q(T_p)` (`C dT/dt = H(t) + Q_core − Q(T_p)`), made before
  these runs, gave 1528 / 1491 / 1429 °C; for base 1549 / 1540 / 1506 (observed 1551 / 1541 /
  1513). The mantle's time constant is ~1.4 Gyr (`C / (dQ/dT)`), so it does not reach the
  balance `Q = H` within 1000 Myr; it follows H's decay with a lag.
- **Plausibility.** 1424 °C at 3.0 Ga is ~100–150 K below Herzberg et al. (2010)'s 1500–1600
  °C for Archean non-arc basalts and below Korenaga (2013)'s range. With the coupling, the
  model's reference excess (#272: 37–42 TW at 1350 °C instead of ~32) is compounded by a strong
  positive dependence of the loss on T_p.
- **Why faster plates.** Less viscous asthenosphere: the basal drag and the mantle's part of the
  slab resistance fall 11× at 1550 °C; slab pull grows with `α ΔT` (×1.15). The plates speed up
  until other resistances (boundary coupling, bending) hold them. Faster plates: younger sea
  floor (32 Myr), thinner crust on average (17.8 km: more of it made at the lower T_p) and much
  more crust processed (534 Gt/yr of new sea floor, 20 Gt/yr of arcs with the wetter-wedge
  factor ×1.4–1.6, 21 Gt/yr of eclogite foundering from the stacked and arc-thickened crust).
- **The lid and the column** slow the plates only slightly (step2 against visc: −1.1 cm/yr,
  nolid against step2: +0.9 cm/yr) and barely change the heat loss.
- **Climate**: −1.3 K (p 0.008), pCO₂ unchanged (n.s.): more sea floor weathering and degassing
  roughly balance.

### nodrag: the basal drag without the viscosity

With everything on but the basal drag kept at today's coupling (`lithosphere.drag_viscosity=0`;
the asthenosphere's viscosity then acts only on the slab's sinking), the model is back at base
on all four primary metrics: T_p at 1000 Myr 1511 °C (base 1513, Δ −2, p 0.77), loss at the
reference temperature 39.5 TW (39.5), sea-floor age 58 Myr (61, p 0.45), speed 3.97 cm/yr
(4.03, p 0.63); 12% of the trench cells buoyant, arcs 12 Gt/yr, foundering 6.7 Gt/yr.

So **the whole classical outcome comes from the basal drag**: the slab's faster sinking in a
less viscous mantle and Korenaga's mechanisms cancel, and the plates' speed is then set by
the lithosphere (slab pull against bending, boundary coupling, buoyant young slabs). Whether
the drag between plate and mantle weakens with T_p as much as a wet olivine asthenosphere's
viscosity (11× at 1550 °C) is exactly the open point between the classical view and
Korenaga's: in Korenaga's view the hot mantle's thicker, dehydrated residue (~115 km at
1550 °C) is the layer the plates move on, ~10²× stiffer than wet mantle (Hirth & Kohlstedt
1996), which would offset the Arrhenius softening. The model has no mantle water (#235) to
decide this physically; it is the decision for Sebastian below.

## The slab's column and the subduct-or-resist decision (#271)

- **Normal sea floor is decided by the force balance.** The binary rule (accrete or collide
  instead of subducting) now judges crust that stands out above the normal ridge crust of the
  step's mantle, by today's margin (scaled with the pull of a full normal slab, ×1.04 at
  1550 °C); felsic-dominated crust by Cloos's absolute criterion against the fully cooled
  plate (2000 m × `α ΔT`). The share of the lower-plate boundary cells that resist is 25–34% in
  all runs (as without the coupling: the visc run's relative rule gives 29%).
- **The absolute rule would jam the ocean.** Had Cloos's threshold been applied to the absolute
  column (with the hot crust's extra residue), 68% (step2, the mantle cooling) to 91% (column,
  the mantle staying hot) of the lower-plate cells would resist: the 89–93% of the phase 3
  evaluation, confirmed. That rule flips all normal sea floor at one mantle temperature
  (~1500 °C with the residue, plan review M2), which is why it is not used.
- **The force balance does show the hot crust's buoyancy.** 13% of the trench cells carry a
  buoyant slab (base-like dynamics: 3–4%), the mean slab buoyancy falls from 0.50 (column, hot
  mantle with the old crust term) to 0.37; at a fixed 1650 °C one third of the trench cells
  are buoyant. Young slabs (< ~60–80 Myr when short) resist; established slabs, whose deep
  part is eclogite, pull about as at today's mantle (thermal pull ×1.15, eclogite at ~45 km
  instead of ~70 km). Subduction does not stall at any T_p up to 1650 °C (no regime change).
- **Sensitivities stated, not tuned:** the residue's depletion buoyancy (β_d = 0.04 from
  0.02–0.06), the slab-crust temperature and the descent rate for the eclogite depth, the lid
  isotherm (1200 °C), the dry depth (62 km), the bending share and exponent. The bending ones
  were run (above); none of them changes the direction.

## Budgets

- **Carbon** closes to ≤ 1.9e-13 (relative) in every run.
- **Sea level**: the sea-level budget's unexplained part is 0 m in every snapshot of every run.
- **Crust**: the mass ledger closes as before. The "felsic" column of the phase 3 tables
  (`crust mass … felsic`) is the mass of crust lighter than 2850 kg/m³, not the felsic tracer:
  stacking of hot mafic crust onto continents makes it denser, so that number falls (step2:
  14.6 against 16.6 × 10⁹ Gt) without felsic mass being lost. The continental area falls 3.7
  points (30.5 against 34.2%): more mafic stacking and arc crust on continents at the faster
  convergence, more foundering.

## Caveats

- **#272 is not solved by step 2.** Every coupling is neutral at 1350 °C, so the model's excess
  sea-floor loss at today's mantle (39.5 TW at 1350 °C-equivalent in base, ~32 for Earth) is
  untouched; with the classical coupling the loss at the start's mantle grows further.
- The deep slab is the normal ridge crust of the step's mantle, not the subducted history.
- Grid: at ~110 km cells the slab's shallow part (100–150 km) is one cell; the slab force uses
  the trench cell's sample for it. Faster plates need more substeps (runtime +40%).
- The basal drag stands for the coupling to a wet asthenosphere at every T_p. Under Korenaga's
  view the hot mantle's thicker dehydrated residue would also make that coupling layer drier
  and stiffer; the model does not have this (no water in the mantle, #235).
