# #240 results, round 2: INTERIM (paused until #239 is merged)

> **Interim, not final.** These runs are at `2d45cfc`: #241 round 2 on #239 at `c34f3dd`
> (epoch 0 without initial sediment). They do **not** include #239's later commit `37d092b`,
> where the cover's carbonate starts as CO₂, which changes the start's pCO₂ and the early
> drawdown. The final barren numbers come from a rerun on #239's final state. Plan:
> [plan-2.md](plan-2.md). Round 1: [results-1.md](results-1.md).

Runs: 8 barren seeds × 1000 Myr (`~/tasks/issue-240/runs3/barren`), against #239's
`~/tasks/issue-208/runs4/barren` at `c34f3dd`; 4 modern seeds (`--biosphere modern --epoch
4`) against `runs4/modern`. Means over 200–1000 Myr, mean ± SD over seeds, from
[`analyse.py`](analyse.py).

## Barren (interim)

| 200–1000 Myr | #239 (per kg, cap 0.26 mol/kg) | #241 round 2 |
|---|---|---|
| pCO₂ (bar) | 0.524 ± 0.033 | 0.465 ± 0.027 |
| global temperature (°C) | 18.3 ± 0.8 | 18.0 ± 0.8 |
| sinks: land / sea floor (Tmol/yr) | 1.91 / 8.84 | 1.84 / 8.23 |
| sources (Tmol/yr) | 10.68 ± 1.00 | 9.99 ± 0.79 |
| d_alt (m) | — | 829 ± 12 (seed means of min–max: 752–903) |
| u_max (10⁶ mol/m²) / c_max (mol/kg) | — / 0.26 | 8.90 / 0.438 |
| law uptake u (10⁶ mol/m² of new sea floor) | — | 1.68 |
| crust carbon, mol/kg: subducted / < 20 / 20–60 / ≥ 60 Myr | 0.078 / 0.057 / 0.096 / 0.094 | 0.079 / 0.057 / 0.095 / 0.094 |
| crust carbon, max sample (mol/kg) | 0.170 | 0.267 ± 0.043 |
| crust carbon, 10⁶ mol/m²: < 20 / 20–60 / ≥ 60 Myr, max | — | 1.18 / 1.98 / 2.05, 3.40 |
| fullest sample (share of its capacity) | — | 0.39 (largest in a run: 0.51) |
| steps with spill (of 1000 per seed) | — | 2.3 ± 6.0 |
| carbon left in the reservoir | — | none beyond rounding (~10⁻¹⁵ of the step's burial) |
| steps with samples thinner than d_alt (warnings) | — | 26 ± 26 per seed, 1–16 samples each |
| closure residual (relative, max) | 1.9 × 10⁻¹⁴ | 5.1 × 10⁻¹⁴ |

- With φ = 1 fixed (#238), nothing re-balances the stronger seafloor law any more. The higher
  cap (0.44 vs 0.26 mol/kg of new crust) trims the uptake less, the sink is ~5 % stronger at
  equal CO₂, and pCO₂ settles ~11 % lower. That is about the response expected with the
  sinks' weak CO₂ exponents (0.23 at the sea floor). Temperature is −0.3 K, within the
  spread.
- **Distribution by area:** the mean concentrations per kg are unchanged. The maximum per kg
  rises (0.17 → 0.27 mol/kg) because thin samples now get as much per m² as normal ones.
- **The per-sample cap barely binds:** the fullest sample reaches ~0.4–0.5 of its capacity, a
  spill occurs in ~2 of 1000 steps, and nothing stays in the reservoir.
- **Thin samples:** oceanic samples thinner than d_alt (< ~0.9 km) exist rarely. The warning
  fires in 1–31 % of steps depending on the seed, for 1–16 of ~41 000 samples. Their origin is
  not diagnosed yet (probably oceanic crust thinned by the tectonics). They rarely fill.

## Modern (regression check, interim)

d_alt = 500 m, c_max = 0.264 mol/kg (round 1: same law). The fullest sample reaches
0.66–0.80 of its capacity. Spills occur in ~18 of 1000 steps per seed, and nothing is left
unplaced. T is 30.0 ± 0.4 vs 30.4 ± 0.8 °C. The seafloor sink is 7.40 vs 7.96 Tmol/yr, and
subducted crust carbon 0.062 vs 0.069 mol/kg; whether this is seed noise or the per-sample cap
is not settled yet. Closure 2.5 × 10⁻¹³.

## Still to do

Merge #239's final state, rerun barren (8 seeds) against #239's newest barren runs, write the
final results, get the independent evaluation, update the PR and post the result comment.
