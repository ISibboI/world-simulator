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
and not a nucleus (a nucleus: 35 km + the start's continental residue ≥ 150 km).

| | P (shortening only) | PU (underthrust) | gate |
|---|---|---|---|
| formed keels, L ≥ 150 km | **2.5** (0.8–3.6) | **12.2** (7.6–17.1) | 10–80 |
| non-nucleus cells at the cap | 0.02 | 0.52 | ≤ 5 |
| formed at 1000 / maximum | 0.76 | 0.94 | ≥ 0.5 |
| mean residue under continents | 141 → 78 km | 141 → 137 km | |
| nuclei | 70 → 26 | 70 → 37 | |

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
| … worst seed (points) | | | −4.0 ± 2.5 | | −0.8 ± 2.2 |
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
  unchanged and no runaway seed, guards within the scatter (continental plates are 0.16 ±
  0.06 cm/yr faster, small), off = main, passive = main, books close, run time not longer
  (−223 ± 98 s over 1000 Myr). **Shipped default: Cs** (`keel.enabled=1`, `underthrust=1`,
  `strength=1` in the breakup proxy, `heat_flow=1`, `melting=1`, `sheet=0`).

## What the keels do in the default

- **Formation.** Formed keels cover 15.7 % of the continental crust at 1000 Myr (seeds
  9–24 %) and are still growing (their share is at its maximum at the end). Together with
  surviving nuclei, 47 % of the continental crust has a lithosphere of ≥ 150 km, 16 % of
  ≥ 200 km. Formed keels are young: the median time since their last orogeny is ~60–75 Myr,
  i.e. the thickened residue sits in belts that healed, as the plan expected (young belts carry
  the thickest residue; the deficit decides when the lid has grown to it).
- **Nuclei** of the start shrink from 70 % to 38 % of the continental crust in 1000 Myr
  (rifting, stretching, dilution by new crust and subduction of margins).
- **Heat.** The keel's lithosphere cools continental Mohos by ~70 K on average (610 against
  681 °C) and lowers the continental mantle heat loss from ~4.2 to ~3.2 TW; T_p is unchanged
  within the scatter. This is #308's geotherm with a physical lithosphere thickness instead of
  the prescribed tracer.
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
- History codec 24 → 25. #316 also takes 25: whichever merges second takes 26.
