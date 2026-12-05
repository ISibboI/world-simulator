# Review of notes/issue-232/plan.md (independent, read-only)

Overall: sound and complete in scope. The inventory of what goes (§1) matches a grep of the code.
The carbon-book changes (§2) and the #202/#234 handling (§3) are correct. Two problems the hold
used to hide need fixing, and the evaluation needs a few comparability fixes.

## Major

**M1. The volcanic aerosol source starts from zero (latent bug that the hold hid).**
`update_aerosol_sources` runs in the `Temperature` part of the step (planet.rs ~1109), before
`update_carbon` (~1378). Its guard `(state.ratio > 0.0).then_some(state.arc_plume_mantle_degassing)`
is always true, because `CarbonCycle::new` already sets `state.ratio`. So in step 1 `Sources::advance`
gets `Some(0.0)`, the 20 Myr smoothed degassing starts at 0, and the plan's run-mean would include
that 0. Before, `Sources::calibrate()` reset both values when the ramp-up ended, and the factor was 1
until then. Under the plan the volcanic factor would be ≈0 at the start and take tens of Myr to
recover. That means fewer CCN and darker clouds, a warm bias in exactly the 0–200 Myr window under
study, and it contradicts the plan's "factor exactly 1 at the first step". Fix: guard on a real
"has stepped" signal (e.g. `state.deep_water_temperature.is_finite()`, which is NaN until the first
step, or a `CarbonCycle::stepped()`). Add a test and log the volcanic factor in the new per-step line.

**M2. Choice of the volcanic reference: prefer Earth's absolute value, or have Sebastian decide.**
The run-mean `Σ D dt / Σ dt` needs no special time, but it has three drawbacks:
- It is self-referential: the factor measures departure from the run's own past, not a physical
  sulfate-per-degassing relation.
- It depends on the run length and keeps a bias from the low early degassing. At 200 Myr the mean
  still contains ~50 Myr at ~0.6–0.75 of the later level, so the factor stays ~1.05–1.1. At
  1000 Myr the factor is ~1.01.
- It adds state (sum and years) and a new concept.

#232's principle is to stop calibrating away model–Earth mismatches and let the physics show them.
By that principle the consistent choice is `EARTH_VOLCANIC_DEGASSING` as the default reference:
- no state;
- `calibrate()` and `Sources::reference` go away;
- deterministic and independent of the run.

Its cost is the known ~+0.002 albedo (≈0.5–0.7 W/m², slightly cooler) from the model's
~1.3–1.5× degassing. That is the same kind of real imbalance #232 accepts for weathering, and the
carbon cycle partly compensates it. Recommend Earth's absolute value. At minimum, list the choice
as a decision for Sebastian in the PR, and if the run-mean stays, document its bias.

## Minor

- **#202 gases, size the newly visible effect.** In the baseline the hold did not keep CO₂ flat:
  seed 0's log shows "CO₂ hold −7.5e18 mol" (~8% of the exogenic carbon), and pCO₂ fell from
  0.537 to 0.506 bar (−0.65 W/m²) in the first ~40 Myr. That was compensation for the gases (and
  the ocean mass). The plan's handling (CO₂ + gases with the cycle on, a constant CO₂ share with it
  off) is right. In results.md, report the gas forcing over 0–200 Myr separately so that its
  early warming is not attributed to the cycle.
- **#234 seeding.** Correct: the seed uses the law at the run's φ, it is ≥ 0 by construction, and
  the 1/φ mismatch goes. Document a one-step transient that now shows: the seeding happens after
  the first carbon step, so the arc return of the start's altered crust begins in step 2.
- **Smoothing and slab carbon.** Starting from the first step's raw rates is right. It also
  changes the existing `carbon.phi=1` path, which the #200, #233 and #234 checks used, so mention
  that in the results. Drop the `self.phi.is_some()` condition on the `slab_carbon` update.
- **Stale docs and comments to sweep:**
  - `CarbonPartition` doc formula and the `CarbonBudget::reduced_gases` doc
    ("…and the ocean's mass");
  - `CarbonState::{land_burial, seafloor_uptake}` ("while held");
  - the comment in `update_escape`;
  - `aerosol.rs` 116–120 and 268;
  - `presets.rs:349`, `viewer/mod.rs:128`, the CLI doc in `main.rs:130`;
  - the planet tests named "held and active" (2312/2364/2433).
- **UI.** Fine: one output row, no new input, so it is phone-safe. Tooltips are hard to reach on
  touch devices, so the row text alone should be clear, e.g. "Degassing / weathering 11.0 / 10.4
  Tmol C/yr". With the cycle off, the weathering shown is the climate's rate, not the burial; say
  so in the tooltip. Codec: FLOATS goes from 20 to 21 and VERSION from 15 to 16, which is right.
  Update the `ramp_up_end` use in `codec.rs:893`.
- **Evaluation comparability:**
  - (a) The baseline has temperature only in the 20 Myr snapshots. Compare minimum T and maximum
    ice at the same 20 Myr sampling, and use the per-Myr data only as extra detail for the new
    runs. The baseline's per-step carbon line (pCO₂, bottom water) supports a per-Myr CO₂
    comparison.
  - (b) Runtime: the baseline ran entirely on GitHub on two runner classes (1031–1488 s per
    seed). Submit with `--placement github` and compare per seed, or drop the runtime claim if the
    runs land elsewhere.
  - (c) Attribution: list each seed's baseline φ (1.0–1.5) next to its change in final CO₂ and T,
    so that the effect of φ = 1 can be separated from the effect of removing the hold.
  - (d) Add the volcanic factor and the gas forcing to the per-step line (see M1 and the #202
    point).

  With these, 8 barren seeds and 4 modern seeds answer the questions asked. Snowball risk is
  answered only coarsely; if no seed glaciates, say "0 of 8".
