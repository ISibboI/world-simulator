# #208 remainder: implementation plan

Issue: <https://github.com/ISibboI/world-simulator/issues/208>. Gap analysis:
[remaining.md](remaining.md). Review of this plan:
[review-remaining-plan.md](review-remaining-plan.md) (what was taken from it is at the end).
Written 2026-12-19 against main `f457382` for an agent that has not seen the research. Line
numbers are of that commit; find the items by name if main has moved.

**Framing (Sebastian).** An Earth-like planet, not Earth: judge by physical plausibility
(processes, conservation, plausible ranges), not by Earth's present-day numbers. Effects of the
~110 km cells are accepted (#64); explain them. Barren planet, epoch 0 start. For the mantle and
the plates lean towards Korenaga's mechanisms, as physics, not forced. Physics over tuning: no
parameter is fitted to a target; every number below is from the literature or already in the
code.

## Overview

| step | what | code | new seed runs | effort |
|---|---|---|---|---|
| **0** | long runs to the present day, analysis | none (one script) | 7 × 4000 Myr | ~½ day + ~4 h of runs |
| **B** | ridge melt from the melting column instead of the provisional line | `crust.rs`, callers | 8 × 300 | ~1 day |
| **A** | sea-floor elevation follows the mantle temperature (residue buoyancy, thermal amplitude) | `crust.rs`, `lithosphere.rs`, callers | 8 × 300, 8 × 1000, 8 × 4000, 2 × 200 | ~2 days |
| C | core heat and plumes over time: optional, **not recommended now**, own issue | — | (16, own task) | ~3 days |

Order: 0, then B, then A (A's residue term is proportional to the extra melt, which B changes).
0 needs no decision and can start at once. B and A go into **one branch and one PR**
(`agent/issue-208-remaining`, two commits; they touch the same functions).

Runs in total: **41 new**, at most 58 with the reserves (§ Runs). The cap is ~48–60.

Notes of the work go to `notes/issue-208/remaining/` (`results-longrun.md`, `results.md`,
`evaluation.md`, scripts), linked from the PR.

---

## Step 0: does a run reach the present day plausibly? (no model code)

### Why

One seed has gone past 1000 Myr: the 5000 Myr run on main (seed 0), which is plausible at the
present day (1333 °C, 6.6 km ridge crust, 34% land, [remaining.md § The long run](remaining.md))
and aborted at 4934 Myr with zero-thickness ridge crust. This step adds the other seven seeds,
so that the present day is judged on 8 seeds, and fixes the baseline for A and B.

### Runs

1. Seed 0 is `~/baselines/runs/f457382-s0-5000myr` (read-only, registered in
   `~/baselines/INDEX.tsv`): valid to 4930 Myr; it stopped at 4934 Myr (lake volume 3.7 × 10³⁵ m³,
   then the temperature, then `sheet.rs:1876`'s runaway check). Use its first 4000 Myr.
2. Submit seeds 1–7 with the same model and arguments, 4000 Myr:
   `runs submit --seeds 1-7 --source f457382 --args "--duration 4000 --snapshot-interval 100
   --cell-dump" --out ~/baselines/runs/f457382-main-s1-7-4000myr`, then `runs wait <id>` in the
   background. Append a row to `~/baselines/INDEX.tsv`. Seed 0 took 7537 s locally for 4934 Myr, so a 4000 Myr
   run is ~1.7 h locally and ~2.5–3 h on a GitHub runner (1000 Myr: 31–41 min); the runners'
   limit is 6 h. (main has since gained #305, docs and notes only: `f457382`'s model is main's.)
   - If main has moved since `f457382` in a way that changes results (state hash of seed 0 at
     50 Myr differs), run seeds 0–7 at the current main instead (8 runs,
     `~/baselines/runs/<sha>-main-8x4000`) and use that for A and B.
3. Always 6 subdivisions (the default). No other arms.

### Analysis

A script `notes/issue-208/remaining/longrun.py` (Python, standard library; model:
`notes/issue-208/phase3/analyse.py`) that reads the snapshot blocks of `seed-*/log.txt` and
prints, every 500 Myr, mean and range over the seeds of:

- mantle: T_p, mantle radiogenic heat, oceanic and continental loss, Urey ratio, dT_p/dt;
- sea floor: thickness of new oceanic crust, depth of < 5 Myr and ≥ 100 Myr floor, sea-floor
  production (km²/yr), mean plate speed, number of plates, largest plate;
- continents: continental share of the cells, continental and felsic mass, the crust mass
  budget's terms (arcs, subducted sediment, subduction erosion, foundering), thickness 10/50/90%;
- water: ocean share of the surface, land, flooded share of the continental crust and freeboard
  (as #299's `budget.py`/`logseries.py` on `agent/issue-299` compute them from the cell dumps),
  the sea-level budget's terms, water lost by escape;
- climate: global temperature, pCO₂, sources and sinks, permanent ice, day length, solar
  constant;
- numerics: carbon closure, sea-level budget remainder, unsettled velocity solves, runtime per
  1000 Myr.

### What counts as plausible (bands, not targets)

Stated beforehand. A value outside its band is a **finding to explain by its mechanism**, not a
number to tune towards.

| quantity at 4000 Myr unless stated | band | basis |
|---|---|---|
| T_p | 1250–1450 °C, falling monotonically after the peak (seed mean) | Earth's ridges sample ~1280–1400 °C (Herzberg et al. 2007; Dalton et al. 2014) |
| dT_p/dt at 4000 Myr | −30 to −150 K/Gyr | 50–100 K/Gyr petrological (Herzberg et al. 2010); 50–190 from the heat budget (Jaupart et al. 2015) |
| mantle Urey ratio | 0.2–0.5 | Korenaga 2008; Jaupart et al. 2015 |
| new ridge crust at fast spreading | ≥ 3 km at every snapshot up to 4000 Myr | thinner means the linear law is being used far outside its range (→ B) |
| felsic crust mass | within ±25% of its 500–1000 Myr mean; trend over 2000–4000 Myr within ±5%/Gyr | near-steady crust (Korenaga 2018; decision on #239) |
| continental share of the surface | 20–45% | — |
| land | 5–40%; expected to rise over 1000–4000 Myr (explain if not) | emergence as the basins deepen (Flament et al. 2008) |
| global temperature | 0–40 °C at every snapshot; no snowball (ice < 50%) | habitable range |
| day | 24.0 h (by construction) | — |
| mean plate speed | 1–10 cm/yr; no runaway abort | — |
| budgets | carbon closure < 10⁻⁹; sea-level remainder < 10⁻³ m | conservation |
| runtime | per 1000 Myr not more than 2× the first 1000 Myr | — |

### Outcome and gates

Write `notes/issue-208/remaining/results-longrun.md` (table every 500 Myr, the bands, one
paragraph per finding with its mechanism; name the margin cells' 4–5 TW (#272) where the
mantle's undershoot is discussed: an accepted grid effect).

- **Gate B.** Met by seed 0 already: ridge crust is below 3 km from ~4500 Myr and zero at
  4900 Myr, and the run aborts. B is required. Record in the results how many of the other seeds
  are still above 3 km at 4000 Myr.
- **Gate A.** None: A is a consistency fix. Step 0's flooding series is its baseline.
- Anything else outside a band and not explained by B, A, #235, #274, #298, #299 or #304: a new
  issue with labels (`geology`, plus `bug`/`enhancement`), linked from the results. Do not fix
  it in this task.

---

## Piece B: ridge crust from the melting column

### Physics

Mantle rising under a ridge starts to melt where its adiabat crosses the solidus, at a pressure
`P₀ = (T_p − T_s0) / (dT_s/dP − dT_ad/dP)`, and melts further by a nearly constant productivity
`dF/dP` on the way up (Klein & Langmuir 1987; McKenzie & Bickle 1988; Langmuir, Klein & Plank
1992). In the triangular melting regime of passive spreading the crust is the integral of the
melt fraction over the column, `h = (dF/dP) P₀² / (2 ρ_c g)`: **quadratic in `T_p − T_s0`**
(Langmuir et al. 1992, their eq. for crustal thickness; Forsyth 1993).

The code already has every constant:

- `SURFACE_SOLIDUS` = 1120 °C (dry peridotite solidus at the surface, Hirschmann 2000;
  `thermal.rs:75`, `lithosphere.rs`), with melting starting at ~2 GPa at 1350 °C and ~3.7 GPa at
  1550 °C, i.e. `dT_s/dP − dT_ad/dP` ≈ 115 K/GPa;
- `OCEANIC_THICKNESS` = 7 km at the reference 1350 °C.

So `h(T_p) = 7 km × (max(T_p − 1120, 0) / 230)²`, no free parameter. The implied productivity is
`2 h ρ_c g / P₀²` = 2 × 7000 × 2900 × 9.81 / (2.0 × 10⁹)² = **10%/GPa**, the standard value
(10–12%/GPa: Langmuir et al. 1992; McKenzie & Bickle 1988), which is the check that the law is
consistent with the constants rather than fitted.

| T_p (°C) | 1200 | 1262 | 1300 | 1350 | 1450 | 1550 | 1575 | 1600 |
|---|---|---|---|---|---|---|---|---|
| linear, main (km) | 0 | 0 | 3.0 | 7.0 | 15.0 | 23.0 | 25.0 | 27.0 |
| column (km) | 0.8 | 2.7 | 4.3 | 7.0 | 14.4 | 24.5 | 27.4 | 30.5 |

Literature: 25–35 km at 1500–1600 °C (Herzberg et al. 2010); ~1 km per 12–16 K near the
reference (McKenzie & Bickle 1988; the column law's slope there is 61 m/K, the line's 80).

Limits of the law, to state in the code's docs and the results:

- **It crosses today's line.** Thinner than the line between 1350 and ~1495 °C (by up to
  0.7 km; roughly 1600–2700 Myr of a run), thicker above and below.
- **Hot end (> ~1500 °C), three simplifications**, each of which lowers the real thickness
  somewhat: clinopyroxene runs out at F ≈ 0.2–0.25 and the productivity drops; the melting
  column ends at the base of the crust it makes, not at the surface; the solidus curves at
  > 3 GPa. The literature's 25–35 km brackets them.
- **Cold end.** The crust goes to zero at the solidus, 1120 °C. At the long run's
  ~85 K/Gyr the mantle is at ~1175 °C at 5900 Myr, the longest run (0.4 km of crust), and at
  1120 °C only after ~6500 Myr. That zero is physical (ridges stop
  melting), but the code must survive it: the audit below covers it.

Not changed: the slow-spreading factor `1 − exp(−rate / 1 cm/yr)`, the density law (MgO of the
primary melt, Herzberg et al. 2010), the extra-melt tracer's definition
(`1 − H₀ρ₀/(Hρ)`), arc melt.

A consequence to state in the results: the ridge CO₂ per melt (`ridge_carbon_per_melt`,
`thermal.rs:466`) is `column × H₀ρ₀ / (Hρ)`. With the column law the CO₂ **per area of new sea
floor** stays `∝ column` exactly as today (×1.87 at 1550 °C); only its split per kg of melt
changes. No carbon number should move through this path beyond what the changed crust thickness
causes elsewhere.

### Design

- Law selected by a switch **`thermal.melt_column`** (default on once accepted; `=0` is main bit
  for bit). The functions that need it are free functions of the excess temperature
  (`normal_ridge_thickness`, `ridge_crust_thickness`, `ridge_excess_melt`,
  `new_normal_ridge_crust`, `ridge_carbon_per_melt`; ~37 call sites, half of them tests, in
  `crust.rs` 15, `thermal.rs` 7, `lithosphere.rs` 5, `boundaries.rs` 3, `underplating.rs` 3,
  `activity.rs` 2, `mod.rs` 2). Recommended: a small `Copy` type, e.g.
  `pub struct RidgeMelt { column: bool }` in `crust.rs` with these functions as methods, built
  from `ThermalParams` and carried where the mantle excess already is (`MantleThermal`, next to
  `coupling`; `Coupling::new` gets it for its reference columns). `RidgeMelt::LINEAR` for the
  tests that pin main's numbers.
- `thickness(excess) = OCEANIC_THICKNESS * r * r` with
  `r = ((REFERENCE_MANTLE_TEMPERATURE + excess − SURFACE_SOLIDUS) / (REFERENCE_MANTLE_TEMPERATURE − SURFACE_SOLIDUS)).max(0.0)`.
  At `excess = 0`, `r` is exactly 1.0 and the thickness exactly 7000.0: **the 1350 °C plumbing
  check keeps its hashes with the switch on** (as for every coupling of #275). No transcendental
  math (nothing for `src/math.rs`).
- Move `SURFACE_SOLIDUS` to one place (`crust.rs` or `eclogite.rs` next to
  `REFERENCE_MANTLE_TEMPERATURE`) and use it from `thermal.rs:75`, `lithosphere.rs:58` and
  `underplating.rs:44`, which each hold a copy today.
- Docs: `crust.rs` (remove "provisional"), `thermal.rs` module docs, the `--set` help if it
  lists switches.

### Cold-mantle audit (part of B)

The mantle will be below the reference late in long runs, which no test covers. Read each of
these with `excess < 0` and add a unit test at 1100, 1150, 1250 and 1300 °C where it has none
(1100 and 1150 °C: at and near zero crust, where `ridge_excess_melt`'s `.max(1.0)`,
`crust.rs:99–100`, gives a tracer of about −2 × 10⁷ on a zero-thickness crust):

- `ridge_crust_density` (clamps to `OCEANIC_DENSITY`: keep), `ridge_excess_melt` (negative:
  intended), `Crust::excess_melt_mass`, `excess_melt_thickness`, the reference column
  (`crust.rs:628–670`) and the oceanic class test (`crust.rs:812`) with a negative tracer;
- `depletion_buoyancy` (`lithosphere.rs:949`, `.max(0.0)`): keep for the slab column; A uses a
  signed version for the elevation and says so;
- `Coupling::new` below the reference: viscosity > 1, drag, lid and `LidShape` (the dry depth
  shrinks towards 0 at 1120 °C), `arc_melt` < 1, bending factors finite and monotone;
- `underplating.rs:238`, `eclogite.rs:841–866`, `activity.rs:383` (division by a crust thickness
  that may be tiny);
- one simulation smoke test: icosphere(4), `thermal.start_temperature=1250`, `evolve=0`, 20
  steps: finite state, ridge crust > 0, the mass ledger and the heat budget tests' invariants
  hold. The same with the switch off documents what main does (zero-thickness crust) without
  asserting on it beyond "does not panic", if that holds; if main panics there, record it in the
  results and assert only for the column law.

### Tests

- values: 7000 m exactly at 0 K; 24.5 km at +200 K; 2.7 km at −88 K; 0 at and below −230 K;
  monotone and convex over −230…+300 K;
- implied productivity 10 ± 1 %/GPa from the constants (guards the derivation);
- `ridge_carbon_per_melt × thickness × density` equals `column × H₀ρ₀` for both laws;
- the tracer: `ridge_excess_melt` of new crust reproduces `1 − H₀ρ₀/(Hρ)`; mixing tests
  unchanged;
- switch off: existing tests that pin 23 km / 0.70 keep passing with `RidgeMelt::LINEAR`;
- hashes: `--set thermal.melt_column=0` equals main (seed 0, t = 0 and 50 Myr; also
  `--web-math`); switch on with `--set thermal.start_temperature=1350 --set thermal.evolve=0
  --set thermal.crust_heat_decay=0` equals main's 1350 °C plumbing check.

---

## Piece A: the sea floor's elevation follows the mantle temperature

### Physics

Isostatic elevation of oceanic lithosphere has three parts: the crust, the temperature of the
lithospheric mantle (thermal subsidence), and the composition of the lithospheric mantle. The
model's `Crust::dry_elevation` (`crust.rs:553–558`) has the first two, calibrated at 1350 °C.

1. **Depletion buoyancy.** Melt extraction leaves a residue that is lighter than fertile
   peridotite: `Δρ/ρ ≈ β F` with β = 0.02–0.06 (0.4–1.1% lighter at F = 0.2, Schutt & Lesher
   2006; Jordan 1979; Oxburgh & Parmentier 1977). Integrated over the residue column the
   buoyancy is `β ×` the mass of melt extracted, i.e. of the crust. The reference crust's
   residue is inside the calibration (GDH1's ridge depth); a hotter mantle's **extra** melt
   leaves extra residue. The code has this number already: `DEPLETION_BUOYANCY` = 0.04 and
   `depletion_buoyancy(crust)` (`lithosphere.rs:85–89, 949`), used for the slab column and the
   subduct-or-resist decision, not for the elevation. The
   reason to add it is consistency within the model. (Korenaga's freeboard papers are not cited
   as support: `phase3/ocean-volume.md` reads Korenaga, Planavsky & Evans 2017 the other way,
   and the paper was not re-read; decision 2 names this.)
2. **Thermal amplitude.** The subsidence of a cooling plate is `∝ α (T_m − T_s)` (Parsons &
   Sclater 1977; Stein & Stein 1992). The model scales the heat flow, slab pull and ridge push by
   `s = (T_p − 10)/(1350 − 10)` (`Coupling::thermal`, `lithosphere.rs:807`; `thermal.rs`), but
   `thermal_uplift(age)` is unscaled.

Anchor for (2): the model compensates against fully cooled oceanic lithosphere
(`COMPENSATION`), and normal continental crust gets no thermal uplift (`thermal_weight` = 0):
continents and old sea floor are both "fully cooled". A hotter mantle makes both contract more
against a ridge column, so relative to them only the **uplift of young lithosphere** grows:
`s × thermal_uplift(age)`. (Relative to the ridge, old floor and continents are deeper by the
same amount; the sea level is solved from the water volume, so only relative heights count.)

Sizes at 1575 °C (new ridge crust 25 km, 2980 kg/m³, tracer 0.73, s = 1.167; with B 27.4 km):

| term | dry | under water (×1.45) | range |
|---|---|---|---|
| residue, every hot-made sea-floor column | +660 m | +950 m | 480–1430 m for β 0.02–0.06 |
| thermal amplitude, ridge crest | +350 m | +510 m | — |
| thermal amplitude, mean sea floor | ~+100 m | ~+150 m | by the age distribution |

Together ~1.1 km of mean sea floor: ~0.25 of today's ocean volume displaced (0.15–0.35). Phase
3's pair of runs with 1.25× and 1.5× oceans is the nearest measured analogue: land 17.4 → 12.5%
over 200–1000 Myr, ~6 → ~2.5% in the first 200 Myr, freeboard −510 m, +1.3 K. The effect fades
with the extra melt and with `s − 1` as the mantle cools, is zero at 1350 °C and slightly
negative below.

Not included, with reasons:

- **A thicker thermal plate in a hot mantle.** GDH1's plate thickness and time constant stay as
  they are; only the amplitude scales.
- **Isostatic mantle density** (`isostasy::MANTLE_DENSITY`) lowered with T_p: ~70 m between
  continents and sea floor, sign uncertain (remaining.md).
- **Continental lithosphere's own thermal and chemical state**: thick cratonic roots contract
  more than a 125 km plate and are depleted; that is #274 (keels).
- **Residue under crust that is no longer on its oceanic lithosphere.** Hot-mantle mafic crust
  stacked into a continent or accreted has left its lithospheric mantle behind (it subducted).
  Both terms are therefore weighted by `thermal_weight()`, like the thermal uplift is: 1 for
  oceanic and arc lithosphere, 0 for normal continental crust.

### Design

```text
dry_elevation = crustal_buoyancy + sediment
              + thermal_weight × ( s × thermal_uplift(age) + β × m_x / ρ_m )
              − COMPENSATION
```

- `m_x` = `excess_melt × thickness × density × (1 − felsic)` (kg/m², `Crust::excess_melt_mass`
  **without** a clamp: negative for crust made below the reference, which has less residue than
  the calibration's); `β` = `DEPLETION_BUOYANCY`; `ρ_m` = `isostasy::MANTLE_DENSITY`. Add a
  signed `depletion_column(crust)` next to `depletion_buoyancy` in `lithosphere.rs` and build the
  clamped one from it, so that both uses share one definition.
- `s` = the thermal contraction factor `(T_p − 10)/(1350 − 10)` of the step (the mantle
  temperature changes by < 3 K per 100 Myr early and by up to ~14 K per 100 Myr late in a run, so
  the plate's formation temperature and the step's differ by ≤ 1% of the contrast). Do not read
  it from `Coupling::thermal` unconditionally: that is 1.0 whenever `lithosphere.column=0`
  (`lithosphere.rs:803–808`), which would silently switch this term off. Compute it for the
  elevation from the mantle temperature, independent of `column`.
- **The residue term needs piece B.** With the linear law the tracer jumps at zero crust
  (−246 m to 0). `elevation_residue=1` with `thermal.melt_column=0` is rejected when the
  parameters are set. With B the term goes smoothly to `−β H₀ρ₀/ρ_m` at the solidus; define it
  there from that limit, not from the clamped tracer.
- **Erosion's isostatic response.** The residue term scales with the column's mafic mass, so
  removing crust from the top removes residue buoyancy too. `Crust::removal_isostatic_density`
  (`crust.rs:583`), with which erosion predicts the surface change, must return the density that
  matches the new `dry_elevation` (for hot oceanic or arc columns it would otherwise be off by
  ~27%); add a test that thinning a hot column by Δh changes `dry_elevation` by what that
  function predicts. Continental columns (`thermal_weight` 0) are unaffected.
- **What reads the elevation**, and so changes with A even though no plate force does: the sea
  level and everything on the surface (erosion, climate, carbon), crustal flow and hole flow
  between samples (`boundaries.rs:233–249, 1200`), sample matching (`matching.rs:498, 527,
  851`: `Isostasy` must reach it) and the depth-dependent sea-floor alteration. List them in
  the results.
- Switches, prefix `lithosphere.` (`LithosphereParams::set`, `lithosphere.rs:302–323`):
  **`elevation_residue`** and **`elevation_thermal`**. Both 0 is main bit for bit: with the
  switch off the term must not be added at all (`x + 0.0` would turn a `−0.0` into `+0.0`; use a
  branch), and `s` must be the literal 1.0 path (no multiplication). At the reference mantle
  both terms are exactly neutral with the switches on (`s` = 1.0 exactly, `m_x` = 0 because the
  tracer is exactly 0 there).
- Passing `s` and the switches to `Crust::dry_elevation` / `surface_elevation`: 19 + 33 call
  sites (`mod.rs` 24, `boundaries.rs` 5, `matching.rs` 3, `crust.rs`, tests). Recommended: a
  `Copy` struct, e.g. `pub struct Isostasy { thermal: f64, residue: bool }` with
  `Isostasy::REFERENCE` (main's behaviour, for the tests), held by `Coupling`
  (`self.coupling().isostasy`), and `dry_elevation(&self, time, isostasy)`.
  `Simulation::surface_elevation(cell)` and the callers outside `tectonics/` (`planet.rs`,
  `render.rs`, `main.rs`, `viewer/cell_info.rs`, `statistics.rs`) keep their signatures.
- Not touched: `thermal_fraction` and `age_for_thermal_fraction` (ratios of the same curve, used
  for rifting, sheet heat and the eclogite lid), `oceanic_depth` in `dynamics.rs:1342` (a slab
  pull term that already carries `Coupling::thermal`).
- **Sea-level budget** (`SeaLevelBudget`, `mod.rs:799`): terms are differences between solves,
  so the change of `s` within a step lands in `tectonics` and the remainder stays zero. Check
  it; if the mantle's part is wanted separately, solve once after `evolve_mantle` and book the
  difference to a new term `mantle_cooling` (log line and `main.rs` printing). Optional.
- **Order within a step:** `evolve_mantle` updates `Coupling` (`thermal.rs:788–806`); elevations
  read the step's coupling. No new state, nothing for snapshots or the history codec. No UI
  change (the cell info shows the elevation it is given). If a switch is added to the viewer's
  parameter panel it follows the panel's existing checkbox pattern (one UI for desktop and web,
  touch-sized targets on coarse pointers).
- Log: extend the `mantle:` line's "depth < 5 Myr / ≥ 100 Myr" with the mean residue uplift of
  oceanic cells (m) and `s`, so runs can be checked against the table above.

### Tests

- off: `--set lithosphere.elevation_residue=0 --set lithosphere.elevation_thermal=0` equals the
  branch's B-only state hashes (seed 0, t = 0 and 50 Myr, natively and with `--web-math`); with
  `thermal.melt_column=0` as well it equals main;
- reference: at 1350 °C fixed, switches on, hashes equal the switches-off run;
- units: new ridge crust at +225 K stands `0.04 × m_x / 3300` higher than with the term off
  (≈ 660 m with the linear law; compute, do not hard-code a rounded number); 200 Myr old hot
  floor is higher by the residue term and `(s − 1) × thermal_uplift(200)`; a normal continental
  column with a non-zero tracer does not move; the terms are continuous through 1350 °C and
  signed below; `depletion_buoyancy(crust) == depletion_column(crust).max(0)`;
- the existing subsidence tests (`crust.rs:1485–1489`, `boundaries.rs:2794`, `mod.rs:3807`)
  with `Isostasy::REFERENCE`;
- a planet test: 20 steps on icosphere(4) with an evolving mantle: sea-level budget remainder
  < 10⁻⁶ m, mass ledger unchanged against the switches-off run (elevation does not create or
  destroy crust).

### Steps (each checkable on its own)

1. B: `RidgeMelt` with the linear law only, all callers moved. **Check:** main's hashes.
2. B: the column law and the switch; cold-mantle audit and tests. **Check:** tests; hashes with
   the switch off and at the 1350 °C plumbing check; `--duration 0` at seed 0: new crust
   24.5 km.
3. B screening run (§ Runs, B300). Commit results.
4. A: `Isostasy` threaded through with `REFERENCE` everywhere. **Check:** hashes of step 2.
5. A: residue term and switch. **Check:** unit tests; `--duration 0`, seed 0, on/off: sea
   level, land and freeboard at t = 0 (expect the sea level up by roughly 0.3–0.6 km against the
   continents, no land either way).
6. A: thermal amplitude and switch; log line; budget check. **Check:** as 5.
7. CI-clean (`cargo fmt --check`, `clippy`, tests, doc, wasm check, all with
   `CARGO_BUILD_WARNINGS=deny`); commit; then the runs.
8. Results, independent evaluation by a separate agent, PR.

---

## Runs and evaluation

Rules (standing): 8 seeds per arm first, 16 only if a result is inconclusive; **always 6
subdivisions**; screen by duration; reuse baselines from `~/baselines/INDEX.tsv` and register new
ones there with results under `~/baselines/runs/`, never in a worktree; cap ~48–60 seed runs.
All through `runs submit … --out <dir>` and `runs wait <id>` in the background. Arguments
`--snapshot-interval 100 --cell-dump` plus the duration, as the baselines.

| arm | model | seeds × Myr | new runs | against |
|---|---|---|---|---|
| M1000 | main | 8 × 1000 | 0 (reuse `f457382-main-8x1000`) | — |
| M4000 | main | 8 × 4000 | 7 (step 0; seed 0 = the first 4000 Myr of the 5000 Myr run) | — |
| B300 | B on, A off | 8 × 300 | 8 | M1000's first 300 Myr |
| AB300 | B and A on | 8 × 300 | 8 | B300, M1000 |
| AB1000 | B and A on | 8 × 1000 | 8 | M1000 |
| cold gate | B and A on, `thermal.start_temperature=1280`, `thermal.evolve=0` | 2 × 200 | 2 | plausibility only |
| AB4000 | B and A on | 8 × 4000 | 8 | M4000 |
| **total** | | | **41** | |

Reserves, only if needed: seeds 8–15 for one arm that is inconclusive (+8); M1000 again if main
has moved so that the registered baseline no longer matches (+8), and then seed 0 of M4000 too
(+1). Worst case 58. (`f457382-main-8x1000` was registered on 12-19 while its runs were still
in progress: check that its 8 seeds finished with exit 0 before using it.) The 4000 Myr
arms cost four times a normal run: in runner time the plan is ~73 thousand-Myr runs (~45 h of
GitHub runners, a few hours of wall time each); tell the orchestrator before submitting M4000
and AB4000 so that it can space them.

Order and gates:

1. B300 after step 3. **Screen:** no failures; new crust ~27 km; sea floor ~+0.3 km against
   B off; land, T and pCO₂ move in the direction thicker crust implies (less land, slightly
   warmer); the tectonics (speed, plates, T_p) within the seed spread of M1000.
2. AB300 after step 7. **Screen:** the flooding responds with the predicted sign and rough size
   (land down by 2–8 points over 100–300 Myr against B300); budgets close; no snowball or
   runaway. If the response is more than twice the prediction or of the other sign: stop and
   find the cause before longer runs.
3. Cold gate and AB1000. **AB4000 only after AB1000 passes** the acceptance below: it is 32 of
   the ~73 thousand-Myr units.

Metrics: those of step 0's script, per snapshot mean and range over seeds, 200–1000 Myr means
with paired per-seed differences against the baseline (sign-flip test, as
`notes/issue-208/step2/analyse.py`), and for the 4000 Myr arms the series every 500 Myr.
Primaries (Holm over these four): land share, flooded share of the continental crust, global
temperature, T_p at the end.

Acceptance (physics, not targets):

- conservation: carbon closure < 10⁻⁹, sea-level remainder < 10⁻³ m, the mass ledger as on
  main; the heat budget test passes;
- off equals main bit for bit; at 1350 °C the switches are neutral bit for bit;
- no numerical failure in 8 + 8 long runs; the cold gate makes ridge crust of 3–4 km and stays
  finite;
- step 0's bands hold for AB4000, or the deviation is explained by its mechanism. In particular
  ridge crust > 0 at every snapshot while T_p > 1120 °C. The land share is expected to rise
  from 1000 to 4000 Myr as the basins deepen: a direction to explain if it fails, not a
  criterion;
- the early planet is not required to keep any particular land share. If land over 200–1000 Myr
  falls below 5% (phase 3's "near water world" guardrail), report it as a finding with the
  three options of § Decisions, do not change β or the ocean;
- A is not expected to change the tectonics beyond the seed spread: elevation enters no plate
  force, but it does enter crustal flow, matching and the surface (list above). If speed, plate
  count or T_p move with Holm p < 0.05, find the path and report it.

Results to `notes/issue-208/remaining/results.md`; an independent evaluation by a separate agent
(`evaluation.md`) that re-derives the main numbers from the raw outputs. PR from
`agent/issue-208-remaining` with a short description (what changed, key numbers, caveats,
decisions) linking the notes. Whether it says `Closes #208` is decision 6.

---

## Piece C (optional, not recommended now): core heat and plumes over time

Kept short on purpose: it needs Sebastian's go and then its own plan review; it should be an
issue of its own (`geology`, `enhancement`, `low priority`) and its runs are outside this
plan's count.

- **Physics.** The heat flow across the core–mantle boundary follows the local stability of the
  thermal boundary layer there: `Q_c ∝ ΔT_cmb^(4/3) η_lm^(−1/3)` (Stevenson, Spohn & Schubert
  1983; Driscoll & Bercovici 2014), with `ΔT_cmb` the core's temperature at the boundary minus
  the lower mantle's adiabat, and the core cooling by `C_c dT_c/dt = −Q_c` (C_c with the inner
  core's latent heat and gravitational energy, Labrosse 2015; Nimmo 2015). Plumes carry that
  heat (Davies 1988; Sleep 1990).
- **Design.** A second state variable `core_temperature` in `MantleThermal`;
  `core_heat_flow` becomes today's value at today's `ΔT_cmb` and mantle temperature; the plume
  birth rate (`1 / mantle.plume_interval`) scales with `Q_c / Q_c,today`; LIP and tail volumes
  scale with the melting column of the plume (ambient T_p + the plume's excess) through B's law.
  Switch `thermal.core_evolves` (off = main).
- **Why not now.** The inputs are poorly known (today's `Q_c` 5–15 TW, Lay et al. 2008; the
  lower mantle's activation enthalpy; the core's conductivity and so its history, the "new core
  paradox", Olson 2013): the parameters would act as knobs. Histories that are consistent with a
  long-lived dynamo give `Q_c` within about 1–2× today's throughout (O'Rourke, Korenaga &
  Stevenson 2017), because the hotter core and the hotter mantle largely cancel. A constant
  10 TW is inside that. The visible effect would be some more LIPs and plume CO₂ (6–10% of the
  sources) early on.

---

## Risks

| risk | handling |
|---|---|
| The long runs show something else first (a crash in a cold mantle, drifting continents, runaway plates late in a run). | Step 0 comes first and reports it; such findings become their own issues. B's cold-mantle audit covers the expected one. |
| A floods the early continents nearly completely (with B: equivalent to ~+0.3 ocean volumes at 1575 °C). | Predicted and stated (decision 2). Flament et al. (2008) describe an Archean with ≤ 2–3% land. The planet then emerges as the mantle cools. Not tuned away. |
| β is uncertain by a factor of ~3 (0.02–0.06). | It is the value the slab column already uses; one planet, one β. No sweep: a bracket only if the conclusion (acceptable or not) depends on it. |
| A, B and #235 (ocean volume over time) all move the freeboard, and #299 accepted today's ~50% flooding. | A and B are evaluated against main with the 1.25× ocean unchanged. #235's plan should use the branch's bathymetry once merged; say so on #235 when the PR is open. |
| A and #274 (keels) both touch isostasy. | A acts only where `thermal_weight` > 0 (oceanic lithosphere); keels act on continental columns. Whoever merges second re-runs their hash checks. |
| Threading `RidgeMelt` and `Isostasy` through ~90 call sites conflicts with open PRs (#298, #302, #303). | Mechanical changes in their own commits (steps 1 and 4), rebased last; follow the stacking rule if another PR targets main at the same time. |
| 4000 Myr jobs near the runners' 6 h limit if late epochs are slower. | Step 0 measures the runtime per 1000 Myr; if a job would exceed ~5 h, submit with `--placement local`. |
| The abort at 4934 Myr has another cause than the zero ridge crust. | The cold gate and AB4000 show it; if runs still blow up with B, it becomes its own issue (`bug`), not part of this task. |

## Decisions for Sebastian

1. **Start step 0 now?** 7 runs × 4000 Myr on main, no code. Recommended: yes.
2. **Piece A:** let the sea floor's elevation follow the mantle temperature, knowing that it
   floods the early continents further (estimated land −2 to −8 points over 200–1000 Myr, the
   first ~200 Myr nearly a water world, fading to zero as the mantle reaches 1350 °C)?
   Recommended: yes, on by default: the forces already use both terms. Note that the
   1.25× start ocean was chosen on water-volume evidence with today's bathymetry law; A moves the
   early freeboard about as far as going back to 1.5× would. Whether Korenaga et al. (2017)
   support shallower hot-mantle basins is read differently in the phase 3 note and was not
   re-checked. Alternatives: (b) merge
   it switched off; (c) not at all.
3. **Piece B:** replace the provisional linear melt law by the melting-column law? Hot crust
   24.5–27.4 km instead of 23–25; up to 0.7 km thinner between 1350 and ~1495 °C; crust reaches
   zero at the solidus (1120 °C) instead of at 1262 °C. Recommended: yes.
4. **Runs past the present day.** Seed 0 is plausible at 4000 Myr (1333 °C, cooling 90 K/Gyr)
   but on main cannot go much past 4900 Myr (zero ridge crust, abort at 4934 Myr). B removes the
   artificial zero at 1262 °C; the mantle keeps cooling, and ridge melting ends for physical
   reasons at 1120 °C, far beyond the longest run at the measured rate. Is a planet whose ridge
   crust thins to ~3 km by 5000 Myr acceptable as emergent? Recommended: yes. The abort itself
   (hydrology and climate blow-up) should get its own issue if it still happens with B.
5. **Piece C** (core heat and plumes): leave constant (recommended), or open a low-priority
   issue for it?
6. **Close #208** with the PR for A and B? The rest is tracked in #235, #274, #268, #298, #299,
   #304 and #229. Recommended: yes.

## References

- Dalton, Langmuir & Gale (2014), Science 344, 80–83.
- Davies (1988), J. Geophys. Res. 93, 10467–10480.
- Driscoll & Bercovici (2014), Phys. Earth Planet. Inter. 236, 36–51.
- Flament, Coltice & Rey (2008), Earth Planet. Sci. Lett. 275, 326–336.
- Forsyth (1993), J. Geophys. Res. 98, 16073–16079.
- Herzberg et al. (2007), Geochem. Geophys. Geosyst. 8, Q02006.
- Herzberg, Condie & Korenaga (2010), Earth Planet. Sci. Lett. 292, 79–88.
- Hirschmann (2000), Geochem. Geophys. Geosyst. 1, 2000GC000070.
- Jaupart, Labrosse, Lucazeau & Mareschal (2015), Treatise on Geophysics (2nd ed.) 7, 223–270.
- Jordan (1979), in The Mantle Sample, AGU, 1–14.
- Klein & Langmuir (1987), J. Geophys. Res. 92, 8089–8115.
- Korenaga (2006), AGU Geophys. Monogr. 164, 7–32; (2008), Rev. Geophys. 46, RG2007; (2018),
  Phil. Trans. R. Soc. A 376, 20170408.
- Korenaga, Planavsky & Evans (2017), Phil. Trans. R. Soc. A 375, 20150393.
- Labrosse (2015), Phys. Earth Planet. Inter. 247, 36–55.
- Langmuir, Klein & Plank (1992), AGU Geophys. Monogr. 71, 183–280.
- Lay, Hernlund & Buffett (2008), Nature Geosci. 1, 25–32.
- McKenzie & Bickle (1988), J. Petrol. 29, 625–679.
- Nimmo (2015), Treatise on Geophysics (2nd ed.) 8, 27–55.
- O'Rourke, Korenaga & Stevenson (2017), Earth Planet. Sci. Lett. 458, 263–272.
- Olson (2013), Science 342, 431–432.
- Oxburgh & Parmentier (1977), J. Geol. Soc. 133, 343–355.
- Parsons & Sclater (1977), J. Geophys. Res. 82, 803–827.
- Schutt & Lesher (2006), J. Geophys. Res. 111, B05401.
- Sleep (1990), J. Geophys. Res. 95, 6715–6736.
- Stein & Stein (1992), Nature 359, 123–129.
- Stevenson, Spohn & Schubert (1983), Icarus 54, 466–489.

The citations were written from memory of the literature, not re-read for this plan: the
implementer checks the two formulas that carry numbers (the column law's productivity, the
depletion coefficient) against the sources before quoting them in code comments. The values
themselves are the ones already in the code.

## From the review

[review-remaining-plan.md](review-remaining-plan.md) (independent agent; it re-ran the heat-budget
script and re-did the arithmetic: 10%/GPa, the law's table, 657/955 m, 351/510 m and ~0.27 ocean
volumes hold; the thermal term's sign and anchor are right; the switches can be bit-identical
off and neutral at 1350 °C; 41 runs is added up correctly).

Taken:

- the cold-mantle spot check is now in remaining.md (it was a placeholder when reviewed);
- after the review the 5000 Myr run finished: its series replaced the offline estimate as the
  basis (the review's remark that the estimate read too reassuring is moot: the measured mantle
  is warmer, 1333 °C at 4000 Myr), and step 0, gate B and decision 4 were rewritten for it;
- Korenaga, Planavsky & Evans 2017 is no longer cited as support for A (the phase 3 note reads it
  the other way; not re-read); A rests on consistency, and decision 2 says so;
- B: the crossover with the line (thinner at 1350–1495 °C), the three hot-end simplifications,
  the zero at 1120 °C (~4900 Myr with the flat law) and the audit at 1100–1150 °C;
  `SURFACE_SOLIDUS` has three copies;
- A: `removal_isostatic_density`; the list of what reads the elevation; `s` not from
  `Coupling::thermal` (1.0 with `column=0`); the residue switch needs B; the omitted thicker
  plate; the 14 K per 100 Myr late in a run;
- the mantle history's wording (the flat law is the model's own; the classical case cools 125 K);
- acceptance: "land rises" is an expected direction, not a criterion;
- runs: AB4000 only after AB1000; worst case 58; check that the 1000 Myr baseline finished;
- gap analysis: the ocean's other small terms (#202, lakes); the day as a table against #208's
  "rate-dependent".

Not taken: nothing was rejected. Two citations stay marked as from memory (the Urey range's
source and Jaupart et al.'s 50–190 K/Gyr).
