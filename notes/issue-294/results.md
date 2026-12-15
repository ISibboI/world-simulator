# Issue #294: a faster `Rust test` job — measurements

Three changes:

1. `[profile.test]` in `Cargo.toml`: `opt-level = 1` for the crate and all dependencies,
   `debug = "line-tables-only"`. `debug-assertions` and `overflow-checks` stay on (inherited from
   `dev`). Only `cargo test`/`cargo nextest` use the `test` profile; `cargo check`, `clippy`,
   `doc` don't generate code and `cargo build`/`run` use `dev`, so those jobs and desktop dev
   builds are unchanged.
2. CI runs the tests with `cargo-nextest` (0.9.152, installed as a prebuilt binary by
   `taiki-e/install-action`), with the `ci` profile in `.config/nextest.toml`. The run's summary
   page lists the 25 slowest tests, and `junit.xml` (the time of every test) is uploaded as the
   `junit` artifact. There are no doctests: the crate is a binary only (`cargo test --doc` says
   "no library targets found"), so nothing is lost by nextest not running them.
3. The three slowest tests (the `tectonics::matching` comparisons of incremental and full-scan
   matching) are split into one test per seed, so the runner spreads them over the cores.
   `splits_and_merges_keep_both_modes_identical` runs 40 instead of 80 steps per seed.

No test relies on sharing a process with others: the only global state is `math::WEB_MATH`,
which no test sets, and a `OnceLock` table; all 729 tests pass under nextest (one process each).

## Local measurements (tktie, 3 cores, `CARGO_INCREMENTAL=0` as in CI)

The machine was shared with other jobs (load 14–18 on 8 cores), so the times vary by ~30%.

### Profile variants (main's tests, before splitting)

| Variant | Cold build (all deps) | Warm build (crate only) | Test run (wall) | Sum of test times |
| --- | ---: | ---: | ---: | ---: |
| debug (main) | 143 s | 17 s | 977 s | 2805 s |
| everything opt-level 1, line tables | 287 s | 35 s | 120 s | 347 s |
| crate 1, deps 0 | 172 s | – | 382 s | – |
| crate 1, deps 0 except glam, libm, tracing, rand, lz4_flex at 1 | 130 s | – | 313 s | – |
| crate 1, deps 3 | 514 s | 39 s | 121 s | – |
| everything opt-level 2 (Sebastian's measurement, one test) | 393 s | – | – | – |

- opt-level 1 for everything gives the 8x; opt-level 2/3 builds take far longer and are not
  faster in these tests (the plateau test: 10.7 s at 1, 11 s at 2).
- Leaving the dependencies unoptimised keeps the cold build cheap, but the tests are then 3x
  slower, even with the dependencies used in the simulation (glam, libm, tracing, rand)
  optimised. Most likely the crate then reuses generic code (iterators, `Vec`, sorting) that the
  unoptimised dependencies already instantiated, instead of its own optimised copy.
- Cold build: 2x (deps are cached in CI; a cold cache happens after a change of `Cargo.lock`,
  `Cargo.toml` or the toolchain). Warm build: ~+20 s for the crate.

### Slowest tests

Before (debug, `cargo nextest`, 3 threads; wall 977 s, set by the first test alone):

| Time (s) | Test |
| ---: | --- |
| 678.8 | `tectonics::matching::tests::splits_and_merges_keep_both_modes_identical` |
| 328.4 | `tectonics::matching::tests::incremental_matching_gives_the_same_result_as_full_scans` |
| 201.1 | `tectonics::matching::tests::plates_moving_more_than_a_cell_fall_back_to_full_scans` |
| 161.8 | `presets::tests::a_greenhouse_forcing_resolves_the_faint_young_sun` |
| 98.1 | `planet::tests::altered_crust_samples_close_the_carbon_books` |
| 88.9 | `temperature::tests::low_latitude_plateaus_are_not_colder_than_the_free_air_around_them` |
| 73.7 | `planet::tests::marble_closes_the_carbon_books` |
| 69.9 | `viewer::modes::realistic::tests::the_lake_ice_drawn_is_the_temperature_models` |
| 62.2 | `tectonics::matching::tests::distinct_samples_remove_most_shared_cells_and_keep_the_plates` |
| 61.8 | `planet::tests::carbonate_sediment_closes_the_carbon_books` |

After (all three changes, 3 threads, under heavier load; wall 140 s, 407 s of test time in all):

| Time (s) | Test |
| ---: | --- |
| 22.1 | `presets::tests::a_greenhouse_forcing_resolves_the_faint_young_sun` |
| 18.4 | `tectonics::matching::tests::splits_and_merges_keep_both_modes_identical_seed_1` |
| 18.0 | `tectonics::matching::tests::splits_and_merges_keep_both_modes_identical_seed_2` |
| 16.6 | `tectonics::matching::tests::splits_and_merges_keep_both_modes_identical_seed_0` |
| 15.9 | `temperature::tests::low_latitude_plateaus_are_not_colder_than_the_free_air_around_them` |
| 15.1 | `tectonics::matching::tests::incremental_matching_gives_the_same_result_as_full_scans_seed_3` |
| 14.7 | `planet::tests::altered_crust_samples_close_the_carbon_books` |
| 12.3 | `tectonics::matching::tests::incremental_matching_gives_the_same_result_as_full_scans_seed_2` |

The run is now limited by the total test time divided by the cores, not by one test: the 50
slowest tests are 340 of the 407 s.

## The heavy tests

- `splits_and_merges_keep_both_modes_identical` (3 seeds × 80 steps, two simulations each, one of
  them verifying every incremental matching with a full scan): plates are born and die from the
  first step (a probe: 36–39 births and 6–9 deaths after 5 steps; 55–70 births and 26–43 deaths
  after 40 steps; 85–97 and 56–67 after 80). 40 steps per seed still compare the two modes
  through over 80 plate events per seed. The old check, "more than 5 births plus deaths over all
  seeds", is now stronger: more than 5 births *and* more than 5 deaths in every seed.
- `incremental_matching_gives_the_same_result_as_full_scans` (4 seeds × 60 steps) and
  `plates_moving_more_than_a_cell_fall_back_to_full_scans` (3 seeds × 40 steps): only split per
  seed, same steps and assertions (each seed was already checked on its own).
- Not shrunk: `a_greenhouse_forcing_resolves_the_faint_young_sun` (four 60-year climate
  spin-ups), `low_latitude_plateaus_are_not_colder_than_the_free_air_around_them` (icosphere 5,
  eight spin-ups: the plateaus are 12° wide and need the finer mesh to be resolved), the carbon
  book tests (8 steps of a full planet). At opt-level 1 they take 7–16 s, they are no longer what
  the run waits for, and fewer years, steps or cells would change the climates and budgets their
  thresholds were set on.

## GitHub measurements (4-core `ubuntu-latest` runners)

| | main (debug, `cargo test`) | PR #295, cold cache | PR #295, warm cache |
| --- | ---: | ---: | ---: |
| Run | [49648302522](https://github.com/ISibboI/world-simulator/actions/runs/49648302522) and the runs before it | [49667980159](https://github.com/ISibboI/world-simulator/actions/runs/49667980159) | [49669480009](https://github.com/ISibboI/world-simulator/actions/runs/49669480009) |
| `Rust test` job | 9.3–17.5 min (17.2 min in 49648302522) | **5 min 44 s** | **2 min 27 s** |
| Compile (`Finished … in`) | 15 s (warm) | 3 min 27 s | 33 s |
| Test run | 999 s | 76 s | 86 s |
| Whole workflow | 8–20 min | 7 min 24 s | **3 min 1 s** |

- "Cold": the profile change changes the cache key, so the job restored only main's debug
  artifacts (a restore-key match), which the optimised build cannot use. Every dependency was
  compiled again. This is what a run costs after a change of `Cargo.lock`, `Cargo.toml` or the
  toolchain.
- "Warm": an empty commit on the PR, with the cache that the cold run saved (exact key hit).
- With a warm cache the `Rust test` job is no longer much longer than the other jobs. The
  workflow then takes about 3 minutes, of which ~1.5 min are `Rust check`/`Rust format` before
  the other jobs start.

Slowest tests in CI (warm run; 732 tests, 330 s of test time in all):

| Time (s) | Test |
| ---: | --- |
| 15.7 | `presets::tests::a_greenhouse_forcing_resolves_the_faint_young_sun` |
| 15.4 | `tectonics::matching::tests::splits_and_merges_keep_both_modes_identical_seed_0` |
| 14.5 | `tectonics::matching::tests::splits_and_merges_keep_both_modes_identical_seed_1` |
| 14.1 | `tectonics::matching::tests::splits_and_merges_keep_both_modes_identical_seed_2` |
| 12.5 | `planet::tests::altered_crust_samples_close_the_carbon_books` |
| 12.2 | `tectonics::matching::tests::incremental_matching_gives_the_same_result_as_full_scans_seed_3` |
| 11.7 | `tectonics::matching::tests::incremental_matching_gives_the_same_result_as_full_scans_seed_2` |
| 11.5 | `temperature::tests::low_latitude_plateaus_are_not_colder_than_the_free_air_around_them` |
| 11.3 | `tectonics::matching::tests::incremental_matching_gives_the_same_result_as_full_scans_seed_1` |
| 9.3 | `tectonics::matching::tests::incremental_matching_gives_the_same_result_as_full_scans_seed_0` |

Every run lists these on its summary page, and its `junit` artifact has the time of every test.
