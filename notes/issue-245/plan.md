# Issue #245: remove starts at a later epoch than 0 — plan

Decisions (Sebastian, 2026-12-05, on #245): the simulation always starts at epoch 0 (right
after the oceans rained out, #239); `--epoch`, `--present-day-start`, the epoch-dependent initial
state (#150, #208 phase 1) and `--biosphere modern` are removed; the time-dependent inputs (the
Sun's luminosity and XUV, #149) keep following the simulated time from epoch 0.

Requirement: the default run (barren, epoch 0) stays **bit-identical** (state hashes).

## What the default run does today (and must keep doing)

`Parameters::with_start(R, Biosphere::Abiotic, Epoch{gyr: 0, co2}, Start::Epoch)`:
1. struct defaults (a living, present-day planet's values);
2. abiotic preset (land albedo, biogenic CCN 0, snow-forest 0, Budyko ω 1.6, K ×2, sediment
   diffusivity 1e4, no biogenic pelagic sediment, inorganic carbonate only, platform carbonate
   3%, plant weathering factor 0.25, CO₂ exponent 0.3, no soil-CO₂ saturation, no background
   O₂/CH₄);
3. `Epoch::apply`: `temperature.epoch = 0`, solar constant of epoch 0, greenhouse forcing
   (faint-Sun compensation, or `--co2`);
4. `Epoch::apply_start` at epoch 0: ocean volume ×1.5, `initial_sediment.enabled = false`,
   `initial_sediment.dissolved = true`, `carbon.unaltered_start = true`.

Important finding: with `dissolved = true`, `Simulation::new` still **runs the initial-sediment
generator** to measure the carbonate the cover would have held, removes the cover again, and
`Planet::new` adds that carbon to the start's CO₂ (#208/#239: "all surface carbon is CO₂", about
the surface carbon of a start with a history). So the generator determines the start CO₂ of the
default run: removing `initial_sediment.rs` would change every default run. It stays (see below).

## Changes

### presets.rs
- Remove `Biosphere` (enum, `Modern`, CLI value enum). The abiotic preset becomes
  `presets::barren(...)`, applied to every run. The struct defaults stay the values of a living
  planet: they are the general biotic mechanisms (plant weathering factor, biogenic CCN, Budyko ω,
  vegetation albedo, biogenic pelagic sediment, background O₂/CH₄) that a later biosphere can
  switch on with `--set`; only the "modern = defaults unchanged" preset goes.
- Remove `Epoch` (gyr, range check, `PRESENT`, `ocean_volume_factor`, `is_rain_out`) and
  `Start`. Replace with the epoch-0 start: `StartAtmosphere { co2: Option<f64> }` (or similar)
  with `solar_constant()` (Sun at epoch 0), `greenhouse_forcing()` (faint-Sun compensation at
  epoch 0 or `--co2`), and `apply_start` that always sets ocean ×1.5 (`EARLY_OCEAN_FACTOR`),
  cover off, `dissolved`, `unaltered_start`. Ocean ×1.5 is *not* a later-epoch feature: it is the
  epoch-0 start of #208/#239, so it stays (as a constant with the Dong/Korenaga reasoning).
- `Parameters::new(radius, co2)` (drop `with_start`).
- Tests: drop the epoch ramp / modern / present-day tests; keep CO₂ forcing tests; a test that
  the start sets exactly the expected parameters on top of the defaults + barren preset; the
  faint-young-Sun climate test at epoch 0 (instead of 0.5) if it still discriminates.

### sun.rs, temperature.rs
- `age_of_run(time)` = `SOLAR_AGE − PRESENT_EPOCH + time/1000` (same evaluation as
  `SOLAR_AGE − (PRESENT_EPOCH − 0.0) + time/1000`: bit-identical). `Sun::of_run(time)`.
- Remove `EARLIEST_EPOCH`. Keep `PRESENT_EPOCH`, `EPOCH_ZERO_AGE`, `MAX_EPOCH`: the run's time
  still counts epochs (Gyr after epoch 0), and runs still end at 1.2 S₀ (epoch 5.90, i.e.
  after 5904 Myr).
- Remove `TemperatureParams::epoch` (it only offset the start). Struct-default tests that relied
  on epoch 4 for the brightening rate get adjusted.

### main.rs (CLI)
- Remove `--epoch`, `--present-day-start`, `--biosphere`, `--no-initial-sediment` (a no-op at
  epoch 0: the cover is already off). Keep `--co2` (a start-atmosphere option at epoch 0, not an
  epoch option). Keep the 1.2 S₀ shortening (run_duration from epoch 0) and the moist-greenhouse
  warning; remove the "would end at once" check (impossible from epoch 0).
- Update help texts (`--continental-fraction`, `--duration`, `--set`) and the preset log line.
- Test `the_epoch_start_and_its_overrides` becomes a test of the start (ocean 1.5×, crust 0.4,
  no cover) and of `--set ocean_volume=…` winning over it.

### Initial sediment (`src/tectonics/initial_sediment.rs`)
Kept: the default start's CO₂ includes the carbon of the cover the generator would build
(`dissolved`), so removing it changes every run. Kept also `initial_sediment.enabled` as a
`--set` switch (the struct default stays `true`, which many tectonic unit tests use as their
initial planet). Only `--no-initial-sediment` goes. Doc comments that speak of later epochs are
updated. Open question for Sebastian: replace the generated-cover measure by an explicit start
carbon inventory (changes hashes, separate issue).

### Viewer / web
- Parameter panel `MAIN`: drop `biosphere`, `epoch`, `present-day-start` (fields come from clap,
  so the URL query loses them automatically; old links with `epoch=` give clap's "unexpected
  argument" error). No new UI.
- Viewer: drop the `epoch` field (sun = `Sun::of_run(time)`), `abiotic` always true (the
  vegetated rendering stays for later biotics). Planet panel "Epoch" row: `time/1000`, tooltip
  without `--epoch`.
- Viewer tests that used `--present-day-start` for land at t = 0: `--set ocean_volume=1.335e18`
  (today's ocean, overriding the start's 1.5×) — no epoch option. `a_planet_in_sediment` needs
  sediment at t = 0: `--set initial_sediment.enabled=1`. Lake-ice test (seed/steps) and Köppen
  test (needs tropics; used `--biosphere modern --epoch 4`) re-tuned with today's ocean and, if
  needed, a forcing override.
- query.rs tests use `epoch=-0.5` only as an example value: switch to another option.

### Docs
README (default start paragraph, epoch paragraph), module docs in presets/sun/temperature/
aerosol/reduced/carbon (one doc link `crate::presets::Biosphere` in carbon.rs: minimal edit,
PR #241 touches carbon.rs). CI workflows reference none of the options (checked).

## Verification
- fmt, clippy (CI targets incl. wasm32), tests, doc, with `CARGO_BUILD_WARNINGS=deny`.
- State hashes of baseline (main) vs branch: seeds 0–2, short runs at subdivisions 4 and one at
  the default 6, plus one `--co2` run and one `--set` run; identical hash lines required.
- If anything in the epoch-0 path changed beyond refactoring: 8 seeds × 1000 Myr via `runs`.
