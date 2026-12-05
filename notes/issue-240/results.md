# #240 results, round 2 (final): seafloor uptake per m², placed by area with a per-sample cap

Model: [plan-2.md](plan-2.md). Round 1 (per-kg cap): [results-1.md](results-1.md). Code
`e185d23` (branch `agent/issue-240`, main with #239 merged). Runs: barren default, 8 seeds ×
1000 Myr (`--duration 1000 --snapshot-interval 20`, GitHub runners), against #239's final
barren runs (`~/tasks/issue-208/runs6/barren`, `1bff392`; `src` identical to main). Means over
200–1000 Myr per seed, then mean ± SD over seeds, from [`analyse.py`](analyse.py); the full
table is in [barren-analysis.txt](barren-analysis.txt).

Project goal: an Earth-like planet, not Earth. The depth law is **invented** (see
[research.md](research.md)): CO₂-rich fluids carry carbon deeper, but nothing calibrates it.

## Barren planet (default, epoch 0: unaltered start at ~3.2 bar)

| | main (#239: per kg, cap 0.26 mol/kg) | #241 |
|---|---|---|
| pCO₂ (bar), 200–1000 Myr | 0.551 ± 0.029 | **0.482 ± 0.032** |
| pCO₂ at 1000 Myr | 0.404 ± 0.051 | 0.366 ± 0.048 |
| global temperature (°C) | 18.6 ± 0.8 | 18.3 ± 0.3 |
| sinks: land / sea floor (Tmol/yr) | 1.94 / 9.05 | 1.92 / 8.97 |
| start: carbon of the unaltered sea floor as CO₂ | 4.04 × 10²⁰ mol | 4.33 × 10²⁰ mol |
| pCO₂ at 1 / 20 / 50 / 100 Myr (bar) | 3.17 / 2.10 / 1.22 / 0.77 | 3.27 / 1.74 / 0.96 / 0.69 |
| time to fall to 1/e of the 1 Myr pCO₂ | 54 Myr | **36 Myr** |
| seafloor sink at 10 Myr (Tmol/yr) | 23 | 33 |
| d_alt (m): mean / range over the run | — | 837 / 760–1257 |
| u_max (10⁶ mol/m²) / c_max (mol/kg of new crust) | — / 0.26 | 8.98 / 0.443 (0.40–0.67 over the run) |
| law uptake u (10⁶ mol/m² of new sea floor) | — | 1.64 |
| crust carbon mol/kg: subducted / < 20 / 20–60 / ≥ 60 Myr | 0.083 / 0.060 / 0.099 / 0.101 | 0.079 / 0.057 / 0.095 / 0.097 |
| crust carbon mol/kg, max sample | 0.226 ± 0.023 | 0.364 ± 0.057 |
| crust carbon 10⁶ mol/m²: < 20 / 20–60 / ≥ 60 Myr, max sample | — | 1.17 / 1.98 / 2.10, 6.2 (largest in a run 9.5) |
| fullest sample (share of its capacity at the current d_alt) | — | 0.69 ± 0.15 (largest in a run 0.97) |
| steps with spill (of 1000 per seed) | — | 55 ± 88; ≤ 5 × 10¹⁵ mol per 20 Myr (< 10⁻⁴ of the burial) |
| carbon left in the exogenic reservoir (no room) | — | none (only ~10⁻¹⁵ rounding) |
| steps with samples thinner than d_alt (warnings) | — | 117 ± 75 per seed |
| closure residual (relative, max) | 2.3 × 10⁻¹⁴ | 6.5 × 10⁻¹⁴ |

What changed and why:

- **The law is per m² now; at a given pCO₂ it is round 1's law.** A unit test checks that
  u₀ = 0.015 mol/kg × 2900 kg/m³ × 7000 m = 304.5 mol/m² gives exactly the old per-kg uptake
  times the new crust's mass. So the only change against main is the higher cap at
  pCO₂ > 0.1 bar. With φ = 1 fixed (#238), nothing re-balances that.
- **pCO₂ settles ~12 % lower** (0.55 → 0.48 bar, −0.3 K). The seafloor law is a few percent
  stronger at equal CO₂, and the CO₂ exponents of the sinks are weak (0.23 at the sea floor),
  so a small change in strength shifts the balance CO₂ by more. The cooler climate
  (−0.3 K, colder bottom water) slows the kinetics by a few percent, a feedback that limits
  the shift. The sinks match the sources as before.
- **The early drawdown is faster.** At the start's ~3.2 bar d_alt is ~1260 m, so the cap is
  0.67 mol/kg instead of 0.26. The law's uptake (~7 × 10⁶ mol/m²) is then more than half the
  cap, and the saturation trims it far less. The seafloor sink at 10 Myr is 33 instead of
  23 Tmol/yr, and pCO₂ falls to 1/e in ~36 Myr instead of ~54. The unaltered start's carbon
  (#239 option 3) is measured with the same law and cap, which gives 7 % more start carbon
  and a 0.1 bar higher start.
- **Distribution by area:** mean concentrations per kg are within 5 %. The largest
  concentration rises (0.23 → 0.36 mol/kg), because thin samples now get as much per m² as
  normal ones.
- **Per-sample cap:** samples altered in the high-CO₂ phase come close to their capacity
  (the fullest reaches 0.97). Spills occur, but are tiny (< 10⁻⁴ of the burial), and no carbon
  ever stayed in the reservoir: there was always room elsewhere. The crust keeps what it took
  up when d_alt falls later, so a sample can hold more than its current capacity (fullest ≤
  0.97 here, so not observed).
- **Conservation** closes to ~10⁻¹³ relative.

## Where the thin samples come from

The warning (samples of sea floor thinner than d_alt take part) fires in 117 ± 75 steps per
seed, for 1–26 of ~41 000 samples per step (up to 26 in seed 6). A cell dump of seed 2 (40–55 Myr) shows them:
- They form one patch at ~75°S inside one plate: 10–17 oceanic samples thinner than 2 km
  (3–4 of them thinner than d_alt and below sea level, as the warnings count), 0.8–1.5 km
  at the thinnest.
- Their ages are mixtures (14–28 Myr, changing between snapshots).
- They have small felsic fractions (1–2 %).
- After ~25 Myr they are replaced by 7 km crust again.

That is the signature of the tectonics' **mass-conserving healing of resampling gaps**
(`heal_gap`). A hole inside a plate is filled with shares of its neighbours' crust, so
repeated holes in one place spread the crust thin. This is a grid/resampling artefact of rigid
plates on a fixed mesh, not real thin crust, and it is accepted as a grid effect. This rests on one seed's dump.
Its effect here is small: these samples hold `X_cat ρ thickness` and spill the rest. Not changed here;
the warning makes it visible.

## Modern preset

Not rerun: #245 drops `--biosphere modern`. The interim modern check (round 2 before #239's
final commits) showed a 7 % lower seafloor sink than #239 with 4 seeds. There d_alt is 500 m,
so the per-kg cap of the law is unchanged (0.264 vs 0.26). The cause, seed noise or the
per-sample cap (the fullest sample reached 0.66–0.80 there), was not settled and is dropped
with the preset.

## Caveats

- **Invented depth law** (round 1).
- **Thin samples** are a grid effect of gap healing (above).
- **u₀ uses 0.015 mol/kg, not 0.023.** The brief named 0.023 mol/kg (#154's draft plan,
  1.5 Tmol/yr), but the code has used 0.015 (1.0 Tmol/yr) since #154's review. Converting
  0.015 keeps today's uptake unchanged, as the brief asked.
- **H is fixed** at the 7 km of new crust. When #208 phase 3 makes new crust thicker, H and
  ρ follow the tectonics' constants automatically.
- **Unplaced carbon returns to the reservoir.** The CO₂ catches up in the next step, as with
  the reduced gases. It did not happen in these runs.

## After the independent evaluation

[review-results.md](review-results.md) accepted the round-2 results and code. Changes after it:
- the thin-sample counts are corrected (up to 26 per step);
- the placement keeps λ at least at the last full sample's fill level, so rounding near
  saturation cannot return the step's carbon;
- the start's cap diagnostics follow the start CO₂ (display only);
- the temperature feedback is mentioned.

None of these changes the run results; the guard only acts at near-total saturation, which
was never reached.
