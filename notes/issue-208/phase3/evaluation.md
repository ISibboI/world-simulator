# #208 phase 3: independent evaluation

An independent check of [results.md](results.md) (draft) against the raw run outputs, plus a
review of the physics and of the code diff `2ec91d0..401037f -- src`.

- Runs: `agent-scratch/runs/{main,v1,v1-ocean1}`, 8 seeds × 1000 Myr each. All 24 exited 0, all
  ran on GitHub runners. `v1-nodecay` had no finished seeds when this was written, so it is
  **not evaluated** here.
- Scripts (my own; `analyse.py` was read only to learn the log formats):
  `~/tasks/issue-208-phase3/tmp/eval/eval.py` parses the logs and cell dumps,
  `classes.py` checks the tracer and classification in the cell dumps, `ref_loss.py` and
  `crust_heat.py` check the heat flows. Full output: `tmp/eval/out.txt`.
- **Statistics.** Per seed I take the mean of the snapshots from 200 to 1000 Myr. For each
  quantity I report the paired t-test (seed n against seed n; the generator's continents and
  plates are the same for a given seed), the exact Wilcoxon signed-rank test (n = 8, so the
  smallest possible p is 0.0078), and Welch's t on the per-seed means, which is what the draft
  uses. I call a difference significant when both the paired t-test and Wilcoxon give p < 0.05.
  Climate quantities use every step (the `planet: climate`/`carbon` lines); everything else uses
  the snapshots.

## Verdict

Every number in the draft's tables that I could re-derive from the raw outputs matches mine,
within rounding. The few text slips are listed below. The mantle step conserves energy, and the
relative classification does what it was designed to do. The carbon and sea-level budgets close.
The degassing changes are justified and work as designed: the wedge carbon per subducted area
is unchanged from main. No bug in the diff biases the headline results.

There is one physics issue of medium weight: the radiogenic heat of the thick oceanic crust is
counted on top of the bulk-silicate budget. It also raises the Moho temperature of thick mafic
crust, so it probably feeds part of the 2.4× eclogite foundering. Its attribution waits for the
`crust_heat_decay=0` ablation. The relative classification has a cost the draft does not put in
numbers: about 3% of the surface is 25–35 km thick, mafic-rich crust that is buoyant enough to be
continental by absolute buoyancy, but is judged transitional and subductable. The ocean-volume
decision is framed fairly; one more point would sharpen it (below).

## Re-derived numbers

Format: mean, with (min–max over seeds) or [min, max].

### Mantle (v1)

| Myr | 0 | 50 | 100 | 200 | 500 | 1000 |
|---|---|---|---|---|---|---|
| T_p (°C) | 1550 | 1553 | 1555 | 1558 | 1558 | 1549 [1541, 1570] |
| H_mantle (TW) | 48.0 | 46.8 | 45.7 | 43.5 | 37.8 | 30.5 |
| H_crust (TW) | 26.8 | 26.1 | 25.5 | 24.4 | 21.4 | 17.4 |
| loss oceanic / continental (TW) | 38.4 / 5.6 | 44.2 / 5.3 | 44.9 / 5.3 | 45.3 / 5.3 | 43.8 / 5.2 | 43.1 / 5.1 |
| Urey ratio of the mantle | 1.09 | 0.95 | 0.91 | 0.86 | 0.77 | 0.64 |
| surface heat flow (TW, mW/m²) | 70.8, 139 | 75.6, 148 | 75.7, 148 | 75.0, 147 | 70.3, 138 | 65.6, 129 |

- In v1-ocean1, T_p at 1000 Myr is 1537 [1517, 1557] °C. Over all snapshots of both batches
  T_p stays between 1517 and 1571 °C, well inside the failure band of 1300–1800 °C.
- **Energy balance.** I predicted each 50-Myr change of T_p from the logged flows,
  `ΔT = ∫(H_m + Q_core − Q_loss) dt / C` (trapezoid between snapshots, C = 5e27 J/K). Observed
  and predicted changes agree: means −0.072 vs −0.063 K per 50 Myr (v1) and −0.650 vs −0.633
  (v1-ocean1), correlation 0.991. The scatter (RMS 0.2 K) comes from sampling only every
  50 Myr. The explicit Euler step in `evolve_mantle` is the stated equation, and the unit test
  checks it exactly.
- **Heat loss at the reference temperature.** I divided the logged loss by
  `(T_p − 10)/(1350 − 10)`. Over 200–1000 Myr the sea floor loses 37.4 TW (v1) and 39.6 TW
  (v1-ocean1); the continents add 4.4 TW. At t = 0 the sea floor loses 33.3 TW. The plan's
  check said 31.4 TW and the draft says "~40–41 TW", which comes from analyse.py's point value
  of GDH1 at an age of at least 0.5 Myr. The step means in the code give 37–40 TW, about 17–24%
  above Earth's ~32 TW, not 25%. The conclusion stands: the plates lose more heat than in
  history.py's reference, so T_p stays near-flat at ~1550 °C instead of peaking at ~1585 °C.

### Sea floor, freeboard, land (200–1000 Myr unless stated)

| | main | v1 (1.5×) | v1-ocean1 (1.0×) |
|---|---|---|---|
| oceanic crust (km) | 7.16 | 23.06 (22.2–23.7) | 22.68 |
| extra-melt tracer on oceanic cells | 0 | 0.700 | 0.695 |
| new sea floor (Gt/yr) | 105 | 344 | 380 |
| depth of < 5 Myr floor (m) | −4112 | −3477 (Δ +635, p_t 3e-7) | −2099 (Δ +2014) |
| depth of ≥ 100 Myr floor (m) | −6530 | −6243 (Δ +287, p_t 0.07, n.s.) | −4418 (Δ +2111) |
| sea level (m, dry offset) | 830 | 1811 (Δ +981) | 842 (Δ +11, n.s.) |
| land (%) | 20.5 | 13.1 (10.1–17.2), Δ −7.4, p_t 1.5e-4, p_W 0.008 | 22.4, Δ +1.9, p_t 0.08, n.s. |
| land 50–200 Myr (%) | 14.8 | **3.2** (1.4–6.8) | 14.7 |
| freeboard (m) | −278 | −1186 | −200 |
| flooded continental crust (%) | 44 | 63 | 40 |
| mean ocean age (Myr) | 62.6 | 67.2 (n.s.) | 60.5 (n.s.) |
| oceanic / transitional / continental cells at 1000 Myr (%) | 58.3 / 4.4 / 37.4 | 59.7 / 5.1 / 35.2 | 57.1 / 5.3 / 37.6 |
| plate speed (cm/yr) | 4.04 | 4.03 (p_t 0.91) | 4.00 |
| plates | 19.8 | 19.3 (n.s.) | 21.2 (n.s.) |
| largest plate (%) | 28.4 | 32.3 (p_t 0.09, n.s.) | 26.9 |
| trench length (10³ km) | 93.9 | 88.7 (n.s.) | 97.7 (n.s.) |
| continental (%) | 34.9 | 34.6 (n.s.) | 34.8 (n.s.) |
| felsic mass (10⁹ Gt) | 16.88 | 16.86 (n.s.) | **16.21** (Δ −0.67, p_t 3e-4) |
| eclogite foundering (Gt/yr) | 1.28 | **3.01** (p_t 0.001) | 3.04 (p_t 4e-4) |
| arcs (Gt/yr) | 7.44 | 7.05 (n.s.) | 7.94 (p_t 0.06) |

All of these match the draft. Some checks behind the table:

- My depths and land fractions come straight from the cell dumps. They match the new log line
  and the snapshot line to within about 10 m and 0.3 points of land.
- With the same water (v1-ocean1) the sea floor stands 2.01 km (young) and 2.11 km (old) higher
  relative to sea level. The plan estimated 2.06 km. In v1 the difference from main is smaller
  than the 981 m sea-level rise suggests, because the water's own load deepens it by ~1.45×
  (1378 m between v1 and v1-ocean1 for 969 m of dry offset).
- No seed breaks a failure criterion. Crust of continental origin never drops below 23% of the
  surface. Trenches stay at least 46 000 km long after t = 0. There is no snowball and no
  runaway: the warmest step is 35.9 °C, at the start.

### Climate and carbon (200–1000 Myr)

| | main | v1 | v1-ocean1 |
|---|---|---|---|
| T (steps, °C) | 20.76 | 25.72 (Δ +4.96, p_t 3e-6) | 22.86 (Δ +2.10, p_t 3e-5) |
| coldest step (°C) | 19.30 | 23.71 | 21.09 |
| pCO₂ (steps, bar) | 0.790 | 1.495 | 1.195 |
| sources: ridges / arcs / total (Tmol/yr) | 3.14 / 6.45 / 11.0 | 5.82 / 8.82 / 16.1 | 6.43 / 9.54 / 17.4 |
| arcs: wedge / altered-crust return | 1.64 / 4.83 | 1.56 / 7.25 | 1.75 / 7.40 |
| sinks: land / sea floor | 2.15 / 9.11 | 2.09 / 14.18 | 3.28 / 14.37 |
| carbon closure (max relative) | 9.2e-14 | 1.2e-13 | 1.4e-13 |
| sea-level budget "unexplained" | 0.0000 m in all 160 snapshots of each batch | | |

- **The wedge correction works.** In v1 the wedge carbon is 1.56 against main's 1.64 Tmol/yr
  (p_t 0.35), even though 3.3× more crust mass is subducted. The arcs' increase is all
  altered-crust return (+2.4 Tmol/yr), which is the larger seafloor sink coming back.
- **Ridge CO₂ per area** is ×1.85 per unit of new-floor area. The new floor's area barely changes:
  its mass rises 3.27× while its areal mass rises ~3.3×. The code's ratio is slightly above the
  stated ×1.87, because the thickness-based dilution in `ridge_carbon_per_melt` is applied to a
  *mass* driver. The ridge crust's 2.5% higher density (2972 vs 2900 kg/m³) therefore passes
  through, giving ×1.92 per area at 200 K. That sits just above the "×1.1–1.9" range in the draft
  (minor).
- Runtime on the GitHub runners: v1 1122 s and v1-ocean1 1398 s, against main's 1265 s. That is
  within the runners' spread: v1 −143 s (n.s.); v1-ocean1 +133 s (p_t 0.02), which reflects the
  runners more than the code.

## Physics review

**The mantle step.** `C dT/dt = H_m + Q_core − Q_loss` is implemented as planned and conserves
energy (checked above). Scaling the GDH1 loss linearly with ΔT is a reasonable β = 0 choice,
and the draft explains it. Two simplifications should be stated:

- `Q_core` is a constant 10 TW. A hotter mantle would draw less heat from the core, so early
  warming is slightly overestimated (minor).
- Heat lost between two steps by sea floor that is subducted within the step is not counted
  (negligible: such floor is old and loses little heat).

**Radiogenic heat budget (medium).** The plan splits the bulk silicate Earth (BSE) into a mantle
part (13 TW today) and a continental crust part (7 TW today). But `cell_heat_flow` and the
eclogite step also give **oceanic** (mafic) crust the eclogite step's `mafic_heat_production`
(0.2 µW/m³) × the decay factor. With 23 km crust (`crust_heat.py`, seed 0):

| | main, t = 0 | v1, t = 0 | v1, 1000 Myr |
|---|---|---|---|
| heat of oceanic-class crust (TW) | 0.43 | **5.2** | 3.2 |
| all crust (TW) | 6.3 | 26.9 | 17.7 |

1. Oceanic crust is made from the mantle, so its heat producers should come out of the
   mantle's share. Instead they are added on top: at t = 0 the planet produces
   48 + 26.9 ≈ 75 TW, against the BSE's 3.70 × 19.5 = 72 TW. The surface heat flow is too high
   by ~7%. That matters for #265, which will use `heat_flow()`. The mantle balance itself is
   not affected.
2. 0.2 µW/m³ is ~5× MORB's heat production (U ≈ 0.07 ppm, Th ≈ 0.2 ppm, K ≈ 0.07% give
   ~0.04 µW/m³). That was harmless at 7 km and ×1. At ×3.7 the eclogite step's Moho term
   `A h²/2k` adds +78 K for 23 km of crust (main +21 K) and **+300 K for 45 km** (main +81 K).
   Thick mafic columns (plateaus, arc roots on hot crust) are exactly the ones that founder. So
   this probably explains part of the 2.4× foundering that the draft puts down to the hotter
   mantle and the crust's decay factor.

The pending `thermal.crust_heat_decay=0` ablation separates the decay factor from the mantle
temperature, but not the oceanic part from the continental part. Suggested follow-up, not
blocking: give crust made at ridges a MORB-like heat production, or take its heat out of
`H_m`; at least state the double count in the results.

**Continental heat flow 145 mW/m² at t = 0** (verified from the dumps: 145.0 at t = 0 and
111.1 at 1000 Myr, seed 0). This follows from today's crust at ×3.7. The draft already lists it
as a caveat (§11 composition).

**Relative classification.** It behaves as designed:

- Oceanic cells carry a tracer of 0.700 ± 0.01 throughout. Transitional cells that carry it
  (4.3% of the surface) have a reference-equivalent thickness of at least 12 km in 97% of cases.
  So normal hot crust is never misclassified as transitional. The oceanic, transitional and
  continental shares match main (n.s.).
- Without the scheme, 89–93% of the oceanic cells would resist subduction by the absolute
  2000 m threshold. This confirms the plan's argument for the scheme.

Two side effects the draft does not put in numbers (`classes.py`):

- **About 3% of the surface (2.8–3.1% at 500–1000 Myr; main 0.2–0.7%) is crust whose actual
  dry buoyancy is at least 3000 m (continental) but which is judged non-continental.** These are
  transitional cells with a median thickness of 30–31 km and a felsic fraction of ~0.2: arcs and
  stacked crust on hot crust. Their reference equivalent (~14 km) also falls below the 2000 m
  resistance threshold, so they subduct. Physically, 30 km of crust standing ~3 km high
  (Ontong Java-like) would resist. This is the "hides the buoyant Archean crust" caveat, now
  with a number. The caveat could say so.
- The tracer spreads into continental crust: 23% of the surface by 1000 Myr is continental
  crust that carries it (above 0.3), but the extra melt is only 3.9–4.9% of the continental
  crust's mass (median 0.3–0.9 km, p90 ~5 km). Removing it lowers the buoyancy these columns
  are judged by a little, which is correct for crust made of hot melts. The continental area is
  unchanged (n.s.), so there is no visible effect.

**Degassing.** A ridge flux that follows the height of the melting column (`T_p − T_sol`) is a
defensible, stated upper bound. The wedge carbon per subducted area (extra melt taken off per
sample) is right in principle and verified in the outputs. Plume degassing and the slab's own
carbon are unchanged, as they should be.

**Ocean-volume decision.** The framing is fair, and the default (1.5×) is left to Sebastian.
Additions:

- The near-exact match of "hot + 1.0×" and "cold + 1.5×" (land 22.4 vs 20.5%, n.s.) is no
  coincidence of tuning. The hot ridge crust displaces ~0.65 × 10¹⁸ m³, and the extra half ocean
  is 0.67 × 10¹⁸ m³. Under the plan's own logic, 1.5× counts the freeboard twice.
- The unmodelled freeboard effects (±~1 km of sea floor height, from the review) correspond to
  ±~0.3 × 10¹⁸ m³ over 3.1 × 10¹⁴ m² of ocean, ±0.23× today's ocean. The choice between 1.0×
  and 1.5× is about twice that uncertainty, so it remains a real decision. A value of 1.25×
  lies inside the uncertainty of either end.
- With 1.5×, the first 200 Myr fall below the guardrail threshold (5% land): 2.6% (1.1–5.4%)
  over 0–200 Myr and 3.2% over 50–200 Myr. The guardrail only covers 200–1000 Myr, which all
  seeds pass (at least 10.1%). The draft's "almost all flooded … (1.6–5%)" says this, but it
  could say plainly that the first 200 Myr are a water world by the guardrail's own threshold.

## Code review: bugs and bias

No bug found that biases the results. What I checked:

- **Tracer mixing.** `FloorMix` now accumulates mafic mass over every contribution: crustal
  flow, collision and shortening additions, `heal_gap`, `stretch_rift_marking`, the sheet's
  `Mixture` and `topology::add_crystalline`. Arc, accretion and plume additions carry 0 and
  dilute. In `add_crust`, the internal dilution is overwritten by `floor.apply` wherever a
  mixture is set, so nothing is counted twice. Removal (`thin_from_top`, `thin_from_below`,
  `remove_mafic_from_below`) keeps the fraction. A column that becomes all felsic resets it to 0.
  `basement()` leaves the mafic mass unchanged, because metasediment is counted as felsic.
- **Places where hot crust could be misclassified.** `is_oceanic_column`, `crust_resists_subduction`,
  the felsic branch of `resists_subduction`, `is_continental`, `thermal_weight` and the
  subduction-erosion floor use the reference equivalent or the tracer. The elevation
  (`dry_elevation`) correctly uses the actual column. Slab pull in `dynamics.rs` depends only on
  age (unchanged; caveat S5). The new-crust area for escape and serpentinisation is area-based
  and unaffected.
- **Double counting in the carbon cycle.** `excess_melt_subducted` is booked in the same branch,
  for the same samples, as `SubductedOceanic` and `SubductedTransitional`, so the wedge driver
  is consistent. `ridge_carbon_extra` uses the ledger's `new_sea_floor` difference at the
  step's T_p, the same driver as the ridge source. One small inconsistency: ×1.92 vs ×1.87, see
  above.
- **Heat-flow window.** Cells born within the step contribute `E(age)/dt`, which is exact, and
  the start uses a 1 Myr window. This is fine.
- Not verifiable from these outputs: the plumbing hash check (1350 °C, `evolve=0`,
  `crust_heat_decay=0` reproducing main). The code paths at an excess of 0 do return the inputs
  unchanged (`excess == 0` guards in `ridge_crust_density`, `ridge_excess_melt`,
  `reference_equivalent`, `relative_buoyancy` and `ridge_carbon_per_melt`).

## Issues by severity

**Medium**

1. The oceanic crust's radiogenic heat (0.2 µW/m³, ~5× MORB, × 3.7 × 23 km ≈ 5.2 TW at t = 0)
   is added on top of the BSE split. It inflates the surface heat flow by ~7%, which #265 will
   consume, and adds up to ~300 K to the Moho of thick mafic columns in the eclogite step, a
   likely contributor to the 2.4× foundering. Fix or state it. The ablation alone will not
   separate the oceanic part.
2. The relative classification judges ~3% of the surface (30 km arc and stacked piles on hot
   crust, felsic ~0.2) as transitional and subductable, although their actual buoyancy is at
   least 3000 m. As designed, but the number belongs in the caveat.

**Minor (text and numbers in the draft)**

3. "Surface heat flow … 64–70 TW later": it is ~75 TW (148 mW/m²) over 50–300 Myr and 65–70 TW
   after 500 Myr. "Crust's radiogenic heat is 20–27 TW": it is 17–27 TW (17.4 at 1000 Myr).
4. "~40–41 TW at the reference temperature" for the sea floor: from the logged flows it is
   37–40 TW (33.3 at t = 0; the plan said 31.4). "~25% more than Earth's" should be ~17–24%.
   "The larger ocean area (60% vs Earth's ~60% …)" contradicts itself.
5. Ridge CO₂ per area is ×1.92 in the code (dilution by thickness on a mass driver), not ×1.87,
   just above the stated range of ×1.1–1.9.
6. The draft names "paired per-seed differences" but quotes Welch's t only. The conclusions do
   not change with the paired t or Wilcoxon (same significant and non-significant set).
7. The guardrail: the first 200 Myr with 1.5× are below 5% land (2.6% mean); say so plainly.
8. `Q_core` is constant (no coupling to T_p); state it with the other simplifications.

**Not evaluated:** the `v1-nodecay` ablation (no finished seeds at the time of writing).
