# #228: results — eclogite foundering of thick mafic crust

Barren default start, 8 seeds × 1000 Myr, snapshots and cell dumps every 100 Myr. Runs:
- main at 5322e16: `agent-scratch/runs/main-base`;
- the final branch code: `agent-scratch/runs/v2`;
- the draft before the review fixes: `v1`, for reference.

Tools: `tools/mafic.py` (cell dumps), `tools/compare.py` (logs), `tools/table.py`
(timescales). Unless noted, values are the mean over seeds of each seed's mean over the 500–1000 Myr
snapshots, with the [min..max] over seeds.

Method: `investigation.md`. Review: `plan-review.md`.

## Thick mafic crust (target ~0 above 40 km)

| | main | branch |
|---|---|---|
| cells with > 40 km mafic crust (dumps ≥ 100 Myr) | 0.090% (max 0.44%) | **0.009%** (max 0.04%) |
| felsic < 0.3 and > 40 km thick (#106 measure) | 0.096% | 0.031% |
| cells with > 30 km mafic crust | 0.30% | 0.13% |
| thickest mafic column per dump (≥ 500 Myr) | 62 km (up to the 75 km cap) | 40 km (max 50) |
| mafic plateaus (felsic < 0.3, > 12 km): share, p99 thickness, on land | 1.6%, 71 km, 3.8% | 1.5%, 44 km, 1.1% |

The remaining > 40 km columns are 42–53 km thick, almost all submarine (mean −1.9 km) and on young
or plume-reheated lithosphere. There the Moho is near 1000 °C or hotter, so the eclogite
transition lies deeper (~52 km at the 1100 °C cap of the Clapeyron extrapolation). That is
physically consistent: hot basalt needs more pressure. On old lithosphere, mafic columns of
40–45 km stay, because their Moho is at 550–630 °C (metastable, high viscosity). Earth's thickest
mafic crust today, Ontong Java and Iceland, is ≤ 40 km.

## Recycled crust, budgets, conservation

| | main | branch |
|---|---|---|
| eclogite foundering | – | **−1.09 Gt/yr** [−0.64..−1.59] ≈ 0.37 km³/yr |
| arcs | +6.8 Gt/yr | +7.5 |
| collision stacking | +20.3 Gt/yr | +19.3 |
| subducted transitional crust | −3.0 Gt/yr | −3.3 |
| LIPs | 2.0 Gt/yr | 1.5 (random LIP volumes; seed noise) |
| crust of continental origin | 36.3% | 35.6% |
| crust mass ledger residual | below the 0.005 Gt/yr print threshold | below the threshold |
| altered-crust carbon "lost" at 1000 Myr | 0.52 × 10¹⁸ mol | 0.24 × 10¹⁸ |
| carbon closure residual (mol) | 1.2 × 10⁸ | 1.2 × 10⁸ |

Foundering removes ~15% of the arc production. Estimates of lower-crust foundering beneath Earth's
arcs are of the order of the arc's mafic cumulate production (Jull & Kelemen 2001; Kay & Kay 1993),
so this is modest and plausible. The foundered altered carbon (~2% of the subducted altered carbon)
joins the subducted altered carbon. The books close.

## Orogens, plateaus, relief

| | main | branch |
|---|---|---|
| highest land | 2.81 km [1.6..3.7] | 2.83 km [2.1..3.3] |
| land p99 (dumps ≥ 100 Myr) | 2.36 km | 2.33 km |
| mean land elevation | 455 m [155..934] | 380 m [256..575] |
| continental crust > 50 km | 3.0% [0..13.8] | 1.1% [0..4.7] |
| crust > 45 km: share, mean elevation | 2.8%, +1.17 km | 2.0%, +1.37 km |
| thickest crust (dumps) | 70.5 km | 59.7 km |
| mean mafic thickness in continental columns | 1.40 km | 1.03 km |

Orogen heights do not change: the highest land and p99 are the same. Thick columns are fewer, and
those that remain stand higher: the submerged 60–75 km mafic/arc stacks over downwellings are
gone. Continental columns with arc or plateau material in their base lose that base (Sierra
Nevada/Puna style), which lowers the share > 50 km. Mean land is lower, within the seed range.

**Plateau fate at trenches.** Unchanged, and by construction the Cloos (1993) rule: plateaus with
more than ~17 km of basalt resist subduction and are accreted or stacked; thinner ones subduct.
Subducted transitional crust is −3.0 → −3.3 Gt/yr and collision stacking 20 → 19 Gt/yr. What
changes is their afterlife: accreted and stacked plateaus no longer pile up beyond ~45–52 km.

## Plates, sea level, climate (within seed noise)

| | main | branch |
|---|---|---|
| plates | 15.4 [8.7..23.3] | 18.6 [11.3..28] |
| mean speed | 4.05 cm/yr | 3.99 |
| mean ocean age | 64 Myr | 61 |
| sea level (dry offset) | +911 m | +893 |
| land | 21.9% | 20.4% |
| global temperature | 18.7 °C | 19.0 |
| pCO₂ | 0.44 bar | 0.45 |
| runtime (GitHub runners) | 1146 s [983..1274] | 1238 s [1050..1400] (v1: 1082) |

The foundering pass is one loop over the samples per step. The runtime differences between
main, v1 and v2 are runner noise (v1 was faster than main).

## Limits and follow-ups

- **Continental roots.** Crust that started continental is all felsic in the tracer, so its own
  mafic lower crust never founders (Tibet/Puna-type delamination of continental roots). It
  needs a lower-crust composition for continents. Follow-up.
- **Transient isostasy.** Reaction and foundering are one stage, so not-yet-foundered eclogite
  counts at crust density. The surface goes down a little when the root leaves, instead of first
  down (eclogitisation) and then up (removal). The end state is right.
- **No reheating after delamination.** Asthenosphere replaces the removed root, which on Earth
  gives uplift and magmatism (Kay & Kay 1993). Follow-up.
- **#208 phase 3.** `EclogiteParams::mantle_temperature` (read in one place,
  `Simulation::eclogite_mantle_temperature`) becomes simulated state. A hotter mantle raises the
  Moho temperature and the density contrast, so thick mafic crust founders sooner. The GDH1
  subsidence does not scale with it yet.
- **Slab eclogitisation** (#141: thick basaltic crust resisting subduction): it touches the
  subduction-resistance rule and slab pull, so it belongs in #208 phase 3, not here.
- **The #221 plume cap** (40 km of mafic crust) stays. The new rule would also remove plume crust
  beyond the transition, so phase 3 may replace the cap.
- **Grid.** Columns are ~110 km cell means. Real drips are 10–50 km wide; the model removes a
  cell's mean eclogite at the drip rate.
