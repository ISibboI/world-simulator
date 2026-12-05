# #208 phase 1 (Korenaga: 40% crust at every epoch, 1.5× ocean at epoch 0): independent evaluation

Checked [results.md](results.md) against the logs (`runs2/barren` 8 seeds, `runs2/modern` 4 seeds,
baseline #238 `issue-232/runs/barren`), `analysis2-barren.txt` and the diff `origin/main..HEAD`
(src, README). Judged as an Earth-like planet at 4.0 Ga, not Earth; ~110 km grid artefacts accepted.
The review-v1 of the Dhuime version is in [review-results-v1-dhuime.md](review-results-v1-dhuime.md).

## What holds

- **Numbers.** Every number in the barren tables matches `analysis2-barren.txt`: continental %,
  land %, flooded share, freeboard, felsic mass, plates and speed, T, frozen %, pCO₂ (0–100 and
  200–1000 Myr, at 1000 Myr), sources/sinks, exogenic/sediment carbonate, closure, runtimes.
  Coldest step per seed 14.66–16.56 °C and max step ice 4.4% match.
- **Conservation.** Carbon closure ≤ 2.6e-14 of the reservoirs (barren), ≤ 3.5e-13 (modern). The
  sea-level budget's "unexplained" term is 0.0000 m in every snapshot of all 8 barren seeds.
- **Modern regression.** All 51 state hashes per seed identical to the previous modern runs for
  all 4 seeds (`--epoch 4` gives factor 1, `apply_start` returns early; tests cover it).
- **Code.** Small and as described: `ocean_volume_factor` = 1.5 → 1 linearly to epoch 4, applied
  only with `Start::Epoch`; continental fraction 0.4 untouched; `--present-day-start` and the
  overrides are tested. The preset log line now prints continental fraction, ocean volume
  (2.0025e18 m³ = 1.5 × 1.335e18) and cover carbonate.
- **The 1.3 K warming is a darker planet, not CO₂.** Planetary albedo from the logs, mean over
  200–1000 Myr snapshots: new 0.304–0.315 (mean 0.310) vs #238 0.308–0.325 (mean 0.318), Δ ≈ −0.008,
  ≈ 2 W/m² more absorbed at S/4 ≈ 252 W/m²; the CO₂ forcing differs by only +0.2 W/m² (62.5 vs
  62.3). That accounts for the +1.3 K with a plausible sensitivity. Land over 200–1000 Myr
  averages ~22% vs ~29%. Per seed the warmer runs are the ones with less land (e.g. seed 2:
  17.9% land, albedo 0.304, 19.6 °C; seed 7: 24.7%, 0.315, 18.2 °C). Refinement: the marine cloud
  albedo is also slightly lower (0.462 vs 0.470), so part of the darkening is in the clouds, not
  only the surface. "Less land, darker" is the right summary.
- **No cold start.** The t = 0 albedo is 0.282 in every seed (#238: 0.324–0.354): the dark water
  world explains the 19 °C start and the missing early cold excursion.

## Wrong or overstated (with corrections)

1. **Stale range in the code docstring.** `Epoch::ocean_volume_factor` (src/presets.rs) says the
   tectonics "raises 9–17% land within 20 Myr"; the runs give **9.4–24.4%** (mean 16.1). results.md
   has it right (9–24); fix the docstring.
2. **"Largely submerged ... as argued for the Archean (Flament et al., 2008)" overstates the match.**
   Over 20–500 Myr about half of the continental crust is flooded (44–61%, #238: 23–30%) and
   16–21% of the surface is land, rising to 26% (#238: 30%) by 1000 Myr. Flament et al. argue for
   only ~2–3% emerged land in the Archean. The direction agrees, the amount does not: the model's
   planet is "about half submerged", with 55–70% of today's land fraction. Suggested wording:
   "about half of the continental crust under water (16–21% land) for ~500 Myr, the direction
   argued for the Archean (Flament et al., 2008), though they estimate far less emerged land".
3. **"0% land for the first step ... lasts less than 20 Myr".** The data show 0.0% (0–0.1%) at
   t = 0 and 9–24% at the 20 Myr snapshot; nothing in between is logged for land. So "the first
   step" is not shown: it may last one step or several Myr. (The per-step T falls from 19.0 to
   17.3 °C and ice rises to 1.4% within 1 Myr, which hints that land appears at once, but that is
   indirect.) Say "0% land at t = 0; 9–24% by 20 Myr", or check the land fraction of the first
   steps with a quick local run before claiming "first step". The presentation as a start
   artefact of the generator (not a physical state) is otherwise fair and flagged in the caveats.
4. **The felsic +5% at t = 0** is left unexplained ("likely the initial sediment cover").
   Acceptable as stated ("not analysed"), but it is a 5% change in the felsic inventory at the same
   40% crust; it should not be read as the "felsic grows slightly (+1%)" result being a physical
   effect of less erosion until the offset is understood. The +1% over 1000 Myr is relative to
   the higher start and is smaller than the start offset.

## Missing / worth noting

- **The logged "ocean volume" is not the water inventory.** At t = 0 it reads 1.837e9 km³ (new)
  vs 1.27e9 (#238), a ratio of 1.44, not 1.5; and it grows 2–7% over 1000 Myr in the new runs
  (to 1.87–1.95e9) while it shrinks 1–4% in #238. The parameter is exactly 1.5× and the
  sea-level budget closes, so this is a pre-existing diagnostic (summed geometric water depth,
  including how the shelf fill and sediments are counted), not a leak. But don't quote the
  logged volume as "1.5×"; one sentence in results.md would avoid confusion.
- **Long-term land is controlled by the tectonics more than by the ocean.** With 1.5× the water,
  land is only 4 points lower at 1000 Myr (26 vs 30%): the model's thickening/freeboard regulation
  largely compensates. That is useful for phase 3 (hotter mantle) and could be stated.
- **Seed spread at 1000 Myr is large** (land 13.6–30.5%, freeboard −1160 to +1360 m), so the
  means at the end are less certain than at 200–500 Myr.

## Is the 1.5× ocean with 40% continents defensible at 4.0 Ga?

Yes, for an Earth-like planet. A full early crust plus a larger early ocean is the consistent
Korenaga et al. (2017) pairing (net regassing since); 1.5× lies inside the 1–3× range discussed
(Dong et al., 2021; Kurokawa et al., 2018). The result (about half the continental crust flooded,
~20% land, no glaciation at ~0.5 bar CO₂) is physically plausible. Two caveats belong in the
narrative (both already in results.md): without phase 3's hotter mantle (shallower ridges flood
more; more buoyant lithosphere floods less) the land fraction is not a prediction, and the
t = 0 water world is a generator artefact (its relief is built for today's ocean), not a state
the planet passes through. The ocean stays 1.5× for the whole run (no regassing until #235).

## Check of the bare epoch-0 start

Independent check (2026-12-05) of "Epoch 0 without sediment" in results.md against `c34f3dd`,
runs4/{barren,modern}, runs3/barren, #238's runs and analysis4-*.txt.

**Holds.**
- Code: `Epoch::apply_start` turns `initial_sediment.enabled` off only for `gyr == 0.0` (and
  never for `--present-day-start`, which returns early); the CLI flag can now only turn the cover
  off. Tests cover epoch 0 / 0.5 / 4 / present-day / epoch 4 + flag.
- Modern bit-identity: all 306 snapshots of each of the 4 modern seeds are byte-identical to
  #238's modern runs (issue-232/runs/modern). The logs differ only by extra diagnostic lines
  (breakup by stress) and three more parameters printed in the presets line, not in physics.
- Barren table: every land %, flooded %, felsic, sediment stock and sediment-part value matches
  analysis4-barren / analysis4-vs3; t = 0 highest point −146 m (seed 0) confirmed; the ~0.6 km
  (−936 vs −301 m freeboard) offset against the cover start holds; felsic −2% vs #238 −11% holds.
- Climate table: T, pCO₂, sinks, sources, reservoirs at 1000 Myr, coldest step (15.5–16.6),
  frozen 0.9% (max 8.8%, seed 6 at 961 Myr) and closure 2.7e-14 all match. No snowball in 8/8.
- Carbon: cover carbonate ≈ 3.3e20 mol is consistent with the logs (seed 0 at 20 Myr: sediment
  carbonate 338.8 with the cover vs 13.0 bare). Ratios 3.3/1.9 = 1.7×, 3.3/3.6 = 0.9×, 8.8 → 5.5
  (−37%) are arithmetically right. "22e18 mol at 20 Myr" is the 8-seed mean (11.9–43.3).
  The t = 0 values 1.9e20 / 3.6e20 are not in the run logs (first reservoir line at 20 Myr:
  exogenic 181–208, altered 313–406e18 bare); they are plausible but rest on the separate
  seed-0 1-Myr measurement, as is the "4.9% land at 1 Myr" (not in runs4; seed 0 has 5.0% at
  20 Myr, which is below the 9.5% mean).

**Wrong / to correct.**
1. "half to three quarters of the continental crust flooded" over 100–800 Myr: the means are
   42–63% (63, 55, 48, 42, 47, 44, 44). Say "about 40–60% (half on average)".
2. The land column has "–" for the cover start at 200 Myr, but analysis4-vs3 has it: 18.2%.
3. "the model rebuilds sediment carbonate" undersells that the dropped carbon is not made up:
   at 1000 Myr sediment carbonate is 1250 vs 1560e18 in the cover start (−310, about the 330
   dropped); summed exogenic + altered + sediment + crust the bare run still has ~2.1e20 mol
   (≈ 2/3 of the dropped cover) less. Add: the deficit persists for at least 1 Gyr; it does not
   affect pCO₂/T (0.524 vs 0.529 bar).
4. "within the seed spread of the cover start" is true for the means (18.3 ± 0.8 vs 19.0 ± 0.6 °C),
   but 7 of 8 seeds are cooler (ΔT 200–1000 Myr −0.05 to −1.38 K, mean −0.7 K) and frozen area
   doubles (0.4 → 0.9%). Worth one clause; vs #238 the bare start is +1.2 K warmer.
5. Minor: sea level range ~740–860 m (857 at 600 Myr), not –850.

**Presentation.** Fair overall: the water-world start, the decision about the dropped carbon and
the comparison with both #238 and the cover start are clearly shown. With corrections 1, 3 and 4
it does not overstate the recovery or the climate equivalence.

## Check of the cover's carbon as start CO₂

Independent check (2026-12-05) of "The cover's carbon as start CO₂" in `results.md` against
`git show 37d092b`, the run logs in `~/tasks/issue-208/runs5/barren`, `runs4/barren`,
`~/tasks/issue-232/runs/barren` and `analysis5-barren.txt` / `analysis5-vs4.txt`.

**Holds**
- Cover carbonate 3.164–3.469 × 10²⁰ mol, start pCO₂ 1.658–1.768 bar, forcing +75.9 to +76.7
  W/m² (start log lines of the 8 seeds).
- Drawdown 1.70 / 1.54 / 1.37 / 1.10 / 0.90 / 0.71 bar and T 24.9 / 23.6 / 22.0 / 20.3 / 19.1 °C;
  0.633 vs 0.612 bar over 300–400 Myr; the excess over the bare start falls with τ ≈ 60–85 Myr
  (computed from 1→50/100/200 Myr), so "~70–80 Myr" is fair.
- Long-term table: pCO₂, T, frozen %, land and sea-floor sinks, land %, sediment carbonate,
  exogenic/altered, closure (new 1.4–3.9 × 10⁻¹⁴, max 3.9e-14) all match the analysis files.
  "0.7 K warmer" = 19.0 − 18.3. Coldest steps of the new run 16.34–18.59 °C match; those of #238
  and the bare start are not in the analysis files (only snapshot minima, 11.3–14.2 and
  15.6–16.9 °C, which agree with the step minima being a bit lower), so not checked.
- Seeded altered crust: 9.09 × 10²⁰ mol (mean of 8.15–9.74) vs 3.65 × 10²⁰ in the bare start;
  ledger "initial" equals the seeded value, so the books start from the seeded state, as stated.
- Code: `add_start_carbon` solves `exogenic_carbon(r) = old + added` and sets ratio, pressure,
  forcing, carbon, atmosphere and `budget.initial` consistently with `CarbonCycle::new`;
  `temperature.greenhouse_forcing` (CO₂ + reduced gases when present) is set before
  `TemperatureModel::new`, and `fixed_co2_forcing` follows. Measure-and-restore: the generator
  only writes the plates' crust (cloned and restored wholesale) and `sea_level` (restored);
  it is deterministic in `seed`, so no RNG drift; the test checks crust thickness, sediment and
  sea level bit for bit. Epoch-0-only via the preset.

**Wrong / imprecise (corrections)**
1. "~2/3 of it in the air (the ocean's DIC grows only with the cube root of the CO₂)": the air
   holds ~3.0 × 10²⁰ of ~5.2 × 10²⁰ mol, i.e. **~60 %**. The ocean term in `exogenic_carbon` is
   `ocean_dic·r^⅓ + co2_solubility·p`: at 1.7 bar the linear dissolved-CO₂ part (0.068 mol/kg)
   is already about twice the DIC part (0.036 mol/kg), so the ocean's carbon grows much faster
   than r^⅓. Same nuance for "DIC ∝ r^⅓" in the decision paragraph (the partition has a
   cube-root and a linear term).
2. "uptake 0.166 instead of 0.060 mol/kg": these are single seeds (seed 0 of the new run, seed 0
   of #238). 8-seed means: **0.162 vs 0.065 mol/kg** (bare start runs4), 2.5× — consistent with
   the 9.1 vs 3.6 × 10²⁰ mol quoted next to it.
3. #238's start altered crust is 2.88 × 10²⁰ mol (mean of the seeding lines), not 3.0, so #238's
   surface carbon is ~8.1 rather than 8.2 × 10²⁰; the extra from the seeding rule is ~6.2 × 10²⁰
   vs #238, ~5.5 × 10²⁰ vs the bare start (runs4). Conclusion unchanged.
4. Long-term table, continental sediment at 1000 Myr for #238: the analysis gives **5.6**
   (5.62 × 10⁸ Gt), not ~5.9.
5. Nits: t = 0 snapshot global mean is 25.6 °C (25.4–25.8), text says 25.5; "the sinks run ahead
   of the sources early (14.1 vs 18.2 Tmol/yr)" lists sources first — write "sinks 18.2 vs
   sources 14.1". "mostly the sea floor" was not checked against a split at 20 Myr.

Verdict: the numbers, the conservation claim and the code hold; the side-effect claim holds in
substance (seeding at the start's CO₂ adds ~6 × 10²⁰ mol to the crust). Fix items 1–4 in the text.

## Check of the unaltered start

Independent check (2026-12-05) of results.md § "Unaltered start sea floor (option 3)": code `1bff392`,
runs `~/tasks/issue-208/runs6/barren` (8 seeds), runs5 and #238 (`~/tasks/issue-232/runs/barren`),
`analysis6-barren.txt`, `analysis6-vs5.txt`, and the start lines of every log.

**Code: consistent.**
- `reference_seafloor_uptake()` is called in `Planet::new` before `add_start_carbon`, so it uses
  the forcing's CO₂ ratio (0.54 bar), not the raised one; the reference deep temperature (2 °C)
  makes the Arrhenius factor 1. Logged uptake 0.0727 mol/kg in all 8 seeds.
- No seeding when unaltered: `altered_initialized` starts `true`, so `alter_sea_floor` skips
  `initialize_altered_carbon`; none of the 8 new logs has the "holds the carbon of its
  alteration" line. `altered_carbon_for` shares the loop with the placing path and touches neither
  the samples nor `altered.initial` (unit test asserts equality and a zero inventory).
- Ledger: `altered.initial` stays 0; the carbon goes through `add_start_carbon` into the exogenic
  initial with the cover's. Epoch 0 only (`apply_start`, is_rain_out); `--present-day-start` and
  epoch ≥ 0.5 keep `false` (tested). Bit-identity at epoch 4 not re-checked (no runs allowed).

**Numbers: confirmed** against the logs and analyses: pCO₂ 3.138–3.250 bar, forcing +83.79 to
+84.24 W/m²; cover 3.16–3.47 × 10²⁰ (mean 3.30), sea floor 4.045 × 10²⁰ (identical in all seeds),
total ≈ 9.25 × 10²⁰; drawdown 3.17/3.0/2.68/2.10/1.22/0.77/0.66 bar; e-folding of the excess over
0.6 bar ≈ 35–37 Myr (from 0, 20 and 50 Myr); sinks 23.1 vs sources 9.6 at 20 Myr; the long-term
table (pCO₂ 1.47/0.551, T 22.3/18.6, coldest step 15.8–18.1, sinks 1.94/9.05, reservoirs
151/691/1180, runs5 column) matches. Closure max 3.7e-14 (seed 3), 1.2–3.7e-14 over seeds:
the books close.

**14% total-carbon claim: the number holds, its explanation does not.** 9.25/8.1 = 1.14. But
#238's first-step uptake was **0.051 mol/kg** (8-seed mean of 0.0599, 0.0701, 0.0442, 0.0441,
0.0441, 0.0442, 0.0511, 0.0532; altered carbon mean 2.88 × 10²⁰), not 0.065. The sea-floor
carbon per unit uptake is the same in both (~56 × 10²⁰ mol per mol/kg; 55.6 new), so the whole
+1.1 × 10²⁰ comes from the uptake: 0.073 vs 0.051 (+42%), i.e. #238's first-step bottom water was
warmer than the 2 °C reference (in four seeds by enough to give 0.044). Fix the sentence to "0.073
vs 0.051 mol/kg"; the remark that the reference bottom water overestimates relative to the
model's actual first step is then the honest caveat (the estimate exceeds every #238 seed, the
largest by 3%).

**Minor.**
- Start global mean: snapshot 29.3 °C (29.2–29.4); the text's 29.2 is fine if from the step log,
  otherwise 29.3.
- "altered min 253–364 × 10¹⁸" in the analysis's closure block is the minimum after the start
  (the altered reservoir is 0 at t = 0); does not contradict "altered crust 0".
