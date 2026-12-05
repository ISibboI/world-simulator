# #14 options, round 2: plan (2026-12-05)

Sebastian: "For 14, test 2 and 3 and compare."
- Option 2 = **B-squeeze**: a different closing outcome plus a less arbitrary trigger.
- Option 3 = **invasion**.
- References: A (main a31efb0) and B (rule, 53f1305), reused. Their code paths are unchanged
  (mode 0 = main's hash; mode 1 to be checked by hash on a short run).

## Squeeze outcome (modes 4–6)

As B's closure:
- the basement is underthrust (subducted, with its altered-crust carbon);
- the sediment and metasediment are stacked onto the rim as a wedge (accretion books);
- arc crust is added on the rim.

Then, instead of new oceanic crust, the emptied samples are filled from the rim inwards. Each
takes a share of its neighbours that hold crust: the existing mass-conserving `heal_gap` share,
now `neighbour_share`, carrying carbon, cohort and carbonate. The filled crust is marked as a
suture (orogeny) where it is continental. Samples that no crust reaches get new oceanic crust
(counted).

The basin disappears as sea floor. Grid caveat: the plate cannot shrink, so the rim's crust is
spread and thinned over the area instead of thickened.

## Triggers

- **S-age (mode 4):** B's rule (below the threshold, mean age ≥ 300 Myr, compression gate) with
  the squeeze outcome. This separates the outcome from the trigger.
- **S-load (mode 5):** a basin below the threshold closes with the hazard
  `(fill / metamorphic_depth)² / load_time`.
  - Fill = mean bulk sediment plus metasediment; `metamorphic_depth` = 11 km (existing).
  - One new parameter, `load_time` = 100 Myr: the mean life of a basin whose fill is as thick as
    the depth of burial metamorphism. Earth's trapped basins with 10–20 km fill are < ~200 Myr
    old.
  - The square stands for the load and the blanket both growing with the fill (Cloetingh 1989;
    Regenauer-Lieb 2001).
  - There is no compression gate: it passed ~90% of basins anyway.
  - It still acts as a clock wherever fill grows steadily with age; this will be measured (age
    vs fill at firing).
- **Invasion (mode 6):** trapped basins of any size up to 5% of the surface, with old margin
  cells (next to the plate's continental crust) within `invasion_reach` (1500 km, existing) of a
  trench of any plate.
  - Hazard per margin cell: the existing `invasion_hazard(age)` × margin length (100 Myr per
    1000 km of fully mature ≥ 180 Myr margin).
  - Below the threshold: the closure with the squeeze outcome (variant `basin.refill=1`: B's
    refill).
  - Above it: a real initiation split at the margin cell (`start_margin_subduction`).
  - Logged: how many basins and old cells are within reach and how many not.

## Runs

8 seeds × 1000 Myr, barren, cell dumps every 100 Myr, `--placement github`:
- S-age (mode 4), S-load (mode 5), Inv (mode 6), Inv-refill (mode 6, refill).

## Metrics

As round 1, plus:
- the trapped-sea area (it should shrink for squeeze);
- unfilled cells;
- firings by age and fill (clock test);
- invasion reach;
- the collision length re-check (B 33k vs A 22k km);
- the carbon closure residual.

## Tests

A squeeze keeps the ledger and the altered carbon closed and leaves no oceanic crust; mode 0
gives the same hash.
