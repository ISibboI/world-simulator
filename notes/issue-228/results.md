# #228: results — eclogite foundering of thick mafic crust

Barren default start, 8 seeds × 1000 Myr, snapshots and cell dumps every 100 Myr.

Runs:
- `agent-scratch/runs/main-base`: main at 5322e16;
- `v3`: the final branch code;
- `v2`: the code before the evaluation fix (felsic heat production spread uniformly);
- `v1`: the draft before the plan review.

Tools are in `tools/`:
- `mafic.py`, `remaining.py`: cell dumps;
- `compare.py`: logs;
- `table.py`: timescales.

Unless noted, values are the mean over seeds of each seed's mean over the 500–1000 Myr snapshots, [min..max] over seeds.

Method: `investigation.md`. Reviews: `plan-review.md`, `evaluation.md`.

## Thick mafic crust (target ~0 above 40 km)

| | main | branch (v3) |
|---|---|---|
| cells with > 40 km mafic crust (dumps ≥ 100 Myr) | 0.090% (max 0.44%) | **0.010%** (max 0.07%) |
| felsic < 0.3 and > 40 km thick (the #106 measure) | 0.096% | 0.031% |
| cells with > 30 km mafic crust | 0.30% | 0.12% |
| thickest mafic column per dump (≥ 500 Myr) | 62 km, up to the 75 km cap | 40 km (max 48) |
| mafic plateaus (felsic < 0.3, > 12 km): share | 1.6% | 1.4% |
| mafic plateaus: p99 thickness | 71 km | 45 km |
| mafic plateaus: on land | 3.8% | 0.6% |

**Why some columns stay above 40 km.** The remaining columns are 42–50 km thick and almost all submarine (mean −2.2 km). Most sit on old, cold lithosphere:
- thermal age p10/50/90: 77/206/508 Myr;
- Moho p10/50/90: 573/626/727 °C, recomputed per cell;
- transition depth: median 36 km, so most of each column lies inside the eclogite field.

They persist because the reaction is too slow in cold crust: ~600 Myr at 600 °C, practically never at 550 °C. Dry granulite does stay unconverted far inside the eclogite field (Holsnøy), so this is physically defensible. Only ~7% are young or plume-heated with a Moho at ≥ 950 °C; there the transition lies deeper, at up to ~52 km. Earth's thickest mafic crust today is Ontong Java and Iceland, ≤ 40 km.

## Recycled crust, budgets, conservation

| | main | branch (v3) |
|---|---|---|
| eclogite foundering | – | **−1.32 Gt/yr** [−0.46..−2.28] ≈ 0.45 km³/yr |
| arcs | +6.8 Gt/yr | +7.4 |
| collision stacking | +20.3 Gt/yr | +21.0 |
| subducted transitional crust | −3.0 Gt/yr | −3.3 |
| crust of continental origin | 36.3% | 35.6% |
| crust mass ledger residual | below the 0.005 Gt/yr print threshold | below the threshold |
| altered-crust carbon "lost" at 1000 Myr | 0.52 × 10¹⁸ mol (seed noise: seeds 6 and 7) | 0.27 × 10¹⁸ |
| carbon closure residual (mol) | 1.2 × 10⁸ | 1.5 × 10⁸ |

Foundering is a steady process, not a one-off purge. It removes ~18% of the arc production, which is the order that estimates of lower-crust foundering beneath Earth's arcs give (Jull & Kelemen 2001; Kay & Kay 1993). Most of it comes from columns with arc material in their base, continental ones included (Sierra Nevada / Puna style), not from plateaus: the plateaus are trimmed to the transition early and then stay there. The foundered altered carbon joins the subducted altered carbon, and the books close.

## Orogens, plateaus, relief

| | main | branch (v3) |
|---|---|---|
| highest land | 2.81 km [1.6..3.7] | 2.77 km [1.9..3.4] |
| land p50/p90/p99 (pooled, ≥ 500 Myr) | 180/1495/3212 m | 214/1493/2779 m |
| mean land elevation | 455 m [155..934] | 433 m [194..882] |
| continental crust 45–50 km (share of all cells) | 1.44% | 1.37% |
| continental crust > 50 km | 1.06% | 0.65% |
| continental crust > 55 km | 0.44% | 0.12% |
| thickest crust (dumps) | 70.5 km | 60.1 km |

Orogens keep their heights: the highest land, the median and p90 are the same as on main. The pooled land p99 is lower (3.2 → 2.8 km), and so is the share of continental crust thicker than 50 km: continental columns with arc or plateau material in their base lose it once they are thicker than ~50 km. On Earth, root loss is followed by uplift and magmatism, which the model does not have yet (see the limits). The submerged 60–75 km mafic/arc stacks over long-lived downwellings are gone.

In v2, felsic heat production was spread uniformly over the felsic layer, which made the Moho of continental columns ~120 K too hot. That lowered land p90 to 1230 m and continental crust > 50 km to 0.47%. The final version concentrates the felsic heat towards the top (exponential), and both figures recover.

**Plateau fate at trenches.** Unchanged. In the model it follows the Cloos (1993) rule by construction: plateaus with more than ~17 km of basalt resist subduction and are accreted or stacked, while thinner ones subduct. Subducted transitional crust changes from −3.0 to −3.3 Gt/yr, and collision stacking from 20 to 21 Gt/yr. What changes is what happens after accretion: accreted and stacked plateaus no longer pile up beyond ~45–50 km.

## Plates, sea level, climate (within seed noise)

| | main | branch (v3) |
|---|---|---|
| plates | 15.4 [8.7..23.3] | 18.5 [12..23.8] |
| mean speed | 4.05 cm/yr | 3.84 |
| mean ocean age | 64 Myr | 66 |
| sea level (dry offset) | +911 m | +864 [759..942] |
| land | 21.9% | 20.0% |
| global temperature | 18.7 °C | 19.2 |
| pCO₂ | 0.44 bar | 0.46 |
| runtime | 1146 s [983..1274] | 1270 s [1189..1320] |

Runtime: these runs went to GitHub runners and partly to tktie (v3: 4 seeds each). The runner groups differ by up to ±25% between requests (v1 ran at 846–1325 s), so the differences are not measurable this way. The foundering pass is one loop over ~50k samples per step with a few exp/erfc calls each, an estimated few seconds per 1000 Myr run.

## Limits and follow-ups

- **Continental roots.** Crust that started continental is all felsic in the tracer, so its own mafic lower crust never founders. Tibet- and Puna-type delamination of continental roots is therefore not covered; only mafic material added during the run (oceanic, plateau and arc crust) founders. This needs a lower-crust composition for continents.
- **Transient isostasy.** Reaction and foundering are one stage, so not-yet-foundered eclogite counts at crust density. When the root leaves, the surface goes down a little, instead of first down (eclogitisation) and then up (removal). The end state is right.
- **No reheating after delamination.** On Earth, asthenosphere replaces the removed root, which gives uplift and magmatism (Kay & Kay 1993). That would partly restore the p99 relief. Follow-up.
- **#208 phase 3.** `EclogiteParams::mantle_temperature` (read in one place, `Simulation::eclogite_mantle_temperature`) becomes simulated state. A hotter mantle raises the Moho temperature and the density contrast, so thick mafic crust founders sooner. The GDH1 subsidence does not scale with the mantle temperature yet.
- **Slab eclogitisation** (#141: thick basaltic crust resists subduction). It touches the subduction-resistance rule and slab pull, so it belongs in #208 phase 3, not here.
- **The #221 plume cap** (40 km of mafic crust) stays. The new rule would also remove plume crust beyond the transition, so phase 3 may replace the cap.
- **Grid.** Columns are ~110 km cell means, while real drips are 10–50 km wide; the model removes a cell's mean eclogite at the drip rate. Trimming columns to the transition depth piles up a few cells at 38–40 km of mafic crust.

## Check against the new main (with #254 ridge crust and #255 day length)

After merging main (220da09), I ran 8 seeds × 1000 Myr for the new main (`runs/main2`) and for the merged branch (`runs/v4`):

| | new main | branch |
|---|---|---|
| cells with > 40 km mafic crust (dumps ≥ 100 Myr) | 0.056% | **0.009%** |
| thickest mafic column (mean per dump) | 50 km (up to 74) | 38 km (max 52) |
| eclogite foundering | – | 1.44 Gt/yr |
| collision stacking | 42 Gt/yr [6..129] | 24 [7..73] |
| continental crust > 50 km (pooled, ≥ 500 Myr) | 2.24% | 0.91% |
| land p50/p90/p99 (pooled) | 288/2387/4845 m | 224/1648/3629 m |
| highest land | 3.5 km [2.5..5.5] | 3.0 km [2.2..4.5] |
| land, sea level, T, pCO₂, plates | 23.0%, +839 m, 20.9 °C, 0.77 bar, 18.9 | 22.0%, +861 m, 21.5 °C, 0.78 bar, 19.1 |

The new main thickens continents more than the old one did: continental crust > 50 km is 2.2% against 1.1% before, and land p90 is 2.4 km against 1.5 km. Most of this comes from one seed (seed 6: 10.9% of the cells are continental crust > 50 km, land p90 4.6 km). The branch brings these figures back to about the old main's level (0.9%, 1.6 km). The cause is not isolated here. A plausible one is #254's thicker crust from fast ridges: it adds mafic mass to what is stacked in collisions, and that mass founders once it is deeper than the transition. Seed-to-seed variation is large (chaotic divergence), so the per-seed comparison is only indicative. The crust ledger residual stays below the print threshold.
