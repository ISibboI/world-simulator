# #248 results: the sea-floor age of mixed crust

Plan and design: [plan.md](plan.md); the plan review is at the end of this file.

## Answer in short

- **Fixed:** the sea floor now has its own formation age, `Crust::floor_birth`. It is mixed by
  mafic mass, so felsic or continental crust never gives the sea floor its age. The log, the
  cell dump, the crust-age map and the cell info use it.
  - Sea floor older than any oceanic crust can be is gone (0.0013% of the floor before, 0 now).
  - The oldest sea floor drops from 894 to 775 Myr (mean over seeds of the per-snapshot
    maximum), and from 1360 to 980 Myr in the worst snapshot.
  - The dynamics are unchanged: the state hashes equal main's at all 88 snapshots (8 seeds ×
    11). Subsidence, slab pull and everything else keep the thermal age.
- **But the ancient sea floor does not shrink.** ≥ 500 Myr is 0.35% of the floor on main and
  0.38% with the fixed age (scatter: [0.21, 0.50] against [0.23, 0.53]).
  - #14's "hybrid crust" (total felsic > 0.2) was mostly **not** a mixing artefact. In 79–82% of
    the ≥ 500 Myr floor the basement is mafic: the crust is old oceanic crust, and its felsic
    part is **metasediment** from burial metamorphism of the basin fill (4.7 km on average).
    #14's script counted that metasediment as felsic.
  - The mixing artefact was only the far tail: ages beyond any oceanic crust, about a fifth of
    the ≥ 500 Myr floor with a felsic basement, and 14 cell-snapshots older than possible.
- **For #14:** the relics are real old oceanic basins under thick, metamorphosed fill, so the
  #14 numbers stand: ≥ 500 Myr 0.38%, oldest trapped basin 720 Myr by region mean. "Mafic only
  (felsic ≤ 0.2)" was the wrong split. Split by the basement instead, 0.30% of the floor is
  ≥ 500 Myr.

## Diagnosis

The base run used an instrumented build (`diag/issue-248-paths`, commit ad8fd4e, not for merge).
Every sample records the operation that last set its `birth`, and the operation that made it
more than 50 Myr older than its youngest contributor. The instrumented fields are tracers only:
its state hashes equal the fix run's, and so main's.

The data: 8 seeds × 1000 Myr, barren default, snapshots every 100 Myr, 500–1000 Myr. Sea floor
is oceanic crust below sea level. Shares are of all sea floor
([`paths.py`](paths.py), [`births.py`](births.py), [`meta.py`](meta.py)).

| floor ≥ 500 Myr (0.34% of the floor), by the operation that last set `birth` | share of it |
|---|---|
| never mixed: formed at a ridge or initial ocean (`new_oceanic_crust`) | 49% |
| `sheet::Mixture` (crustal flow), gradual (no single step > 50 Myr) | 41% |
| `sheet::Mixture`, at least one step > 50 Myr older | 7% |
| `heal_gap` (youngest neighbour) | 4% |
| front absorption, rift stretching, β heating | < 0.5% |
| initial continental `birth` kept while the composition changed | 0 |

- **Older than any oceanic crust** (`birth` before −180 Myr, the oldest initial sea floor):
  14 cell-snapshots, all from `Mixture`, 0.0013% of the floor.
- **What "hybrid" was:** of the ≥ 500 Myr floor with total felsic > 0.2 (2420
  cell-snapshots), 72% has a mafic basement (felsic ≤ 0.2 once metasediment is taken off). Its
  mean metasediment is 4.7 km. These are old oceanic basins whose thick fill was metamorphosed
  (#14's trapped basins). The rest, with a felsic basement, is mostly `Mixture` (423 of 689).
- **Why mixtures age:** `Mixture` averages the thermal uplift fraction by crust mass and
  inverts it. At old ages the fraction is tiny (0.003 at 200 Myr, falling by a factor of e per
  36 Myr), so mixing in fully cooled continental lithosphere adds tens of Myr per step, down to
  the fallback, the oldest contributor's −1000. Thermally this does not matter (metres of
  elevation), but it is wrong as a sea-floor age.

## The fix

See [plan.md](plan.md#design).
- `floor_birth` is the mafic-mass-weighted mean formation time over the contributions that
  have oceanic crust. It is mixed by:
  - crustal flow and front absorption (`sheet::Mixture`);
  - gap healing;
  - rift stretching;
  - plate merges;
  - crust of a lower plate stacked in collisions and distributed shortening (after the review).
- Arc, plateau, accreted and metamorphosed crust, and lateral flows of crystalline crust at
  boundaries, leave it unchanged.
- Continents have none. Oceanic-class crust without any would be left out of the age
  statistics (logged as "oceanic without ridge crust"); in all 88 snapshots its share is 0.00%.
- Why the fixed ages are slightly *older* in bulk: where two sea floors mix, the thermal
  inversion gives an age younger than the mean of the two (the cooling curve is convex), and gap
  healing takes the youngest neighbour's thermal age. `floor_birth` takes the plain mass-weighted
  mean, which is the mean formation age of the crust in the cell.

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
| oldest trapped basin, max cell, Myr (worst snapshot) | 891 (1360) | 771 (980) |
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
- **Not every source of mafic crust is mixed.** Lateral crust flows at boundaries and
  arc/plateau additions keep the receiver's formation age, and their mafic mass then counts
  with that age in later mixings. This is small, and it does not create ages older than real
  ridge crust.
- **Thermal mixing by crust mass is left as it is.** It over-ages young margins a little (see
  plan.md). It is a possible follow-up; it would change the dynamics.

## Plan review (independent agent): approve with changes

Full text: `~/tasks/issue-248/review-plan.md` (not in the repo); summary here. Adopted:
1. The wording "thermal age equals formation age for oceanic crust" now applies only to crust
   that was never mixed.
2. Crust of the lower plate stacked by collision and shortening now mixes its formation age
   (`CrustAddition::floor_birth`).
3. Lateral crust flow is documented as leaving the age unchanged.
4. Test continents get `NO_SEA_FLOOR`.
5. The cell info shows the lithosphere's age next to the sea-floor age where they differ by
   more than 10 Myr.
6. Negative thicknesses are clamped in `FloorMix`.

The review found no missed consumers and nothing broken in the viewer format.
