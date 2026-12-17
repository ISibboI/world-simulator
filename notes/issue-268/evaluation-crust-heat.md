# Evaluation of the crust heat change (adversarial self-evaluation)

No subagents allowed; written against the tables (`table-crust-heat.md`) by trying to break the
claims of `results-crust-heat.md`.

## Claim 1: the continental Moho is ~120 K cooler — holds

Moho of continental crust 909 → 785 °C (log, 500–1000 Myr; dumps 860 → 758 °C), all 8 seeds
lower (paired p 0.0078), survives Holm. Early phase: 873 → 727 °C at 25 Myr, 971 → 822 °C at
100 Myr. The size is what the plan predicted from the steady geotherm (felsic heat −55%: about
−170 K for 35 km, offset by the warmer mantle). Thick crust (> 50 km): 1176 → 1032 °C (MW 0.028,
not Holm-significant: these are 0.5–0.8% of the cells; the noise is large).

Check against the ablation: ch-nm (no heat to the mantle) 775 °C — only 10 K cooler than ch, so
the mantle's +39 K raises the continental Moho by ~10 K at 500–1000 Myr (the basal heat flow
scales with T_p − T_s: 39/1500 × ~480 K ≈ 12 K). Consistent.

## Claim 2: the melt pulse barely changes — holds, and is the uncomfortable part

Felsic melt 4.0 → 2.9 Gt/yr over 500–1000 Myr (n.s., MW 0.51), and in the early phase the two
are within the seed spread from 75 Myr on (ch 9.2 vs ref 9.9 Gt/yr at 300 Myr). So the melt
pulse is not driven mainly by the crustal heat production. Why: melt comes from thick columns
(the Moho of crust > 50 km is still 1030–1190 °C in ch) and the lower crust of normal columns
is still near 800 °C (ch's mean continental Moho rises from 727 °C at 25 Myr to 888 °C at 400
Myr: the columns thicken, the thermal lag catches up, and T_p rises). The felsic solidus is
800 °C, so most normal continental crust sits at the solidus for ~500 Myr. The conclusion
"crust heat production caused #270's melt" would be wrong; the result does not say so.

Weak point: with thicker crust being where melt happens, the thickness distribution matters
more than the heat production. > 50 km cells are 0.55% vs 0.81% (n.s.). OK as stated.

## Claim 3: the mantle warms, by +39 K over 500–1000 Myr — holds; is it plausible?

T_p 1517 → 1556 °C (all seeds, Holm-significant); in ch it stays at 1550–1562 °C for the whole
1000 Myr, in ref it cools to 1502 °C. Withheld 10.2 TW at the start, 6.4 TW at 1000 Myr. The
Urey ratio rises 0.60 → 0.73. Herzberg et al. (2010) give 1500–1600 °C for Archean non-arc
basalts, and #269's own reference history (notes/issue-208/phase3, Korenaga-type sluggish
plates) warms to a peak of ~1590 °C at ~3.3 Ga before cooling. A mantle that holds ~1555 °C for
the first Gyr is within that; it is ref that cools faster than the reference history. ch-nm reproduces ref's
T_p (1519), so the mantle effect is entirely the withheld heat.

Could the mantle warming be an artefact of double counting? The test
`the_heat_budget_is_conserved` checks that crust + mantle = `F_cc` × felsic + 13 TW × `F_BSE`;
the logged crust drops by 7.1 TW (18.6 → 11.5) and the mantle rises by 6.4 TW (29.1 → 35.5) over
500–1000 Myr. The gap (0.7 TW) is the crust's isotope mix (`F_cc` < `F_BSE`, ~0.1 × the felsic
heat at 3.5 Ga) plus the T_p feedback on mafic crust mass; it has the right sign and size.

## Claim 4: sea level +150 m is a mantle effect, not a bug — holds

Sea level 1247 → 1398 m (Holm p 0.035). ch-nm: 1252 (= ref), ch-e60 (T_p 1549) 1341. So it
follows T_p: a hotter mantle makes thicker ridge crust and a more buoyant sea floor (#208 phase
3's ridge depth). Land % does not change (20.2 vs 19.4, n.s.): the continents ride up with it
(isostasy of the whole surface; the sea level is an offset of dry elevations). Not a problem,
but worth telling Sebastian: the effect of a warmer mantle shows here first.

## Claim 5: nothing else changed — mostly

Not significant after Holm: foundering (3.9 vs 3.4 Gt/yr; hotter mantle → larger density
contrast; cooler Moho → slower; the two cancel), tonalite from foundering (0.59 vs 0.77),
continental volume (+0.7% vs +1.2% at 1000 Myr), felsic fraction, restite (0.27 vs 0.31 of
continental crust), thickest column, cap hits. Bottom-layer depletion is slightly lower (0.476
vs 0.485, Holm-significant in ch-nm only) and the bottom layer keeps more fertile felsic (0.043
vs 0.026, MW 0.015, not Holm): the lower crust melts a little less. Highest land 2432 vs 2882 m
(paired 0.023, not Holm).

Runtime +8% (paired 0.0078, MW 0.003, not Holm-significant at 39 metrics but consistent). The
code adds one multiplication per cell; the cause is more likely the different evolution (more
foundering, a hotter mantle) or GitHub runner variance (ch-nm and ch-e60 are not slower: 1764,
1729 vs 1696 s). Not a concern.

## Claim 6: conservation — holds

No snapshot with a crust-ledger residual in any run; carbon closure residuals ~2e8 mol in all
runs (ref 2.1e8, ch 2.0e8). Bit-for-bit with the switch off (state hashes identical at 20, 40, 60
Myr against main).

## Claim 7: E = 0.6 changes little — holds

ch-e60: Moho 806 °C (vs 785), T_p 1549 (vs 1556), continental heat flow 90 vs 81 mW/m², melt
2.7 Gt/yr. The result is not sensitive to the anchor within its uncertainty (0.45–0.6).

## Missing / to say

- Surface heat flow: continental 145 → 91 mW/m² at the start, 120 → 81 over 500–1000 Myr. The
  Archean continental heat flow is not directly known; 80–100 mW/m² with a 1550 °C mantle is
  plausible (Vanderhaeghe et al.'s generic craton: crustal part 81 mW/m² at 3.5 Ga). The oceanic
  heat flow is unchanged (139 mW/m²).
- The Moho of normal continental crust is still 770–890 °C for the first ~500 Myr, around the
  felsic solidus (800 °C), so the crust keeps melting. Vanderhaeghe et al. (2019) argue this is
  what Archean crust did. #278 (HPE up with the melt) is the next lever; this PR does not claim
  to fix the hot crust, only its heat budget.
- The grid: Moho statistics are cell means of ~110 km columns; > 50 km crust is < 1% of the
  cells.
