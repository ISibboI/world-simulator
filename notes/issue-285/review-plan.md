# #285 plan review (independent)

Reviewed `notes/issue-285/plan.md` against main b4b1c64. Line numbers are main's (the worktree
already has uncommitted implementation edits; where those matter they are mentioned).
Frame: Earth-like planet, physical plausibility and conservation, grid effects accepted.

Verdict: the state design (a concentration on `Cohort`, the same paths as `carbonate`/`mafic`)
is right, and the path table is nearly complete. Two things must be fixed before the evaluation
can be read: the expected sign of the mantle term (1), and how the deposit composition is
defined when transit is negative (2). The closure's source term also has to be specified
precisely (3).

## Must-fix

1. **The expected withheld change probably has the wrong sign in the evaluation window.**
   §5 moves felsic sediment and transit into the reference (`withheld += (C F_s − P s m_s)/ρ`).
   Over 500–1000 Myr (3.5–3.0 Ga) the enrichment is a constant E = 0.47 (`felsic_enrichment`,
   thermal.rs:216; the rescale starts only at 2.8 Ga = 1200 Myr). So each kg of felsic sediment
   adds `C F_s (1 − 1.17 E) ≈ +0.45 C F_s` to the mantle term: what the sediment inventory does
   not hold stays in the mantle, as for any felsic crust. In main that mass is outside the
   reference. Two effects compete:
   - (a) metasediment comes back at 1.17 f instead of f, so the crust ratio goes from 0.95 back
     towards 1. That gives the −0.5 TW the plan expects.
   - (b) the sediment stock and transit join the reference, which gives
     `+0.45 C (F_sed + T)`. With withheld ≈ 7.4 TW and crust heat ≈ 11.3 TW (#278 results
     §3), C F_crust ≈ 17 TW-equivalent. A sediment stock of 5–10 % of the felsic crust then
     gives +0.4 to +0.8 TW.

   The net change can be ≈ 0 or positive, so T_p need not cool. Also, the planet's total
   radiogenic budget (13 TW·factor + C·F) rises by C·(F_sed + T) against main. That is the
   intended correction (main lets erosion shrink the planet's HPE budget), but the plan must
   state it as a consequence of the design.
   Fix:
   - rewrite §1/§5/§9's expectations. §1's "eroded elements leave both the crust heat and its
     complement" is right, but in main that *lowers* the mantle term in the Archean
     (`C − 1.17 P > 0`). The +0.5 TW of #282 comes from (a) alone.
   - log and evaluate withheld split into its crust, sediment and transit parts, and the
     sediment stock's felsic mass. Otherwise the result cannot be interpreted.

2. **Deposit concentration with negative or small transit (compose_deposits,
   mod.rs:1826–1857).** `sediment_transit` can go negative by design: `fraction = min(M/D,
   M/(F+M))`, and `transit = F − (D − given)` (mod.rs:1834–1856) when the deposits exceed what
   was eroded (shared/hidden-sample residuals). The plan's `c_j = (T_j+E_j)/(T_m+E_m)` then has
   a small or negative denominator, which inflates the concentration or flips its sign. Specify
   it like the mafic share:
   - `c_j = (T_j+E_j) / max(T_m+E_m, D)`, with D the deposited mass;
   - compute `given` from the samples' actual change (samples with `sediment <= 0` are
     skipped, mod.rs:1844);
   - `T_j ← T_j + E_j − given_j ≥ 0`;
   - a test with D > T_m + E_m and with T_m < 0.

   The transit's complement `C·T_felsic − P·T_j` with T_felsic < 0 is consistent (it balances
   the extra deposits counted per cell), but state that.

3. **The closure's source term must be the bedrock erosion only.** The sediment ledger is
   `I_sed + I_transit = eroded − …`. Eroded sediment (re-erosion, and the dissolved load) is an
   internal move from I_sed to I_transit. If "eroded" includes it (as §4 row 2 suggests:
   "`s × removed mass` to the eroded pool"), the ledger does not close. The transfer check
   "crust inventory change in the surface phase = −eroded" also needs the bedrock part only.
   Keep `eroded_bedrock` and `eroded_sediment` (and `dissolved`) as separate counters.
   Normalise the residual by `eroded_bedrock`.

## Should-fix

4. **Dissolved load is not `s × removed`.** `s` is per unit of total sediment mass,
   carbonate included, and carbonate holds none (§2). `remove_clastic` (crust.rs:1035–1056)
   removes clastic only, so it must take `s·S/(S − carbonate)` per unit of clastic, or
   equivalently scale the inventory by the clastic kept, as the mafic share does. The
   worktree's draft already does this. Correct the plan text (§4, §8 test). Physically, the
   dissolved load carries K and U (soluble) but hardly any Th (insoluble). Sending all three to
   transit is an acceptable simplification; a per-element "Th stays with the residue" would be
   the refinement. Log the dissolved-load element flux: it is elements without mass entering
   transit, so it raises the deposits' s/f and lowers withheld.

5. **Eroded carbonate becomes felsic mass.** `eroded.felsic += felsic + sediment_removed −
   sediment_mafic` (mod.rs:824) includes the removed carbonate. It enters felsic transit and
   comes down as clastic "felsic" sediment (deposits have carbonate 0). This is a quirk of main.
   With #285 that mass now joins the reference with no elements, so carbonate erosion raises
   the mantle term by C per kg. Quantify it (`carbonate.surface` flux) in the evaluation, and
   either exclude it from the transit's complement or note it as a caveat.

6. **Heat per inventory: use the crust's reference density, not 2700.**
   `felsic_heat_production` is W/m³ of bulk continental crust at `CONTINENTAL_DENSITY` 2800
   (isostasy.rs:37, eclogite.rs:214). Crust heat is `P·thickness·w`, so one unit of inventory
   produces `P/ρ_col` per kg. With ρ_g = 2700 an eroded reference column gains 3.7 % heat as
   sediment and loses it again on burial (metasediment at 2750, mixed column ≈ 2800+).
   2800 (or the column-density convention throughout) makes erosion→burial heat-neutral for
   reference crust. Either way, the closure is exact in element mass only. A TW closure will
   show a density residual, so say so.

7. **Accreted metasediment part (boundaries.rs:765–842).** The scraped-off
   `accreted_column − accreted_sediment` is the top of the lower plate's crystalline crust (its
   metasediment, which lies on top). Main gives the whole wedge `Layers::uniform(1 − …)`, so
   that part counts as felsic 1 with w = 1. Keeping w = f re-creates exactly the error #285
   removes: metasediment that formed from enriched sediment returns at new-crust composition.
   Take its inventory from `loser_crust.layers`' top `accreted_meta/crust_mass` instead (a copy
   and `remove_top`, then the element sum of the removed part). The ledger books the lower
   plate's crust as subducted in full and the accretion adds it back, so this is consistent.
   The effect is small, but it is the physically right choice and costs nothing.

8. **Sediment moved by additions can be lost without a term.** Diffuse shortening carries
   `sediment, cohort` in a `CrustAddition` (boundaries.rs:553–573). `apply_additions_inner`
   drops an addition whose weights sum to 0 (boundaries.rs:1310–1313,
   `additions_unplaced_events`; ledger `AdditionsLost`). Its sediment elements then vanish into
   the residual. Count them (an `additions_lost` element term). The stacked and accreted
   elements are booked at the contact, so their later loss or capping (`thin_from_below` at
   `max_crust_thickness` in `add_crust_with`, crust.rs:861) affects only the crust books. Say
   that in §6.

9. **The evaluation never exercises the rescale or E → 1.** 1000 Myr ends at 3.0 Ga, before
   the rescale (2.8–2.0 Ga) and before the regime where `C − 1.17 P < 0` (the sediment part of
   withheld changes sign). Add a unit test of `rescale_elements` with sediment and transit
   (heat production kept), and 1–2 seeds to ≥ 2200 Myr. Alternatively, state the limitation.

10. **Transit heat is not on any cell.** §5 adds it to `HeatFlow::crust`, but
    `surface_heat_flows` (thermal.rs:508) and the cell maps will not include it, so the cell sum
    differs from the total. Spread it with the deposits or document the gap. Read
    `self.sediment_transit` directly: `felsic_and_sediment()` returns zeros without
    `--material-budget` (mod.rs:1192), and heat must not depend on that flag.

## Notes

11. **Completeness grep.** No other sediment↔crust path was found in main beyond the plan's
    table. The other sediment writes are:
    - test-only seeding (`seed_carbonate_cover`, `#[cfg(test)]`);
    - `Mixture`, `heal_gap`, `stretch_rift_marking`, `topology::merge` (`add_sediment`),
      `sheet::scaled` (keeps the cohort; correct for a concentration);
    - `erode_overriding_samples` (`remove_sediment_to`, boundaries.rs:113–117);
    - all `Crust` literals outside tests (sediment 0, `Cohort::NONE`).

    The residual-only losses are:
    - hidden crust of merged plates;
    - `remove_dead_plates` (topology.rs:464);
    - consumed crust replaced by new sea floor (boundaries.rs:1037–1041);
    - sheet resampling.

    Also: every run starts bare (#245), so initial I = 0 holds.

12. **Bit for bit with the switch off.**
    - The field is all-zero and mixing zeros stays zero.
    - Keep main's exact `Layers::uniform(felsic)` expressions on the off path. Ward's criterion
      ignores elements, so the layer structure is identical anyway.
    - Gate the new heat terms with `if`, not by adding `0.0`. `-0.0 + 0.0` changes the sign
      bit, which is harmless today but fragile.
    - The state hash covers surface crust only (planet.rs:1107). It does not see hidden samples
      or transit, so also diff the whole log (all budget lines) between main and switch-off.
    - The new `sed_hp` dump column changes the dump format even when off. Check the #268/#278
      analysis scripts that read columns by index.

13. **Moho.** "Its heat leaves upward" is loose wording. Sources above the Moho do warm it, by
    `A h²/2k` with a fixed basal flux. The plan's 5–10 K estimate is that term and is right.
    Leaving it out, together with the missing sediment blanket, is fine as a stated caveat.
    Buried metasediment heats through the layers automatically.

14. **Subducted elements to the mantle, not to the arcs.** Agreed. The arc composition (w = f
    of the epoch) already stands for slab + wedge + sediment. Adding the sediment would count
    it twice. A sediment-dependent arc composition (Plank & Langmuir 1998) is a separate
    change. As in #268, the returned elements leave the planet's books: the mantle term is a
    complement, not a reservoir.

15. **Planet-mean deposit composition.** As with #267's mafic share, continental-interior
    enrichment is spread onto deep-sea fans, which subduct. This is acceptable at this
    resolution; mention it as a caveat.

16. **Inventories vs heat coverage.** Closure inventories must sum over all samples (hidden
    included), but heat and withheld are per surface cell (duplicated samples counted k times,
    hidden ones not), as in main. Do not mix the two in the closure.

17. **Draft code.** In the worktree's `apply_surface_change`, the `.max(0.0)` on
    before − after hides sign errors. Prefer a `debug_assert!` and no clamp, so conservation
    is exact and checked.

18. **Evaluation additions.**
    - Withheld split (1).
    - Sediment stock felsic mass and inventory, transit (mass, inventory, sign).
    - s per felsic mass of sediment and of metasediment layers vs 1.17.
    - Element fluxes per path, including dissolved and additions-lost.
    - Eroded-carbonate mass into felsic transit (5).
    - The density residual of the TW closure (6).
    - A switch-off run of this branch next to `ref` (same code, isolates any accidental
      change).
