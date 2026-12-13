# #216 plan review (independent)

Reviewed: `notes/issue-216/plan.md` against `weak_zones.rs`, `breakup.rs`, `sheet.rs`,
`deformation.rs`, `mantle.rs` and `volcanism.rs` at 0edb0ea. Severity: **must** (fix before
implementing), **should** (fix or justify in the notes), **could** (optional).

## Physics and citations

1. **must: the keel gate sees the plume's own thermal reset, so keels lose it.** `L = thermal ·
   L_cont` uses the thermal term, and that comes from `Crust::strength_age`. `reheat_above_plumes`
   resets this to 25 Myr above the head, on continents too, *before* the plate events run. At the
   head centre a full keel then gets `thermal = √0.25 = 0.5`, so `L = 125 km` and
   `g = (180−125)/70 = 0.79`. The gate meant to keep melt out of cratons lets ~80 % in.
   (This also implies the 25 Myr reset thins a 250 km keel to 125 km within one step, which
   keel-ponding arguments such as Sleep 1997 speak against.) Compute the gate from the
   lithosphere *without* the plume reset: the thermal age from stretching/formation only
   (`crust.age`-style), times `L_cont(orogenic, craton)`. Then test "keel under a head ⇒ g≈0"
   *after* `reheat_above_plumes` has run, not on unheated crust.

2. **should: there are now two lid models.** `volcanism::lid_thickness` (fixed 130 km continental
   lid, "the model has no cratons", oceanic lid capped at 95 km) controls how much LIP melt is
   produced (`lid_factor`). The new gate uses #214's `L` (110 km plate, 250 km keels). So the
   same place can erupt a full LIP and get no melt weakening, or the other way round. Pick one.
   Better: tie the melt term to the melt the volcanism module actually produces there, as
   `lid_factor` relative to its value at plate thickness and capped at 1 (pervasion saturates
   above a threshold volume). Or move `lid_thickness` onto #214's `L` (a separate issue if it
   changes volcanism). At minimum, state the inconsistency in the notes.

3. **should: 0.3 is grounded in the wrong layer.** Rosenberg & Handy 2005 (partially melted
   granite; the ~7 vol% MCT drop is plausible as cited), Mei et al. 2002 and Hirth & Kohlstedt
   2003 (α ≈ 25–45, plausible) and Holtzman et al. 2003 (melt bands, correct) all describe
   *ductile* rock near its solidus. That rock contributes little to the depth-integrated
   strength, which sits in the cold brittle/elastic core. Only the plan's pore-pressure argument
   reaches that core, and it gives `(1−λ)` with an unknown melt-pressure ratio λ. Gerya et al.
   2015 and Ueda et al. 2008 parameterise "magmatic weakening" exactly this way and use very
   strong brittle weakening in melt-percolation zones. So 0.3 is a free parameter in a plausible
   range (~0.05–0.5), not an R&H-derived number. Say so in the plan and the code doc. Keep
   0.3 as a conservative default, and keep the 0.05 bound run as the honest sensitivity. Citation
   check: Buck 2004/2006, Bialas et al. 2010, Watts & ten Brink 1989 / Watts 2001 (Hawaii Te
   ~25–30 km, as for an ~80–90 Myr plate), Courtillot & Renne 2003, Bryan & Ernst 2008, Thompson
   & Gibson 1991 and Sleep 1997 all exist and are cited for what they show. No problems there.

4. **should: the Hawaii Te argument is used one way only.** It is the plan's evidence that tails
   do not weaken the lithosphere. But the model keeps a tail thermal reset to 25 Myr over 500 km,
   which the same data argue against. (#144 accepted the reset, but that was on swell-height
   grounds.) Either acknowledge the tension in one sentence or open a follow-up issue. Don't
   silently rely on Te for one mechanism and ignore it for the other.

5. **should: the melt window is mostly the ramp, not the LIP pulse.** `m_t = head_growth ·
   exp(−(age−10)⁺/3)`: `head_growth` rises linearly over 0–10 Myr, so of the ~8 Myr of integrated
   full-equivalent melt, ~5 Myr fall *before* the LIP event (the code emplaces the LIP when
   `head_growth` reaches 1), while the head is still rising. A pulse centred on the LIP
   (e.g. `head_growth^n` with n ≈ 3–4, or a symmetric window of a few Myr around age 10) matches
   "main pulses 1–5 Myr" better. Otherwise justify why melt pervades the lithosphere before the
   eruption. τ = 3 Myr itself is defensible (LIP durations). The sill-freezing estimate (0.1–0.5
   Myr for 5–10 km sills) supports "no carried state".

6. **could: treat pervasion as a threshold.** Pervasion is a threshold (the MCT), but `1 − (d/R)²`
   × intensity reduces strength linearly in "supply", so the head edge gets partial weakening.
   A saturating form (e.g. `smoothstep` of supply over a threshold) is closer to the physics
   cited. It is optional and changes little at this grid.

7. **ok (affirm): closing gets the same factor as sliding.** With pore pressure, the reduction
   acts on the effective normal stress, so the brittle strength in compression scales with the
   same factor and `k · shear` stays consistent. Opening keeps `min(dyked, melt)`, not a product
   (dyking and pervasion are alternative mechanisms, not stacked). Head-only (not tails) and the
   mantle frame are defensible and consistent with the existing magma factor.

## Implementation risks

8. **must: say exactly where the floor and the `dyked` base sit.** The plan has `combine_strength(…,
   melt)` (floor after melt) but also `shear = s · melt` and `tension = min(dyked(s, magma),
   s · melt)`, which reads as melt applied to an already-floored `s`. Then `s·melt` can drop
   below `MIN_STRENGTH` (0.05·0.3), which breaks "never weaker than a ridge axis". Specify:
   `s0` = melt-free, floored; `s_m = combine(…, melt)`, floored after melt;
   `shear = s_m`; `tension = min(dyked(s0, magma), s_m)`. Also `rift_tension` calls
   `dyked(strength.shear[cell], magma)`. Once `shear` includes melt, plume rifts stack 0.3 × 0.1
   (hidden by the floor in the centre, but not at the edges). Store `s0` in `Strength`, or pass
   it, so `rift_tension` dykes the melt-free strength.

9. **should: the collision-band exclusion has the wrong justification.** `band_strength =
   max(s, 0.5)` makes the factor moot only for `s·melt ≤ 0.5` *and* `s ≤ 0.5`. A strong craton
   or old ocean (s = 1) under a head would drop from 1 to 0.5, so the factor is not moot.
   Keeping bands melt-free is fine (bands above active heads are rare, and the s⁻³ calibration
   argument from #214 applies), but give that as the reason.

10. **should: the deforming-plate sheet already contradicts the new physics.**
    `sheet_viscosity` multiplies by `magma_weakening` (0.1, **tails included**,
    isotropic), so in the sheet the tail already weakens shear and shortening by 10×. The plan
    says the opposite for the breakup. Leaving the sheet unchanged is consistent with #214's
    "the sheet keeps its calibrated recipe", but note the contradiction in the notes and
    propose a follow-up (sheet: `melt` isotropic plus the magma factor only on extension), and
    don't claim model-wide consistency.

11. **could: check the off switch and determinism properly.** `×1.0` is exact, and the max over
    plumes doesn't depend on order, so the off switch can be bit-identical. That holds only if
    no reordering of the product changes the rounding when melt ≠ 1 elsewhere, and if no new RNG
    draws appear. Compare snapshot/cell-dump hashes per seed with `runs-b`, not just
    `summary.txt` (summaries can match while states differ). Cost: one more plume loop per cell
    in `analyse_sections`, min-cut and view (as `magma_weakening_at`). Fine, but pass the
    supply around rather than recomputing it per call inside `strength_at`.

12. **could: name the min-cut path.** "Min-cut splits (initiation/plume rifts)" means
    `weak_zones.rs` ~l. 620 (`lithosphere_strength(&self.surface_crust(cell))` per cell). Name
    it, and keep `log_split_boundary` (events.rs ~l. 1024) consistent with it so the
    diagnostic categories match the strength actually used.

## Evaluation

13. **should: add a metric that can detect the mechanism, not only plate-scale outcomes.** The
    plan itself expects plate-scale metrics to change only within noise, and 8 chaotic seeds
    can't resolve a ~0.6 %-of-surface effect. Add:
    (a) per head in its pervasive phase: is a split through its footprint within ±10 Myr, for
    216 vs off;
    (b) **closing splits through melt zones**, separately: plume-induced subduction initiation
    is the new physics, per Gerya/Ueda/Baes;
    (c) the overload ratio of the most overloaded section through each head, on paired seeds
    before the runs diverge (the first ~step after the first head), which removes chaos noise;
    (d) a deterministic integration test: one plate with a head under a fixed load, showing
    breakup (sliding/closing) through the head with melt and none without.
    Then a "null at plate scale" result is interpretable.

14. **could: test the gate on its own.** Add a run with the gate disabled (g = 1) or report
    melt-zone cells by gate value, so a reviewer can see whether point 1 matters in practice.

## Verdict

The direction is sound. Extending melt weakening to sliding and closing, head-only, in the
mantle frame and modest, is physically defensible and well cited. Fix 1 (keel gate fooled by
the reset) and 8 (floor and `dyked` base) before implementing. Restate 0.3 as a bounded free
parameter (3), resolve or document the two lid models (2), and add the mechanism-level metrics
(13).
