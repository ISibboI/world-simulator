# #208 plan review (independent)

Reviewed: `notes/issue-208/plan.md`, issue #208 and its comments, `src/presets.rs`, `src/main.rs`
(`Cli`, `Cli::parameters`, `build_planet`), `src/tectonics/mod.rs` (`Simulation::new`, params),
`src/tectonics/generation.rs`, `src/tectonics/initial_sediment.rs`, `src/planet.rs`
(`alter_sea_floor`, carbon ocean mass), `src/escape.rs`, `src/viewer/parameters.rs`,
`src/viewer/global.rs`, notes of #200, #232, #150. Nothing was built or run except a float check.

Overall: the phase split matches Sebastian's input/state rule and the phase order is sensible.
Phase 1 is small in code but changes the default planet a lot; the main gaps are one false
claim about bit-identity, a framing of the ocean volume that is stronger than the evidence, and
an evaluation that cannot separate the effects or catch the biggest risk (continents that never
grow).

## Blocking

1. **"Epoch 4 reproduces the old state hashes without the switch" is false for the abiotic
   preset.** Today `Biosphere::Abiotic` sets `platform_carbonate = 0.03` at every epoch. The
   ramp `0.03 + 0.17 min(e/1.5, 1)` gives 0.20 at epoch 4, so `--biosphere abiotic --epoch 4`
   (used in #190's comparisons) changes. Only `--biosphere modern --epoch 4` stays identical.
   Correct the claim in the plan, the PR and the docs, and add a test that pins exactly which
   combinations are unchanged. It also reverses an explicit decision in
   `notes/issue-200/initial-carbonate.md` (l. 78–79: "an abiotic run at a later epoch also
   starts at 3% … acceptable for a barren planet, which has no calcifiers"). The plan has to say
   why that decision no longer holds (see suggestion 1 for options).

2. **Exact equality at epoch 4 has to be guaranteed by construction, not by luck of
   arithmetic.** I checked: `0.65 + 0.35·(4−1)/3` is exactly `1.0` and `0.4·1.0` is exactly
   `0.4` in f64, and `1 + 0.5·(1 − 4/4) = 1`, so the formulas happen to land on the defaults.
   That is fragile (a reordering of terms or a change of a constant breaks it silently).
   `Epoch::apply_start` should return early for `gyr >= PRESENT_EPOCH` (as `Epoch::apply`
   already does for `PRESENT`), leaving the parameters untouched, and the fingerprint test in
   `presets.rs` should cover `Parameters::new` at epoch 4 and at e.g. 5.0 for both presets.
   Also: in `Cli::parameters`, `params.continental_fraction = self.continental_fraction` must
   become `if let Some(f) = …` after `Parameters::new`, or the epoch's value is overwritten.

3. **The ocean volume is presented as "not a fit to the freeboard"; that is overstated.** The
   literature gives a range, not 1.5×: Dong et al. (2021) only say the early ocean was larger
   *if* today's mantle holds more than 0.3–0.8 ocean masses; Korenaga et al. (2017) give
   3–4.5×10¹⁴ g/yr net regassing *since the early Proterozoic* (~2.5 Gyr), which alone gives
   1.55–1.8× at 2.5 Ga, i.e. more than the plan's 1.31× at epoch 1.5; Kurokawa et al. (2018)
   allow 1–3×. Choosing "half of Korenaga's rate" inside that range was clearly motivated by
   the 0%-flooded result at 1×. That is a legitimate choice, but say so: "1.5×, within the
   literature range of ~1–2×; with 1× an 8% planet's continents would stand entirely dry".
   And show the sensitivity (see Evaluation, item b), so Sebastian can see that the result is
   not hinged on one value. Also note the coupling with phase 3: a hotter mantle gives thicker
   oceanic crust and shallower ridges, i.e. smaller basins and *more* flooding, so phase 3 will
   have to revisit this start value (risk of double-counting the freeboard effect). Put that in
   the plan.

4. **The evaluation cannot attribute effects and does not test the main risk.** At epoch 0 the
   default run changes continental fraction (40 → 8%) and ocean (1 → 1.5×) at once against
   #238. Add, at minimum, a factor run: 8% with 1.0× ocean (and ideally 40% with 1.5×), 4 seeds,
   300–500 Myr, so that "warmer / higher CO₂ / less land weathering" can be attributed. The
   `--epoch 2` runs have no baseline at all: add `--epoch 2 --present-day-start` (4 seeds), or
   they only describe, not compare.

## Important risks the plan should address explicitly

5. **No net continental growth in the model.** #238's baseline loses up to ~40% of its
   continental area in 1000 Myr. Starting at 8% on a curve (Dhuime) that reaches 26% by 3.0 Ga
   — i.e. the end of a default 1000 Myr run — the model will likely sit at ≤ 8% or shrink. The
   start then contradicts the growth curve it is derived from. Phase 1 can leave this to phase 3,
   but the evaluation must measure it properly: felsic crust mass budget over time (arc
   production vs subduction erosion, sediment subduction, collision losses), continental
   fraction per 100 Myr, and a stated failure criterion (e.g. continental fraction < 4% or
   fewer than N landmasses at 1000 Myr is reported as a finding and becomes a follow-up issue).
   Note that loss terms scale with margin length, which is relatively larger for small
   continents, while arc production scales with trench length, which does not shrink — the
   sign at 8% is genuinely unknown.

6. **Generator at 8%.** `continents()` keeps the top `count` cells of `max(craton Gaussians) +
   fbm detail` with 7 cratons of radius 0.2–0.5 rad. At 8% the threshold sits high in that
   field: expect fewer than 7 bodies, more fbm-only specks/microcontinents and a larger share
   of margin (`continental_margin_width` is fixed in km, so small continents are mostly margin
   and coast-thinned). The planned smoke test ("plates and continents exist, fraction exact")
   is too weak. Measure at `--duration 0` for a few seeds: number and size distribution of
   continental bodies, share of margin cells, the solidity metric used in the 40% test, and
   compare with the 40% case. If specks dominate, scaling `continent_count` or the craton
   radius with the fraction is a generator change worth deciding *before* the long runs.
   Also run `--initial supercontinent` once at 8% (different code path, 11 plates).

7. **#213's steady start (21 plates) was chosen at 40%.** Basal drag is ×4 under continents
   and `CONTINENT_COHESION` shapes the partition around continents, so with 8% continents
   plates are faster and the partition is different; degassing and seafloor spreading (both
   tied to new crust) change. Measure plate count, speeds and degassing over 0–200 Myr per Myr
   against #238 and say whether the start is still "steady"; do not retune in this PR.

8. **Climate and carbon at ~5% land.** Barren #232 sinks are already land 2.6 / sea floor
   8.4 Tmol/yr; at 5% land the land sink nearly vanishes and the thermostat rests entirely on
   seafloor weathering (CO₂ and bottom-water dependence). Further effects to name in the
   expectations: the epoch's greenhouse forcing is computed with Bond albedo 0.3 for a
   40%-continent planet, so a darker ocean planet starts warmer and out of balance (an initial
   CO₂ transient is expected, not a bug); the carbon cycle's ocean mass follows the actual
   ocean volume (`carbon::ocean_mass(tectonics.ocean_volume())`), so 1.5× ocean means ~1.5×
   oceanic DIC at the same pCO₂ and a slower CO₂ response; the start's altered-crust seeding
   (#236) scales with oceanic area, so the plan's "3.4×10²⁰ mol at epoch 0" (a 40% number) will
   change — re-measure, do not quote. Initial pelagic sediment also covers 92% instead of 60%.

## Literature and derivation

- **Dhuime et al. (2012):** the abstract gives ~65% of today's volume at 3 Ga and net growth of
  ~3.0 km³/yr before and ~0.8 km³/yr after 3 Ga; the plan's ranges (2.9–3.4, 0.6–0.9) are
  fine if they come from the paper body — cite where. The derivation (7.2×10⁹ km³ from
  Cogley 1984; 3.15 × 1 Gyr ≈ 44% → ~21% at 4.0 Ga; 65% + 31% ≈ 96–100% today) is
  arithmetically right. Their curve is net (preserved + recycled balance), which is what a
  start state needs. Area ∝ volume is the neutral choice; say that Archean crust thinner
  (hotter mantle, weaker lithosphere) would mean *more* area, so 8% is the low side.
- **Korenaga et al. (2017):** rate quoted correctly, but it applies from the early Proterozoic
  on (see blocking 3); "their rate would give ~2×" holds only if extrapolated over 4 Gyr.
- **Dong et al. (2021):** "2.3 ocean masses today vs 0.7 for a mantle 300 K hotter" — I could
  not verify the 0.7 / 300 K pair offline; check against the paper. Also 300 K hotter is above
  the issue's ~100–200 K for 4.0 Ga; at 150–200 K hotter the capacity difference is smaller.
  Use the statement that matches the epoch's mantle temperature.
- **Flament et al. (2008)** argue for ~2–3% emerged land before ~2.5 Ga; the plan's 5.1% land
  at epoch 0 is consistent with "largely submerged", worth one line in the results.
- **Cover carbonate:** Grotzinger & James (2000) and Ronov (1980) are used consistently with
  #200. But the Earth record is in large part biologically mediated (microbial platforms) and
  partly preservation; for a barren model planet the stronger argument is the model's own
  approach time (~300 Myr to ~17%, #200). Either way the effect is small (it touches only
  the 60%-cover share of 8–31% continents).

## Suggestions

1. **Cover carbonate ramp:** either (a) drop it from phase 1 (keep 3% for abiotic at all
   epochs, as #200 decided; the model forgets the start in ~300 Myr anyway, and abiotic epoch 4
   stays bit-identical), or (b) keep it but ramp over the model's own relaxation time and say
   that it reverses #200. I prefer (a): least scope, no hash break, consistent with the
   follow-up "initial cover thickness by epoch", which should then take both cover thickness
   and cover composition together.
2. **Sensitivity of the ocean start (cheap):** `--duration 0` at 8% for 1.0, 1.25, 1.5, 2.0×
   (2–3 seeds each), report land, flooded share, freeboard. A table of this kind makes the
   choice transparent and costs minutes.
3. **Document the start-vs-run inconsistency:** a run from epoch 0 to epoch 1 ends with the
   model's continents and 1.5× ocean, while an `--epoch 1` start has 26% and 1.375×. That is
   inherent until #235/phase 3; state it in `presets::Epoch` docs and the CLI help so nobody
   reads the epoch start as the end of an earlier run.
4. **Switch design:** name and document `--present-day-start` so later phases' *state*
   starts (mantle temperature in phase 3, ocean in #235) fall under it too, while inputs (day
   length, radiogenic heat) do not; otherwise a second switch appears in phase 3. Add a test
   that the flag gives the fingerprint of the old `Parameters::new` at several epochs.
5. **UI (parameter panel only; one UI for desktop and web):** with `continental-fraction`
   becoming an `Option`, its field in `MAIN` shows empty. Show the epoch's value as egui hint
   text (e.g. "8% (epoch)") so phone/web users see what they get; no new rows. Put
   `present-day-start` next to `epoch` in `MAIN` (otherwise it lands under "More options"),
   using the existing checkbox, which already follows the touch-size and font rules. Make sure
   `ParameterPanel::args` / URL round-trip leaves it out when unset (existing `push_args`
   behaviour does). The "Continental crust" tooltip change in `global.rs` is fine.
6. **Logging:** log the start values (continental fraction, ocean volume, cover carbonate,
   and whether the switch is on) in the presets line *after* overrides, like the solar
   constant; analysts will need them to tell runs apart.
7. **Hash checks:** run the modern-epoch-4 and `--present-day-start` checks both native and
   with `--web-math` against #238's head at the same seeds; also run one new-start epoch-0.5
   check native vs `--web-math` (only arithmetic is added, so they should differ only where
   they differed before; confirm nothing new goes through `std` transcendental calls).
8. **Measures to add to `analyse.py`:** felsic budget terms (item 5), number/size of
   landmasses and continental bodies, margin share, plate speed oceanic vs continental,
   degassing per Myr 0–200, altered-crust and DIC inventories, escape water loss (1.5× ocean
   may shift the escape's floor/available water).
9. **Minor:** the abiotic "settled ~17%" vs "20%" for the ramp end — pick one and justify;
   the module doc line to remove is "Not covered: … the shorter day and the hotter mantle" —
   keep the shorter day until phase 2.

## Phase boundaries

Sound. Phase 2 (day length) is independent and its climate entry needs a scaling law, as
stated. Phase 3 is correctly `complexity: high`; it should explicitly list "revisit the
initial ocean volume and continental thickness/area" as dependent on mantle temperature
(blocking 3, suggestion 3). Leaving ocean evolution to #235 avoids duplication. Phase 1 has no
transcendental math, so `--web-math` is unaffected as claimed.
