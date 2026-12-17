# #65 option 1: tropical band coupling — results (2026-12-11)

Plan: [plan.md](plan.md), with its [review](review-plan.md).

**Update 2026-12-11** ([seasonal-air.md](seasonal-air.md)): the band's air is already that of
the current substep (the band-mean sea surface at that moment), not a yearly mean, so a
"seasonal band air" changes nothing. The tropical seasons are small because the tropical sea's
own seasonal cycle is small (~1.3 K January–July). The remaining gap is not missing land
evaporation (which would cool land); the corrected text is in §2 and §6. The first version of this write-up
had an [independent evaluation](review-results.md). That evaluation found a real flaw in the first
design, so the coupling was changed (section 1) and everything below is from the second design.

**Short answer:**

- **Main still has the problem:** the gap is −12.4 K over 16 seeds.
- **The coupling closes about 73% of it:** the gap becomes −3.4 K. Every seed lies between −3.1 and
  −3.9 K, coastal land at −2.4 K and inland at −3.6 K.
- **Energy is conserved exactly** along every latitude band; the logged residual is ~1e-14 W/m².
- **Mid- and high-latitude continents keep their climates.**
- **Costs:**
  - Tropical land seasons shrink from a 12.2 to a 7.0 K January–July range. That is below the
    10–20 K of Earth's dry interiors, which is what barren land is.
  - The subtropics (25–40°) get ~2 K milder.
  - The sea-surface spread along a band halves. Near land, that spread was mostly cold sea next
    to cold land; far from land it also drops by about a third, for a reason not isolated.
- **Side effects:**
  - More Köppen A climates (+5.7 points) and fewer D.
  - Higher weathering intensity (+27%).
  - Global mean temperature and pCO₂ do not change measurably.
- **Acceptance:** the plan's criterion (±3 K, inland included) is **just missed**. The PR
  therefore says "Part of #65".

## 1. Design change after the results review

The first design (commit 7cc349c) relaxed every surface towards the band's air. That included the
sea, with a latent conductance of 20–45 W/m²/K. The review showed that this flattened the sea
surface along every band: the mean within-band standard deviation went from 2.1 K to 0.44 K, in
all 8 seeds, even far from land.

The current design (c2ffbc6, plus 1c88f64, which only makes `tropical_coupling = 0` switch the
lakes off too) works like this:

- **The air of a band is its sea.** It is the band's mean sea surface, with the #33 free-air rule's
  5% of all surfaces. The convecting sea sets the tropical free troposphere.
- **Only land and lakes relax towards that air:** land at 13 W/m²/K (dry), lakes at 13 W/m²/K
  plus their latent part.
- **The heat comes from the whole band.** Every surface of the band's coupled cells gives the same
  W/m² (times the cell's taper weight), as the band transport does. The sea therefore keeps its
  own pattern and only shifts as a whole.
- **It is exactly zero-sum per band.** The test `tropical_coupling_sums_to_zero_along_every_band`
  checks that, and that the sea of every cell gets only the band's uniform share.

| 8 seeds 0–7, 500–1000 Myr | main | first design | current design |
|---|---|---|---|
| gap | −11.8 K | −2.7 K | −3.3 K |
| tropical sea (\|lat\| < 25°) | 38.8 °C | 36.3 °C | 37.0 °C |
| SST spread along 5° bands (all / > 1000 km from land) | 2.11 / 1.06 K | 0.44 / 0.42 K | 0.99 / 0.73 K |

The first design's smaller gap came partly from cooling and flattening the sea. The current
design moves only the land. Spread: [sst_spread.py](sst_spread.py), output [sst-spread.txt](sst-spread.txt).

## 2. The gap

These are 16 seeds × 1000 Myr on the barren default, run with `--duration 1000 --cell-dump
--snapshot-interval 100`.

| | main | branch |
|---|---|---|
| commit | a305a00 (= origin/main 30b2763 + notes) | c2ffbc6 |
| seeds 0–7 | `r1210-233107-eb7d` | `r1211-004128-737d` |
| seeds 8–15 | `r1211-010811-594c` | `r1211-010811-4f87` |

The gap follows #33: fine land cells 0–300 m without lakes at |lat| < 25°, minus the mean sea
surface (ocean cells) of their 5° band. Each seed is first averaged over the snapshots 500–1000
Myr. Script: [eval65.py](eval65.py); output: [eval-runs-16.txt](eval-runs-16.txt) (16 seeds) and
[eval-runs.txt](eval-runs.txt) (seeds 0–7).

| 16 seeds | main | branch | change (per-seed range) |
|---|---|---|---|
| gap, all lowland | **−12.4 K** (−10.2 … −16.0) | **−3.4 K** (−3.1 … −3.9) | +9.0 (+6.8 … +12.1) |
| gap, coast cells | −7.4 | −2.4 | +5.0 |
| gap, inland | −13.5 | −3.6 | +9.9 |
| tropical sea, annual mean | 39.0 °C | 36.8 °C | −2.1 |
| tropical lowland, annual mean | 26.9 °C | 33.5 °C | +6.6 |

- **On main the problem is as large as on e55bf1d (−10.9 K)** and the later changes did not
  remove it. The tropics are hot in these runs, with ~1 bar of CO₂ at 500–1000 Myr. That is the
  carbon cycle's state, not part of this issue.
- **Where the −3.4 K remainder comes from:** the dry exchange of 13 W/m²/K leaves 2–4 K of the
  albedo deficit. Bright land (0.37) absorbs ~50–60 W/m² less than the tropical sea (0.22), and
  `B + k + local diffusion` turns that into a few K. The fixed-geography probe of the current
  design (section 4, 1000 Myr, 8 seeds) shows the flat dependence on k:

  | k (W/m²/K) | 0 | 8 | 13 | 20 |
  |---|---|---|---|---|
  | gap | −12.5 K | −4.4 K | −3.3 K | −2.5 K |
  | tropical seasonal range (warmest − coldest month) | 12.3 K | 8.3 K | 7.0 K | 5.9 K |

  ([probe-runs-k8-k20.txt](probe-runs-k8-k20.txt)). A stronger coupling closes more of the gap
  and costs more of the seasons.
- **What the model cannot show:** real deserts are warmer than the sea of their latitude partly
  because the sea loses ~100 W/m² of latent heat and bare desert does not. The model has no
  separate surface latent flux (its `A + B T` treats land and sea alike), so a dry surface has
  no advantage over a wet one. Adding land evaporation would not help: it cools land and would
  widen the gap, and on a barren planet (no transpiration, bare soil dry within days) it is
  weak anyway.
- **Coast cells lie closer to the sea than inland cells** (−2.4 against −3.6 K): their coarse
  cell also exchanges heat with its own ocean.
- **Acceptance criterion** (plan, revision 3: within ~±3 K, inland included): **just missed.**
  The overall gap is −3.4 K, inland −3.6 K, and no seed is inside −3.0 K (the closest is
  −3.06 K). k = 20 W/m²/K, inside the plausible range of 8–25, would reach it (probe: −2.5 K)
  at the cost of an even smaller tropical seasonal cycle (5.9 K). I did not tune k (decision for
  Sebastian).

## 3. Side effects (16 seeds, main against branch)

**Statistical method:**

- Exact paired sign-flip permutation test over the 16 seed pairs (65,536 sign patterns), with a
  Holm correction over the 21 side-effect metrics.
- The pairs share a seed, but they diverge geographically, because the climate changes erosion
  and through it the tectonics. The pairs are therefore only loosely matched.
- With 8 seeds the smallest possible Holm p over 17 metrics was 0.13, so nothing could have come
  out "significant". That is why the batch was extended to 16 seeds.
- **The 16 seeds were needed.** In seeds 0–7 the degassing (−2.3 Tmol/yr), the land sink (−0.7)
  and the global mean (+0.8 K) all looked different. Seeds 8–15 do not repeat any of that
  (+0.3, +0.15, −0.3). Those first-batch differences were most likely tectonic chance.

| metric (500–1000 Myr) | main | branch | diff | per-seed range | p | Holm |
|---|---|---|---|---|---|---|
| tropical seasonal range \|Jul−Jan\|, lowland < 300 m at 10–25° (K) | 12.2 | 7.0 | −5.2 | −10.1 … −2.6 | < 0.001 | 0.001 |
| SST spread along 5° bands (K) | 2.15 | 0.99 | −1.16 | −1.8 … −0.7 | < 0.001 | 0.001 |
| \|Jul−Jan\| interior lowland < 500 m at 40–60° (K) | 31.6 | 30.9 | −0.8 | −10.4 … +9.9 | 0.60 | 1 |
| global mean T (°C) | 24.18 | 24.43 | +0.25 | −2.2 … +2.1 | 0.36 | 1 |
| permanent ice (% of surface) | 0.25 | 0.14 | −0.11 | −1.1 … +0.3 | 0.27 | 1 |
| snow cover north, January (%) | 15.8 | 8.1 | −7.7 | −40 … +17 | 0.053 | 0.68 |
| pCO₂ (bar) | 1.11 | 1.17 | +0.06 | −0.23 … +0.45 | 0.21 | 1 |
| degassing (Tmol/yr) | 14.7 | 13.7 | −1.0 | −3.4 … +4.5 | 0.11 | 1 |
| land weathering sink (Tmol/yr) | 2.64 | 2.35 | −0.29 | −1.5 … +1.8 | 0.22 | 1 |
| weathering intensity | 0.43 | 0.55 | +0.12 | −0.05 … +0.45 | 0.001 | 0.023 |
| precipitation, tropical land / all land (m/yr) | 0.86 / 0.77 | 0.96 / 0.83 | +0.10 / +0.07 | | 0.19 / 0.17 | 1 |
| Köppen A (% of land) | 15.4 | 21.1 | +5.7 | −2.2 … +23 | 0.002 | 0.032 |
| Köppen B / C / D / E | 40.6 / 15.2 / 25.4 / 3.4 | 45.9 / 11.5 / 19.4 / 2.1 | +5.2 / −3.7 / −6.0 / −1.3 | ±10 … 30 | 0.11 / 0.035 / 0.031 / 0.18 | ≥ 0.47 |

**Robust effects:**

- **The tropical seasonal range is halved.** It falls in all 16 seeds.
- **The sea surface along a band evens out.** It also changes in all 16 seeds.
- **More land has A climates.**
- **Weathering intensity rises**, as warmer tropical land should make it.

**What stays within the noise:** pCO₂, the land sink and the global mean temperature. The carbon
cycle balances its sinks against degassing, so a higher intensity does not show up as a
measurable CO₂ drop over 16 loosely paired seeds.

**Suggestive but not significant:** fewer C and D climates and less northern winter snow. These
fit milder subtropics and mid-latitudes (section 4).

## 4. Fixed geography: the direct climate effect

To remove the geographic noise, the probe reruns the temperature model on main's cell dumps at
500 and 1000 Myr (seeds 0–7). It takes each seed's forcing and aerosol sources and runs once with
`tropical_coupling = 0` and once with 13 ([probe-coupling.diff](probe-coupling.diff),
[probe.sh](probe.sh), [probe_sum.py](probe_sum.py); output [probe-runs.txt](probe-runs.txt)).

With k = 0 it reproduces the dumped temperatures to 0.0–0.3 K: tropical sea +0.03 K, tropical
lowland +0.1 K, mid-latitude land 0.1–0.4 K. (The first write-up reported a ~2.5 K offset. That
came from a bug: the first design's latent coupling of lakes and sea stayed on at k = 0, and the
probe's "dumped gap" used the wrong sea.) Means of the 8 seeds, k = 0 → 13:

| metric | 1000 Myr | 500 Myr |
|---|---|---|
| gap (lowland < 300 m) | −12.5 → −3.3 K | −11.5 → −3.2 K |
| coast / inland | −8.1 → −2.5 / −13.5 → −3.5 K | −7.8 → −2.5 / −12.4 → −3.4 K |
| \|Jul−Jan\|, lowland < 300 m at 10–25° | 11.0 → 6.5 K (lowest seed 4.4) | 11.0 → 6.3 K (lowest 5.3) |
| warmest − coldest month, lowland < 500 m at 10–25° | 12.3 → 7.0 K | 11.5 → 6.5 K |
| warmest − coldest month, lowland < 500 m at 25–40° | 23.0 → 20.5 K | 18.7 → 16.6 K |
| warmest − coldest month, interior lowland at 40–60° | 32.6 → 32.3 K (−0.37; all seeds −0.07 … −0.64) | 29.0 → 28.8 K (−0.27) |
| annual mean, lowland 25–40° | +2.3 K | +2.2 K |
| annual mean, interior lowland 40–60° | +0.6 K | +0.5 K |
| land share with coldest month ≥ 18 °C (A temperature) | 0.21 → 0.41 | 0.29 → 0.51 |
| land share with coldest month < −3 °C (D/E) | 0.34 → 0.31 | 0.21 → 0.20 |
| SST spread along 5° bands | 2.19 → 0.96 K | 2.26 → 0.99 K |
| global mean | −0.17 K | −0.09 K |
| heat moved into land (global mean) | 2.6 W/m² | 2.4 W/m² |
| coupling residual (global sum) | < 1e-13 W/m² | < 1e-13 W/m² |

**The coupled belt in the evaluated window.** At 500–1000 Myr the day is 14.5–15.7 h, and the
Hadley edge (#255) lies at 23.3–24.3°. The coupling is therefore at full strength to ~19–20° and
zero from ~29–30°. (At today's 24 h day the band runs from 25° to 35°.)

**Continental climates outside the tropics** (the criterion was set before the runs):

- The interior lowland at 40–60° changes its seasonal range by −0.3 to −0.4 K (under 1 K), and
  the cold-winter (D/E) land share by −0.01 to −0.03. **Met.**
- These latitudes are outside the coupling. The +0.5–0.6 K annual warming there is indirect,
  likely because warmer subtropical land raises the band means and the meridional transport
  carries more heat poleward (not isolated).

**The subtropics (25–40°):**

- They warm by ~2 K in the annual mean, and their seasonal range drops by 2–2.5 K.
- They lie partly in the fade-out zone, and partly beyond it, where they warm indirectly.
- The share of land with a tropical temperature (coldest month ≥ 18 °C) grows by ~0.2. That
  explains the Köppen A gain in the runs.

**The tropical seasonal cycle is about halved.** This is the main cost:

- Earth's tropical land at 10–25° has 3–5 K in humid regions and 10–20 K in dry interiors
  (Sahara, Arabia, central Australia).
- A barren planet's land is all dry, so 6–7 K is **below** the plausible range for it. One probe
  case (seed 2, 1000 Myr) is at 4.4 K, under the 5 K flag set before the runs.
- The cause is that the band's air has the small seasonal cycle of a sea-dominated band. (The air
  is taken from the sea surface of the current substep, not a yearly mean; the tropical sea's
  summer − winter difference is only ~1.3 K, the lowland's 7.0 K; see
  [seasonal-air.md](seasonal-air.md).) Real
  monsoon and desert continents heat the air above them in summer (heat lows, the warm upper
  troposphere of monsoons). The coupling has no air of its own and cannot do that.

**The SST spread along a band halves** even at fixed geography. On main most of that spread is
cold sea beside bright, cold land: coarse cells that are mostly land carry an ocean column that
the in-cell exchange and the local diffusion tie to their land. This is a grid effect of the
440 km temperature cells (#64). The spread is 2.1 K overall but only 1.1 K more than 1000 km from
land. With warmer land, that coastal chill disappears. Far from land the spread still drops by
about a third (1.06 → 0.73 K in the runs; the reviewer found 0.71 → 0.40 K at |lat| < 15° in 1°
bins, seeds 0–3). The coupling itself shifts the open sea only uniformly along a band, and the
runs diverge geographically, so the cause is not isolated (candidates: the local diffusion, the
gyres' response to the changed band temperatures). The model has no upwelling cold tongues to
begin with.

## 5. Conservation and code

**The exchange:**

- Land gets `k_land (T_air − T)` with k_land = 13 W/m²/K. Lakes get
  `(13 + 18,000 · dq_s/dT · open share) (T_air − T)`.
- `T_air` is the band's sea, weighted by the cells' taper weight.
- Every surface of a coupled cell then gives `w · (band gain) / Σw`. That makes the exchange
  zero-sum by construction.
- The fluxes are computed from the temperatures at the start of the substep and enter each
  surface as a fixed heat input.
- **Stability:** land k·dt/C ≈ 0.21; lakes are at least as stable; an ice lake surface is damped
  by the local diffusion (≥ 22 W/m²/K) plus the ice conductance.

**Tests:**

- `tropical_coupling_sums_to_zero_along_every_band`: random inputs, zero-sum to 1e-12 relative;
  the sea gets only the uniform share.
- `the_tropical_coupling_keeps_the_heat_of_every_band`: the model with sunlight, OLR and every
  other transport off. The heat of the land, ocean and lake columns of every band stays fixed to
  1e-9 while a hot tropical continent with a lake cools. The ice branch books
  `forcing − damping·T` in full (checked by reading). It is not in the test, because without the
  other damping terms the explicit flux into thick ice would oscillate.
- `tropical_coupling_follows_the_hadley_cell`: the weight is ½ exactly at `30° (Ω/Ω₀)^(−1/2)` for
  days of 8–40 h. At 13.2 h it is full to 18.5° and zero from 27.9°.
- `tropical_land_warms_towards_the_sea_of_its_latitude`: on a test planet with a continent
  from 20°S to 20°N over a third of the longitudes, the bright land goes from below −8 K to above
  −7 K, by more than 4 K. It keeps a seasonal cycle, and k = 0 moves no heat.
- `tropical_coupling_leaves_continental_climates_alone`: a 40–70° continent's interior changes
  by < 1 K in range and annual mean.

**In the runs:** the logged residual (`tropical band coupling (#65) into land … W/m², residual …`)
is ~1e-14 W/m² every step, against 2–3 W/m² moved into land. That log line checks the formula.
The model-level test above checks the booking into the surfaces.

**For #265:**

- The coupling is one internal transport that sums to zero.
- Two leaks are not new: the ice-thickness cap, and the in-cell exchange and local diffusion,
  which are implicit and not exactly zero-sum.
- The equal-area weighting of coarse cells (real areas differ by ~±10%) is the model's
  convention, and the tracker must use the same.

## 6. Not done / caveats

- **No modern-biosphere regression check:** the modern preset was removed in #245.
- **The gap misses the ±3 K criterion by ~0.4 K:** −3.4 K overall, −3.6 K inland.
- **Tropical seasons are too small for a dry planet.** Smaller tropical seasons come with any
  coupling to an air that follows the sea (whose seasonal cycle is small), rather than air that
  the land heats in summer; a smaller k would ease it, but widen the gap
  (k = 8: 8.3 K range, −4.4 K gap).
- **Earth's 1-bar values:** air density, c_p and the bulk coefficients are Earth's, as are A, B
  and the land heat capacity. The barren planet's dense CO₂ atmosphere would couple more
  strongly.
- **No separate surface latent flux** in the energy balance. This is not what leaves the
  remaining gap open: land evaporation would cool land and widen the gap, and is weak on a barren
  planet. Candidate causes of the remainder (albedo deficit against a finite exchange, advective
  warming, land albedo) are discussed in [seasonal-air.md](seasonal-air.md).
