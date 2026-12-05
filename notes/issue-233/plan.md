# #233: marble, carbonate kept in the crystalline crust

Issue #233, stacked on #236 (#234, [plan](../issue-234/plan.md), [results](../issue-234/results.md)),
which is stacked on #227 (#200, [plan](../issue-200/plan.md), [results](../issue-200/results.md)).

Project goal: an Earth-like planet, not Earth. Earth numbers are orientation only; the coarse
grid (~110 km cells) is accepted (#64). *(mem.)* marks values quoted from memory.

## 1. What is wrong today

#227 turns sediment carbonate into crust at three places:

| process | today (#227) |
|---|---|
| burial metamorphism (`metamorphose_sediment`) | `metamorphic_decarbonation` = 0.5 of the carbonate decarbonates (metamorphic CO₂), the rest is booked as "in crust" |
| collision / terrane stacking (`resolve_boundaries`, collision branch) | the same split |
| accretionary wedges (trench, above the décollement) | all of it booked as "in crust", no CO₂ |

The booked "in crust (marble, wedges)" reservoir is
`(accreted + stacked − decarbonated in collisions + metamorphosed − decarbonated by burial) / M`,
a one-way sink: ~0.5–0.7 Tmol C/yr in every barren seed, 500 × 10¹⁸ mol after 1000 Myr (#236),
about a third of all crustal carbonate. The crust that holds it is later eroded as silicate
bedrock (it even feeds the silicate weathering supply), subducted without carbon, or stacked
again in a later collision without decarbonating.

## 2. The model

### 2a. The tracer

`CrustCarbon` (#234) gets a second field **`marble`**: carbonate carbon held in the crystalline
crust, **mol C per kg of crystalline crust**, like `altered`. "Marble" here means all carbonate
that became part of the crystalline crust: marble of burial metamorphism and orogens, and the
low-grade carbonate of accretionary wedges. All mixing rules of #234 apply unchanged, because
they work on the struct (`+`, `* f64`, `mix`): `add_crust_with_carbon`, the sheet's `Mixture`,
`heal_gap`, `stretch_rift_marking`, `add_crystalline` (merges), crustal flow, collision and
shortening `CrustAddition`s. Removal (thinning from the top or below, the thickness cap) keeps
the concentration, the carbon leaves with the mass. New crust has none. **Initial marble is 0**
(#200's research: negligible at the start, no older carbonate to metamorphose;
[initial-carbonate.md](../issue-200/initial-carbonate.md)).

The carbonate's mass is already part of the crust's mass (#227 converts sediment to crust at
the same mass minus the CO₂), so the tracer changes no mass, density or thickness by itself.

### 2b. Where marble forms (the old "in crust" terms, now put on the samples)

- **Burial metamorphism**: the sample's new metasediment gets `carbonate · (1 − d) / M` mol,
  i.e. `add_crust_with_carbon(…, CrustCarbon { marble: carbonate (1 − d) / M / (mass − co2) })`
  (`d` = `metamorphic_decarbonation`, `M` = 0.1 kg/mol). Decarbonation stays as in #227:
  a fixed share at the metamorphic event (burial past `metamorphic_depth`, ~250–300 °C).
- **Collision and terrane stacking**: the stacked `CrustAddition` gets the sediment's surviving
  carbonate `carbonate · (1 − d) / M` as marble (§2c for the marble it already holds).
- **Accretionary wedges**: the `Accretion` addition gets the accreted sediment's carbonate
  (`carbonate_accreted / M`, no decarbonation, as in #227) plus the marble of the metasediment
  part of the scraped-off column (the lower plate's marble concentration × that mass; it is the
  lower plate's crystalline crust, so it is a transfer, not new marble).

Counted per process (mol): `formed` (burial, collision, accretion) = the old "in crust" inflow.

### 2c. Renewed heating: marble decarbonates in later orogenies

Collision and terrane stacking is the model's metamorphic event for crust (#227 already
decarbonates the stacked sediment there). The lower plate's crust that is stacked carries
marble `m_c · marble`; **the same share `d` of it decarbonates** (metamorphic CO₂, into #227's
decarbonation buffer, so it degasses smoothed over 3 Myr like the other metamorphic CO₂), the
rest stays as marble in the stacked addition. Its CO₂ mass (0.044 kg/mol) leaves the rock,
booked in the mass ledger's `Decarbonation` term as for the sediment; the crystalline part of
the addition is lighter by it (thickness `(m_c − co2_m) / ρ_c`).

Why the same law: #227's decarbonation is a fixed share per metamorphic event, standing for
fluid-infiltrated impure carbonate reacting with silicates while pure limestone survives
(Kerrick & Caldeira 1998, *mem.*). A marble heated again in an orogeny of comparable grade
meets the same conditions. The surviving marble of the first event is purer than the average,
so 0.5 per later event probably overstates its decarbonation. Not tuned; stated as a caveat
with the measured turnover. No other path decarbonates marble:

- burial metamorphism heats sediment, not the crust below it (the column's marble is not
  resolved by depth);
- diffuse shortening of oceanic lithosphere, crustal flow, arcs: no decarbonation (as for #234's
  altered carbon);
- subduction: §2d.

### 2d. Subduction

Marble that goes down with crust is subducted carbonate, like #227's subducted sediment
carbonate:

- the lower plate's consumed crust at a trench: `m_c · marble`, less the part scraped into the
  accretionary wedge (§2b);
- subduction erosion of the overriding plate's underside (`erode_overriding_samples`): the
  removed crystalline mass × its concentration.

It goes into #227's **subducted-carbonate buffer** (`slab_carbonate_return` = 0.5 at arcs, the
rest into the mantle), not into #234's altered-crust buffer: it is carbonate rock, the
same material as subducted limestone.

### 2e. Erosion: marble weathers like limestone

The marble removed with eroded bedrock (`apply_surface_change`, counted as `eroded`) is added
to #227's recycled carbonate, as #234 does for eroded altered crust: it dissolves and
precipitates again (0.1 kg of carbonate per mol, its mass taken back from the clastic deposits
like any recycled carbonate). CO₂-neutral over the cycle (carbonate weathering takes up one CO₂,
precipitation gives it back), so the exogenic carbon does not change. This is the "weathers like
limestone" of the issue.

**Silicate supply.** The marble's mass fraction `M · marble` of eroded bedrock is not silicate:
the land weathering's bedrock supply is scaled by `1 − M · marble` of the cell's surface crust
(new `LandCell::bedrock_carbonate`). Expected ≲ 1% (marble ~0.02–0.05 mol/kg of continental
crust), zero with the switch off (bit-identical).

Carbonate weathering in place (karst, without erosion) is not modelled, as for the sediment.

### 2f. Losses

Marble that leaves the samples by no counted process (thickness cap and delamination, merges,
removed plates, overwritten hidden samples, additions that find no room) goes into the mantle:
`lost = formed − subducted − decarbonated − eroded − inventory`, booked to the mantle and
reported. Expected: larger than #234's (0.05% of the reservoir), because marble sits in
thickened orogens where the cap acts; tests require `lost ≥ 0` (no carbon created), and the
runs report it. If it is more than a few % of the formed marble, it is discussed in the results
(the cap's removal is delamination of the lower crust; carbonate going into the mantle with it is
the physical reading).

## 3. Carbon books

With the switch on, the partition's `crust` reservoir is **the marble inventory**
`Σ_samples marble · m · A` (all samples, hidden ones included; ≥ 0), not the booked
difference. The tectonic drivers of the carbon cycle add (mol × M → kg of carbonate):

- `subducted_carbonate += M · (marble subducted + marble removed by subduction erosion)`;
- `decarbonated_carbonate += M · marble decarbonated in collisions`.

So the cycle (`carbon.rs`) needs no change: the marble goes through #227's buffers and their
arc / mantle / metamorphic split, and the φ calibration sees it in the degassing it balances.

Closure (mol): `N + C_sed + C_aoc + C_marble + B = initial + mantle degassing − to_mantle +
reduced gases + hold`, with `to_mantle` += marble `lost`; the sediment-carbonate books of #227
keep their own counters (the marble flows are separate counters, so #227's sediment `lost`
is unchanged). `decarbonated_co2` adds the marble's CO₂ mass.

Unit tests:
- `CrustCarbon` mixing carries both fields (add, Mixture, heal_gap etc. are struct-generic;
  one `add_crust_with_carbon` test with marble);
- burial metamorphism puts exactly `carbonate (1 − d) / M` into marble, the ledger closes;
- a collision decarbonates exactly `d` of the stacked marble (CO₂ mass in the ledger), keeps
  the rest, and puts `(1 − d)` of the stacked sediment carbonate into marble;
- accretion: wedge marble = accreted carbonate / M + the transferred marble, subducted marble =
  the rest; subduction erosion counts what the removed crust held;
- over tectonic steps with carbonate: `lost ≥ 0` and small, all samples valid;
- eroded marble becomes recycled carbonate (planet);
- the planet's carbon books close over 8 steps (held and active) with marble > 0;
- switch off: no marble anywhere, #236's counters.

## 4. Switch and parameters

`--set carbon.marble=0` turns it off: no marble on the samples, #227's booked "in crust" sink,
#236's drivers. With it off, state hashes match #236's head (`marble` hashed only when on, the
supply factor is exactly 1). It needs `carbonate_sediment` (no carbonate, no marble). No new
physical parameter: decarbonation uses `metamorphic_decarbonation`.

Deterministic: per-sample loops in fixed order, no hash-map iteration into results, no new
transcendental math.

## 5. Code

- `src/tectonics/crust.rs`: `CrustCarbon::marble`, ops/`mix`/`is_valid`, `Crust::marble_carbon()`
  (mol/m²).
- `src/tectonics/mod.rs`: `Simulation::marble` (bool, set by the planet), marble in
  `metamorphose_sediment`, `MarbleFlows` (formed by process, eroded), `marble_inventory()`,
  `marble_flows()`, drivers, `apply_surface_change` counting eroded marble.
- `src/tectonics/boundaries.rs`: collision decarbonation of the stacked marble and marble from
  the stacked sediment, accretion marble and transfer, subducted marble, subduction erosion;
  `TrenchSediment::marble_*` counters.
- `src/tectonics/ledger.rs`: `MarbleFlows`, `plates_marble`.
- `src/planet.rs`: set the switch, eroded marble → recycled, `bedrock_carbonate` for the land
  cells, partition (`crust` = inventory, marble lost), hash.
- `src/carbon.rs`: `CarbonParams::marble`, `LandCell::bedrock_carbonate` in the supply.
- `src/main.rs`: snapshot line `marble (#233)`: reservoir, formed (burial / collision /
  accretion), decarbonated (renewed), subducted, eroded, lost (Tmol/yr), mean concentration in
  crust of continental origin, largest sample, share of the crust's carbonate in marble.

## 6. Evaluation

Commit, then via `runs`: barren default 8 seeds × 1000 Myr (`--snapshot-interval 20`), against
#236's head (its runs `r1130-235702-1f14` at `cb6ecbc`, same code as the head; the head adds
only notes); `--biosphere modern --epoch 4`, 4 seeds, as a regression check against
`r1201-002137-e6ef`. Report: marble reservoir over time (and vs #236's booked sink), metamorphic
CO₂ and its timing (correlated with collision stacking per snapshot), marble weathering
(eroded marble, Tmol/yr), subducted marble, lost, carbon closure, pCO₂, temperature, φ,
runtime. Independent evaluation. Results in `notes/issue-233/results.md`.

Expected: the marble reservoir grows more slowly than the booked sink (erosion, subduction and
renewed decarbonation take from it) and may level off; the metamorphic CO₂ rises by the renewed
decarbonation, the arc CO₂ a little by subducted marble; φ recalibrates (the extra degassing is
balanced at the end of the ramp-up, so pCO₂ should change little in the mean).

## 7. Changes after the review ([`review-plan.md`](review-plan.md))

| finding | change |
|---|---|
| M1 0.5 at every collision stacking measures grid churn | **Option (a)**: the stacked crust's marble decarbonates (share `d`) only if its last orogeny (`Crust::orogeny`, set where collisions stack crust) is at least `marble_reheating_interval` = **50 Myr** old (new tectonic parameter; an orogenic cycle lasts ~30–60 Myr). Restacking within one belt does not decarbonate again; a later orogeny does. Crust without an orogeny mark (wedges, arcs, margins) decarbonates at its first stacking, which is its first metamorphism. Turnover (inventory / stacked marble) and a sensitivity run without renewed decarbonation (`--set marble_reheating_interval=1e9`) are reported. |
| M2 a well-mixed column puts losses in the wrong place | `thin_from_below` (thickness cap / delamination, subduction erosion of the underside) **keeps the marble's amount** in the remaining column (capped at pure carbonate, 10 mol/kg): marble lies in the upper crust. Erosion from the top still takes it at the column mean (the column's marble is not resolved by depth; for continental crust the metasediment that holds it is not tracked); this delivers marble late rather than not at all. Stated. |
| M3 pCO₂ probably drifts up | Expectation corrected: φ is calibrated at the end of the ramp-up while the marble is still small; renewed decarbonation and subducted marble grow after it. The drift of pCO₂/temperature against #236 and when the reservoir levels off are reported. Initial marble stays 0 (the issue's and Sebastian's choice from #200's research; the start's basement carries no simulated carbonate history); stated. |
| M4 residual-only `lost` | Partly: with M2 the cap no longer removes marble, so the remaining residual paths are merges, removed plates, overwritten hidden samples and unplaced additions. Unit tests on controlled collisions and accretion require the residual to be 0 to round-off (1e-9) or ≤ 0.1% (accretion, with ledger closing); the planet test requires ≥ 0 and ≤ 2%. The runs report `lost`; if it is not small, its paths are counted. |
| minor: collision addition | `altered` is rescaled as an amount (`altered_carbon / new mass`), the marble's CO₂ is taken out of the felsic mass. |
| minor: accretion test | Test: wedge marble = accreted carbonate / M, and the lower plate's marble is conserved (wedge + subducted). |
| minor: #227 books | With the switch on, the partition's `crust` is the inventory (replacing the booked formula); a test checks collision marble formed = (stacked − decarbonated) carbonate / M. The #200 log's subducted carbonate share stays the sediment's. |
| minor: `before_start` | Marble counters are 0 at `start()`; the drivers include marble only when on. |
| minor: altered carbon asymmetry | Caveat: altered oceanic crust stacked in collisions does not decarbonate (#234 scope), marble does. |
| minor: bit identity | The drivers, the collision expressions and the hash are gated on the switch; the supply factor multiplies by exactly 1. Checked against #236's head (state hashes). |
| E1–E7 | Switch-off hash check; turnover and the sensitivity run; losses; degassing by source and drift over time; marble's location (continental vs other crust, land bedrock carbonate share); plausibility against Earth orientation; modern marble numbers. |
