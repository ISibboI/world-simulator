# #263: results — mafic lower continental crust, cap removal

Barren default start (epoch 0), 8 seeds × 1000 Myr, snapshots and cell dumps every 100 Myr.
Project goal: an Earth-like planet, not Earth; ~110 km cells (a column is a cell mean).

Runs (`agent-scratch/runs/` in the worktree; tool `tools/analyse.py`, full table `table.md`):
- `base`: main 8972099 + diagnostic counters only (ee19ea7, identical dynamics);
- `comp`: composition change, cap kept (d417863);
- `final`: + cap removal (ff6b274, the PR);
- `altx`: alternative for the decision: all arcs basaltic andesite (felsic 0.21, density
  2898 kg/m³ from the composition), roots founder only through #261, cap removed (temporary
  branch, not in the PR).

Unless noted: log metrics are per-seed means over the 500–1000 Myr snapshots, then the mean
[min..max] over seeds; dump metrics pooled over seeds and the 500–1000 Myr dumps.
"Continental" = crust of continental origin (dump class 0), "felsic" in true mass fractions
(main's tracer × 0.63). Plan and review: `plan.md`, `plan-review.md`.

## 1. The cap on main (measured first)

| | main (`base`) |
|---|---|
| additions that did not fit below 75 km, even after spilling | **55 per run** [19..107] (≈ one per 18 Myr) |
| mass removed by the cap | **≈ 0.027 Gt/yr** (0.049 Gt/yr "additions lost" minus 0.022 Gt/yr of additions without receiving crust, which stay on the branch) ≈ 0.35% of arc production, ~0.2% of the continental crust over 1000 Myr |
| additions without receiving crust | 1075 per run (not the cap) |
| crust thicker than 75 km in dumps | none |

The cap is rarely hit and removes little mass: it is a safety valve, not a main sink. On the
branch the same events (42 per run) place the crust beyond 75 km instead, and no dump shows
crust thicker than 75 km (thickest 74 km). **The trigger for adding basal melting (> 80 km in
> 0.01% of cells, or a growing thickest column) is not met**, so no new process was added: the
mafic roots founder, thick felsic crust flows laterally (existing crustal flow above 40 km)
and erodes.

## 2. Composition

| | main | comp | **final** | altx |
|---|---|---|---|---|
| felsic fraction of continental crust (dumps 500–1000) | 0.61 (from 0.63; dilution by stacked oceanic/arc crust) | 0.68 | **0.67** [0.64..0.73] | 0.65 |
| … at 1000 Myr | 0.60 | 0.69 | **0.68** | 0.66 |
| felsic fraction of transitional crust (log) | – | 0.22 | 0.25 | 0.20 |
| eclogite foundering, all | 1.44 Gt/yr | 3.08 | **2.79** [1.3..4.5] | 2.60 |
| … from continental crust | – | 2.86 | **2.62** (~0.9 km³/yr) | 2.14 |
| arc cumulates foundered (implied, 2 × arc crust on thickened crust) | – | 8.4 | 8.2 | – |

- The continental felsic fraction now **evolves**: thickened continental roots lose their mafic
  lower part through #261's eclogite step (Tibet/Puna/Sierra Nevada type), so continents
  become more felsic (0.63 → 0.68 over 1000 Myr). On main it drifts down (0.63 → 0.60), since
  nothing removes mafic material from continents.
- Continental foundering, ~0.9 km³/yr, is of the order of estimates of lower-crust
  delamination on Earth (~1 km³/yr; Clift et al. 2009, *mem.*), plus the cumulates foundered
  under arcs (implied ~3 km³/yr; Jagoutz & Schmidt 2013 give 6–8 km³/yr for all arcs).
- Earth's bulk crust (0.63) lies between the start and the 1000 Myr value. An Earth-like
  planet need not match it.

## 3. Thick crust, relief

| | main | comp | **final** | altx |
|---|---|---|---|---|
| cells with > 40 km mafic crust | 0.020% | 0.028% | **0.021%** | 0.073% |
| continental crust > 50 km (share of all cells) | 0.91% [0..10.4] | 0.41% | **0.38%** [0..3.4] | 0.20% |
| continental crust > 60 km | 0.14% | 0.002% | **0.006%** | 0.003% |
| crust > 75 km | 0 | 0 | **0** | 0 |
| thickest column (mean per dump) | 59.6 km (max 74) | 55.9 | **55.6** (max 74) | 54.9 |
| highest land (log) | 3.04 km [2.2..4.5] | 3.65 | **3.49** [2.6..4.6] | 3.30 |
| land p50 / p90 / p99 (pooled) | 224 / 1648 / 3629 m | 192 / 1896 / 3778 | **187 / 1658 / 3995** | 160 / 1386 / 3056 |

- Thickened continental crust is trimmed to ~45–55 km, where its Moho is hot enough and the
  mafic root lies below the transition; > 60 km columns almost vanish. The roots leave at
  2950 kg/m³, so the remaining crust is lighter and stands higher: the highest land and land
  p99 rise a little although the crust is thinner (uplift after root loss, as in the Puna and
  Sierra Nevada). Mann–Whitney U on per-seed means (base vs final, two-sided): land p90
  p = 0.96, p99 p = 0.16, continental > 50 km p = 0.88: within seed noise.
- **Plateau runaway (#256):** none here: no crust above 75 km, and the thickest column is
  lower than on main. The #256/#260 branches were not combined with this one.

## 4. Continental volume (the main caveat)

| | main | comp | **final** | altx |
|---|---|---|---|---|
| continental volume (km × cells), dumps 500–1000 | 5.03e5 | 4.49e5 | **4.53e5** | 4.28e5 |
| … at 1000 Myr (start 5.22e5) | 5.03e5 (−4%) | 4.36e5 | **4.40e5 (−16%)** | 4.09e5 (−22%) |
| crust of continental origin (log) | 34.9% | 31.8% | **32.0%** | 31.8% |
| continental crust mass (log) | 1.63e10 Gt | 1.43e10 | **1.42e10** | 1.41e10 |

All eight seeds have less continental crust on the branch (−10% over 500–1000 Myr;
Mann–Whitney U on per-seed means, p = 0.0002). Main keeps the volume roughly constant after
the first 100 Myr; the branch loses ~1.5% per 100 Myr, slowing a little towards 1000 Myr. The
continental foundering (~2.6 Gt/yr) is a new sink that the arcs (7.7 Gt/yr, unchanged) do not
make up. Likely reasons it is too large:
- **No thermal lag** (#228 simplification): freshly thickened crust gets its steady Moho
  temperature at once (65 km → ~1180 °C), so every root above ~45–55 km founders within Myr.
  On Earth thickened crust warms over ~h²/κ, tens of Myr, during which it also erodes and
  spreads (Tibet has held 70 km crust for > 30 Myr).
- **All mafic crust below the transition counts as eclogite denser than the mantle.**
  Plagioclase-rich mafic granulite stays lighter than the mantle to higher pressure; only
  garnet-rich (pyroxenite, eclogite) compositions founder (Jull & Kelemen 2001).
- Part of the mafic lower third of continental-arc crust founders again where arcs thicken a
  continental margin, although the J&S cumulates are already counted as gone.

The alternative X (mafic-rich arc input through #261) loses even more continental crust and
land (p90 1.4 km), and its arc crust stays basaltic (transitional felsic 0.20): the model's
Moho temperature has no arc magmatic heat, so arc roots at 20–45 km rarely founder. It is not
proposed.

## 5. Sea level, climate, plates

| | main | comp | **final** | altx |
|---|---|---|---|---|
| sea level (dry offset) | +861 m [686..947] | +731 | **+741** [473..845] | +677 |
| land | 22.0% [13..27] | 21.2% | **20.1%** [16..24] | 20.9% |
| global temperature | 21.5 °C | 21.8 | **21.9** | 21.8 |
| pCO₂ | 0.78 bar | 0.81 | **0.80** | 0.80 |
| plates | 19.1 [12.7..25.8] | 18.8 | **19.2** [12..29] | 19.6 |
| mean speed | 4.20 cm/yr | 4.21 | **4.17** | 4.02 |
| mean ocean age | 58 Myr | 63 | **65** | 67 |
| runtime | 1180 s [875..1380] | 1024 | **1148** | 1227 |

Sea level is ~120 m lower (less continental crust displaces less water); land, climate and
plates are within seed noise. Runtimes mix GitHub runners and tktie and are not comparable to
better than ±20%; the code adds one `is_continental_origin` call per sample and step in the
foundering pass and a per-snapshot log loop.

## 6. Conservation

- Crust mass ledger: no snapshot shows a residual ≥ 0.005 Gt/yr (base, comp, final, altx).
- Carbon closure residual 1.4e8 mol on the branch, 1.2e8 on main (both ~1e-10 of the
  reservoirs).
- Felsic mass: see `felsic-budget.md` (two seeds with `--material-budget`).
- The cap removal keeps mass (test `crust_beyond_the_cap_is_kept`); `add_crust` no longer
  trims columns that were already thicker than the cap.

## 7. Grid

Columns are ~110 km cell means: a foundering "root" is a cell's mean mafic thickness below the
transition, while real drips are 10–50 km wide; the thickened belts that founder are one to a
few cells wide.
