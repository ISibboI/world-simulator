# #277: mafic underplating — results

Plan, review and revisions: `plan.md` (§8 answers `review-plan.md`, §9 is the change after the
sanity run). Code: `src/tectonics/underplating.rs`, hooks in `boundaries.rs` (rift gaps),
`sheet.rs` (rifting rates of the deforming sheet) and `eclogite.rs` (foundered roots); switch
`underplating.enabled` (sources `underplating.rift`, `underplating.delamination`). Tools:
`tools/metrics277.py` (per-seed metrics, exact tests), `tools/depth.py` (felsic fraction by
relative depth). Full tables: `table-500-1000.md`, `table-0-500.md`.

Frame: an Earth-like planet, not Earth; ~110 km cells (#64); barren planet.

## Runs

16 seeds × 1000 Myr each, 6 subdivisions, `--duration 1000 --snapshot-interval 100 --cell-dump`:
- **main**: 8698799 (registered in `~/baselines/INDEX.tsv`, seeds 0–7, then 8–15);
- **up**: 12636f3, underplating on (the default of this branch).

8 seeds per arm first; the primary metric was inconclusive (−0.040, MW p = 0.083), so both arms
went to 16 seeds (plan §6). 32 seed runs in all, plus two local 100 Myr checks. The off switch
reproduces main's state hash (seed 0, at 0 and 100 Myr: d9b790536cfca0af, cb40c08c06e85136).

Per-seed means over 500–1000 Myr (log snapshots, cell dumps every 100 Myr), mean over seeds;
exact two-sided Mann–Whitney U (MW) and Wilcoxon signed-rank paired by seed; Holm over the two
primary metrics only.

## 1. The lower crust does not change (primary)

| 500–1000 Myr, 16 seeds | main | up | diff | MW p | paired p |
|---|---|---|---|---|---|
| **lower crust (lowest 38.7% of the mass) felsic** | 0.413 | 0.404 | −0.008 | 0.54 | 0.74 |
| **lower crust silica index** | 0.291 | 0.283 | −0.008 | 0.49 | 0.67 |
| lower crust restite | 0.358 | 0.356 | −0.003 | 0.72 | 0.90 |
| bottom layer felsic / silica index | 0.358 / 0.244 | 0.350 / 0.235 | −0.008 | 0.62 / 0.47 | |
| 0–500 Myr: lower crust felsic | 0.293 | 0.288 | −0.005 | 0.54 | 0.67 |

The paired difference of the lower-crust felsic fraction is −0.008, 95% interval −0.046…+0.030
(seed SD ~0.05 in each arm). The first 8 seeds gave −0.040 (p = 0.083); seeds 8–15 reversed it,
so that was seed noise. **Underplating at its physical rate does not make the lower crust
detectably more mafic**; the effect is at most ~0.04, against the 0.2 the issue hoped for.
(Main's lower crust today: 0.41 felsic, silica index 0.29; after #287 it is less felsic than in
#285's runs.)

## 2. Where the basalt goes

| 500–1000 Myr | main | up | diff | MW p |
|---|---|---|---|---|
| underplating, Gt/yr (rifts / foundered roots) | – | 5.32 (4.05 / 1.27) | | |
| heat released at the Moho, TW | – | 0.09 | | |
| eclogite foundering from continental crust, Gt/yr | 3.93 | 5.10 | +1.17 | 0.012 |
| tonalite of foundering eclogite, Gt/yr | 1.66 | 2.86 | +1.21 (+72%) | 3e−6 |
| subducted transitional crust, Gt/yr (evaluation, 600–1000 Myr) | 8.4 | 11.2 | +2.8 | 16/16 seeds |
| continental crust mass, 10¹⁰ Gt | 1.813 | 1.952 | +7.7% | 1e−6 |
| felsic fraction of continental crust | 0.581 | 0.561 | −0.021 | 0.003 |
| continental columns with bulk felsic < 0.5 | 20.0% | 29.9% | +10 pts (+57% of cells) | 2e−7 |

The plan expected the lower crust to become 0.05–0.15 more mafic (box model, plan §8.9). It did
not, because little of the basalt stays at the base of normal continental crust:
- **Foundered roots** (1.3 Gt/yr): the basalt is added where crust has just foundered, thick and
  hot columns whose base lies below the eclogite transition. Essentially all of it founders again
  (+1.17 Gt/yr continental foundering), and 40% of what founders hot rises as tonalite into the
  top layer (#270's rule for any foundering eclogite): tonalite production rises by 72%. In
  effect this source is a pump from mantle melt to felsic upper crust, not a lower-crust source.
- **Rifts** (4.1 Gt/yr): the basalt underplates thinned margins. Much of it leaves the continents
  with them: about half of the underplate ends on margins and other crust that falls below the
  continental classification and is subducted (subducted transitional crust +2.8 Gt/yr, higher in
  all 16 seeds; transitional cells 5.9% → 6.8% of the surface). What stays makes more continental
  columns that are mafic-rich (bulk felsic < 0.5: +57%), i.e. underplated margins.
- **Normal continental crust keeps its lower crust.** Split by bulk felsic (`tools/depthabs.py`,
  from the evaluation), the felsic profile within each class is unchanged: columns ≥ 0.5 felsic,
  0–25 / 25–50 / 50–61 / 61–80 / 80–100% of the mass from the top: main 0.780 / 0.727 / 0.656 /
  0.436 / 0.425, up 0.773 / 0.718 / 0.649 / 0.440 / 0.429. The small shift of the all-column
  profile (`tools/depth.py`: −0.02…−0.03 in the upper half, −0.01 at the base) is the larger
  share of mafic-rich margin columns, spread over all depths, not mafic material moved up.
- In thick crust the lower crust stays as #270 left it: foundering removes the mafic part of each
  layer below the transition and leaves the felsic part and restite. That distillation, not a
  missing supply, sets the lower crust's composition: mafic material that reaches the base of
  thick crust founders again.

**The rate.** 5.3 Gt/yr (~1.8 km³/yr) at T_p ≈ 1575 °C is plausible for a hot-mantle
Earth-like planet: Earth's continental intraplate and rift magmatism today is ~0.1–0.5 km³/yr
extrusive and intrusive (Crisp 1984; White et al. 2006) over a mantle ~225 K cooler, where rift
melting needs β ≳ 2 instead of ≳ 1.07. Rifting of the initial supercontinent over 1550 °C mantle
gives an early burst (13–15 Gt/yr over 0–50 Myr in seed 0; 5.3 Gt/yr mean over 0–500 Myr),
bounded by the total thinning (no pumping since the change of plan §9).

## 3. Side effects

| 500–1000 Myr, 16 seeds | main | up | diff | MW p | paired p |
|---|---|---|---|---|---|
| plates | 34.3 | 30.6 | −3.7 | 0.003 | 0.011 |
| subduction initiations, seeds 0–7 (cumulative at 1000 Myr) | 61 | 54 | −7 | | |
| breakups (cumulative) | 4.6 | 4.8 | +0.2 | 0.90 | |
| continental cells | 36.1% | 37.6% | +1.5 pts | 0.019 | 0.005 |
| continental thickness p50 (dumps) | 35.8 km | 36.9 km | +1.1 km | 0.047 | 0.021 |
| continental > 60 km | 0.026% | 0.044% | | 0.035 | 0.013 |
| sea level (dry offset) | 1355 m | 1425 m | +70 m | 0.002 | 0.0002 |
| **continental crust flooded** (dumps) | 51.2% | 50.9% | −0.3 pts | 0.93 | 1.0 |
| land | 17.8% | 18.5% | | 0.56 | |
| arcs, Gt/yr | 11.06 | 10.41 | −0.65 | 0.015 | |
| T_p | 1574 °C | 1577 °C | +3 K | 0.087 | 0.044 |
| T, pCO₂ | 23.3 °C, 0.90 bar | 23.4 °C, 0.92 bar | | ≥ 0.36 | |

- **Plates**: 3.7 fewer at 500–1000 Myr (−11%; MW 0.003, but one of ~45 uncorrected secondary
  metrics; lower in 12 of 16 seeds; no change over 0–500 Myr), with fewer subduction initiations
  in seeds 0–7 (54 against 61). Suggestive, not established. Breakups are unchanged (the review's
  worry that underplate delays breakup is not borne out). A likely cause, not isolated: the
  larger continental area and thicker, more buoyant rifted margins, where passive-margin
  initiation is less likely.
- **Flooding (#299)**: the continents are 1.1 km thicker at the median, but the larger
  continental volume displaces ocean water and raises the sea level by 70 m, so the flooded share
  of continental crust is unchanged (51.2% against 50.9%). Part of this comparison is a change of
  population: more thin, underplated margins now count as continental. Seed scatter of the flooded share is
  large (20–72%; seeds 0–7 alone gave +7 points, seeds 8–15 −8). The static #299 budget
  (`budget.py` from `origin/agent/issue-299`, at 500 Myr) agrees: flooded 0.600 (main) against
  0.555, median thickness of flooded / dry continental crust 32.5 / 38.5 km against 33.3 / 38.9 km;
  "+1 km of stable underplate lifts the continents ~90 m" holds per column, but the sea level
  follows.

## 4. Heat and the hot lower crust (#298)

| 500–1000 Myr | main | up | diff | MW p | paired p |
|---|---|---|---|---|---|
| Moho of continental crust (mass-weighted) | 867 °C | 906 °C | +39 K | 0.24 | 0.093 |
| … crust < 40 km | 724 °C | 753 °C | +28 K | 0.026 | 0.013 |
| … crust > 50 km | 1192 °C | 1219 °C | +27 K | 0.21 | 0.35 |
| … rifted crust (extension fabric ≥ 0.25) | 1024 °C | 1058 °C | +34 K | 0.27 | |
| bottom layer middle | 641 °C | 675 °C | +34 K | 0.039 | 0.016 |
| felsic melt up, Gt/yr | 5.5 | 6.3 | +0.8 | 0.40 | |
| 0–500 Myr: Moho of crust > 50 km | 1159 °C | 1206 °C | +47 K | 0.008 | 0.011 |

Underplating **does not fix #298; it makes it slightly worse**: it warms the lower crust somewhat (+30–40 K, significant for
thin crust and the bottom layer's middle; 0.09 TW released at the Moho). On current main the
continental Moho is 867 °C mean and 1192 °C under crust > 50 km (#298 measured 1046 °C before
#287 thinned the continents).

## 5. Conservation, determinism, runtime

- Crust mass ledger: the underplate is booked as its own term; no snapshot shows a residual.
- Off: main bit for bit (hash above); hooks get `None`. After merging main 9fe8062 (#292/#296)
  again: seed 0, 20 Myr, off equals main (bbcc155ebc5a6858). The runs predate that merge.
- Runtime: GitHub runners 1650–2140 s (main 1860–2230 s); runner batches dominate, no cost seen.

## 6. Caveats

- One composition for the underplate (basalt, the mafic end member); its own differentiation is
  not resolved, and its heat-producing elements follow the mafic heat as for all mafic crust.
- The lithosphere's thinning in rifts follows the crust's (uniform stretching); the start
  continents' thinned margins count as already melted.
- Foundered roots: only the crustal root's space is refilled; the mantle lithosphere that may go
  with it is not modelled.
- The tonalite of re-foundering underplate follows #270's rule for any foundering eclogite (40%
  above ~1000 °C); for basalt that has just crystallised this is plausible (amphibolite/eclogite
  melting), but it makes the root source a felsic-crust source in effect.
- The activity view still shows its fixed rift magma share (display only).
- Rift gaps melt at any opening rate, as instantaneous stretching (McKenzie & Bickle): an upper
  bound for slow rifts, where the mantle cools while it rises (Bown & White 1995). The log does
  not split the rift melt by hook (gaps, sheet) or by rate; re-melting by alternating stretching
  and shortening of the sheet, or of crust thinned by other means, is not excluded by a
  diagnostic (only the sheet's rifting threshold guards it).
- The heat diagnostic (0.09 TW) counts the full heat even where the Moho is capped at the magma
  temperature; the mantle does not lose the heat its melt takes into the crust (as for ridges
  and arcs).
- The rift hooks take the lithosphere's base from the crust's thinning, the foundered-roots hook
  from the thermal fraction (only the source depth, which matters only if shallower than the
  melting depth).
- Grid: rifts are a few cells wide; values are ~110 km cell means.

## 7. Decisions for Sebastian

1. **Keep it on, keep it off, or drop it.** The mechanism adds physically expected magmatism
   (rift and post-delamination melts of the hot early mantle, 5.3 Gt/yr), but it does not achieve
   #277's aim; its side effects are +8% continental mass, +72% tonalite from foundering, +2.8
   Gt/yr subducted transitional crust, slightly hotter lower crust and probably fewer plates.
   A middle way: keep only the rift source (`underplating.delamination=0`), since the root source
   is mostly a tonalite pump (not run here). The branch has it on by
   default; `underplating.enabled=0` restores main exactly.
2. **The real lever is foundering**, not supply: foundering removes only the mafic component of
   each layer below the transition, so the base of thick crust distils towards restite, and any
   mafic supply there founders again. Letting a layer founder as rock when its bulk density as
   eclogite exceeds the mantle's (~0.2-felsic granulite: ~3380 kg/m³, sinks whole; ~0.45: ~3260,
   stays) would keep lower crust at its composition. That reverses a #270 decision; a separate
   issue if wanted.
