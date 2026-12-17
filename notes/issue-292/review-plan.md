# #292: independent review of the plan

An independent agent reviewed the first version of [plan.md](plan.md) and the code (read-only,
with the code, the issue and #291 as input). Its findings, condensed, with how the plan was
revised.

## Must-fix

**M1. The strength caveat was wrong in kind, and it likely drives the expected result.**
The sheet's viscosity is `strong_viscosity · s⁶` (exponent 6), continental ×0.5, rigid at
10²⁸, floor 10²⁷. For normal continental crust a sample is rigid for deficit ≤ 0.58 and on the
floor for ≥ 0.82. With f ≈ 0.21 (s4) and ≈ 0.42 (s5), an active front cell without other
weakening becomes **rigid**; at s6 (f ≈ 0.83) it stays on the floor as on main. The sub-grid
physics (a weak strip shortened across the belt deforms in series with the rest) gives a cell
viscosity ≈ η_floor / f ≈ 2–5·10²⁷: it deforms. As an equivalent deficit in the sheet's law:
0.99 / 0.95 / 0.90 at s6 / s5 / s4, essentially main. So the share rule would "succeed" at s4/s5
largely through front cells crossing the rigid threshold, a grid-set stiffening. Also, the area
metric is itself grid-dependent. (Arithmetic slip: the series strength at f = 0.21 is 0.61, not
0.57.) Options: (a) keep the share as the state but measure the bias and put it to Sebastian;
(b) share only for sutures/legacy; (c) proper averaging in the strength law (#214).

*Revision:* §2.2 now has two rules: the **series rule** (default; the deficit whose sheet
viscosity is the harmonic mean of strip and rest) and the **share rule** (Sebastian's
proposal), both run. The default is stated before the runs, with the reason. Added the
resolution-robust Σ A·ε̇ and the rigid share of front cells (M3).

**M2. The literature argument for W contradicted itself.** The Zagros was excluded as
thin-skinned, but the Sub-/Lesser Himalaya, the Jura and Taiwan's foothills are thin-skinned too;
the Indian lithosphere below the Lesser Himalaya underthrusts cold and intact. The defensible
anchor is the bent, decoupled leading edge (MHT flat / locked width ~100 km). Say that the deficit
at the front is a proxy that may overstate the reworking; say why the High and Tethyan Himalaya
count as stacked material (the band). The citations are real and fit; the existing comment's
"Jackson, McKenzie & Priestley 2008, Te 40–80 km under the Ganges" is worth checking (the paper is
Jackson, McKenzie, Priestley & Emmerson 2008, J. Geol. Soc. 165; the range looks more like Jordan
& Watts 2005).

*Revision:* §2.1 rewritten accordingly (Zagros/Jura argument dropped, proxy caveat added, the
stacked High Himalaya assigned to the band). The Jackson et al. reference in the code comment is
left as it was (pre-existing, not this change), noted in the results.

**M3. Missing measurements to tell mechanism from artefact:** rigid share of front-ring cells;
a resolution-robust deformation measure (Σ A·ε̇); where the deformation moves; collision and
suture counts and durations.

*Revision:* all but "where the deformation moves" (no per-cell boundary distance in the dump)
are in §5/§6; the collision convergence partitioning from the log stands in for it.

## Should-fix

- **S1. Sutures:** same W on both sides lacks its own citation; the lower-plate suture mark is
  mostly redundant with the front; terrane accretion inherits it. *Revision:* §2.1 says so, with a
  citation for suture-zone lithospheric fabric and no separate parameter.
- **S2. Secondaries that fall by construction** (deficit ≥ 0.59 / 0.9 under the share rule; the
  split statistics' orogenic-belt count at s4, f < `WEAK_BELT_THRESHOLD`). *Revision:* labelled
  in §6.
- **S3. The band check could not detect the width effect:** the strain-law deficit-area is
  invariant by construction; the band's taper-weighted depth is (rings + 2)/2 · spacing ≈
  720 / 480 / 360 km at s4 / s5 / s6, a factor 2 (the plan's rounding argument missed the contact
  ring and the taper). Also: the sheet's rate threshold dilutes sub-grid belts at coarse cells.
  *Revision:* §4 states the band's geometry analytically and proposes it as a follow-up; the
  dilution is mentioned.
- **S4. Statistics:** Holm with 8 seeds needs ~8/8 at s4; give the spread goal an interval (seeds
  are not paired across resolutions). *Revision:* bootstrap interval for the spread change; the
  success wording no longer equates a falling area with physical success.

## Optional

- O1: a ring of hexagons is (√3/2)·spacing wide, so f understates by ~13 %. *Noted in §2.*
- O2: mean spacing is fine (consistent with `band_rings`). *Kept.*
- O3: W sensitivity at s4 rather than s5, or the series variant. *Series variant added; W
  sensitivity stated analytically.*
- O4: f ≈ 0.83 at s6; fix 0.57 → 0.61. *Done.*

## Implementation (the diff at the time): no bugs found

W = 0 and W ≥ spacing give exactly 1.0 and the old rule; no transcendental functions (the series
rule added later uses `math::powf`); `max` is the right idempotent update; no other whole-ring
full marks besides the legacy band rule (only with `collision_orogeny_strain` off); tests sound
(the suture test relies on s4).
