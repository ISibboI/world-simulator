# #257 Deep ocean box model: independent review of the implementation and results

Reviewed: plan.md (with the post-review changes), review-plan.md, results.md and its tables,
`git diff 220da09..HEAD -- src` (deep_ocean.rs, planet.rs `update_carbon`, carbon.rs, main.rs,
viewer), and the raw logs in `agent-scratch/runs/{main,branch,main24,branch24}` (re-ran
analyse.py and my own parsers of the per-step `deep ocean:` lines; nothing built or simulated).

## Verdict

**Ready for a PR once results.md's rotation explanation and three numbers are corrected**
(must-fix 1–3, all text). There are no blocking code bugs. The physics is sound, the numbers in the
tables match the raw data, and the headline result holds: most of #255's rotation effect on CO₂
goes away.

## 1. Code

Correct as far as I can check:

- 1/3 law: `ψ³ = C g' κ² A²/f` gives `ψ = ψ_ref (A/A_ref)^(2/3) (Σ/Σ_ref)^(1/3)`. The reference
  sums both hemispheres. Sv is converted to m³/s in `H = κA/ψ` (1e-4 · 3.6e14 / 2e7 = 1800 m ✓).
- `lower_half_profile_mean`: I re-derived the closed form and the series `¼ − r/12` (both ✓). The
  unit test checks continuity at the switch.
- EOS: the density maximum of the simplified Vallis EOS is at 10 − α₀/β* = −6.7 °C, below the
  floor, so density is monotonic over the range used ✓.
- Determinism: `cbrt`, `exp`, `sin` and `asin` go through `crate::math`. Everything else is
  `powi`, `to_radians`/`to_degrees` (multiplications), min/max and sequential folds ✓.
- Edge cases: no ocean gives `None` and 0 °C. A hemisphere without ocean poleward of the Hadley
  edge forms no water. Without contrast H = ∞, G = ¼ and T_B = the coldest water. The source
  filter uses buoyancy > 0, so a NaN formation never enters ✓.
- Carbon: the sensitivity multiplies the predicted warming consistently in `sinks` and in
  `law_seafloor_uptake`, and the "now" uptake (warming 0) is unchanged ✓. Carbonate precipitation
  reads the box temperature through `CarbonState::deep_water_temperature` ✓. The UI is one output
  row with no new inputs, so the touch/phone layout rules are unaffected ✓.

Small points (suggestions):

- **Fallback region differs from its doc.** The code uses
  `edges = front.min(poleward − 10°).max(hadley)`. So whenever the hemisphere's most poleward
  ocean lies between the front and front + 10°, the region also extends *equatorward* of the
  front. The docs say this happens only "without ocean there". Either use
  `if poleward > front { front } else { … }` or reword the doc. On this planet it rarely matters
  (polar ocean usually reaches > 80°).
- **ψ_h does not depend on the size of the formation region.** A hemisphere whose region is 0.9%
  of the ocean sinks as much as one with 11.6% (e.g. branch, t = 529 Myr: 9.9 / 10.2 Sv). Formation
  areas below 2% occur in 202 of 8000 branch steps and 450 of 8000 branch24 steps (minimum 0.1%).
  T_D is not affected much (T_B is the coldest source, and the split only matters through the
  total ψ). Still, it belongs in the caveats.
- Stale wording: the `hemispheres` test doc says "mixes the hemispheres by their sinking" (now
  the coldest source). The `sensitivity` doc says "~0.1" at freezing, while the runs show 0.3–0.5
  (area-mean source, as results.md explains).
- "Ocean" is `elevation < 0`, which includes closed depressions below sea level (as the old
  diagnostic did). `SurfaceWater`'s ocean mask would be cleaner. This predates the PR; low
  priority.

## 2. Numbers versus raw data

I recomputed with analyse.py and my own parser. These all match within rounding: the deep-ocean
table (all 4 windows × 8 columns), the start values (11.7 °C, 26.6 Sv), the climate/carbon table,
the pCO₂ paired differences, the fixed-24 h differences (+1.3…+2.0 K, +0.1…+0.5 bar), the
rotation ratios (main 1.57/1.92/1.80/1.91, branch 1.29/1.33/1.18/1.14 with the stated [min, max]),
and the rotation deltas (ψ, H, T_L, source, T_D, global T). Closure ≤ 9.9e-14 ✓.

Three numbers are wrong:

- **Mean depth** "~4.1–4.3 km": the window means are 4.3 → 4.8 km, the full range 3.9–5.6 km. D
  grows as the ocean area shrinks (4.7 → 4.0 × 10¹⁴ m²), which lowers G a little.
- **Ice** "max 6% in a seed": that is the largest per-seed *window mean* (6.4%). The largest
  snapshot is **10.1%** (branch seed 0, 720 Myr, global 15.1 °C, pCO₂ 0.25 bar). That is still no
  snowball, but it is the coldest excursion in either set (main: 6.8%).
- **Formation regions "7–9% of the ocean"** are means; the range is 0.1–12% (see above).

## 3. Do the conclusions follow?

**"A fifth to a half of #255's effect remains"**: approximately. The CO₂ excess ratios are
0.29/0.57 = 0.51, 0.33/0.92 = 0.36, 0.18/0.80 = 0.23 and 0.14/0.91 = **0.15**, so "a sixth to a
half" is accurate. The 600–1000 Myr window is noisy: per-seed ratios run from 0.65 (seed 0, the
ice excursion) to 1.44.

**The explanation is not supported as written (must-fix 1).** results.md says the weaker ψ,
deeper thermocline and warmer T_L "together offset most of the colder polar formation water". It
also says there is no sign flip because "the formation water is mostly above freezing in the area
mean". I decomposed ΔT_D (history − fixed 24 h, branch, per-step lines, per seed) as
`(1−G)ΔT_B + G ΔT_L + (T_L−T_B) ΔG`:

| window | ΔT_D | source term | T_L term | thermocline (G) term |
|---|---:|---:|---:|---:|
| 20–100 | −1.41 | −2.06 | +0.32 | +0.33 |
| 100–300 | −0.47 | −1.10 | +0.30 | +0.33 |
| 300–600 | −0.47 | −1.05 | +0.25 | +0.33 |
| 600–1000 | −0.72 | −1.13 | +0.18 | +0.24 |

- The mixing terms offset 0.4–0.65 K, i.e. 30–60% of the source cooling. That is real but not
  "most".
- The main reason is that **the source itself cools much less than the old diagnostic did**:
  −1.1 K after 100 Myr. The old diagnostic in the *same* runs cools by −3.6 to −4.2 K.
- That comes from the source definition:
  - **Saturation at the freezing floor.** Late-winter water is used, and a sensitivity of 0.33
    with G ≈ 0.09 means only ~25–30% of the formation cells still respond, so ~70% sit at −1.8 °C
    in winter. "Mostly above freezing" holds only for the area mean (−0.8 °C), not for the cells.
  - **The formation region moves with the front**: 56° at 13.2 h versus 60° at 24 h, which adds a
    warmer band.
- Please rewrite the "Why" paragraph with this decomposition. The cleanest single statement is:
  in the same climate, the box model's bottom water responds to rotation 3–8× less than the old
  diagnostic (−0.5…−1.5 K versus −3.6…−4.2 K). The main-vs-branch comparison of ΔT_D (−1.4…−2.3
  versus −0.5…−1.5 K) is muddied, because each run's CO₂ feedback partly cancels its own cooling.

**Branch colder than main with the tidal history but warmer with 24 h (must-fix 2, one
sentence).** results.md reports both signs but not why. With the tidal history, the box T_D is
warmer than the old diagnostic would be in that climate. That means faster seafloor uptake, lower
pCO₂ and a colder planet. With 24 h it is the other way round (box 2.2–3.4 °C versus the same-run
diagnostic 4.1–5.5 °C). So the sign of the climate change is not a robust property of the model;
the reader needs this to interpret "−0.4 to −1.3 K".

**Overturning trend (must-fix 3, small).** The decline from 26.6 to 21 Sv is attributed only to the
thermal expansion falling with temperature. The ocean area shrinks 4.69 → 4.04 × 10¹⁴ m² over the
run, and (A ratio)^(2/3) = 0.906 is about 40% of the 22% decline. Mention both.

## 4. Plausibility

- **~12 °C early bottom water** (T_L 39 °C, winter formation water 9 °C, G 0.09): plausible for a
  hot, high-CO₂ Earth-like planet. Reconstructions of Cretaceous/Eocene deep water give 10–15 °C
  under tropical SSTs of 30–35 °C. **1.7 °C later** (source −0.8 °C, T_L 27 °C) is a modern-like
  value ✓.
- **21–27 Sv**: in Earth's range, but mostly by construction (calibrated to 20 Sv). Part of the
  excess is the A^(2/3) area factor (1.2× at 4.7 × 10¹⁴ m²). The single-basin area scaling across
  a multi-basin ocean is an assumption worth one caveat line (the basin width hides in C). The N/S
  split is ~50/50 almost always, because Δρ is dominated by the warm T_L, so the split carries
  little information.
- **∂T_D/∂T = 0.8–0.97 early, 0.33–0.5 later**: plausible. In warm climates deep and surface
  temperatures change about 1:1 (e.g. Hansen et al. 2013 for the Cenozoic). In near-freezing
  regimes the deep ocean is damped. The values drop to 0.01 in some steps, which effectively
  switches off the temperature feedback of the seafloor sink in the implicit step. That is
  consistent with the model but worth noting.

## 5. Missing caveats (suggestions)

- **Uniform-warming sensitivity**: ∂T_D/∂T assumes uniform surface warming. Polar amplification
  would make the formation water respond more (where above freezing), so the sensitivity is
  probably a lower bound.
- **Formation-area independence of ψ_h**, and that the 1/3 law with A^(2/3) assumes one basin (see
  above).
- **No decomposition of the remaining pCO₂ excess**: the residual rotation effect (+14–33%) also
  contains land-weathering changes (land sink +0.3–0.45 Tmol/yr with the history). Not all of it is
  the bottom water.
- **Runtime wording**: `solve` runs the equilibrium three times (±0.5 K), each with ~10 passes over
  the ocean cells. That is still negligible; "three passes" understates it. The GitHub runtimes are
  noise either way.

## Must-fix (all in results.md)

1. Rewrite the rotation "Why" paragraph:
   - give the ΔT_D decomposition above;
   - name floor saturation and the winter source definition as the main reason the source cools
     only ~1.1 K versus the old diagnostic's ~4 K in the same runs, with the T_L and thermocline
     terms as a secondary 30–60% offset;
   - correct "mostly above freezing" (true only for the area mean).
   Say "a sixth to a half" (0.15–0.51).
2. Explain the opposite signs of the climate change (history versus 24 h) by the box T_D lying
   above versus below the old diagnostic.
3. Correct the numbers: mean depth 4.3–4.8 km (range 3.9–5.6); ice peak 10.1% (seed 0, 720 Myr;
   6.4% window mean); formation share 0.1–12% (mean 8–9%). Add the ocean-area shrinkage to the ψ
   trend.

## Suggestions

- Code: make the fallback-region logic match its doc. Update the stale `hemispheres`-test and
  `sensitivity` doc wording. Optionally use the ocean mask instead of `elevation < 0`.
- Caveats: ψ_h independent of formation area; single-basin A^(2/3); uniform-warming sensitivity
  (lower bound); land-weathering share of the residual rotation effect; κ/ψ_ref/D not swept.
- Optional later work: weight ψ_h by the zonal width of the formation region, or by the length of
  its coastline/ice edge.
