# #248 plan: the age of mixed (hybrid) sea floor

## Problem

`Crust::birth` is used for two different things:

1. **the thermal state of the lithosphere**: GDH1 thermal subsidence, strength, slab pull
   (capped at `slab_pull_max_age`), ridge classification, subduction-initiation age contrasts,
   ridge push, hydrothermal alteration;
2. **the age of the sea floor** in the log (`sea floor: … ≥ 200 Myr`, ocean-age percentiles,
   histogram), the cell dump, the crust-age render mode and the cell info.

For (1) `birth` is a *thermal-equivalent* age. Continental lithosphere gets a nominal
`birth = −1000` ("fully cooled"); stretching resets it (McKenzie heating); and where samples
mix (crustal flow and front absorption in `sheet::Mixture`), the thermal uplift fractions are
mixed by crust mass and inverted back to an age, falling back to the **oldest contributor's
birth** once the mixture is fully cooled.

That inversion is ill-conditioned for old lithosphere. The thermal fraction at 200 Myr is
0.003 and falls by e per 36 Myr, so mixing *any* share of fully cooled continental lithosphere
into old sea floor adds tens of Myr per mixing, and repeated mixing drives it to the fallback:
the continent's nominal −1000. Thermally this is harmless (the anomaly is metres either way),
but as a sea-floor age it is wrong: hybrid crust (felsic > 0.2, still thin and dense, so
classified oceanic) shows ages older than any oceanic crust on the planet (#14: 64% of the
"≥ 500 Myr sea floor" on main is hybrid).

## Diagnosis (measured, see results.md)

Instrumented build (branch `diag/issue-248-paths`, not for merge): every sample carries the
operation that last set its `birth` and the operation that made it older than its youngest
contributor by > 50 Myr. Candidates:
- `sheet::Mixture` (crustal flow; front absorption), heat-weighted by crust mass, fallback to
  the oldest contributor;
- `heal_gap` (youngest neighbour's birth: never ages);
- `stretch_rift` and the donors' McKenzie reset (only continental donors; makes younger);
- the sheet's β heating (makes younger);
- composition changes that keep the receiver's birth: `add_crust` (arcs, plume crust, stacking,
  metamorphism, lateral crust flows at boundaries), `add_crystalline` (plate merges). A
  continental sample (`birth = −1000`) can turn thin and dense by mafic additions and then shows
  as ancient sea floor.

## Design

Keep the two meanings apart with one new tracer, **`Crust::floor_birth`**: the formation time of
the sample's oceanic crust (crust formed at a ridge), or `NO_SEA_FLOOR` (−∞) for crust without
any.

- New oceanic crust: `floor_birth = birth = time`. Initial continents: `NO_SEA_FLOOR`.
- Where samples mix (`sheet::Mixture`: crustal flow and front absorption; `heal_gap`;
  `stretch_rift`; `topology::add_crystalline` in merges): the **mean of the contributors'
  formation times weighted by the mafic mass they give** (`FloorMix`). Felsic crust formed at
  no ridge, so it carries no weight; contributors without sea floor carry none; with no weight
  left the result has no sea floor.
- Crust added on top (`add_crust`: arcs, plateaus, accreted crust, metasediment) leaves it
  unchanged: it is not crust formed at a ridge, and the basement's ridge age stays the sea-floor
  age, as on ocean-floor age maps. Stacked lower-plate crust and lateral flows of crystalline
  crust at boundaries mix it by mafic mass (after the review and Sebastian's follow-up). Copies (`..*crust`, splitting, scaling) keep it.
- Property: a sea-floor age is never older than the oldest ridge-formed crust that contributed,
  so never older than `time + 180 Myr` (the oldest initial sea floor).
- `Crust::sea_floor_age(time) -> Option<f64>`.

Physical meaning: the mean crystallisation age of the sample's ridge-formed crust; for pure
oceanic crust it equals `birth`. For a 110 km cell that is part margin, part ocean, it is the
age of the ocean part, which is what a sea-floor age map shows (mixed pixels average).

Why a new field rather than a different mixing rule for `birth`: `birth` is a thermal-equivalent
age by design (stretching resets it, mixtures average heat). Any rule that keeps it a good
sea-floor age would break that (e.g. a stretched margin has no formation age at all), and any
rule that keeps it thermal stays ill-conditioned at old ages. One f64 per sample is the minimal
state; mafic mass is derived from the existing `felsic` tracer.

### Consumers

| use | age | why |
|---|---|---|
| GDH1 thermal subsidence, strength, slab pull, ridge push, ridges, initiation contrasts, invasion hazard, hydrothermal alteration | thermal (`birth`), unchanged | physics of the lithosphere's heat; for pure oceanic crust identical to the formation age |
| log: ocean-age percentiles, histogram, > 150 Myr, ≥ 200 Myr (all and at continents), sea floor mean and ≥ 200 Myr, filled ≥ 200 Myr | `sea_floor_age` | sea-floor age statistics |
| log: oceanic crust without ridge crust | new | share of oceanic-class crust with no sea-floor age (left out of the ages) |
| cell dump | new column `floor_age`; `age` stays thermal | analysis scripts |
| crust-age render mode, cell info | new `CellInfo::sea_floor_age` (history channel, format version 17) | the map is a sea-floor age map |

GDH1 subsidence keeps the thermal age on purpose: for a hybrid sample, its lithosphere is
partly continental and the heat-mixed age is the better input; for pure oceanic crust both ages
are equal. So the dynamics are unchanged by construction: the state hashes must equal main's.
The task asked to check that subsidence and slab pull do not change in unintended ways; they do
not change at all.

Not done (noted as a possible follow-up): `Mixture` weights the thermal heat by crust mass;
lithosphere heat moves with area (a share of a column), so area weighting would be more
physical. It slightly over-ages young margins (a 10% area share of 35 km continent in 20 Myr
sea floor weighs 35% by mass: ~35 instead of ~22 Myr, a few hundred metres deeper). It changes
the dynamics and is a separate question from the age label.

## Evaluation

- Barren default, 8 seeds × 1000 Myr, `--snapshot-interval 100 --cell-dump`, on GitHub runners.
  The base run is the instrumented build (bit-identical dynamics to main), the fix run this
  branch. State hashes must match snapshot for snapshot.
- #14's `ancient.py` / `options.py` over 500–1000 Myr, with the thermal `age` (main's
  numbers) and with `floor_age` (fixed): ≥ 200/300/500 Myr shares of the sea floor (all and
  mafic-only), oldest trapped basin, sediment on old floor, trapped-water area.
- Side effects: identical hashes imply identical plate count, collision length, felsic balance,
  sea level, carbon closure; runtime is compared.
- Independent review of plan and code; independent evaluation of the results.
