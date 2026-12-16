# #273: independent evaluation of the runs (base, A, AB; A2, B)

Data: 16 seeds × 1000 Myr per variant, commit a513bdd, `agent-scratch/runs/{base,A,A2,B,AB}`.
I re-derived the numbers from the cell dumps with my own code (`cut` + numpy; scripts in
`~/tasks/issue-273/tmp/eval/`). The unit is the seed: the per-seed mean over 200–1000 Myr
(33 snapshots), compared with a paired exact sign-flip test. Goal: an Earth-like planet, not
Earth. Effects of the ~110 km grid are accepted.

## 1. Check of the provided outputs

| per-seed mean 200–1000 Myr | base | A | AB | A − base (p) | AB − base (p) |
|---|---|---|---|---|---|
| P1: continent on the plate carrying most of it (%) | 63.9 | 33.5 | 29.5 | −30.3 (1e-4), 15/16 lower | −34.3 (1e-4) |
| P2: largest plate (% of sphere) | 23.8 | 20.6 | 17.7 | −3.2 (0.027) | −6.1 (4e-4) |
| plates | 21.5 | 32.4 | 33.2 | +10.9 | +11.7 |
| mean sea-floor age, `age` column (Myr) | 90.2 | 67.3 | 65.3 | −22.9 (1e-4) | −24.9 |
| same, `floor_age` column (Myr) | 91.4 | 71.7 | 70.6 | −19.7 | −20.8 |
| median continental thickness (km) | 44.9 | 36.6 | 40.0 | −8.3 (16/16) | −4.9 |
| flooded continental crust (%) | 13.0 | 43.6 | 33.9 | +30.6 | +20.9 |
| continental-origin cells (% of sphere) | 28.8 | 35.1 | 33.5 | +6.3 | +4.7 |
| land (%) | 25.4 | 20.0 | 22.8 | −5.4 | −2.6 |
| largest connected continental mass (% of continent) | 96.1 | 86.0 | 83.5 | −10.1 | −12.6 |
| R: length of the mean unit vector of the continental cells (1 = one point, 0 = spread evenly) | 0.63 | 0.42 | 0.43 | −0.20 (16/16) | −0.20 |

- P1, P2, plate count, thickness, flooded share and sea-floor age match `plates.txt` and
  `analyse.txt` exactly.
- The split totals (base and A) match `splits.txt`.
- The log-based T_p and heat loss from `analyse.txt` match spot checks of the log lines.
- No discrepancies, with two notes on definitions:
  - **Continental area.** `analyse.txt` "continental" comes from the log: +3.6 points. The
    share of continental-origin cells is +6.3 points.
  - **Sea-floor age.** `analyse.py` uses the crust `age` column (−23 Myr). `floor_age` gives
    −20 Myr.
- The `dispersals` metric in `plates.py` (P1 above 60 %, then below 40 %) cannot register
  cycles in A: there P1 hardly ever exceeds 60 %. Its "0.06 → 0.06" does **not** mean A has no
  cycles (see section 2).

## 2. Is the dispersal real, and how does it happen?

**Base has no supercontinent cycle at all.** Ensemble means over time:

| t (Myr) | 200 | 400 | 600 | 800 | 1000 |
|---|---|---|---|---|---|
| base P1 / R / plates | 34 / 0.34 / 29 | 39 / 0.60 / 27 | 65 / 0.68 / 22 | 84 / 0.68 / 17 | 90 / 0.70 / 12 |
| A P1 / R / plates | 29 / 0.32 / 32 | 37 / 0.43 / 32 | 33 / 0.36 / 34 | 34 / 0.49 / 32 | 35 / 0.45 / 34 |

- In base, a supercontinent assembles at 300–500 Myr and never breaks again. P1 ratchets
  towards 100 %, the plate count falls from 30 to 12, and R saturates at ~0.7. The snapshots
  show it: seeds 3, 7 and 11 each end with one round, high (plateau) supercontinent on a single
  plate.
- So base is non-stationary, and any 200–1000 Myr mean depends on the window.
- A is stationary from ~300 Myr on.

**The dispersal is real, but partly a matter of how the continent is labelled.**
- Part of the P1 drop is mechanical: more plates (32 vs 21.5) cut the same continent into more
  pieces.
- The geographic measure confirms real separation. R falls in 16 of 16 seeds (0.63 → 0.42),
  and the share of time with R < 0.35 rises from 4 % to 27 % (AB 24 %).
- The continental mass mostly stays touching, though: the largest connected mass is still
  86 % (base 96 %), including 1-cell shelf links at this grid.
- So A gives a sprawling assemblage of continents on several plates, partly flooded, more than
  separate continents across open oceans.

**Assembly still happens: weak cycles, not permanent dispersal.**
- R oscillates in A. Seed 3: 0.37 → 0.16 → 0.58 → 0.28. Seed 7: 0.39 → 0.16 → 0.45 → 0.23.
  Seed 12 assembles to R ≈ 0.70 by ~600 Myr and spreads again to 0.48. Seed 11 assembles,
  disperses at 600–800 Myr and re-gathers by 1000 Myr (snapshots).
- The period is ~400–500 Myr, which is plausible.
- But only 2 of 16 seeds in A (6 of 16 in AB) show a full dispersal by the measure "R from
  above 0.55 to below 0.35".
- When continents assemble in A, they sit on several plates (P1 peaks at 45–60 %). So a
  "supercontinent" in A is a multi-plate assembly. P1 max averages 48 % vs 93 % in base.

**Mechanism: margin (sheet) rifting, not deep interior breakups.**
- **What changes.** Over 200–1000 Myr, summed over 16 seeds:
  - Sheet splits rise from 17 to 169, and their continental boundary cells from 2.9k to 27.5k.
  - Initiation: 411 → 655 splits.
  - Stress-opening splits rise only from 259 to 416.
  - Plume rifts: 5 → 43.
- **What does not change.** Stress breakups of plates ≥ 15 % of the sphere stay the same
  (0.88 per seed), and breakups with a piece ≥ 25 % of the parent go from 0.12 to 0.
- **Large P1 drops.** In the 25 Myr intervals where P1 drops by ≥ 10 points, the cause with the
  most continental boundary cells is sheet in 7 of 10 (A) and 14 of 15 (AB).
- **Stretching.** Continental opening by stretching rises ×2.7 (0.15 → 0.39 km²/yr in the log;
  AB ×3.9).
- So the suction works as **back-arc / overriding-margin extension**: the sheet stretches weak
  margins and splits off slivers and continental pieces, again and again, so sutures never get
  the continent onto one plate.
- That is physical (back-arc opening, peripheral-subduction dispersal by margin rifting). But
  it is **not** the "tension in the interior of a trench-ringed supercontinent leads to deep
  breakups" picture of the issue and plan. Any write-up should not claim deep breakups.

## 3. Side effects (A vs base, means 200–1000 Myr)

| quantity | change | plausible for an Earth-like planet? |
|---|---|---|
| T_p at 1000 Myr | −28 K (AB −33, A2 −49) | yes; more ridges mean faster cooling |
| oceanic heat loss | +5.3 TW (+14 %) | yes, but the suction is an added driving force not taken out of slab pull, so energy enters the plates' budget |
| sea-floor age | 90 → 67 Myr | yes; closer to Earth's ~60 Myr than base |
| plate count | 21.5 → 32 | yes; Earth has ~15 major/minor plates plus microplates; base's ratchet to 12 is the odd one |
| plate speed | 3.20 → 3.05 cm/yr | fine |
| continental area / felsic mass | +3.6 to +6 points / −3 % | crust stretched over more area, mass ~kept |
| median continental thickness | 44.9 → 36.6 km | better for #283; base rises to 47.7 km by 1000 Myr |
| flooded continental crust | 13 → 44 % (late: ~36 %) | overshoots somewhat; Earth ~30 %; base falls to 5 % by 1000 Myr |
| land | 25 → 20 % | acceptable |
| stability | 0 failed seeds, 0 unconverged, unsettled 1.1 → 1.6 (n.s.), +6 % runtime | fine |

Part of the flooding is sea level, not only thinning: younger sea floor means shallower basins.

**The plan's own success criteria (fixed before the runs):**

| criterion | result |
|---|---|
| P1 lower by ≥ 10 points | met |
| tenures ≤ 200–300 Myr | met; worst A seed 350 Myr |
| at least one dispersal per seed | **not met** |
| T_p within ±30 K | met by A only (AB −33, A2 −49) |
| sea-floor age within ±15 % | **not met**: −25 % |
| continental area within ±3 points | **not met**: +3.6 / +6.3 |
| plate speeds within 2–10 cm/yr | met |
| no failed seeds | met |

The misses are physically defensible: sea floor nearer to Earth's age, continents thinned by
stretching. But they are misses against the plan and must be reported as such.

**Fixed-mantle sweep.** Only 4 seeds × 300 Myr, and `sweep-base-1550` was still queued.
- At 1350 °C, A thins continents (36.8 → 32.2 km) and floods them (10 → 33 %). So the #283
  effect is not a T_p artefact.
- The sweep cannot test dispersal: base has not assembled a supercontinent by 300 Myr (P1 28 %).
  A's P1 at 200–300 Myr is +4 points, which is meaningless at this length.

## 4. B (sub-yield creep)

- **Alone, B does nothing for dispersal:** P1 −0.7 points (p 0.81), P2 +0.2, tenure n.s.
- **Together with A** (AB vs A, paired; not Holm-corrected):
  - P2 −2.9 points (p 0.011), P1 −4.0 (p 0.06).
  - Thickness +3.4 km, flooded −9.7 points, land +2.8.
- **Puzzle.** B adds continental stretching (0.39 → 0.57 km²/yr) yet makes continents
  **thicker**: B alone +2.0 km (p 2e-4), flooded −5 points.
  - Creep moves no mass, so the thickening must come from the fabric changing where shortening
    or collision stacking localises. Stacking is +8 alone (n.s.) and +18 in AB vs A.
  - This is unexplained. Find out what thickens before B becomes a default.

## 5. Bugs, confounders and overclaims

1. **Do not claim deep or interior breakups.** The dispersal comes from sheet splits at margins
   (section 2). Deep breaks are 0 with A.
2. **P1 is partly a plate-count effect.** Report R, or a similar geographic dispersal measure,
   next to P1. The connected mass stays at 86 %.
3. **Base is non-stationary** (P1 → 90 %, plates → 12 by 1000 Myr). The 200–1000 Myr
   difference understates the late-time gap (P1 90 vs 35 % at 1000 Myr).
4. **The `dispersals` metric** in `plates.py` is unusable for A (P1 never reaches 60 %).
5. **Energy budget.** The suction adds driving force on top of the unchanged effective slab pull
   (+14 % heat loss). The plan argues this is the mantle-supported part of the slab weight. That
   is defensible, but it is a choice, and `f_su` = 0.25 is a pick from a literature range, not a
   derivation.
6. **Code.** I found no bugs in the diff:
   - The suction and its resistance enter the torque balance and the sheet loads consistently.
   - The rings are restricted to the overriding plate.
   - Buoyant slabs are skipped.
   - The off switch reproduces main (stated; not re-checked here).
   - Minor: `cells.contains` in the ring search is O(n²), with n ≈ 19, so harmless.

## 6. Candidate default

**Make A (`trench_suction = 0.25`) the default**, with these caveats in the PR:
- It removes the permanent single-plate supercontinent: P1 64 → 34 %, near Earth's ~25 %.
- It gives some assembly and dispersal in R, but weak, with few full cycles.
- It mostly fixes #283's thick, dry continents (37 km, 36–44 % flooded).
- It misses three of the plan's side-effect bounds (sea-floor age, continental area, dispersal
  in every seed). Explain them as above.
- Say clearly that the mechanism is margin and back-arc rifting.

**Do not default to AB yet.** AB is attractive (P2 17.7 %, 40 km, 34 % flooded: the best #283
balance), but B's thickening is unexplained and B alone has no effect. Revisit once that is
understood.

**Not A2.** It cools the mantle by 49 K and floods 46 % of the continents for little extra
dispersal over A (P1 29 %).
