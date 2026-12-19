# #208: what is still missing (gap analysis, 2026-12-19)

Issue: <https://github.com/ISibboI/world-simulator/issues/208>. Code read at main `f457382`
(after #300/#301). No model code was changed for this note. The plan for the missing pieces is
[remaining-plan.md](remaining-plan.md); its review is
[review-remaining-plan.md](review-remaining-plan.md).

Project goal: an Earth-like planet, not Earth. Values are judged by physical plausibility, not by
Earth's present-day numbers. Effects of the ~110 km cells are accepted (#64) and named where they
matter. Barren planet; every run starts at epoch 0 (4.0 Ga, #245).

## Answer

**#208's four quantities are all set at the start and all change during a run.** Three things
are still open that no other issue covers:

1. **Only one seed has reached the present day**, and it looks plausible there: the 5000 Myr
   run on main (seed 0, finished after the first version of this note) has a mantle of 1333 °C
   at 4000 Myr, cooling by ~90 K/Gyr, 6.6 km ridge crust, a steady to slightly growing felsic
   crust, land rising from 13 to 34% and a 24.0 h day. Every other evaluation ends at 1000 Myr.
   The other seven seeds are stage 0 of the plan (no code).
2. **The sea floor's elevation does not follow the mantle temperature**, although the forces on
   the plates do. The slab column, the subduction decision and ridge push already count the
   buoyant residue of the hot mantle's extra melt and the larger thermal contraction; the
   isostasy that sets the bathymetry, the sea level and the flooding counts neither (piece A).
   Phase 3 listed this as "not modelled, of order ±1 km of freeboard".
3. **The ridge's melt law is a provisional straight line** (`RIDGE_MELT_PER_KELVIN`, "a
   provisional slope for #208 phase 3"). It makes ridge crust vanish at 1262.5 °C. The long run
   reached that at ~4900 Myr: new ridge crust 0.00 km, ridge CO₂ 0, and the run **aborted at
   4934 Myr** (lakes and temperature blew up, then the deformation runaway check). Whether the
   zero crust caused the blow-up is not shown, but it is the state the run was in (piece B).

A fourth item is deliberate so far and I recommend leaving it: the core's heat flow (10 TW) and
the plumes' birth rate and size do not change with time (piece C, optional).

Everything else that #208 named is done, or belongs to #235, #274, #268, #298, #299 or #304.

## The four quantities against the code

| quantity | at the start | over time | where | status |
|---|---|---|---|---|
| Sun | 1008 W/m² at epoch 0 | brightens with simulated time (Gough 1981) | `src/sun.rs` | done (#149/#150) |
| continental crust | 40% of the surface at every start (Korenaga's near-steady volume; decided on #239) | emergent: arcs, accretion, collisions, erosion, sediment subduction, subduction erosion, foundering, underplating | `src/tectonics/` | done as emergent state; composition is #268, keels #274, foundering #304, hot lower crust #298 |
| day length | 13.2 h | piecewise linear through geological constraints to 24.0 h at 4000 Myr, then +2.85 h/Gyr | `src/rotation.rs:62–90` | done as a time-dependent input (#255) |
| radiogenic heat | ×3.70 (mantle), ×3.54 with 0.465 enrichment (felsic crust) | each isotope decays with its half-life; felsic enrichment rises 2.8–2.0 Ga; elements travel with crust layers and sediment | `src/tectonics/thermal.rs:84–265` | done (#269, #270, #281, #282, #290) |
| mantle temperature | 1550 °C | `C dT/dt = H_mantle + Q_core − Q_loss`, the loss from the model's own sea-floor ages and continents | `thermal.rs:734–806` | done (#269); the plates respond (#275) |
| ocean volume | 1.25 × today's | no exchange with the mantle. It falls by hydrogen escape (#210: −21 m of sea level in 1000 Myr, ~0.6%/Gyr); small terms: water from air chemistry (#202), water held in lakes | `src/presets.rs:234,292`, `tectonics/mod.rs:1751` | start done; regassing/degassing is **#235** |

What the mantle temperature feeds today (`src/tectonics/lithosphere.rs`, `crust.rs`,
`thermal.rs`, `underplating.rs`, `eclogite.rs`): ridge crust thickness and density, the extra-melt
tracer, ridge CO₂ per melt, asthenosphere viscosity and the derived basal drag, the lid (thermal
and dehydrated), bending and the megathrust limit, slab buoyancy with eclogite and depletion,
the subduct-or-resist decision, arc melt, slab pull and ridge push (`α ΔT`), the heat loss
itself, underplating and the eclogite step's mantle temperature.

What it does **not** feed:

| not following T_p | where | covered by |
|---|---|---|
| elevation of the sea floor: residue buoyancy of the extra melt, amplitude of the thermal subsidence | `Crust::dry_elevation`, `crust.rs:553–558` | **piece A** |
| ridge melt below the reference and far above it (linear law) | `crust.rs:29–57` | **piece B** |
| core heat flow, plume birth rate, plume flux, LIP and tail volumes | `thermal.rs:176`, `mantle.rs:135–137`, `volcanism.rs:106–111` | piece C (optional); plume CO₂ is #229 |
| isostatic mantle density (hot asthenosphere is ~0.7% lighter) | `isostasy.rs:14` | not planned: < 100 m between continents and sea floor (below) |
| mantle water and carbon (viscosity through water, degassing per melt, ocean volume) | — | #235 |
| keels made during the run | — | #274 |

## Does a run reach the present day plausibly?

### What exists

- **The 5000 Myr single-seed run on main** (`~/baselines/runs/f457382-s0-5000myr`, seed 0,
  7537 s locally) ran to 4934 Myr; its log is valid to 4930 Myr (§ "The long run" below).
- No other run goes past 1000 Myr, so the seed spread beyond that is unknown. The numbers below are from 8 seeds × 1000 Myr at `4496263`
  (main before #301; `~/worktrees/issue-302/agent-scratch/runs/base-default`), mean (range over
  seeds):

| Myr | 0 | 250 | 500 | 1000 |
|---|---|---|---|---|
| T_p (°C) | 1550 | 1569 (1566–1574) | 1577 (1572–1582) | 1572 (1562–1581) |
| mantle radiogenic heat (TW) | 51.2 | 45.0 | 40.1 | 32.8 |
| loss through the sea floor / continents (TW) | 38.4 / 5.6 | 41.3 / 5.1 | 43.0 / 5.0 | 42.1 / 4.8 |
| Urey ratio of the mantle | 1.17 | 0.97 | 0.84 | 0.70 |
| new oceanic crust (km) | 23.0 | 22.9 | 23.6 | 23.5 |
| continental crust (% of cells) | 40 | 33.6 (31–37) | 34.5 (32–37) | 34.9 (30–38) |
| felsic crust (10⁹ Gt) | 18.2 | 16.1 | 16.2 | 16.0 (14.6–17.0) |
| day (h) | 13.20 | 13.83 | 14.45 | 15.69 |
| ocean (% of the surface) | 100 | 86 | 86 | 83 (74–93) |
| global temperature (°C) / pCO₂ (bar) | 34 / 7.2 | 23.3 / 1.33 | 23.7 / 1.08 | 24.6 / 0.82 |

So up to 3.0 Ga: the mantle warms to a peak at ~500 Myr and has just started to cool; the
continental crust loses ~12% of its felsic mass in the first 250 Myr and is steady after; the
day follows its table.

### The long run (seed 0, main `f457382`)

| Myr | 0 | 500 | 1000 | 1500 | 2000 | 2500 | 3000 | 3500 | **4000** | 4500 | 4900 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| T_p (°C) | 1550 | 1578 | 1580 | 1559 | 1518 | 1477 | 1430 | 1381 | **1333** | 1291 | 1258 |
| mantle radiogenic heat (TW) | 51.2 | 40.2 | 32.4 | 27.1 | 22.9 | 20.1 | 17.7 | 15.9 | 14.5 | 13.4 | 12.6 |
| loss, sea floor + continents (TW) | 43.9 | 48.0 | 46.9 | 49.3 | 47.4 | 43.8 | 41.2 | 37.9 | 41.5 | 36.9 | 36.0 |
| Urey ratio of the mantle | 1.17 | 0.84 | 0.69 | 0.55 | 0.48 | 0.46 | 0.43 | 0.42 | 0.35 | 0.36 | 0.35 |
| oceanic crust, mean (km) | 23.0 | 23.4 | 24.5 | 22.7 | 20.1 | 17.1 | 13.8 | 10.0 | **6.6** | 3.0 | 0.85 |
| continental crust (% of cells) | 40.0 | 37.0 | 36.7 | 36.4 | 35.8 | 35.5 | 38.2 | 39.7 | 36.9 | 36.7 | 37.5 |
| felsic crust (10⁹ Gt) | 18.3 | 15.7 | 16.0 | 16.6 | 17.4 | 18.1 | 18.9 | 19.8 | 18.5 | 17.3 | 17.1 |
| ocean (% of the surface) | 100 | 87 | 81 | 79 | 81 | 72 | 74 | 66 | 66 | 69 | 67 |
| day (h) | 13.20 | 14.45 | 15.69 | 16.90 | 17.74 | 18.54 | 20.08 | 21.80 | **24.00** | 25.42 | 26.56 |
| global temperature (°C) | 34.3 | 24.5 | 23.0 | 24.0 | 24.8 | 24.0 | 26.8 | 28.2 | 30.6 | 31.4 | 28.7 |
| pCO₂ (bar) | 7.2 | 1.12 | 0.61 | 0.46 | 0.34 | 0.23 | 0.12 | 0.077 | 0.072 | 0.0068 | 0.0021 |
| sea level lost to escape (m) | – | 11 | 20 | 29 | 39 | 45 | 53 | 59 | 65 | 69 | 74 |

- **The mantle cools after the peak**: 1580 °C at ~1000 Myr, then monotonically to 1333 °C at
  4000 Myr, at ~90 K/Gyr there. Urey ratio 0.35. Inside Earth's own ranges.
- **The crust**: the felsic mass falls 14% in the first 500 Myr, then grows by ~26% to 3500 Myr
  and falls back 7–13%; the continental share of the cells stays at 36–40%. Near-steady with
  slow net growth through the middle of the run.
- **The land emerges**: ocean 87% of the surface at 500 Myr, 66% at 4000 Myr, as the ridge crust
  thins from 24 to 6.6 km.
- **The day** reaches 24.00 h at 4000 Myr.
- **The ocean** loses 65 m of sea level to escape by 4000 Myr (~2% of it): still ~1.22× today's.
- **Climate**: 23–31 °C throughout, no snowball; pCO₂ falls from 1.1 to 0.07 bar at 4000 Myr
  while the Sun brightens. The warm, rising temperature late in the run is a climate question,
  not #208's.
- **After the present day the ridge law fails**: mean oceanic crust 3.0 km at 4500 Myr; new
  ridge crust 0.29 km at 4800 Myr and 0.00 km at 4900 Myr (T_p 1257.5 °C); ridge CO₂ 0.00
  Tmol/yr; the run aborts at 4934 Myr.

This is one seed. The first 1000 Myr of 8 seeds spread by ±10 K in T_p and ±8% in felsic mass.

### The day

`rotation::day_length(4000) = 24.0` exactly (the table's last point), 15.69 h at 1000 Myr as
logged. Nothing to check in a run. The day is an input taken from Earth's record, by decision
(#209's split: Sun, day and radiogenic heat are inputs; #255). #208's text asked for
"rate-dependent" tidal braking; the table replaces a tidal model, and the braking does not
respond to the model's own oceans and continents. The tides themselves (tidal range,
tidal mixing) are not modelled anywhere, and no part of the model asks for them.

### The mantle: an offline integration (written before the long run finished)

`C dT/dt = H(t) + 10 TW − Q(T)` from the logged state at 1000 Myr (seed 0: 1574 °C, H = 32.6 TW,
Q = 45.6 TW), with `C` = 5 × 10²⁷ J/K, the isotopes of `thermal.rs`, the withheld crust heat
fading by 2.0 Ga and the mafic crust's share shrinking with the crust
([remaining-history.py](remaining-history.py)). The unknown is how the loss changes as the
mantle cools:

| loss law | basis | T_p at 2000 / 3000 / 4000 / 5000 Myr (°C) | cooling at 4000 Myr |
|---|---|---|---|
| flat, 45.6 TW | #275's fixed-mantle sweep: loss 40.8 / 42.0 / 40.4 TW at 1350 / 1450 / 1550 °C | 1509 / 1390 / **1253** / 1102 | 140 K/Gyr |
| ∝ ΔT^0.5 | between | 1511 / 1402 / **1287** / 1170 | 115 K/Gyr |
| ∝ ΔT (β = 0) | #272's re-measurement: 36–39.5 TW at 1350 °C against 42–46 as run | 1513 / 1413 / **1314** / 1219 | 100 K/Gyr |
| classical (β = 1/3, Arrhenius) | not what the model does (#275) | 1530 / 1482 / 1449 / 1425 | 30 K/Gyr |

Measured since: 1518 / 1430 / **1333** / (1258 at 4900) °C and 90 K/Gyr at 4000 Myr. The model's loss
falls faster with the mantle temperature than the laws tried here (46.9 TW at 1580 °C, 41.5 at
1333 °C, 36 at 1258 °C), so the estimate was ~20–80 K too cold. The reading below stands in
direction; its numbers are superseded by the table above.

Reading:

- **The mantle cools monotonically after the peak** in every case: by ~260–320 K in 3 Gyr with
  the three laws the model can show, by 125 K with the classical one. The
  shape is right: slow at first, fastest once the radiogenic heat is low.
- **It ends 35–100 K below 1350 °C at the present day.** 1350 °C is not a target: it is the
  temperature at which the model's laws equal their present-day calibration. Earth's ridges
  themselves sample ~1280–1400 °C (Herzberg et al. 2007; Dalton et al. 2014), so ~1290–1315 °C
  is a plausible present-day mantle for an Earth-like planet. The flat law is the model's own
  measurement (#275's sweep), so the cold end, ~1250 °C, is the likeliest outcome, not an
  outlier; it is below Earth's range.
- **Why colder than the reference history?** The model's mantle loses ~42 TW at 1350 °C where
  the reference history assumed Earth's ~38 TW. Of the difference, 4–5 TW are margin cells
  (#272: whole ~110 km cells that carry a partial oceanic weight; accepted as a grid effect on
  2026-12-17). 4 TW over 3 Gyr are 75 K of mantle temperature. So most of the undershoot is the
  accepted grid effect.
- **The cooling rate at the present day**, 100–140 K/Gyr, is at or above the upper end of
  Earth's (~50–100 K/Gyr over the last 3 Gyr from non-arc basalts, Herzberg et al. 2010;
  the heat budget allows 50–190 K/Gyr, Jaupart et al. 2015). The present-day Urey ratio is
  12.7 / 38–45.6 = 0.28–0.33 (Earth 0.2–0.4, Korenaga 2008).
- **What follows from it in the model** is the problem. Ridge crust is
  `7 km + 80 m/K × (T_p − 1350)` (`crust.rs:55`): 4.1 km at 1314 °C, 2.0 km at 1287 °C,
  **0 km from 1262.5 °C down**. With the flat law that point is reached at ~3900 Myr, with the
  others at 4200–4500 Myr; runs may go on to 5900 Myr. A real mantle of 1262 °C still makes
  ~2.5 km of crust (melting-column law, piece B); the zero is the straight line's. (The column
  law has its own zero at the solidus, 1120 °C, which the measured cooling reaches only after
  ~6500 Myr: there ridge melting really ends.)

A cold-mantle spot check is recorded in § "Cold mantle: does the code survive?" below.

### Continental crust

Emergent and near-steady, which is what was decided (Korenaga's steady volume, #239). The
budget at 1000 Myr (seed 0, Gt/yr): arcs +9.4, subducted sediment −2.9, subduction erosion −2.2,
eclogite foundering −6.9 (5.8 from continental crust), stacking and accretion internal. Area
35% of the cells (40% at the start: the crust thickens, #283/#275). Whether it stays steady for
4 Gyr is not known: a drift of ±2%/Gyr would not be visible in 1000 Myr against the seed spread.
Stage 0 measures it. No new mechanism is proposed here; the candidates for a drift are already
issues (#304 foundering, #274 keels, #298 hot lower crust).

### Ocean volume and flooding

The ocean stays near 1.25× (escape only). The flooding then changes through the basins: as the
mantle cools from 1575 to ~1300 °C the ridge crust thins from 24 to ~4 km and the sea floor
sinks by ~2 km against the continents, so land should grow strongly between 1000 and 4000 Myr
(#299 has ~50% of the continental crust flooded at 1000 Myr). The long run shows it for one seed
(ocean 81% → 66% of the surface from 1000 to 4000 Myr); stage 0 adds the other seeds.

## The missing pieces

### A. The sea floor's elevation does not know the mantle temperature

`Crust::dry_elevation` (`crust.rs:553`) is crust buoyancy + sediment + `thermal_weight ×
thermal_uplift(age)` − a constant. Two terms that the dynamics already use are absent:

1. **Residue buoyancy.** `lithosphere.rs:89,949` gives the residue of the hot mantle's extra melt
   a buoyancy of 0.04 × the extra melt's mass (Schutt & Lesher 2006; Jordan 1979), used for the
   slab column and the subduct-or-resist decision. In the isostasy it would lift sea floor made
   at 1575 °C by 0.04 × 5.4 × 10⁷ kg/m² / 3300 = **660 m dry, ~950 m under water** (480–1430 m
   for the literature's 0.02–0.06).
2. **Thermal amplitude.** GDH1's subsidence is `∝ α (T_m − T_s)`. The heat flow
   (`thermal.rs`), slab pull and ridge push are scaled by `(T_p − 10)/(1350 − 10)` = 1.167 at
   1575 °C; the depth–age curve is not. Scaled, the ridge crest stands 510 m higher against old
   sea floor and continents, the mean sea floor ~150 m.

Together ~1.1 km of mean sea floor at 1575 °C, which displaces ~0.25 of today's ocean volume
(range 0.15–0.35): about as much as the step from the 1.25× to the 1.5× start ocean in phase 3,
which cut the land from 17% to 12.5% over 200–1000 Myr and to ~2.5% in the first 200 Myr. The
effect fades to zero as the mantle reaches 1350 °C and reverses slightly below. The justification is internal consistency: one planet should not use a residue and a thermal
contraction for its forces and ignore them for its bathymetry. It makes the continents emerge
further as the mantle cools. (Korenaga, Planavsky & Evans 2017 is not cited for this:
[phase3/ocean-volume.md](phase3/ocean-volume.md) reads their freeboard model as relatively more
buoyant continents in the past; the paper was not re-read here.)

Not proposed: lowering the isostatic mantle density with T_p. A 0.7% lighter asthenosphere
lowers 38 km continents by ~215 m and 24 km hot oceanic crust by ~145 m: 70 m between them, with
an uncertain sign once the continental lithosphere's own temperature is counted.

### B. The ridge melt law

A straight line fitted near the reference, marked provisional in the code. Decompression
melting gives a crust thickness `∝ (T_p − T_solidus)²` (melt fraction grows linearly with the
height above the solidus, and so does the height of the column; Klein & Langmuir 1987; Langmuir,
Klein & Plank 1992; McKenzie & Bickle 1988). With the constants the code already has (dry
solidus 1120 °C at the surface, 7 km at 1350 °C) there is no free parameter:
`h = 7 km × ((T_p − 1120)/230)²`.

| T_p (°C) | 1200 | 1262 | 1300 | 1350 | 1450 | 1550 | 1575 | 1600 |
|---|---|---|---|---|---|---|---|---|
| linear, today (km) | 0 | 0 | 3.0 | 7.0 | 15.0 | 23.0 | 25.0 | 27.0 |
| melting column (km) | 0.8 | 2.7 | 4.3 | 7.0 | 14.4 | 24.5 | 27.4 | 30.5 |

Against today's line the column law is **thinner between 1350 and ~1495 °C** (by up to 0.7 km,
roughly 1600–2700 Myr of a run) and thicker above and below. The implied melt productivity is 10%/GPa (7 km from a 2 GPa column), the textbook value; the
ridge CO₂ per melt (`thermal.rs:466`) already uses this column. Literature for the hot end:
25–35 km at 1500–1600 °C (Herzberg et al. 2010).

### C. Core heat and plumes (optional; recommended: not now)

The core gives a constant 10 TW (`thermal.rs:176`); a plume is born every 15 Myr with a flux and
LIP volume drawn from fixed ranges at every epoch. Physically the heat flow across the
core–mantle boundary depends on the temperature step there and on the lower mantle's viscosity,
and plumes carry it. Core histories put it at roughly 1–2× today's in the Archean, with wide
error (Nimmo 2015; Driscoll & Bercovici 2014; O'Rourke, Korenaga & Stevenson 2017): the hotter
core and the hotter mantle largely cancel in the temperature step. A constant is therefore a
defensible choice, and the visible effect of a better one would be modest (plume CO₂ is 6–10% of
the sources; LIPs ×1–2 early on). The plan has a short design in case it is wanted.

## Cold mantle: does the code survive?

A spot check, not an evaluation: seed 0, 40 Myr, 6 subdivisions, mantle fixed with
`--set thermal.start_temperature=… --set thermal.evolve=0`, with the cached binary of `8698799`
(main of 12-17, before #297/#300/#301; the melt law is the same). Everything else is the epoch-0
planet, so this tests only the tectonics' handling of a cold mantle.

| fixed T_p | exit | new ridge crust | oceanic crust mass at 40 Myr | notes |
|---|---|---|---|---|
| 1300 °C | 0 | 2.8 km mean, 4% of new cells thinner than 2 km | 2.4 × 10⁹ Gt | runs normally; sea-floor production 3.8–4.2 km²/yr |
| 1240 °C | 0 | **0.00 km** (100% thinner than 2 km) | 2.6 × 10⁷ Gt (1% of the 1300 °C run's) | runs; one diagnostic prints `NaN Gt found no bedrock` at 40 Myr |

So main does not panic in a mantle below the zero-crust point within 40 Myr: it makes sea floor
without crust (bare mantle at ~3.5 km depth) and at least one diagnostic turns NaN. The long run then reached this state by itself at ~4900 Myr and aborted 34 Myr later. A planet whose
ridges stop making crust at 1262 °C is the line's artefact, not physics (piece B).

## Already covered elsewhere (not planned here)

| item | issue |
|---|---|
| ocean volume over time, mantle water and carbon, water-dependent viscosity | #235 (being planned) |
| keels formed during the run | #274 (being planned) |
| TTG and more mafic Archean crust | #268 (on hold) |
| hot lower crust | #298 (in work) |
| flooding ~50%, the long run | #299 (accepted; 5000 Myr run queued) |
| whole-layer foundering | #304 (low priority) |
| plume CO₂ from the magma flux | #229 |
| mantle heating under supercontinents | #215 (low priority) |
| climate at high pressure and CO₂ (heat transport ∝ p, greenhouse from composition) | #258, #243, #247 |
| impacts by epoch | #13 |

## Proposal for #208

Do stage 0 (the long runs) and pieces A and B, then **close #208**. Its remaining lines are then
all tracked by their own issues (table above); a tracking list on #208 would only repeat them.
Piece C, if wanted, fits a small issue of its own (low priority).
