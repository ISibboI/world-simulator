# #272 re-measured on main after #275

**Question.** #272 (found in #208 phase 3, before #275 merged) said the sea floor loses 20–30% more
heat than Earth's (37–42 TW at the reference mantle temperature against ~32 TW), so the early mantle
cooled (1550 → 1522 °C in 1000 Myr) instead of warming to a peak near 3.3 Ga (Herzberg et al. 2010).

**Data.** No new runs. This reuses the registered 8-seed main baseline of #277 (main `8698799`,
`--duration 1000 --snapshot-interval 100 --cell-dump`, barren default, 6 subdivisions;
`~/baselines/INDEX.tsv`). Main is now at `9fe8062`, which adds only #292 (collision fronts and
sutures), so the sea floor and the mantle's heat budget should be unchanged. Script: [measure.py](measure.py)
(log lines plus cell dumps; GDH1 as in `thermal.rs`, with a 1 Myr window).

## Mantle thermal history (8 seeds)

| t (Myr) | 0 | 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900 | 1000 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| T_p (°C) | 1550 | 1559 | 1565 | 1570 | 1573 | 1574 | 1574 | 1573 | 1572 | 1570 | 1568 ± 7 |

Every seed warms by 17–32 K, peaks at 500–700 Myr (3.5–3.3 Ga) at 1567–1582 °C, and ends at
1558–1578 °C at 3.0 Ga. That is the shape of the reference history: +40 K to ~1590 °C at ~3.3 Ga with
Earth's loss, and 1500–1600 °C in Herzberg et al. 2010. **The symptom of #272 (a cooling early
mantle) is gone.**

## Heat loss

`Qref` is the model's oceanic loss scaled back to the reference mantle temperature (1350 °C), i.e.
the logged loss divided by `(T_p − 10)/1340`. "Oceanic class" counts only cells of oceanic crust
(GDH1 at weight 1). The rest of `Qref` comes from transitional and thinned continental cells with a
partial thermal weight.

| t (Myr) | as run: oceanic / continental (TW) | Qref (TW) | of it oceanic class (TW) | oceanic area | mean q of oceanic class (mW/m²) |
|---|---|---|---|---|---|
| 0 (initial, Earth-like ages) | 38.4 / 5.6 | 33.4 | 31.3 | 60% | 102 |
| 100–400 | 41.8–43.8 / 4.9–5.0 | 36.2–37.6 | 32.2–33.6 | 59–60% | 107–112 |
| 500 | 46.1 / 4.8 | 39.5 | 34.6 | 58% | 118 |
| 600–1000 | 42.0–44.3 / 4.5–4.7 | 36.1–37.9 | 31.4–33.1 | 58% | 106–112 |

Earth's oceans lose ~32 TW (Jaupart et al. 2007, 29–34 TW across estimates) over ~60% of the
surface, ~100–107 mW/m² on average; the continents' basal flow is ~6 TW.

- The model's oceanic crust on its own loses 31–35 TW at the reference temperature, which is
  Earth-like. Per unit area that is 5–15% above Earth's, from a slightly younger age distribution
  (next section).
- With the transitional and thinned margins (another ~4–5 TW), the loss at the reference
  temperature is 36–39.5 TW, 13–23% above Earth's 32 TW. The same accounting gives 33.4 TW for the
  model's Earth-like initial age distribution, so against its own Earth-like start the mature model
  is +8–18%. The margin share is a plausible physical contribution (thinned lithosphere loses heat)
  and partly a grid effect: whole ~110 km cells carry a partial oceanic weight.
- As run, at T_p ≈ 1570 °C, the oceanic loss is 42–46 TW. The mantle loses 47–51 TW in total,
  against 51 → 33 TW of mantle heat production (with the felsic elements it holds, #268/#278) plus
  10 TW from the core. That is why it warms for ~500 Myr and then cools slowly.

## Sea-floor production, ages, ridges and plates

| t (Myr) | ridge production (km²/yr, age < 10 Myr) | new sea floor (Gt/yr) | crust (km) | mean age (Myr) | ridge length (km) | trenches (km) | oceanic speed (cm/yr) | plates > 1% |
|---|---|---|---|---|---|---|---|---|
| 100–400 | 3.8–4.0 | 284–324 | 22–24 | 65–72 | 97–106 k | 107–123 k | 3.4–3.7 | 17–19 |
| 500 | 4.5 | 335 | 23 | 62 | 120 k | 130 k | 3.5 | 21 |
| 600–1000 | 3.6–4.1 | 310–359 | 23 | 63–79 | 102–110 k | 111–122 k | 3.2–3.5 | 18–19 |

Area by age (oceanic class, % per 20 Myr; last bin ≥ 200 Myr):

| t | 0–20 | 20–40 | 40–60 | 60–80 | 80–100 | 100–120 | 120–140 | 140–160 | 160–180 | 180–200 | ≥ 200 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 (Earth-like triangle) | 20.9 | 18.5 | 16.1 | 13.6 | 11.1 | 8.7 | 6.2 | 3.7 | 1.2 | 0 | 0 |
| 500 | 28.0 | 20.9 | 14.5 | 10.1 | 7.3 | 5.1 | 3.6 | 2.5 | 2.0 | 1.7 | 4.4 |
| 1000 | 25.1 | 18.7 | 13.9 | 9.6 | 6.6 | 5.0 | 4.0 | 3.3 | 2.3 | 1.9 | 9.5 |

- Ridge production is 3.6–4.5 km²/yr against Earth's ~3.3–3.5, i.e. +10–35%. It was ~5 km²/yr
  (1.6×) in #272. The 23 km thick crust of the hot mantle (Korenaga-style melting) makes the mass
  rate (~310 Gt/yr) high, but the area rate is close to Earth's.
- The area–age distribution is slightly skewed to the young side (23–28% younger than 20 Myr
  against 21% for the triangle) and has a tail older than 200 Myr (4–10%). The young skew explains
  the 5–15% excess per area.
- The ridges are long (~100–120 thousand km after the zigzag correction, against Earth's ~65
  thousand km) and spread slowly (production / length ≈ 3.8 cm/yr full rate, against ~5 cm/yr on
  Earth). The model has 17–21 plates larger than 1% and ~110–120 thousand km of trench. Its total
  boundary length (~280 thousand km including collisions) is close to Earth's ~260 thousand km
  (Bird 2003), so these are many medium plates rather than an excess of boundary.

## Conclusion

The issue's symptom is gone on current main: the early mantle warms to a peak at 3.5–3.3 Ga within
1500–1600 °C. The sea floor's heat loss at the reference temperature is Earth-like for the oceanic
crust itself (31–35 TW) and 13–23% above Earth's only once transitional margins are counted. That is
within the plausible range for an Earth-like planet and within the spread of Earth's own estimates
plus the cell-size effect. No fix is needed. Recommendation: close #272. Optionally, a
low-priority follow-up could check whether whole ~110 km margin cells should carry a partial oceanic
heat flow (the ~4–5 TW margin share).
