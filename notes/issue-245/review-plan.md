# Issue #245: independent review of the plan

Reviewed `notes/issue-245/plan.md` against the code on `agent/issue-245` (= main at 8561459).
No build was run. Overall verdict: **the plan is sound and its key finding is right** (the
initial-sediment generator sets the default run's start CO₂, so it has to stay). Below are the
points it should add or change, in order of importance.

## 1. Bit identity of the default run

Checked, and fine if the plan is implemented as written:

- **`age_of_run`** (`src/sun.rs:95`): today `SOLAR_AGE - (PRESENT_EPOCH - epoch) + time / 1000.0`.
  With `epoch = 0.0`, `PRESENT_EPOCH - 0.0` is exactly `PRESENT_EPOCH`, so
  `SOLAR_AGE - PRESENT_EPOCH + time / 1000.0` (left-associative: `(SOLAR_AGE − PRESENT_EPOCH) + t`)
  gives the same bits. `EPOCH_ZERO_AGE + time / 1000.0` is the same too (`sun.rs:59` is the same
  subtraction). **Do not** reorder it to `SOLAR_AGE + time/1000 − PRESENT_EPOCH`. Keep or adapt
  the existing bit test in `sun.rs:302-307` for the new signature (old formula vs new, `to_bits`).
- **`TemperatureParams::epoch`** (`temperature.rs:139`, default `PRESENT_EPOCH` at `:322`): the
  default run sets it to 0 (`presets.rs:314`), so replacing `age_of_run(self.epoch, …)` in
  `temperature.rs:386-387` and `planet.rs:1785` (escape's `sun_age`, XUV) by `age_of_run(…)` from
  epoch 0 is identical for runs. It is not settable via `--set` (not in `TemperatureParams::set`)
  and not in `state_hash` (`planet.rs:1009`). Only users of `TemperatureParams::default()` change:
  their brightening becomes epoch 0's instead of today's for `time > 0` (tests in
  `temperature.rs` ~2111–2541 and `planet.rs:2288/2306/2526`; most use time 0). Expect at most
  small changes there; the plan already mentions this. Note: the plan does not list
  `planet.rs:1785` explicitly; it must be changed too.
- **Solar constant / forcing at start** (`presets.rs:250-305`): `sun::solar_constant(age_of_run(0,0))`
  and `(S₀ − S)(1 − α)/4 .max(ZERO_CO2_FORCING)` — keep the exact expressions (incl. the `.max`
  on the `--co2` branch).
- **Ocean volume**: keep `tectonics.ocean_volume *= 1.5` (`presets.rs:371`; the factor is exactly
  1.5 at gyr 0: `1 + 0.5·(1 − 0/4)`). Don't replace it by a literal like `2.0025e18`, whose bits
  may differ from `1.335e18 * 1.5`.
- **Order**: today defaults → biosphere → `Epoch::apply` (temperature) → `apply_start`
  (tectonics/carbon) → CLI flags (`main.rs:611-623`) → `--set` (`main.rs:624-633`). The preset
  steps write disjoint fields, so their mutual order does not matter, but all must stay before
  `--set` (so that `--set ocean_volume=…`, `initial_sediment.*`, `carbon.unaltered_start` win, which
  the viewer tests below rely on).
- **`--no-initial-sediment`** is indeed a no-op at epoch 0: `enabled` is already false
  (`presets.rs:373`) and `Simulation::new` (`tectonics/mod.rs:1112-1133`) still takes the
  `dissolved` branch either way. Removing it cannot change the default run.
- **`run_duration`** (`main.rs:649-652`): `MAX_EPOCH - 0.0` is exact, so
  `(MAX_EPOCH * 1000.0 / dt).floor() * dt` is identical.
- **`--co2`**: keep the `co2 > 0` check of `Epoch::new` (`presets.rs:239-241`) in the new start
  type (the plan does not mention it), and the `> 36` warning (`main.rs:675`).

**Verification addition.** The state hash covers elevation, crust, precipitation, discharge
and temperature, not the CO₂, ocean volume or escape state directly. Besides the hash lines,
diff the numeric log lines of baseline vs branch (the "carbon of the start's cover…" and
"sea floor of the start is unaltered" lines in `planet.rs:633/646`, and the per-step `carbon:`
lines). The "Planet presets" line (`main.rs:710`) changes on purpose (biosphere/epoch/ga fields).
Also add a unit test that `run_duration` for `--duration 10000` is 5904 at `dt = 1`
(replaces the `--epoch=5.5 → 404` test in `viewer/parameters.rs:752-756`).

## 2. Things the plan misses

- **The "would end at once" check is not impossible from epoch 0** (`main.rs:588-596`): with
  `--dt` > 5904 Myr, `run_duration` is `floor(5904/dt)·dt = 0` while `duration > 0`. Keep the
  check, reworded (the time step is longer than the time until 1.2 S₀); replace the test
  `--epoch=5.904 → "end at once"` (`viewer/parameters.rs:751`) by e.g. `--dt=6000`.
- **`src/viewer/lighting.rs`**: `SunView::new(epoch, time, season)` (`:107-108`, called from
  `viewer/mod.rs:1633`) and its tests (`:183`, `:215-224`, `:244` "77%" at epoch 0.5) need the
  new `Sun::of_run(time)` signature: present = `time 4000`, epoch 0.5 = `time 500`. The plan's
  viewer section does not name this file. Also `sun.rs:290`
  `assert_eq!(Sun::of_run(PRESENT_EPOCH, 0.0), Sun::at_age(SOLAR_AGE))` becomes
  `of_run(4000.0)`, which may differ from `SOLAR_AGE` by an ulp ((4.57 − 4) + 4); use `at_age` or
  a tolerance.
- **Intra-doc links that will break `cargo doc` under deny**: `crate::presets::Epoch` in
  `sun.rs:9` and `temperature.rs:136`; `crate::presets::Biosphere` in `carbon.rs:55` and
  `aerosol.rs:78`; `crate::presets::Biosphere::Abiotic` in `reduced.rs:54`; inside presets,
  `[`Epoch::greenhouse_forcing`]` in the `ZERO_CO2_FORCING` doc (`presets.rs:95`), `[`Start`]`,
  `[`Epoch::is_rain_out`]`, etc. The plan names only carbon.rs.
- **Other doc/text references** to update: `sun.rs:22, 30-31, 56-57, 87-94, 138, 287`;
  `viewer/global.rs:447` ("--epoch sets the start"); `viewer/modes/mod.rs:170` and
  `viewer/modes/realistic.rs:17` (`--biosphere abiotic`); `viewer/mod.rs:521-525`;
  `carbon.rs:156-159` (`unaltered_start` doc speaks of "the epoch's forcing");
  `tectonics/initial_sediment.rs:1-25` (module doc: "a sedimentary shell from its earlier
  history" — now mainly the measure of the start's CO₂, cover only via `--set`), `:77`, `:121-126`;
  the `Biosphere::Abiotic` doc (`presets.rs:106-113`: numbers measured at epoch 4 vs modern);
  `main.rs:150-151, 210-254` help texts and `MOIST_GREENHOUSE` doc.
- **`viewer/parameters.rs` tests**: `kinds("biosphere")` as the `Kind::Choice` example (`:616`)
  → use `initial` (also a value enum); the round-trip test (`:628-665`) uses
  `--biosphere=modern` and `--epoch=0.5` → e.g. `--initial=…` and `--continental-fraction=0.3`;
  `--epoch=-1/7/5.904/5.5` (`:748-756`) → see above.
- **query.rs** (`:182, 190, 229, 234`): pure string conversion, `epoch=-0.5` only tests a
  negative value; any option works (e.g. `continental-fraction=-0.5` or `co2=-0.5`).
- **Viewer `abiotic` flag** (`viewer/mod.rs:706, 780`): "always true" makes the vegetated
  rendering unreachable at run time (only tests with `abiotic: false` reach it). That is
  acceptable under "keep general biotic mechanisms", but consider deriving it from the
  parameters (e.g. `carbon.plant_factor`/`land_albedo` differ from the barren preset) so that a
  `--set` biosphere would show vegetation; otherwise say in the PR that it is dead until biotics
  return. Minor; Sebastian may decide.
- Old web links with `epoch=`/`biosphere=`/`present-day-start` fail with clap's "unexpected
  argument". Only subdivisions and render mode are stored in localStorage (`web.rs:217-263`), so
  no stored state breaks. Mention it in the PR.
- CI workflows (`.github/`), `web/`, `Trunk.toml`: no references (confirmed).

## 3. Keeping `initial_sediment.rs` and `initial_sediment.enabled`

Justified. In the default run `enabled = false, dissolved = true`, and `Simulation::new`
(`tectonics/mod.rs:1114-1133`) runs `add_initial_sediment`, measures its carbonate
(`dissolved_cover_carbon`), restores crust and sea level; `Planet::new` (`planet.rs:625-655`)
adds that carbon (plus the unaltered sea floor's) to the start CO₂ and replaces the greenhouse
forcing. Removing the generator changes every default run; all its parameters
(`platform_carbonate`, `platform_ocean_volume`, `platform_emplacement`, …) feed that measure.
`enabled` stays useful as a `--set` switch (the sediment viewer test) and as the struct default
(`true`) for the tectonic unit tests (`initial_sediment.rs:431ff`, `:647ff`). The open question
for Sebastian (explicit start carbon inventory instead of a generated-cover measure, a hash change,
separate issue) is the right framing.

## 4. Test replacements

The plan's `--set ocean_volume=1.335e18` alone does **not** reproduce `--present-day-start`:
`Start::PresentDay` skipped all of `apply_start`, i.e. the old tests had today's ocean **and the
generated cover** (`enabled = true`), `dissolved = false` and `unaltered_start = false` (so no
extra start CO₂, forcing = the faint-Sun compensation only). With only the ocean override the
planet starts bare, with the much higher dissolved CO₂ and an unaltered sea floor; temperature,
Köppen (`climate.rs:365`), moisture, wind, lake-ice (`realistic.rs:1966`, seed 1 + steps) tests
could change and need re-tuning.

Recommendation: a test-only constant (e.g. in `main.rs` tests or `viewer` test helpers)

```
--set ocean_volume=1.335e18 --set initial_sediment.enabled=1
--set initial_sediment.dissolved=0 --set carbon.unaltered_start=0
```

All four names are settable (`tectonics/mod.rs:457-470, 512`, `carbon.rs:251`). The defaults
of these fields are exactly those values (`tectonics/mod.rs:409`, `initial_sediment.rs:132/149`,
`carbon.rs:191`), so the parameters equal the old present-day start bit for bit and the viewer
tests (ocean_currents, crust_age, crust, climate, moisture, sediment, temperature, wind,
realistic ×2) need no re-tuning; `a_planet_in_sediment` then gets its cover as before. If a
minimal set is preferred per test, at least note that `--set temperature.greenhouse_forcing=…`
is replaced in `Planet::new` (`planet.rs:641-648`) whenever `dissolved`/`unaltered_start`
add carbon, so a "forcing override" (plan, Köppen) only acts directly with those two off.

Köppen test (`koppen.rs:682`, `--biosphere modern --epoch 4`): no exact equivalent without
undoing the whole barren preset. Suggest the four overrides above plus
`temperature.solar_constant=1361` and `temperature.greenhouse_forcing=0` (today's Sun on the
barren planet; at t = 0 the brightening rate does not matter); add the climate-relevant biotic
overrides (`temperature.land_albedo`, `climate.budyko_omega`) only if Group A still is missing.

`main.rs` test `the_epoch_start_and_its_overrides`: the replacement (ocean 1.5×, crust 0.4, no
cover, `--set ocean_volume` wins) is fine; add `dissolved` and `unaltered_start` set, and that
the four overrides above give back the defaults.

presets tests: `the_young_sun_is_fainter`, `the_climate_follows_the_brightening_sun` and
`greenhouse_forcing_offsets_…` can keep their physics checks via `sun::solar_constant(age)` /
`Sun::at_age`; the faint-young-Sun climate test at epoch 0 will still discriminate (0.74 S₀
unforced is a snowball), with the "today" reference built by setting solar constant 1361 and
forcing 0 directly. Keep `abiotic_preset_changes_only_its_parameters` as "defaults + barren
differ only in the listed fields".
