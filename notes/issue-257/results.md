# #257 Deep ocean box model: results

Plan: [plan.md](plan.md) (with the changes after the review at its end), review:
[review-plan.md](review-plan.md), independent evaluation of these results:
[review-results.md](review-results.md). Code: `src/deep_ocean.rs` (box model, unit tests),
`planet.rs` (`update_carbon`: inputs, per-step log line), `carbon.rs` (params, sensitivity in the
implicit step), `main.rs` (snapshot log), `viewer/global.rs` ("Deep ocean" row).

## What the model does (short)

- Formation regions per hemisphere (always poleward of the Hadley edge): the ocean poleward of the
  polar front (Earth's 60° through #255's rotation mapping: 56° at 13.2 h) plus the ocean with
  winter sea ice. Their temperature: the area mean of each cell's coldest-month water
  temperature, `max(T, −1.8 °C)`.
- Low-latitude box: the rest of the ocean, annual-mean SST `T_L`.
- Overturning `ψ = ψ_ref (A/A_ref)^(2/3) (Σ_h g'_h/f_h ÷ reference)^(1/3)` (thermal wind plus an
  advective–diffusive thermocline, the 1/3 law), nonlinear equation of state (Vallis), calibrated
  to 20 Sv for an Earth-like reference (T_L 21 °C, formation at freezing at 70°, 24 h).
- Bottom water = mean over the lower half of the column of Munk's profile between the densest
  sinking formation water (bottom) and `T_L` (top), thermocline `H = κA/ψ`, `κ = 1e-4 m²/s`.
  Earth-like reference: 0.7 °C. Floor −1.8 °C kept.
- The carbon cycle's implicit step now applies the predicted warming to the bottom water times
  the box model's own `∂T_D/∂T_surface` (0.3–1, see below) instead of 1.

## Evaluation (barren default, 8 seeds × 1000 Myr, paired against main 220da09 with #255)

Raw tables: [full.txt](full.txt) (branch vs main, tidal day history), [fixed24.txt](fixed24.txt)
(both with `--set temperature.day_length=24`), [rotation-main.txt](rotation-main.txt),
[rotation-branch.txt](rotation-branch.txt) (history − fixed 24 h on each). Script:
[analyse.py](analyse.py) (#255's, plus the bottom water and the per-step `deep ocean:` line).
Means over seeds per time window; differences branch − main with [min, max] over seeds.

### Deep ocean over time (branch)

| window (Myr) | bottom water (box) | old diagnostic, same run | main's bottom water | overturning | formation water (densest) | T_L | thermocline | ∂T_D/∂T |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 20–100 | 6.6 °C | 6.8 °C | 6.7 °C | 24.1 Sv | 3.8 °C | 33.4 °C | 1860 m | 0.79 |
| 100–300 | 2.9 °C | 2.0 °C | 2.5 °C | 21.8 Sv | 0.2 °C | 28.4 °C | 1950 m | 0.49 |
| 300–600 | 1.7 °C | −0.05 °C | 1.3 °C | 20.9 Sv | −0.8 °C | 27.1 °C | 1940 m | 0.33 |
| 600–1000 | 1.7 °C | 0.1 °C | 1.6 °C | 21.3 Sv | −0.8 °C | 26.8 °C | 1920 m | 0.35 |

(At the start, 7.3 bar and 34 °C: ~12 °C bottom water, 27 Sv.) The "old diagnostic" values are
unfloored (the carbon cycle floored them at −1.8 °C). The box model's bottom water stays 1.5–2 K
above the old diagnostic once the polar winter reaches the freezing point: the profile mixes ~10%
of the warm low-latitude water down (Munk), so it does not saturate at the floor. In the warm
early phase both agree within 0.2 K by coincidence (winter instead of annual-mean water, poleward
of 60° instead of 55°, is colder by ~3 K; the mixing adds ~3 K). The overturning (21–27 Sv) is in
Earth's range, largely by construction (calibrated to 20 Sv; the ocean, 4.0–4.9 × 10¹⁴ m², is
larger than Earth's, ×~1.2). It weakens from 26.6 to 21 Sv as the planet cools: ~40% of that from
the shrinking ocean area (4.69 → 4.04 × 10¹⁴ m², ψ ∝ A^(2/3)), the rest from the smaller density
contrast (the thermal expansion falls with the temperature).

### Climate and carbon (branch vs main, day history)

| window | pCO₂ main / branch (bar) | global °C (Δ) | equator Δ | poles Δ | perm. ice main / branch | land sink main / branch | seafloor sink main / branch (Tmol/yr) |
|---|---|---|---:|---:|---|---|---|
| 20–100 | 3.23 / 3.28 | 27.9 / 28.0 (+0.1) | +0.1 | +0.1 | 0.03 / 0.01% | 2.27 / 2.30 | 23.4 / 23.5 |
| 100–300 | 1.47 / 1.33 | 22.8 / 22.4 (−0.4) | −0.3 | −0.4 | 1.5 / 2.2% | 2.53 / 2.50 | 12.7 / 12.6 |
| 300–600 | 0.99 / 0.82 | 21.2 / 20.0 (−1.3) | −1.4 | −1.5 | 2.9 / 4.7% | 2.58 / 2.48 | 9.7 / 9.5 |
| 600–1000 | 0.74 / 0.56 | 20.9 / 20.3 (−0.6) | −0.9 | −1.0 | 2.8 / 3.9% | 2.65 / 2.31 | 8.0 / 7.2 |

pCO₂ paired differences: −0.14 [−0.25, −0.01], −0.17 [−0.33, −0.06], −0.18 [−0.54, +0.02] bar
after 100 Myr (10–25% lower), global −0.4 to −1.3 K, ±1–3 K per seed. Ice +0.7 to +1.8% of the
surface (more winter sea ice under the colder poles; no snowball tendency: window means at most
6% in a seed, the single highest snapshot 10.1% in seed 0 at 720 Myr, global 15 °C).
With a fixed 24 h day the branch is instead **warmer** than main (+1.3 to +2.0 K, pCO₂ +0.1 to
+0.5 bar, ice −0.1 to −1.2%), see [fixed24.txt](fixed24.txt): there the old diagnostic was the
warmer one (3–4 °C vs 2.2–3.4 °C).

Why the sign differs: with the tidal history the box model's bottom water is *warmer* than the
old diagnostic would be in the same climate (it does not fall to the freezing floor), so the
seafloor sink is faster, pCO₂ lower and the planet colder; with 24 h the polar annual-mean SST is
warmer (4.1–5.5 °C in the same runs) and the box model's bottom water (2.2–3.4 °C) is the colder
one. The sign of the change against main is therefore not a robust property; what is robust is
the much weaker rotation dependence (next section).

### Rotation sensitivity (how much of #255's effect remains)

pCO₂ with the tidal day history (13.2 → 15.7 h) over pCO₂ with a fixed 24 h day, mean [min, max]
of the per-seed ratios:

| window | main (old diagnostic) | branch (box model) |
|---|---|---|
| 20–100 | 1.57 [1.47, 1.64] | 1.29 [1.26, 1.36] |
| 100–300 | 1.92 [1.73, 2.12] | 1.33 [1.19, 1.45] |
| 300–600 | 1.80 [1.60, 2.00] | 1.18 [1.02, 1.35] |
| 600–1000 | 1.91 [1.41, 2.74] | 1.14 [0.65, 1.44] |

The CO₂ excess falls from +57…+92% to +14…+33%: **about a sixth to a half of #255's effect
remains** (0.15–0.51 of it; half early, a sixth to a fifth after 300 Myr). The global warming from the rotation falls from
+2.7…+3.5 K to +0.1…+1.7 K; the equator–pole gradient effect itself (+10 K) is unchanged.
Why (decomposition of the branch's bottom-water change, history − 24 h, per seed from the
per-step lines, `ΔT_D = (1−G)ΔT_B + G ΔT_L + (T_L−T_B)ΔG`; from the independent evaluation):

| window | ΔT_D | source term | low-latitude term | thermocline term |
|---|---:|---:|---:|---:|
| 20–100 | −1.41 K | −2.06 | +0.32 | +0.33 |
| 100–300 | −0.47 K | −1.10 | +0.30 | +0.33 |
| 300–600 | −0.47 K | −1.05 | +0.25 | +0.33 |
| 600–1000 | −0.72 K | −1.13 | +0.18 | +0.24 |

- The main reason is that **the formation water itself cools much less than the old diagnostic**:
  ~1.1 K after 100 Myr, against 3.6–4.2 K for the annual-mean SST poleward of 55° in the same
  runs. Late-winter water is pinned at the freezing point in most formation cells (~70%, judging
  by the sensitivity of 0.33 with G ≈ 0.09; only the area mean, −0.8 °C, is above freezing), and
  the formation region moves equatorward with the polar front (56° at 13.2 h).
- The weaker overturning (−2 to −2.6 Sv, ψ ∝ f^(−1/3)), its deeper thermocline (+180–200 m) and the
  warmer low-latitude box (+2–3.5 K) offset 30–60% of that source cooling.
- In the same climate the box model's bottom water thus responds to rotation 3–8× less than the
  old diagnostic. The remaining CO₂ effect also includes the land weathering (land sink +0.2…+0.45
  Tmol/yr with the history). No sign flip (the review's possibility): the source cooling still
  outweighs the mixing terms.

### Closure and runtime

- Carbon closure residual ≤ 9e-14 of the reservoirs in every run (branch max 7.0e-14).
- Water: global precipitation equals evaporation (clipped < 0.01%); water lost to space after
  1000 Myr 2.56–2.82 × 10¹⁷ kg (main 2.35–2.58; the slightly colder branch has more ice but
  warmer tropics in some seeds; same order as #255's 2.45–2.63).
- Runtime unchanged (GitHub runners, 1000 Myr: branch 1061–1468 s, main 1199–1361 s; the box
  model is three passes over the ocean cells per step).

## Caveats

- **No salinity**: density from temperature only. Brine rejection only through formation water at
  the freezing point; a real ice-covered source would be denser (stronger, colder sinking).
- **Calibration**: one constant, ψ_ref = 20 Sv for the Earth-like reference (κ cancels in ψ). The
  deep temperature depends on κ and ψ_ref only through the thermocline `H ∝ κ/ψ_ref`, and on the ocean's
  mean depth `D` (here 4.3–4.8 km, range 3.9–5.6 km): a shallower ocean gives warmer bottom water (review: D =
  2.5 km → +1.4 K against 3.7 km). Not swept.
- **Top boundary** of the profile at the surface temperature of the low-latitude box (Munk's own
  upper boundary is the base of the thermocline), so the ~10% weight of `T_L` is a modelling
  choice; it is what keeps the bottom water off the freezing floor.
- **Formation temperature** is the area mean of the region's coldest months, not the single
  densest spot (convection is local); this makes the source warmer than −1.8 °C on average even
  with winter sea ice, and the sensitivity 0.3–0.5 rather than ~0.1.
- The sensitivity `∂T_D/∂T` is for a uniform surface warming; a polar-amplified warming would
  raise it, so it is a lower bound for the implicit step's prediction (equilibria unaffected).
- One basin: the area scaling `A^(2/3)` and the single upwelling region ignore basin geometry;
  each hemisphere's sinking does not depend on the size of its formation region (a region of 1%
  of the ocean sinks as much as one of 10% at the same density contrast).
- The bottom water is one number for the whole sea floor (as before); the seafloor depth of young
  crust is not used.
- Grid: the formation regions are 0.1–12% of the ocean per hemisphere (mean ~8%, a few hundred fine
  cells); the polar front mapping is #255's stretched three-cell table.
- History frames of older builds no longer decode (codec version 19, two new floats).
