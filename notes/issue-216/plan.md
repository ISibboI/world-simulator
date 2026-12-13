# #216: plume melt weakens sliding and closing too — plan

Stacked on #214 (PR #256, `agent/issue-214` 0edb0ea). Background: #195, #51, #144 point 3
([causes.md](https://github.com/ISibboI/world-simulator/blob/agent/issue-144/notes/issue-144/causes.md#point-3-plume-weakening)),
#214 ([results.md](../issue-214/results.md)). Literature from memory is marked *mem.*

## Today

- Plumes weaken the lithosphere in two ways:
  - **thermal reset** (`reheat_above_plumes`): the thermal age is reset to 25 Myr at the head
    centre; it is carried with the plate and enters `lithosphere_strength` (all modes);
  - **magma** (`weak_zones::magma_weakening`, mantle frame): factor 0.1 at full supply, head
    (radius ~1000 km, plume age < 20 Myr) or tail (~500 km), on the **opening** strength in the
    breakup only (`breakup.rs`: `tension = dyked(s, magma)`, `shear = s`, closing `k·s`), and
    on the viscosity of the deforming plates (isotropic, unchanged here).
- #144: the thermal reset is plausible as is; the weakening that matters is melt weakening.

## Physics

1. **Opening is special (kept).** Dykes open against the least principal stress and take up the
   extension of the brittle layer; any steady magma supply suffices, tails included (Afar,
   Iceland). Buck 2004/2006, Bialas et al. 2010: ~0.1 of the amagmatic force.
2. **Melt-pervaded rock is weak in every mode.** Partially molten rock loses most of its
   strength once the melt is interconnected: Rosenberg & Handy 2005 (*mem.*): aggregate
   strength falls by ~60–80 % between 0 and ~7 vol% melt (the melt connectivity transition,
   MCT), much less beyond until the solid-to-liquid transition. Olivine: viscosity
   ∝ exp(−αφ), α ≈ 25–45 (Mei et al. 2002; Hirth & Kohlstedt 2003, *mem.*), 0.04–0.17 at 7 %;
   melt segregates into melt-rich bands that localise shear (Holtzman et al. 2003, *mem.*).
   In the brittle part, melt at near-lithostatic pressure in a connected fracture network lowers
   the effective normal stress on faults of every orientation (pore-pressure argument), which is
   the "magmatic weakening" that plume-induced subduction initiation needs (Ueda, Gerya &
   Sobolev 2008; Gerya et al. 2015; Baes et al. 2016, *mem.*). So sliding and closing weaken
   too, but less than opening (no dyking on top).
   - **Factor at full pervasion:** `MELT_PERVADED_STRENGTH = 0.3` — the R&H drop at the MCT
     (the conservative end; olivine exp(−αφ) would give 0.04–0.17). Applied to the
     depth-integrated strength in sliding (and thus closing, `k·s`).
3. **Pervasive melt needs a plume head, not a tail.** The melt fraction reaches the MCT only
   where large melt volumes cross the lithosphere: LIPs (10⁶–10⁷ km³ within 1–5 Myr, mostly
   intrusive — underplate and sills; Courtillot & Renne 2003; Bryan & Ernst 2008, *mem.*).
   Tails move melt through focused conduits: the Hawaiian lithosphere keeps the elastic
   thickness of an unheated ~80–90 Myr plate (Watts & ten Brink 1989; Watts 2001, *mem.*).
   → head stage only, with the head's melt intensity:
   `m_t = magma_intensity(plume)` (= `head_growth`, rising while the head arrives, plume age
   0–10 Myr) × `exp(−(age − 10)⁺ / τ)`, **τ = 3 Myr** (main LIP pulses 1–5 Myr), so it fades
   well inside the 20 Myr head stage.
4. **Decay when supply stops.** km-scale sills/underplate (5–10 km) freeze by conduction in
   `h²/(π²κ)·(1 + L/(c ΔT))` ≈ 0.3–1 Myr, i.e. within one 1 Myr step; the plate moves
   ≲ 50 km (< ½ cell) in that time. So the melt is evaluated where the head is now (mantle
   frame, like the opening factor), and its decay is (a) the end of head magmatism (τ), (b)
   lithosphere leaving the footprint (frozen within a step). No carried state (it would change
   nothing at this grid and step; adding one would be a rule that only looks physical).
   Lasting effects of the plume stay where they are: the thermal reset (carried, heals over
   100 Myr).
5. **No melt under thick keels.** Decompression melting needs the lithosphere to be thinner
   than the melting depth `Z` (180 km, `volcanism.melting_depth`); plume melt is channelled to
   thin spots (Thompson & Gibson 1991; Sleep 1997, *mem.*). Gate:
   `g = clamp((Z − L)/(Z − L_plate), 0, 1)` with `L` the thermal lithosphere thickness of the
   sample (ocean `L = thermal · 110 km`; continent `L = thermal · L_cont(orogenic, craton)` of
   #214). Ocean, fertile continent and belts: g = 1; full keels (250 km): 0.
6. Spatial taper: `(1 − (d/R)²)` over the head radius, as heating and magma do.

`m = max over plumes of taper · m_t`, and per sample
`melt = 1 − m · g · (1 − MELT_PERVADED_STRENGTH)` ∈ [0.3, 1].

## Changes

1. `weak_zones`:
   - `melt_supply(plumes, r) -> f64` (pervasive head melt, 0–1, mantle frame);
   - `melt_strength(crust, time, supply, params) -> f64` (the factor above, with the gate);
   - `StrengthTerms` gets `melt` (1 without plumes); `combine_strength(thermal, continental,
     rifted, melt)`; a positional `Simulation::strength_at(cell)` / `lithosphere_strength(cell)`
     include it. The pure `lithosphere_strength(crust, time)` stays melt-free for code without
     a position (collision bands; their floor 0.5 makes the factor moot there).
2. `breakup.rs`: `shear = s · melt`; `tension = min(dyked(s, magma), s · melt)`; closing
   follows the shear (`k · shear`).
3. Min-cut splits (initiation/plume rifts): their cell strength includes `melt`.
4. Parameters: `pervasive_melt_strength` (0.3; 1 disables, for the baseline/attribution run)
   and `head_melt_time` (3 Myr).
5. Diagnostics: the `split_boundary` line gets `melt=b/p` (cells with `m·g > 0.05`) and the
   breakup statistics count splits whose new boundary crosses a melt zone.
6. View: `CellInfo::strength_melt` (codec channel), included in the shown strength; the
   strength mode gets a "Melt" term; the weakness classification maps melt to "Plume".
   No layout change for touch/phone beyond one more list entry (UI guidelines unaffected).
7. Tests: factor bounds and gate (keel ⇒ 1, ocean ⇒ 0.3 at the centre at peak), tail ⇒ 1,
   decay after the head, breakup shear lowered above a head, opening ≤ sliding.

## Evaluation

Barren default, 8 seeds × 1000 Myr, `--snapshot-interval 100 --cell-dump`,
`RUST_LOG=info,split_boundary=debug,world_simulator::tectonics::breakup=debug`:
- **216** (new code);
- **216-off** (`--set tectonics.pervasive_melt_strength=1`): must be bit-identical to #214 in
  the simulation (check against #214's `runs-b` summaries), gives the melt-zone counts of the
  baseline;
- **bound** (`pervasive_melt_strength=0.05`, `head_melt_time=10`): an upper-bound sensitivity,
  not a candidate;
- main: #214's `runs-main2` logs (cheap).

Metrics (scripts of #144/#214 in `notes/issue-214/`, extended): largest plate (mean, max), plate
count, supercontinent dispersal (largest continental mass), breakups through melt zones vs ridge
flanks vs belts (split table), plume rifts and plume splits per 100 Myr, weak-zone composition
(cells.py), collision length, felsic mass, sea level, land, temperature, pCO₂, carbon closure,
runtime.

**Expectation (honest):** the effect is small. At any time ~0.5 heads are in their pervasive
phase; their footprint (~3 × 10⁶ km², ~0.6 % of the surface, mean taper 0.5) is a small part
of a plate-wide section. Sections through a head lose up to ~20–40 % of their strength in
shear; plume splits should rise, the largest plate and dispersal change at most within noise.
If so, that is the result: melt weakening is physical but transient; it does not fix
supercontinent dispersal on its own.

## Revision (after the [plan review](plan-review.md))

| Review point | Decision |
|---|---|
| 1 gate fooled by the plume's own reheating | **Fixed.** The gate uses the lithosphere thickness from the age since formation/stretching (`Crust::age`), not the plume-reset strength age (test: a reheated full keel stays at factor 1). |
| 8 floor and dyking base | **Fixed.** Per cell: intact `s0` (no melt, no magma), sliding `s_m = max(s0·melt, min(0.05, s0))`, opening `min(dyked(s0, magma), s_m)`; plume rifts dyke `s0`, not `s_m` (no 0.3 × 0.1 stacking). |
| 2 two lid models | Documented: volcanism's `lid_factor` keeps its fixed 130 km continental lid; the melt gate uses #214's keel. Unifying is a volcanism change (out of scope). |
| 3 0.3 from ductile data | Documented as uncertain within ~0.05–0.5 (the brittle core weakens only by melt pressure, Gerya/Ueda); the **bound** run uses 0.05. |
| 4 Hawaii vs tail thermal reset | Acknowledged inconsistency of the existing thermal reset (#144 judged it plausible); not changed here. |
| 5 pulse on the ramp | **Changed:** the supply is a pulse centred on the arrival (LIP eruption, age 10 Myr), `exp(−|age − 10|/τ)`, τ = 3 Myr (~6 Myr effective window). |
| 9 collision bands | Text corrected: bands could drop from 1 to 0.5 with melt; left out because `band_strength` has no position and heads at collisions are rare. |
| 10 sheet magma | Noted: the deforming plates apply the isotropic 0.1 magma factor to tails as well, which the new physics argues against; proposed as a follow-up, not changed (deforming-plate recipe stays as #214 left it). |
| 11 off switch | Checked by state hashes against #214's runs. |
| 13 mechanism metrics | `split_boundary` gets `melt=b/p`; breakups through melt zones counted per cause (closing separately); deterministic unit test with a head (`plume_head_melt_weakens_sliding_and_closing`). |
| 14 gate off | Not run (the gate matters only for keels, ≤ 20 % of continental cells). |
