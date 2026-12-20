# #274: keels that form during the run — results

Plan: [plan.md](plan.md) (implementation notes and the changes after Sebastian's decisions in
§13). Tables: [census-P-PU.md](census-P-PU.md), [screening-A-B.md](screening-A-B.md),
[confirmation-C-Cs.md](confirmation-C-Cs.md), [confirmation-guards.txt](confirmation-guards.txt)
(`notes/issue-230/fixes.py`). Script: [keels.py](keels.py). Independent review:
[review-results.md](review-results.md).

Framing: an Earth-like planet, not Earth; physical plausibility, not Earth's numbers. Grid
effects at ~110 km cells are accepted (#64).

## What was built

- `Crust::keel` (`src/tectonics/keel.rs`): the residue of mantle melting below the Moho
  (thickness, melt mass, the part present at the start). Sources: ridges (`z_s − m/ρ_m`, ~95 km
  in the run's 1550–1575 °C mantle), plume crust, rift and delamination melt (at the ridge
  column's mean depletion). Moved with the lithosphere: the thin sheet (mixtures and moving
  fronts), rift stretching, healed gaps, whole samples changing plate, diffuse shortening.
  Collisions and merges without a free vertex: subducted, or with `keel.underthrust` thrust
  under the upper plate with the crust. Lost with subducted, removed and replaced samples;
  capped at a 250 km dry base. Books (`KeelFlows`) close to < 10⁻¹² in every run.
- After the review (no change to the evaluated physics except the first step): the residue a
  transfer fails to place is now booked once (it was counted twice in `expected()`, a path
  that never fired in the runs), and the initial keels are set before the initial heat flow
  (one step at t = 0 had the keel-less flow). Off, passive and passive-underthrust still equal
  main locally (seed 0, 30 Myr); the default's hashes changed from the first step on.
- Keel: continental lithosphere whose dry layer (crust + residue) reaches below 110 km,
  `L_ss = clamp(crust + residue, 110, 250 km)`, replacing the prescribed `Crust::craton` of #256
  (kept for `keel.enabled=0`).
- Couplings, each a switch: `keel.strength` (breakup proxy, collision bands, splits, plume melt
  gate), `keel.sheet` (the thin sheet's gain), `keel.heat_flow` (the lithosphere of #308's
  geotherm: Moho temperature and continental mantle heat flow), `keel.melting` (plumes, rifts
  and post-delamination melting under the keel's lid). No isostasy (D2).
- Output: log line `keels: …`, dump columns `keel, keel_melt, keel_initial, eff_craton,
  sheet_strength`, history channel 50 (dry base; codec 25), cell-panel row "Keel".
- `keel.enabled=0` is main bit for bit; the passive state (`keel.enabled=1`, couplings off) has
  main's state hash.

## Runs (48 seed runs, all 6 subdivisions, barren default, `--snapshot-interval 100 --cell-dump`)

| arm | switches (with `keel.enabled=1`) | seeds × Myr | where |
|---|---|---|---|
| P | couplings off (passive) | 0–7 × 1000 | `~/baselines/runs/9e60e77-keel-passive-8x1000` |
| PU | P + `underthrust` | 0–7 × 1000 | `~/baselines/runs/9e60e77-keel-passiveU-8x1000` |
| A | `underthrust`, strength + sheet | 0–7 × 400 | `~/tasks/issue-274/runs/A-f321998` |
| B | `underthrust`, all couplings | 0–7 × 400 | `~/tasks/issue-274/runs/B-f321998` |
| C | B | 0–7 × 1000 | `~/tasks/issue-274/runs/C-f321998` |
| Cs | B with `keel.sheet=0` (the pre-registered fallback of criterion 2) | 0–7 × 1000 | `~/tasks/issue-274/runs/Cs-f321998` |

All 48 ended normally (no speed-limit abort within 1000 Myr). Cs was run next to C because the
screening already showed criterion 2 at risk; with it the total is 48, within the cap of 56, and
C16 was not needed.

**Passive = main:** the state hashes of all 11 snapshots of all 8 seeds of P and PU equal the
main baseline `3b5baa6-main-8x4000` (same source tree as main 13bd15e). Locally (seed 0, 30 Myr)
`keel.enabled=0` equals main, and the new default equals Cs's arguments.

## Census (step 4, gate of §9.5)

Means over 8 seeds at 1000 Myr, % of the continental crust; "formed" = current `L ≥ 150 km`
and not a "nucleus" (35 km + the start's continental residue ≥ 150 km, which is start
lithosphere with a craton term c₀ ≳ 0.15: 70 % of the continental crust at t = 0, a wider and
more mixed class than #256's nuclei with c₀ ≥ 0.5, 34 %). Because the start residue is
extensive, shortening can thicken it, so the "nucleus" share even rises a little early on;
the bias is conservative. Sensitivity (review m4): counted intensively (formed = L ≥ 150 km
and c₀ < 0.15) P 2.6, PU 12.8, Cs 17.8 %; the gate does not change. With #256's boundary
(c₀ < 0.5) P would pass at 12.4 %, but that counts the healing of start lithosphere as
formation. The robust signal: the total share with L ≥ 150 km is flat in P (30 → 28 %) and
rises in PU (44 %).

| | P (shortening only) | PU (underthrust) | gate |
|---|---|---|---|
| formed keels, L ≥ 150 km | **2.5** (0.8–3.6) | **12.2** (7.6–17.1) | 10–80 |
| non-nucleus cells at the cap | 0.02 | 0.52 | ≤ 5 |
| formed at 1000 / maximum | 0.76 | 0.94 | ≥ 0.5 |
| mean residue under continents | 141 → 78 km | 141 → 137 km | |
| nuclei | 70 → 26 | 70 → 37 | |
| residue capped at 250 km, cumulative (10⁶ km) | 0.13 | 1.15 | |
| residue lost in collisions, cumulative (10⁶ km) | 2.05 | 0 (underthrust) | |

**The cap is the main sink of continental residue with underthrusting** (review M2): by
1000 Myr it removes 1.15 (PU) and 1.28 (Cs) ·10⁶ km, about half the start's continental
inventory (2.31·10⁶ km), although only 1–3 % of the continental cells sit at the cap at any
snapshot (so the gate's "≤ 5 % at the cap" does not see the flux). Underthrusting stacks residue
under already thick lithosphere and the cap trims it: the keel thickness of PU and the default
is largely bounded by the cap (the observed ~250 km of cratonic roots, convective erosion
below), not set by the transport. In P, collisions remove 2.05·10⁶ km instead and the cap
only 0.13·10⁶ km.

P fails (too few keels: collisions, which in this model do most of the continental
thickening, lose the lower plate's residue), PU passes. By the pre-registered rule (§3.9, D3)
underthrusting became the default collision rule and arms A–C used it.

## Screening (A, B against PU, 200–400 Myr)

Both stiffen the continents strongly: c16 −6.8 ± 1.4 (A) and −7.8 ± 1.5 (B) points (8/8),
weak continental crust −14/−15 points; the weak share of fresh belts (orogeny in the last
50 Myr) −4.9 ± 2.8 (A) and −7.2 ± 3.2 (B). Guards (plate speeds, T_p, crust > 50 km) within
the scatter. B (all couplings) was confirmed as planned, and the `keel.sheet=0` fallback beside
it.

## Confirmation (C and Cs against PU, 200–1000 Myr, paired over 8 seeds)

| metric | PU | C (sheet gain) | Δ C | Cs (no sheet gain, **default**) | Δ Cs |
|---|---|---|---|---|---|
| c16, % of continental crust deforming ≥ 10⁻¹⁶ s⁻¹ | 21.9 | 8.9 | −13.0 ± 2.4 (8/8) | 23.1 | +1.2 ± 2.8 (5/8) |
| … on cells with deficit 0.3–0.9 (points) | 11.3 | 4.2 | −7.0 ± 1.1 | 11.5 | +0.2 ± 1.5 |
| … without a keel (points) | 14.3 | 5.9 | −8.3 ± 1.7 | 13.3 | −1.0 ± 1.8 |
| … of quiet interiors (points) | 0.11 | 0.04 | −0.07 | 0.07 | −0.04 |
| fresh belts (orogeny < 50 Myr): weak % | 72.8 | 60.6 | **−12.2 ± 2.5** (8/8) | 73.7 | +0.8 ± 1.4 |
| deficit 0.3–0.9: weak % | 88.0 | 51.5 | −36.5 ± 1.1 | 87.1 | −0.9 ± 1.0 |
| crust > 50 km, % of continental crust | 2.46 | 1.32 | −1.1 ± 0.6 | 2.45 | 0.0 ± 0.6 |
| … worst seed's maximum (paired, points) | | | −4.0 ± 2.5 | | −0.8 ± 2.2 |
| T_p at 1000 Myr (K) | | | +8.4 ± 2.7 | | −0.7 ± 3.7 |
| flooded continental crust (points) | | | +14.8 ± 4.3 | | −2.3 ± 4.5 |
| continental area (points) | | | +1.8 ± 0.6 | | −0.8 ± 0.5 |
| mean / continental plate speed (cm/yr) | | | −0.18 / −0.15 | | +0.08 / +0.16 ± 0.06 |
| formed keels at 1000 Myr (L ≥ 150 km) | 12.2 | 13.5 | | 15.7 (9.3–23.5) | |
| non-nucleus cells at the cap, 1000 Myr | 0.5 | 1.2 | | 1.1 | |
| mean continental Moho, 500 & 1000 Myr (°C) | 681 | 556 | | 610 | |
| continental mantle heat loss (TW, seed means) | 3.6–4.4 | 3.1–3.6 | | 3.0–3.4 | |
| books residual (max over seeds and snapshots) | ≤ 5·10⁻¹³ | 5·10⁻¹³ | | 4·10⁻¹³ | |

### Against the acceptance criteria (§9.5, with D6)

- **C** passes 1 (c16 does not rise: it falls by 13 points, named "keels lock partly reworked
  belts" plus "general stiffening of hot-mantle lithosphere without a keel": the fall is on
  deficit 0.3–0.9 and on lithosphere without a keel, not on old interiors), 3 and 5, but
  **fails 2**: fresh belts are 12 points less often weak (limit 5); on keels, 20 points. It
  also raises T_p by 8 K and the flooded share by 15 points (less shortening, lower continents).
  By D6 ("fresh belts stay weak") this is not acceptable.
- **Cs** passes all: c16 +1.2 ± 2.8 ("no change"), fresh belts +0.8 ± 1.4, crust > 50 km
  unchanged; criterion 3 as written (no seed's maximum of crust > 50 km more than 10 points
  above PU's worst seed): the highest, seed 6, reaches 26 % against PU's worst 19 % (+7, passes;
  that seed's mean is 8.0 against 4.2 % in PU). Guards within the scatter, off = main, passive =
  main, books close. Run time: on the GitHub seeds alone (4–7, where both arms ran) Cs takes
  +1.7 % (1814 against 1783 s for 1000 Myr), within the +5 % limit (seeds 0–3 of Cs ran
  locally, so an all-seed comparison mixes machines). **Shipped default: Cs** (`keel.enabled=1`, `underthrust=1`,
  `strength=1` in the breakup proxy, `heat_flow=1`, `melting=1`, `sheet=0`).

## What the keels do in the default

- **Formation.** Formed keels cover 15.7 % of the continental crust at 1000 Myr (seeds
  9–24 %) and are still growing (their share is at its maximum at the end). Together with
  surviving nuclei, 47 % of the continental crust has a lithosphere of ≥ 150 km, 16 % of
  ≥ 200 km. Formed keels are young: the median time since their last orogeny is ~60–75 Myr,
  i.e. the thickened residue sits in belts that healed, as the plan expected (young belts carry
  the thickest residue; the deficit decides when the lid has grown to it).
- **"Nuclei"** (start lithosphere with c₀ ≳ 0.15) shrink from 70 % to 38 % of the continental crust in 1000 Myr
  (rifting, stretching, dilution by new crust and subduction of margins).
- **Heat.** With the residue as #308's lithosphere, continental Mohos are ~70 K cooler on
  average (610 against 681 °C) and the continental mantle heat loss falls from ~4.2 to
  ~3.2 TW; T_p is unchanged within the scatter (about 1 TW of a ~50 TW budget). **Only part of
  this is formed keels** (review M1). Dump means at 500 and 1000 Myr, PU → Cs:

  | class (by current L) | Moho (°C) | share of continental crust | of the −71 K |
  |---|---|---|---|
  | no keel (L < 150 km) | 734 → 655 | 42 % | ~33 K |
  | "nucleus" | 599 → 559 | 47 % | ~19 K |
  | formed keel | 789 → 642 | 11 % | ~16 K |

  About half of the cooling is on lithosphere the census calls "no keel", for two reasons:
  hot-mantle ridge residue gives every continent a dry base of ~130–150 km (R4; mean
  effective craton term of those cells 0.11 → 0.28), and #308's geotherm reads the steady
  thickness `L_ss` (orogenic deficit 0), so reworked belts with thick residue get the cold
  geotherm at once while the census, by the current L, still counts them as without a keel.
  Taking the steady thickness is defensible for cold underthrust lithosphere, and it is what
  #308 does with the prescribed tracer. The mean continental mantle heat flow, ~18 mW/m², is at
  the cool end for a hot mantle but consistent with that geotherm (~15 mW/m² at 250 km and
  ~29 mW/m² at 150 km lithosphere).
- **Small changes worth naming** (each within the seed scatter): continental plates
  +0.16 ± 0.06 cm/yr faster (7/8); c16 on "nuclei" +2.0 ± 1.1 points (6/8); weak share of fresh
  belts on keels +4.5 ± 1.9 points (7/8). A possible cause of all three is the keel's strength in
  the breakup proxy and the collision-band weights, which steer shortening and breakup away from
  thick residue onto the lithosphere around it.
- **Deformation (#230).** Unchanged in the default. The deforming share stays where main has it
  (22–23 %): keels cannot lower it without stiffening reworked belts (C shows how much they
  would), which D6 rules out. The plan's §9.2 diagnosis stands.

## Caveats

- **The collision rule is the census's choice, not resolved physics.** Whether the lower
  plate's mantle lithosphere subducts or is thrust under the upper plate is below the grid.
  With subduction (P) few keels form; with underthrusting (PU, default) enough. The bracket is
  a switch (`keel.underthrust`).
- **The sheet gain is off**, so in the thin sheet keels do not stiffen anything; they act on
  the breakup proxy, the geotherm and melting. A softer coupling (e.g. R1's Moho-temperature
  law, or a gain only on healed lithosphere) would be a follow-up, not a tuning here.
- Hot-mantle continental lithosphere without a keel is drier and slightly stronger in the
  breakup proxy from the start (R4: `c ≈ 0.14–0.2`); breakups and plate counts show no
  significant change in the guards.
- Grid effects (#64): a keel ends at a cell edge; the sheet's upwind transport smears keel
  thickness by about a cell per cell travelled; craton margins are sub-grid.
- Evaluation to 1000 Myr only (#306's speed limit aborts many longer main runs); the secular
  fading of keel formation as T_p falls is for a longer run after #315.
- **Rift lid** (review m3): rifts melt below `L·h/35 km`, the plan's rule (§13), where L is
  already the lithosphere of the thinned column; for rifted crust thinner than 35 km this
  under-estimates the keel's lid a little (too much melt under keels), for thick crust the
  reverse. The rift residue is small (~0.4·10⁶ km per seed over 1000 Myr). Follow-up:
  `L·h/h_after` when the keel's lid applies.
- **Depletion of the residue** (review m9): keels carry the ridge column's mean melt fraction
  (0.178), while cratonic peridotites are depleted by ~30–40 %. Nothing reads the melt mass
  now; the deferred isostasy coupling (D2) would, and should revisit it.
- History codec 24 → 25. #316 also takes 25: whichever merges second takes 26.
