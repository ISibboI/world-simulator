# #299: why are ~53% of the continents flooded? (results)

Data: `~/baselines` 8698799 (8 seeds, barren default, 1000 Myr, 6 subdivisions, dumps every
100 Myr) and 44ba184 (8 seeds, logs every 50 Myr). **No new runs.** Scripts: `logseries.py`
(log series, `series.txt`; `--regression`, `regression.txt`), `budget.py` (dump breakdown and
static isostatic budget, output in `budget-8698799.txt`). "Flooded" = crust of continental origin (dump class 0, which includes
stretched margins) under the ocean, as in the log.

## Short answer

- **Cause: the sea level, set by the hot early mantle.** The sea floor is made of 23–24 km
  hot-mantle ridge crust (T_p ~1570 °C, ~220 K above today's). That makes the basins ~1.3 km
  (dry) shallower. The 1.25× start ocean adds ~0.55 km. Together they put the sea level ~1.8 km
  (dry, ~2.7 km of water) above where Earth-like basins and water would put it. At main's sea
  level, continental crust of 2810 kg/m³ needs ~41 km to stand above water. With Earth's basins
  and water it would need ~28 km. Main's continents are Earth-like (median 36.4 km, 2811 kg/m³),
  so a large share is under water.
- **Why ~50% and not more:** erosion grades the land down to sea level, and sediment fills shelves
  only up to the storm wave base (−50 m open, −15 m sheltered). So the continents pile up right at
  sea level: 24% of the continental crust lies within ±50 m of it. So the flooded share reacts
  steeply to tens of metres: −20 m (dry) of sea level takes off ~6 points, −300 m ~24 points. That
  is why seeds range 25–77%. Within main, the seed-to-seed and epoch-to-epoch variation follows
  continental thickness (r = −0.71 / −0.79 in the two baselines, −7 to −9 points/km), not sea level
  (r = −0.25 / −0.18).
- **Plausible?** Yes, for this planet's epoch (0–1000 Myr ≈ 4.0–3.0 Ga with a ~1570 °C mantle).
  Shallow basins over a hot mantle flooding the early continents is the published expectation
  (Flament et al. 2008: ≤ 2–3% land before ~2.5 Ga). Main has 14–19% land and 47–64% flooded
  crust, so it is if anything on the dry side of that. Earth's ~30% is for a cool mantle, 1.0×
  water and today's low sea level; Cretaceous highstands (+100–250 m) flooded roughly 40–50%.
  Of the flooded crust, ~40% lies under ≤ 200 m of water (epicontinental seas and shelves) and ~30%
  under > 2 km (thin margins, mostly the rim cell).
- **Not a bug.** It is the designed consequence of #208 phase 3 (hot ridge crust) and #239 (1.25×
  ocean). #208's own notes predicted it: "flooded continental crust 54%" with 1.25×.
- **"44% → 53%" since #287:** #273 measured 43.6% (16 seeds; its first 8 seeds 44.9%) at its
  branch commit a513bdd. Main gives 52.6% (8698799) and 55.3% (44ba184) over 200–1000 Myr. The seed
  SD is 10–13 points (SE 3.5–4.6), so the gap is ~1.8 SE. That is weak evidence. The merges in
  between (#280, #282, #291, #288, #290) are candidates, but no cause is shown, and none is needed
  for the conclusion.

## 1. Flooding over time (8698799, 8-seed means)

| t (Myr) | 0 | 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900 | 1000 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| flooded (%) | 100 | 63.5 | 60.9 | 50.4 | 52.5 | 63.4 | 55.0 | 50.1 | 47.9 | 47.0 | 46.5 |
| land (% of surface) | 0 | 13.5 | 14.2 | 17.6 | 16.8 | 13.7 | 16.5 | 18.0 | 18.8 | 19.1 | 19.2 |
| median thickness, log (km) | 33.9 | 35.0 | 35.1 | 35.5 | 35.9 | 35.2 | 35.5 | 36.0 | 36.4 | 36.4 | 36.5 |
| sea level (dry offset, m) | 1152 | 1187 | 1246 | 1293 | 1349 | 1362 | 1341 | 1330 | 1360 | 1334 | 1353 |
| sediment part of it (m) | 0 | 58 | 90 | 126 | 132 | 125 | 143 | 157 | 168 | 170 | 171 |
| T_p (°C) / oceanic crust (km) | 1550 / 23.0 | 1559 / 22.2 | | 1570 / 23.3 | | 1574 / 23.3 | | | | | 1568 / 23.3 |

- The run starts fully flooded (freeboard −1537 m at t = 0) and emerges as the continents thicken
  by collisions and arcs (+2.6 km by 1000 Myr), even though sediment raises the sea level by
  +170 m. It is still falling ~1 point per 100 Myr at 1000 Myr. 44ba184 gives the same picture
  (55.3% over 200–1000 Myr, 52.4% at 1000 Myr).
- The mantle does not cool within 1000 Myr (T_p 1550 → 1574 → 1568 °C), so nothing drains the
  basins yet. A cooling mantle thins the ridge crust and lowers the sea level. At the budget's
  ~1.3 km per ~220 K, that is ~0.6 km per 100 K, so later epochs would emerge.

## 2. Where the flooded crust is (8698799)

At 1000 Myr (at 100 Myr in brackets):

| | share of continental crust | flooded |
|---|---|---|
| rim cell (ring 1, next to non-continental crust) | 14.5% (14.5%) | 79% (86%) |
| ring 2 / ring 3 | 10.9% / 9.3% | 67% / 57% |
| interior (≥ 4 cells, ≳ 330 km from the edge) | 65% (64%) | 36% (56%) |
| craton keel > 0.5 / other | 14% / 86% | 51% / 47% (58% / 67%) |
| crust older than 500 Myr / younger | 19% / 81% | 55% / 45% |

Flooded crust by water depth at 1000 Myr, as a share of all continental crust:

| ≤ 50 m | 50–200 m | 200–2000 m | > 2000 m | total |
|---|---|---|---|---|
| 12.3% | 7.9% | 12.5% | 14.5% | 47% |

- The ≤ 50 m part is the sediment platform graded to the wave base: 0.9–1.5 km (rock-equivalent)
  of sediment, 3.5% at −15–0 m and 8.7% at −50 to −15 m. Another 12% of the crust is land within
  50 m above sea level. Siliciclastic shelves graded to wave base fit a barren planet. Carbonate
  platforms that build up to sea level are biotic.
- The > 2000 m part is thin crust: 14% of the continental crust is thinner than 25 km, and 96% of
  that is flooded. **Grid effect (#64):** one 110 km rim cell around each continent holds a
  quarter of the flooded crust. At this resolution it stands for shelf edge, slope and stretched
  margin together, which on Earth are under water too (Earth's slope and rise on continental crust
  make up about half of its ~30% flooded crust).
- By thickness at 1000 Myr: < 25 km 96% flooded, 25–30 km 80%, 30–35 km 61%, 35–40 km 42%,
  40–45 km 17%, > 45 km 3%. Median thickness is 31.1 km flooded and 39.9 km dry.
- Cratons and old crust are not drier. They are planed down to sea level by long erosion, and new
  thick crust (orogens, arcs) is what stands out.

## 3. Static isostatic budget: what each cause does to the sea level

Each cause is removed from the cell columns (dry elevations as in `Crust::dry_elevation`), and the
sea level is solved again for the same water. Means over 200–1000 Myr (9 snapshots × 8 seeds).
**No feedbacks:** erosion would re-grade the continents to the new sea level over ~10⁸ yr (see
§ 4).

| removed / changed | sea level change (dry m) | flooded (%) |
|---|---|---|
| none (main; below the solved sea level) | 0 | 53.3 |
| hot mantle's extra melt in sea-floor crust (back to 7 km reference crust) | −1198 | 18.4 |
| same in all crust (incl. continental) | −1235 | 22.0 |
| start ocean 1.0× instead of 1.25× | −543 | 26.3 |
| both | −1836 | 12.5 |
| sediment on non-continental crust (its pore water back to the ocean) | −28 | 43.4 |
| all sediment (same) | −141 | 69.4 |
| sea-floor ages mapped onto Earth's (mean 60 Myr; main's 72–78 Myr) | −20 | 46.8 |
| dynamic topography (+80 m on continents, −36 m on oceans) | +1 | 65.4 |
| continental density 2800 instead of 2811 (continents +85 m) | +28 | 52.8 |
| continents 2 / 4 / 6 km thicker (continents +300 / +590 / +890 m) | +92 / +140 / +183 | 31.6 / 27.7 / 24.3 |
| sea level −300 / +300 m (sensitivity) | ∓300 | 29.8 / 80.0 |

The sea-level solve counts the pore water of submerged sediment as the model does
(`isostasy::sea_level_for_volume_with_passes`); removing sediment hands its pores back to the
ocean. The all-sediment row (−141 m) agrees with the log's "sediment part" over 200–1000 Myr
(+126…+171 m). (Independent check: dry elevations, `d_excess` vs `reference_equivalent`, the
sediment column and the age mapping match the code; the ocean volume rebuilt from a dump matches
the log to 0.1%.)

- **Hot ridge crust is the largest term:** 24 km at 2980 kg/m³ instead of 7 km at 2900.
  The extra 0.25 ocean is the second. Sediment on the sea floor adds only ~30 m, but the steep
  hypsometry turns that into ~10 points. Sea-floor age is a small term with the *other* sign than
  its mean suggests: main's mean age is higher than Earth's, but it has more very young floor
  (long ridges, #272) and the uplift is non-linear in age, so its basins are ~20 m (dry)
  shallower than with Earth's ages (~6 points). Dynamic topography currently *helps* the
  continents (without it +12 points).
- **Continental density and composition** (#270 layers; continental crust carries 0.27 extra melt
  in its mafic part) matter only ~1 point.
- **Hot continental lithosphere (#298) is not in the isostasy at all.** `thermal_weight` is 0 for
  normal continental crust, so the Moho temperature does not change elevations. It cannot cause
  flooding in the model. Physically, a warmer, thinner continental lithosphere would stand
  *higher*, by order α·ΔT·L ~ 3·10⁻⁵ × 100–150 K × 100 km ≈ 300–450 m. Cratonic keels that are
  close to isopycnic would stand higher by less.
- **Not modelled, opposite sign:** the buoyant depleted residue under thick hot-mantle crust would
  raise the sea floor further, by order a few hundred m to ~1 km (Korenaga 2006). #208 phase 3
  estimated the unmodelled terms together at about ±1 km.

## 4. Static vs dynamic: the continents re-grade

The static budget overstates the long-run effect, because erosion and sediment re-grade the
continents to whatever sea level they get. Two earlier dynamic ablations:

- #208 phase 3: 1.25× → 1.0× ocean, 54 → 42% flooded (−12 points; static here −27).
- #273 (#287's trench suction at a fixed 1350 °C mantle): 44 → 33% (−11 points; static for the
  hot ridge crust here −35). This one is confounded: the continents there also ended 4 km
  thinner (at −8 points/km that is worth ~30 points), so it bounds nothing cleanly.

Both are older model versions. The 1.0× ocean ablation is the clean one: in the long run it is
worth ~12 points, under half of its static −27. For the hot mantle there is no clean dynamic
number; the static −35 is an upper bound.

The platform at sea level and the thin margin crust, which make up most of the flooded crust,
re-grade to a new sea level within a few 100 Myr. A fresh dynamic ablation on current
main (8 seeds × 500 Myr per arm, e.g. 1.0× ocean and the reference ridge crust) would firm these
numbers up. It is optional: the cause does not depend on it, only how many points each term is
worth.

## 5. Parallel work

- **#277 (mafic underplating):** each km of underplate at ~3000 kg/m³ lifts the column ~90 m dry.
  Statically that is ~−7 points per km, dynamically perhaps half. Underplate that turns to eclogite
  and founders gives nothing. If underplate pushes columns below 0.5 continental share, the class 0
  share (the denominator) changes too. Re-measure on #277's runs with `budget.py`.
- **#297:** affects flooding only through continental thickness (−8 points/km within main).

## Options for Sebastian

1. **Accept** (recommended): ~50% flooded continents at 4.0–3.0 Ga is a plausible consequence of
   the hot mantle and the 1.25× water, both chosen on physical evidence. They should drain as the
   mantle cools in later epochs.
2. **Physics that would move it** (each its own issue, not tuning):
   - continental thermal isostasy (warm lithosphere stands higher: less flooding, couples to #298);
   - buoyant depleted residue under hot-mantle sea floor (more flooding);
   - slower plates and older floor in a hot mantle (Korenaga; less flooding).
   Signs differ and each is of order 0.3–1 km, so only a consistent package is meaningful.
3. **Not recommended:** lowering the start ocean or wave base, or thickening continents by a
   knob, just to approach Earth's 30%. That is tuning against a present-day number.
4. Optional: one 8-seed dynamic ablation (e.g. 1.0× ocean on current main) to replace the older
   dynamic numbers in § 4.
