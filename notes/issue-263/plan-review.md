# Review of notes/issue-263/plan.md (independent, read-only)

Reviewed against HEAD e57c6b6 (main 8972099 + cap counter) and the uncommitted work-in-progress
diff in the worktree (arc_felsic, composition_density, continental_share, exposed_mafic, start
felsic 0.63), which already implements steps 2 to 4.

## Must-fix

1. **Arc roots almost never founder at normal arc thickness, so arc crust stays at 0.21.**
   `moho_temperature` (eclogite.rs:240-256) has no magmatic heat. Arcs get
   `max(steady continental geotherm, half-space cooling)`. A hand estimate with the default
   parameters, for a column with felsic 0.21 and density 2898:
   - **45 km:** Moho about 640 °C, transition about 37 km. τ_reaction is about 140 Myr and
     τ_drip about 900 Myr, so about 1 Gyr in total: in effect nothing founders.
   - **55 km:** Moho about 780 °C, τ about 4 Myr: fast.

   So the root founders only once the column is about 50 km or thicker. Intra-oceanic arcs are
   20 to 35 km on Earth, and the model's arcs are probably similar. They will keep felsic 0.21
   (continental_share 0.33) forever. On main they mature: arcs on crust thicker than 12 km add
   felsic 1.0 (boundaries.rs:650-660). The input value 0.21 assumes 2/3 of the arc mass founders
   (J&S), but whether that happens is now decided by thickness and Moho temperature, which do
   not see the arc's heat. The two are inconsistent. Consequences:
   - Arc-built crust is no longer `is_continental_origin`. Crustal flow (boundaries.rs:206/231),
     collision bands (deformation.rs:90), rifting and breakup (breakup.rs:563,
     boundaries.rs:862) and orogeny marks all exclude it.
   - At 2898 instead of 2800, arcs need about 24.6 km instead of about 19.8 km to reach
     `CONTINENTAL_BUOYANCY`, and about 16.4 km instead of about 13.2 km for
     `SUBDUCTION_RESISTANCE_BUOYANCY` (crust.rs:52-57, dry_response). So more arc crust subducts.

   Continental growth and the continental-crust volume can fall substantially. Before the
   8×1000 Myr runs, do one of these:
   - (a) Add a physical arc heat source: active arcs have Moho temperatures of about
     900-1000 °C (e.g. via `reheated`, or an arc magmatic term in `moho_temperature`).
   - (b) Apply the J&S differentiation at the arc: add the andesitic 1/3 (felsic 0.63,
     density 2800) and book the 2/3 cumulate as foundered (ledger `EclogiteFoundering`) in the
     same step.

   At minimum, add a cheap check first: a unit test or table of foundering time against arc
   thickness, plus the arc-thickness distribution on main.

2. **The meaning of `arc_crust_per_subduction` changes silently (net versus gross).** Its doc
   (mod.rs:135-139) derives 500-800 m from arc growth rates of 30-90 km³/km/Myr. Those rates
   come from present arc crustal volumes, so they are *net* crust, after foundering. The plan
   keeps the volume and calls it "crust emplaced". If 2/3 founders, net arc growth falls 3×.
   If it does not (item 1), arcs are only denser. Pick one consistently:
   - emplace 3× the volume at felsic 0.21 (J&S: magma flux about 3× crust production), or
   - keep 1× as net crust at felsic 0.63 (option 1b).

   Leaving it as is amounts to a hidden factor-of-3 change.

3. **Step 5 has hidden deletes that the plan does not mention.**
   - `add_crust_with_carbon` always ends with `thin_from_below(total.min(max_thickness))`
     (crust.rs, about l.590 on HEAD). In `apply_additions_inner` a sample already over the cap
     gets `fitting = 0`, but `add_crust_with_carbon(0, …, max_thickness)` is still called
     (boundaries.rs:1239 and 1281), which trims the whole column back to 75 km. Once step 5
     leaves crust above the cap, every later addition on that sample deletes it again. The
     counter does not see this, because remaining stays 0, though `change` and AdditionsLost
     do.
   - The same trim applies in metamorphism (mod.rs:2112, guarded only by `room`) and in
     crustal-flow receivers (boundaries.rs:338).

   Fix: skip zero-thickness adds, or cap at `max(max_thickness, current thickness)`. Add a test:
   crust over the cap keeps its mass when more crust is added.
   - **The `total_weight <= 0` path** (boundaries.rs, about l.1180) still drops the whole
     addition, for example when an arc's cells all border a reversed segment. Either keep it
     (nearest sample) or document it as a remaining loss.

## Should-consider

4. **The meaning of `felsic_heat_production` changes.** The doc (eclogite.rs:91-93, value
   0.9 µW/m³) calls it *bulk continental crust*. It now applies only to the felsic 63%. The
   bulk drops to about 0.64 µW/m³, and the Moho of a 35 km continent cools by about 35 °C (more
   in orogens), which slows the continental foundering this issue wants. The consistent felsic
   end member is (0.89 − 0.37·0.19)/0.63 ≈ **1.3 µW/m³** (R&G upper 1.65, middle 1.0, lower
   0.19). Also, `RADIOGENIC_DECAY_SHARE = 10/35` (eclogite.rs:259) was scaled to a 35 km felsic
   layer. The felsic layer is now about 22 km, so h_r becomes about 6 km instead of 10.
   Re-derive both, and update the eclogite.rs module doc (l.29-32), which says continents are
   all felsic.

5. **Material with felsic 1.0 now counts 1.59× as "continental".** `continental_share` is
   felsic/0.63, but accreted wedges (boundaries.rs:755, felsic 1.0 with metasediment 0.0, so
   `basement()` does not strip them) and metamorphosed sediment (mod.rs:2112, (1.0, tracked))
   keep 1.0. An oceanic column with 32% wedge or metasediment mass now passes
   `is_continental_origin_column` (main needed 50%). This affects crustal flow, bands, rifting,
   `resists_subduction` (crust.rs:476) and the trench statistics (boundaries.rs:1390).
   Compositionally it is defensible (sediment is about upper-crust composition), but it is a
   behaviour change. State it in the plan, add a test, and check the accreted-margin and
   filled-basin statistics.

6. **The J&S citation states more than J&S support.** J&S's input is *primitive arc basalt*
   (about 51% SiO₂), and the foundered complement is ultramafic (about 46%). In the
   two-end-member scheme the arc input would then be felsic ≈ 0.03 and the foundered material
   negative. The 0.21 (about 53.9% SiO₂) is a closure of the model, which founders pure "mafic"
   (f = 0, about 50.5%). It is defensible: bulk intra-oceanic arc crust is about basaltic
   andesite, 52-55% (IBM: Tatsumi et al. 2008, Kodaira et al. 2007), and that is the better
   citation for the input composition. But the plan should not say J&S give 53.9%. The R&G
   numbers check out: f = (60.6−50.5)/(66.6−50.5) = 0.627, and the layer mass weights 0.317/0.296/0.388 give the same.

7. **Density consistency is only partial.** `OCEANIC_DENSITY` is 2900 at felsic 0, but
   `composition_density(0)` is 2950, and foundering always removes at
   `max(2950, column density)` (eclogite.rs:349). Oceanic-crust-plus-arc mixtures that founder
   leave residues lighter than their composition implies. This is the same mechanism the plan
   fixes for arcs, but smaller. At least document it; or clamp residues at
   `composition_density(felsic)`, or remove at the column's composition-consistent mafic density.

8. **Exposed rock for weathering.** `exposed_mafic = 1 − continental_share` gives continents 0
   as before, but it changes in two places, and both shift the silicate-weathering and O₂-demand
   balance and with them pCO₂ and T:
   - Continental arcs and continents mixed with arc input go from 0 to above 0. An Andes-like
     30% arc addition gives about 0.2.
   - Oceanic arcs go from 0.6 to 0.67.

   The mapping is defensible: exposed arc rock is andesitic, and a cell mean is a lateral mix.
   But it is linear in the column composition, not the "felsic on top" layering the plan cites.
   Say so, and include the weathering-flux split (felsic/mafic cation supply) in the metrics.
   It is not tuning.

9. **Continental lower crust is now a new mass sink, and removing the cap affects plateaus.**
   - For a 60 km orogen at f 0.63, the estimate gives a Moho of about 950 °C, a transition at
     about 49 km, and about 11 km of mafic crust beneath it. That founders in a few Myr. This is
     intended (Puna, Tibet).
   - The felsic fraction then only ratchets up (nothing but arc mixing lowers it), so continents
     drift towards felsic 1. That is plausible for thickened belts, but add continental volume
     and continental felsic fraction over time as metrics (the plan has the latter).
   - In the model, foundering *lowers* the surface, because eclogite counts at crust density
     before it is removed.
   - Removing the cap takes away one limiter of the #256/#260 plateau runaway. Felsic crust over
     75 km is limited only by crustal flow (mobility saturates at 60 km and flows only into
     receivers below 75 km, boundaries.rs:294) and by erosion. Define the trigger for adding
     basal melting or flow enhancement now, e.g. more than X% of continental area above 75 km
     or a highest-land threshold, so the decision is not ad hoc after the runs. A physical
     option: the column's `moho_temperature` above the felsic dehydration solidus (about
     800-850 °C) raises crustal-flow mobility.
   - Where the leftover goes: "nearest ring first" puts all of it on ring 0, the trench cell.
     That can make single-cell spikes. Spreading it by the profile weights, ignoring the cap,
     would avoid them.

10. **Smaller paths that change behaviour.**
    - Plume `mafic_column_limit` (volcanism.rs:364): continents now hold about 13 km of mafic
      crust, so continental LIPs get about 27 km of room instead of 40, and thick arcs less
      still. This is probably right, but note it.
    - `filled_basin` (planet.rs:2295): continental arcs (share below 0.8) now count as filled
      basins in the sediment-reservoir statistics. This is diagnostic only.
    - The "felsic mass" statistic and the #239 felsic balance start at 63% of main, so base
      and comp are not directly comparable.
    - The cell-dump column `felsic` (main.rs:2405) changes meaning for analysis scripts.

## Fine

- The two-end-member closure is self-consistent. composition_density(0.63) = 2800 and
  FELSIC_DENSITY ≈ 2719 (granite 2650-2750). Foundering 2/3 of a 0.21/2898 column at 2950
  leaves exactly 0.63/2800. I checked the plan's claim of residues of about 2600 on main
  (0.4 at 2800): it is about 2602.
- Start continents at 0.63 and density 2800: the start topography is unchanged.
- `continental_share` keeps the thresholds 0.5, 0.2 and 0.8 at their old continental-mass
  meaning for continent and ocean mixtures (felsic 0.315 equals 50% continental crust by mass).
- I grepped `felsic` across src. Outside tests, the only felsic 1.0 sources left after the
  diff are the accreted wedges and metamorphism (item 5). The tracer is used for FloorMix
  (mafic weighting, unaffected, because continents have no sea floor), the sheet and topology
  mixing (by mass, fine), `moho_temperature` (item 4), `mafic_below` and
  `remove_mafic_from_below` (intended), the plume limit (item 10) and the viewer FELSIC flag
  (changed).
- The evaluation design (base/comp/final, cap counter as the baseline, Mann-Whitney for added
  seeds) is sound. Add the following to the metrics:
  - the arc-crust felsic and continental-share distribution,
  - the arc-column thickness distribution,
  - the share of arc crust ever reaching continental_share above 0.5,
  - continental crust volume over time,
  - the weathering split.
- No tuning is hidden in 0.63 or 0.21 themselves: both are literature-derived. The one
  tuning-shaped gap is item 2 (the arc volume semantics).
