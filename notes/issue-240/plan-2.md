# #240 plan, round 2: seafloor uptake per m², placed by area with a per-sample cap

Decided by Sebastian on PR #241 (2026-12-05). PR #241 is now stacked on #239
(`agent/issue-208`, which contains main with #238: φ = 1, no calibration, no ramp-up).
Round 1: [plan.md](plan.md), [results-1.md](results-1.md). Project goal: an Earth-like planet,
not Earth.

## Law (total uptake)

- Per m² of new sea floor: `u = φ u₀ (CO₂ factor)(temperature factor)`, soft-capped
  `u_max (1 − e^{−u/u_max})`. The cap is `u_max = X_cat ρ min(d_alt, H)`, with X_cat = 3.7
  mol/kg, d_alt from round 1's CO₂ law, and ρ, H the tectonics' `OCEANIC_DENSITY` (2900) and
  `OCEANIC_THICKNESS` (7000 m) of new crust. They are used directly, through
  `carbon::NEW_CRUST_AREAL_MASS`, not copied.
- Sink = (new sea floor, m²/yr) × u. The area is the ridges' new crust (kg/yr, the tectonics'
  ledger) / `NEW_CRUST_AREAL_MASS`. New crust is always made with exactly that areal mass, so
  this is exact.
- `u₀` (`seafloor_areal_carbon`, mol/m²) = 0.015 mol/kg × 2900 × 7000 = 304.5 mol/m².
  **Note:** the brief named 0.023 mol/kg. 0.023 was #154's draft plan value (1.5 Tmol/yr). The
  code has used 0.015 (1.0 Tmol/yr) since #154's review, and the brief also asked to keep
  today's uptake unchanged. So u₀ is converted from the code's 0.015.
- While d_alt < H this is exactly round 1's per-kg law times the new crust's mass. A unit test
  checks it at several CO₂ levels and bottom-water temperatures.

## Distribution (per sample)

- The step's seafloor burial goes into the oceanic samples below sea level (each shown sample
  once), **by area**: every sample counts as one cell of area, weighted by `e^{−age/τ}`. It
  was weighted by crystalline mass before.
- The carbon is still stored as mol per kg of crystalline crust. Moles = concentration × mass,
  so thickening, stacking and mixing keep the moles (the existing mass-weighted mixing), and a
  thicker sample has a lower concentration, not more carbon.
- **Capacity** per sample: `X_cat ρ_sample min(d_alt, thickness)` per m², at the step's d_alt.
  - The step's carbon fills the samples by water-filling: λ per unit weight with
    Σ min(λ w, room) = carbon. Samples sorted by room/weight; exact.
  - A full sample's share goes to the others with room.
  - When all are full, the rest stays in the exogenic reservoir:
    `CarbonCycle::return_unplaced` adds it to the exogenic carbon and takes it off the step's
    seafloor burial and sink. The budget closes exactly, and the CO₂ follows in the next step,
    as with the reduced gases' `exchange`.
  - Crust keeps what it took up when d_alt falls.
- The start's sea floor (#234 seeding) gets `u (1 − e^{−age/τ})` per m², at most its capacity.
- With no eligible sample, everything stays in the reservoir. The old fallback, which put it
  on any shown sample by mass, is gone.

## Thickness clamp warning

One aggregated `warn!` per step, only when eligible samples thinner than d_alt took part. It
gives their number and area, the carbon spilled and the carbon left in the reservoir.
Assumption, agreed by Sebastian: new crust (7 km) is always thicker than d_alt (≤ 2 km by
default). On Earth, thin crust at ultraslow ridges exposes peridotite, which carbonates at
least as well, so the min() is only a safeguard.

## CO₂ safety

The step is implicit in ln r, and the sinks are positive and vanish as r → 0, so the CO₂ stays
non-negative. Returning unplaced carbon only adds to the reservoir. Test: with a seafloor
sink 1000× stronger than default and no degassing, the step's sinks never exceed the exogenic
carbon plus the step's degassing (up to rounding).

## Diagnostics

- `carbon:` line: d_alt, u_max (mol/m²) and c_max (mol/kg), the law's u, and the unplaced
  rate.
- A new snapshot line, `altered sea floor per m² (#240)`: mean mol/m² of oceanic crust by age,
  the largest sample, and the fullest sample against its capacity. Since the last snapshot it
  also gives the carbon spilled, the carbon left in the reservoir, and the steps with thin
  samples.

## Tests

- u₀ equivalence with the per-kg law.
- Distribution by area: equal mol/m² per weight on thick and thin samples.
- Per-sample cap and spill.
- Conservation with a full crust: all returned, inventory unchanged.
- Capped seeding.
- `return_unplaced` closes the balance.
- The aggregated warning: one line, only when needed (captured log).
- CO₂ safety.
- Existing conservation tests.

## Evaluation

- Barren default, 8 seeds × 1000 Myr, against #239's `~/tasks/issue-208/runs3/barren` (at
  `c52bd60`; #239's head `fbc9eff` changes only notes and a doc comment).
- Modern, 4 seeds, against #239's head (base rerun), as a regression check only.
- Independent evaluation in `review-results.md`.
