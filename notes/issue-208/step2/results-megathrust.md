# #208 step 2, A–B–C follow-up 1(b): A limited by the megathrust — results

Plan: [plan-megathrust.md](plan-megathrust.md). Before: [results-abc.md](results-abc.md).
Self-review: [evaluation-megathrust.md](evaluation-megathrust.md). Analysis:
[analyse.py](analyse.py) (now also collision stacking, the sheet's deformation rms, unsettled
solves, the megathrust fields; excludes climate failures), [sweep.py](sweep.py).
Code: 781a080 (megathrust), a0b45aa (diagnostics fix; runs).

## Answer

**With the megathrust limit the continents survive, the plates stop spinning and deforming,
and with `drag_viscosity=0` the model leans Korenaga cleanly. With the drag following the
viscosity it is still classical, more weakly than step 2, and it still loses continental
area.**

| 8 seeds × 1000 Myr, means 200–1000 Myr | base | step2 | nodrag | abc | abc-nodrag | **mt** | **mt-nodrag** | mt-nolidc | mt-nodrag-nolidc |
|---|---|---|---|---|---|---|---|---|---|
| T_p at 1000 Myr (°C) | 1513 | 1424 | 1511 | 1468 | 1529 | **1494** | **1552** | 1503 | 1557 |
| T_p at 100/300/500 Myr | 1552/1548/1541 | 1544/1523/1496 | | 1549/1529/1509 | 1557/1559/1556 | 1552/1543/1529 | 1557/1562/1563 | | 1557/1563/1565 |
| oceanic loss (TW) | 45.0 | 59.6 | 44.9 | 54.5 | 44.9 | 48.8 | **38.4** | 47.6 | 37.7 |
| loss × 1340/(T_p−10) (TW) | 39.5 | 54.3 | 39.5 | 48.9 | 39.1 | 43.2 | 33.2 | 42.0 | 32.5 |
| oceanic heat flow (mW/m²) | 137 | 163 | 138 | 129 | 122 | 139 | 125 | 139 | 125 |
| sea-floor age (Myr) | 61 | 32 | 58 | 75 | 107 | 61 | **87** | 61 | 85 |
| mean speed, mantle frame (cm/yr) | 4.0 | 7.0 | 4.0 | 10.0 | 3.9 | 5.5 | 3.3 | 5.3 | 3.0 |
| net rotation (cm/yr) | – | – | – | ~12 (diag., 1550) | ~1.8 (diag.) | 1.3 | **0.5** | 1.1 | 0.5 |
| continental area (%) | 34.2 | 30.5 | 34.9 | 6.4 | 12.3 | 22.2 | **28.7** | 24.4 | **32.3** |
| … at 1000 Myr | 32.5 | 30.3 | | 2.7 | 5.1 | 19.3 | 26.1 | 19.4 | 29.6 |
| felsic crust (10⁹ Gt) | 16.6 | 14.6 | 16.6 | 4.4 | 9.2 | 13.4 | **16.1** | 14.7 | 16.7 |
| land (%) | 17.6 | 19.2 | 17.8 | 6.1 | 12.0 | 19.8 | 24.3 | 20.5 | 22.4 |
| collision stacking (Gt/yr) | 40 | 169 | 44 | 125 | 97 | 201 | **36** | 234 | 29 |
| sheet deformation rms (cm/yr) | 0.78 | 3.1 | 0.96 | 21.0 | 5.6 | 5.1 | **0.79** | 5.5 | 0.69 |
| eclogite foundering (Gt/yr) | 3.6 | 20.9 | 6.7 | 15.2 | 11.0 | 16.4 | 6.7 | 13.4 | 5.0 |
| new sea floor (Gt/yr) | 361 | 534 | 351 | 428 | 265 | 359 | 231 | 355 | 231 |
| megathrust at cap (% of trench cells) / pair (% of bending) | | | | | | 99 / 21 | 98 / 22 | 99 / 22 | 97 / 23 |
| bending share of the resisting power | | | | | | 89% | 69% | 90% | 71% |

No seed failed: 32 evolving and 20 sweep seeds exited 0, none hit the hydrology bug (0
excluded). Paired sign-flip tests, Holm over the four primaries (T_p end, loss at T_ref, age,
speed); 8 seeds give p ≥ 0.0078, Holm ≥ 0.031.

- **mt-nodrag against base:** T_p at 1000 Myr **+40 K**, loss at T_ref −6.3 TW, sea floor **+26
  Myr**, speed −0.8 cm/yr (all Holm 0.031, every seed). Continental area −5.5 points (p 0.008)
  but felsic crust only −0.5 × 10⁹ Gt (−3%; p 0.03) and land +6.7 points: the continental mass
  is kept, it stands on less area (thicker, higher). Stacking (−4, p 0.58) and deformation
  (p 0.96) as in base. Against nodrag (step 2's law, same drag): T_p +42 K, age +29 Myr, loss
  −6.3 TW, speed −0.7 (all Holm 0.031). Against abc-nodrag: T_p +24 K, continental +16 points,
  felsic +6.9, stacking −61 Gt/yr.
- **mt (drag on) against base:** T_p −19 K, loss at T_ref +3.7 TW, speed +1.5 (Holm 0.031),
  age n.s. (−0.8 Myr). Continental −12 points, felsic −3.3, collision stacking +161 Gt/yr,
  deformation +4.3 cm/yr (all p 0.008): the step-2 pattern (fast deforming plates in a soft
  mantle) rather than A's. Against step 2: T_p **+70 K**, loss −11 TW, age +28 Myr, speed −1.5
  (Holm 0.031); continental −8 points (p 0.008). Against abc: T_p +26 K, continental +16
  points, felsic +9, deformation −16 cm/yr.
- **The mantle's history with mt-nodrag:** it warms from 1550 to ~1563 °C over the first
  ~500 Myr and has cooled back to 1552 °C at 1000 Myr (3.0 Ga): Korenaga's shape (a flat or
  slightly rising T_p in the Archean, cooling later; Korenaga 2008, *mem.*), not forced.

## Fixed-mantle sweep (4 seeds × 300 Myr, means 200–300 Myr; n by OLS, 90% seed bootstrap)

| | 1350 °C loss / age / speed / plates / cont. | 1450 °C | 1550 °C | n(Q) | n(Q per ocean area) |
|---|---|---|---|---|---|
| step 2 | 41.5 / 56 / 4.0 / 25 / 36% | 53.4 / 38 / 6.2 / 24 / 35% | 63.7 / 32 / 7.7 / 26 / 30% | 3.3 | 2.3 |
| abc | 41.6 / 62 / 4.2 / 30 / 30% | 47.0 / 64 / 6.7 / 23 / 19% | 65.0 / 45 / 13.7 / 31 / 17% | 3.2 | 2.0 |
| abc-nodrag | = abc | 43.7 / 66 / 4.0 / 31 / 27% | 43.5 / 85 / 3.6 / 33 / 23% | 0.3 | −0.37 |
| **mt** | **40.5 / 57 / 3.9 / 29 / 35%** | 43.2 / 54 / 4.8 / 23 / 32% | 49.4 / 58 / 5.1 / 24 / 27% | **1.4** (1.2…1.6) classical | 0.6 (0.3…0.9) |
| **mt-nodrag** | = mt | 40.4 / 68 / 3.3 / 32 / 34% | 40.7 / 72 / 3.0 / 34 / 33% | **0.03** (−0.15…0.21) neutral | −0.11 (−0.31…0.12) |

(step 2's n here over 1350–1650 °C.) The 4-seed intervals are descriptive only (results-abc S4).

- **Present-day calibration (C) holds:** at 1350 °C the megathrust run is within the plan's
  tolerances of step 2's sweep: speed 3.92 vs 4.01 (−2%), sea-floor age 56.9 vs 56.3 (+1%), loss
  40.5 vs 41.5 TW (−2%), plates 28.5 vs 25.1 (+14%, tolerance 20%); the bending share of the
  resisting power is 42% (target 40%). C's scales (2.1 / 0.75) are kept; no recalibration.
  Continental area at 1350 °C 34.7% (step 2 35.7%, abc 30.1%): today's state no longer loses
  continents.
- **Direction.** Drag on: the loss still rises with T_p (n 1.4, step 2 3.3) and the sea floor
  stays ~57 Myr old: classical, about half as temperature-sensitive as step 2's. Drag off: the
  loss is flat (n ≈ 0), the loss per ocean area slightly falling, the sea floor ages with T_p
  (57 → 68 → 72 Myr), the plates slow (3.9 → 3.3 → 3.0 cm/yr): Korenaga's direction in age and
  speed; the loss itself neutral rather than falling.
- At 1550 °C the megathrust is at its strength at 96–99% of the trench cells and carries 22–28%
  of the bending coefficient; at 1350 °C 93% and 42%.

## Why it works (and where the continents still go with the drag on)

- Today the pair's force with A is ~5 × 10¹² N/m per trench, above 2 × 10¹² N/m: most trench
  cells are at the cap (93% at 1350 °C, ~99% at 1550 °C). The overriding plates receive at most
  the megathrust's strength; the rest of the bending holds the subducting plate against the
  mantle, so the lithosphere is anchored again: net rotation 0.5–1.3 cm/yr (A: ~12) — Earth's
  estimates are ~1–4 cm/yr (0.1–0.4°/Myr) depending on the reference frame.
- The ramming of overriding plates into their neighbours is gone: with the drag off, collision
  stacking (36 Gt/yr) and the sheet's deformation (0.79 cm/yr) are as in base.
- With the drag on, a hot soft mantle again lets plates move and deform fast (speed 5.5 cm/yr,
  deformation 5.1 cm/yr, stacking 201 Gt/yr, like step 2's 169): that, not A, costs the
  continental area (−12 points) and felsic crust (−3.3 × 10⁹ Gt). The lid's strength factor on
  cratons adds to it (below).

## The craton lid factor (testable now)

`lid_continents=0` (continental lithosphere keeps today's strength at every T_p):
- with the drag off: continental area **+3.6 points** (32.3 against 28.7%, p 0.008), felsic +0.55
  × 10⁹ Gt (p 0.008), land −1.9 points, primaries n.s. (Holm ≥ 0.25): it closes two thirds of
  mt-nodrag's area deficit against base (−5.5 → −1.9 points);
- with the drag on: +2.2 points (p 0.008), felsic +1.4 (p 0.008), T_p +9 K (p 0.055).
So the factor costs continental crust in both, without changing the thermal direction; a depleted
cratonic keel would not thin like an oceanic half-space (evaluation S3 of step 2).

## The continents are kept, but thickened

Crust of continental origin at 1000 Myr (log, 8 seeds): flooded share and thickness (10/50/90%):

| | base | bc0-nodrag | mt | **mt-nodrag** | mt-nodrag-nolidc | abc-nodrag |
|---|---|---|---|---|---|---|
| flooded | 34% | 40% | 6% | **2%** | 11% | 2% |
| thickness (km) | 24/38/49 | 28/39/44 | 44/52/58 | **46/48/50** | 34/45/51 | 50/66/71 |

With any pair across the trench the overriding plates are held in compression (the pair at the
megathrust's strength acts at ~all trench cells), so continental crust is shortened and
thickened to a uniform ~48 km and hardly any of it is flooded: no thinned margins, no flooded
platforms. Without A (bc0-nodrag) the continents look like base's. Earth's continental crust is
~40 km thick on average (Christensen & Mooney 1995, *mem.*) with ~20% of it flooded (shelves):
mt-nodrag's continents are ~10 km too thick and too uniform; the felsic mass is kept, so this is
a redistribution, not a loss. The craton lid factor off halves the effect (median 45 km, 11%
flooded). This is the remaining side effect of A after the limit.

## Attribution: what the limited pair adds over A off (B and C kept)

`bc0` / `bc0-nodrag`: `bending_convergence=0` with B and C's scales (2.1 / 0.75), i.e. option
(a) of the A–B–C decision (8 × 1000 Myr; its 1350 °C sweep: loss 41.0 TW, age 55.9 Myr, speed
3.90 cm/yr, plates 26.4, continental 34.9%: also within the tolerances).

| means 200–1000 Myr | base | bc0 | **mt** | bc0-nodrag | **mt-nodrag** | mt-nodrag-nolidc |
|---|---|---|---|---|---|---|
| T_p at 1000 Myr (°C) | 1513 | 1437 | 1494 | 1531 | 1552 | 1557 |
| loss at T_ref (TW) | 39.5 | 52.7 | 43.2 | 36.4 | 33.2 | 32.5 |
| sea-floor age (Myr) | 61 | 37 | 61 | 66 | 87 | 85 |
| speed (cm/yr) | 4.0 | 6.0 | 5.5 | 3.3 | 3.3 | 3.0 |
| continental (%) / felsic (10⁹ Gt) | 34.2 / 16.6 | 28.0 / 13.2 | 22.2 / 13.4 | 34.4 / 15.8 | 28.7 / 16.1 | 32.3 / 16.7 |
| land (%) | 17.6 | 19.4 | 19.8 | 19.0 | 24.3 | 22.4 |
| stacking (Gt/yr) / deformation (cm/yr) | 40 / 0.78 | 180 / 3.8 | 201 / 5.1 | 43 / 0.95 | 36 / 0.79 | 29 / 0.69 |

- The limited pair moves the model towards Korenaga against A off: mt vs bc0 T_p +57 K, age
  +23 Myr, loss at T_ref −9.5 TW; mt-nodrag vs bc0-nodrag T_p +22 K, age +21 Myr, loss −3.2 TW
  (all Holm 0.031). It costs continental *area* (−5.8 / −5.7 points, p 0.008) but not felsic
  mass (+0.1 / +0.3, n.s.); land is higher with the drag off (+5.4 points): the continents are
  more compact, not consumed.
- A off with the drag off (bc0-nodrag) leans Korenaga mildly by itself: T_p +18 K, age +5 Myr,
  loss −3.1 TW against base (Holm 0.031), continents as base (+0.2 points, n.s.).
- **mt-nodrag-nolidc** against base: T_p **+44 K**, age **+23 Myr**, loss at T_ref −7.0 TW, speed
  −1.0 cm/yr (Holm 0.031); continental area −1.9 points (p 0.008), felsic +0.07 (n.s.), land +4.8,
  stacking and deformation as base (n.s.). Against bc0-nodrag: T_p +26 K, age +19 Myr (Holm
  0.031), continental −2.1 (p 0.07), felsic +0.9 (p 0.016).

## Sensitivity to the megathrust's strength (drag off, 4 seeds × 300 Myr)

| strength (N/m) | 1350 °C loss / age / speed / cont. | 1550 °C loss / age / speed / cont. | n(Q) | n(Q per ocean area) |
|---|---|---|---|---|
| 1 × 10¹² (10 MPa × 100 km) | 39.1 / 69 / 3.4 / 35% | 40.6 / 67 / 3.1 / 34% | 0.28 (0.21…0.36) | 0.15 |
| **2 × 10¹²** (default) | 40.5 / 57 / 3.9 / 35% | 40.7 / 72 / 3.0 / 33% | 0.03 (−0.15…0.21) | −0.11 |
| 4 × 10¹² (20 MPa × 200 km, or 40 × 100) | 41.9 / 61 / 3.8 / 34% | 39.7 / 85 / 3.1 / 31% | **−0.39** (−0.60…−0.19) | −0.64 |

Not recalibrated (only 2 × 10¹² is checked at 1350 °C; 1 × 10¹² ages today's sea floor by +22%,
outside the tolerance). Over the literature's range the direction goes from neutral to
Korenaga: the more of the bending the interface passes to the upper plate, the more the
convergence (not the plate's motion over the mantle) pays for the bending, which is Korenaga's
mechanism; continental area falls slightly with the strength (35 → 33 → 31% at 1550 °C).

## Caveats

- The cap binds almost everywhere, so the model is "one-sided bending plus a pair of the
  megathrust's strength", and the direction depends on that strength (sensitivity above). The
  value (2 × 10¹² N/m) was fixed from the literature before the runs. It is held constant with
  T_p; a hotter interface would likely be narrower and weaker (shallower brittle–ductile
  transition), which would move a hot mantle towards the neutral end.
- The split of the bending by the coefficient (pair up to the cap, the rest on the subducting
  plate against the mantle) is a simplification of a hinge whose velocity is set between the
  interface and the slab's anchoring (plan).
- The megathrust's Picard iteration does not always converge in 100 iterations: unsettled
  torque balances 4 per 100 Myr with the drag on (0.8 with it off; abc 0.01), i.e. a few in
  thousands of solves; the last iterate is used, as for the other plastic contacts.
- 4-seed sweeps are descriptive; the evolving runs carry the tests.
- Grid: trenches are one ~110 km cell wide; the cap is per cell's trench length (zig-zag
  corrected), so it does not depend on the grid beyond that.

## Runs

`agent-scratch/runs/{mt,mt-nodrag,mt-nolidc,mt-nodrag-nolidc}` (8 × 1000 Myr) and
`sweep-mt-{1350,1450,1550}`, `sweep-mt-nodrag-{1450,1550}` (4 × 300 Myr); `bc0`, `bc0-nodrag`
(8 × 1000), `sweep-bc0-1350`, `sweep-mt{1e12,4e12}-nodrag-{1350,1550}` (4 × 300); all from
a0b45aa, args as A–B–C (`sweep-mt-nodrag-1350` is a link to `sweep-mt-1350`: identical at 1350 °C). A first submission from 781a080 crashed in a new log diagnostic
(stale plate indices after plate events, seed-dependent; fixed in a0b45aa without a change of
state: the re-run of the crashed seed has the same state hashes) and was discarded
(`crashed-*`).

## Defaults (Sebastian, 2026-12-12)

Decided on #275: (1) A stays on, limited by the megathrust (`megathrust` on); (2)
`drag_viscosity` **off** by default, a bracket rather than one of Korenaga's mechanisms as
such; its physical replacement, a basal drag from the dry residue and the asthenosphere, is
#279; (3) `lid_continents` **off** by default (cratons keep today's strength; craton roots
forming during the run are #274); (4) `megathrust_strength` stays 2 × 10¹² N/m; (5) the
hydrology bug is #280, not fixed here. The code defaults are set accordingly; every switch
still works through `--set`. The default is therefore the `mt-nodrag-nolidc` column above.
Checked: seed 0 with the new defaults and no `--set` gives the same state hashes (0, 50,
100 Myr) and the same log, apart from timings, as the `mt-nodrag-nolidc` run (a0b45aa with
`--set lithosphere.drag_viscosity=0 --set lithosphere.lid_continents=0`). At a fixed
1350 °C neither switch acts (the viscosity and the lid factor are exactly 1), so the
calibration above holds unchanged; the fixed-1350 °C run with the new defaults reproduces
`sweep-mt-1350`'s state hashes (seed 0, 0–100 Myr).

### Merge with main (a0b1851: #256, #260, #276, #266/#270)

Where both sides touch the same physics: (1) lithosphere strength: main's continental term
(elastic thickness, thermotectonic deficit, #256) and plume-head melt (#260) are kept; #275's lid
factor still scales only the thermal term (oceanic; continents only with `lid_continents`), the
sheet's own recipe likewise; the plume-melt gate's lithosphere thickness does not follow the
lid. (2) Composition (#263/#267): the subduction criterion's and the slab column's "felsic"
share is now `continental_share()` (felsic / 0.63), so start continents behave as before; the
slab column still treats continental crust as non-eclogitising at its bulk density, while
#267's foundering of mafic lower crust acts separately. History codec unchanged (v23).
Seed 0 (subdivision 6) at 100 Myr against the pre-merge default: T_p 1554.7 vs 1557.1 °C, sea
floor 86.5 vs 90.6 Myr, speed 2.6 vs 2.9 cm/yr, continental area 31.9 vs 37.1%, land 12.4 vs
4.8%: one seed, consistent with main's own changes to continents and land; the 8 × 1000 Myr
numbers above are pre-merge.

## Decisions for Sebastian (answered: see Defaults above)

1. **A with the megathrust limit as the default?** It keeps the continents' mass and the
   plates' coherence (no spin, no runaway deformation) and gives the clearest Korenaga lean
   (with the drag off: T_p +40 K at 3.0 Ga, sea floor 87 Myr). Its remaining side effect is
   thickened, hardly flooded continents (~48 km, 2% flooded). Alternative: A off with B and C
   (`bending_convergence=0`): continents like base, a milder Korenaga lean (+18 K, 66 Myr).
   **My pick: keep the megathrust-limited A as default, with `lid_continents=0`** (thickening
   halved: 45 km, 11% flooded; area −1.9 points against base) (the physics is the better-founded
   one: bending is paid by the convergence up to what the interface can pass), with the
   continental thickening stated as a known issue for the follow-up (upper-plate extension /
   back-arc spreading, which the rigid-plate model lacks, is the missing counterpart).
2. **`drag_viscosity`**: on → classical (mt: T_p 1494 °C, n 1.4; bc0 1437 °C); off →
   Korenaga-leaning (1552 °C, n ≈ 0, age rising with T_p). **My pick: off** (stands in for the
   dry residue's drag; the project leans Korenaga, and with it on the continents still
   suffer: −12 points, stacking ×5).
3. **Craton lid factor**: testable now; off (`lid_continents=0`) keeps +2.2…+3.6 points of
   continental area and halves the thickening, without changing the direction. **My pick: off.**
4. **Megathrust strength**: 2 × 10¹² N/m (20 MPa × 100 km) from the literature; 1–4 × 10¹² spans
   neutral to Korenaga. Keep 2 × 10¹², no tuning.
5. #272 untouched (1350 °C loss 40.5 TW); the hydrology bug did not occur in these 52 seeds.
