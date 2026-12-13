# #285: sediment carries the heat-producing elements (U, Th, K) — plan

Issue: <https://github.com/ISibboI/world-simulator/issues/285>. Follows #282 (#278: every crust
layer carries U, Th, K; melt moves them up; `notes/issue-278/`), which rests on #281 (#268:
felsic heat by composition and epoch, the deficit in the mantle; `notes/issue-268/`). Base:
main b4b1c64 (both merged).

Frame: an Earth-like planet, not Earth; physical plausibility, conservation, plausible ranges;
grid effects (~110 km cells) accepted. Barren planet, epoch 0 = 4.0 Ga. No tuning: nothing here
has a free parameter that is fitted.

## 1. The problem

In #282 the crust's layers carry their element inventories exactly, but sediment carries none.
Erosion removes the top layer with its (enriched, 1.17× new crust per felsic mass) elements; the
sediment holds nothing; burial metamorphism, accretion and collision stacking make crust from
sediment at the epoch's composition (`Layers::uniform(f)`: w = f). The planet's books (#268)
pin each element's total to today's composition × the felsic crust volume, and the mantle holds
the complement `withheld = Σ_j (C_j F − P_j W_j)` (C_j: today's heat production per unit
felsic mass of element j, P_j = E_ref C_j that of new crust of the epoch, F the felsic mass, W_j
the inventory). Eroded elements leave both the crust heat and its complement; metasediment comes
back at w = f. Net: the crust holds 0.95 of its felsic mass's inventory and the mantle term is
+0.5 TW (#282 results, Holm-significant), heat that belongs at the surface.

## 2. State

`Cohort` (the sediment's composition, which already carries the carbonate and the mafic share
through every sediment path) gets `elements: [f64; 3]`: the sediment's inventory of U, Th, K per
unit of its rock mass, in the units of the layers (felsic-mass equivalents of new felsic crust
of the reference epoch, `Layers::elements_of`). Sediment of fertile felsic crust of felsic
fraction f has s = f, like the layer it came from. Carbonate precipitated (#200) has none
(marine carbonate is HPE-poor; its U is a minor term). One more planet-wide pool:
`sediment_transit_elements` beside the existing felsic/mafic transit (§4).

Like the carbonate and mafic share, `elements` is a concentration: mixed by sediment mass where
sediment is added or moved sideways, kept where sediment is removed. Every path that already
handles `Cohort::{carbonate, mafic}` explicitly handles it the same way:
- `Crust::add_sediment` (deposits, merges of plates (`topology`), shortening additions);
- `Crust::remove_sediment_to` (keeps the concentration, so the removed sediment takes
  `s × removed mass`);
- the deformation sheet's `Mixture`, `heal_gap`, `stretch_rift_marking` (amounts summed);
- `start_cover_cohort` (keeps it, as it keeps the carbonate).
Whole-crust copies (`Crust` is `Copy`) carry it automatically.

## 3. Switch

`thermal.sediment_elements` (default on). Active only with the layers' heat
(`Simulation::layer_heat()` is `Some`, i.e. `thermal.crust_heat_layers` and its prerequisites).
Off: nothing writes `Cohort::elements` (stays 0), every crust made from sediment gets main's
w = f, the heat flow is main's, the hash leaves the field out → main bit for bit (checked with
state hashes, 2 seeds × 50 Myr, and the existing determinism tests).

## 4. Paths

| path | now (main) | with the switch |
|---|---|---|
| erosion of bedrock (`apply_surface_change`, `thin_from_top`) | elements removed with the layers, lost | the column's inventory before − after goes to the step's eroded pool |
| erosion of sediment | — | `s × removed mass` to the eroded pool |
| deposits (`compose_deposits`) | felsic/mafic share from one planet-wide mean per step | the same for the elements: the deposits (mass D) take the share `D / max(T_m + E_m, D)` of the pool `T_j + E_j` (transit + eroded inventory; T_m + E_m the transit + eroded felsic and mafic mass, which can be negative, review 2), split by their masses; the rest stays in transit. Exact conservation, never negative. |
| dissolved load (`exchange_carbonate`, `remove_clastic`) | clastic mass leaves as dissolved load, carbonate precipitates | the elements sit in the clastic part (carbonate holds none), so removing clastic mass `a` takes `a / clastic` of the inventory; it goes to the transit pool and comes down with the next deposits |
| burial metamorphism (`metamorphose_sediment`) | new top layer `Layers::uniform(f)`, w = f | new top layer with the sediment's inventory: `w = s × m / (m − CO₂)` per unit of its mass |
| collision stacking (lower plate's sediment → metasediment on its crust) | w = f | its own inventory, as above |
| accretionary wedge (sediment above the décollement) | w = f for the whole wedge | the sediment part brings its inventory; the scraped-off metasediment part (the top of the lower plate's crystalline crust) takes the concentration of that plate's top layer (review 7; its mass is booked as main does) |
| subduction (sediment below the décollement) | mass to the mantle | elements to the mantle, counted (`subducted`) |
| subduction erosion of the forearc's sediment | mass to the mantle | elements to the mantle, counted (`subduction_eroded`) |
| diffuse shortening (the lower plate's crust and sediment moved onto the upper plate) | sediment moved with its cohort | elements move with it (cohort); additions that find no crust are dropped, their elements counted (`lost`, review 8) |
| E rescale (2.8–2.0 Ga, `rescale_elements`) | layers rescaled | sediment and transit rescaled too (and the closure's counters) |

**Arcs.** Subducted sediment's elements go to the mantle, not into the arc crust. The model's
arc crust gets the epoch's composition of new felsic crust (w = f) at a rate set by subduction,
from the mantle reservoir that the complement stands for; that composition already stands for
the arc's whole source (wedge + slab + sediment melt). Adding the subducted sediment's elements
on top would count the sediment contribution twice. This follows the sediment's mass path (to
the mantle) and the carbonate's (the arcs' degassing is one rate per subducted area in the
carbon cycle, not a transfer of the sample's carbonate into arc crust). Real arcs above
sediment-rich trenches are richer in K, Th (Plank & Langmuir 1998); a sediment-dependent arc
composition would be a separate change of the arcs.

## 5. Heat

**Surface heat flow.** A cell's sediment produces `Σ_j P_j s_j m_s / ρ_h` per m² (`m_s =
sediment × SEDIMENT_ROCK_DENSITY` its rock mass, ρ_h = 2800 kg/m³ = `CONTINENTAL_DENSITY`, for
which today's felsic heat production 1.31 µW/m³ is defined; so a unit of inventory produces the
same heat in sediment as in normal continental crust; review 6 replaced the grain density
2700). Added to the crust's
radiogenic heat (`HeatFlow::crust`, the surface heat flow and the cell maps) and logged
separately (`HeatFlow::sediment`).

**Moho temperature.** Not changed: the sediment lies above the crystalline crust, its heat leaves
upward. (It would warm the crust below by `A h²/2k` ≈ 5–10 K under 3–5 km of sediment at
~1.5 µW/m³; the model has no thermal blanket of sediment at all, whose low conductivity is the
larger effect. Left out, noted.)

**The mantle's complement.** The felsic sediment joins the reference of the planet's
inventory: per cell `withheld += Σ_j (C_j F_s − P_j s_j m_s) / ρ_h` with `F_s` the felsic
sediment mass (`Crust::felsic_sediment_mass`: neither mafic nor carbonate). The transit pool
(planet-wide, no cell) adds its heat to the crust total and its complement to the withheld
total (felsic transit mass from the material budget). So erosion → transport → deposition →
burial moves felsic mass and elements together and leaves the mantle term unchanged; only
composition changes (melt migration, which #282 does), new felsic crust (w = f) and losses
(subduction) change it. In main, eroded felsic mass leaves the reference (the planet's total
falls with it) and comes back at w = f.

Caveat kept from #268: the mantle term is a complement, not a reservoir. Subducted elements
leave the crust's books as a counted flux; the mantle's heat follows the felsic volume, not the
returned elements.

## 6. Closure diagnostic

Per element, in felsic-mass equivalents (kg) and as heat (TW):
- **sediment ledger**: `I_sed + I_transit = eroded − buried − stacked − accreted − subducted −
  subduction_eroded + residual` (cumulative since the start; every run starts without
  sediment, so the initial inventory is 0). The residual collects paths without a term
  (sediment lost with hidden crust of merged or removed plates, duplicated samples in
  resampling; the mass ledger books them as `merges`, `removed_plates`, `deformation`). Logged
  per snapshot, relative to the throughput (eroded).
- **transfer checks** (with `--material-budget`): the change of the crust's inventory in the
  surface phase is exactly `−eroded`, in the metamorphism phase exactly `+buried`; crust +
  sediment + transit is unchanged by both phases (per element, to rounding). Logged.
- In the log: inventory of the sediment (heat TW, heat production of continental sediment
  µW/m³), the fluxes (TW-equivalent per Myr), the residual.

## 7. Outputs

- Log: `sediment elements (#285)` line per snapshot (inventory, sediment heat TW, heat per
  felsic mass of the sediment vs new crust, fluxes, closure).
- Cell dump: a column `sed_hp`, the sediment's heat production (µW/m³ of compacted rock).
- History codec: unchanged (no viewer channel; v24 stays).
- State hash: `Cohort::elements` hashed only with the switch on.

## 8. Tests

- `add_sediment`, `remove_sediment_to`, `remove_clastic`: inventory conserved (mixing by mass,
  removal takes `s × mass`).
- `apply_surface_change`: eroded inventory = crust's loss + sediment's loss; deposits get none
  until composed.
- `compose_deposits`: deposits + new transit = old transit + eroded, per element; never negative;
  no mass → no elements.
- metamorphism: the new layer's inventory = the sediment's lost inventory (and the column's
  total crust + sediment unchanged); switch off → w = f.
- trench paths (collision stacking, accretion, subduction, subduction erosion) on a small
  setup: the counters equal the inventories that left; crust + sediment + counted losses
  conserved.
- Mixture / heal_gap / stretch: inventory conserved.
- heat: a column with sediment of inventory s produces `P s m / ρ_h`; crust + sediment +
  withheld = C × (felsic crust + felsic sediment) / … (budget test extended);
  switch off → main's numbers.
- rescale: sediment keeps its heat production.
- integration: a short run with sediment, the closure residual ≈ 0 relative to the throughput.
- bit for bit: `thermal.sediment_elements=0` gives main's state hashes (quick run, 2 seeds,
  50 Myr; outside the test suite).

## 9. Evaluation

8 seeds × 1000 Myr, barren default, `--duration 1000 --snapshot-interval 100 --cell-dump
--material-budget` (GitHub runners via `runs`):
- **sed**: this branch (default on);
- **ref**: main b4b1c64 (same flags).
Means over 500–1000 Myr per seed, exact Wilcoxon signed-rank paired by seed and Mann–Whitney U,
Holm over the metrics (#268/#278 tools, extended). Metrics: withheld (heat booked to the
mantle), sediment heat production (TW, µW/m³ of continental sediment), crust radiogenic heat,
continental surface heat flow, continental Moho (and > 50 km), T_p, element closure, felsic melt
flux (melt budget) and its heat per mass, metasediment flux, volume, land, sea level, runtime.
Report the continental Moho of current main as it stands (#284 found main hot since #275: 1046
°C; not chased here).

Expectations (not targets): withheld −0.4 to −0.5 TW; that heat appears as sediment heat and,
after burial, as crust heat near the top; continental heat flow up by a few mW/m²; Moho within
a few K (metasediment carries 1.17× new-crust heat per felsic mass to the top of the crust,
where it barely warms the base); T_p slightly cooler (less mantle heat).

## 10. After the plan review (`review-plan.md`)

All three must-fix and the should-fix items are folded in:
1. **The mantle term.** With the felsic sediment in the planet's inventory, the planet's total
   rises against main by `C × (felsic sediment + transit)`, and the mantle's complement for it
   (`(C − P) F_s`, P = 0.47 C up to 2.8 Ga) can outweigh the elements that now stay at the
   surface: the withheld term need not fall. Main's convention instead lets the planet's
   inventory fall with the sediment stock. Both are run:
   - `thermal.sediment_in_inventory=1` (default): the felsic sediment is in the reference; the
     planet's inventory does not depend on whether felsic material is rock or sediment;
   - `=0`: main's reference (felsic crust only); the sediment's heat comes out of the
     complement (`withheld −= P s m / ρ_h`), so the heat moves from the mantle to the surface
     one for one, and the planet's total stays main's.
   The withheld heat is logged split (crystalline crust, sediment + transit:
   `HeatFlow::withheld_sediment`), with the felsic sediment mass. The expectations in §9 are
   replaced: no sign is predicted for the default.
2. Deposit composition with negative/small transit: see §4 (denominator `max(T_m + E_m, D)`);
   unit test with a negative felsic transit.
3. The closure's source is bedrock erosion only (`eroded` = what the crystalline crust lost);
   re-eroded sediment and the dissolved load move elements from sediment to transit inside the
   books. Residual relative to the eroded bedrock.
4. Dissolved load: by clastic share (§4).
5. Eroded carbonate counts as felsic transit mass in main (`apply_surface_change`); in the
   default variant it joins the reference without elements. Quantified through the withheld
   split and the felsic sediment mass; a main quirk, not changed.
6. ρ_h = 2800 kg/m³ (§5).
7. Wedge metasediment from the lower plate's top layer (§4).
8. Dropped shortening additions counted (`lost`).
9. The rescale (2.8–2.0 Ga) is unit-tested with sediment (its heat stays); two seeds run to
   2200 Myr to see the rescale in a run.
10. The transit's heat is in the planet's totals but at no cell (noted); `sediment_transit` is
    read directly (not through `felsic_and_sediment`, which is zero without
    `--material-budget`).
Bit for bit: state hashes and the full logs (less timings and the new log line) of
`thermal.sediment_elements=0` against main. The cell dump gains a column `sed_hp` in both.

**Evaluation arms (replacing §9's):** `sed` (default), `sed-noinv`
(`thermal.sediment_in_inventory=0`), `ref` (main b4b1c64), 8 seeds × 1000 Myr each; `sed` and
`ref` seeds 0–1 to 2200 Myr.
