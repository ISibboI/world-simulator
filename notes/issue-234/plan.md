# #234: carbon of the altered oceanic crust, carried per crust sample

Issue #234, stacked on #227 (#200, [plan](../issue-200/plan.md), [results](../issue-200/results.md)).
The carbon cycle is #154/#196 ([plan](../issue-154/plan.md)).

Project goal: an Earth-like planet, not Earth. Earth numbers are orientation only; the coarse
grid (~110 km cells) is accepted (#64). *(mem.)* marks values quoted from memory.

## 1. What is wrong today

The seafloor sink of #196 takes `S = R · U` mol/yr out of the exogenic carbon (`R` new oceanic
crust in kg/yr at ridges, `U` the uptake per kg, a function of CO₂, bottom-water temperature and
φ, capped at 0.26 mol/kg). The carbon goes into a *booked* reservoir `altered_crust`. The arcs
return `slab_return · R_sub · c̄`, where `R_sub` is the subducted oceanic + transitional crust
(kg/yr) and `c̄` a 100-Myr running mean of `U`. Nothing ties the return to what the subducted
crust took up:

1. **The initial sea floor holds no carbon in the books**, but every kg of it that subducts
   returns `0.5 c̄` at the arcs. The generated ocean (0–~200 Myr old) is subducted during the first
   ~150–200 Myr. This alone debits the reservoir by ~`0.5 · 0.077 mol/kg · ~6×10²¹ kg` ≈
   2×10²⁰ mol, the order of the negative values seen (−1.6 ± 2.1 × 10²⁰ mol at 1000 Myr, down to
   −4.7 × 10²⁰).
2. **`R_sub` ≠ `R`** per seed and per period: transitional crust (thinned margins, arc crust) is
   subducted with the full `c̄` although it never sat on the sea floor; ocean basins grow or shrink.
   The reservoir drifts by the difference.
3. The return uses the mean uptake of the last 100 Myr, not that of the crust's own time.

Result: an unphysical carbon source of ~0.3–0.5 Tmol/yr in single seeds (2.5× the exogenic
carbon in seed 0 for ~200 Myr), cancelling only on the ensemble mean.

## 2. The model

### 2a. A carbon tracer of the crystalline crust

Each crust sample gets `Crust::carbon: CrustCarbon`, carbon held in the crystalline crust in
**mol C per kg of crystalline crust** (`thickness · density`). It has one field now,
`altered` (carbonate in veins, breccias and amygdales of the altered upper crust); #233 can add
`marble` (carbonate locked in crystalline crust) to the same struct, with the same mixing.

It behaves like the other mass tracers of the crystalline crust (`felsic`, `metasediment`):

- mixed by mass wherever crystalline crust is added or mixed: `add_crust` (arcs, accretion,
  collisions and shortening additions, crustal flow, burial metamorphism, LIPs, plume tails,
  stacked crust), the sheet's `Mixture` (deformation), gap healing (`heal_gap`), rift stretching
  (`stretch_rift_marking`), merges (`add_crystalline`), collision and shortening `CrustAddition`s
  (they carry the loser's carbon);
- removed in proportion where crystalline crust is removed (thinning from the top or below: the
  concentration stays, the carbon leaves with the mass);
- new crust (new sea floor, arc crust, plume crust, accreted metasediment) has none.

`CrustCarbon` gets `+`, `* f64` and a `mix(mass_a, a, mass_b, b)` helper, so a second field is
one line per site.

Where the carbon sits within the column (the upper ~0.5 km of lavas) is not resolved: a
well-mixed column, like the other tracers. Only removal from the top of oceanic crust (rare:
oceanic crust above sea level) would take less than its share in reality.

### 2b. Where the uptake goes

The sink law stays (so φ and the climate feedback keep their meaning). The carbon the step
buries in the sea floor, `years · seafloor_burial` mol (the sink when the cycle is active; while
the CO₂ is held, the degassing's seafloor share, as in #200), is put on the samples at once:

- candidates: every sample shown at a cell (each once, by `sample_ids`) whose crust is oceanic
  (`is_oceanic()`) and lies below sea level;
- weight `w_i = m_i · exp(−age_i / τ_alt)`, `m_i` the crystalline areal mass (kg/m²), age from
  `birth`;
- sample `i` gets `F · w_i / Σw` mol, i.e. its concentration rises by `F w_i / (Σw · m_i · A)`
  (`A` cell area; every sample counts as one cell of area, as in #200's exchange, so the total is
  exact);
- fallback if no candidate has weight (degenerate): all shown samples by crystalline mass.

**τ_alt = 10 Myr** (new parameter `carbon.alteration_time`). Low-temperature alteration and
carbonate precipitation in the upper crust happen mostly in the first ~10–20 Myr, while the
crust is still open to circulating seawater; sediment cover and sealing of pore space then shut
it down (Alt & Teagle 1999; Gillis & Coogan 2011; Coogan & Gillis 2018, *mem.*: dated
carbonate veins in drilled crust formed mostly within the first ~10–20 Myr of the crust's age). With exponential weights, 86% of a crust's uptake lands within its first 20 Myr.

Consistency with the law: in steady state the young crust of age `a..a+da` has mass `R da`, so
`Σw ≈ R τ` and crust of age `a` holds `U (1 − e^{−a/τ})` per kg: the same `U` per kg as the law
assumes, reached after a few τ. The cap of 0.26 mol/kg is a cap of the law, not per sample; the
largest sample concentration is logged.

### 2c. Initial sea floor

The generated sea floor (ages up to ~200 Myr) has been altered before the start. At the first
carbon step, before the cycle's step, every oceanic sample (hidden ones included) gets
`c = U₀ (1 − e^{−age/τ_alt})` with `U₀ = U(φ = 1, start CO₂, the step's bottom water)` — the law
the hold uses. Booked as initial carbon (like #200's initial carbonate). φ is calibrated later
(1.2–1.9 in #200's barren runs), so the initial crust's content is ~1/φ of what crust made after
the calibration holds; most of it subducts during the ramp-up, when the CO₂ is held anyway.
Stated as a caveat.

### 2d. Subduction and the split between arc and mantle

All carbon leaving the samples through subduction is counted (mol, cumulative,
`TectonicDrivers::subducted_altered`):

- the subducted lower-plate crust: `m_crystalline · altered` of each consumed sample (oceanic
  and transitional alike: only what they hold);
- subduction erosion of the overriding plate's underside (`erode_overriding_samples`): the
  crystalline mass removed times its concentration (oceanic upper plates in intra-oceanic
  subduction hold altered crust).

Collisions, terrane accretion and diffuse shortening do not subduct: the crust is stacked with
its carbon into the upper plate (ophiolites and accreted oceanic crust keep their carbonate).

The subducted carbon goes into a third **source buffer** (as #200's carbonate:
`B += gained`, released `B (1 − e^{−dt/τ_s})`, τ_s = `degassing_smoothing` = 3 Myr, exactly
conserving and never negative). Of the release, `slab_return` returns at arcs, the rest goes
into the mantle.

**slab_return stays 0.5.** Kelemen & Manning (2015, PNAS 112, E3997): carbon input at trenches
~40–66 Mt C/yr (sediment, altered crust, mantle peridotite); arc + forearc output ~18–43 Mt C/yr;
their mass balance leaves little room for carbon going deeper than ~200 km ("0.0001 to 52 Mt
C/yr"), with much of the carbon released from the slab stored in the mantle lithosphere and the
crust of the overriding plate instead of degassing. The surface return is thus ~0.3–0.9 of the
input (central ~0.5–0.6), consistent with 20–80% (Dasgupta & Hirschmann 2010). Altered basalt
decarbonates less than sediment by metamorphic devolatilisation alone (Kerrick & Connolly 2001,
*mem.*), dissolution in slab fluids raises it (K&M). In this model "mantle" is everything that
does not reach the exogenic carbon (deep mantle and the stored part), so 0.5 is the plain
reading of K&M's numbers and the same default as #196 and #200 (`slab_carbonate_return`).

Arc degassing becomes:

`arcs = wedge_carbon · R_sub + slab_carbonate_return · release(carbonate buffer) + slab_return · release(altered buffer)`

— each term carried by what actually subducted. The wedge's own carbon (mantle) is unchanged.

### 2e. φ calibration

φ balances the window's degassing without the altered-crust return against
`sinks − AOC return(φ)`. Today the return is `slab_return · R_sub · U(φ)`. With the per-sample
crust, in a steady state every mol taken up is eventually subducted (or stacked), so the
return is `slab_return · S` where `S = R · U(φ)` is the seafloor sink itself:
`net sinks = land + (1 − slab_return) · seafloor`. This drops the dependence on `R_sub`
(transitional crust was assumed to carry `U` too). The degassing the ramp-up watches
(`tectonic_degassing`) still excludes the altered-crust return.

### 2f. H₂, sulfate, O₂

#223's H₂ and #225's volcanic sulfate scale with `arc_plume_mantle_degassing` = wedge + plumes +
LIPs, which never included the altered-crust return. The physics does not call for a change:
recycled slab carbon is CO₂ from carbonate, not mantle volatiles that bring reduced gases or
sulfur in proportion. Unchanged. #210's O₂ sinks use `new_crust` (unchanged).

## 3. Conservation and books

Per step and cumulative (mol), with the switch on:

`N + C_sed + C_aoc + C_crust + B_carbonate + B_aoc = initial (exogenic + sediment carbonate +
aoc) + mantle degassing − to_mantle + reduced gases + hold`

- `C_aoc` = **the inventory of the samples**, `Σ_samples altered · m · A` (all samples, hidden
  ones included): ≥ 0 by construction, so the reservoir cannot go negative.
- Tectonics counts: `initial`, `deposited` (= Σ placed, must equal the cycle's
  `seafloor_burial · years`; checked), `subducted`. The rest of the inventory change (carbon on
  crust removed at merges, removed plates, the thickness cap, delamination) is
  `lost = initial + deposited − subducted − inventory`, booked into the mantle and reported (as
  #200's carbonate loss). Expected ≪ 1%; if a path creates carbon it shows as negative `lost`.
- `to_mantle` gains `(1 − slab_return) · release(altered buffer) + lost`.
- The booked `altered_crust` / `altered_crust_to_mantle` and `slab_carbon` are not used when on.

Unit tests:
- `add_crust`, `Mixture`, `heal_gap`, `stretch_rift_marking`, `add_crystalline`, crustal flow
  conserve the tracer amount (mol) exactly (to rounding);
- the placement puts exactly `F` on the samples, ≥ 0 everywhere, weighted by age;
- subduction counts exactly what the consumed samples held; subduction erosion likewise;
- the cycle's three buffers conserve; the arc return never exceeds what subducted;
- the planet's carbon closes over 8 steps (held and active), and the inventory ≥ 0;
- the switch off leaves all tracers 0 and the cycle as in #227.

## 4. Switch and parameters

`--set carbon.altered_crust_samples=0` turns it off: no initial or deposited tracer, the booked
reservoir and `R_sub · c̄` return of #196, the calibration of #227. With it off the state hashes
match #227's head (the tracer is hashed only when on). New parameters: `altered_crust_samples`
(bool, default on), `alteration_time` (τ_alt, Myr).

Deterministic: samples in a fixed order (plates, local index), no hash-map iteration into
results; `exp` via `crate::math`.

## 5. Code

- `src/tectonics/crust.rs`: `CrustCarbon`, `Crust::carbon`, mixing in `add_crust`
  (signature takes the addition's `CrustCarbon`), `altered_carbon()` (mol/m²).
- `sheet.rs` (Mixture), `boundaries.rs` (subduction count, `erode_overriding_samples`,
  `CrustAddition::carbon` for collision/shortening, crustal flow transfers, `heal_gap`,
  `stretch_rift_marking`), `topology.rs` (`add_crystalline`), every `Crust { .. }` literal
  (`carbon: CrustCarbon::NONE`).
- `src/tectonics/mod.rs`: `AlteredCarbon` counters (initial, deposited, subducted),
  `altered_carbon_inventory()`, `initialize_altered_carbon(U₀, τ)`,
  `alter_sea_floor(F, τ)`, drivers.
- `src/carbon.rs`: switch, `alteration_time`, third buffer, arc split in the state
  (`arc_wedge`, `arc_carbonate`, `arc_altered`) and cumulative in the budget, calibration (2e),
  `initial_uptake()` for 2c.
- `src/planet.rs`: initial placement before the first carbon step, placement after each step,
  partition with the inventory and `lost`, state hash.
- `src/main.rs`: a snapshot line `altered sea floor (#234)`: inventory, initial, uptake /
  subducted / arc return / to mantle rates, lost, arc split (wedge / carbonate / altered),
  mean concentration of the subducted crust, largest sample concentration.

## 6. Evaluation

Commit, then via `runs`: barren default 8 seeds × 1000 Myr, against #227's head (its runs are
re-run on the same machines class), and `--biosphere modern --epoch 4`, 4 seeds, as a regression
check (modern-only problems such as φ clamped at 3 are noted, not fixed). Report: minimum
altered-crust reservoir per seed (≥ 0), the arc CO₂ split, deep mantle return, degassing, pCO₂
and temperature, φ, carbon closure, runtime. Independent evaluation. Results in
`notes/issue-234/results.md`.

Expected: the barren arc CO₂ changes in single seeds by up to ±0.5 Tmol/yr (no more phantom
source); early on the return is lower (initial crust holds `U(φ=1)`), φ shifts a little with
2e. The ensemble mean pCO₂ should stay near #227's.

## 7. Changes after the review ([`review-plan.md`](review-plan.md))

| finding | change |
|---|---|
| M1 initial sea floor loaded with `U(φ=1)`; the ramp-up can end after 30 Myr | Implemented first as the review proposed (the hold's steady seafloor share of the first step's degassing per kg of its new crust, `s D / ((1 − r s) R)`). In the barren runs that gave 0.025 ± 0.011 mol/kg, a third of the ~0.07 mol/kg the crust later holds: the first step's `D/R` is a noisy grid rate. **Final:** the start's sea floor gets the **seafloor law's own uptake** at the first step's CO₂ and bottom water (φ = 1, as the hold's sinks; capped at `seafloor_max_carbon`), over its age, as also suggested on the issue from #200's research. It is ~1/φ (φ ≈ 1.2) of the calibrated uptake; stated. The first step's subduction runs before the initialisation (crust subducted in that 1 Myr counts as carbon-free): stated. |
| M2 `lost` sends everything to the mantle | **Erosion is counted** (`AlteredCarbonFlows::eroded`, in `apply_surface_change`) and the eroded carbon is **added to #200's recycled carbonate** (dissolved and precipitated again, CO₂-neutral; 0.1 kg of carbonate per mol taken back from the clastic deposits like any recycled carbonate). Without the carbonate sediment it is booked to the mantle. The rest (thickness cap/delamination, merges, removed plates, overwritten hidden samples, unplaced additions) are mantle-bound losses and stay in `lost`, reported; tests require `lost ≥ 0` (no carbon created) and small. |
| m1 collision addition includes the metamorphosed sediment | The collision `CrustAddition` carries the loser's carbon rescaled to the addition's crystalline mass (`altered · m_crust / m_addition`); shortening carries the concentration (same mass). |
| m2 no clamps | The tracer is never clamped; `CrustCarbon::is_valid` is asserted in tests. |
| m3 once per consumed sample | Counted inside the existing `state` guard of the consumption loop. |
| m4 name all paths | `spread_crust`/`add_crystalline` (merges), `Mixture` (all `move_fronts`/transport paths), crustal-flow tuple, `heal_gap`, `stretch_rift_marking`, `apply_additions` (both passes), `erode_overriding_samples` are covered. |
| m5 `heal_gap` youngest age | Caveat (grid effect). |
| m6 bit identity | Off path kept literally unchanged (`returning` = `rates.subducted`, the booked reservoir, no new state); tracer hashed only when on; checked against #227's head on a short run. |
| m7 modern φ clamp | Noted (modern is a regression check only). |
| m9 placement | "Below sea level" by the sample's own elevation; fallback to all shown samples by mass (never unplaced in practice); placement also runs with `--no-carbon-cycle` (the burial is then the degassing split, as for the carbonate). |
