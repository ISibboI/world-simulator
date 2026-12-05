# #144: lithosphere strength proxy on current main — measurements

**Runs.** main at 875afa7 (after #195, #239, #249) plus a logging-only diagnostic (commit
8804b32, `events.rs::log_split_boundary`, enabled with `RUST_LOG=…,split_boundary=debug`; it
only reads the state).
Independent check: own scripts reproduced all checked numbers (weak shares, collision fronts,
plume reset, split table); "never orogenic" differs by 1 % (cells without a segment). Barren default start, 8 seeds × 1000 Myr, `--snapshot-interval 100
--cell-dump`. Scripts: [cells.py](cells.py) (cell + boundary dumps), [splits.py](splits.py)
(new split boundaries from the log), [extra.py](extra.py) (per-seed ranges, basement),
[largest.py](largest.py) (largest plate). Numbers are means over the 8 seeds unless a range is
given. The dump's `strength` equals the product of the recomputed terms to within 0.005
(rounding), so the terms below are exact.

**Categories.** Every cell is put in one category: oceanic crust by thermal age (`oc<50`,
`oc50-100`, `oc>100` Myr, the age that sets strength, i.e. since formation or plume reset),
transitional crust not of continental origin (`arc/trans`), and continental-origin crust at
full strength (`c_full`, s ≥ 0.95) or by its weakest term: `c_thermal` (young thermal age:
stretched or plume-heated), `c_thin` (thinned basement < 35 km), `c_orog` (orogenic belt or
suture), `c_fabric` (rift fabric). Weak = s < 0.75 as in #101. "Weak-int" excludes cells on
current plate boundaries. "Deficit" = share of Σ(1 − s), i.e. how much weakness each category
holds.

## Context: plates

200–1000 Myr: 12–29 plates per seed, largest plate on average 19–39 % of the surface (8-seed
mean ~30 %, max 52 %), 7–13 plumes. The largest plate is 70–80 % continental; its continental
cells have strength p10/50/90 = 0.22/0.68/0.97 at 500 Myr and 0.43/0.84/0.98 at 1000 Myr
(only ~12 % of the plate is continental at full strength).

## 1. Weak zones by type

| t (Myr) | weak (s<0.75) of planet | young ocean `oc<50` share of weak | `c_orog` | `c_thin` | `c_thermal` | oceanic share of weak, seed range |
|---|---|---|---|---|---|---|
| 100 | 48 % | 67 % | 6 % | 15 % | 5 % | 67–78 % |
| 200 | 47 % | 67 % | 12 % | 14 % | 2 % | |
| 300 | 57 % | 66 % | 17 % | 9 % | 3 % | |
| 500 | 62 % | 59 % | 23 % | 7 % | 5 % | 61–67 % |
| 700 | 59 % | 56 % | 21 % | 10 % | 6 % | |
| 1000 | 52 % | 61 % | 16 % | 14 % | 2 % | 55–82 % |

Same picture for weak cells off the current plate boundaries (`weak-int`: young ocean 53–65 %),
and for the strength deficit (young ocean 51–62 %). Rift fabric is never the weakest term
(rifted cells are also thermally young; `rifted ≥ 0.25` cells have median s 0.15–0.28).

Strength p10/50/90 by category (500 Myr; other times within ±0.05 except `c_orog`):

| | area | p10/50/90 |
|---|---|---|
| `oc<50` | 36 % | 0.19/0.45/0.66 |
| `oc50-100` | 15 % | 0.73/0.82/0.95 |
| `oc>100` | 8 % | 1.00 |
| `arc/trans` | 4 % | 0.64/1.00/1.00 |
| `c_full` | 6 % | 0.96/0.98/1.00 |
| `c_thermal` | 4 % | 0.28/0.58/0.82 |
| `c_thin` | 12 % | 0.42/0.84/0.94 |
| `c_orog` | 16 % | 0.09/0.33/0.75 (median 0.24 at 100 Myr, 0.63 at 1000 Myr) |

**Continental lithosphere** (37–40 % of the planet): at full strength on 40 % of it at
100 Myr, falling to 16 % from 500 Myr on; orogenic ≥ 0.25 on 8 % → 41 % (500 Myr) → 27 %
(1000 Myr). Its strength p10/50/90: 0.36/0.90/1.00 (100 Myr), 0.16/0.65/0.98 (500 Myr),
0.23/0.80/0.97 (1000 Myr). Basement median 33–34 km (34–90 % of continental cells below the
35 km reference), so the thinning term is mostly 0.9–1.

**Comparison with #101** (4 seeds × 500 Myr, older main): young lithosphere 71–78 % of the weak
zones → now 55–67 % oceanic (8 seeds, 500–1000 Myr; 67–78 % at 100 Myr). Orogenic weak zones
7–13 % → 16–23 %. The point stands, somewhat smaller (8-seed means 64–66 % oceanic; one seed 82 % at 1000 Myr).

Part of the young-ocean share follows from the threshold and the sea-floor age: for ocean,
s < 0.75 means a thermal age < 56 Myr, and the model's ocean has a median crust age of
38–44 Myr (Earth ~60 Myr; *mem.*), so 60–67 % of its ocean is below the threshold.

### Where new plate boundaries form (event log, 615 splits over 0–1000 Myr; table: the 462 of 200–1000 Myr)

Share of new-boundary cells per category, the share of that category on the two plates
involved (enrichment = ratio) and the mean strength on the boundary, 200–1000 Myr:

| cause (splits) | `oc<50` | `oc>100` | `arc` | `c_full` | `c_thin` | `c_orog` | mean s |
|---|---|---|---|---|---|---|---|
| stress breakup, opening (105) | **61 %** (×1.28, s 0.33) | 5 % | 3 % | 1 % (×0.36) | 4 % | 19 % (×1.10, s 0.18) | 0.39 |
| stress breakup, sliding/closing (31) | **52 %** (×1.42) | 3 % | 3 % | 0.3 % | 5 % | 25 % (×1.39) | 0.40 |
| sheet split (37) | 12 % | 0 % | 6 % | 0.6 % | 8 % | **61 %** (×2.1) | 0.34 |
| subduction initiation (280) | 11 % | **37 %** (×2.7) | 16 % | 0.3 % | 23 % | 2 % | 0.78 |
| plume rift (9) | 46 % | 5 % | 8 % | 0 % | 12 % | 15 % | 0.42 |

- **Stress breakups** (2.1 per 100 Myr per seed) are mostly oceanic: 61 % of them have < 10 %
  continental cells on the new boundary, 30 % run ≥ 90 % through continent (those follow
  orogenic belts). The plates that break are young-ocean-rich (47 % `oc<50`, against 31–37 % of
  the planet) and continent-poor. The young sea floor they break through has mean s 0.33, i.e.
  a thermal age of ~11 Myr: the new boundaries run along the flanks of existing ridges (within
  ~2–5 cells at half-spreading rates of 2–5 cm/yr), more like ridge jumps or microplate captures than
  breaks of old oceanic interiors. Grid: a ridge is 1–2 cells wide and the break may wander 3
  cells (`breakup.band`) from the overloaded section, so a section that hugs a ridge is cheap at
  this resolution.
- **Continental interiors at full strength are avoided** by every mechanism (enrichment
  0.02–0.36). Where continents do break, it is along `c_orog` (s ~0.2): rifts follow mobile
  belts, as intended.
- **Sheet splits** (deforming zones becoming boundaries) are dominated by orogenic belts.
- **Initiations** cut old ocean and arcs at passive margins and fracture zones, as designed.
- **Plume rifts** are rare (9 in 8 × 800 Myr), as in #195.

So young ocean does not take breaks away from the *same* plate's continent (each plate's
weakest section is chosen on that plate), but (a) on mixed plates the cut prefers a young-ocean
strip to a continental belt, and (b) most breakup activity is on oceanic plates, while the big
continental plate's sections stay below their strength.

## 2. Collision fronts

Continental cells on collision boundaries (`kind = c`) at full strength (s ≥ 0.95), with the
side of the boundary segment (upper = the overriding plate):

| t (Myr) | cells | at full strength | upper side | lower side | never orogenic |
|---|---|---|---|---|---|
| 100 | 2344 | **14.4 %** | 3 / 1149 | 332 / 1177 | 281 |
| 200 | 4687 | **11.9 %** | 11 / 2250 | 540 / 2394 | 474 |
| 300 | 6996 | 6.6 % | 12 / 3393 | 444 / 3478 | 326 |
| 400 | 6457 | 3.6 % | 8 / 3043 | 220 / 3155 | 106 |
| 500 | 4832 | 1.3 % | 1 / 2360 | 63 / 2417 | 38 |
| 600–1000 | 2300–4300 | 0.6–2.9 % | ≤ 6 | 14–122 | 7–33 |

- Practically all full-strength front cells (≥ 95 %) are on the **lower plate**. The upper
  plate is weak (< 0.5) on 95–99 % of its front cells; the lower plate on 41 % (100 Myr) to
  78–90 % (≥ 500 Myr).
- Early on they are mostly never deformed (initial continents); later the lower plate's front
  is usually weak anyway from earlier orogenies, sheet shortening or sutures. Their median
  crust thickness is 35 km (not thickened; #101 found 42–49 km).
- The #55 triage (2.0–2.7 % at full strength) measured late times; it holds after ~400 Myr, but
  the first 200–300 Myr still show 7–14 %.

## 3. Plume weakening

Cells whose thermal age a plume has reset and not yet recovered (`strength_age < min(age, 100)`):

| t (Myr) | share of planet | share of weak lithosphere | strength p10/50/90 | strength lost to the reset p50/p90 | weak *only* because of the reset |
|---|---|---|---|---|---|
| 100 | 7.5 % | 10 % | 0.32/0.64/0.91 | 0.15/0.39 | 5.9 % of weak |
| 200–400 | 3.6–3.9 % | 4–5 % | ~0.26–0.48/0.60–0.74/0.88–0.94 | 0.12–0.20/0.34–0.41 | 2–3 % |
| 500–800 | 8.8–11.8 % | 12–15 % | 0.19–0.27/0.48–0.59/0.81–0.92 | 0.08–0.18/0.27–0.36 | 3–5.5 % |
| 900–1000 | 4.6–6.3 % | 5–8 % | 0.28/0.61–0.67/0.92–0.94 | 0.13–0.15/0.30–0.36 | 3 % |

Plume-heated lithosphere covers 2–4× more than in #101 (#195's plumes: 7–13 alive at once),
with median strength 0.5–0.75 (#101: ~0.8). The reset alone makes 2–6 % of the weak
lithosphere; most reset cells are weak anyway (young ocean). The magma weakening of opening
(× 0.1 at full supply, #51/#195) is not part of `s` and not in these numbers; it acts only in
the breakup analysis, in the mantle frame. Plume rifts stay rare (12 splits over 8 × 1000 Myr, 9 after 200 Myr).
