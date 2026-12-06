# #263 independent evaluation (read-only)

Scripts: `/home/agent/tasks/issue-263/eval/eval.py` (output `eval-output.txt`), `pco2.py`,
`hist.py`. These parse the raw `log.txt` and `cells_*.csv` files of base/comp/final/altx
(8 seeds each) directly. I did not use `tools/analyse.py`.

## Verdict

**Ready for a PR, but four things must be added first: one note fix and three clarifications.
The continental volume loss is a decision for Sebastian.**

- The code is mass-conserving: the ledger residual is 0 in every snapshot of all 32 runs.
- The cap removal is correct.
- The threshold semantics are carried over consistently.
- Every key number in results.md reproduces.

Must change before the PR:
1. **results.md §6 points to `felsic-budget.md`, which does not exist.** The two
   material-budget runs are still active (`r1206-111343-*`), and `agent-scratch/runs/base-mb`
   and `final-mb` are empty. Either wait for the runs and write the file, or remove the claim.
2. **Erosion breaks the composition budget (a new, larger form of an old artefact).** State
   it, or fix it. Details are in §2a below.
3. **Tone down the mechanism claims.** The continental felsic rise (0.63 → 0.68) is not due
   to foundering alone (erosion artefact, §2a). The "uplift after root loss" signal is not
   significant (§3).
4. **The explanation for the volume loss is incomplete.** The deficit is not confined to
   thick roots above 45–55 km (§2c). Add a diagnostic of the thickness at which continental
   crust founders, or at least say this.

## 1. Re-derived numbers

All of these agree with results.md and table.md, to the printed precision.

| item | my value (final unless noted) |
|---|---|
| cap events per run on main | 55.4 [19..107], 443 in total. Unplaced additions: 8597 |
| cap events per run, comp / final / altx | 46.1 / 42.3 / 31.1 |
| additions lost, whole run | main 0.049 Gt/yr, final 0.022, so the cap removed ≈ 0.027 Gt/yr on main |
| continental felsic fraction, mass-weighted from dumps 500–1000 | main 0.607, comp 0.679, final 0.673, altx 0.655 |
| continental felsic fraction, final over time | 0.630 → 0.681 at 1000 Myr (main 0.603) |
| eclogite foundering, 500–1000 | main 1.44 Gt/yr, final 2.79 [1.30..4.51] |
| eclogite foundering from continental crust | 2.62 Gt/yr |
| eclogite foundering, whole-run means | final 3.07 Gt/yr, of which 2.95 from continental crust |
| continental volume, km·cells, mean of dumps 500–1000 | main 5.03e5, final 4.53e5 |
| continental volume at 1000 Myr | main 5.03e5, final 4.40e5 (−16% from the start value 5.22e5) |
| continental volume difference, base vs final | Mann–Whitney U = 64, p = 0.0002 (exact). All 8 seeds lower. Paired t = −6.65. Per seed −5.6% … −18.3% (mean of 500–1000) |
| continental crust > 50 km | 0.91% → 0.38% (MWU p = 0.88) |
| continental crust > 60 km | 0.14% → 0.006% |
| crust > 75 km / > 80 km | 0 / 0 |
| thickest column | 59.6 → 55.6 km (MWU p = 0.04), maximum 74.2 / 73.9 km |
| highest land (log) | 3041 → 3493 m (MWU p = 0.16; 7 of 8 seeds higher, paired t = 1.85) |
| land p50 / p90 / p99 | 224/1648/3629 → 187/1658/3995 m (p90 p = 0.88, p99 p = 0.80) |
| sea level | +861 → +741 m (MWU p = 0.01, 8/8) |
| land | 22.0 → 20.1% (p = 0.23) |
| temperature | 21.5 → 21.9 °C |
| pCO₂ | 0.78 → 0.80 bar |
| plates | 19.1 → 19.2 |
| ledger residual lines | 0 in all runs |
| carbon closure | 1.24e8 → 1.37e8 mol |

Two small issues outside the numbers:
- **The pCO₂ value depends on which log line is read.** There are several `carbon: pCO₂`
  lines between snapshots (`world_simulator::planet` per step). Only the first line after the
  snapshot header is the snapshot value. `analyse.py` reads that one correctly; my first pass
  did not (it gave 0.72–0.76), and I fixed it.
- **Mislabelled row in table.md.** The row "felsic mass Gt" is the statistic `felsic_mass`,
  which is crust with density < 2850 (statistics.rs:488). It is not the felsic tracer.
  Relabel it or drop it.

## 2. Physics and code

**a) Erosion breaks the composition budget (should be fixed or documented).**
- `thin_from_top` (crust.rs:631) removes crust with the column's bulk composition. On the
  branch that is 0.63 felsic.
- The resulting sediment is treated as pure felsic wherever it returns to crust:
  - collision stacking: `felsic = (loser felsic mass + sediment mass)/mass` (boundaries.rs:595);
  - burial metamorphism, metasediment ≤ felsic;
  - trench accretion.
- So each tonne of continental crust that is eroded and comes back as crust turns 0.37 t of
  mafic material into felsic. In seed 0 at 1000 Myr about 2.7 Gt/yr of sediment turns into
  crust (metamorphism 0.55, accretion 0.85, stacking 1.64). That is of order 1 Gt/yr of
  felsic created.
- On main this artefact existed only for non-continental crust: the archived SUMMARY lists
  "mafic-erosion tracer artefact in the felsic budget (+0.3 Gt/yr)".
- It also contradicts the model's own assumption in `exposed_mafic()` that the felsic part
  lies on top. Erosion should strip felsic first and leave a more mafic column.
- Consequences: part of the 0.63 → 0.68 rise comes from this, and the pending felsic-budget
  runs will show a non-zero felsic + sediment drift.
- A minimal fix is to have `thin_from_top` remove felsic mass first. It changes the dynamics
  and needs a rerun. Otherwise, document it as a known artefact.

**b) Composition consistency.**
- **Thresholds.** Every threshold now goes through `continental_share()`, which keeps the old
  semantics: `resists_subduction`, `is_continental_origin_column`, `filled_basin`, trench
  `on_continental_margins`, the viewer FELSIC flag, and `exposed_mafic` for weathering and
  regolith. For intra-oceanic arcs, 1 − 0.25/0.63 = 0.60, the same as the old 1 − 0.4.
- **Leftover `felsic: 1.0` literals.** All the remaining ones are in `mod tests`. I found no
  production path that still uses `felsic` with its old meaning.
- **Heat production.** The felsic heat production 1.31 µW/m³, with h_r = 10/(35·0.63) of the
  felsic layer, reproduces the old bulk model within 5% (the unit test checks this). The
  surface heat production is unchanged.
- **Densities.** These are not derived from the composition. Intra-oceanic arcs stay at 2800
  kg/m³ with felsic 0.25, although the stated end members (2720 felsic and 2950 mafic) imply
  about 2890. This predates the branch, and altx tested the consistent variant, but the
  CONTINENTAL_FELSIC doc now states end members that the arcs contradict. Mention it.
- **Mafic thickness in `remove_mafic_from_below`.** It uses the mafic *mass* fraction as a
  thickness fraction. A fully stripped continental column therefore keeps 2800 kg/m³ instead
  of 2720, and loses about 3% too much thickness. This is minor and predates the branch.
- **Unmentioned behaviour change in volcanism.** `mafic_column_limit` (volcanism.rs:365) now
  counts the continental lower crust (0.37 × 35 ≈ 13 km). LIP room on continents drops from
  40 km to about 27 km. This is physically consistent with the new foundering. However, the
  test `continental()` uses felsic 1.0, so real continents are not covered.

**c) Cap removal.**
- The new beyond-cap placement in `apply_additions_inner` passes `f64::INFINITY` to
  `add_crust_with_carbon`, books the change, and is covered by `crust_beyond_the_cap_is_kept`.
  The ledger residual is 0 everywhere.
- `add_crust` now trims to `max(max_thickness, before)`. Adding to a column that is already
  over the cap would still silently drop the addition. It is safe today only because every
  caller first limits to room: crustal flow, metamorphism, volcanism, topology spill and the
  fitting step in apply_additions. A `debug_assert` or a comment would protect this.
- Naming: `additions_lost_events` now counts placements beyond the cap, not losses. The log
  text is right. The ledger doc of `crustal_flow` ("the cap removes crust") is stale (it
  predates the branch).
- The beyond-cap crust disappears between dumps (maximum 73.9 km). So the "no basal melting
  needed" conclusion holds for these runs.

**d) Continental volume loss.**
- The loss is real and robust: −10% over 500–1000 Myr, 8/8 seeds, p = 0.0002, comp ≈ final.
  It comes from the composition change, not from removing the cap.
- Its size matches the continental foundering flux: about 2.9 Gt/yr over the run, roughly
  2.2e9 Gt in total, against a volume deficit of 6.3e4 km·cells × 12,450 km² × 2.8 t/m³ ≈
  2.2e9 Gt.
- It is not levelling off: final −1.6% from 800 to 900 Myr, −0.4% from 900 to 1000.
- Pooled 500–1000 dumps, main → final:
  - area of continental crust: 36.7% → 35.0%;
  - mean thickness: 33.4 → 31.6 km;
  - the 35–40 km bin shrinks from 20.5% to 16.0%, and the 40–45 km bin from 11.2% to 8.3%;
  - columns under 20 km grow from 6.5% to 10.3%.
- So the deficit extends to moderately thickened crust (35–45 km) and to area, not only to
  roots above 45–55 km as results.md says.
- The two causes results.md gives are plausible: no thermal lag, and all mafic crust below
  the transition counting as eclogite. But a diagnostic is needed, for example foundered mass
  by column thickness, to show where it happens. The (felsic-biased) erosion artefact and the
  thinned-margin loss to subduction (subducted transitional crust: 3.25 → 3.59 Gt/yr) may
  contribute.
- The literature comparison "~1 km³/yr; Clift et al. 2009, *mem.*" is cited from memory.
  Verify it or drop it.

## 3. Overstatements in results.md

- **§3 "highest land and land p99 rise … uplift after root loss (Puna, Sierra Nevada)."**
  Neither is significant (p = 0.16 and p = 0.80). Present it as a possible effect, not a
  result.
- **§2 "continents become more felsic through #261's eclogite step."** Partly erosion
  artefact (§2a).
- **§3 "trimmed to ~45–55 km".** The thickness histogram shows depletion already at 35–45 km.
- **§6 "Felsic mass: see felsic-budget.md".** The file is missing.
- The rest is fairly stated: the climate and plates differences are within noise, and the
  sea level is ~120 m lower and significant.

No background processes were left running.
