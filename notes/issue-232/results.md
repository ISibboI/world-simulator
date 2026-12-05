# #232 results: φ = 1 without calibration, no ramp-up phase

Model: [plan.md](plan.md), with the changes after the [plan review](review-plan.md) (§7).
Independent evaluation: [review-results.md](review-results.md).
Code at `a75c049` (branch `agent/issue-232`, stacked on #237). Runs on GitHub runners:

- default barren, 8 seeds × 1000 Myr (`--duration 1000 --snapshot-interval 20`);
- `--biosphere modern --epoch 4`, 4 seeds, as a regression check and a record of the imbalance.

Baseline: #233's runs of `50df94b`. The #237 head `29ac598` adds only notes, so these are
#237's code: ramp-up phase, CO₂ held, φ calibrated at its end. Numbers come from
[`analyse.py`](analyse.py) (`analyse.py NEW_DIR BASE_DIR`). The new runs log the global mean
temperature and the ice every Myr; the baseline has them only in the 20 Myr snapshots.

Project goal: an Earth-like planet, not Earth. Earth values are orientation only.

## 1. Barren planet (default)

### Early trajectory (0–200 Myr)

Ensemble mean (min–max over 8 seeds). pCO₂ is per step; T is from snapshots for the baseline
and per step for the new runs.

| Myr | pCO₂ base (bar) | pCO₂ new (bar) | T new (°C) | ice new (%) |
|---|---|---|---|---|
| 1 | 0.537 | 0.528 (0.525–0.534) | 10.7 (8.8–12.3) | 7.4 |
| 5 | 0.510 | 0.519 (0.503–0.533) | 12.4 | 4.3 |
| 10 | 0.508 | 0.522 (0.491–0.550) | 12.7 | 4.0 |
| 20 | 0.508 | 0.532 (0.477–0.582) | 13.2 | 3.8 |
| 50 | 0.481 | 0.539 (0.469–0.600) | 14.0 | 3.0 |
| 100 | 0.452 (0.324–0.504) | 0.542 (0.487–0.586) | 14.6 | 2.7 |
| 150 | 0.458 (0.301–0.556) | 0.528 (0.420–0.584) | 14.8 | 2.3 |
| 200 | 0.489 (0.333–0.582) | 0.553 (0.417–0.602) | 15.2 | 2.2 |

Snapshot T at 20 / 100 / 200 Myr: base 12.9 / 13.9 / 14.5 °C, new 13.2 / 14.6 / 15.2 °C.

- **CO₂ falls only briefly and only a little.** It drops 3–6% over the first 4–12 Myr (seed
  minima 0.502–0.515 bar; seeds 4–6 dip later, to 0.39–0.49, which is weather in the tectonics,
  as in the baseline). By 20 Myr it is back at the start level, and it rises after that.
- **Why the issue's expected fall stays small.** The degassing does ramp up, but in step with
  the main sink. The smoothed tectonic rates start from the first step's (sources 1–2.6
  Tmol/yr in step 1) and reach ~9–10 Tmol/yr after 5–10 Myr. The seafloor sink scales with the
  same smoothed new crust, so it ramps up with them. Only the land sink (~3 Tmol/yr) acts in
  full from t = 0. Example, seed 0: sources 2.6 / 5.6 / 9.2 / 10.4 Tmol/yr at 1 / 2 / 5 / 10
  Myr, sinks 4.9 / 6.8 / 9.4 / 10.7. After ~5 Myr the two are about equal (the generator's
  #217 start is close to its steady degassing), so the hold had little transient to hide.
- **The baseline's fall over 0–30 Myr came entirely from the hold, not from the carbon
  cycle.** While the hold kept the total forcing fixed, the CO₂ offset the rise of the reduced
  gases (#202). Their forcing is counted against 700 ppb CH₄, and the barren start has none, so
  it starts at −0.95 W/m². It rises to −0.74 by step 2 and −0.30 ± 0.04 from 30 Myr on: up to
  +0.65 W/m². In the baseline the CO₂ gave that back, 0.537 → 0.506 bar (≈ −0.65 W/m²). After
  the ramp-up, the calibrated φ (> 1 in 7 of 8 seeds) drew the CO₂ down to ~0.45 bar. Now the
  gases' forcing simply adds to the CO₂'s. (The per-step log prints the forcing after the
  step's escape. The 1 Myr row of `analyse.py` at `a75c049` shows the state before the first
  escape step, 0.00; the code was fixed after the runs.)
- **Coldest state.** It is the generated start itself: per-step minimum 8.8–12.3 °C at step 1,
  with the most ice there (6–11% of the surface). Both recover within ~5 Myr, as the start's
  cold highlands and ice adjust, as in the baseline. After the first 20 Myr the new runs are
  never colder than 11.3 °C (snapshots). The lowest equatorial snapshot is 15.5 °C.
- **No glaciation and no snowball in 0 of 8 seeds.** Maximum ice after 2 Myr is 3–7%. #226's
  seasonal snow does not run away here, because the CO₂ does not fall far enough.

### Long-term state

| | base | new |
|---|---|---|
| pCO₂ 200–1000 Myr (bar) | 0.441 ± 0.084 | **0.529 ± 0.063** |
| pCO₂ at 1000 Myr (bar) | 0.336 ± 0.095 | 0.424 ± 0.075 |
| T 200–1000 Myr (°C) | 15.7 ± 0.8 | **17.1 ± 0.7** |
| T at 1000 Myr (°C) | 17.5 ± 1.1 | 18.1 ± 0.9 |
| permanently frozen 200–1000 Myr (%) | 2.7 ± 1.1 | 0.9 ± 0.4 |
| sources (Tmol/yr): ridges / arcs / plumes / metamorphic | 3.22 / 6.18 / 1.08 / 0.44 | 3.25 / 6.10 / 1.14 / 0.39 |
| sources total / sinks total | 10.9 / 11.0 | 10.9 / 10.9 |
| sinks: land / sea floor | 2.61 / 8.36 | 2.69 / 8.23 |
| volcanic aerosol source (× reference) | 0.98 | 1.42 (× Earth's) |
| exogenic carbon at 1000 Myr (10¹⁸ mol) | 107 ± 25 | 130 ± 19 |
| sediment carbonate at 1000 Myr (10¹⁸ mol) | 1280 ± 310 | 1480 ± 330 |

Per 100 Myr, the new runs are 0.05–0.10 bar higher in pCO₂ and 0.4–2.0 K warmer in every bin.
The per-100-Myr table is in the `analyse.py` output.

- **Degassing equals weathering**, as before (10.9 Tmol/yr each). The sinks settle where they
  balance the sources. With φ = 1, below the calibrated 0.98–1.53 (mean 1.21), they need a
  higher CO₂ and a warmer climate to do so: pCO₂ +20%, T +1.4 K. That is within the issue's
  expectation of a modest change.
- **φ = 1 causes the warming; the volcanic reference raises the CO₂ but does not warm.**
  - Per seed, the change in T tracks the baseline's φ (Spearman ρ ≈ 0.8, independent
    evaluation). Seeds 3, 5 and 7 (φ 1.29–1.53) warm by 2.2–3.0 K; seed 6 (φ 0.98) by 0.0 K.
    Per seed: ΔpCO₂ at 1000 Myr is −0.12 to +0.20 bar, ΔT over 200–1000 Myr is −0.03 to +3.0 K.
  - The size fits the physics. The barren sink is mostly seafloor weathering (92 kJ/mol), so
    the mean ln φ of 0.18 is made up mostly by ~1 K warmer bottom water.
  - The new volcanic reference (Earth's degassing, §3) makes the volcanic aerosol source
    1.42× instead of ~1×: brighter clouds (#225: ~0.002 albedo). The thermostat answers with
    more CO₂, not with a colder climate. Seed 6 shows this: CO₂ forcing +0.41 W/m², ΔT ≈ 0.
    About a quarter of the +20% pCO₂ is this compensation, and the rest is φ.
- **Less ice** (0.9% vs 2.7% permanently frozen): the warmer climate.

### Reservoirs and closure

- **Altered crust (#234):** ≥ 0 throughout. The minimum over the snapshots is 247–406 × 10¹⁸
  mol per seed, and it is 611 ± 110 at 1000 Myr (base 644 ± 120). The start's sea floor is now
  seeded with the same law, at the same φ (1), that alters later crust. The old ~1/φ mismatch
  is gone.
- **Marble and wedges ("in crust"):** 283 ± 94 × 10¹⁸ mol at 1000 Myr (base 325 ± 76), within
  the scatter.
- **Closure:** residual ≤ 1.7 × 10⁻¹⁴ of the reservoirs in every snapshot.

### Runtime

On GitHub: seeds 0–3 took 1222–1259 s (base 1439–1488), seeds 4–7 took 1519–1617 s (base
1031–1083). Each ensemble ran as two batches. If the two clusters are the two runner classes,
swapped between the ensembles, the new runs are slower on both: +7% and +17%. The local A/B
below settles it.

Local A/B on tktie (barren seed 1, 100 Myr, one core each, run at the same time): #237 head
151.9 s, #232 156.8 s, **+3%**. The removed code was not a measurable cost (the ramp-up check
every 10 Myr, a calibration window of ≤ 20 steps), and the added log line is negligible. The
+3% is within what a different trajectory costs: the runs diverge from step 1. The GitHub
spread comes from the machine classes.

## 2. Modern biosphere (regression check, record of the imbalance)

`--biosphere modern --epoch 4`, 4 seeds. Before, φ was clamped at 3 in every seed (the
balancing φ was 3.5–10).

| | base | new |
|---|---|---|
| pCO₂ at 1 / 5 / 10 / 100 Myr | 280 ppm, held until 30–40 Myr | 0.0004 / 0.012 / 0.017 / 0.012 bar |
| pCO₂ 200–1000 Myr | 0.0011 bar (4× PAL) | **0.0067 bar (24× PAL)** |
| pCO₂ at 1000 Myr | 0.00025 bar | 0.0037 bar (13× PAL) |
| T 200–1000 Myr | 24.6 ± 0.9 °C | **30.4 ± 1.0 °C** |
| T at 1000 Myr | 26.2 ± 1.4 °C | 32.9 ± 2.2 °C |
| sources / sinks (Tmol/yr) | 12.3 / 12.3 | 12.4 / 12.4 |
| sinks: land / sea floor | 5.47 / 6.87 | 4.40 / 7.95 |
| closure | ≤ 3 × 10⁻¹³ | ≤ 3.5 × 10⁻¹³ |

- **Within 10 Myr, the CO₂ rises from 280 ppm to ~0.017 bar (60× PAL) and T from ~10 to 28 °C.**
  The cause is that the published laws, with the modern biosphere, weather only a fraction of
  the model's degassing at today's CO₂ and climate. The balancing φ of 3.5–10 says the sinks
  are 3.5–10× too weak. The CO₂ rises until warming and CO₂ speed them up enough. It then
  falls slowly as the Sun brightens, the weathering thermostat at work.
- **This is the model's imbalance laid bare, as Sebastian asked.**
  - The baseline's hold logs already show it at 280 ppm and φ = 1: degassing 16.8 against
    weathering 2.15 Tmol/yr. The model's degassing is ~2× Earth's (12–15 against ~6–8 Tmol/yr).
    Most of the excess is arc degassing of subducted sediment carbonate, ~7 Tmol/yr.
  - Land weathering is CO₂-saturated (the plants' soil CO₂) and supply-limited: it rises only
    from 2.3 to 4.1 Tmol/yr between 12 and 29 °C.
  - So the balance falls on seafloor weathering, ×2.6 from the CO₂ and ×5.5 from bottom water
    warming from −1.9 to ~10 °C. That gives 61× PAL and 29 °C at 10 Myr (seed 0), with no
    overshoot (independent evaluation).
  - Reported, not fixed (#214, #229 relate). At 30 °C (seed 2 ends at 35.9 °C), the modern
    planet is not Earth-like, so the preset needs a decision (§4).
- **Altered crust:** ≥ 0 (minimum 128–222 × 10¹⁸ mol). The warmer, CO₂-richer ocean takes up
  more in the sea floor (seafloor sink 7.95 vs 6.87 Tmol/yr) and less on land.
- **Runtime:** 1404–1520 s against 1436–1515 s, same machine class: no change.

## 3. What changed besides φ and the hold

- **Volcanic aerosol reference:** Earth's subaerial degassing in the carbon cycle's
  coefficients. It used to be the planet's own at the end of the ramp-up. The model's subaerial
  degassing is 1.42× Earth's (barren) and 1.44× (modern), so the volcanic sulfate is that much
  higher. Early on, the low degassing of the first steps (smoothed over 20 Myr) keeps the
  factor at 0.65–0.9 for ~10 Myr: slightly darker clouds, a small early warm bias. `--set temperature.aerosol.volcanic_reference=…` sets another reference.
- **Latent bug fixed:** the aerosol update runs before the carbon step, and its guard was
  always true. So step 1 passed a degassing of 0, and the 20 Myr smoothing started from 0. The
  reset at the end of the ramp-up used to hide this. The first step now uses Earth's (1). The
  first carbon step's degassing is low (1–2.6 Tmol/yr), so the source starts at 0.65 in step 2
  and reaches its level of ~1.4 after ~50–100 Myr (the 20 Myr smoothing).
- **The `carbon.phi=1` path that #200, #233 and #234 used for checks changed:** the tectonic
  rates are now smoothed from the first step (before, never), and #196's booked slab carbon
  (`altered_crust_samples=0`) is averaged from the first step (before, NaN, so the step's own
  uptake was used).
- **One per-step log line:** `climate: mean T, permanent ice, forcing of the reduced gases,
  volcanic aerosol source`.
- **UI:** the "Ramp-up …" lines and the "(ramp-up)" on the collapsed button are gone. A
  "Degassing / weathering" output row (Tmol C/yr, "—" before the first step) is added under
  Climate. History frames are version 16.
- **Tests:** the carbon tests start active (settle, then double the spreading), φ is a plain
  parameter (> 0), the aerosol reference is tested, and the closure tests run over cycle
  off/on. The lake-ice viewer test uses 30 steps (seed 1). With the active start, its lakes are
  all frozen at 20 steps.

## 4. Decisions for Sebastian

1. **The volcanic aerosol reference:** Earth's absolute degassing (new default, slightly
   brighter clouds, ~+0.002 albedo), or the planet's own, e.g. its mean over the run.
2. **Modern preset:** with φ = 1 it settles at ~30 °C and 13–60× PAL. Options: leave it as
   the model's honest imbalance; or, in a follow-up, address the degassing (~2× Earth's;
   the main lever is the sediment-carbonate return at arcs, ~7 Tmol/yr) or the modern
   weathering laws (#214/#229). No tuning here.
