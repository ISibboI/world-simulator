# #240 results, round 1: the seafloor cap from a CO₂-dependent alteration depth

> **Superseded** by [results.md](results.md) (round 2, 2026-12-05: uptake per m², placed by
> area with a per-sample capacity, stacked on #239). Kept for the record. The caveat "thick
> oceanic samples" below was wrongly called a coarse approximation: it was a modelling
> simplification (no per-sample cap), not a grid effect, and round 2 removes it.

Model: [plan.md](plan.md), with the changes after the [plan review](review-plan.md).
Code `f22567b` (branch `agent/issue-240`; the later commits only guard a non-positive minimum pressure and add tests, with no change at the defaults), against #236's merged code `cb6ecbc` (`main` at
`d0592d5` differs only in notes). Runs on GitHub runners, `--duration 1000 --snapshot-interval
20`: barren default 8 seeds; `--biosphere modern --epoch 4` 4 seeds as a regression check.
Baselines: #236's `barren-new2` and `modern-new2` ensembles (same args, same seeds). Means over
200–1000 Myr per seed, then mean ± SD over seeds; numbers from [`analyse.py`](analyse.py)
(#234's script plus the cap).

Project goal: an Earth-like planet, not Earth. The depth law is **invented**: CO₂-rich fluids
carry carbon deeper, as in the deeply carbonated Archean greenstones ([research.md](research.md)),
but nothing calibrates the depth–pressure relation. Its anchors were set by decision.

## 1. Barren planet (default)

| 200–1000 Myr | #236 (c_max 0.26) | #240 |
|---|---|---|
| pCO₂ (bar) | 0.422 ± 0.071 | 0.406 ± 0.064 |
| pCO₂ at 1000 Myr | 0.350 ± 0.051 | 0.330 ± 0.043 |
| pCO₂ min–max over the run (seed means) | 0.280–0.586 | 0.276–0.566 |
| global temperature (°C) | 15.64 ± 0.79 | 15.56 ± 0.45 |
| φ (calibrated at the end of the hold) | 1.213 ± 0.160 | 1.165 ± 0.149 |
| sinks, total (Tmol/yr) | 10.76 ± 0.45 | 11.27 ± 1.04 |
| – land | 2.64 ± 0.22 | 2.52 ± 0.25 |
| – sea floor | 8.12 ± 0.39 | 8.76 ± 0.98 |
| seafloor share of the sinks | 0.755 ± 0.018 | 0.775 ± 0.024 |
| alteration depth d_alt (m) | (500 implied) | **797 ± 36** (min–max, seed means: 717–876) |
| cap c_max (mol/kg) | 0.26 | **0.421 ± 0.019** (min–max, seed means: 0.379–0.463) |
| start's sea floor: seeded uptake (mol/kg) | 0.051 ± 0.009 | 0.054 ± 0.010 |
| start's sea floor: seeded carbon (10¹⁸ mol) | 287 ± 50 | 301 ± 55 |
| crust carbon, mol/kg: < 20 Myr / 20–60 / ≥ 60 | 0.053 / 0.088 / 0.084 | 0.054 / 0.089 / 0.085 |
| crust carbon, max sample (mol/kg) | 0.156 ± 0.007 | 0.157 ± 0.013 |
| subducted crust's carbon (mol/kg) | 0.071 ± 0.004 | 0.071 ± 0.004 |
| altered sea floor at 1000 Myr (10¹⁸ mol) | 622 ± 95 | 657 ± 146 |
| closure residual, max relative | 1.2 × 10⁻¹⁴ | 1.5 × 10⁻¹⁴ |

What changed and why:

- **The cap rose from 0.26 to ~0.42 mol/kg.** At the barren pCO₂ of 0.28–0.59 bar, d_alt is
  720–880 m. The uptake law `c_max (1 − e^{−k/c_max})` is still far from saturation (the uptake
  is ~0.05–0.09 mol/kg). So the higher cap raises the uptake at a given kinetic rate only by
  the curvature: +4 % at 0.05 mol/kg, +6 % at 0.07, +8 % at 0.09.
- **φ absorbs most of it**, as the plan review predicted. φ is calibrated so that the sinks
  balance the degassing at the end of the hold. The stronger seafloor law gives a ~4 % lower
  φ, which also weakens the land weathering. The sinks shift towards the sea floor (share
  75.5 → 77.5 %), and pCO₂ ends ~4 % lower (0.42 → 0.41 bar; −0.02 bar at 1000 Myr). That is
  within the seed spread. The temperature change (−0.08 K) is noise.
- **The crust's carbon per kg is unchanged** (young, middle, old and max sample within 0.001
  mol/kg). The law is far from saturation (kinetic rate / cap ≈ 0.13–0.26), so the cap does
  not bind as a ceiling. It still trims the uptake through the saturation curve, by ~6–12 % at
  0.42 mol/kg (~10–20 % at the old 0.26), and that smaller trim is the whole effect of this change. The higher total seafloor sink
  (+0.6 Tmol/yr) comes with more new crust in this ensemble (ridge degassing 3.46 vs 3.24
  Tmol/yr, subducted crust 118 vs 111 Gt/yr). After the first steps the seeds are
  chaotically different runs, so the sources differ by ~5 % for that reason alone.
- **The seeded start** gets ~5 % more carbon: the law at the start's CO₂ with the higher cap.
- **Conservation closes** to 10⁻¹⁴ relative, as before.

Per seed, the pCO₂ falls in 6 of 8 seeds (seeds 6 and 7 rise). The φ falls in all 8.

## 2. Modern preset (regression check only)

Modern pCO₂ is ~0.001 bar, far below the 0.1 bar anchor, so d_alt = 500 m and c_max =
0.264 mol/kg throughout: the old 0.26 plus 1.6 %. Nothing else changes in the law. The 4-seed
ensemble matches #236 within the seed spread: T 24.2 ± 0.9 vs 24.5 ± 0.7 °C, sinks 11.5 vs
12.0 Tmol/yr, closure residual ≤ 4 × 10⁻¹³ (#236: 3 × 10⁻¹³).

The seafloor sink (6.48 ± 0.93 vs 7.00 ± 0.71 Tmol/yr) and the crust's carbon per kg
(subducted 0.058 vs 0.061 mol/kg, 20–60 Myr 0.068 vs 0.074) are 5–8 % lower than in #236. The
law change alone would *raise* them by ~0.3 % (cap 0.264 vs 0.26). So this is seed noise:
the bottom water is ~0.4 K colder in this ensemble, two seeds have lower pCO₂, and with φ
clamped at 3 nothing re-balances.

φ is clamped at 3 in both ensembles. This is a modern-only issue that was there before #240
(the "calibrated φ … clamped" warning in every seed of both) and is deferred, not addressed here.

## 3. Caveats

- **The barren default barely exercises the law** (~720–880 m). The range up to 2000 m, and
  conservation while the CO₂ crosses it, are covered only by unit tests
  (`alteration_depth_anchors_clamping_and_cap`, `seafloor_uptake_follows_the_cap`,
  `conservation_with_the_pressure_dependent_cap`, which takes the cycle from 0.5 to > 2 bar).
  No preset puts the planet at several bar.
- **Thick oceanic samples:** the crust samples got their carbon by mass and were not capped
  one by one (#234). The cap was on the law's mean per kg of new 7 km crust, so a thickened
  oceanic sample (up to 12 km) could hold more per m² than `ρ X_cat d_alt`. This was a
  modelling simplification, not a grid effect (an earlier version of this note wrongly called
  it a coarse-grid approximation); round 2 caps every sample. It did not bind (max sample
  0.16 mol/kg against 0.42).
- **Fixed H.** H is the fixed 7 km of new crust (`tectonics::OCEANIC_THICKNESS`). Once #208
  phase 3 makes new crust thicker on a hotter mantle, H should follow it in the same formula
  (research §0).
- **Guarded parameters.** A `seafloor_alteration_pressure_min` ≤ 0 (no log scale) or a
  maximum depth below the minimum gives the constant minimum depth, never a NaN cap.
- **Not in the viewer.** The viewer's global panel does not show the carbon sinks, so d_alt
  and c_max are not there either. They are in the `carbon:` log line (`seafloor cap:
  alteration depth … m, … mol/kg`) and in `CarbonState`.
