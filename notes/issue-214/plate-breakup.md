# Plate breakup: how it works, why large plates persist, and the "cushion" hypothesis

Investigation for #214 (no PR, nothing here is meant for merge). Barren preset, epoch-0 start,
6 subdivisions (~110 km cells). Project goal: an Earth-like planet, not Earth; grid artefacts
are accepted and named.

**Short answer**

- The rim preference is real: 74 % of the cells of a new stress-breakup boundary lie within
  3 cells of the plate's existing boundary, and a plate of ≥ 15 % of the sphere loses a median
  3.5 % of itself per breakup (0.6–0.75 % of the sphere). No breakup in 16 baseline runs cut
  such a plate into parts of ≥ 25 %.
- **The cushion is not what keeps large plates.** Three ways of removing the rim option, on
  main and on #256, leave the largest plate unchanged or larger (differences −2.3 to +6.2
  points, none significant). Interiors do not break instead, because they are not close to
  breaking: the most overloaded section that leaves ≥ 25 % of a large plate on both sides
  carries a median **13–14 % of its strength** and exceeds it in 0.6–1.5 % of the analyses.
- **The sheet's weak edges are not a cushion either.** With the loads of rigid plates the same
  sections are overloaded by a median factor of 1.00–1.01 more (1.10 for plates ≥ 30 % on
  main). Runs with fully rigid plates have larger, not smaller, largest plates.
- Large plates persist because (1) the loads that reach a plate interior are about a tenth of
  its strength, (2) sutures merge plates 0.8–0.9 times per 100 Myr while nothing splits a large
  plate, and (3) no load in the model pulls a continent-bearing, overriding plate apart.

## 1. Runs and method

| label | source | what |
|---|---|---|
| main-base | `agent/plate-breakup` 236f851 (main 220da09 + diagnostics) | reference; bit-identical to main (state hash checked over 60 Myr) |
| b214-base | local `plate-breakup-214` 3c002a0 (`agent/issue-214` 2306496 + the same commit) | #256 |
| \*-rimstrong | `--set breakup.rim_strong=3` | lithosphere within 3 cells of an existing plate boundary counts as strength 1 in the breakup analysis (removes the *weak* rim, keeps the loads) |
| \*-rimbar | `--set breakup.rim_bar=3` | sections with more than half of their cells within 3 cells of an existing boundary do not count (for narrow plates: within a third of the plate's depth) |
| \*-minpart | `--set breakup.min_part=0.25` | both parts of a breakup must be ≥ 25 % of the plate (removes the rim option entirely) |
| \*-rigid | `--set sheet.rigid_viscosity=0` | all plates rigid (no deforming sheet; the breakup analysis still runs) |

All: seeds 0–7, `--duration 1000 --snapshot-interval 100 --cell-dump --set breakup.probe=1`,
`RUST_LOG=info,breakup_probe=debug,split_boundary=debug`, via `runs` (GitHub runners).

The diagnostic commit adds four off-by-default parameters to `BreakupParams` and three log lines
(target `breakup_probe`):
- **Breakup probe**, at every stress breakup: parent and piece size, the depth of every cell of
  the new boundary (cell steps from the parent's existing boundary, within the plate) and its
  kind of lithosphere and strength, the composition of the parent and of its rim.
- **Section probe**, every analysis (2 Myr) for plates ≥ 2 % of the sphere: the overload `S` of
  the most overloaded section ("any"), of the most overloaded section that leaves ≥ 25 % of
  the plate on both sides ("inner"), and both again with the loads of a rigid plate (no
  deformation velocity in the drag and in the collision resistance).
- **Plate probe**, every 10 Myr: plate sizes, connected masses of continental-origin crust,
  share of the continental crust on the plate that carries most of it.

Scripts: [probe.py](probe.py), [events.py](events.py). Full outputs:
[baselines](plate-breakup-base.txt), [variants on main](plate-breakup-variants-main.txt),
[variants on #256](plate-breakup-variants-214.txt).

**Statistics.** Unit: the seed. Outcome: per-seed time mean over 200–1000 Myr (81 samples).
Test, fixed before the runs: Mann–Whitney U, exact, two-sided, variant against its baseline
(8 vs 8). Secondary: Wilcoxon signed-rank on the per-seed pairs (the seeds share their start,
but diverge chaotically, so pairing is weak). Eight variant comparisons were made for each
outcome; no correction is applied, so a single p ≈ 0.05 is not evidence. **No seeds were added
after the first look**; there is one batch. With a per-seed s.d. of 5–6 points the standard
error of a difference is 2–3 points, so a shrink of the largest plate by more than ~6 points
would have been seen; smaller effects are not excluded.

## 2. The breakup mechanic (A)

### How plates are born and die

Per seed and 100 Myr (baselines, 0–1000 Myr; main / #256):

| event | rate | what it does |
|---|---|---|
| subduction-initiation split (`events.rs::split_locally`) | 4.7 / 3.4 | cuts an oceanic region off along weak lithosphere; never cuts crust that resists subduction, so it never splits a continent |
| stress breakup (`breakup.rs`) | 3.2 / 2.6 | this note |
| sheet split (`sheet.rs::split_deforming_plates`) | 0.3 / 0.7 | a deforming zone between two rigid blocks becomes a boundary |
| plume rift (`breakup.rs::plume_sections`) | 0.15 / 0.12 | a magma-fed rift that propagates across the plate |
| suture (`events.rs::suture_colliding_plates`) | 0.8 / 0.9 | two plates whose collision has stalled for 30 Myr merge |
| capture of plates < 0.3 % | 0.9 / 1.0 | merged into a neighbour |
| plates consumed (subducted away) | 7.7 / 6.2 | |

### The stress breakup, step by step

1. **Loads** (`sheet.rs::cell_forces`, from the torque balance in `dynamics.rs`): basal drag
   `1e15 Pa·s/m` (×4 under continental crust) against the mantle flow; slab pull `2e13 N/m`
   at trenches on the *subducting* plate; slab resistance; ridge push `3e12 N/m`, spread over
   sea floor < 80 Myr; the potential energy of thickened crust (×2) and of plume swells; shear
   coupling at boundaries; collision and yielding resistances. The overriding side of a trench
   gets no load.
2. **Strength** (`weak_zones.rs::lithosphere_strength`): `F·s`, `F = 5e13 N/m` (the upper end
   of published values), `s` = thermal term `√(age/100 Myr)` × continental term × rift fabric,
   floor 0.05. On #256: fresh belt 0.31, ridge flank at 11 Myr 0.33, fertile continent 0.63,
   craton and old ocean 1, thick crust ×(35/h)². Plume magma lowers the opening strength to
   0.1 (#256/#260: also sliding, for a ~6 Myr pulse).
3. **Sections searched**: the level sets of the cell-step distance from three far-apart cells
   of the plate. Each must leave ≥ 0.5 % of the sphere (205 cells) on both sides. The most
   overloaded one is refined by a minimum cut of the strength within ±3 cells.
4. **Overload** `S`: rigid-plastic limit analysis. The section must carry the net torque of the
   loads on one side; `S` is that work over the dissipation at yield for the worst mechanism
   (opening, sliding, bending; closing is 3× stronger).
5. **Break**: only the plate's single most overloaded section counts. After 5 Myr with `S > 1`
   (6 Myr at the 2 Myr analysis interval) the smaller part becomes a new plate, and the timers
   of both parts restart.
6. **Plume rifts**: sections through a plume with the opening strength lowered along the whole
   section; they propagate at 50 km/Myr while overloaded.
7. **Sheet** (`sheet.rs`): viscosity `2e31·s⁶` with the sheet's own strength recipe; ≥ `1e28`
   is rigid, i.e. `s ≥ 0.28`. Oceanic lithosphere has a floor of 0.35, so **sea floor,
   including ridge flanks, is always rigid in the sheet**; undeformed continent (0.5) is rigid
   too. Only belts, thick crust, rifted and plume-heated continent deform.

### Every factor, and which way it pushes

| factor | effect on large plates |
|---|---|
| Loads are edge loads, and slab pull acts only on the subducting plate | A continent-bearing plate is mostly an overriding plate. What reaches its interior is ridge push and drag: ~3e12 N/m against a strength of 0.63–1 × 5e13 N/m, i.e. ~0.1. Measured: `S` inner median 0.13–0.14. **Main cause.** |
| `F = 5e13 N/m`, at the upper end | Raises all strengths. The #51 scan showed that lowering F adds small plates but does not disperse the large one: consistent with the rim taking the breaks. |
| No progressive weakening inside rigid lithosphere | The limit analysis uses the strength of intact lithosphere. A rift that starts cannot thin and weaken the interior, because lithosphere with `s ≥ 0.28` does not strain in the sheet at all. In nature rifting is a runaway of thinning, heating and melt. |
| No trench suction / slab rollback | Nothing pulls an overriding plate towards its trenches. A supercontinent ringed by subduction is under no tension. |
| No heating under a stationary continent (#215) | No swell, no thinning, no extra plumes under the supercontinent. |
| Plume rifts are rare (0.12–0.15 per 100 Myr) | The magma weakening is local and brief (#216/#260: negligible effect). |
| Sutures merge plates, 0.8–0.9 per 100 Myr | The only process that makes plates much larger; nothing opposes it for large plates. |
| Initiation splits avoid continents by design | They break oceanic plates only. |
| One section per plate, timers restart after a break | The rim section is always the most overloaded one, so an interior section would wait. Minor: interior sections are above 1 in ~1 % of the analyses anyway. |
| `min_area` 0.5 %, `band` 3 cells, three level-set families | Set the size and shape of the pieces (below). The search can miss a winding weak belt, so `S` inner is a lower bound of the true maximum. |
| Mantle return flow towards slab graveyards | Draws plates together; assembles the supercontinent by 300–400 Myr. |
| Continental drag ×4 | Slows continental plates. It does not shield interiors by itself. |

### Earth comparison

- **Largest plate today:** the Pacific plate, 2.5768 sr of 4π = **20.5 %** of the surface
  (Bird 2003, PB2002, doi:10.1029/2001GC000252; ~103 Mkm²). The next six are 8–11.5 % each
  (Africa, Antarctica, North America, Eurasia, Australia, South America). The per-plate
  steradians are quoted from memory of Bird's table 1; the 20 % is confirmed by secondary
  sources.
- **In the past:** reconstructions have ~10 plates at 200 Ma against 31 today, with large
  plates dominating at Pangaea time (Morra, Seton, Quevedo & Müller 2013,
  doi:10.1016/j.epsl.2013.04.020). I found no published figure for the largest plate then.
  Pangaea's continental crust alone was ~30 % of the surface, so a plate of 30–40 % for some
  tens of Myr is plausible; that is my estimate, not a sourced number.
- **Supercontinents disperse:** Pangaea assembled by ~320 Ma and started to break up at
  ~200–180 Ma; Rodinia assembled 1.1–0.9 Ga and broke up from ~0.8 Ga (Li et al. 2008,
  Precambrian Research 160; Nance, Murphy & Santosh 2014, Gondwana Research 25). Tenure
  ~100–200 Myr, cycle ~400–700 Myr.
- **Model:** largest plate 27.0 % (main) and 30.2 % (#256) on average over 200–1000 Myr,
  per-seed maxima 30–58 %; it is ≥ 30 % of the sphere 28 % / 49 % of the time.
- **So the gap is not "a plate of 30 % exists".** That is plausible for an Earth-like planet
  around supercontinent assembly. The gap is that the state persists: the plate that carries
  most continent holds 52 % (main) / 63 % (#256) of all continental crust on average for
  800 Myr. Sebastian's framing ("Earth has no such plates") is right for the present day and
  for persistence, not for the peak size.
- **Caution on "the supercontinent never disperses".** The log's measure, the largest
  connected mass of continental crust (96–97 % here), is weak: with 39 % of the sphere
  continental at 110 km cells, masses connect easily. Present-day Earth would score about
  85 % of its land by the same measure (Afro-Eurasia and the Americas joined across the
  Bering shelf, Panama and Sinai; my estimate from land areas). The share of continental
  crust on one plate is the better measure; for Earth today it is roughly a quarter (Eurasia;
  my estimate).

## 3. Where stress breakups happen (B, item 1)

Stress breakups 200–1000 Myr, 8 seeds; main / #256.

| | main | #256 |
|---|---|---|
| breakups (opening + other) | 199 (149 + 50) | 166 (128 + 38) |
| per seed | 10–65 | 4–67 |
| piece / parent, median (p10–p90) | 0.28 (0.07–0.44) | 0.28 (0.07–0.45) |
| piece / sphere, median (p90) | 0.64 % (1.44 %) | 0.62 % (1.31 %) |
| new-boundary cells within 3 cells of the old boundary | 74 % | 73 % |
| depth of the new boundary, median per breakup | 1 cell | 1 cell |
| depth of the piece (deepest cell), median (p90) | 6 (9) cells | 6 (9) cells |
| mean strength along the new boundary | 0.28 | 0.28 |

By size of the parent:

| parent | n | piece / parent, median | piece / sphere, median | ≥ 25 % of the parent |
|---|---|---|---|---|
| < 5 % of the sphere | 140 / 122 | 0.33 / 0.33 | 0.58 % / 0.58 % | 74 % / 73 % |
| 5–15 % | 39 / 32 | 0.13 / 0.13 | 1.05 % / 0.94 % | 21 % / 19 % |
| ≥ 15 % | 20 / 12 | 0.036 / 0.034 | 0.63 % / 0.75 % | 0 / 0 |
| the largest plate | 6 / 6 | 0.028 / 0.035 | 0.61 % / 0.91 % | 0 / 0 |

- 70 % of all stress breakups are on plates below 5 % of the sphere. Plates of ≥ 15 % break
  20 / 12 times in 6400 seed-Myr, each time losing a piece near the minimum size (0.5 %).
- Seed 6 has a third of all breakups on both branches (65 and 67).

Composition of the new boundary (cells of both sides; "enrichment" = share on the boundary /
share on the parent plates):

| lithosphere | main: share, enrichment, mean s | #256: share, enrichment, mean s |
|---|---|---|
| sea floor < 20 Myr | 36.8 %, 1.95, 0.23 | 32.5 %, 1.72, 0.24 |
| sea floor 20–50 Myr | 12.0 %, 0.74, 0.55 | 12.2 %, 0.67, 0.56 |
| sea floor 50–100 Myr | 5.2 %, 0.46, 0.82 | 4.6 %, 0.32, 0.82 |
| sea floor > 100 Myr | 2.7 %, 0.35, 1.00 | 3.5 %, 0.51, 1.00 |
| arc / transitional | 3.5 %, 1.01, 0.84 | 3.7 %, 0.95, 0.83 |
| continental belt (deficit ≥ 0.1) | 36.4 %, 1.53, 0.16 | 41.4 %, 1.34, 0.13 |
| continent at full strength | 0.5 %, 0.07, 0.98 | 1.4 %, 0.34, 1.00 |
| other continent | 3.0 %, 0.25, 0.63 | 0.8 %, 0.25, 0.63 |

- Ridge flanks (sea floor < 50 Myr) take 49 % (main) and 45 % (#256) of the new boundary;
  the earlier 54–57 % used the `split_boundary` categories and a different main.
- By the dominant kind per breakup: belt 49 % / 49 %, ridge flank 47 % / 43 %, interior
  continent 3 % / 2 %, interior ocean 1 % / 5 %.
- **A correction to the hypothesis:** belts along new boundaries average s = 0.16 (main) and
  0.13 (#256), not 0.31. They are thickened (×(35/h)²) and often rifted. Belts are cheaper
  than ridge flanks at 0.23–0.24, not equal.
- The rim itself is 45 % young sea floor and 32–38 % belt, so the rim is where the weak
  lithosphere is; the breaks are enriched in it only 1.3–2×.
- Grid: a ridge flank is 1–2 cells wide and the cut may wander 3 cells, so a ridge-parallel
  cut costs about a third of old lithosphere. This is accepted, and it does not matter for
  the result (section 4).

## 4. Removing the rim option (B, item 2)

Largest plate, per-seed time mean over 200–1000 Myr (% of the sphere); the test is against the
baseline of the same branch.

| run | mean (s.d.) | difference | Mann–Whitney p | paired difference ± s.e. (Wilcoxon p) |
|---|---|---|---|---|
| main-base | 27.0 (6.0) | | | |
| main-rimstrong | 30.1 | +3.1 | 0.38 | +3.1 ± 2.7 (0.38) |
| main-rimbar | 28.6 | +1.6 | 0.72 | +1.6 ± 3.0 (0.95) |
| main-minpart | 33.2 | +6.2 | 0.13 | +6.2 ± 2.3 (0.016) |
| main-rigid | 34.2 | +7.2 | 0.050 | +7.2 ± 2.8 (0.039) |
| b214-base | 30.2 (4.7) | | | |
| b214-rimstrong | 30.8 | +0.5 | 0.88 | +0.5 ± 1.2 (0.74) |
| b214-rimbar | 28.8 | −1.4 | 0.44 | −1.4 ± 1.9 (0.64) |
| b214-minpart | 28.0 | −2.3 | 0.57 | −2.3 ± 2.5 (0.38) |
| b214-rigid | 33.7 | +3.5 | 0.44 | +3.5 ± 3.8 (0.55) |

main vs #256 baselines: +3.2 points on #256, p = 0.23 (not a difference).

| run | stress breakups 200–1000 | on plates ≥ 15 % | of those into parts ≥ 25 % | most continent on one plate | largest continental mass | plates |
|---|---|---|---|---|---|---|
| main-base | 199 | 20 | 0 | 51.9 % | 96.8 % | 21.1 |
| main-rimstrong | 80 | 9 | 0 | 60.1 % | 95.0 % | 20.6 |
| main-rimbar | 75 | 5 | 0 | 56.5 % | 95.1 % | 17.9 |
| main-minpart | 93 | 1 | 0 | 65.0 % | 97.2 % | 18.9 |
| main-rigid | 135 | 11 | 2 | 65.9 % | 92.3 % | 22.3 |
| b214-base | 166 | 12 | 0 | 62.8 % | 96.0 % | 18.4 |
| b214-rimstrong | 66 | 7 | 2 | 64.4 % | 96.4 % | 15.8 |
| b214-rimbar | 128 | 6 | 0 | 58.9 % | 96.8 % | 19.7 |
| b214-minpart | 147 | 3 | 2 | 60.3 % | 95.5 % | 18.1 |
| b214-rigid | 159 | 15 | 4 | 64.6 % | 95.4 % | 22.8 |

- **Do the interiors of large plates then break?** No. Without the rim option the large
  plates simply break less (20 → 9, 5, 1 on main; 12 → 7, 6, 3 on #256). Cuts of a ≥ 15 %
  plate into parts ≥ 25 % stay at 0–2 per 6400 seed-Myr.
- **Does the largest plate shrink?** No, in none of the six rim variants. On main the
  bisect-only variant has a larger largest plate (+6.2; the pre-declared test gives p = 0.13,
  the paired one 0.016): peeling pieces off the rim limits the largest plate a little rather
  than protecting it. This is suggestive only, and #256 does not show it (−2.3).
- **Does the supercontinent disperse?** No. Continental crust on one plate and the largest
  connected mass do not change beyond the scatter.
- The rim variants halve the number of stress breakups on main (199 → 75–93) without
  changing the plate count by more than the scatter: initiation splits make most plates.

## 5. Why interiors do not break: section overloads (B, items 2 and 3)

Plates ≥ 15 % of the sphere, every analysis from 200 Myr (main: 6308, #256: 6427).

| | main | #256 |
|---|---|---|
| `S` of the most overloaded section: median, p90, share > 1 | 0.27, 2.37, 21 % | 0.25, 1.06, 11 % |
| piece that section would cut off, median | 1.1 % of the sphere | 1.9 % |
| `S` inner (≥ 25 % on both sides): median, p90, p99 | 0.13, 0.38, 1.17 | 0.14, 0.35, 0.78 |
| `S` inner > 1 / > 0.5 | 1.5 % / 6.0 % | 0.6 % / 5.0 % |
| mean strength along the inner section | 0.70 | 0.65 |
| plates ≥ 30 %: `S` inner median, share > 1 | 0.11, 1.1 % | 0.07, 0.06 % |

- A section through the interior of a large plate carries about an eighth of what it can
  carry. Its mean strength is 0.65–0.70, so even at belt strength (0.3) everywhere the median
  would be ~0.3. **Strength alone cannot close the gap**, which is what #214 and the F scan
  found; the loads are too small by a factor of 3–8.
- The number fits the force budget: ridge push (3e12 N/m) over fertile continent
  (0.63 × 5e13 N/m) is 0.1.
- Continental share makes little difference (median `S` inner 0.11–0.17 in all classes).

**The sheet (item 3).** The same search with the loads of a rigid plate, relative to the
sheet's loads:

| plates | main: any, inner (median; p10–p90) | #256: any, inner |
|---|---|---|
| 2–15 % | 1.000; 1.00–1.17 | 1.000; 1.00–1.15 |
| 15–30 % | 1.003, 1.006; 1.00–1.30 | 1.000, 1.000; 1.00–1.29 |
| ≥ 30 % | 1.10, 1.11; 1.00–1.77 | 1.02, 1.03; 1.00–1.53 |

- In at least half of the analyses the sheet changes nothing; in a tenth it lowers the
  overload by a quarter or more. With `S` inner at 0.13 this does not decide anything.
- Mechanically it could not be a ridge-flank cushion: sea floor is always rigid in the sheet.
  Only continental belts flow, and a flowing belt still transmits the stress it carries.
- The fully rigid runs agree: largest plate +7.2 (main, p = 0.050) and +3.5 (#256, p = 0.44).
  They are not smaller. The rigid runs change much else (no sheet splits, fewer sutures,
  80 % of breakups on ridge flanks), so they only bound the effect.
- Limits of this comparison: it is made on the state the sheet produced, with the same
  boundary forces. It measures the instantaneous stress relief, not what a planet without a
  sheet would have become; the rigid runs cover that side.

## 6. Verdict on the cushion hypothesis

| claim | result |
|---|---|
| stress breakups prefer the rim | **true**: 73–74 % of the new boundary within 3 cells; large plates lose 3.5 % of themselves |
| ridge flanks take ~55 % | 45–49 % by these categories; belts 36–41 % |
| a fresh belt costs as much as a ridge flank | belts are cheaper along actual breaks (0.13–0.16 vs 0.23–0.24) |
| the rim keeps interiors from breaking | **false**: with the rim option removed, interiors still do not break and the largest plate does not shrink (6 variants × 8 seeds) |
| the sheet's weak edges absorb the stress | **false**: median relief 0–1 % (10 % for plates ≥ 30 % on main); rigid runs have larger plates |

## 7. Remedies, ranked by physical justification

None is implemented here.

1. **A load that puts a supercontinent under tension.** The measurement says what is needed:
   3–8× more load on interior sections, or the same with much weaker lithosphere there.
   - **Trench suction / slab rollback on the overriding plate.** Retreating slabs pull the
     upper plate towards the trench; this is a leading explanation for supercontinent
     dispersal by peripheral subduction (Bercovici & Long 2014, GRL 41) and for back-arc
     opening. The model has no such force: the overriding side of a trench is unloaded.
     **No issue covers it; it would be a new one.** Physical, and it acts exactly where the
     model lacks tension.
   - **Heating under a stationary supercontinent: #215** (on hold). Physical, magnitude
     debated. A rough check against the measurement: 1 km of swell over 100 km lithosphere
     adds ρ g h L ≈ 3e12 N/m, about one more ridge push, so `S` inner would go from ~0.13 to
     ~0.25. #215 can only work if the heating also thins the lithosphere strongly (s towards
     0.1–0.2) or feeds plume rifts. Its energy balance should be checked against this number
     before any code.
2. **Rifting as a runaway, not a one-shot yield test.** A section that is loaded below its
   intact strength still stretches slowly in nature, thins, heats and weakens (McKenzie
   1978; Buck 2006). In the model lithosphere with sheet strength ≥ 0.28 is rigid, so
   continental interiors cannot start that process. This is the sheet recalibration listed
   as decision 1 of PR #256; it needs care (the unified-sheet variant produced a plateau
   runaway) and is closer to calibration than item 1.
3. **Plume rifts.** Physical and already present, but rare; #216/#260 showed that more melt
   weakening does not help. They would matter more with item 1 (a plume under a
   supercontinent in tension).
4. **Lower `F`, weaker belts, rim rules.** Not recommended. #51's scan, #214 and the six
   variants here show that they change where small pieces come off, not whether large plates
   break. A rule that bars rim breaks would only look physical.

Not a remedy but a measurement issue: judge dispersal by the share of continental crust on
one plate (or a similar kinematic measure), not by the largest connected mass.
