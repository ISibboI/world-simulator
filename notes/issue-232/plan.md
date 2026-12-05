# #232 plan: φ = 1 without calibration; no ramp-up phase

Issue: <https://github.com/ISibboI/world-simulator/issues/232>. Sebastian's decision
(2026-11-28): the weathering factor φ is 1 (the published laws as they are), the calibration and
the ramp-up phase go, the carbon cycle acts from t = 0, and CO₂ may fall early in the run.

Stacked on #237 (`agent/issue-233`, marble tracer), itself on #236 (#234, altered crust per
sample). Project goal: an Earth-like planet, not Earth; Earth values are orientation; grid
artefacts of the ~110 km cells are accepted (#64). Focus: the barren default; modern is a
regression check and a record of the imbalance.

## 1. What goes

| Piece | Where | Replacement |
|---|---|---|
| `src/ramp_up.rs` (criterion, `RampUpParams`, `RampUpStatus`, its tests) | module, `main.rs` `mod`, `presets::Parameters::ramp_up`, `ramp_up.` prefix of `--set`, `Planet::{ramp_up, set_ramp_up, ramp_up_status}` | none; `--set ramp_up.x=…` becomes an unknown parameter (error) |
| φ calibration: `calibration` window, `CalibrationStep`, `calibration_span`, `DEFAULT_CALIBRATION_SPAN`, `set_calibration_span`, `calibrate()` (method and free fn), `balancing_phi`, `phi_min`/`phi_max`, the clamp warning | `carbon.rs` | `CarbonParams::phi` = **1.0** by default, a plain parameter; `set` rejects φ ≤ 0 or non-finite |
| CO₂ hold: `holds_co2`, `end_hold`, `hold_forcing`, `CarbonBudget::held`, `CarbonPartition::held`, "CO₂ hold" in the reservoir log | `carbon.rs`, `planet.rs`, `main.rs` | the cycle is active iff `enabled`; the closure loses the `held` term |
| `tectonic_degassing()` (only the ramp-up watched it) | `carbon.rs` | none |
| `Planet::holds_co2`, `held_co2_forcing` that followed the gases during the ramp-up with `--no-carbon-cycle` | `planet.rs` | the CO₂ share of the start's forcing (`start_forcing − start gas forcing`), constant |
| UI: "Ramp-up (tectonics settling) — CO₂ held" / "Ramp-up ended at …" lines, " (ramp-up)" on the collapsed button, "held during the ramp-up phase" in the CO₂ tooltip; `GlobalStatus::{ramp_up_end, ramp_up_settled, co2_held}` | `viewer/global.rs`, history codec | see §4 |

## 2. Carbon cycle from t = 0

- `active()` = `params.enabled`. The first step already moves the CO₂ with the implicit step;
  the start stays continuous (the CO₂ of the start's forcing, as now).
- **Smoothing of the tectonic rates** (`degassing_smoothing`, 3 Myr): it started from the
  calibration window's mean. Now it starts from the first step's raw rates (`smoothed = None`
  → first step sets it), then the exponential smoothing as before. (With a given φ the old
  code never smoothed at all, because `smoothed` was only set by `end_hold`: a latent bug that
  goes away.)
- **Slab carbon of #196's booked reservoir** (`altered_crust_samples = 0` only): it started from
  the calibration's mean uptake. Now from the first step's uptake, then its `slab_age` average.
  (With a given φ the old code kept it NaN forever and used the step's uptake: also fixed.)
- **Burial while inactive** (`--no-carbon-cycle`): unchanged, the degassing split in the
  sinks' proportion, so the books close.
- **Carbon closure**: unchanged arithmetic minus the `held` term; the unit tests that looped
  over "held and active" (φ NaN and 1) now loop over "off and active" (`enabled` 0 and 1), so
  the inactive burial path stays covered.

## 3. What depended on "the end of the ramp-up"

- **#202/#223, the reduced gases**: during the hold the CO₂ made up the change of the CH₄/H₂
  forcing so that the total forcing stayed. Without a hold the CO₂ follows the cycle from t = 0
  and the gases' forcing simply adds to it (as after the ramp-up today). With the cycle off the
  CO₂ forcing stays the start's CO₂ share (the gases' forcing still changes): no special case.
- **#204/#225, the volcanic aerosol reference** (`temperature.aerosol.volcanic_reference = 0`):
  was the planet's own subaerial mantle degassing when the ramp-up ended, so that the model's
  faster-than-Earth tectonics (~1.3–1.5× Earth's absolute degassing) does not brighten every
  run's clouds; until then the volcanic factor was 1. **New: the reference is the time-mean of
  the planet's own degassing since the start** (`Σ D dt / Σ dt` of the raw per-step value). It
  needs no special time, gives a factor of exactly 1 at the first step (continuous start),
  converges to the run's long-term mean (≈ the old settled reference), and the volcanic factor
  still shows departures from it (LIP-rich periods, secular trends) with the 20 Myr smoothing.
  Early in the run, while the degassing rises from the #217 start, the factor is somewhat above
  1 (smoothed now vs. the mean so far). `volcanic_reference > 0` still fixes it. Considered and
  rejected: the first step's degassing (a permanent ×1.3–2 brightening tied to the generator's
  transient); Earth's absolute value (changes every run, out of scope; #225 rejected it).
  Effect sizes are small in any case (#225: ~0.002 albedo between the choices).
- **#234/#236, the initial altered crust**: the start's sea floor is seeded with the seafloor
  law's uptake of the first step at φ = 1 ("the hold's law"). It is now the law at the run's φ
  (default 1), i.e. the same law that alters later crust: the old ~1/φ mismatch to the
  calibrated uptake disappears. The calibration's "steady-state return" assumption
  (`slab_return · seafloor sink`) goes with the calibration. No code change beyond the doc
  comments; `CarbonState::seafloor_uptake` is the law's uptake at the run's φ.
- **#207/#226, φ timing notes**: the notes explained a higher φ from calibrating at a colder
  start. Superseded: append a short pointer to #232 in `notes/issue-207/results.md`,
  `notes/issue-204/results.md`, `notes/issue-213/results.md`, `notes/issue-154/results.md`
  (archive notes, not rewritten).

## 4. UI (Simulation and planet panel; outputs only)

- Remove the ramp-up lines and the " (ramp-up)" suffix of the collapsed button; the CO₂
  tooltip says "set by the carbon cycle, fixed without it".
- Add one output row under Climate, as the issue suggests: **"Degassing / weathering"**,
  e.g. `11.0 / 10.4 Tmol C/yr`, tooltip: tectonic CO₂ sources and the sinks (silicate and
  seafloor weathering); where they differ the CO₂ changes. No new input, no layout change
  (rows of the existing grid; narrow screens unchanged), one UI for desktop and web.
- `GlobalStatus`: `ramp_up_end` → `degassing`, `weathering` (f32, mol/yr → Tmol/yr in the
  panel); the flag byte keeps only `carbon_cycle`. History frame `VERSION` 15 → 16 (old frames
  are rejected as of another version, as on every layout change).

## 5. Diagnostics, docs, tests

- One per-step info line from `update_carbon`: global (area) mean annual temperature and the
  share of the surface under permanent ice (> 0.5, as the panel), so that the 0–200 Myr
  trajectory and the minimum temperature / maximum ice are measured every Myr, not only at the
  20 Myr snapshots.
- CLI help of `--no-carbon-cycle`; module docs of `carbon.rs`, `aerosol.rs`, `planet.rs`,
  `viewer/global.rs`.
- Tests: rewrite the carbon tests that used `end_hold` (start active; conservation and a
  monotone response to doubled spreading after settling; no oscillation with a lagged climate
  after settling; draw-down to zero CO₂; disabled keeps the forcing); drop the clamp tests; the
  aerosol test for the run-mean reference; planet closure tests over off/active; global-status
  bytes round trip; codec test field rename.

## 6. Evaluation

Code commit X on `agent/issue-232`. Baseline: #233's runs of `50df94b` (the #237 head
`29ac598` adds only notes), `~/tasks/issue-233/runs/{barren,modern}`, same args.

- Barren default: `runs submit --seeds 0-7 --args "--duration 1000 --snapshot-interval 20"`.
- Modern: `runs submit --seeds 0-3 --args "--duration 1000 --snapshot-interval 20 --biosphere
  modern --epoch 4"`.
- No cell dumps (so placement `any`).

Report (`results.md`, numbers from an `analyse.py` over the logs):

- pCO₂ and global temperature per Myr over 0–200 Myr (ensemble mean, min/max over seeds) and
  per 100 Myr bins to 1000 Myr, against the baseline;
- minimum global temperature and maximum permanent ice per seed (per-step line for the new
  runs, snapshots for the baseline), any glaciation/snowball (ice share, equator temperature);
  if one occurs: mechanism and options, not tuned away;
- final state (1000 Myr) and 200–1000 Myr means: pCO₂, T, sources by type, sinks land/seafloor,
  imbalance;
- altered-crust reservoir (≥ 0 at every snapshot) and marble; carbon closure residual;
- runtime vs. baseline (machine class noted).

Expectations (to measure, not to tune): barren degassing starts at ~50–75% of its later level
while weathering acts fully (in the baseline, step 2 has 9.6 Tmol/yr sources vs 11.4 sinks at
φ = 1), so CO₂ falls over the first tens of Myr, then recovers. The calibrated barren φ was
1.0–1.5 (mean 1.21), so with φ = 1 the long-term sinks are weaker at the same CO₂ and the
long-term CO₂ and temperature end up modestly higher (estimate: +10–40% pCO₂, +1–2 K). Modern
(balancing φ 3.5–10, clamped 3 before) warms further: CO₂ rises until warming and CO₂ speed up
weathering; reported, not fixed.

## 7. Changes after the plan review

Review: [review-plan.md](review-plan.md) (independent agent).

- **M1 (volcanic source started from 0)**: the aerosol update runs before the carbon step and
  its guard `ratio > 0` was always true, so step 1 passed a degassing of 0 (hidden until now by
  the reset at the end of the ramp-up). The guard is now "the carbon cycle has stepped"
  (`CarbonCycle::years() > 0`).
- **M2 (volcanic reference)**: adopted. The default reference is Earth's degassing in the
  carbon cycle's coefficients (`EARTH_VOLCANIC_DEGASSING`), not a run mean: no state, no run-
  length dependence, and in line with #232 (show the model–Earth mismatch instead of
  calibrating it away). Cost: ~+0.002 albedo (#225), slightly cooler. A decision for Sebastian
  in the PR; `temperature.aerosol.volcanic_reference` still sets another value.
- The per-step log line also gives the reduced gases' forcing and the volcanic factor, so the
  early gas forcing is not credited to the carbon cycle.
- Evaluation: minimum T and maximum ice are compared at the 20 Myr snapshot sampling for the
  baseline (per Myr only for the new runs); runtime compared per seed and machine class with the
  caveat (the baseline ran on GitHub runners); the baseline's φ per seed is listed next to the
  changes; the doc sweep and test names as listed. `Simulation::effective_plate_count` (only
  the ramp-up used it) is removed.
