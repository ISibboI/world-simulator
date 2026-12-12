# #263: mafic lower continental crust — plan

Project goal: an Earth-like planet, not Earth. Physics over tuning; ~110 km cells (a column is a
cell mean). Barren preset, epoch-0 start.

## The problem in the model

- `Crust::felsic` is used as two different things:
  1. the **column's felsic mass fraction**, with the mafic part at the base (the #261 eclogite
     step founders `thickness × (1 − felsic)` below the transition), and
  2. a **"continental-type material" share**: start continents and continental arcs are 1.0,
     intra-oceanic arcs 0.4, thresholds `felsic > 0.5` decide "continental origin",
     `1 − felsic` is the mafic share of the *exposed* rock for weathering, O₂ demand, regolith.
- So continents have no mafic lower crust, and #261 never acts on them.
- Densities are independent of the tracer: continental crust 2800 kg/m³ (already a bulk
  value: upper ~2700, lower ~3000; Christensen & Mooney 1995 ~2830), arc crust 2800 regardless
  of composition, the foundering removes mafic crust at ≥ 2950.

## Literature (two end members: felsic = upper crust, mafic = basalt/gabbro)

- Bulk continental crust 60.6 wt% SiO₂, upper 66.6, middle 63.5, lower 53.4 (Rudnick & Gao 2003).
  With felsic = upper crust (66.6) and mafic = basalt (~50.5): bulk felsic fraction
  (60.6 − 50.5)/(66.6 − 50.5) = **0.63**; lower crust ~0.2, middle ~0.8. Lower ~39% of the mass.
- Arc crust forms from basaltic melt; the cumulates that founder have ~2× the mass of the
  andesitic arc crust that stays, and andesitic crust + cumulates = primitive arc basalt
  (Jagoutz & Schmidt 2013, EPSL 371, Kohistan); magma flux ≈ 3× crust production. So the arc
  input, as a felsic fraction, is 0.63 / 3 = **0.21** (≈ 53.9% SiO₂, basaltic andesite);
  foundering of 2/3 of it leaves andesitic (continental) crust.
- Thick felsic crust does not founder (≤ ~3.1 g/cm³ against ~3.3), it melts at its base and
  flows laterally (Lee & Anderson 2015; Ducea; Kay & Kay 1993).

## Changes (revised after the plan review, `plan-review.md`)

The review showed that arc input at 0.21 would rarely founder at arc thicknesses: the model's
Moho temperature has no arc magmatic heat (a 45 km arc column: Moho ~640 °C, ~1 Gyr), and
the hot transition lies deeper (~46 km at 900 °C). It also pointed out that
`arc_crust_per_subduction` is calibrated on present arc crust volumes (net crust), so emplacing
basaltic andesite at that volume would be a hidden 3× cut of net growth. Hence:

1. **Measure first (main + counters only):** additions that lost crust at the cap
   (`additions_lost_events`) and additions dropped for lack of receiving crust
   (`additions_unplaced_events`), logged per snapshot; the lost mass is the ledger term
   "additions lost". 8 seeds × 1000 Myr; this is the baseline.
2. **One composition model in true felsic mass fractions.**
   - `CONTINENTAL_FELSIC = 0.63` (Rudnick & Gao). Felsic end member density ~2719 kg/m³ implied
     by bulk continental crust at 2800 with the mafic end member at 2950 (`MAFIC_DENSITY`, what
     #261 removes); `composition_density(f)` mixes by volume.
   - **Continental arcs** (and arcs on crust thicker than normal oceanic crust, as on main)
     add bulk continental crust, `felsic = CONTINENTAL_FELSIC` at 2800 kg/m³: the net arc crust
     (andesitic) whose cumulate root (~2× its mass, Jagoutz & Schmidt 2013) founders during arc
     activity in the hot, thick arc lower crust (Jull & Kelemen 2001; Kelemen & Behn 2016). That
     is a sub-step, sub-grid process the model's thermal state cannot resolve; its implied flux
     (2× the arc crust) is logged as a diagnostic, not as crust. What the arc crust still has —
     its mafic lower third — founders through #261 where the crust is thickened further
     (Andes/Puna-type), which raises the felsic fraction above 0.63 locally.
   - **Intra-oceanic arcs on normal oceanic crust** keep their main value in true units:
     0.4 × 0.63 = 0.25 (≈ 54.5 wt% SiO₂, basaltic andesite, IBM bulk crust; Tatsumi et al. 2008).
     Their crust is too thin (< the ~40–46 km transition) for the root to founder.
   - Densities of arcs unchanged (2800): neutral for isostasy and subduction resistance.
   - **Alternative tested for the decision (variant X):** all arcs basaltic andesite (0.21, at
     `composition_density`), 1× volume, roots founder only through #261.
3. **Start state:** initial continental crust `felsic = CONTINENTAL_FELSIC`, density unchanged
   (2800 is already the bulk density): start topography unchanged. It is the J&S steady state
   of the arc process and Rudnick & Gao's bulk crust; nothing else changes at epoch 0.
4. **The tracer's other uses** go through `Crust::continental_share() = min(1, f / 0.63)`
   (thresholds 0.5 continental origin and sediment-loaded margins, 0.2 trench sediment, 0.8
   filled basins, viewer flag) and `Crust::exposed_mafic() = 1 − continental_share()`
   (weathering, O₂ demand, regolith, rendering). For all crust types of main the share equals
   main's tracer value, so these keep main's behaviour; only felsic-1.0 material (metasediment,
   accreted wedges) now counts as 1/0.63 of continental crust, which is compositionally right
   (sediment is upper-crust-like) and documented.
   **Radiogenic heat** keeps its distribution: the felsic end member produces
   (0.9 − 0.37 × 0.2)/0.63 ≈ 1.31 µW/m³ (bulk crust stays 0.9; Rudnick & Gao layers 1.65/1.0/
   0.19), and its e-folding depth stays 10 km for 35 km of continental crust (share of the
   felsic layer 10/(35 × 0.63)). Moho temperatures of continental columns stay within ~5 K
   of main at 35–65 km.
5. **Remove the delete** in `apply_additions`: what does not fit after the spill stays on the
   reached samples, spread by the profile weights, beyond the cap. `add_crust` no longer trims
   crust a column already had (it trimmed over-cap columns back to 75 km whenever anything,
   even nothing, was added). Thick roots with mafic material founder (#261); thick felsic crust
   is limited by the existing lateral crustal flow and erosion. **Trigger for adding basal
   melting** (set before the runs): continental crust thicker than 80 km in > 0.01% of cells
   (dumps ≥ 500 Myr, mean over seeds), or a thickest column that keeps growing through the run.
   Additions without receiving crust (no sample of the plate within reach) stay dropped and
   counted; they are not the cap.
6. **Diagnostics:** felsic fraction of continental and of transitional crust, foundering from
   continental crust, implied arc cumulate flux.

## Evaluation

8 barren seeds × 1000 Myr, snapshots + cell dumps every 100 Myr:
`base` (main 8972099 + counters), `comp` (steps 2–4, cap kept), `final` (+ step 5),
`altx` (variant X with the cap removed).
Metrics: continental felsic fraction over time; continental crust volume and share;
arc (transitional) felsic fraction; foundering flux (all / continental); thick-crust
shares (> 40 km mafic, > 50 km continental, > 75 km); highest land, land p99; sea level, land,
T, pCO₂; plates; cap hits and mass; ledger and carbon closure; runtime. Per-seed paired
comparisons are indicative only (chaotic divergence); seeds added later are evaluated as a
separate batch (Mann–Whitney U on per-seed means).
