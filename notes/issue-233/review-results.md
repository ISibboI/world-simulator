# Review of #233 results (notes/issue-233/results.md, code 50df94b)

Reviewer: independent evaluator, read-only. Re-ran `analyse.py` on barren, no-renewed and modern
(vs the #234/#236 base dirs), and wrote three small checks (`~/tasks/issue-233/tmp/late.py`,
`lost.py`, plus some greps of the logs). Project goal applied: Earth-like planet, plausibility and
conservation, not Earth's numbers; grid churn accepted (#64).

**Verdict: the results hold up. No major findings.** Most numbers reproduce exactly. A few
statements are worded more strongly than the data supports, and one number is wrong (176 vs 200).

## 1. Numbers recomputed

- Barren table (pCO₂ 0.422/0.441, T 15.64/15.69, φ 1.21/1.21, sources by kind, sinks, sediment
  1210/1282, exogenic 111/107, in-crust 501/325, closure ≤ 2e-14, runtime 1084/1259 s): all match
  `analyse.py`.
- Marble flows (formed 0.60 = 0.12 + 0.29 + 0.19, eroded 0.15, subducted 0.048, decarbonated
  0.031, heated 0.33, lost 0.53 ± 0.31 e18, continental share 86 ± 9%, turnover 968 ± 394 Myr,
  0.0097 / 0.018 mol/kg, land bedrock 0.095%): match.
- Independent budget from the 100-Myr bins: formed Σ ≈ 521, decarbonated 26.5, subducted 40.4,
  eroded 129.8, lost 0.5 → inventory 324 (log: 324.6). The flows close. Lost is 0.1% of the
  marble formed: correct.
- "~6 Tmol/yr" recycled carbonate: the 220–1000 Myr snapshot means are 0.53–0.76 Gt/yr per seed,
  about 6.2 Tmol/yr, so eroded marble is about 2.5% of it: correct.
- Seed 1 example (560–680 Myr: heated 0.70–1.51, decarbonated 0.06–0.14; 680–800: about 1 heated,
  0.02–0.04 decarbonated): matches the log.
- Correlations 0.63 / 0.21 (per seed −0.12 to 0.76, n = 328) and "~80% within 50 Myr"
  (1 − 0.062/0.33 = 81%): correct.
- Sensitivity (0.015 decarbonated, marble 292 ± 40, pCO₂ 0.42 ± 0.04, T 16.3 ± 0.5, metamorphic
  0.40) and modern (T 24.5/24.6, metamorphic 0.42/0.49, arcs 7.10/7.28, land 4.98/5.47, sea floor
  7.00/6.88, 652 vs 465 ± 81, closure ≤ 3e-13, lost 0.77): match.
- **Wrong:** "The 200 × 10¹⁸ mol that the booked sink held more" should be **~176** (501 − 325).

## 2. Closure and marble losses

- Marble `lost` grows monotonically in every seed of barren and modern (no decrease between any
  two snapshots; finals 0.12–0.94 e18 for barren, 0.39–1.60 for modern). So no marble is
  created anywhere, including in the runs, not only in the tests. Suggest saying this in
  results.md ("never negative in tests" undersells it).
- **Minor (framing):** the 1e-14 closure does not test whether marble is conserved. `lost` is
  defined as the residual (`initial + formed − subducted − decarbonated − eroded − inventory`), and
  `crust` = inventory, so the books close by construction on the crust side. The closure does
  check that the marble's outflows (eroded → recycled, subducted/decarbonated → buffers) reach the
  carbon cycle with the right amounts. Marble conservation itself rests on `lost` being small and
  ≥ 0, which it is. Say this in one sentence.

## 3. Conclusions vs the data

- **No climate drift: supported, but state the detection limit.** The per-seed paired
  differences (new − base) over 200–1000 Myr are ΔT = +0.05 ± 0.55 K (SE ≈ 0.19) and
  ΔpCO₂ = +0.02 ± 0.05 bar (SE ≈ 0.02). The expected effect of +0.055 Tmol/yr (0.5% of the
  sources) is far below that. Because the runs are chaotic, pairing the seeds does not reduce the
  noise. The sensitivity run shows this too: on the same seeds 0–3, *less* degassing gives a
  *warmer* climate (+0.35 K). "Unchanged within the seed scatter (~±0.2 K, ±0.02 bar standard
  error)" is the honest wording.
- **Minor, not mentioned:** in the last bins the new runs are warmer: ΔT = +0.64 K (800–1000) and
  +0.94 ± 1.54 K (900–1000; 6/8 seeds positive, seed 4 +4.1 K), while ΔpCO₂ is −0.02 / −0.04 bar.
  This is not a CO₂ effect (pCO₂ is lower), so it is probably a different continent layout or
  ice-albedo state from the chaotic divergence. It is within the scatter (t ≈ 1.7). Still,
  "temperature differences change sign between bins" hides it; add one line.
- **Small renewed decarbonation: supported** for the chosen 50-Myr interval. The sensitivity run
  only covers the *lower* bound (interval = ∞). The upper bound (every pass decarbonates,
  "~0.16 Tmol/yr") is an estimate that was never run. **Minor (overstated):** "the result does
  not depend on how renewed heating is treated" should be limited to "between 50 Myr and never".
  The upper case is likely also small (0.16 is about 1.5% of the sources), but that is not shown.
  Either run 4 seeds with `marble_reheating_interval=0` or rephrase.
- **Timing in orogenies: supported.** The stacking correlation (0.63) and the seed-1 episode
  show the mechanism. The weak correlation for decarbonation (0.21, two negative seeds) agrees
  with the gate.
- **Weathering of marble: supported.** It dissolves and precipitates again (neutral over the
  cycle, as limestone should be). It lowers the silicate supply by only ~0.1%.
- **Minor:** "into the mantle (more subducted carbonate)" and sediment +72 / altered +22 are
  within the scatter (sediment SD ≈ 300). Present this as bookkeeping, not as a result. The
  cumulative marble subducted is only ~40e18 (half of it to the mantle), so most of the "rest"
  is noise between seeds, not a marble pathway.

## 4. Physics plausibility

- Reservoir: 21% of the crust's carbonate after 1 Gyr, still growing. At the current turnover
  the asymptote is formed × turnover ≈ 0.6 × 970 ≈ 580e18 mol (suggest giving this number). The
  concentrations (0.1–0.2 wt% carbonate in continental crust, max sample ~7 wt%) are plausible
  for a young crust with a thin starting carbonate cover. Earth's older crust holds more.
- Fluxes: about 0.44 Tmol/yr metamorphic CO₂, 7% of it from reheated marble, is the right order
  against Earth's ~1 Tmol/yr (orientation). An erosion-dominated turnover of ~1 Gyr is plausible
  for upper continental crust.
- The share d = 0.5 for re-metamorphosed marble is generous: pure marble needs silica and
  infiltrating fluids to decarbonate. The caveat already covers this, and the choice does not
  matter for the climate.
- Accretionary wedge carbonate becoming marble without decarbonation is fine (low grade).

## 5. Code (diff 4c9f84d..50df94b)

- Bit identity with the switch off: the collision expressions, the drivers (`subducted_` /
  `decarbonated_carbonate`), the hash and the eroded-marble `recycled` are all gated.
  `add_crust` delegates to `add_crust_with_carbon(NONE)`, the same path as before.
  `thin_from_below` skips when marble = 0, and the supply factor is exactly `(1 − 0)`. Together
  with the author's hash check, this is convincing.
- No double counting with #227 / #234: `carbonate_flows()` (sediment books, `counted`) keeps
  `trench.carbonate_subducted` only. The marble enters the arc/metamorphic buffers only through
  the drivers. With the switch on, the partition's `crust` replaces the booked formula. The
  `CarbonateSnapshot` log now reads the sediment's subducted carbonate directly, which is
  correct.
- Collision: the marble's CO₂ is taken out of mass, thickness and felsic mass, and the altered
  carbon is rescaled as an amount. This is correct and the ledger test covers it.
- **Minor (bias toward subduction):** in accretion, `transferred` takes the lower plate's marble
  at the column-mean concentration times the scraped-off metasediment mass. Burial marble on
  oceanic crust forms *in* the metasediment, so the wedge gets too little and the slab too much.
  The effect is small (oceanic marble 0.003 mol/kg; subducted 0.05 Tmol/yr). Possible fix: let
  the metasediment carry the marble first, `min(marble, metasediment share × …)`, or note it next
  to the M2 caveat.
- **Minor:** with M2, `thin_from_below` concentrates marble under repeated thickness caps. Up to
  pure carbonate it is kept; above that it goes to `lost` silently. The runs show this is rare
  (max sample 0.7 mol/kg, small `lost`). Fine as is.

## 6. Missing or overstated (summary of suggestions)

1. Correct 200 → ~176 e18 mol.
2. Give the detection limit of the climate comparison (SE ≈ 0.2 K, 0.02 bar), and mention the
   +0.9 K in 900–1000 Myr together with its lower pCO₂.
3. Limit the sensitivity claim to the lower bound, or run `marble_reheating_interval=0`.
4. Explain why the closure holds by construction for marble, and state that `lost` grows
   monotonically in every run.
5. Give the projected asymptote of the reservoir (~580e18 mol at the current turnover).
6. Optional: the accretion transfer at the column-mean concentration (a small bias to the slab).
7. Modern: sediment carbonate +315e18 and land sink +0.49 Tmol/yr (n = 4) are not mentioned.
   They are within the scatter of 4 seeds, and a regression check needs no more than one line.

No background commands were left running.
