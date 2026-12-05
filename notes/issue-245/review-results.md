# Issue #245: review of the implementation (a2609c6 against main 8561459)

Independent review of `git diff 8561459 a2609c6`. No builds or tests were run; the
implementer reports fmt, clippy (incl. wasm32), doc and tests clean.

**Verdict: correct, ready for a PR after the small cleanups below.** No blocking findings.

## 1. Bit-identity of the default run

Checked every path that the removed epoch fed:

- `sun::age_of_run(time)` = `SOLAR_AGE - PRESENT_EPOCH + time / 1000.0`. The old form at
  epoch 0 was `SOLAR_AGE - (PRESENT_EPOCH - 0.0) + time / 1000.0`. `4.0 - 0.0` is exactly
  `4.0` and the evaluation is left to right, so the result is bit-identical. The test at
  `src/sun.rs:300` pins this for five times.
- The Sun at the start: `Start::solar_constant()` (`src/presets.rs:227`) =
  `solar_constant(age_of_run(0.0))`, the same as the old `Epoch::solar_constant` at gyr 0. The
  forcing formula is unchanged (`src/presets.rs:264`).
- Ocean: the old factor `1.0 + 0.5 * (1.0 - 0.0 / 4.0)` is exactly `1.5`, so
  `ocean_volume *= EARLY_OCEAN_FACTOR` (`src/presets.rs:290`) gives the same result.
- Application order: the old order was biosphere, `Epoch::apply`, `apply_start` (ocean,
  sediment off, dissolved, unaltered), then the CLI options, then `--set`. The new order is the
  same: `barren`, `apply_sun`, `apply_state` (`src/presets.rs:322-331`), then `Cli::parameters`
  (`src/main.rs:572`). The removed `--no-initial-sediment` branch only ever set
  `enabled = false`, which the start already does.
- `TemperatureParams::epoch` was set to 0.0 for every default run, because the old
  `Epoch::apply` skipped only `Epoch::PRESENT`. It was not reachable through `--set` (no
  `"epoch"` arm in `TemperatureParams::set`) and not stored in the history codec. Replacing its
  readers (`src/temperature.rs:381-382`, `src/planet.rs:1785`) with time 0 is exact.
- `run_duration` (`src/main.rs:610`): `(MAX_EPOCH - 0.0) * 1000 / dt` becomes
  `MAX_EPOCH * 1000 / dt`, which is identical.

No risk found.

## 2. Leftover references

- Code, help text, web parameter panel (`MAIN` list), query tests, `web/`, `.github/`, repo
  `CLAUDE.md`: no remaining `--epoch`, `--biosphere`, `--present-day-start`,
  `--no-initial-sediment`, `Biosphere`, `Epoch`, `EARLIEST_EPOCH` or `temperature.epoch`. The
  only mentions are intentional historical ones: `README.md:35-36` and `src/main.rs:2590`.
  The old `notes/` are an archive and were left alone, which is correct.
- Stale or misplaced comments (minor):
  - **`src/main.rs:2618-2622`**: the doc comment written for `the_start_and_its_overrides`
    ("The start has 1.5 times today's ocean ...") sits above the new
    `a_time_step_longer_than_a_run_is_refused` test. `the_start_and_its_overrides`
    (`:2631`) is left without a doc comment. Move the new test below it, or move the comment.
  - `src/carbon.rs:156-160` (`unaltered_start`) still says "the start's CO₂ of the epoch's
    forcing". This should read "the start's forcing".
  - `src/presets.rs:252-255` (`Start::greenhouse_forcing`) cites the 3.5 Ga measurements
    (#190/#150 runs at epoch 0.5). They are labelled "at 3.5 Ga", so not wrong, but they no
    longer describe a start the model can make. Consider adding "(measured with the former
    epoch-0.5 start)".
- Cosmetic leftovers from the deletions:
  - Stray blank lines at `src/temperature.rs:383`, `src/viewer/lighting.rs:243` (after
    `let young`), inside the struct literal at `src/viewer/mod.rs:1803` (after
    `time: self.shown_time,`) and `src/viewer/parameters.rs:751`.
  - Overlong lines at `src/tectonics/initial_sediment.rs:7` (137 chars) and in the README
    paragraph ("... (or follows `--co2`); then a **carbon cycle** ...").

## 3. Things missed, or removed wrongly

- Nothing that existed only for later or modern starts is left over in the code that runs.
  These remain and are justified:
  - The `abiotic` rendering branch and `ModeData::abiotic`. The viewer sets it to `true`
    (`src/viewer/mod.rs:705`), and the living-planet look stays for a later biosphere, as the
    doc says. One small point: the launch path no longer reassigns it, which is fine while it
    is constant.
  - The struct defaults that describe a living planet (plant factor, biogenic aerosol, background
    O₂/CH₄, `biogenic_pelagic`, 20% platform carbonate). The `barren` preset overrides them.
    These are the general biotic mechanisms, and they were rightly kept.
  - The initial-sediment generator, `platform_ocean_volume`, `dissolved` and `unaltered_start`.
    They are still needed to measure the dissolved cover carbon of the default start.
- Optional follow-up, not needed for this PR: `dissolved` and `unaltered_start` now have the
  value `true` in every run but `false` as the struct default. This is consistent with "struct
  defaults = generator/unit-test defaults", and the doc at
  `src/tectonics/initial_sediment.rs:1-10` explains it.
- No general biotic mechanism was removed. The `barren` body is a verbatim move of the old
  `Biosphere::Abiotic` arm, and `the_barren_preset_changes_only_its_parameters` still undoes
  every field and compares the fingerprints.

## 4. Test soundness

- `TODAY_LIKE_START` (`src/main.rs:2593`) reproduces the old `--present-day-start` exactly:
  - ocean 1.335e18 (the `TectonicParams` default);
  - cover on (`initial_sediment.enabled` defaulted to true);
  - `dissolved = false` and `unaltered_start = false` (both defaults, set by the old code only
    at rain-out);
  - the Sun and forcing still those of epoch 0.

  The eleven viewer and mode tests therefore test the same planet as before, which is
  meaningful.
- `koppen::a_small_planet_is_classified` (`src/koppen.rs:683`) replaces "modern, epoch 4" with
  today-like plus today's Sun, zero forcing and land albedo 0.32. This is not the old modern
  planet: the biogenic aerosols, Budyko ω, erodibility and weathering stay barren. As a
  classification smoke test that needs tropical climates at t = 0, that is acceptable, and the
  comment says what it is.
- `presets` tests:
  - `the_start_sets_only_its_parameters` (undo and fingerprint against `barren`) is at least as
    strong as the old `the_epoch_sets_the_initial_state` was for epoch 0.
  - `modern_present_keeps_the_defaults_bit_for_bit` was dropped rightly; its subject is gone.
  - `the_greenhouse_forcing_resolves_the_faint_young_sun` now compares at epoch 0, a fainter
    Sun than 3.5 Ga, with the same thresholds, and still passes. The removed "Measured:"
    comment was for 3.5 Ga, so removing it is correct. It could be re-added with the epoch-0
    values.
  - `overrides_win_over_presets` gains an `ocean_volume` check.
- `sun.rs` tests: the deleted "later epochs: older suns" assertion is now covered by
  `a_run_ages_the_sun_with_simulated_time` and `the_young_sun_is_fainter` through simulated
  time. The `== SOLAR_AGE` equality became `< 1e-12`, because `0.57 + 4.0` need not be exact.
  That is justified.
- Viewer parameter tests: the epoch-range errors are replaced by `--co2=0` and `--dt=6000`
  (refused), and `--duration=7000` is shortened to 5904. The new
  `main::a_time_step_longer_than_a_run_is_refused` duplicates the parameter-panel test. That
  is harmless.
- The query tests swap `epoch=-0.5` for `co2=-0.5`. These are pure string round-trips, so the
  invalid value does not matter.

No assertion was weakened without a reason.
