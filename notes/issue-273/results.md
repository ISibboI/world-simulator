# #273: trench suction and sub-yield creep: results

Branch `agent/issue-273`. The runs used a513bdd, where both switches are off by default. The PR
then makes `trench_suction = 0.25` the default. Barren preset, epoch 0 (~4.0 Ga), 6
subdivisions (~110 km cells). Goal: an Earth-like planet, not Earth. Grid artefacts are
accepted and named. Plan: [plan.md](plan.md). Plan review: [review-plan.md](review-plan.md),
whose findings were worked in before any run (plan §8). Independent evaluation:
[evaluation.md](evaluation.md); it re-derived all key numbers with its own code and found no
discrepancies and no bugs.

## Answer

- **Trench suction ends the permanent one-plate supercontinent.** With the overriding plate
  pulled towards its trenches (a quarter of the slab pull, spread over ~300 km behind the
  trench and resisted when the hinge retreats), the share of continental crust on one plate
  falls from 64 % to 34 % (16 of 16 seeds lower; Holm p 0.0001). Earth today is ~25 %.
- **Base never disperses.** On main, a supercontinent assembles at 300–500 Myr and is never
  broken again. By 1000 Myr one plate carries 90 % of the continental crust, and the plate
  count falls to 12. With suction, the share stays at ~30–35 % from 300 Myr on.
- **The mechanism is margin and back-arc rifting, not deep breakups of plate interiors.** The
  suction stretches weak overriding margins in the deforming sheet. Sheet splits rise ×10, and
  the continental crust they cut rises ×9. Stress breakups of large plates do not change. The
  issue's picture of a trench-ringed supercontinent torn apart through its interior does not
  happen.
- **It largely fixes #283's thick, dry continents as a side effect.** Median continental
  thickness falls from 45 to 37 km, and the flooded share rises from 13 % to 44 %.
- **Costs.** The sea floor is younger (90 → 67 Myr), the mantle 28 K cooler at 1000 Myr, the
  oceanic heat loss 5 TW higher, and there are 11 more plates. All of these stay in plausible
  ranges for an Earth-like planet. Three of the plan's pre-stated side-effect bounds are missed
  (section 4).
- **Sub-yield creep (B) does nothing alone.** On top of suction it helps a little but thickens
  continents for an unexplained reason. It stays a switch, off by default.

## 1. Runs

All runs are 16 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 25 --cell-dump`, via
`runs` (GitHub runners). 80 of 80 seeds finished, with no NaN and no unconverged solves.

| label | switches |
|---|---|
| base | both off; bit-identical to main 327ed3e (state hashes at 30 and 60 Myr) |
| A | `trench_suction=0.25` (the new default) |
| A2 | `trench_suction=0.5` (bracket) |
| B | `breakup.creep=1` |
| AB | both |

- Fixed-mantle sweep: 4 seeds × 300 Myr at 1350 and 1550 °C for A. Base at 1350 °C was rerun and
  reproduced #275's numbers to the digit, so #275's base at 1550 °C is used (same code).
- Statistics: the seed is the unit. Values are per-seed means over 200–1000 Myr (33
  snapshots), tested with a paired exact sign-flip test against base, Holm over the two
  primaries P1 and P2 per variant.
- Scripts and raw outputs: [plates.py](plates.py) → [plates.txt](plates.txt),
  [plates-0-1000.txt](plates-0-1000.txt), [plates-series.csv](plates-series.csv);
  [analyse.py](../issue-208/step2/analyse.py) → [analyse.txt](analyse.txt);
  [splits.py](splits.py) → [splits.txt](splits.txt).

## 2. Plates and dispersal

| per-seed mean 200–1000 Myr | base | **A** | A2 | B | AB |
|---|---|---|---|---|---|
| **P1** continental crust on the plate carrying most of it (%) | 63.9 | **33.5*** | 28.8* | 63.2 | 29.5* |
| **P2** largest plate (% of the sphere) | 23.8 | **20.6*** | 17.5* | 24.0 | 17.7* |
| P1 at 1000 Myr (ensemble mean) | 90 | **35** | 28 | 92 | 33 |
| P1 maximum per seed, mean (%) | 93 | **48** | 40 | 93 | 43 |
| time with P1 > 50 % | 59 % | **7 %** | 2 % | 55 % | 3 % |
| longest stretch with P1 > 50 % (Myr) | 477 | **56** | 16 | 448 | 22 |
| plates | 21.5 | **32.4** | 33.2 | 23.6 | 33.2 |
| geographic spread R (evaluation; 1 = one point) | 0.63 | **0.42** | | | 0.43 |
| largest connected continental mass (evaluation, %) | 96 | **86** | | | 84 |

`*` marks Holm p ≤ 0.03 (P1: 0.0001 for A, A2 and AB; P2: 0.027 for A, ≤ 0.0007 for A2 and AB).
B: p 0.8 for both.

![Seed 3 at 400, 700 and 1000 Myr, plates: base (top), A (bottom)](seed3-base.png)
![](seed3-A.png)
![Seed 3, elevation: base (top), A (bottom)](seed3-base-elev.png)
![](seed3-A-elev.png)

- **Base is not stationary.** P1 ratchets up from 34 % at 200 Myr to 90 % at 1000 Myr, and the
  ensemble's plate count falls from 29 to 12. Seeds 3, 7 and 11 end with one round, high
  supercontinent on a single plate. So the 200–1000 Myr difference understates the late gap.
- **A is stationary from ~300 Myr on.** P1 sits at 33–37 % in the ensemble mean.
- **Is there still a supercontinent cycle?** Weakly. The geographic spread R oscillates with a
  period of ~400–500 Myr in several seeds (3, 7, 11, 12), so continents still assemble and
  disperse. But assemblies now sit on several plates (P1 peaks of 45–60 %), and only 2 of 16
  seeds in A (6 in AB) show a full dispersal by R (above 0.55, then below 0.35). The plan's
  criterion "at least one dispersal per seed" is not met.
- **P1 is partly a plate-count effect.** More plates cut the same continent into more pieces.
  The geographic measure confirms real separation (R lower in 16 of 16 seeds), but 86 % of the
  continental crust stays connected. At ~110 km cells, one-cell shelf links connect masses
  easily; present-day Earth would score ~85 % by this measure.
- **Largest plate** 20.6 % (Earth: the Pacific, 20.5 %).

## 3. How it happens

Splits over 200–1000 Myr, summed over 16 seeds (count / continental cells on the new
boundaries):

| cause | base | A | AB |
|---|---|---|---|
| sheet (a deforming zone becomes a boundary) | 17 / 2.9k | **169 / 27.5k** | 173 / 29.4k |
| stress opening | 259 / 11.2k | 416 / 17.9k | 588 / 38.4k |
| stress other | 104 / 4.9k | 122 / 6.4k | 174 / 11.4k |
| subduction initiation | 411 / 7.1k | 655 / 17.0k | 487 / 9.8k |
| plume rift | 5 / 0 | 43 / 3.7k | 38 / 4.8k |

- **Sheet splits carry the change.** In the 25 Myr intervals where P1 drops by ≥ 10 points,
  sheet splits contribute the most continental boundary in 7 of 10 (A) and 14 of 15 (AB)
  (evaluation). Continental stretching rises ×2.7.
- **The suction stretches the overriding margins.** It pulls the margin behind the trench
  seaward, and where the lithosphere is weak (belts, thickened or young crust), the sheet
  extends it until it splits: back-arc opening and peripheral rifting. Sutures then never get
  the whole continent onto one plate.
- **Deep breaks do not happen.** Stress breakups of plates ≥ 15 % stay at 0.9 per seed, and
  breakups with a piece ≥ 25 % of the parent go from 0.12 per seed to 0. The limit analysis of
  large interiors is not the path.
- **The forces involved** (snapshot log, A): mean suction 2.8 × 10¹² N/m of trench. Net of its
  rollback resistance and the megathrust's opposing pair, the overriding plate gets
  0.8 × 10¹² N/m. The rollback rate of the overriding plates over the mantle is 2.2 cm/yr on
  average, at most 4.3 cm/yr in a snapshot mean. Rollback rates of a few cm/yr are Earth-like.

## 4. Side effects

| per-seed mean 200–1000 Myr | base | **A** | A2 | B | AB |
|---|---|---|---|---|---|
| T_p at 1000 Myr (°C) | 1544 | **1516*** | 1495* | 1541 | 1512 |
| oceanic heat loss (TW) | 38.4 | **43.7*** | 47.8 | 38.8 | 44.2 |
| mean sea-floor age (Myr) | 90 | **67*** | 57 | 90 | 65 |
| mean plate speed (cm/yr) | 3.20 | **3.05** (p 0.03) | 3.37 | 3.22 | 3.12 |
| continental area, log (%) | 28.3 | **32.0** | 30.2 | 27.9 | 32.0 |
| felsic crust (10⁹ Gt) | 16.0 | **15.6** (p 0.04) | 14.5 | 16.2 | 15.1 |
| land (%) | 25.4 | **20.0** | 18.6 | 26.0 | 22.8 |
| median continental thickness (km) | 44.9 | **36.6** | 36.2 | 46.9 | 40.0 |
| flooded continental crust (%) | 13 | **44** | 46 | 8 | 34 |
| collision stacking (Gt/yr) | 33 | **57** | 64 | 41 | 75 |
| sheet deformation rms (cm/yr) | 0.78 | **1.13** | 1.54 | 0.78 | 1.37 |
| net rotation (cm/yr) | 0.48 | **0.35** | 0.41 | 0.52 | 0.33 |
| runtime | | **+6 %** | +18 % | +10 % | +22 % |

`*` marks Holm p < 0.001 over the four primaries of #275's script (T_p, loss at T_ref, age,
speed).

- **The mantle cools a little faster.** More ridges mean younger sea floor and more heat loss.
  T_p at 1000 Myr is 1516 °C, still above main before #275 (1502 °C), so the model keeps part
  of #275's Korenaga lean.
- **Fixed-mantle sweep** (4 seeds × 300 Myr, means 200–300 Myr), loss / age / speed:
  - Base: 40.8 TW / 63.6 Myr / 3.88 cm/yr at 1350 °C, 40.4 / 73.1 / 3.02 at 1550 °C;
    `n ≈ −0.07`, neutral.
  - A: 40.3 / 60.3 / 3.22 at 1350 °C, 43.2 / 66.7 / 2.93 at 1550 °C; `n ≈ 0.5`, between
    Korenaga's `n < 1` and neutral, far from classical (~7).
  - Present-day calibration at 1350 °C: loss −1 %, age −5 %, speed −17 %. The speed is outside
    #275's 5 % tolerance. Overriding plates now move with their trenches, which lowers the mean
    mantle-frame speed. Nothing was retuned.
- **Continents.** They are thinner and more often flooded, which serves #283 (section 5). Area
  +3.6 points (the share of continental-origin cells +6.3): the crust is stretched over more
  area, and its mass is nearly kept (felsic −3 %). Collision stacking rises with the number of
  plates and collisions.
- **The plan's bounds** (fixed before the runs):

  | criterion | result |
  |---|---|
  | P1 lower by ≥ 10 points | met (−30) |
  | tenures ≤ 200–300 Myr | met (worst seed 350 Myr) |
  | at least one dispersal per seed | **not met** (see section 2) |
  | T_p within ±30 K | met (−28) |
  | sea-floor age within ±15 % | **not met** (−25 %; 67 Myr is closer to Earth's ~60 than base's 90) |
  | continental area within ±3 points | **not met** (+3.6) |
  | speeds 2–10 cm/yr | met |
  | no failed seeds | met |

  The misses are physically defensible, but they are misses.
- **Stability.** 0 failed seeds of 80, 0 unconverged solves, and unsettled velocity solves not
  significantly different. A single cell's sheet deformation speed peaks higher in rare
  snapshots (max 133 cm/yr vs 63 in base; p99 31 vs 25 cm/yr). These are single-cell spikes,
  not runaways.
- **Energy.** The suction is an added driving force, not taken out of the effective slab pull.
  It stands for the part of the slab's weight that the mantle holds (plan §2). That is a modelling
  choice, and 0.25 is a pick within a literature range (0.5 = no part represented by the return
  flow), not a derivation.

## 5. #283

#283 (thick, hardly flooded continents after #275's megathrust) is mostly answered by A:

| | base (= main) | A |
|---|---|---|
| median continental thickness, 200–1000 Myr | 45 km (48 km at 1000 Myr) | 37 km |
| flooded continental crust | 13 % (5 % at 1000 Myr) | 44 % (~36 % late) |
| continental area (log) | 28.3 % | 32.0 % |

- At a fixed 1350 °C, A also thins the continents (36.8 → 32.2 km) and floods them (10 → 33 %),
  so this is not an effect of the cooler mantle.
- The flooding overshoots somewhat (Earth ~30 %). Part of that is sea level: younger sea floor
  means shallower basins.
- #283's isolation of the cause (megathrust vs #267's foundering) was not done here. A gives
  the upper-plate extension it found missing. Whether #283 can be closed is Sebastian's call.

## 6. Sub-yield creep (B)

- **Alone:** P1 −0.7 points (p 0.8). No effect on dispersal.
- **On top of A** (AB vs A, paired, uncorrected): largest plate −2.9 points (p 0.011), P1 −4.0
  (p 0.06), thickness +3.4 km, flooded −10 points.
- **Unexplained:** B thickens continents (alone +2.0 km, p 2 × 10⁻⁴) although it moves no mass
  and adds stretching. The likely route is the extension fabric weakening the lithosphere where
  shortening then localises (collision stacking +8 Gt/yr alone, +18 in AB). This is not shown.
- B stays behind `breakup.creep`, off by default.

## 7. Caveats

- One value of the suction (0.25), plus the 0.5 bracket. A2 disperses a little more (P1 29 %),
  but cools the mantle by 49 K and loses 1.5 × 10⁹ Gt of felsic crust (−9 %).
- The suction acts on the first three cells (~300 km) of the overriding plate. In nature the
  wedge traction spreads over ~100–300 km; at ~110 km cells, back-arc extension starts within a
  cell or two of the trench.
- Supercontinents now assemble on several plates. Whether an Earth-like planet should have
  stronger single-plate assemblies (Pangaea-like P1 of 50–70 % for ~100–200 Myr) cannot be
  decided from these runs. The next levers would be #215 (heating under supercontinents) and
  the sheet recalibration of #256 (decision 1).
- The fixed-mantle sweep is short (4 seeds × 300 Myr) and cannot test dispersal, because base
  has not assembled by 300 Myr.
