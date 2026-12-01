# #232 independent evaluation (code a75c049, runs barren 8 + modern 4 × 1000 Myr)

**Verdict:** no correctness bug found in the code; the runs are sound (closure ≤ 1.7e-14 barren,
≤ 3.5e-13 modern; altered crust ≥ 0; 0 of 8 glaciations). The modern result is the released
imbalance, not a bug. Two of the draft results.md attributions need correcting (M1, M2).

## Major

**M1. The reduced-gas offset has the wrong sign/size in results.md, and the hold has no
long-term effect.** `reduced::forcing` is relative to 700 ppb CH₄; barren sets
`background_methane = 0`, so the gases start at **−0.95 W/m²** (`initial_forcing`, test
asserts −0.952) and the logged −0.74 → −0.30 W/m² is a **rise of +0.2…+0.65 W/m²**, not a
"fall". The baseline hold lowered the CO₂ forcing by the same amount: seed 0 base 0.537 →
0.506 bar = Δln −0.058 × ~11.4 W/m² per e-fold (from the logged pCO₂/forcing pairs) ≈ −0.65
W/m². So the baseline's **0–30 Myr fall is entirely the hold's gas offset**; the further fall to
~0.45 (40–150 Myr) is the calibrated cycle after the hold (seed 0: 0.507 at 30 → 0.485 at 40 Myr,
first active step). "Partly" is right only in that sense. Fix: "the gases' forcing rises
~+0.65 W/m² from the start; the hold took that out of the CO₂". Drop the bullet "Removing the
hold leaves the CO₂ +0.3 W/m² higher" from the long-term section: after the hold the thermostat
sets the CO₂ in both runs; the hold acts on the long term only through φ calibrated at 0.506 vs
0.537 bar (≈1% in φ), i.e. not at all. The analysis column "gases W/m²" should be shown as the
change from the start (and step 1's "0" is a placeholder, see m3).

**M2. Long-term barren warming: φ causes the warming; the volcanic reference raises the CO₂ but
cools.** Verified per seed (200–1000 Myr means from the logs, my script): pCO₂ 0.441 → 0.529,
CO₂ forcing +2.2 W/m² (seed range +0.4…+3.8). ΔT tracks the baseline φ well, contrary to the
draft's "does not track φ closely": Spearman ρ ≈ 0.81 over the 8 seeds (seed 6, φ 0.98: ΔT
−0.03 K; seeds 3/7/5, φ 1.29–1.53: +2.2…+3.0 K). Magnitude fits the physics: the barren sink is
~75% seafloor (Ea 92 kJ/mol → 0.146/K at ~275 K; CO₂ exponent 0.23), so the mean ln φ = 0.18
is absorbed mainly by ~1 K warmer bottom water plus a little CO₂ → +1.4 K is the expected size.
The volcanic factor 1.42 (vs ~0.98) brightens clouds (~−0.5…−0.7 W/m²); the thermostat answers
with more CO₂, not with warmth. Seed 6 (φ ≈ 1) shows exactly that: CO₂ forcing +0.41 W/m², ΔT
≈ 0. So: warming = φ; pCO₂ +20% = φ plus ~¼ from the aerosol compensation. "The CO₂ difference
is not the whole warming" should read "the CO₂ difference more than covers the warming; part of
it offsets the brighter volcanic clouds".

## Minor

- **m1. Early trajectory is a start transient, not the issue's 50–100 Myr ramp.** Plates start
  at rest (mean speed 0), so step 1 has sources 2.6 vs sinks 4.9 (barren seed 0); the 3 Myr
  smoothing reaches ~9–10 Tmol/yr within 5 Myr. The ensemble dip is only −3% (0.519 bar at 5 Myr),
  then recovers by ~20 Myr. Results.md says this correctly. Coldest state is step 1 (8.8–12.3 °C,
  ice ≤ 11%), the generated start, not the cycle. Same first-step origin: the volcanic aerosol
  factor is 0.65–0.9 over the first ~10 Myr (20 Myr smoothing from the at-rest first step),
  so clouds are slightly darker early, a small warm bias. Worth one sentence; no fix needed.
- **m2. Runtime is not "not comparable", it is likely slower for barren.** Times are bimodal:
  base fast 1031–1083 (seeds 4–7) vs new fast 1222–1259 (seeds 0–3): +17%; base slow 1439–1488
  vs new slow 1519–1617: +7%. If the clusters are the classes, the new barren runs are slower in
  both. Modern (all one class): 1404–1520 vs 1436–1515, unchanged. Say "possibly +7–17% for
  barren, cause unknown (class not recorded)"; one local A/B seed would settle it.
- **m3. Per-step log line:** the "forcing of the reduced gases" is read before `update_escape`,
  so it is the previous step's and prints +0.00 in step 1 (gases not stepped; the true start is
  −0.95 W/m² for barren). Harmless for the code; mislabels the 1 Myr row of the analysis. Global
  mean T is an unweighted cell mean (log only, fine).
- **m4. UI:** before the first step `GlobalStatus::of` shows "0.0 / 0.0 Tmol C/yr" (default
  `Sinks`/`Sources`), not "—"; NaN-guard or hide until `carbon.years() > 0`. The row is output-
  only in the "Simulation and planet" panel, shared desktop/web, no new input, text alone is
  clear on touch: OK. Codec VERSION 15 → 16 and FLOATS 20 → 21 are right; the round-trip test covers
  NaN. The weathering shown excludes the reduced gases' carbon return (tiny), fine.
- **m5. Modern: degassing excess is mostly arc sediment carbonate.** Base hold logs (seed 1,
  20 Myr) show sources 16.8 vs sinks 2.15 at 280 ppm, φ = 1 (8× imbalance), with arcs 10.8 of
  which subducted sediment ~7 Tmol/yr. New: the same imbalance released → 61× PAL and 29 °C by
  10 Myr (seed 0, verified), no overshoot. Land is CO₂-saturated (2r/(1+r))ⁿ and supply-limited
  (2.3 → 4.1 Tmol/yr from 12 to 29 °C), so the balance falls on the seafloor law (0.24 → 11.6
  Tmol/yr: r^0.23 gives ×2.6, bottom water −1.9 → 10 °C gives ×5.5). That chain is consistent:
  **a plausible consequence of φ = 1 against the model's degassing, not a bug.** Say "~2× Earth's"
  (15 Tmol/yr vs ~6–8) rather than 1.3–2×, and name the sediment-carbonate arc return as the main
  lever for the decision (#214/#229). Seed 2 ends at 35.9 °C, outside an Earth-like range.

## Code checks passed

Carbon books: `held` removed from budget/partition/residual consistently; tests cover off/active.
First step: smoothing and `slab_carbon` start from step 1's raw rates and uptake (at run φ);
slab update no longer gated on φ. Aerosol guard `carbon.years() > 0` gives factor 1.00 at step 1
(logged) and step 1's degassing at step 2. Gas forcing: cycle on = CO₂(cycle) + gases (CO₂-only
value at planet.rs:1430 is overwritten by `update_escape` before the next climate update); cycle
off = start − start gas forcing + gases. Determinism: no new transcendental calls outside
`math`. No leftover ramp-up/hold/calibration in `src` (only a historical doc line in aerosol.rs).
