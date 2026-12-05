# #240 plan, round 1: the seafloor uptake's cap from a CO₂-dependent alteration depth

> Round 2 (per m², per-sample cap): [plan-2.md](plan-2.md).

Decided by Sebastian on #240; this plan only fixes the implementation. Background:
[research.md](research.md). Project goal: an Earth-like planet, not Earth.

## Law

The seafloor law (`seafloor_uptake` in `src/carbon.rs`) saturates new crust at a cap
`c_max` (mol per kg of new crust): `uptake = c_max (1 − e^{−k/c_max})`. Until now
`c_max = seafloor_max_carbon = 0.26 mol/kg`, a constant. It becomes

    c_max = X_cat · d_alt(pCO₂) / H

- `X_cat` = `seafloor_alterable_cations`, 3.7 mol/kg: carbonatable Ca + Mg of basalt.
- `H` = thickness of new oceanic crust, `crate::tectonics::OCEANIC_THICKNESS` (7000 m). It is
  a constant of the tectonics, not a `TectonicParams` field; it is used directly, not copied.
- `d_alt` (m), linear in log10(pCO₂) between two anchors and clamped outside them, and
  clamped to [0, H]:
  - `seafloor_alteration_pressure_min` 0.1 bar → `seafloor_alteration_depth_min` 500 m,
  - `seafloor_alteration_pressure_max` 100 bar → `seafloor_alteration_depth_max` 2000 m.
  The decided anchors 1 bar → 1000 m and 10 bar → 1500 m lie on this line (500 m per decade),
  so four parameters reproduce all four anchors.
- **Invented law.** CO₂-rich fluids carry carbon deeper before it is used up (Archean
  greenstones: ~1 km at North Pole, ~2.2 km at Cleaverville), but there is nothing to calibrate
  the depth–pressure relation against. Stated in the doc comments and here.

At the barren default (0.4–0.54 bar): d_alt ≈ 800–866 m, c_max ≈ 0.42–0.46 mol/kg
(was 0.26). With k ≈ 0.05–0.09 mol/kg the saturation term `c_max(1 − e^{−k/c})` rises by a few
percent, so the sink is slightly stronger and the CO₂ settles somewhat lower. Nothing is retuned.

## Where it applies

- `seafloor_uptake(params, φ, x, deep, warming)` evaluates the cap at the pressure of its own
  `x` (pCO₂ = e^x · 280 µbar). So it is per step, with the step's CO₂, everywhere the law is
  used: the sinks in the implicit step (the cap rises with x, so the sinks stay increasing in
  x and the solver's monotonicity holds: ∂/∂c [c(1 − e^{−k/c})] ≥ 0), the calibration of φ, the
  slab carbon estimate, and `CarbonState::seafloor_uptake`, from which
  `initialize_altered_carbon` seeds the start's sea floor (#234).
- The crust keeps what it took up: the samples are not re-capped when pCO₂ falls.
- `CarbonParams::seafloor_max_carbon` is removed (field and `--set` name). New `--set` names:
  `seafloor_alterable_cations`, `seafloor_alteration_depth_min/_max`,
  `seafloor_alteration_pressure_min/_max`.

## Diagnostics

- `CarbonState` gets `alteration_depth` (m) and `seafloor_max_carbon` (mol/kg) at the step's
  new pCO₂; the `carbon:` log line shows them (`seafloor cap: depth … m, … mol/kg`).
- The viewer's global panel (`GlobalStatus`) shows only CO₂ and forcing, not the sinks; adding
  fields would change its byte format. Not cheap, so skipped.

## Tests

- Anchors (0.1, 1, 10, 100 bar → 500, 1000, 1500, 2000 m), clamping below/above, monotonic in
  pCO₂, d_alt ≤ H even with an overridden max depth > H, c_max = 0.264 at 500 m.
- `set` accepts the new names, rejects `seafloor_max_carbon`.
- Uptake never exceeds the cap at the given pressure; rises with pCO₂.
- Existing carbon-conservation / closure tests still pass (planet and carbon tests).

## Evaluation

- Barren default, 8 seeds × 1000 Myr (`--duration 1000 --snapshot-interval 20`), against
  #236's baseline `~/tasks/issue-234/runs/barren-new2` (code cb6ecbc = #236's merged code).
- Report pCO₂, global T, land and seafloor sinks, d_alt, c_max, crust carbon (mean by age and
  max sample), closure residual; means over 200–1000 Myr, mean ± SD over seeds.
- Modern preset (`--biosphere modern --epoch 4`), 4 seeds, as a regression check only.
- Independent review of this plan and independent evaluation of the results, in
  `review-plan.md` / `review-results.md`.

## Changes after the plan review

[review-plan.md](review-plan.md) approved with small changes:

- **Expected effect corrected (finding 2).** φ is recalibrated at the end of the hold, so the
  stronger seafloor sink mostly lowers φ rather than the CO₂. Expect the barren CO₂ nearly
  unchanged, and look at φ, the land/seafloor split, the seeded start's carbon and the
  response. The results report these.
- **Monotonicity guard (finding 4):** a `seafloor_alteration_depth_max` below the minimum
  counts as the minimum, so the depth never falls with pCO₂.
- **High-CO₂ case (finding 3):** the barren default only spans ~800–870 m. No preset or CLI
  flag puts the planet at several bar (`--co2` is fitted only up to 36× PAL). The high range
  is covered by unit tests: a sweep over both anchors, and conservation of the implicit step
  while the CO₂ crosses the range. No extra simulation runs.
- **Thick samples (finding 6):** the crust samples get their carbon by mass and are not capped
  individually (#234), so a thickened oceanic sample (up to 12 km) can hold more per m² than
  `ρ X_cat d_alt`. This is a modelling simplification (not a grid effect). Round 2
  ([plan-2.md](plan-2.md)) removes it with a per-sample cap.
