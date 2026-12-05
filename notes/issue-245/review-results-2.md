# Review 2 of the explicit start inventory (#245, #250)

Reviewed: this branch's own commits 7279e0b, 8733045, 50b7962 (in `git diff 64bf59f 9f73b40 -- src README.md`), not the
changes merged from main (#241, #249). I did not run cargo; the caller reports fmt, clippy (also wasm32), doc and the tests
as passing.

**Verdict:** The start path is correct for the default start, `start_carbon = 0`, `--no-carbon-cycle` and with or without
the reduced gases. The removed items are gone from code, help and README. There are no blocking findings. Below are one
semantic inconsistency (minor, older than this branch), a few stale doc lines and some small suggestions.

## 1. Start path (`src/planet.rs`, `Planet::new`, ~l. 646–690)

- **Default start**: `Start::apply_state` sets `start_carbon = START_CARBON` and leaves `temperature.greenhouse_forcing` at 0.
  The `CarbonCycle` is first built from forcing 0 (minus the gas forcing). After that, `set_start_carbon` replaces the ratio,
  the forcing, `carbon`, `budget.initial`, the atmosphere, the alteration depth and the caps. The temperature forcing then
  becomes `co2_forcing + start_gas_forcing` with gases, or `co2_forcing` without. `fixed_co2_forcing = co2_forcing`.
  - With the gases, the CO₂ comes exactly from the inventory and the gases come on top (about −0.95 W/m² from the missing
    background CH₄, since barren sets `background_methane = 0`).
  - The budget's initial carbon equals `start_carbon`, so the books close.
  - I checked 2.75e21 mol by hand: 1.79e21 mol in the air, 0.82e21 dissolved CO₂ (0.04 mol/kg/bar × 10 bar × 2.05e21 kg) and
    0.135e21 DIC. That gives 10.0 bar. Correct.
- **`--no-carbon-cycle`**: the forcing is fixed at the 10-bar value (+99 W/m², plus the gases). It is consistent through
  `fixed_co2_forcing` (l. 1855–1861). Correct.
- **`start_carbon = 0` / `--co2`**: the forcing comes from `temperature.greenhouse_forcing`, as before. Correct.
- **Minor, older than this branch, now inconsistent** (planet.rs:649–660, 664). With the reduced gases on (the default),
  `--co2 X` treats `co2_forcing(X)` as the forcing of *all* gases, and the CO₂ makes up the rest. So the start's pCO₂ is
  not X. With barren's zero CH₄ the gas forcing is −0.95 W/m², so `--co2 1` starts at about 1.2 PAL.
  - The `start_carbon` path does the opposite: the CO₂ is exact and the gases come on top.
  - Sebastian defined `--co2` as "an explicit override of the start pCO₂", and the `--co2` help says it is the start's CO₂.
  - Suggestion: with `--co2`, use `fixed_co2_forcing = co2_forcing(X)` and set the temperature forcing to
    `co2_forcing(X) + start_gas_forcing`, the same as the inventory path. At minimum, document the difference.
- **Minor**:
  - `--co2 X` together with `--set carbon.start_carbon=Y` (Y > 0): the inventory silently wins over `--co2`
    (presets.rs:261; planet.rs:666).
  - With the default start, `--set temperature.greenhouse_forcing=…` is silently ignored unless `start_carbon=0`
    (`TODAY_LIKE_START` and koppen.rs:692 do set both).
  - Possible fixes: a `warn!`, a `check()` error, or one line in the help.
- **Minor**: the "Planet presets" log (main.rs:668–676) prints `greenhouse_forcing = 0` for the default start, which is
  misleading. `start_carbon` is logged next to it, and the real forcing follows in "The exogenic carbon of the start".
- **Minor**: the >36× warning (planet.rs:680) is only given on the inventory path, not for a large `--co2`.

## 2. Leftovers and stale docs

- None of these names remain anywhere in `src/` or README: `initial_sediment`, `InitialSedimentParams`,
  `PlatformEmplacement`, `dissolved_cover_carbon`, `altered_carbon_for`, `place_altered_carbon`,
  `reference_seafloor_uptake`, `add_start_carbon`, `platform_carbonate`, `biogenic_pelagic`. The `--set` names were removed
  from `TectonicParams::set`.
- Stale doc lines that still describe the faint-Sun default:
  - **presets.rs:51–52** (`co2_forcing` doc): "the ~0.5 bar that the default forcing of the start (+61.8 W/m²) needs". The
    default is now 10 bar and +99 W/m²; the extrapolation remark should name that.
  - **presets.rs:214–215** (`Start::co2` doc): "otherwise the greenhouse forcing offsets the faint Sun (see
    [`Start::greenhouse_forcing`])". It should say: otherwise the start's exogenic carbon, `START_CARBON`.
  - **presets.rs:376** (test doc): "the start needs ~0.5 bar". It should say: the forcing that offsets the faint Sun needs
    ~0.5 bar.
  - **carbon.rs:1260** (test doc): "Carbon added to the start (#208)". The test now *sets* the inventory (#245).
  - temperature.rs:147: "see `presets` for the forcing of a young planet under a faint Sun". This is still roughly true,
    but could point to `START_CARBON`.
- README l. 17–21 is up to date, though the line wrapping is ragged (l. 18–21). The `--co2` help (main.rs:208–213) is up
  to date.

## 3. Tests

- `seed_carbonate_cover` (tectonics/mod.rs:~1509, `#[cfg(test)]`) keeps the books the way `Simulation::new` does:
  - It resets `MassLedger`, `carbonate.initial` and `start_cover_budget(0..3)`, solves the sea level again and resets
    `initial_sea_level`. These are the same steps, in the same order, that `Simulation::new` runs after the plate setup.
  - It runs after `seed_subduction`, which does not book anything in the ledger, so nothing is lost.
  - The seeded sediment is outside the cover cohort (mixed/lifo 0). That is fine: `start_cover_cohort` marks the cohort
    later, which the cover-budget test does after `step`.
  - It covers only continental crust. The old generator also gave oceanic crust pelagic sediment, and with `carbonate`
    ooze. Tests that used `carbonate_planet(_, true)` now have no carbonate on the sea floor at the start. Since all tests
    pass, this only changes which parts of the code they exercise; no assertion was weakened.
- `carbonate_planet(_, false)` and `small_planet()` used to get a generated cover without carbonate (the default
  `TectonicParams` had the cover on). Now they start bare. No assertions were changed, so this is no weakening, but the
  planet tests now cover less with sediment present at t = 0.
- Removed assertions:
  - `assert_eq!(measured, initial)` in `altered_carbon_is_placed_exactly` went with the removed function, which is fine.
  - The faint-Sun tests were rewritten to use an explicit `faint_sun_forcing()`. They still test the same physics, so
    nothing was weakened.
  - `sediment.rs` now runs 10 steps instead of starting with a generated cover. This is reasonable.
- `TODAY_LIKE_START` (main.rs:2643–2649) hard-codes `61.76337115072935`. This is fragile if the young-Sun constant
  changes. A test that compares it with `presets` `faint_sun_forcing()` would catch drift (that helper is private to the
  presets tests).
- **Gap** (not a regression; there was no such test before either): no test builds a `Planet` and checks the start path
  end to end. Suggested checks:
  - pCO₂ ≈ 10 bar;
  - `budget().initial == START_CARBON`;
  - the temperature forcing equals `co2_forcing + gas forcing`;
  - `fixed_co2_forcing` under `--no-carbon-cycle`;
  - the `--co2` path.
  `the_start_carbon_gives_about_ten_bar` only checks the partition in `presets`.

## 4. Things that only served the removed generator

- `Simulation::solve_sea_level_for` (tectonics/mod.rs:1922) now has a single caller (`solve_sea_level_with_deficit`). The
  generator was the other caller, through `platform_ocean_volume`. It can be inlined; this is cosmetic.
- `generation::GradientNoise` / `fbm` / `sample` are `pub(super)` but are used only inside `generation.rs` now. The
  generator was the outside user. Narrowing the visibility is cosmetic, since the compiler does not warn about it.
- `surface_crust_mut` is now `#[cfg(test)]`, which is correct.
- `Simulation::new` still sets `carbonate.initial` and `start_cover_budget`. These are always 0 on a bare start, but they
  remain correct and are needed by `seed_carbonate_cover`, so keep them.
- `--cover-cohort` is time-based (500 Myr), not tied to the initial cover, so it stays useful.
- `barren()` no longer takes `TectonicParams`, which is clean.

## Physics note (for Sebastian, not a code bug)

`atmospheric_carbon` turns pCO₂ into moles with the molar mass of air (29 g/mol), as the model has always done. For a
CO₂-dominated column of 10 bar CO₂ plus ~1 bar N₂, the mean molar mass is ~42 g/mol. So the same 2.75e21 mol would be about
13–14 bar in a real atmosphere, or equivalently 10 bar would need ~2.2e21 mol. This belongs with #243 (the 1 atm climate
atmosphere). The number is Sebastian's chosen inventory, so this only affects how "10 bar" is read.
