# #14: closing trapped basins, comparing the options (2026-12-05)

Sebastian (2026-12-05): "Measure these options and report if 2 is really that good."

- **Option 2 (C):** a force-based trigger, executed by burial below the piece threshold.
- **Option 3 (B):** a rule.
- **D:** the force trigger, with small basins subducting as real slabs.

Plan: [options-plan.md](options-plan.md). The plan review (approve with changes) is summarised
below. Prototype code: `src/tectonics/basins.rs`, behind `--set basin.*`. It is off by default
(mode 0 gives the same state hash as main).

## Answer in short

**Option 2 is not that good.** The section/strength analysis of the breakup is a sound force
balance. Applied to trapped basins, though, it does not pick out old, loaded basins:

- The resistance is the section that has to cross the whole plate, not the basin's margin.
- The driving work comes from the plate's own loads, not from the basin.

With the model's lithosphere strength (F = 5 × 10¹³ N/m), C fired **3.6 times per seed in
1000 Myr**. Those firings hit 1–2-cell specks with a mean age of 18 Myr, and **no** basin older
than 300 Myr. The ancient-floor metrics are unchanged from the baseline.

Making it fire needs a weaker lithosphere for basins only. At 1 × 10¹³ N/m (C-weak), it fires
~400 times per seed, still mostly on young specks (mean age 29 Myr). That reaches only about
half of what the rule does, at the cost of a second strength for the same lithosphere.

**The rule (B) meets the ≥ 500 Myr target** (0.35% → 0.04% of the sea floor). The oldest trapped
basin is 330 Myr old by its mean age. Its oldest cell is still ~510 Myr old, because larger
basins are untouched. Side effects stay within the seed scatter.

D behaves like C, because its trigger is the same.

## Method

### Runs

- 8 seeds × 1000 Myr, barren default, `--snapshot-interval 100 --cell-dump`.
- Analysis over 500–1000 Myr with [`ancient.py`](ancient.py), which now also records trapped seas.
- Summary with [`options.py`](options.py): per-seed means, then the mean over seeds with a
  bootstrap 95% interval in brackets.
- Force diagnostics from the debug lines (`RUST_LOG=info,basins=debug`) with [`cdiag.py`](cdiag.py).

| run | setting | request |
|---|---|---|
| A | main a31efb0 | r1205-122638-4133 |
| B | `basin.mode=1` | r1205-123741-e7c5 |
| C-diag | `basin.mode=2 basin.overload=1e9` (analyses only; state hash = A), 4 seeds | r1205-123741-8692 |
| C | `basin.mode=2` | r1205-130007-fed0 |
| D | `basin.mode=3` | r1205-130007-8806 |
| C-weak | `basin.mode=2 basin.strength_factor=0.2` (F = 1 × 10¹³ N/m for basin sections) | r1205-130007-337a |
| C-full | `basin.mode=2 basin.large=1` (also initiates at basins ≥ the threshold), 4 seeds | r1205-130007-59b3 |

All variants use the same commit, 53f1305. The outputs are in `~/tasks/issue-14/runs/` on tktie.

### Trapped basins and the threshold

A trapped basin is a set of connected sea-floor cells of one plate (oceanic basement under the
sea) that is either:
- enclosed: it has no cell next to another plate; or
- marginal: at least half of its rim is the plate's own non-oceanic crust.

It must also be smaller than 5% of the surface.

**Erratum to the 11-27 note:** the piece threshold in the code is
`events.min_subducting_area` = **0.3%** of the surface, ~123 cells. It is not 0.6% / ~250 cells.
Regions below it are no initiation candidates at all.

### Shared closure (B, C, C-weak, C-full)

The closure stands in for a slab the grid cannot resolve, and uses the trench's books:
- The basin's basement is underthrust into the mantle. It is booked as subducted oceanic crust,
  and its altered-crust carbon goes to the slab.
- Its sediment and metasediment are scraped off and stacked onto the rim as an accretionary
  wedge, booked as trench accretion. The carbonate goes to the wedge as at trenches, and so does
  the marble.
- Arc crust is added to the rim: `arc_crust_per_subduction` per consumed sample, as at trenches.
- The basin's area is refilled with new oceanic crust, booked as new sea floor.

The refill is needed because, on a fixed grid, a plate interior cannot shrink without motion.
On Earth, small basins close by trench rollback with back-arc spreading behind it (Calabria and
the Tyrrhenian; the Hellenic arc and the Aegean). This is therefore **rejuvenation in place**,
not a loss of area: the trapped-sea area stays the same, and the same place can close again
later.

Only sea floor is closed. Basins filled to land are left alone. A unit test checks that a closure
keeps the crust-mass ledger closed and books the altered carbon.

### Triggers

- **B (rule):** a trapped basin below the threshold closes if its mean age is at least 300 Myr
  and the plate's loads compress it. Compression means that the closing motion at its centre
  does positive work for at least one of the six sections. Because it takes the best of six
  directions, 86–91% of trapped basins count as compressed: **B is effectively an age rule.**
- **C (force):** the basin closes if the overload is at least 1 for 5 Myr (the breakup's
  localisation time). For six great circles through the basin's centre:
  - Side A is the plate's cells on one side, outside the basin.
  - The loads are the breakup loads (the net torque of the plate removed), plus the push of the
    basin's cooled lithosphere on its rim. That push is the ridge-push force of its age, ≤ 3.3 ×
    10¹² N/m at 80 Myr and older, scaled by how much of the depression its fill leaves open.
  - The strength is the breakup's, with closing costing 3 · F · s. `s` is
    `lithosphere_strength`, so inherited orogenic and rift weakness and plume heating are
    included.
  - At the basin's cells, `s` is lowered by the thermal blanket of the fill:
    `1 − fill / 50 km`, about 0.8 for 9 km of fill. A margin edge takes the mean of its two
    cells, and the rim cell keeps its own strength, so the margin weakens by only ~10%.
  - The overload is the breakup's limit analysis on the best of the six sections.
  - Basins at or above the threshold initiate subduction at their margin (C-full only).
- **D:** C's trigger. Below the threshold, the basin is split off as a plate of its own that
  subducts below its rim (`min_subducting_area` lowered to 0 for that split).

## Results (500–1000 Myr, mean over seeds [95% interval])

The full table, with all metrics and variants, is in [options-table.md](options-table.md).
The key rows:

| metric | A main | B rule | C force | D force + slabs | C-weak (F/5) | target |
|---|---|---|---|---|---|---|
| sea floor ≥ 200 Myr, % | 4.5 [3.2, 6.0] | 3.9 [2.4, 5.7] | 6.7 [5.0, 8.4] | 5.5 [3.7, 7.7] | 5.2 [3.3, 7.3] | (plausible) |
| sea floor ≥ 300 Myr, % | 1.6 [1.1, 2.2] | 0.89 [0.42, 1.6] | 2.1 [1.4, 2.8] | 1.8 [1.1, 2.7] | 1.3 [0.8, 2.1] | |
| **sea floor ≥ 500 Myr, %** | **0.35** [0.21, 0.49] | **0.040** [0.018, 0.063] | 0.28 [0.17, 0.40] | 0.37 [0.20, 0.52] | 0.20 [0.09, 0.34] | ≤ 0.1 |
| **oldest trapped basin, region mean, Myr** | **690** [600, 760] | **330** [280, 410] | 700 [580, 830] | 830 [610, 1120] | 630 [510, 740] | ≤ ~400 |
| oldest trapped basin, oldest cell, Myr | 890 [730, 1060] | 510 [440, 600] | 970 | 1040 | 700 | |
| … in the worst snapshot of a seed, Myr | 1360 | 670 | 1430 | 1490 | 1040 | |
| trapped basins with mean age ≥ 400 Myr (count) | 6.3 | 0.25 | 5.7 | 6.1 | 4.3 | 0 |
| trapped seas, % of the sea floor (area) | 8.2 [6.5, 9.9] | 7.2 [5.2, 9.2] | 8.3 | 7.1 | 9.0 | |
| trapped seas, mean age, Myr | 141 | 105 | 136 | 138 | 120 | |
| trapped floor ≥ 300 Myr, % of the sea floor | 1.0 | 0.48 | 0.89 | 0.86 | 0.66 | |
| oceanic sediment on floor ≥ 200 Myr, % | 45 [39, 51] | 32 [27, 38] | 44 | 45 | 40 | |
| abyssal floor > 100 Myr, median bulk sediment, m | 480 [140, 980] | 210 [150, 260] | 210 | 250 | 190 | |
| trigger fired per seed (0–1000 Myr) | – | 99 | 3.6 | 4.0 | 395 | |
| cells closed per seed, 500–1000 Myr | – | 394 | 8 | 0 (2.9 slabs) | 1230 | |

Side effects (same runs):

| metric | A | B | C | D | C-weak |
|---|---|---|---|---|---|
| plates (mean) | 17.5 | 17.9 | 17.8 | 18.8 | 16.9 |
| births / deaths, 500–1000 Myr | 30 / 35 | 29 / 39 | 34 / 38 | 32 / 36 | 31 / 37 |
| collision length, km (mean) | 22 000 [12 000, 32 000] | 33 000 [16 000, 54 000] | 21 000 | 20 000 | 26 000 |
| land, % | 28.8 | 30.1 | 29.4 | 29.1 | 29.1 |
| sea level (dry offset), m | −254 | −293 | −263 | −235 | −237 |
| sediment part of the sea level at 1000 Myr, m (slope per 100 Myr) | 228 (+9) | 204 (+6) | 223 (+9) | 234 (+12) | 241 (+10) |
| felsic + sediment, Gt/yr | −0.36 [−1.6, 0.6] | −0.72 [−2.1, 0.5] | −0.16 | −0.04 | −0.25 |
| carbon closure residual at 1000 Myr, mol (books ~10²⁰ mol) | 1.3e7 | 2.5e7 | 2.3e7 | 2.3e7 | 2.4e7 |
| basin analysis, s per run | – | 37 | 61 | 45 | 47 |
| run time, s | 1130 | 1100 | 1480* | 1140 | 1250 |

\* The run time varies between GitHub runners. The basin analysis itself costs 40–60 s per run
(~4%).

### Baseline (A): is #14 still as bad?

Yes. After #217–#239, the measurements are:
- 4.5% of the sea floor is ≥ 200 Myr old (5.9% on 11-27);
- 1.6% is ≥ 300 Myr;
- **0.35% is ≥ 500 Myr**, against a target of 0.1%.

The oldest trapped basin averages 690 Myr (region mean), and its oldest cells are ~900 Myr old.
Old floor holds 45% of the oceanic sediment. Nothing has changed since 11-27, within the scatter.

### C: what the force trigger does

**Over all analyses of trapped basins** (C-diag, 4 seeds, 500–1000 Myr, 54 000 analyses):
- The median overload is 0.056. 0.3% of analyses reach 1, and for the old ones (≥ 300 Myr)
  it is 0.03%.
- **Dominant input: the plate's loads.** They give a median 100% of the work. The basin's push
  gives ~0%: at ≤ 3 × 10¹² N/m along a short margin, it is small next to the torque of the
  plate's slab pull, drag and ridge push.
- **Dominant resistance: the section through the rest of the plate.** The basin's margin carries
  only 3% of the dissipation for basins below the threshold and 30% above it. Sediment
  blanketing and inherited weakness at the margin therefore barely matter.
  - This follows from how the section is built (side A is half the plate, cut by a great circle),
    not from a measurement of the alternatives. A localised, closed-loop section was not tested.
  - The breakup runs first in the same step, with the same loads and strength. Any whole-plate
    section with an overload ≥ 1 has usually already split the plate, so C adds little beyond
    the breakup.
  - The margin-only bound below shows that a localised section would not pick out old basins
    either.
- **It does not prefer old or loaded basins.** The rank correlations of the overload are
  −0.15 with age, −0.09 with fill and −0.16 with size. A likely explanation, not measured here:
  old basins sit inside large continental plates with low loads.

**The strength at which it would fire:**
- At F = 2.3 × 10¹² N/m, 50% of the old small basins would fire, and so would ~55% of the young
  ones (their 50% point is 3.0 × 10¹²).
- That is 20× below the model's strength (5 × 10¹³) and below the 1 × 10¹³–1 × 10¹⁴ range for
  old lithosphere. It is even below the 3 × 10¹² N/m that the model needs to start a thrust at
  an existing boundary (`initiation_resistance`).

**Margin-only criterion:** the work of the loads over the dissipation at the margin alone, as
an upper bound if the rest of the plate gave way. Its median is 1.8 for all basins and 1.5 for
old ones. It would close most basins, young and old alike, and still does not discriminate by
age.

**Firings in C** (8 seeds, 0–1000 Myr): 29 in total, at a mean overload of 2.9. They hit young
specks: mean age 18 Myr, median 2 cells, not old trapped floor. D's 32 firings were young specks
too (mean 47 Myr, median 1 cell). C-full fired no initiation at any
basin at or above the threshold: the overload never stayed above 1 there (C-diag maximum 0.65).

**C-weak** (F = 1 × 10¹³ N/m, the low end of the plausible range, for basin sections only):
- It fires 395 times per seed, again on young specks (mean age 29 Myr, median 1 cell).
- ≥ 500 Myr floor: 0.35 → 0.20% (the intervals overlap). The oldest trapped basin is 630 Myr.
- Neither target is reached, and much of the closing is spent rejuvenating floor that is
  already young.

**Is C better than B's rule, or the same thing with more parameters?** Neither. With the
model's own strength, it does nothing to the defect. Tuned to fire, it closes the wrong basins.
The parameter that decides everything is the strength used for basins, so a working C is a rule
in disguise: one threshold on a weakened strength instead of one threshold on age.

### D

Same trigger, so the same rare firings: 32, of which 23 became small subducting plates and 9
splits failed. The plate count is up by ~1 (18.8 vs 17.5, within the scatter). The metrics
match A. Real small slabs could not be tested on old basins, because none of them fired.

### Seed scatter as a yardstick

C closes only ~8 cells per seed, so it is practically A on other trajectories. Yet it differs from
A by +2.2 points at ≥ 200 Myr (6.7 vs 4.5%) and +0.5 at ≥ 300 Myr. That is the trajectory
scatter between runs.
- B's ≥ 500 Myr drop (0.35 → 0.04%) is far outside it.
- B's ≥ 200 and ≥ 300 Myr changes and its collision length (33 000 vs 22 000 km) are not.
- A's abyssal sediment (480 m) is the outlier among all variants; the lower values elsewhere are
  not an effect of B.

### B: the rule

- ~100 closures per seed in 1000 Myr (~400 cells per seed over 500–1000 Myr, ~6 cells each).
  The refill is ~0.2% of the sea-floor production.
- ≥ 500 Myr: 0.35 → **0.04%** (target met).
- Trapped basins with a mean age ≥ 400 Myr: 6.3 → 0.25.
- Oldest trapped basin by region mean: 690 → **330 Myr**.
- Its oldest single cells remain ~510 Myr old (670 Myr in the worst snapshot). They sit in
  basins ≥ 123 cells, which the rule does not touch (they are initiation candidates), or in
  mixed-age basins whose mean is below 300 Myr. So the "no trapped basin older than ~400 Myr"
  target is met by region mean, not by the oldest cell.
- Sediment on old floor: 45 → 32% of the oceanic sediment. This is partly by construction: the
  closure removes the fill of old basins.
- **B meets the age target by construction:** it closes everything below the threshold that is
  older than 300 Myr. The informative numbers are what it does not reach: ≥ 300 Myr still 0.9%
  (open ocean and larger basins), and trapped-sea area unchanged (7.2 vs 8.2%, within the
  scatter), because closure here means rejuvenation.
- Repeat closures of the same place are counted in the code but not logged; not measured.
- **Side effects** are within the seed scatter:
  - plates 17.9 vs 17.5;
  - collision length 33 000 vs 22 000 km (wide interval; worth a re-check if B is pursued);
  - felsic + sediment −0.7 vs −0.4 Gt/yr;
  - sea level and its sediment part similar;
  - the carbon books close (residual 2.5 × 10⁷ mol against ~10²⁰ mol of reservoirs);
  - run time unchanged.

## Grid (#64)

Most closed basins are 1–10 cells, 110–350 km across. A slab or a rollback system that small
cannot be resolved on this grid. That is why every option needs a sub-grid stand-in: the burial
and refill of B/C, or D's microplates.

The force analysis inherits a grid issue as well. For a basin of a few cells, the margin is a few
cell edges and the section through the plate dominates. On Earth, too, a closed loop around a
small basin is not a mechanism: the plate around it has to deform. So that part is physics, not
grid.

## Verdict

- **Option 2 (with whole-plate sections, as specified) does not deliver.** With the model's own
  lithosphere strength, the force balance
  almost never closes a basin (3.6 times per seed per 1000 Myr). When it does, it closes young
  specks, not the old trapped floor. The old basins survive because nothing in the force balance
  is special about them:
  - Their negative buoyancy before a slab exists is a ~3 × 10¹² N/m push, ~2% of the margin's
    strength.
  - Sediment blanketing weakens the margin by ~10%.
  - The plate's loads, which do almost all the work, do not depend on the basin's age.
- Making it fire takes a basin-only strength 5–20× lower than the rest of the lithosphere. That
  is tuning, and even then it hits the wrong basins.
- This agrees with Earth: passive margins and trapped basins do not start subducting on their own
  (McKenzie 1977; Mueller & Phillips 1991; Stern & Gerya 2018). Basins close by subduction
  arriving from outside (rollback, invasion) or by collision. The model represents neither for
  sub-piece basins.
- **The rule (B)** reaches the ≥ 500 Myr target and removes the old trapped basins by region
  mean, with no measurable side effect.
  - It is a rule, and it meets the age target by construction.
  - On the grid, its closure means rejuvenation (rollback with back-arc spreading), not loss of
    area.
- **D** cannot be judged as a mechanism, because its trigger never fires on old basins.

## Recommendation

1. Do not pursue option 2 (or D) as specified.
2. If the relics should go, choose between:
   - **B as a documented sub-grid rule** (closest to "physical" for basins of 1–10 cells, which
     the grid cannot resolve); or
   - a physically triggered alternative that has not been measured here: **subduction invasion**
     into trapped basins from nearby trenches. It reuses the existing `invasion_waiting_time`
     hazard, extended to sub-piece basins, with B's closure. Its trigger is the existing
     trench-proximity physics, not age.
3. The basins of 123–400 cells, which B does not reach, are a hazard or split question
   (they are already initiation candidates). They are separate from these options.

## Plan review (independent agent): approve with changes

All of these were adopted:
- sea floor only;
- metasediment, marble and arc crust in the closure;
- the 5 Myr localisation timer;
- a diagnose-only C first, to find the strength needed to fire;
- the buoyancy push shrinking with fill;
- a stronger blanketing estimate;
- C-full as a separate variant, so that B and C have the same scope;
- bootstrap intervals;
- a mode-0 control (same state hash as main);
- the erratum on the threshold.

Not done:
- hidden samples under closed basins are left alone;
- one region definition for initiation and closure (the closure uses its own);
- a closed-loop section;
- `trench_sediment.record` statistics.

## Independent evaluation (independent agent): agree with changes

- The evaluator reran `options.py`; the table is byte-identical. It also reran `cdiag.py`, and
  all quoted figures reproduce.
- It recomputed B seed 2 and A seed 2 at 800 Myr from the cell CSVs with its own script. Both
  match `ancient.json`. In B, the oldest cell (488 Myr) sits in a 448-cell basin with a mean age of
  199 Myr, which confirms the "larger basins untouched" caveat.
- It found no bug in `basins.rs` that suppresses firing: units, the sign of the push, the
  closing direction, the side selection and the timer are all correct. C-diag ignores the
  timer, so the "F needed to fire" figures are conservative.
- Adopted corrections:
  - the blanket weakens the margin by ~10%, not ~20%;
  - the dominance of the whole-plate section is by construction, the breakup acts first, and a
    closed-loop section was not tested;
  - the explanations about plate loads are marked as unmeasured;
  - the young basins' fraction at 2.3 × 10¹² N/m is ~55%;
  - B's compression gate barely filters (B is an age rule);
  - the seed scatter is used as a yardstick;
  - B's sediment drop is partly by construction;
  - the verdict says "with whole-plate sections".
