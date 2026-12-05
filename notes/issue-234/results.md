# #234 results: the altered oceanic crust's carbon carried per crust sample

Model: [plan.md](plan.md), with the changes after the [plan review](review-plan.md) (§7).
Code at `cb6ecbc` (branch `agent/issue-234`, now on main after #227's merge; main adds only the
merge commit). Runs: default barren, 8 seeds × 1000 Myr, against #227's head `dc2e905` (barren
cover 3% carbonate), and `--biosphere modern --epoch 4`, 4 seeds, against #227's `39a4eeb`
(the later #227 commit only changed the barren preset). All on GitHub runners. Means of
200–1000 Myr per seed, then mean ± SD over seeds; numbers from [`analyse.py`](analyse.py).

Project goal: an Earth-like planet, not Earth; Earth values are orientation only.

## 1. Barren planet (default)

### The reservoir no longer goes negative

| altered sea floor (10¹⁸ mol) | #227 (booked) | #234 (in the samples) |
|---|---|---|
| minimum over the run, per seed 0–7 | −193, −306, +2, +1, +7, −177, −8, −134 | **321, 399, 248, 248, 249, 249, 287, 295** (the seeded start) |
| minimum, mean ± SD | −101 ± 111 (snapshots every 20 Myr) | **287 ± 50** |
| at 1000 Myr | −49 ± 164 | 622 ± 95 |

The #234 reservoir is the sum of what the samples hold: ≥ 0 by construction. In the tests no
sample went negative or non-finite; the runs do not log per-sample minima. Its minimum is the
seeded start. It then grows, but this is spin-up, not a drift:

- ~0.9 × 10¹⁸ mol/Myr up to 200 Myr. The start is under-seeded (0.051 mol/kg against
  ~0.085 later), and the uptake rises from ~6 to ~9 Tmol/yr up to ~500 Myr.
- 0.20 × 10¹⁸ mol/Myr over 200–1000 Myr (uptake 8.13 − subducted 7.87 − eroded 0.04).
- ~0.08 × 10¹⁸ mol/Myr over 500–1000 Myr, falling in some seeds when the uptake falls.

It levels off at ~540–620 × 10¹⁸ mol. Reservoir / uptake ≈ 68 Myr, about the mean age of the
sea floor, as a steady reservoir should be. Carbon stacked into upper plates stays in the
reservoir (it is in the samples). The return is carried only by what the subducted crust holds.

### Arc CO₂ and where the subducted carbon goes

| Tmol/yr, 200–1000 Myr | #227 | #234 |
|---|---|---|
| arcs, total | 6.27 ± 0.87 | **6.05 ± 0.33** |
| – mantle wedge | ~1.67 * | 1.67 ± 0.10 |
| – sediment carbonate (#200) | ~0.44 * | 0.44 ± 0.13 |
| – altered crust | ~4.2 * (0.5 × subducted kg × 100-Myr mean uptake) | **3.94 ± 0.14** (0.5 × what subducted) |
| altered crust subducted / to the mantle | — | 7.87 / 3.94 |
| subducted crust and its carbon | (not logged) | 111 ± 7 Gt/yr at **0.071 mol/kg** |
| total into the mantle (all terms) | 4.60 ± 0.70 | 4.39 ± 0.26 |
| from the mantle (ridges, wedge, plumes) | 5.95 ± 0.64 | 5.94 ± 0.23 |

\* #227 does not log the split; wedge and carbonate are taken equal to #234's (same tectonics,
same parameters), the altered part as the rest.

- The scatter of the arc CO₂ over seeds drops from ±0.87 to ±0.33 Tmol/yr. #227's phantom
  source and sink (±0.3–0.5 Tmol/yr per seed) are gone.
- **Deep mantle return**: half of the subducted altered carbon, 3.94 Tmol/yr, goes into the
  mantle (`slab_return` 0.5, Kelemen & Manning 2015; the "mantle" includes what their mass
  balance stores in the overriding plate's lithosphere). Altogether the mantle takes up
  4.4 Tmol/yr and gives 5.9: the crust's carbon (sediment carbonate, altered crust, marble)
  still grows by ~1.5 Tmol/yr, as in #227.
- The altered crust's concentration:
  - < 20 Myr 0.053, 20–60 Myr 0.088, ≥ 60 Myr 0.084 mol/kg;
  - largest sample 0.156 (the law's cap is 0.26).

  The weights put the uptake on crust younger than ~20 Myr, and the youngest bin is still
  filling. The 20–60 Myr crust holds a little more than the law's mean uptake per kg of new
  crust (8.13 Tmol/yr over 108 Gt/yr of ridge crust ≈ 0.075). Two things add to it: the uptake
  rose over the run, and less young crust stands on the grid than the ridge production assumes
  (healed gaps take the youngest neighbour's age; a grid effect, #64). The carbon is conserved
  either way. For orientation (from memory): Earth's crust holds ~0.03–0.05 mol/kg in bulk and
  0.1–0.5 in the upper lavas. The model is ~2× Earth's bulk, which is plausible at ~0.4 bar CO₂
  with a seafloor sink ~3× Earth's.

### Climate, φ, degassing

| 200–1000 Myr | #227 | #234 |
|---|---|---|
| pCO₂ (bar) | 0.410 ± 0.092 | 0.422 ± 0.071 |
| pCO₂ at 1000 Myr (bar) | 0.299 ± 0.082 | 0.350 ± 0.051 |
| temperature (°C) | 15.9 ± 1.0 | 15.6 ± 0.8 |
| φ | 1.24 ± 0.17 | 1.21 ± 0.16 (1.02–1.53) |
| sources (Tmol/yr): ridges / arcs / plumes / metamorphic | 3.26 / 6.27 / 1.01 / 0.30 | 3.24 / 6.05 / 1.04 / 0.39 |
| sinks: land / sea floor | 2.54 / 8.36 | 2.64 / 8.12 |
| exogenic carbon at 1000 Myr (10¹⁸ mol) | 97 ± 21 | 111 ± 13 |

- The ensemble climate is unchanged within the seed scatter, and the scatter is smaller.
- Early on, the arcs return less than #227's booked return:
  - 0.55–0.85 Tmol/yr less up to 200 Myr;
  - 1.4 Tmol/yr less in the first 10 Myr, partly while the 3 Myr degassing buffer fills;
  - pCO₂ at 60–150 Myr is 0.44–0.47 bar against 0.47–0.49.

  The initial sea floor holds the law's uptake at φ = 1 and at the first step's bottom water
  (−3.8 to +1.8 °C): 0.044–0.071 mol/kg, 0.051 ± 0.009 on average. That is ~1/φ of the
  calibrated uptake, and this crust subducts first.
- φ is calibrated with the steady-state return `slab_return · seafloor sink` instead of
  `slab_return · subducted kg · uptake`: −0.02, within the plausible 0.3–3 in every seed.
- Metamorphic CO₂ is 0.39 ± 0.12 against 0.30 ± 0.06 Tmol/yr, +0.09 in both new ensembles,
  from ~400 Myr on (~1% of the budget). The altered crust's carbon does not enter this source
  directly. Only its eroded part (0.04 Tmol/yr) becomes recycled carbonate: it is dissolved
  and precipitated again, CO₂-neutral. That carbonate lands on shelves, some of which are later
  buried and metamorphosed, and the changed climate shifts where the sediment goes. The cause is
  not pinned down. The new runs also have less sediment carbonate (1210 ± 334 vs 1416 ± 400
  × 10¹⁸ mol at 1000 Myr) and more marble and wedge carbonate (500 vs 413).
- #223's H₂ and #225's volcanic sulfate scale with the wedge, plume and LIP degassing
  (`arc_plume_mantle_degassing`), unchanged in formula (wedge 1.67 Tmol/yr in both).

### Closure

- The carbon books close to **≤ 2 × 10⁻¹⁴** of the reservoirs in every snapshot of every seed.
- What left the samples by no counted process (thickness cap and delamination, merges, removed
  plates, hidden samples overwritten by new sea floor) is **0.31 ± 0.09 × 10¹⁸ mol** over
  1000 Myr. That is 0.05% of the reservoir and 0.004% of the carbon subducted. It is never
  negative, so no path creates carbon, and it is booked to the mantle.
- The placement puts exactly the cycle's seafloor burial into the crust (test: ratio 1 ± 10⁻⁹).

### Runtime

1084 ± 153 s against 1186 ± 138 s on GitHub. The barren runs were split over two machine classes
(929–1256 s), so the difference cannot be resolved (modern: see §2). The
per-step placement and the snapshot line are each one pass over the samples.

## 2. Modern biosphere (regression check)

`--biosphere modern --epoch 4`, 4 seeds, final code `cb6ecbc` (local machines) against #227's
`39a4eeb` (GitHub). Modern is a regression check only; φ is clamped at 3 in both (a known
modern-only issue, not addressed here).

| 200–1000 Myr | #227 | #234 |
|---|---|---|
| pCO₂ (ppm) | 1060 ± 120 | 1250 ± 70 |
| temperature (°C) | 24.2 ± 0.2 | 24.5 ± 0.7 |
| arcs (Tmol/yr) | 7.00 ± 0.56 | 7.10 ± 0.54 (wedge 1.71, carbonate 1.88, altered crust 3.54) |
| sinks: land / sea floor | 5.45 / 6.48 | 4.98 / 7.00 |
| metamorphic | 0.50 ± 0.16 | 0.42 ± 0.11 |
| altered sea floor, minimum at the 20 Myr snapshots (10¹⁸ mol) | 61–136 (booked) | 100–165 |
| lost / closure | — / ≤ 4e-13 | 0.22 × 10¹⁸ mol / ≤ 3.5e-13 |

- The start's sea floor is seeded with only 0.0084 mol/kg (4.7 × 10¹⁹ mol). The modern preset
  starts at ~280 ppm, where the law at φ = 1 takes up little, while φ later clamps at 3. The
  seeded value is the minimum of the reservoir (≥ 0).
- With φ clamped, the sinks cannot be scaled to balance, so the CO₂ settles where they do. With
  #234 the seafloor sink is a larger share and the CO₂ ~+18% higher (+0.3 K). This is within
  what the clamp already makes uncertain.
- Runtime: the two ensembles ran on different machines (local 1190 ± 23 s against GitHub
  1310 ± 13 s), so the cost cannot be resolved. An earlier run of `8c70727` on GitHub for both
  sides gave +7% (1403 against 1310 s), the upper bound of the cost of the per-step placement and
  the snapshot pass.

## 3. Checks

- **Switch off** (`--set carbon.altered_crust_samples=0`): state hashes identical to #227's
  head `dc2e905` over 30 Myr (held CO₂) and 20 Myr with `carbon.phi=1` (active cycle).
- Unit tests:
  - placement exact, on oceanic sea floor only, more per kg on young crust;
  - initial seeding `U (1 − e^{−age/τ})`;
  - `add_crust` carries the carbon by mass, and the cap removes it in proportion;
  - over tectonic steps the tracer is conserved up to a small non-negative loss, and no sample
    goes negative;
  - the cycle's altered buffer conserves (arc return = 0.5 × released, ≤ what subducted);
  - the arc split sums to the arc source;
  - the planet's carbon books close over 8 steps (held and active);
  - switched off, no crust carries carbon.
- Local CI (fmt, clippy, test, doc, wasm32 clippy) clean with `CARGO_BUILD_WARNINGS=deny`.

## 4. Caveats

- **Initial sea floor** at the seafloor law's uptake at φ = 1 (the hold's law), ~1/φ ≈ 0.8 of
  what later crust takes up. Early arc CO₂ is ~0.4–0.8 Tmol/yr lower for ~150 Myr. The first
  step's subduction runs before the seeding (1 Myr of carbon-free slab).
- **Cap of the uptake**: `seafloor_max_carbon` = 0.26 mol/kg caps the law, not the samples. The
  model's crust holds ≤ 0.16 mol/kg. The cap is soft (`U = U_max (1 − e^{−k/U_max})`), so it
  already lowers the law's uptake by ~15% at today's values. #200's research ([issue comment](https://github.com/ISibboI/world-simulator/issues/234))
  points to Archean greenstones with ~0.6 mol/kg (Cleaverville, 3.2 Ga) to ~1.4 mol/kg in the
  altered upper crust (Marble Bar), above the cap. On the barren default (pCO₂ ~0.4 bar) the
  cap does not bind; it would at a high-CO₂ early ocean. Not changed here (decision).
- The tracer is well mixed in the crystalline column. In reality the carbonate sits in the upper
  ~0.5 km of lavas. This only matters where oceanic crust is eroded from the top (rare) or
  thinned from below by subduction erosion, which here takes carbon in proportion.
- `heal_gap` gives a healed sample its youngest neighbour's age, so it gets slightly more
  uptake (grid effect, #64).
- Eroded altered crust (0.04 Tmol/yr) is dissolved and reprecipitated as sediment carbonate
  (taking its mass from the clastic deposits like recycled carbonate). Without the carbonate
  sediment it is booked to the mantle.
- Carbon of the altered crust stacked into upper plates (collisions, terrane accretion, diffuse
  shortening; 0.19 Tmol/yr) stays in that crust as ophiolite carbonate. It degasses only if that
  crust later subducts. Its metamorphism is not modelled (cf. #233 marble).

---

**Superseded in part by #232** (2026-12): φ is 1 by default and no longer calibrated, the ramp-up
phase and the CO₂ hold are gone, the carbon cycle acts from t = 0, and the volcanic aerosol
reference is Earth's degassing. See [notes/issue-232/](../issue-232/).
