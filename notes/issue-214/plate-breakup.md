# Plate breakup: how it works, why large plates persist, and the "cushion" hypothesis

Investigation for #214 (no PR, nothing here is meant for merge). Barren preset, epoch-0 start,
6 subdivisions (~110 km cells). Project goal: an Earth-like planet, not Earth; grid artefacts
are accepted and named.

**Short answer**

- The rim preference is real. On plates of ≥ 15 % of the sphere, 62–67 % of the cells of a new
  stress-breakup boundary lie within 3 cells of the plate's existing boundary, where only
  19–20 % of the plate's area is. Such a plate loses a median 3.5 % of itself per breakup
  (0.6–0.75 % of the sphere). No breakup in 16 baseline runs cut such a plate into parts of
  ≥ 25 %.
- **The cushion is not what keeps large plates** (not supported in any of these runs). With
  the rim option removed (both parts ≥ 10 % or ≥ 25 % of the plate; rim at full strength; rim
  sections barred), on main and on #256, the largest plate changes by −2.3 to +6.2 points,
  none significant; each comparison excludes a shrink of more than about 4–8 points. Large
  plates then simply break less often, not deeper.
- Interiors do not break instead because they are far from breaking. The most overloaded
  section that leaves ≥ 25 % of a large plate on both sides carries a median **13–16 % of its
  strength**, also when it is routed along the weakest lithosphere within 8 cells, and exceeds
  its strength in 0.6–2.6 % of the analyses.
- **The sheet's weak edges are not a cushion either.** With the loads of rigid plates the same
  sections are overloaded by a median factor of 1.00–1.01 more (1.10 for plates ≥ 30 % on
  main). Runs with fully rigid plates do not have smaller largest plates.
- Large plates persist because (1) the loads that reach a plate interior are a small fraction
  of its strength, (2) sutures merge plates 0.8–0.9 times per 100 Myr while nothing cuts a
  large plate into large parts, and (3) no load in the model pulls a continent-bearing,
  overriding plate apart.
- Persistence differs between seeds: on #256 and in three of eight main seeds one plate keeps
  most of the continental crust for hundreds of Myr; in the other main seeds it is shared
  among plates most of the time.

## 1. Runs and method

| label | source | what |
|---|---|---|
| main-base | `agent/plate-breakup` 236f851 (main 220da09 + diagnostics) | reference; bit-identical to main (state hash checked over 60 Myr) |
| b214-base | local `plate-breakup-214` 3c002a0 (`agent/issue-214` 2306496 + the same commit) | #256 |
| \*-rimstrong | `--set breakup.rim_strong=3` | lithosphere within 3 cells of an existing plate boundary counts as strength 1 in the breakup analysis (removes the *weak* rim, keeps the loads) |
| \*-rimbar | `--set breakup.rim_bar=3` | sections with more than half of their cells within 3 cells of an existing boundary do not count (for narrow plates: within a third of the plate's depth) |
| \*-minpart | `--set breakup.min_part=0.25` | both parts of a breakup must be ≥ 25 % of the plate (removes the rim option entirely) |
| \*-minpart10 | `--set breakup.min_part=0.1` | the same with ≥ 10 %. **Added after the first look** (section 5 showed sustained overloads of sections that cut off 10–25 %); prediction stated before the run: if the rim break shadows them, the largest plate shrinks. Same test, one batch of 8 seeds |
| \*-probe2 | baseline with a second probe | bit-identical to \*-base (state hashes equal); adds the refined interior cuts of section 5 |
| \*-rigid | `--set sheet.rigid_viscosity=0` | all plates rigid (no deforming sheet; the breakup analysis still runs) |

All: seeds 0–7, `--duration 1000 --snapshot-interval 100 --cell-dump --set breakup.probe=1`,
`RUST_LOG=info,breakup_probe=debug,split_boundary=debug`, via `runs` (GitHub runners).
`rim_strong` and `rim_bar` only push the cut about 3 cells inward (the piece stays at 5–12 %
of a large parent); `rim_strong` also strengthens the two ends of every section. Only the two
`min_part` variants remove the option of a small rim piece.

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

Scripts: [probe.py](probe.py), [probe2.py](probe2.py), [events.py](events.py). Full outputs:
[baselines](plate-breakup-base.txt), [variants on main](plate-breakup-variants-main.txt),
[variants on #256](plate-breakup-variants-214.txt), [min_part = 0.1](plate-breakup-minpart10.txt),
[refined interior cuts](plate-breakup-cuts.txt).

An independent agent re-derived the tables from the raw logs with its own parser. All numbers
reproduced; its corrections (two per-breakup averages described as per-cell, the limits of the
interior search, statements stronger than 8 seeds support) are worked into this note.

**Statistics.** Unit: the seed. Outcome: per-seed time mean over 200–1000 Myr (80 samples).
Test, fixed before the runs: Mann–Whitney U, exact, two-sided, variant against its baseline
(8 vs 8). Secondary: Wilcoxon signed-rank on the per-seed pairs (the seeds share their start,
but diverge chaotically, so pairing is weak). Ten variant comparisons were made for each
outcome; no correction is applied, so a single p ≈ 0.05 is not evidence. **No seeds were added
after the first look**; there is one batch of 8 seeds per run (one variant was added, see the
table). With a per-seed s.d. of 5–6 points the standard error of a difference is 2–3 points:
the 95 % intervals of the single comparisons exclude shrinks of the largest plate beyond about
4–8 points, and a true effect would need ~8–10 points to be detected with 80 % power. Smaller
effects are not excluded. Analyses within a seed are not independent; shares "of the analyses"
are descriptive.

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
| Loads are edge loads, and slab pull acts only on the subducting plate | A continent-bearing plate is mostly an overriding plate. What reaches its interior is ridge push and drag: ridge push 3e12 N/m against 0.63–1 × 5e13 N/m is ~0.1, and drag over ~5000 km of continent at ~1 cm/yr is of the same order. Measured: `S` inner median 0.13–0.16. The probe does not split the load into its parts, so this budget is consistent with the measurement, not shown by it. **Most likely the main cause.** |
| `F = 5e13 N/m`, at the upper end | Raises all strengths. The #51 scan showed that lowering F adds small plates but does not disperse the large one: consistent with the rim taking the breaks. |
| No progressive weakening inside rigid lithosphere | The limit analysis uses the strength of intact lithosphere. A rift that starts cannot thin and weaken the interior, because lithosphere with `s ≥ 0.28` does not strain in the sheet at all. In nature rifting is a runaway of thinning, heating and melt. |
| No trench suction / slab rollback | Nothing pulls an overriding plate towards its trenches. A supercontinent ringed by subduction is under no tension. |
| No heating under a stationary continent (#215) | No swell, no thinning, no extra plumes under the supercontinent. |
| Plume rifts are rare (0.12–0.15 per 100 Myr) | The magma weakening is local and brief (#216/#260: negligible effect). |
| Sutures merge plates, 0.8–0.9 per 100 Myr | The only process that makes plates much larger; nothing opposes it for large plates. |
| Initiation splits avoid continents by design | They break oceanic plates only. |
| One section per plate, timers restart after a break | The rim section is usually the most overloaded one, so a deeper section waits. Sections that cut 10–25 % off a large plate are overloaded for ≥ 6 Myr 46 / 17 times in 8 seeds, but requiring parts ≥ 10 % does not shrink the largest plate (section 4). Minor. |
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
  around supercontinent assembly. The gap is persistence: the plate that carries most
  continent holds 52 % (main) / 63 % (#256) of all continental crust on average over 800 Myr.
  Sebastian's framing ("Earth has no such plates") is right for the present day and for
  persistence, not for the peak size.
- **The seeds differ a lot.** Per-seed means of that share: main 81, 40, 36, 40, 48, 59, 45,
  66 %; #256 61, 82, 73, 48, 54, 87, 33, 65 %. Main seeds 1–4 spend most of the time below
  40 %, not far from present-day Earth, and main seeds 2 and 3 have a mean largest plate of
  20–21 %, like the Pacific. The persistent state is mostly #256 (not significantly different
  from main, p = 0.20–0.23) plus main seeds 0, 5 and 7.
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
| new-boundary cells within 3 cells of the old boundary: all cells / mean per breakup | 69 % / 74 % | 68 % / 73 % |
| the same on parents ≥ 15 % (share of the plate's area within 3 cells) | 67 % (20 %) | 62 % (19 %) |
| depth of the new boundary, median per breakup | 1 cell | 1 cell |
| depth of the piece (deepest cell), median (p90) | 6 (9) cells | 6 (9) cells |
| mean strength along the new boundary: all cells / mean per breakup | 0.33 / 0.28 | 0.32 / 0.28 |

By size of the parent:

| parent | n | piece / parent, median | piece / sphere, median | ≥ 25 % of the parent |
|---|---|---|---|---|
| < 5 % of the sphere | 140 / 122 | 0.33 / 0.33 | 0.58 % / 0.58 % | 74 % / 73 % |
| 5–15 % | 39 / 32 | 0.13 / 0.13 | 1.05 % / 0.94 % | 21 % / 19 % |
| ≥ 15 % | 20 / 12 | 0.036 / 0.034 | 0.63 % / 0.75 % | 0 / 0 |
| the largest plate | 6 / 6 | 0.028 / 0.035 | 0.61 % / 0.91 % | 0 / 0 |

- 70 % of all stress breakups are on plates below 5 % of the sphere. Plates of ≥ 15 % break
  20 / 12 times in 6400 seed-Myr, each time losing a piece near the minimum size (0.5 %).
- Seed 6 has a third of all breakups on both branches (65 and 67), but the breakups of
  plates ≥ 15 % are spread over the seeds (8 of 8 on main, 6 of 8 on #256).
- The rim share is partly geometry: every section ends at the boundary, and on small plates
  (< 5 %) 60 % of the plate is within 3 cells of its rim anyway. The enrichment is real only
  on large plates (62–67 % against 19–20 %).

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
| main-minpart10 | 24.8 | −2.2 | 0.88 | −2.2 ± 1.7 (0.31) |
| b214-minpart10 | 29.6 | −0.6 | 0.80 | −0.6 ± 2.0 (0.84) |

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
| main-minpart10 | 184 | 8 | 0 | 47.0 % | 95.5 % | 20.4 |
| b214-minpart10 | 157 | 4 | 0 | 62.9 % | 97.2 % | 18.8 |

- **Do the interiors of large plates then break?** No. Without the small rim piece the
  large plates break less (20 → 8 and 1 on main, 12 → 4 and 3 on #256 for parts ≥ 10 % and
  ≥ 25 %), and the pieces sit at the new minimum (median 12 % / 10 % and 24 % / 26 % of the
  parent). Cuts of a ≥ 15 % plate into parts ≥ 25 % stay at 0–2 per 6400 seed-Myr.
- **Does the largest plate shrink?** Not in any of the eight rim variants (−2.3 to +6.2
  points, Mann–Whitney p 0.13–0.88). The two clean tests give −2.2 / −0.6 (parts ≥ 10 %) and
  +6.2 / −2.3 (parts ≥ 25 %). A shrink beyond about 4–8 points is excluded per comparison; a
  smaller one is not.
- **Does the supercontinent disperse?** No. Continental crust on one plate and the largest
  connected mass do not change beyond the scatter.
- `rim_strong` and `rim_bar` halve the number of stress breakups on main (199 → 80 and 75)
  without changing the plate count beyond the scatter: initiation splits make most plates.
- Seed 0 of main-minpart10 drops from 81 % to 53 % of the continent on one plate, and the
  s.d. between seeds halves on main (15.6 → 5.7 points); #256 shows neither. One seed and one
  branch: not a result.

## 5. Why interiors do not break: section overloads (B, items 2 and 3)

Plates ≥ 15 % of the sphere, every analysis from 200 Myr (main: 6308, #256: 6427).

| | main | #256 |
|---|---|---|
| `S` of the most overloaded section: median, p90, share > 1 | 0.27, 2.37, 21 % | 0.25, 1.06, 11 % |
| piece that section would cut off, median | 1.1 % of the sphere | 1.9 % |
| `S` inner (straight level section, ≥ 25 % on both sides): median, p90, p99 | 0.13, 0.38, 1.17 | 0.14, 0.35, 0.78 |
| `S` inner > 1 / > 0.5 | 1.5 % / 6.0 % | 0.6 % / 5.0 % |
| mean strength along the inner section | 0.70 | 0.65 |
| **refined, parts ≥ 25 %**: median, p90, p99; > 1; mean strength | 0.16, 0.49, 1.41; 2.6 %; 0.65 | 0.16, 0.42, 0.89; 0.8 %; 0.61 |
| episodes of ≥ 6 Myr above 1 (seeds with one) | 13 (6) | 5 (4) |
| **refined, parts ≥ 10 %**: median, p90, p99; > 1; mean strength | 0.21, 0.89, 7.4; 8.9 %; 0.62 | 0.21, 0.62, 2.65; 3.0 %; 0.57 |
| episodes of ≥ 6 Myr above 1 (seeds with one) | 46 (8) | 17 (5) |
| plates ≥ 30 %: `S` inner median, share > 1 | 0.11, 1.1 % | 0.07, 0.06 % |

"Refined" (the probe2 runs): the 8 most overloaded level sections of each of the three
families, each rerouted along the weakest lithosphere within 8 cells (minimum cut), plume
sections included; the most overloaded result counts.

- A section through the interior of a large plate carries about an eighth of what it can
  carry, a sixth when it is routed along the weakest lithosphere nearby.
- **There is no continuous weak path through a large plate.** The rerouted sections still
  average s = 0.61–0.65, far from the 0.13–0.16 of the belts along actual breakups. Belts are
  patches at the rim and along sutures, not through-going lines, so weakening the belts
  further (#214) or lowering F cannot split a large plate. If a through-going belt existed,
  `S` would be ~4× higher and such sections would yield in the upper tenth of the analyses.
- For the typical state the loads are too small by a factor of ~3 (p90) to ~6 (median). A
  break only needs one section above 1 for 6 Myr, so the factor that matters is set by the
  upper tail: about 2–3× would make deep breaks common. These are estimates from a search
  that can still miss paths (three families, 8-cell band).
- The `S` > 1 cases concentrate in a few seeds (per-seed shares 0–6 % for parts ≥ 25 %).
- Parts of 10–25 % are overloaded for ≥ 6 Myr 46 (main) and 17 (#256) times, against 2 and 1
  actual breakups of that size: the smaller, more overloaded rim piece goes first. Requiring
  parts ≥ 10 % turns few of them into breakups (8 and 4) and does not change the largest
  plate (section 4).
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
- Mechanically it could not be a ridge-flank cushion: sea floor is rigid in the sheet (except
  where plume magma lowers its viscosity).
  Only continental belts flow, and a flowing belt still transmits the stress it carries.
- The fully rigid runs are not smaller: largest plate +7.2 (main; p = 0.050, one of ten
  uncorrected tests) and +3.5 (#256, p = 0.44). The rigid runs change much else (no sheet splits, fewer sutures,
  80 % of breakups on ridge flanks), so they only bound the effect.
- Limits of this comparison: it is made on the state the sheet produced, with the same
  boundary forces. It measures the instantaneous stress relief, not what a planet without a
  sheet would have become; the rigid runs cover that side.

## 6. Verdict on the cushion hypothesis

| claim | result |
|---|---|
| stress breakups prefer the rim | **true** on large plates: 62–67 % of the new boundary within 3 cells (19–20 % of the area); they lose 3.5 % of themselves per breakup |
| ridge flanks take ~55 % | 45–49 % by these categories; belts 36–41 % |
| a fresh belt costs as much as a ridge flank | belts are cheaper along actual breaks (0.13–0.16 vs 0.23–0.24) |
| the rim keeps interiors from breaking | **not supported**: with the small rim piece ruled out, large plates break less, not deeper, and the largest plate does not shrink (2 clean and 2 partial variants × 2 branches × 8 seeds; shrinks beyond ~4–8 points excluded). Interior sections are at 13–16 % of their strength |
| the sheet's weak edges absorb the stress | **not supported**: median relief 0–1 % (10 % for plates ≥ 30 % on main); rigid runs do not have smaller plates |

## 7. Remedies, ranked by physical justification

None is implemented here.

1. **A load that puts a supercontinent under tension.** The measurement says what is needed:
   roughly 2–3× more load on interior sections for deep breaks to become common (up to ~6×
   for the typical state), or a through-going weak zone, which does not exist now.
   - **Trench suction / slab rollback on the overriding plate.** Retreating slabs pull the
     upper plate towards the trench; this is a leading explanation for supercontinent
     dispersal by peripheral subduction (Bercovici & Long 2014, GRL 41) and for back-arc
     opening. The model has no such force: the overriding side of a trench is unloaded.
     **No issue covers it; it would be a new one.** Physical, and it would load the plates that
     now have no tension; whether it is enough is untested.
   - **Heating under a stationary supercontinent: #215** (on hold). Physical, magnitude
     debated. A rough check against the measurement: 1 km of swell over 100 km lithosphere
     adds ρ g h L ≈ 3e12 N/m, about one more ridge push, so `S` inner would go from ~0.15 to
     ~0.3 if it adds fully along the section. #215 can only work if the heating also thins the lithosphere strongly (s towards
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
4. **Lower `F`, weaker belts, rim rules.** Not recommended. #51's scan, #214 and the eight rim
   variants here show that they change where small pieces come off, not whether large plates
   break. A rule that bars rim breaks would only look physical.

Not a remedy but a measurement issue: judge dispersal by the share of continental crust on
one plate (or a similar kinematic measure), not by the largest connected mass.
