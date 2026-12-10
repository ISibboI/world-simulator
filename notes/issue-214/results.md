# #214: results

**Runs.** Barren default start, 8 seeds × 1000 Myr, `--snapshot-interval 100 --cell-dump`,
`RUST_LOG=info,split_boundary=debug,world_simulator::tectonics::breakup=debug`, GitHub runners:

| label | commit | what |
|---|---|---|
| **main** | main 5322e16 (#250, #253 merged) + the #144 diagnostic | reference |
| **214** (shipped; dirs `runs-b`) | d31f380 with main's `sheet_strength` | new breakup proxy, keel, initial field, lower-plate fronts; the deforming plates keep main's recipe |
| **unified sheet** (dirs `runs-a`) | d31f380 | as 214, but the sheet also uses the new strength — **rejected** (plateau runaway, below) |

The shipped code is bit-identical in its simulation to the `runs-b` commit (only viewer code and a
test assertion differ). Scripts: [logs.py](logs.py), [cells.py](cells.py) (`MODEL=main`
recomputes main's terms; in main its `c_thick` row is main's thinning term), [splits.py](splits.py),
[te.py](te.py). Means over seeds, ranges min–max. Weak = s < 0.75. Independent check:
[review-results.md](review-results.md) (written on the unified-sheet variant as "214"; its seed-6
finding led to rejecting that variant).

## The model in numbers

Breakup strength on one scale (old sea floor = 1): fresh mobile belt (35 km crust) 0.31, 11 Myr
ridge flank 0.33, fertile healed continent 0.63, craton (keel) 1; × (35/h)² for thick crust;
× rift fabric. At the start (seed 0): continental strength p10/25/50/75/90 =
0.37/0.52/0.74/0.98/1.00, 32 % at full strength, 23 % below 0.5.

## Weak zones and continental strength (cells.py), main → 214

| t (Myr) | young ocean share of weak | continental belts `c_orog` | fertile `c_fert` | continental cells at s ≥ 0.95 |
|---|---|---|---|---|
| 100 | 69 % → 55 % | 6 % → 31 % | – → 0.4 % | **39 % → 17 %** |
| 200 | 67 → 56 | 12 → 31 | – → 1 | 37 → 24 |
| 300 | 65 → 58 | 17 → 30 | – → 1 | 30 → 26 |
| 500 | 61 → 53 | 23 → 31 | – → 2 | 21 → 22 |
| 700 | 61 → 54 | 20 → 28 | – → 4 | 17 → 20 |
| 1000 | 63 → 52 | 13 → 22 | – → 12 | 18 → 19 |

- The start transient is gone: the initial belts make continental lithosphere ~30 % of the weak
  zones from the start. Young sea floor falls from 61–69 % to 52–58 % of the weak lithosphere.
- The full-strength continent after 500 Myr (19–22 %) is now the keels (cratons); non-cratonic
  continent no longer heals back to 1 (fertile p50 ~0.69).
- Keel p50 falls 0.46 (start) → 0.34 (100 Myr) → 0.17 (1000 Myr): no keel forms, and the mass-mixed tracer is diluted by
  crust added on top (arcs, stacking; a tracer artefact, see the review).

## Collision fronts (#144 point 2)

Continental collision-boundary cells at full strength: **13 / 11 / 8 % at 100 / 200 / 300 Myr on
main → 0.2 / 0.5 / 0.5 %** (≤ 0.5 % at all times; main 1–3 % after 500 Myr). The lower plate's
front was 96 % of them. This counts the very ring the new code marks, so it confirms the
mechanism rather than measuring an independent effect.

## Where new plate boundaries form (splits.py, stress breakups 200–1000 Myr)

| | breakups (opening + other) | young ocean | belts (`c_orog` + `c_thick`) | splits ≥ 90 % continental |
|---|---|---|---|---|
| main | 124 | 54 % | 25 % (+ 4 % thin coasts) | 33 % |
| 214 | 136 | 57 % | 28 % | 30 % |
| unified sheet | 184 | 53 % | 31 % | 43 % |
| unified sheet without seed 6 | 116 | 60 % | 21 % | 26 % |

- **Where plates break is essentially unchanged.** Ridge flanks keep ~55 % of the new boundary:
  most breakups are on oceanic plates, which break along their own weakest section, and a fresh
  belt (0.31) costs about the same as a ridge flank (0.33). Breaks through continents follow belts
  (fertile continent enrichment 0.1–0.6; full-strength continent ≤ 1 %). Grid: ridge flanks are
  1–2 cells wide and a break may wander 3 cells, so a ridge-parallel strip is cheap.
- First 100 Myr: no early pulse of breakups (16 opening vs 22 on main).
- The unified-sheet variant's "+45 % breakups" is one seed (seed 6: 64 of 153 opening
  breakups, cutting its plateau at s ≈ 0.06); without it the change is nil.

## Plates, continents, planet (logs.py), means over 200–1000 Myr

| | main | 214 | unified sheet |
|---|---|---|---|
| plates | 19.0 | 20.8 | 22.0 |
| largest plate, mean (per-seed s.e. ≈ 2.4); max | 30.1 %; 49 % | 27.5 %; 56 % | 29.2 %; 48 % |
| continental crust masses | 24.8 | 24.9 | 31.5 |
| largest continental mass | 94 % | 90 % | 93 % |
| collisions | 27 400 km | 33 100 km | 28 900 km |
| collision stacking | 25 Gt/yr | 28 Gt/yr | 31 Gt/yr |
| deforming area (≥ 10⁻¹⁶/s) | 6.0 % (100 Myr: 2.6 %) | 9.3 % (100 Myr: 12.4 %) | 4.4 % |
| crust > 50 km | 3.4 % | 3.9 % | 5.4 % (seed 6: 49 %) |
| flooded continental crust | 46 % | 42 % | 48 % |
| land | 20.5 % | 22.0 % | 19.7 % |
| sea level | 879 m | 863 m | 877 m |
| felsic mass | 1.735e10 Gt | 1.746e10 Gt | 1.735e10 Gt |
| temperature | 18.7 °C | 18.0 °C | 18.9 °C |
| pCO₂ | 0.55 bar | 0.53 bar | 0.56 bar |
| carbon closure residual | 5.5e-14 | 4.8e-14 | 6.5e-14 |
| runtime per seed (GitHub) | 1133 s | 1159 s (+2 %) | 1301 s |

- **Largest plate: not significantly changed** (27.5 vs 30.1 %, standard error ~2.4 per mean).
  The supercontinent still assembles by 300–400 Myr in every seed; dispersal episodes are as
  rare as on main (214: dips to 53–78 % in three seeds, main to 38–71 % in two). **Supercontinent dispersal
  is not improved.**
- **The deforming plates soften with the new state** (main's sheet recipe now sees the initial
  belts and the lower-plate fronts): deforming area 6.0 → 9.3 %, most at the start (12 % at
  100 Myr). Land +1.5 points, temperature −0.7 °C, pCO₂ −0.02 bar (more land to weather);
  sea level, felsic balance and carbon closure unchanged within the spread.
- **Why not the unified sheet:** with the new strength in the sheet, cratonic keels count 1
  instead of main's 0.5; with viscosity ∝ s⁶, thick crust on a healed keel (60 km: 0.34) becomes
  rigid (≥ 10²⁸ Pa·s·m), and in seed 6 a plateau grew to 49 % of the continental crust above
  50 km (land mean 2.6 km) and persisted for 400 Myr; in main and 214 the same seed's plateau
  (25 % / 31 %) collapses within ~300 Myr. Unifying needs a recalibration of the sheet (rigid
  threshold, `strong_viscosity`) on the new scale: a separate step.

## Against the success criteria (plan)

| criterion | result |
|---|---|
| breakups: young ocean well below 61 %, belts above 19 % | **not met**: 57 % / 28 % (main 54 % / 25 %) |
| continental full strength at 100 Myr well below 40 % | **met** (17 %) |
| full-strength lower-plate collision fronts well below 12–14 % | **met** (≤ 0.5 %; by construction) |
| largest plate not larger | met (27.5 vs 30.1 %, not significant) |
| no regressions in land, sea level, T, pCO₂, carbon | met (land +1.5, T −0.7 °C) |
| runtime within ~10 % | met (+2 %) |

## Grid effects

- Ridge flanks (1–2 cells) and the break's 3-cell wander make ridge-parallel cuts cheap.
- The lower plate's thrust belt (~100–150 km) is one ring of cells.
- The initial belts follow the generator's craton term (seams, coasts, peninsulas); their width
  is set by the nucleus radii, not by tectonic history.

## CI

- `the_lake_ice_drawn_is_the_temperature_models` failed after main at 220da09 (with #255) was
  merged into the branch. It passed on that main alone and on the branch alone. It still failed
  after the merge of today's main (#257, #269). Merged, seed 1 after 30
  steps has 11 lakes, all in cold places (annual -10 to -22 °C, July ≤ 0 °C), frozen in every
  month, so the test's "some frozen, some open" check had nothing open. The ice values are
  consistent with those temperatures. This is not a bug, just a seed-dependent test.
- Fix: the test now thaws every second drawn lake in the model's fields (frozen Nov–Mar, open
  otherwise) before building the cell infos. It still checks that the drawn ice is the
  model's, live and replayed, in all three seasons, but no longer depends on where the seed's
  lakes lie. Test-only accessors: `Planet::temperature_mut`, `TemperatureModel::fields_mut`.
- Merge of main (#269) on 2026-12-10: only the cell CSV columns in `src/main.rs` conflicted
  (kept `craton` and added `heat_flow` and `excess_melt`). The codec version went to 21, above
  main's 20, because the branch reuses channel 7 for the continental strength term.
