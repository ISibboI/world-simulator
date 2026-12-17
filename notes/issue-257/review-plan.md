# #257 Deep ocean box model: independent plan review

Reviewer: independent, read-only (no builds or runs). Subject: [plan.md](plan.md), checked
against `planet.rs` (`update_carbon`, `deep_water_cells`), `carbon.rs` (`seafloor_uptake`,
`sinks`, `StepInput`, the implicit step's `warming`), `carbonate.rs` (`site`), `rotation.rs`,
`temperature.rs` (`TemperatureFields`), and the #208 phase-2 results and review.
Arithmetic was checked with a short script, kept outside the repository.

**Verdict: sound and a clear improvement over "annual SST poleward of 55°". Implement it after
the must-fix points below.** These are mostly undefined edge cases and one physics choice (how
the two sources set the bottom water). The arithmetic is correct. The main thing to tell
Sebastian up front: under faster rotation this model will probably make the abyss *warmer*, not
colder, once the polar winter water sits at the freezing point. So the rotation effect on pCO₂
may shrink, or even flip sign in the mid-run. That is a real prediction of the 1/3 law plus Munk,
not a bug, and the evaluation should test it explicitly.

## 1. Arithmetic (all correct)

| claim | check |
|---|---|
| α = α₀ + β*(T−10): 3.2e-4 at 25 °C, 0.5e-4 at −1.8 °C | 3.17e-4, 0.49e-4 ✓ |
| Δρ/ρ₀ (−1.8 vs 25 °C) | 4.9e-3; real seawater at S = 35 gives ≈ 4.7e-3 ✓ |
| ψ³ = C κ² A² Σ from ψ_h = C g′H²/f, H = κA/ψ | ✓ (C dimensionless if the basin aspect ratio is fixed) |
| ψ = ψ_ref (A/A_ref)^(2/3) (Σ/Σ_ref)^(1/3), κ drops out | ✓ |
| H_ref = κA/ψ = 1e-4 · 3.6e14 / 2e7 | 1.80 km ✓ (w = 5.6e-8 m/s ≈ 1.75 m/yr) |
| G(r): mean of (e^{rs}−1)/(e^r−1) over s ∈ [0, ½] | derivation ✓; G(0⁺) = 1/4 ✓ |
| G(3.7/1.8 = 2.056) | 0.1096 ✓ |
| T_D,ref = −1.8 + 26.8 · 0.1096 | 1.14 °C ✓ |
| Ω × 1.8 → ψ × 0.82, H × 1.22 | 0.822, 1.217 ✓ |

The quadratic EOS has its density maximum at T = 10 − α₀/β* = −6.7 °C. That is below T_f, so
ρ is monotonic over the allowed range and g′ ≥ 0 is safe. Worth a comment and a unit test.

Extrapolating the EOS to 45 °C gives α = 5.2e-4. Real seawater has ≈ 4e-4 at 40 °C, so the
linear α rise overstates the warm-planet Δρ by ~20–30%. Under the 1/3 power that is ≤ 10% in ψ:
acceptable, but note it as a caveat.

## 2. Physics of the boxes and the profile

**2.1 Bottom water as a ψ-weighted source mix (should fix; physics).** The abyss is filled by the
*densest* source, and lighter sources spread above it (AABW under NADW). A ψ-weighted mean T_B is
a fair mid-depth value, but it is warm-biased for the seafloor whenever the sources differ.

- The nonlinear EOS makes this worse. α is tiny near freezing, so g′ hardly separates a −1.8 °C
  source from a +5 °C one: with T_L = 25 the weights are 0.53 / 0.47, giving T_B ≈ +1.4 °C.
  Physically the abyss would be near −1.8.
- The case is common in this model: one pole land-covered (the fallback region), or one
  hemisphere iced and the other not.
- Proposal: keep ψ = Σψ_h for H. Set the bottom boundary T(−D) to the densest source's
  temperature. Optionally, set the lower-half mean from a two-layer stack in which each source
  fills a share ψ_h/ψ of the column from the bottom up, densest first.
- This is not tuning, and it is a few lines of code.

**2.2 Top boundary T(0) = T_L at the surface (suggestion; know what it implies).** Munk (1966)
fits the profile only *below* the wind-driven thermocline (~1–4 km). His upper boundary is
≈ 5 °C at ~1 km, not the tropical SST. With T_L at z = 0 and H = 1.8 km, the reference profile
gives 12 °C at 1 km and 17.5 °C at 500 m (Earth: ~5 and ~8–10 °C). The deep value 1.1 °C comes
out right because both choices are calibrated together.

The consequence that matters is the coupling ∂T_D/∂T_L = G ≈ 0.11 (0.096 on the warm early
planet). That coupling is what will carry the rotation signal (§4). A physically tighter
alternative would put the top of the abyssal profile at the base of the ventilated thermocline.
Its temperature there is roughly the winter SST at the poleward edge of the subtropical gyres,
~40–45° on Earth (Luyten–Pedlosky–Stommel). Then T_L would drop out of the deep water except
through ψ.

I do not insist. But the plan should say that the T_L weight is a modelling choice, and
results.md should report ∂T_D/∂T_L.

**2.3 Definition of T_L follows the Hadley edge (should fix, or justify).** The water that
upwells mixes with the whole warm-water sphere, which reaches the subtropical-gyre subduction
latitudes, not only the Hadley band. With the band shrinking from 30° to 22° at 13.2 h, T_L
rises by construction. #208's equator was +4.6 K at the start, and the band mean moves further
toward the equator. That adds to the warm-abyss effect of §4.

- Simpler and less rotation-artefact-prone: T_L = area mean of all ocean outside the formation
  regions, or ocean equatorward of the polar front.
- At minimum, log T_L for both definitions in the rotation comparison.

**2.4 "Mean over the lower half of the column" (acceptable; small suggestion).** Off-axis
alteration happens on 0–20 Myr crust at ~2.5–3.5 km depth, i.e. ~0.7–0.95 D on Earth. The
lower-half mean (0.5–1.0 D) is a reasonable proxy. In the reference it gives 1.14 °C, and the
profile at 0.7 D (2.6 km) gives 1.5 °C: a ~0.4 K difference, ~×1.2 in the 92 kJ/mol Arrhenius
factor.

Fine as is. Better, if cheap: evaluate T at the mean depth of young crust (from the tectonics'
age–depth), clamped to [0, D].

**2.5 Mean depth D is a large lever (must report).** With everything else at the reference,
D = 2.5 km gives T_D = 2.15 °C and D = 4.5 km gives 0.58 °C. That is as large as the whole
rotation signal. D changes over the run (continental growth, ocean volume, ~110 km hypsometry,
shelves counted in the mean).

- Log D every step (planned).
- Show its trajectory in the evaluation.
- Consider defining D and A over the deep ocean (e.g. cells deeper than ~1 km). Upwelling
  through the thermocline happens over the open ocean, not the shelves. Using all ocean cells
  makes A larger and D smaller than "the abyss" when shelves are extensive.

**2.6 Formation temperature as an area mean of the winter month (suggestion).** Deep water forms
in the coldest, densest spots (ice edges, marginal seas). An area mean over everything poleward
of the front (56° at 13.2 h, so a larger and warmer region than 60°) is warm-biased, and it is
biased differently at different rotation rates.

- Option: density-weighted mean, or the mean of the coldest/densest third of the region's area.
- "Coldest month" is the coldest of 12 monthly means (`TemperatureFields::monthly`). Good: this
  is late winter, not a season.

**2.7 Missing physics (caveats, no action).**

- No salinity. A warm, ice-free world could form warm saline bottom water in evaporative
  low-latitude basins (Cretaceous hypothesis); the model cannot.
- Brine is included only via T_f (the plan says so).
- The 1/3 law ignores the Southern-Ocean wind-driven pathway (Gnanadesikan 1999's other terms)
  and the mixing-energy constraint (Munk & Wunsch 1998). With ψ_ref fixed, it amounts to "ψ
  scales weakly with Δρ, A and Ω", which is fine for an Earth-like planet.

## 3. Edge cases the plan leaves undefined (must fix)

1. **No ocean equatorward of the Hadley edge** (equatorial supercontinent, or a narrow band at
   22°): T_L is undefined. Define a fallback, e.g. the warmest X% of the ocean area, or all
   ocean outside the formation regions.
2. **Overlap of the fallback formation region with L.** If a hemisphere's most poleward ocean
   cell is at 25°, "within 10°" (15–25°) overlaps L (< 22°). Make the regions disjoint, with a
   rule for which region wins.
3. **A hemisphere with no ocean at all:** that ψ_h = 0, and T_H must not be NaN. Same if neither
   hemisphere has formation water.
4. **Σ = 0 (no positive g′ anywhere):** T_B = Σψ_h T_H,h / ψ is 0/0. Define it (e.g. the
   area-weighted mean of the T_H, or the densest per §2.1). The plan defines G = 1/4 for this
   case but not T_B.
5. **Numerics of G:** r = 0 (H = ∞) divides by zero, and for r ≲ 1e-4 the expression cancels
   catastrophically. Use a series (G ≈ 1/4 − r/32 + …) for small r. Large r is fine with e^{−r}.
   Unit-test r → 0, r = 2.056 and r = 50.
6. **Step-to-step jumps:** region membership switches discretely (ice cover > ½, latitude
   thresholds, the fallback's "most poleward ocean cell"). T_D and therefore pCO₂ can jitter.
   Either smooth the membership (e.g. weight by ice cover) or measure the jitter in the
   evaluation.
7. **`--no-carbon-cycle` is not climate-neutral:** `carbonate::distribute` still reads the
   carbon state's bottom water. Fine, but don't use such a run as a "nothing changes" control.

## 4. Likely effects: pCO₂ and rotation (prediction for the evaluation)

**Present-like mid-run at 24 h (main, 300–1000 Myr).** Annual polar SST is −2.1 °C, equator
26–28 °C. Winter formation water is at T_f, so T_D ≈ 1.1–1.5 °C against the old diagnostic's
~3.1 °C.

- −2 K at 92 kJ/mol multiplies the kinetic uptake by ≈ 0.75. The cap damps this to perhaps
  ×0.85.
- With the CO₂ exponent of 0.23 plus the CO₂-rising cap, equilibrium pCO₂ must rise by roughly
  ×1.5–2.5. For comparison, #208's branch had bottom water 1.2 vs 3.1 °C and pCO₂ ×1.6.

**The seafloor thermostat weakens.** When the formation water is pinned at T_f, the only route
from surface temperature to T_D is G·∂T_L/∂T_s ≈ 0.1 K/K. The old diagnostic gave ≥ 1 K/K. That
is physical: an ice-edge abyss cannot cool below freezing, and LGM deep water sat near freezing.
But it means that in cold states:

- the seafloor sink is regulated almost only by the direct CO₂ dependence;
- pCO₂ responds much more strongly to degassing changes (without a temperature feedback,
  pCO₂ ∝ F^(1/0.23) ≈ F^4.3 if far from the cap);
- tectonic noise in the sources may show up as larger pCO₂ swings.

Krissansen-Totton et al. (2018) use ∂T_deep/∂T_surf ≈ 1. This model will be well below that in
cold states and near/above it in warm ones. Report it.

**Rotation (history vs fixed 24 h).** I ran the plan's own formulas, with f at the mean
formation latitude (66° vs 70°).

| state | ψ (Sv) | H (km) | G | T_D |
|---|---:|---:|---:|---:|
| 24 h, T_L 25, T_B −1.8 | 20.0 | 1.80 | 0.110 | 1.14 °C |
| 13.2 h, T_L 28–30 (narrower, warmer L), T_B −1.8 | 17.6–18.3 | 1.97–2.05 | 0.119–0.123 | 1.86–1.98 °C |
| 13.2 h, early warm, T_L 45, T_B +5 | 22.7 | 1.59 | 0.096 | 8.8 °C |
| 24 h, early, T_L 32, T_B +1 | 22.7 | 1.58 | 0.096 | 4.0 °C |

The 24 h early row is for orientation only.

- **Once the poles freeze** (after ~100 Myr), faster rotation gives a *warmer* abyss (+0.7–0.9
  K). Three things add up: the weaker ψ deepens H, the warmer and narrower L, and T_B stays
  pinned. This makes the seafloor sink stronger and pCO₂ *lower* than with a fixed 24 h day:
  the opposite sign to #255's 1.6–1.9×.
- **Early on** (0–100 Myr, poles not frozen), the 3–6 K colder polar winter still dominates, so
  T_D is lower and pCO₂ higher.
- The plan's "much smaller effect" is probably right in magnitude for the mid-run, but the sign
  may change. The evaluation should split the windows: early (0–100) vs frozen-pole (300–1000).
  Part of the mid-run sign comes from the Hadley-band definition of T_L (§2.3).

**Interaction with `warming` in the implicit step.** `seafloor_uptake` uses
T_D + `predicted_warming`, i.e. ∂T_D/∂T_s = 1, while the box model gives ≈ 0.1 when T_B is
pinned.

- At equilibrium `warming` → 0 (the forcing is constant and the TOA imbalance decays), so
  equilibria are not biased.
- During transients, however, the predictor overstates the sink's temperature response. That
  over-damps the step, and the next step's actual T_D then disagrees with the prediction. This
  is a mild lag or zig-zag risk at 1 Myr steps, most visible in the early high-CO₂ drawdown.
- Suggestion (cheap, physical): have `DeepOcean` return its own sensitivity s = ∂T_D/∂T_s.
  Compute it by re-solving with T_L + 1 and T_H + 1 (cells at T_f with sea ice stay at T_f),
  then pass `deep + s·warming`. This needs a `StepInput` field; the default s = 1 keeps the old
  behaviour.
- Not required for the PR, but measure the step-to-step oscillation if it is left out.

**carbonate.rs.** `site` uses the bottom water as the asymptote of
`deep + (surface − deep) e^{−depth/1000 m}`, so on deep cells it gets T_D, a lower-half mean
that includes warm-water mixing. The Munk profile itself gives T_B at the floor. This is
slightly inconsistent but harmless on a barren planet (precipitation is mostly on platforms).
Optionally pass T_B, or the profile, later.

## 5. Evaluation design

The plan's design (8 seeds × 1000 Myr paired vs main; a rotation pair with
`temperature.day_length=24`) is right. Additions:

- **Unit tests:** the reference state (20 Sv, 1.80 km, G 0.1096, 1.14 °C); the G limits and
  monotonicity in r; Σ = 0; a single hemisphere; no L ocean; disjoint regions; symmetry N↔S;
  T_D between T_B and T_L; monotonic EOS above T_f.
- **Log** T_B for each source, T_L, ψ_N/ψ_S, H, D, A and G. Also log
  ∂T_D/∂T_s if implemented, and the old diagnostic (planned). With these in the log, κ, the
  depth fraction, the T_B rule and the T_L definition can all be re-evaluated *offline* from the
  logs or cell dumps without new runs. Do that for §2.1–2.4 before choosing.
- **Fixed CO₂** (`--no-carbon-cycle`, 200 Myr, 4–8 seeds): isolates the change in the bottom
  water itself, as #208's `fixed.txt` did.
- **Rotation:** report windows 0–100, 100–300 and 300–1000 Myr separately, with the sign of
  ΔT_D and the pCO₂ ratio. Expect >1 early and ≤1 later (§4). Report T_L under both definitions
  (§2.3).
- **Thermostat diagnostics:** the per-window regression of T_D on the global mean T across
  seeds; pCO₂ variability (step-to-step and window standard deviation) vs main; the share of
  steps where the formation water is pinned at T_f.
- **Parameter sensitivity** (2 seeds each, optional): κ = 0.5e-4 and 2e-4 (H ×0.5/×2, so T_D
  goes to ≈ −0.3 / ≈ 3.9 °C in the reference), and ψ_ref = 15 / 30 Sv.
- **Jitter:** the max |ΔT_D| between consecutive steps (§3.6).
- **Closure and runtime** as planned. The GlobalStatus codec `VERSION` must be bumped when the
  two floats are added (as in #255).

## 6. Summary of actions

Must fix (in the plan or the implementation):

1. Define the edge cases: no L ocean; disjoint regions; empty hemisphere; T_B at Σ = 0; the
   small-r series for G (§3.1–3.5).
2. Bottom boundary from the densest source, not the ψ-weighted mix, or justify the mix
   explicitly (§2.1).
3. Log D, A, T_B,N/S, T_L, H and G, and evaluate the rotation sign per window. State the
   expected possible sign flip in the plan's "Expected effects" (§4).

Suggestions:

- A T_L definition that does not shrink with the Hadley edge, or a justification (§2.3).
- The box model's own ∂T_D/∂T_s for the `warming` predictor (§4).
- Deep-ocean-only A and D (§2.5); a young-crust depth instead of the lower half (§2.4); a
  densest-third formation temperature (§2.6).
- Note the T_L weight G ≈ 0.1 as a modelling choice: the top boundary is at the surface, not at
  the base of the thermocline (§2.2).
- Caveats: the EOS overstates α above ~35 °C; no salinity (no warm saline deep water); the
  weakened seafloor thermostat in cold states.
