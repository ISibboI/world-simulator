# #214: independent review of the results

Reviewed: `results.md`, `plan.md`, `plan-review.md`, the change `d31f380`, and the run outputs in
`agent-scratch/runs-main2`, `runs-a` and `runs-b`. I recounted the numbers with my own scripts,
straight from the CSV dumps and the log lines (`agent-scratch/eval/plog.py`, `sp.py`, `sp2.py`,
`cc.py`, `keel.py`). I did not build anything or run any simulations.

**Verdict: the numbers are right, but the main breakup conclusion is wrong.** One seed (6)
makes the whole difference. Without it, #214 does not increase continental breakups. It shifts
the breakup boundary slightly *towards* young ocean. The strength model is physically sound and
the code is correct. Fix the breakup claims in `results.md` before the PR (see "Corrections").

## Verified (reproduced independently, within rounding)

- Cell dumps:
  - continental share at s ≥ 0.95, main → 214: 39 → 25, 37 → 30, 30 → 32, 21 → 29, 17 → 26
    and 18 → 22 % (at 100/200/300/500/700/1000 Myr);
  - young ocean (`oc<50`) as a share of the weak lithosphere: 69 → 56, 67 → 59, 65 → 64,
    61 → 60, 61 → 56 and 63 → 57 %;
  - continental strength p10/50/90: 0.33/0.68/1.00 at 100 Myr and 0.14/0.67/1.00 at 1000 Myr
    (main 0.37/0.91/1.00 and 0.26/0.81/0.98);
  - start, seed 0: p10/25/50/75/90 0.37/0.52/0.74/0.98/1.00, 32 % at full strength, 23 % below
    0.5, deficit p50 0.40, keel p50 0.46;
  - deficit p50 0.34/0.07/0.04 and keel p50 0.33/0.28/0.18 at 100/500/1000 Myr;
  - 98–100 % of the full-strength continental cells have a keel ≥ 0.3, so the "full = keels"
    claim holds.
- Collision fronts: full-strength continental collision cells 13.1/10.8/7.9 % on main →
  0.6/0.7/0.7 % on 214, and 0.2–1.1 % at all later times. 94 % of main's full-strength cells at
  100 Myr are on the lower plate.
- Split counts from 200 to 1000 Myr:
  - opening breakups 106/153/96 (main/214/old sheet), other breakups 18/31/40, sheet splits
    17/6/26;
  - share of the opening boundary on young ocean 55/56/60 %;
  - splits running ≥ 90 % through continent 33/41/29 %;
  - the first 100 Myr: 22 opening breakups on main and 24 on 214.
- Log table (means over the 200/300/500/700/1000 Myr snapshots), main/214/old sheet: every row
  matches.
  - plates 19.0/22.0/20.8; largest plate 30.1/29.2/27.5 % (max 49/48/56 %);
  - continental crust masses 24.8/31.5/24.9; largest continental mass 94/93/90 %;
  - deforming area 6.0/4.4/9.3 %; crust > 50 km 3.4/5.4/3.9 %; flooded 46/48/42 %;
  - land 20.5/19.7/22.0 %; sea level 879/877/863 m; collisions 27.4/28.9/33.1 Mm;
    stacking 25/31/28 Gt/yr;
  - temperature 18.7/18.9/17.9 °C; pCO₂ 0.55/0.56/0.53 bar.
- Strength values recomputed from the code's formulas:
  - fresh belt: Te 18.1 km, 0.31 of old ocean;
  - fertile, healed: Te 36.4 km, 0.63;
  - craton: Te ≈ 98 km, capped at 1;
  - reference: the 700 °C depth of a 110 km plate, 57.9 km.

## Corrections

1. **The breakup increase is one seed.** Seed 6 of 214 has 64 of the 153 opening breakups
   (main's seed 6: 15). It has 18 of them between 900 and 1000 Myr alone, and 139 plates born
   against ~90 in the other seeds. All breakups ≥ 200 Myr per seed, as continental (≥ 90 %) /
   all:

   | | s0 | s1 | s2 | s3 | s4 | s5 | s6 | s7 |
   |---|---|---|---|---|---|---|---|---|
   | main | 5/16 | 3/10 | 0/3 | 5/21 | 3/21 | 6/24 | 13/16 | 6/13 |
   | 214 | 7/26 | 0/15 | 2/12 | 4/20 | 1/13 | 8/13 | **49/68** | 8/17 |

   Without seed 6:
   - opening breakups: 91 on main, 89 on 214;
   - all breakups: 108 vs 116 (+7 %);
   - continental-dominated breakups: 28 vs 30;
   - for opening breakups, young ocean takes **58 % on main and 67 % on 214**, belts
     (`c_orog` + `c_thick`) 24 % vs 16 %, and the ≥ 90 %-continental share is 25 % vs 19 %.

   So the headlines "breakups 45 % more frequent, mostly continental" and "continental
   breakups +60 %" are not supported. In 7 of 8 seeds the change moves breakups slightly away
   from continents. The belts' enrichment on the boundary also falls from 1.51 to 1.01: belts
   are no longer cut preferentially. The rest of the continent is now weak as well, so belts no
   longer stand out.
2. **Seed 6 is a thick-crust runaway.** Its continental area shrinks to 27 % (the start has
   40 %), land mean elevation is 2.0–2.6 km from 700 Myr on, 36–39 % of continental crust is
   > 50 km, and the deforming area is 13–14 %. Its breakup boundaries run through `c_thick` at
   s ≈ 0.06, a plateau weakened by (35/h)². Old sheet seed 6 had a plateau at 500 Myr too
   (1.8 km), but it recovered. My reading: the stiffer unified sheet does not let the plateau
   spread, (35/h)² then makes the plateau the cheapest cut, and repeated cuts and collisions
   keep it thick. That is a feedback to watch, not noise. It also produces part of the
   "thick crust 3.4 → 5.4 %" and part of the runtime cost: seed 6 is the slowest run, at
   1458 s.
3. **First 100 Myr.** "32 % through belts (main 1 %)" is misleading. Main's early breakups ran
   24 % through `c_thin`, the thin initial coasts. In total, 33 % of main's early boundary was
   continental, against 39 % on 214, so the change is small. In 214, `c_orog` in the first
   100 Myr is most of the continent (deficit p10 0.12) and is cut *less* than its area share
   (enrichment 0.76). It is not a preference for belts.
4. **Main's belt share.** The "26 %" counts `c_orog` only. On 214 the belt category is
   `c_orog` + `c_thick`. Main's `c_orog` + `c_thin` is 28.5 %, but `c_thin` is thin crust
   (s 0.59), not belts, so 26 % is the fair figure. Say so in the table note.
5. **Collision fronts.** The criterion is met by construction: the metric counts the
   lower-plate ring that `mark_lower_plate_fronts` sets to deficit 1 every step. It shows that
   the marking works. It does not show any effect on dynamics, and the runs do not show one.
6. **Supercontinent.** "One short drop to 85 % in one seed" leaves things out:
   - 214 seed 4 stays at 87–89 % from 600 to 1000 Myr, a lasting split-off of about 12 %;
   - seed 2 ends at 90 %.

   Main's two drops are deeper: 38 % (seed 0, 600 Myr) and 71 % (seed 3, 1000 Myr). So 214 is,
   if anything, *more* persistently assembled than main. Snapshots every 100 Myr cannot resolve
   a "short" drop.
7. **Runtime.** For seeds 4–7 the cost is +22 %, not +23 % (5551 s vs 4558 s). The old-sheet
   run, which has the same breakup code, is +2 % overall and −2 % on seeds 4–7. The cumulative
   breakup-analysis time explains only ~33 s of the +248 s per seed on seeds 4–7. The runtime
   cost is unresolved: it could be runner variance or seed 6.

## Missing points

- **Physical plausibility of the strengths.** The values are good:
  - a fresh belt at Te 18 km, a fertile platform at 36 km and a craton at ~98 km match the
    observed < 20–30 km, 30–50 km and 60–100 km;
  - capping cratons at old-ocean strength underrates them (observed Te is about 1.5–2× that of
    old ocean). This is acceptable for a breakup proxy;
  - normalising to the 700 °C isotherm instead of the more usual ~600 °C for oceanic Te makes
    belts ~15 % weaker relative to ocean.
- **Permanent thick-crust term.** (35/h)² does not heal. England & Thompson justify it for tens
  of Myr after thickening, but here it applies for as long as the crust is thick. Effects:
  - a craton with 40 km crust stays at 0.77, and with 45 km at 0.60, forever;
  - 37 % of continental cells are > 35 km at 1000 Myr;
  - 14 % of the healed keel cells (k ≥ 0.5, d < 0.2) have crust > 36 km.

  This is now in the breakup proxy too, not only in the sheet, and it is part of the seed-6
  feedback. Consider fading it with time since the last thickening, or with `orogenic`.
- **Rigidity threshold of the sheet.** In the sheet only cells with s < 0.28 deform. That leaves
  out fresh 35 km belts (0.31), which are the hot, thin lithosphere where distributed continental
  deformation happens on Earth (Basin and Range, Aegean). B ∝ s⁶ turns the belt change
  0.125 → 0.31 into ~240× the viscosity, and ~2.5⁶ for thickened belts. The threshold was set
  on the old ×0.5 scale and has not been re-derived for the new one. The deforming area falls
  from 6.0 to 4.4 %.
- **Keel decay is partly a tracer artefact.** `craton` is weighted by crust mass in
  `add_crystalline`, the sheet `Mixture`, stretching and gap healing. Arc crust and stacked
  crust (keel 0 or low) therefore dilute a *mantle* property of the receiver. The keel median
  falls from 0.46 to 0.18. The full-strength threshold is k ≈ 0.36 at d = 0, so cratonic area
  shrinks steadily: the full-strength share peaks at 32 % at 300 Myr and falls to 22 % at
  1000 Myr. Over 4.0 → 3.0 Ga this runs against cratonisation. It is stated as a limitation,
  but the cause (mass weighting) is not.
- **Same tracer value, very different strength.** A sample on a full keel that is one-third
  reworked has full strength. The same deficit without a keel gives 0.52. Mixing linear tracers
  through a strongly nonlinear Te creates sharp strength steps at k ≈ 0.36, which is the
  generator's nucleus radius (1/e).

## Code check

No bug that changes the results:
- `craton` is mixed everywhere that `orogenic` is: `mix_orogeny`, `add_crystalline`, sheet
  `Mixture`, `stretch_rift_marking` and `heal_gap`. It is cleared on oceanic samples.
- The initial field matches `te.py`.
- The `sheet_strength` unification and the `log_split_boundary` categories are consistent.

Minor issues:
- The determinism checks (`matching.rs` ~l. 600, `sheet.rs` ~l. 2080) do not compare `craton`.
- The `history/codec.rs` comment and the `strength.rs` module doc call channel 7 the
  "thick-crust term", but it stores the whole continental term.
- The viewer cannot show the keel, because `craton` is not in `CellInfo`.
- The persisted "Show" index shifts: the old 4 (Orogenic) now means Rift fabric.
- `realistic.rs:602` uses `orogenic` for relief, so the initial young belts (d ≈ 1) and the
  marked lower-plate rings render rugged without any mountains.
- `mark_lower_plate_fronts` re-marks the ring on every step of a collision. That is intended,
  but it puts deficit 1 into all crust that is later stacked from the lower plate.

## Suggested next steps

Rewrite the breakup bullets and the criteria table using the per-seed numbers above. Report the
means with and without seed 6, and describe seed 6 as a plateau runaway case. Before calling the
breakup criterion "not met because of the grid", look at seed 6 with the viewer or the dumps
(700–1000 Myr). If more runs are planned, 16 seeds would separate the effect from single-seed
episodes.
