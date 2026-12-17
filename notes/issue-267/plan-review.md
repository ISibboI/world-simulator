# #267 plan review (independent, read-only)

Reviewed: `notes/issue-267/plan.md` against the code at 51a95f3 (crust.rs, eclogite.rs, sheet.rs
`Mixture`, boundaries.rs collision/arc/accretion paths, mod.rs surface changes and metamorphism,
volcanism.rs) and the #263 notes. Nothing was built or run.

Overall: the data structure, the choice of relative-depth mixing, and "remove the `felsic` field
so the compiler finds every writer" are sound. The layer algebra conserves mass and felsic mass
exactly as described, and the worked example is arithmetically right. The main problems are in
the physics of basal melting (§6), the formula for the deposit composition (§4), and the
baseline for the evaluation (§9). Findings are ordered by severity.

## Blockers

**1. Felsic melting drains residual lower crust that should not melt (§6.1).**
The rule `ΔF = F_i · portion · φ̄_f · …` takes *all* felsic material out of any hot layer, so the
0.2-felsic lower layer goes to 0. In this two-end-member model, Rudnick & Gao's lower crust (0.2)
*is* the residue of crustal differentiation: dry granulite with no mica left for fluid-absent
melting at 700–800 °C. The plan's estimate ("~5 km of felsic material from the lower layer
within a few Myr") is therefore melt from rock that is already depleted. `φ_f = 1` at 800 °C is
also far too fertile. Muscovite and biotite dehydration give roughly 5–40% melt up to about
850–900 °C, and melting upper-crust rock leaves an intermediate residue, not a mafic one.
Side effects: this makes the lower layer purely mafic, so §5 sees about 25% more eclogite and
foundering rises. That works against the goal of continental volume. It also creates the K = 2
"whole layer drains" artefact (finding 4).
*Suggestion:* melt only the felsic excess over a residual composition, about `f_res = 0.2`
(the R&G lower crust). Use `ΔF = M_i · portion_i · max(f_i − f_res, 0) · φ_f(T) · (1 − e^{−dt/τ_seg})`,
with `φ_f` capped at about 0.3–0.5 at 850–900 °C, and both values as parameters. Fertile
material (underthrust upper crust, metasediment, the arc melt top buried by stacking) then
melts, and residual lower crust does not. This is self-limiting by physics, not by
bookkeeping. Redo the "how much melt" estimate with this rule.

**2. The deposit composition formula double-counts as written (§4).**
`I` is defined as Σ felsic eroded − Σ felsic deposited "so far". After step n−1 it already
contains `F_eroded(n−1)`, so `f_dep(n) = (F_eroded(n−1) + I(n−1)) / M_eroded(n−1)` counts that
step's erosion twice. Other problems:
- The formula divides by `M_eroded(n−1)` but is applied to `M_dep(n)`.
- It can leave [0, 1] after a step with little erosion.
- It ignores mass that leaves the surface system other than by deposition: the dissolved load
  in `exchange_carbonate` / `remove_clastic`, and sediment on samples consumed in the same step.

*Suggestion (simpler and exact):* keep a global sediment **transit pool** `(P_M, P_F)`.
1. In `apply_surface_changes`, run two passes: first apply all removals (bedrock from the top
   layers, sediment with its own `mafic`) and add them to the pool, then apply all deposits at
   `P_F/P_M`, clamped to [0, 1], and take them out of the pool.
2. Count the dissolved clastic load as a pool sink at the pool composition.

This is same-step (no lag), exact (pool + crust + sediment felsic is conserved by
construction), and bounded. Include `P_F` in `felsic_and_sediment()` so the budget closes. One
pool per plate, with the remainder going to a global pool, would cut the cross-plate leakage the
plan admits, at almost no cost. Choose one and say so.

## Major

**3. Baseline confound and a codec version clash (§9, §1.3).**
The branch (and #266) is based on 8972099. main 2ec91d0 adds #257 (deep-ocean box model,
`src/deep_ocean.rs`, carbon.rs, planet.rs). So "k2 vs main 2ec91d0" mixes #267 with #257, while
"k2 vs pr266" is clean. main has also already moved the codec `VERSION` from 18 to 19, so the
plan's "18 → 19" collides.
*Suggestion:* merge main into the stack first (or ask whether #266 gets rebased) and use
`VERSION` 20. Then either rerun #266 on the merged base, or state that the pr266 runs are on the
old base and show main 2ec91d0 against #266's existing `base` runs (ee19ea7) to measure what #257
alone does to continental volume.

**4. With K = 2, stacked crust homogenises, and Ward merging has ties (§1.2, §2).**
Worked example: a continental collision, concatenated as upper [0.905 (0.305), 0.2 (0.195)] over
lower [0.905 (0.305), 0.2 (0.195)].
- The first and middle pairs have *equal* Ward cost (0.0591), so the result depends on
  tie-breaking.
- Merging the first pair gives [0.63 (0.5), 0.905 (0.305), 0.2 (0.195)]. The next merge gives
  **[0.735 @ 0.805, 0.2 @ 0.195]**.
- So the lower plate's fertile upper crust, which in reality sits at mid-crustal depth and is
  what melts in orogens, is blended into the top layer and can never melt (finding 5).

*Suggestion:*
- Add this example to the plan.
- Define deterministic tie-breaking (lowest index; compare with an epsilon-free `total_cmp` on
  the cost, then the index).
- Make `MAX_LAYERS = 4`, so that K = 3 has headroom and a 2-seed K = 4 run can show whether K = 3
  has converged.
- Expect K = 3 to matter for collisions and basal melting. The decision rule in §9 should be
  applied to the melt flux and to foundering, not only to the volume.
- Clarify one ambiguity: the table lists "shortening underthrust" under `add_bottom`, but
  sheet-flow shortening goes through `mix`. Say which applies where (`AdditionKind::Shortening`
  → `add_bottom`; sheet flow → relative-depth mix).

**5. The hot part of layer 0 can never melt, and the K = 2 drain (§6.1).**
Melting moves felsic material "from layer i into layer 0", so layer 0 is implicitly excluded.
With K = 2, a thick orogen whose top layer reaches below the solidus depth (finding 4) gets no
differentiation. Conversely, a lower layer that is only partly below the solidus loses felsic
material from its *whole* mass, because the layer is well mixed, and repeated steps drain all of
it.
*Suggestion:* before melting, split the stack at the solidus depth into a temporary extra layer,
melt only that slice into the top, then merge to K. Together with the `f_res` floor (finding 1),
the K = 2 drain is bounded at `f_res`. Quantify the remaining effect with K = 3.

**6. Melting has no heat budget (§6).**
Latent heat is about 3×10⁵ J/kg. Melting 5 km of crust needs about 4×10¹² J/m², which is about
4–5 Myr of the *entire* 30 mW/m² basal heat flow. Melt that moves up also carries heat out of
the lower crust. "Within a few Myr" at an unchanged Moho temperature therefore overstates the
rate.
*Suggestion:* lower the column's thermal state by the latent heat of the melt produced,
`ΔT ≈ −L·m_melt / (c_p · M_column)` with c_p about 1000 J/(kg·K), applied to the Moho
temperature or the thermal thickness. Melting then also limits itself thermally. It costs one
line, and the physics is honest.

**7. How the Moho temperature mixes, and the NaN sentinel (§3).**
- Absolute Moho temperatures of columns with different thicknesses are not a heat content.
  Mixing a 7 km young oceanic column whose Moho is at about 1300 °C into a 35 km continental
  column imports that temperature as if it were at 35 km. Mixing by mass limits the damage, but
  it is not "heat content".
- The steady value `T_ss` for stretched or rifted lithosphere already is a transient (half-space
  with `birth` reset). Lagging it again delays heating by upwelling, which is advective and
  instant.

*Suggestion:* store a **thermal thickness** `h_T`, the thickness whose steady (or half-space)
geotherm the column is in, and use `T = T_ss(h_T, age, felsic)`.
- `h_T` relaxes towards `h` with τ, mixes by mass, and stays fixed when stacking or erosion
  changes the thickness. This keeps every temperature on a valid geotherm.
- New crust gets `h_T = h`, so no NaN is needed.
- On stretching, set `h_T = min(h_T, h)`, so that thinning heats at once.

If absolute temperature is kept, then:
- initialise it explicitly where crust is created (ridge, plume, heal-gap; `T_ss` is cheap),
  instead of using NaN;
- if NaN stays, read it through a single accessor and add it to `Crust::is_valid`.

τ = 4h²/(π²κ) is the slowest mode for a fixed-temperature top and a fixed-flux base. That is
consistent with the steady model's fixed basal heat flow, so it is defensible. Say that the real
response also involves the mantle lithosphere (slower) and the radiogenic heat (England &
Thompson's 20–50 Myr is mostly radiogenic). The numbers check out: 35/50/65/70 km → 16/32/54/63
Myr, and 7 km → 0.6 Myr.

**8. Mafic melting: thickness bookkeeping, fertility, arc double counting (§6.2).**
- The plan does not say what thickness the melt keeps. If the residue leaves as
  `(1 − φ_m)·t` and the melt stays in the column at the eclogite density, the TTG adds almost no
  volume. Real TTG at about 2700 kg/m³ is about 28% larger than the same mass of eclogite.
  *Suggestion:* remove the full `t` at ρ_e and add back `φ_m·m` at the column density (mass is
  exact either way). This matters for the volume metric and for buoyancy.
- `φ_max = 0.4` assumes hydrous amphibolite. Old dry granulite yields much less. Make
  `φ_max` a parameter and run a sensitivity check (0, 0.2, 0.4) on 2–4 seeds.
- Double counting: #266's continental arc composition (0.63) is already the *net* composition
  after its cumulates founder, with 2× the arc crust implied. The plan now places a 0.2-felsic
  cumulate base on these arcs. That base founders again (a #266 caveat) **and** now yields φ_m
  felsic melt, a second conversion from mafic to felsic for the same differentiation.
  *Suggestion:* report foundering and melt from columns that received arc crust in the last
  ~50 Myr as a diagnostic, and state the size of the effect. If it is large, give the arc
  cumulates less mafic composition or a "spent" flag.

**9. Defining `Cohort::mafic` against carbonate (§4).**
Carbonate is neither felsic nor mafic. `remove_clastic` keeps the carbonate and changes its
fraction, so "keeps its fraction on removal, like the carbonate fraction" is wrong for that
path. Metamorphism and collisions remove CO₂ from the sediment mass.
*Suggestion:* define `mafic` as the mafic fraction of the **clastic** part:
- mix it weighted by clastic mass;
- `remove_clastic` keeps it;
- new crust from sediment gets felsic `= (clastic·(1 − mafic) + carbonate_left) / mass`, which
  keeps today's convention that carbonate and marble count as felsic.

Unit-test that metamorphism of mafic, carbonate-bearing sediment conserves felsic mass.

**10. Metasediment and the top layer under erosion (§1, §4).**
`thin_from_top` removes metasediment first (as pure felsic material), while the layers lose
mass at the top layer's blend `f₀`. So the metasediment tracer and the felsic mass now leave at
different rates. This is safe for `metasediment ≤ felsic`, because metasediment falls faster,
but `basement()` must take the metasediment out of layer 0's felsic part (spilling to layer 1),
not out of the bulk, for the basement's layers to be consistent.
*Suggestion:* write down the invariant, `metasediment mass ≤ bulk felsic mass` (only bulk; with
relative-depth mixing it cannot be guaranteed per layer), and how `basement()` builds its layers.

**11. The evaluation cannot attribute the result (§9).**
Four mechanisms change at once: the lag, layered eclogite, erosion composition, and melting.
#266's evaluation also asked for a diagnostic the plan does not include.
*Suggestion:*
- Add ablations on k2 (8 seeds each, on GitHub runners): `thermal_lag=0` and `basal_melting=0`
  (and possibly `mafic_melt=0`).
- Add the diagnostic of foundered mass by column thickness bin (and by `T − T_ss`) that the #266
  evaluation asked for (its §2d). The #266 deficit extended to 35–45 km columns and to area,
  where the lag does little: τ is about 20 Myr, and foundering at about 640 °C is slow anyway.
- State a prediction and what happens if k2 still loses well over main's 4%. Sebastian then has
  a decision with numbers rather than a surprise.
- Report the cap/thickness distribution too, because basal melting is meant for 50–75 km.

## Minor

12. **Justify relative depth by pure shear.** Sheet flow, the dominant mixing path, is
    pure-shear-like, and pure shear preserves relative depth. Add this as the main argument; it
    is stronger than "what a cell mean looks like". Mixing columns with identical boundaries is
    exact and causes no diffusion; say so too.
13. **Radiogenic heat from the layer profile.** `T_ss` still uses the bulk felsic fraction with
    the felsic material assumed on top. Felsic melt moving up concentrates the heat producers
    and should cool the deep crust; this stabilising feedback (Sandiford & McLaren) is lost.
    Optional: compute the felsic heat term from the layers (each layer's felsic thickness at its
    depth).
14. **Weathering sees the bulk.** `exposed_mafic()` (planet.rs:1308, 1490) stays bulk-derived,
    as Sebastian decided, but deeply eroded orogens that expose the 0.2 layer still weather as
    felsic. Report `top_felsic` statistics so that a later change is informed.
15. **Crustal flow as a vertical slice.** Channel flow physically takes the hot mid and lower
    crust, not a slice. The slice is acceptable (main does the same); name it as a
    simplification, with "take from the lower layers" as a later option.
16. **Arc criterion.** The code chooses 0.25 or 0.63 by `upper_is_oceanic`
    (boundaries.rs:654), not by "thickened crust". Fix the plan's wording.
17. **Mafic melting only below `z_t`, felsic melting only to layer 0.** These are
    simplifications (amphibolite also melts above the garnet-in depth). Fine, but list them.
18. **Numerics.**
    - Skip zero-width intervals in the union of boundaries.
    - Renormalise Σ share = 1 after each operation.
    - Compute boundaries as cumulative sums once.
    - Treat layers below 1e-9 explicitly in Ward merging and in `remove_top` (a layer eroded to
      zero must be deleted, not left at −1e-17).
    - The accumulator of capacity 8 with Ward compaction is order-dependent but deterministic;
      sheet flow is serial, so the state hash stays reproducible. Keep it that way: no
      `par_iter` over mixtures.
19. **Churn in tests and constructors.** About 20 `Crust { felsic: 1.0, … }` literals in test
    modules (weak_zones, dynamics, events, polarity, deformation, sheet, volcanism, eclogite)
    will break. Add `Crust::with_felsic(f)` or a `Layers::uniform` default, so the diff stays
    mechanical.
20. **Runtime.** Crust grows from 128 to about 200 bytes, and `basement()` (copied in every
    `is_continental*` call) gets dearer. Add a runtime row comparing k2 with pr266 (seconds per
    1000 Myr from `runs`), and avoid `basement()` copies in hot loops where `metasediment == 0`
    (already short-circuited).
21. **History codec.** Add the new channels as `f32`/`u8` like the existing ones, add a codec
    round-trip test for them, and keep the cell panel rows text-only. That matches the UI
    guidelines; no new touch targets.
22. **Plume crust.** The note "flood basalts would put mafic rock on top" is fine. If later
    wanted, split extrusive/intrusive with about 10–20% on top.

## Answers to the specific questions

1. **The merge is exact.** Relative-depth union plus mass-weighted intervals is linear in the
   profile, so it is associative and commutative until Ward compaction. Ward merging is exact
   in mass and felsic mass. The worked example is correct: 0.724/0.16, total 0.630; index
   mixing gives 0.642/0.20. Gaps where the plan is unclear or wrong: findings 2, 9, 10 (sediment
   paths, carbonate, metasediment) and the ambiguity between shortening and sheet flow in
   finding 4. Layers cannot drift out of sync with thickness or density, because shares are
   mass fractions of a single column density; foundering at ρ_e changes only the column density,
   as now.
2. **Thermal lag.** τ is defensible (finding 7). Prefer a thermal thickness to absolute
   temperature with a NaN sentinel. Do not lag advective heating on stretching. Oceanic cooling
   is unaffected (τ ≈ 0.6 Myr).
3. **Basal melting** needs the residue floor, a heat budget, and a split at the solidus
   (findings 1, 5, 6). Coupling mafic melting to foundering is a reasonable simplification, but
   the melt's thickness, its fertility and the arc double counting need attention (finding 8).
4. **Sediment composition.** Use a same-step transit pool instead of the lagged formula
   (finding 2), and define `mafic` on the clastic part (finding 9).
5. **Runtime, determinism, codec, tests.** Runtime is modest but should be measured. The run
   stays deterministic if tie-breaking and serial accumulation are kept. The codec goes to
   VERSION 20 after merging main. Tests: findings 18 and 19.
6. **Evaluation.** Volume comes first, which is right. It needs ablations, the
   foundering-by-thickness diagnostic, a consistent base, and a stated prediction (findings 3
   and 11).
