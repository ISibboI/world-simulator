# #248 results: the sea-floor age of mixed crust

Plan and design: [plan.md](plan.md); the plan review is at the end of this file.

## Answer in short

- **Fixed:** the sea floor now has its own formation age, `Crust::floor_birth`. It is mixed by
  mafic mass, so felsic or continental crust never gives the sea floor its age. The log, the
  cell dump, the crust-age map and the cell info use it.
  - Sea floor older than any oceanic crust can be is gone (0.0013% of the floor before, 0 now).
  - The oldest sea floor drops from 894 to 775 Myr (mean over seeds of the per-snapshot
    maximum). The oldest trapped-basin cell in the worst snapshot drops from 1366 to 980 Myr.
  - The dynamics are unchanged. The fix run's state hashes equal those of the base run at all
    88 snapshots (8 seeds × 11); the base run is main plus tracer-only fields, and a quick check
    gives main's hash. Subsidence, slab pull and everything else keep the thermal age.
- **But the ancient sea floor does not shrink.** ≥ 500 Myr is 0.35% of the floor on main and
  0.38% with the fixed age (scatter: [0.21, 0.50] against [0.23, 0.53]).
  - #14's "hybrid crust" (total felsic > 0.2) was mostly **not** a mixing artefact. In 79–82% of
    the ≥ 500 Myr floor the basement is mafic: the crust is old oceanic crust, and its felsic
    part is **metasediment** from burial metamorphism of the basin fill (5.3 km on average).
    #14's script counted that metasediment as felsic. With a cut at 0.1 or 0.3 instead of 0.2,
    68–92% of the old floor has a mafic basement, and none of it has a basement felsic
    fraction above 0.5.
  - The mixing artefact was only the far tail: the 14 cell-snapshots older than any oceanic
    crust, and the extreme maxima. In bulk, the thermal mixing made the old floor look
    *younger*, not older (see below). The floor with a felsic basement is mostly mixed margin
    crust whose oceanic part really is that old.
- **For #14:** the relics are real old oceanic basins under thick, metamorphosed fill, so the
  #14 numbers stand: ≥ 500 Myr 0.38%, oldest trapped basin 720 Myr by region mean. "Mafic only
  (felsic ≤ 0.2)" was the wrong split. Split by the basement instead, 0.30% of the floor is
  ≥ 500 Myr.

## Diagnosis

The base run used an instrumented build (local branch `diag/issue-248-paths`, commit ad8fd4e,
not pushed, not for merge). Every sample records the operation that last set its `birth`, and the
operation that made it more than 50 Myr older than its youngest contributor. The instrumented
fields are tracers only: its state hashes equal the fix run's at all snapshots, and a 20 Myr run of
seed 1 gives the same hashes as main at the branch point (cedef3e). After merging main (8561459, #239), the branch again gives main's hashes.

The data: 8 seeds × 1000 Myr, barren default, snapshots every 100 Myr, 500–1000 Myr. Sea floor
is oceanic crust below sea level. Shares in this section are pooled over all cell-snapshots
(0.34%); the results tables average per seed first (0.352%)
([`paths.py`](paths.py), [`births.py`](births.py), [`meta.py`](meta.py)).

| floor ≥ 500 Myr (0.34% of the floor), by the operation that last set `birth` | share of it |
|---|---|
| never mixed: formed at a ridge or initial ocean (`new_oceanic_crust`) | 49% |
| `sheet::Mixture` (crustal flow), gradual (no single step > 50 Myr) | 40% |
| `sheet::Mixture`, at least one step > 50 Myr older | 7% |
| `heal_gap` (youngest neighbour) | 4% |
| front absorption, rift stretching, β heating | < 0.5% |
| initial continental `birth` kept while the composition changed | 0 |

- **Older than any oceanic crust** (`birth` before −180 Myr, the oldest initial sea floor):
  14 cell-snapshots, all from `Mixture`, 0.0013% of the floor.
- **What "hybrid" was:** of the ≥ 500 Myr floor with total felsic > 0.2 (2420
  cell-snapshots), 72% has a mafic basement (felsic ≤ 0.2 once metasediment is taken off), with
  5.3 km of metasediment on average. These are old oceanic basins whose thick fill was metamorphosed
  (#14's trapped basins). The rest, with a felsic basement, is mostly `Mixture` (423 of 689).
- **How mixtures could inherit continental ages:** `Mixture` averages the thermal uplift
  fraction by crust mass and inverts it. At old ages the fraction is tiny (0.003 at 200 Myr,
  falling by a factor of e per 36 Myr), so mixing in fully cooled continental lithosphere adds
  tens of Myr per step, down to the fallback, the oldest contributor's −1000. Thermally this does
  not matter (metres of elevation), but it is wrong as a sea-floor age. In these runs it shows
  only in the 14 impossible cells: mixing among sea floors dominates, and there the inversion
  makes the result *younger* than the mean (next section). Even the 7% "aged > 50 Myr in one
  step" bucket gets older with the fixed age.

## The fix

See [plan.md](plan.md#design).
- `floor_birth` is the mafic-mass-weighted mean formation time over the contributions that
  have oceanic crust. It is mixed by:
  - crustal flow and front absorption (`sheet::Mixture`);
  - gap healing;
  - rift stretching;
  - plate merges;
  - crust of a lower plate stacked in collisions and distributed shortening (after the review);
  - lateral flows of crystalline crust at boundaries (Sebastian's follow-up on #249, test
    `crustal_flow_mixes_the_sea_floor_age`; state hashes still equal main's).
- Arc, plateau, accreted and metamorphosed crust leave it unchanged, by design (Sebastian): they
  pile young volcanics or sediment onto an existing basement, and the sea-floor age means the
  basement's ridge age, as ocean-floor age maps show it.
- Continents have none. Oceanic-class crust without any would be left out of the age
  statistics (logged as "oceanic without ridge crust"); in all 88 snapshots its share is 0.00%.
- Why the fixed ages are slightly *older* in bulk: where two sea floors mix, the thermal
  inversion gives an age younger than the mean of the two (the cooling curve is convex), and gap
  healing takes the youngest neighbour's thermal age. `floor_birth` takes the plain mass-weighted
  mean, which is the mean formation age of the crust in the cell. Cell by cell (independent
  evaluation), 285 cell-snapshots rise above 500 Myr and 18 fall below it. Of the risers, 175 are
  mixed cells (+120 Myr on average) and 46 gap-healed cells (+61 Myr). Never-mixed crust is
  unchanged (−0.3 Myr). So the ≥ 500 Myr share rises by ~7% relative, within the seed scatter.

## Results

Main uses `age` (= thermal `birth`, base run); fixed uses `floor_age` (final commit,
`agent/issue-248`). Mean of 8 seeds [bootstrap 95%], 500–1000 Myr, with #14's
[`ancient.py`](ancient.py) and [`options.py`](options.py) (`AGE_COL=floor_age` selects the new
column).

| metric | main | fixed |
|---|---|---|
| ≥ 200 Myr, % of the sea floor | 4.52 [3.16, 5.98] | 4.65 [3.30, 6.11] |
| ≥ 300 Myr, % | 1.62 [1.10, 2.23] | 1.69 [1.15, 2.30] |
| **≥ 500 Myr, %** | 0.352 [0.208, 0.496] | 0.377 [0.225, 0.530] |
| ≥ 500 Myr, total felsic ≤ 0.2 (#14's "mafic only"), % | 0.126 | 0.131 |
| ≥ 500 Myr, **basement** felsic ≤ 0.2, % | 0.288 | 0.298 |
| ≥ 500 Myr, basement felsic > 0.2, % | 0.064 | 0.079 |
| ≥ 300 Myr, total felsic ≤ 0.2, % | 1.11 | 1.13 |
| older than any oceanic crust, % | 0.0013 | 0 |
| oldest sea floor, Myr (mean of snapshot maxima) | 894 [733, 1080] | 775 [709, 829] |
| oldest trapped basin, max cell, Myr (worst snapshot) | 891 (1366) | 771 (980) |
| **oldest trapped basin, region mean, Myr** | 688 [604, 760] | 723 [630, 805] |
| trapped basins with mean age ≥ 400 Myr (count) | 6.3 | 6.9 |
| trapped seas mean age, Myr | 141 | 144 |
| oceanic sediment on floor ≥ 200 Myr, % | 44.6 | 45.7 |
| trapped water (any crust), % of the sea | 6.17 | 6.17 (unchanged: no age) |
| … in seas < 123 cells | 0.58 | 0.58 |
| sea-floor mean age (log), Myr | 62.4 | 62.9 |

Side effects:
- The state hashes are identical in all 88 snapshots, so plate count (17.5), births and deaths,
  collision length (22 000 km), felsic balance (−0.36 Gt/yr), sea level (−254 m), land, sediment
  and carbon closure (1.3 × 10⁷ mol) are the same.
- Run time: 1160 s on main against 1290 s fixed. These are different GitHub runners, and the
  same code on a third set of runners (commit b8d4bea) took 1030–1235 s, so the difference is
  runner variance.
- The tracer costs one f64 per sample and a few multiply-adds per mixing. The viewer's frame
  history gains one 2-byte channel (63 → 65 bytes per cell, format version 17).

## Caveats

- **Mean versus youngest.** A cell mixing two sea floors takes their mean age, so a mixing
  stencil smears isochrons over a few cells. This is a grid effect (#64).
- **Arc and plateau crust keep the basement's age.** The sea-floor age is the ridge age of the
  basement, as on ocean-floor age maps, so young volcanics piled on top do not rejuvenate it. In
  later mixings their mafic mass counts with the basement's age. This is small, and it does not
  create ages older than real ridge crust.
- **Ancient basins remain.** Floor of 700–980 Myr in trapped basins under ~5 km of
  metasediment is unusual for an Earth-like planet, but plausible where nothing converges.
  Whether such basins should eventually close is the #14 question.
- **Thermal mixing by crust mass is left as it is.** It over-ages young margins a little (see
  plan.md). It is a possible follow-up; it would change the dynamics.

## Plan review (independent agent): approve with changes

Full text: `~/tasks/issue-248/review-plan.md` (not in the repo); summary here. Adopted:
1. The wording "thermal age equals formation age for oceanic crust" now applies only to crust
   that was never mixed.
2. Crust of the lower plate stacked by collision and shortening now mixes its formation age
   (`CrustAddition::floor_birth`).
3. Lateral crust flow was first documented as leaving the age unchanged; it now mixes the age
   (follow-up on #249).
4. Test continents get `NO_SEA_FLOOR`.
5. The cell info shows the lithosphere's age next to the sea-floor age where they differ by
   more than 10 Myr.
6. Negative thicknesses are clamped in `FloorMix`.

The review found no missed consumers and nothing broken in the viewer format.

## Independent evaluation: sound with corrections

Full text: `~/tasks/issue-248/review-eval.md` (not in the repo). The evaluator reproduced:
- the hash identity, with the `age` and `cls` columns identical row for row;
- the ≥ 500 Myr shares, the basement split, the 14 impossible cells and the maxima;
- the explanation for the slightly older bulk ages.

Corrections adopted above:
1. The felsic-basement old floor is not a mixing artefact.
2. In bulk, mixing made the old floor younger, not older.
3. "Hashes equal main's" now rests on the base run being main plus tracer-only fields and a
   quick main check.
4. Pooled versus per-seed shares are labelled; the metasediment mean of the mafic-basement
   subset is 5.3 km; the worst-snapshot label is fixed.
5. The ~7% relative rise of the ≥ 500 Myr share is now a caveat.

# Follow-up on #249: the lithosphere's heat mixed by area

Plan and review: [plan-area.md](plan-area.md). Commit 8199474.
- `sheet::Mixture` (crustal flow, front absorption) now mixes the thermal uplift fractions by
  area (each contributor's share of a column), not by crust mass.
- The fully cooled fallback to the oldest contributor's birth is kept: any value in that range
  stands at the same depth.
- Tests: `mixtures_mix_heat_by_area` checks the 10%-continent example against the closed form,
  23.8 Myr, where crust-mass weighting gave ~35 Myr. It also checks the fallback and the cap.
- **This changes the dynamics.** The state hashes differ from main.

## Evaluation

Barren default, **16 seeds** × 1000 Myr, cell dumps every 100 Myr, 500–1000 Myr; mean over seeds
[bootstrap 95%].
- **main** is a39313b: main 8561459 plus the diagnostic `floor_age`, with main's hashes.
- **area** is 8199474.
- The first 8 seeds suggested more ancient floor, so 8 more were run (optional stopping, see
  the findings).

Tables: [area_options16.md](area_options16.md) (#14's metrics, side effects from the log) and
[area_side16.md](area_side16.md) (margins, strength, climate), from
[`ancient.py`](ancient.py), [`options.py`](options.py) and [`area.py`](area.py).

| metric | main | area | permutation p (unpaired) |
|---|---|---|---|
| ≥ 200 Myr, % of the sea floor | 4.23 [3.08, 5.35] | 4.45 [3.49, 5.64] | |
| ≥ 300 Myr, % | 1.25 [0.86, 1.65] | 1.82 [1.24, 2.53] | 0.18 (higher in 11/16 seeds) |
| ≥ 500 Myr, % | 0.27 [0.18, 0.38] | 0.46 [0.29, 0.69] | 0.10 (9/16) |
| oldest trapped basin, region mean, Myr | 682 [621, 742] | 750 [714, 786] | 0.07 (9/16) |
| oldest sea floor, Myr | 758 | 778 | |
| sea-floor mean age (log), Myr | 61.7 | 61.5 | |
| trapped water (any crust), % of the sea | 2.68 [1.91, 3.46] | 2.50 [1.96, 3.15] | |
| young margin floor (< 30 Myr, next to its continent), depth m | 5240 [5030, 5500] | 5110 [4890, 5360] | |
| transitional crust next to a continent, depth m | 4730 | 4590 | |
| young open floor (< 30 Myr), depth m | 4794 | 4799 | |
| rifted continental crust below sea level, depth m | 1280 [1130, 1450] | 1450 [1290, 1630] | |
| oceanic cells thermally > 5 Myr younger than their crust, % | 1.49 | 1.87 | |
| continental cells with strength age < 100 Myr, % | 34.3 [29.5, 39.1] | 29.9 [24.8, 34.7] | |
| continental mean strength | 0.63 | 0.66 | |
| plates (mean) | 16.7 [14.8, 18.3] | 18.6 [16.3, 21.0] | |
| births / deaths, 500–1000 Myr | 29.9 / 35.3 | 34.3 / 37.7 | |
| plate speed RMS / oceanic / continental, cm/yr | 5.64 / 5.86 / 1.50 | 5.67 / 5.78 / 1.45 | |
| collision length, km | 30 100 | 29 200 | |
| continental crust median thickness, km | 35.1 [34.0, 36.6] | 34.0 [33.5, 34.6] | |
| felsic + sediment, Gt/yr | 1.43 [0.92, 1.85] | 1.75 [1.45, 2.05] | |
| land, % | 22.7 [20.5, 24.7] | 20.3 [18.4, 22.3] | |
| sea level (dry offset), m | 900 | 941 | |
| global temperature, °C | 18.7 | 19.1 | |
| pCO₂, bar | 0.446 | 0.435 | |
| carbon closure residual at 1000 Myr, mol | 2.6 × 10⁷ | 3.1 × 10⁷ | |
| run time, s (different runners) | 1190 | 1040 | |

Findings (corrected after the independent evaluation, see below):
- **No metric changes beyond the seed scatter.** No metric reaches p < 0.05 in an unpaired
  two-sample permutation test of the per-seed means. The ~40 metrics are not corrected for
  multiple tests.
- **Evidence that the change works as coded:** more oceanic cells sit thermally younger than
  their crust, 1.49 → 1.87% (higher in 13/16 seeds, p ≈ 0.08). The effect is small.
- **Ancient sea floor: no detectable effect.** The first 8 seeds hinted at more old floor
  (≥ 500 Myr +0.37 points, oldest trapped basin +117 Myr); the next 8 did not reproduce it
  (+0.02 points, +18 Myr). The pooled p values (0.07–0.18) are inflated by this optional
  stopping, and the ≥ 500 Myr mean rests largely on one seed (seed 7 of area: 1.95%). The extra
  old passive margin in the first 8 seeds belongs to the same non-replicated signal.
- **Young margins and transitional crust:** the 130–140 m difference is noise (young margins
  p ≈ 0.46, 9/16 seeds). The sign flips between the halves.
- **Continental strength:** the weakening the plan review expected is not detected; there is no
  significant change (p ≈ 0.2).
- **Rifted continental crust sits ~170 m deeper** and continental crust is ~1 km thinner;
  land is −2.4 points and sea level +41 m. All are non-significant and mutually consistent.
- Other rows of the tables:
  - Abyssal sediment on floor older than 100 Myr (median) is 47 → 19 m (p ≈ 0.06; heavy-tailed,
    one main seed has 196 m).
  - The continental mean strain rate rises tenfold through one outlier seed (seed 3 of area);
    the median is lower.
  - Mean sea depth 4912 → 4757 m is mostly compositional: a larger ocean fraction floods more
    shallow continental crust. The oceanic-only mean changes by −32 m.
- Plates, speeds, collision length, the felsic balance, sea level, temperature, pCO₂ and carbon
  closure are all within the scatter. The run time difference is runner variance.

Caveats:
- 16 seeds cannot resolve effects of ~20–50% on the ancient-floor shares, which scatter by a
  factor of ~10 between seeds.
- **Single cooling curve:** mixing the uplift fractions linearly and inverting to an age assumes
  one cooling curve. Real mixed lithosphere re-equilibrates laterally over tens of Myr. At
  ~110 km cells this is below the resolution (#64).
- `stretch_rift` still weights its continental donors' heat by crust mass (small effect).
- `reheated` takes the latest of all contributors.

## Independent evaluation: sound with corrections, merge on physical grounds

Full text: `~/tasks/issue-248/review-eval-area.md` (not in the repo).
- The evaluator re-derived the numbers and confirmed the physics: the area-weighted mean
  conserves the contributors' integrated thermal subsidence. It recommends merging.
- Corrections adopted above:
  - the ancient-floor "tendency" did not replicate;
  - the test is named and the multiple comparisons noted;
  - the margin difference is noise;
  - the strength wording;
  - the unlisted rows;
  - the single-cooling-curve caveat.
