# #274: independent review of the results

Reviewed by a separate subagent, working read-only at 2c5c861 and recomputing the key numbers from
the run outputs with its own scripts. The author's responses follow each finding (**→**).

## What the reviewer reproduced

- Census at 1000 Myr (P / PU / Cs): formed keels (by current L) 2.49 (0.82–3.57) / 12.2 (7.61–17.1) / 15.7 (9.28–23.5) %; nucleus share 26.4 / 36.8 / 38.2 %.
- c16 over 200–1000 Myr (seed means): PU 21.9, C 8.9, Cs 23.1. Fresh-belt weak share 72.8 / 60.6 / 73.7. Per-seed c16 identical to confirmation-guards.txt.
- Moho (dump cell means, 500 and 1000 Myr): PU 681.2, C 555.7, Cs 609.9 °C. (The log's own "Moho" line gives a larger gap: 711 / 568 / 627.)
- Continental mantle heat loss (per-seed means 200–1000 Myr): PU 3.6–4.44, C 3.14–3.6, Cs 3.03–3.41 TW.
- Passive = main: 11 state hashes × 8 seeds of P and PU equal `3b5baa6-main-8x4000`.
- Books residual ≤ 4.5·10⁻¹³ in all 48 runs; all 48 runs exited 0.
- Pre-registered rules applied correctly: census gate (P fails, PU passes → underthrust); B carried into C (criterion 2 is not a guard); C fails criterion 2 → `keel.sheet=0` ships; 48 runs ≤ 56.

## Blockers

None.

## Major findings

**M1. The Moho cooling and heat-loss drop are credited to "the keel", but about half happens on lithosphere the census calls "no keel".**
Dump means over 500 and 1000 Myr, PU → Cs:

| class | Moho (°C) | share of continental crust |
|---|---|---|
| no keel | 734 → 655 (eff_craton 0.114 → 0.276) | 42 % |
| nucleus | 599 → 559 | 47 % |
| formed | 789 → 642 | 11 % |

Weighted, ~33 K of the ~71 K come from no-keel cells, 19 K from nuclei, 16 K from formed keels. Causes: (a) hot-mantle ridge residue gives every continent a dry base of ~130–150 km (R4); (b) `continental_geotherm` reads the steady `L_ss` with orogenic = 0 (inherited from #308), so reworked belts with thick residue get a cold geotherm although the census (current L) counts them as "no keel". Fix: add the class split and attribute the cooling correctly.
**→ Done:** results.md §"Heat flow" now has the class split and says that about half of the cooling is the dry base under all continents plus the geotherm's use of `L_ss`.

**M2. The 250 km cap is the main sink of continental residue in the default, and results.md never mentions it.**
Cumulative `capped` at 1000 Myr (8-seed means, 10⁶ km): P 0.13, PU 1.15, C 0.86, Cs 1.28, against a start inventory of 2.31·10⁶ km. At any snapshot only 1–3 % of continental cells sit at the cap, so the gate's "≤ 5 % at the cap" does not see the flux. Underthrusting stacks residue under already thick lithosphere and the cap trims it, so keel thickness in PU and the default is largely bounded by the cap. Fix: report the capped flux and add the caveat.
**→ Done:** results.md reports the capped flux next to the census and carries the caveat.

## Minor findings

**m1. Latent double booking in transfer books.** For an addition without a receiver, `consumed` already holds K and `lost` is added on top; underthrust merges book `consumed` K, `received` G and `merge_lost` K − G, so `expected()` counts −2K + 2G. Never fired (unplaced and underthrust merge flows ≈ 10⁻¹¹ km).
**→ Fixed:** the lost parts of transfers (`additions_lost`, `merge_lost`, `collision_lost` on underthrust transfers) are now informational and kept out of `expected()`; a test checks that the books close with an addition that finds no receiver. No state change.

**m2. Initial heat flow computed before the keels exist** (`start_thermal()` before `set_initial_keels()`): a one-step transient (t = 0 continental loss 5.32 vs 3.74 TW).
**→ Fixed:** `set_initial_keels()` now runs before `start_thermal()`. Changes the default state only through the first step; off and passive still equal main.

**m3. The rift lid rule scales the per-sample L by the reference crust a second time** (`base(h) = L·h/35 km` where L already belongs to the thinned column).
**→ Documented, not changed:** it follows plan §13 as evaluated; rift residue is small (~0.4·10⁶ km per seed). Listed as a follow-up in results.md (`base(h) = L·h/after` when the keel lid applies).

**m4. The nucleus class is larger and more mixed than "nuclei of the start" suggests.** `35 km + keel_initial ≥ 150 km` ⇔ start craton term c₀ ≳ 0.15 (70 % of continental crust at t = 0). Intensive alternative (formed = L ≥ 150 and c₀ < 0.15): P 2.6, PU 12.8, Cs 17.8 % — gate unchanged. With #256's boundary (c₀ < 0.5) P would pass at 12.4 %, but that counts healing of start lithosphere as formation.
**→ Done:** wording and sensitivity added to results.md.

**m5. Criterion 3 reported in a different form than pre-registered.** As written: no seed's maximum may exceed the baseline's worst seed by > 10 points. Cs seed 6: 26 % vs PU's worst 19 % (+7, passes); its mean crust > 50 km is 8.0 vs 4.2 %.
**→ Done.**

**m6. Run-time comparison mixes machines.** Cs seeds 0–3 local, 4–7 GitHub; PU all GitHub. GitHub seeds alone: Cs +1.7 % (1814 vs 1783 s).
**→ Done.**

**m7. Small changes in Cs worth a line:** continental plate speed +0.16 ± 0.06 cm/yr (7/8); c16 on nuclei +2.0 ± 1.1 (6/8); fresh-belt weak share on keels +4.5 ± 1.9 (7/8).
**→ Done** (listed with possible cause: keel strength in breakup and collision-band weights).

**m8. Process:** the census decision (D3) was not announced on the issue; `review-results.md` did not exist yet.
**→** The PR and its comment on #274 carry the decision; this file now exists.

**m9. Physics remark for the isostasy follow-up:** mean keel melt fraction 0.178 (ridge column average) vs 30–40 % depletion of real cratonic peridotites. Nothing reads `melt` now, but the deferred isostasy coupling (D2) would.
**→ Done:** noted in results.md under follow-ups.

## Code checks with no finding

Off = main (every reader gated by `enabled && switch`; `rift_melt_below` reduces to main's expression); ridge residue `z_s − m/ρ_m` closes the mass balance; plume/rift residue `m(1−F̄)/(ρ_m F̄)` correct; delamination capped by root volume; transport conserves the residue (books close to 10⁻¹³ with flows of ~4·10⁷ km); heat-flow coupling only swaps `effective_craton` into #308's geotherm.

## Physical plausibility (Earth-like planet, T_p ≈ 1580 °C, 1 Gyr)

47 % of continental crust has L ≥ 150 km, 16 % L ≥ 200 km; 15.7 % formed during the run, the rest inherited and shaped by the cap. Mean Moho ~610 °C, continental mantle heat flow ~18 mW/m² (3.2 TW over ~1.7·10¹⁴ m²): cool end for a hot mantle but consistent with #308's geotherm. T_p unchanged within scatter (−0.7 ± 3.7 K), consistent with ~1 TW less out of a ~50 TW budget.

## Verdict

The numbers are right, the pre-registered gate and fallback were applied correctly, and shipping Cs (underthrust on, sheet gain off) is justified. Nothing blocks shipping; fix M1/M2 reporting, m1/m2, and correct or document m3.
