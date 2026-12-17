# #285: sediment carries U, Th and K: results

Plan: [plan.md](plan.md) (with §10, after the [plan review](review-plan.md)). Independent
evaluation: [evaluation.md](evaluation.md). Full tables and element books: [tables.md](tables.md).
Tool: [tools/metrics285.py](tools/metrics285.py).

## What changed

- Sediment has element inventories (`Cohort::elements`, per unit of its rock mass, in the units
  of the crust's layers).
  - Erosion moves the eroding layers' elements into the step's pool. Deposits take the pool's
    mean concentration, as the felsic/mafic composition already does (#267), and the rest stays
    in transit. The dissolved load returns its elements to transit.
  - Every sediment path carries them: the deformation sheet, gap healing, rifts, plate merges,
    shortening additions and the cover cohort.
- Crust made from sediment takes the sediment's elements instead of the epoch's composition
  (w = f). This covers burial metamorphism, collision stacking and accretionary wedges. The
  wedge's scraped-off metasediment takes the concentration of the lower plate's top layer.
- Subducted sediment and sediment lost to subduction erosion return their elements to the
  mantle, following the sediment's mass path. Arcs keep the epoch's composition: it already
  stands for their whole source, so adding the sediment's elements would count them twice.
- Heat:
  - The sediment's heat is part of the crust's surface heat (`HeatFlow::sediment`). It
    produces `P s m / 2800 kg/m³`, the density at which felsic heat production is defined.
  - It is not part of the Moho temperature, because the sediment lies above the crystalline
    crust. Its blanket would add ~5–10 K; the model has no sediment blanket at all.
- Planet inventory: by default (`thermal.sediment_in_inventory=1`) the felsic sediment and the
  transit count in the planet's inventory like felsic crust. The mantle's complement then covers
  them too, and the sediment cycle no longer changes the planet's inventory. With `=0`, main's
  reference applies (felsic crust only), and the sediment's heat comes out of the complement.
- Books per element: inventory = eroded − buried − stacked − accreted − subducted −
  subduction-eroded − lost + residual. They are logged every snapshot (`sediment elements
  (#285)`), with a `sed_hp` column in the cell dump. History codec unchanged (v24).
- Switch: `thermal.sediment_elements=0` reproduces main bit for bit. State hashes are identical
  (2 seeds × 50 Myr, 3 snapshots each), and the full logs are identical apart from the
  override line. The new dump column is there in both.
- Tests:
  - conservation through the sediment operations, the surface steps (including a negative
    felsic transit), the dissolved load and metamorphism;
  - metasediment taking the elements, and w = f when off;
  - sediment heat and its complement in both variants;
  - the rescale (2.8–2.0 Ga) keeping the sediment's heat;
  - an 8 Myr whole-planet run whose books close.

## Key numbers (8 seeds × 1000 Myr; per-seed means over 500–1000 Myr)

| | ref (main) | sed (default) | sed-noinv |
|---|---|---|---|
| crust radiogenic heat | 11.95 TW | 12.32 (+0.37†) | 12.41 (+0.45†) |
| of which sediment | – | 0.24 TW | 0.25 TW |
| heat booked to the mantle (withheld) | 7.69 TW | 7.76 (+0.06, n.s.) | 7.47 (−0.22, MW p 0.07) |
| of which held for the sediment | – | +0.17 TW | −0.25 TW |
| T_p | 1591 °C | 1591 | 1587 (−3.9 K, 8/8 seeds) |
| continental surface heat flow | 85.4 mW/m² | 86.7 (n.s.) | 88.4 (n.s.) |
| continental Moho (log) | **1046 °C** | 1076 (n.s.) | 1112 (n.s.) |
| Moho of crust > 50 km | 1248 °C | 1267 (n.s.) | 1262 (n.s.) |
| felsic melt | 5.37 Gt/yr | 5.52 (n.s.) | 6.80 (n.s.) |
| continental sediment heat production | – | 1.25 µW/m³ | 1.36 µW/m³ |
| sediment heat per felsic mass vs new crust | – | 1.20 | 1.22 |
| closure residual / eroded (U, Th, K) | – | −1.2e-5 … −1.6e-4 | −1.3e-5 … −1.7e-4 |

† Holm-significant (Mann–Whitney, 51 metrics), 8 of 8 seeds. n.s. = not significant; the
paired seed-to-seed SD of the Moho is ~85 K, so differences of 30–66 K are within noise.

Where the eroded elements go over 1000 Myr (sed, heat-weighted means over seeds):
- 48% subducted and 4% removed by subduction erosion, so ~52% back to the mantle;
- 22% accreted, 10% stacked and 9% buried, so ~41% into new crust;
- ~6% still in the sediment (0.1–0.4 TW).

**Runtime:** measured locally, 2 seeds × 200 Myr, one core each:

| | seed 2 | seed 3 |
|---|---|---|
| sed | 371 s | 358 s |
| main | 367 s | 426 s |

No measurable cost; the differences are machine load. The GitHub-runner times in tables.md come
from mixed hardware and are not comparable.

**Past the rescale** (seeds 0–1 to 2200 Myr): the books close to −3e-5 and −9e-5. After the
enrichment rises, the sediment's heat per felsic mass falls to ~0.6× new crust, like its source
(old crust stays poor, new crust is richer), as the rescale intends.

## Reading

1. **The elements stay in the crust–sediment system and are conserved.**
   - The residual is a few single jumps of loss: sediment on crust samples that the model
     removes (hidden samples of merged or removed plates). They fall in the same intervals as
     the carbon cycle's "lost with crust". This path has no element counter, as it has none
     for mass beyond the ledger's `merges`/`removed_plates`.
   - The residual is ~0.5% of the sediment inventory, ≤ 1.7e-4 of the eroded flux.
2. **#282's "+0.5 TW sediment gap" was mostly not a gap.**
   - With the elements carried, the crystalline crust's heat per felsic mass moves only from
     0.933 to 0.940 of new crust.
   - Most of #282's deficit is the real return of eroded elements to the mantle: about half the
     eroded elements subduct with the sediment.
   - What #285 does move is the sediment's own heat, ~0.24 TW, now produced at the surface.
3. **The mantle term depends on the convention** (decision below).
   - Default: the felsic sediment is in the planet's inventory, and the mantle holds its
     complement (+0.17 TW). This cancels the heat moved to the surface, so withheld and T_p are
     unchanged.
   - sed-noinv: main's reference; the heat moves one for one from the mantle to the surface
     (−0.22 TW, T_p −4 K).
   - Before the seeds diverge (100–300 Myr), the difference in the mantle term equals the
     sediment's booking, which confirms the mechanism.
4. **Moho, melt, land, heat flow:** no resolvable effect in either variant.
   - The "warmer in both" Moho is a shared-reference artefact: two of main's eight seeds are cold
     (925 and 965 °C).
   - The sediment's heat is outside the Moho by design. The only path into the Moho is collision-
     stacked metasediment, worth a few K at most.
   - sed-noinv's larger differences are chaos.
5. **Main runs hot, unrelated to #285:** continental Moho 1046 °C, crust > 50 km 1248 °C,
   T_p 1591 °C. This is the same as #284 found (since #275).
6. **Plausibility:**
   - Continental sediment produces 1.25–1.36 µW/m³ at 3.5–3.0 Ga, 1.2× new crust per felsic
     mass, which is what its source top layer holds (no grain-size or weathering fractionation in
     the model).
   - That is about half of modern sediment's heat production, because of #268's Archean
     enrichment (0.47), not because of #285.
   - The sediment stock is 2.2% of the felsic mass: low against Earth, since the model turns
     buried sediment into crust (main's routing).
   - The subducted share (~50%) is on the high side of modern Earth (20–30%), but plausible for
     fast plates and few shelves.

## Caveats

- The mantle's term is a complement, not a reservoir (#268): subducted elements leave the crust's
  books as a counted flux, but the mantle's heat follows the felsic volume, not the returned
  elements.
- Arcs do not take up subducted sediment's elements (a separate change of the arc composition).
- The transit's heat is in the planet's totals but at no cell.
- Eroded carbonate counts as felsic transit mass (main's routing), so in the default variant it
  joins the planet's inventory without elements: a small extra complement.
- The sediment produces heat at the surface only; no thermal blanket.
- Grid: ~110 km cells; sediment and heat are cell means.

## Decision for Sebastian

**Should the felsic sediment count in the planet's inventory of heat-producing elements?**

| | the planet's inventory | heat booked to the mantle | T_p |
|---|---|---|---|
| default (`sediment_in_inventory=1`) | does not depend on whether felsic material is rock, sediment or in transit | unchanged (+0.06 TW, n.s.) | unchanged |
| `=0` | main's convention; shrinks while sediment exists | −0.22 TW (the sediment's heat moves to the surface one for one) | −4 K |

The independent evaluation also recommends the default: it is the consistent extension of
#268's convention. The `=0` result comes from the shrinking reference, not from physics. The
stakes are small either way.
