# Issue #245: results

**Superseded in part (PR #250, Sebastian's decisions):** the start's carbon is now one explicit
inventory (10 bar of CO₂) and `initial_sediment.rs` is removed; see
[results-start-carbon.md](results-start-carbon.md). The rest below still holds.

Every run now starts at epoch 0, right after the oceans rained out, with a barren planet.

## Removed
- CLI/URL options `--epoch`, `--present-day-start`, `--biosphere` (with `modern`) and
  `--no-initial-sediment` (a no-op at epoch 0: the cover is already off). Old web links with
  `epoch=`/`biosphere=`/`present-day-start` now give the "unexpected argument" error; the browser
  stores only subdivisions and render mode, so no stored state breaks.
- `presets::Epoch` (range check, `PRESENT`, ocean ramp `ocean_volume_factor`, `is_rain_out`),
  `presets::Start` as the epoch/present-day switch, `Biosphere` (enum and `Modern` = "defaults
  unchanged"), `sun::EARLIEST_EPOCH`, `TemperatureParams::epoch`. `sun::age_of_run(time)` and
  `Sun::of_run(time)` lost their epoch argument; the viewer lost its `epoch` field.
- Tests of the epoch ramp, later epochs, the future Sun's forcing and the modern preset.

## Kept, and why
- **Time-dependent inputs:** the Sun's luminosity (climate) and age (XUV of the escape) follow the
  simulated time from epoch 0. `PRESENT_EPOCH`, `EPOCH_ZERO_AGE`, `MAX_EPOCH` stay: the run's
  time still counts epochs, and runs still end at 1.2 S₀ (5904 Myr; longer runs are shortened, a
  time step past it is refused). The planet panel's "Epoch" row is the time in Gyr.
- **`--co2`:** a start-atmosphere option at epoch 0, not an epoch option.
- **The start state** (`presets::Start`, `EARLY_OCEAN_FACTOR` = 1.5): ocean 1.5×, no sediment,
  carbon of the missing cover and alteration as CO₂, unaltered sea floor — epoch 0's state from
  #208/#239, applied to every run.
- **The barren preset** (`presets::barren`, the old `Abiotic` arm verbatim). The struct defaults
  stay the values of a living planet: they are the general biotic mechanisms (plant weathering
  factor, CO₂ law of rooted soils, biogenic CCN, Budyko ω, vegetation albedo, snow-masking
  forest, biogenic pelagic sediment, background O₂/CH₄) that a later biosphere can switch on with
  `--set`. Also kept: the viewer's living-planet rendering (`abiotic` is now always true).
- **`src/tectonics/initial_sediment.rs`:** the default run still runs the generator to measure
  the carbonate a cover would hold (`initial_sediment.dissolved`); that carbon is added to the
  start's CO₂ (#208/#239: "all surface carbon is CO₂", about the surface carbon of a planet with a
  history). Removing it changes the start CO₂ of every run. `initial_sediment.enabled` stays as a
  `--set` switch (struct default `true`, used by the tectonic unit tests and the viewer tests).
  Open question: replace the generated-cover measure by an explicit start carbon inventory
  (changes hashes; a separate issue).

## Tests
Viewer tests that needed land at t = 0 use test-only overrides `TODAY_LIKE_START` (`src/main.rs`):
`--set ocean_volume=1.335e18 --set initial_sediment.enabled=1 --set initial_sediment.dissolved=0
--set carbon.unaltered_start=0`, exactly the parameters `--present-day-start` gave at epoch 0, so
they test the same planets. The Köppen test (needs tropics at t = 0) adds today's Sun, no forcing
and a vegetated land albedo (0.32) via `--set`; it is a classification smoke test, no longer the
full modern planet.

## Bit identity
- 7 local runs (seeds 0–2 at 4 subdivisions × 30 Myr, seed 0 at 6 subdivisions × 4 Myr, `--co2 3`,
  `--set ocean_volume=… temperature.land_albedo=…`, 3 subdivisions × 7000 Myr shortened to 5900):
  logs identical to main except the intended "Planet presets" fields and the moist-greenhouse
  warning text (state hashes and `carbon:` lines identical).
- 8 seeds × 1000 Myr default runs (GitHub runners), main 8561459 vs a2609c6: all 21 state hashes
  per seed and all `carbon:` lines identical.

## Checks
fmt, clippy (host and wasm32), doc and tests with warnings denied. Plan review:
`review-plan.md`; independent check of the result: `review-results.md` (no blockers; its small
cleanups applied).
