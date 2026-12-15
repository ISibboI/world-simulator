# Evaluation of the #278 results (adversarial self-evaluation)

Written against `tables.md` by trying to break the claims of `results.md`.

## Claim 1: migration cools the lower crust by ~65 K, latent heat by ~23 K — holds, with a caveat on power

hp-mig vs hp-d1: Moho 852 vs 917 °C (MW 0.16, paired 0.11 — *not* significant on its own);
hp vs hp-d1: 830 vs 917 (paired 0.0078, MW 0.038; not Holm-significant over 50 metrics). The
mechanism metrics are unambiguous: bottom-layer heat production 0.69 → 0.33–0.35 µW/m³ and
top/bottom ratio 1.9 → 4.2–4.6 (Holm 0.0078 in every comparison), the melt's heat per mass 2.3×.
The temperature response is what those imply: a 50% cut of heat in the bottom ~25% of a 40 km
column at ~0.35 µW/m³ removes ~0.35e-6 × 10e3 × 35e3 / 2.5 ≈ 50 K at the Moho; the seed noise
(trajectories decorrelate between variants, so per-seed differences are large) hides it in MW. So: the direction is
certain (mechanism), the size ±30 K.

## Claim 2: #281's profile was "perfectly differentiated"; the honest representation is warmer — holds, and is the main message

hp-d1 vs ref: +132 K (917 vs 785, paired 0.0078). At t = 0 the difference is small (start
profile: top layer 0.95 vs 0.99 of the heat; early phase +17 K at 50 Myr), and it grows as
tectonics buries felsic material: hp-d1's top-layer share falls to 0.40. Is that real or an
artefact? Partly real (underthrust upper crust does take its heat to depth: Tibet, Himalayan
leucogranites), partly the representation: (a) Ward's merges ignore heat, (b) four layers per
column, (c) relative-depth mixing of cells ~110 km wide. #263's profile was the opposite
extreme. Without a better constraint, the results present hp-d1 as the bracket and hp's
+45 K over #281 as not significant (MW 0.13). Verdict: the claim "hp is near #281, not cooler"
is supported; "migration fixes the hot lower crust" would be wrong and the results do not say it.

## Claim 3: the pulse is unchanged in kind — holds

Melt 3.4 vs 2.9 Gt/yr (n.s.); per-snapshot means show the same rise to a 300–400 Myr peak,
lower (6.9 vs 8.2) and longer (600–800 Myr 3.6–4.1 vs 2.2–3.4). hp-d1 has the largest pulse
(10.8), consistent with its hotter Moho: the pulse follows the temperature, as #281 found.

## Claim 4: latent heat −23 to −27 K — plausible, larger than planned

hp-lat vs ref: 758 vs 785 (n.s.), hp vs hp-mig: 830 vs 852 (n.s.). The plan estimated "a few K
in the means" for a transient. Why more: columns at the solidus melt every step (restite
remelting, refertilisation by mixing), so the transient is renewed each step; the Moho sits below
its steady value by about the melt rate × latent heat × the lag time. Physically this is heat
advected by the melt, which the model otherwise lacks. Check of the code path: with
`thermal_lag=0` it has no effect (test), and with latent heat 0 hp-mig differs from hp only by
this term. Not a bug; reported.

## Claim 5: conservation — holds

Unit tests: per-element conservation through all layer operations (300 random rounds × 4 k),
melting partition values, budget `crust + withheld = today's composition × felsic volume` after
melting every sample, rescale keeps heat. Runs: no ledger residual, carbon closure as ref. The
+0.5 TW withheld (Holm-significant) is the sediment gap (erosion of enriched top layers), which
the results name; it is ~7% of the withheld heat and changes T_p by +4 K (n.s.).

## Claim 6: bit for bit with the switches off — holds

Seeds 0 and 1, 100 Myr, subdivisions 4: identical state hashes between #281's binary and the
branch with `thermal.crust_heat_layers=0 eclogite.latent_heat=0` (inventories excluded from the
hash and from Ward's criterion).

## What a reviewer should push on

- The +45 K against #281 depends on the representation of burial and merging (bracket:
  hp-d1 +132 K). A heat-aware merge criterion and sediment element state are the two
  follow-ups that would move it (both cooler).
- The partition's HT values are metapelite data; hp-inc (all 0.1) is at #281's temperature.
- Moho > 50 km differences rest on < 1% of the cells.
