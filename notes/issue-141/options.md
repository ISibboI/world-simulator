# #141: options for crustal thickness

Investigation for [#141](https://github.com/ISibboI/world-simulator/issues/141), based on the
measurements in [results.md](results.md) (main at 875afa7: barren default, 8 seeds × 1000 Myr).
Citations marked *mem.* are from memory and not re-checked against the paper.

Target: an Earth-like planet, not Earth. Earth's numbers are a check on plausibility, not a
target. Grid: ~110 km cells, 1 Myr steps.

## What the model has now

- **New oceanic crust** is always `OCEANIC_THICKNESS` = 7 km, density 2900 kg/m³
  (`tectonics/crust.rs::new_oceanic_crust`). It is made in `boundaries.rs` (gap filling), where
  the **full spreading rate is already known** (`opening`, binned per 1 cm/yr into
  `new_crust_by_rate` for the serpentinization H₂ of #202).
- 7 km is built into several constants:
  - `COMPENSATION` (crust.rs) sets old 7 km crust at 5651 m depth;
  - `carbon::NEW_CRUST_AREAL_MASS` converts the ridges' new crust (kg) into new sea floor (m²)
    for seafloor weathering;
  - ridge magma volume in `activity.rs` (`opening × OCEANIC_THICKNESS`);
  - subduction erosion stops at `min(thickness, 7 km)`.
- **After formation**, oceanic crust changes through:
  - the sheet transport (#70): diverging flow thins it, converging flow thickens it;
  - arc crust and accretion near trenches;
  - plume tails and LIPs (#106): LIPs are spread over a footprint at `lip_plateau_thickness`
    25 km, up to a 40 km mafic column;
  - metasediment.

  Crust thicker than 12 km counts as "transitional" (class 1), not oceanic, so the oceanic
  plateaus are not in the "oceanic" percentiles of the issue.
- **Continents at the start** (`tectonics/mod.rs`, not `generation.rs`):
  - thickness `coast + (interior − coast) · (1 − (1 − d/w)²)`, with `coast` 22 km,
    `interior` 35 km and `w` = 1000 km margin width, ±0.5 km noise;
  - no crust starts thicker than 35.5 km.
  - Thickening beyond 35 km is resisted in many places, all with a 35 km reference:
    - `deformation::REFERENCE_THICKNESS` (excess GPE = 0);
    - `crustal_flow_threshold` 40 km (lower-crustal flow);
    - `stretching_weight` (thick crust stretches first);
    - the sheet's GPE push.

  So 35 km is the model's "normal" continental crust.

## Literature (short)

**Oceanic crust and spreading rate.**
- Away from fracture zones, oceanic crust is 6–7 km thick and almost independent of rate
  above ~20 mm/yr full rate: 7.1 ± 0.8 km in White et al. 1992 (*mem.*); 6.3 ± 0.9 km
  seismically per Bown & White 1994, EPSL 121, 435–449 (via citing papers).
- Below ~15–20 mm/yr it thins sharply, because conductive cooling from above cuts off the top
  of the melting column (Reid & Jackson 1981; Bown & White 1994).
- Ultraslow ridges (< ~12 mm/yr full rate, characteristics up to ~20 mm/yr) have magmatic and
  amagmatic segments, with peridotite exposed in the troughs of the latter (Dick, Lin &
  Schouten 2003, Nature 426, 405). Seismic crust there is ~2–4 km on average and locally ~0,
  e.g. Gakkel, SW Indian Ridge (Jokat et al. 2003, *mem.*).
- So: a thinning that starts at ~20 mm/yr and, averaged over a ~100 km cell, reaches ~2–3 km at
  ~5 mm/yr.

**Oceanic crust and mantle temperature.**
- Melt thickness rises steeply with potential temperature: ~7 km at Tp ≈ 1280–1300 °C, ~15 km
  at ~1400 °C, 20+ km at ~1500 °C (McKenzie & Bickle 1988, J. Petrol. 29, 625; White & McKenzie
  1989; both *mem.* for the exact numbers), so about +1 km per 10–15 K.
- Bown & White 1994 read the rate-independence above 20 mm/yr as a uniform Tp ≈ 1300 ± 20 °C.
- For a 4 Ga mantle 100–200 K hotter, this gives 15–25 km of oceanic crust if the mantle was
  fertile. Korenaga (2006, AGU Monograph 164, *mem.*) argues for dry, depleted early mantle,
  thick but buoyant crust and sluggish plates. Herzberg et al. (2010, EPSL, *mem.*) give
  Archean ambient Tp ~1500–1600 °C. Plume-type plateau crust: 15–35 km (Ontong Java ~30–35 km).

**Continental crust.**
- Present continents:
  - weighted mean 41.1 km, SD 6.2, excluding margins and shelves (Christensen & Mooney 1995,
    JGR 100, 9761);
  - 39.2 km global continental mean in Mooney et al. (2002);
  - "~40 km on average" (Rudnick & Gao 2003/2014).
- Stretched margins and submerged continental crust pull the mean of all continental-origin
  crust down to ~35 km or less (CRUST1.0, *mem.*).
- Archean crust:
  - 27–40 km, ~35 km typical, excluding rifts and collisional belts; Proterozoic 40–55 km
    (Durrheim & Mooney 1991, 1994). They attribute the difference to a hotter Archean mantle:
    depleted lithosphere with little basaltic underplating;
  - a newer compilation finds similar means (~41 km) for Archean to Mesoproterozoic crust
    (Mooney et al. 2026, via abstract).
- Hot early lithosphere could not hold thick crust or high relief, because gravitational
  collapse and lower-crustal flow were easier (Rey & Coltice 2008, Geology; Rey & Houseman 2006;
  both *mem.*). Flament et al. (2008, EPSL, *mem.*) argue Archean continents were mostly
  submerged partly for this reason.

  So for a planet at ~4.0 Ga, continents at ~30–35 km are plausible, arguably more plausible
  than today's ~40 km.

## What the measurements say (see results.md)

**Oceanic crust.**
- The median is 7.0 km at every time, and new crust is exactly 7 km everywhere.
- Tails have grown since the issue: p5 / p95 = 6.2 / 9.1 km at 1000 Myr.
  - The thick tail is arcs, plume crust and margin mixing.
  - The thin tail is mostly old floor thinned by the sheet transport.
- Plateaus thicker than 12 km (transitional class) cover 2.7–3.5% of the surface as crust
  thicker than 15 km.
- So the gap is at the ridge: no slow-spreading thin crust, and no dependence on the mantle.

**Continental crust.**
- p50 is 33.6–34.1 km, the mean 33–34.6 km (34.5–35.7 km with sediment), flat after 300 Myr.
- p5 is 17–19 km (stretched margins) and p95 46–52 km (orogens).
- The issue's ~30 km median came from the older start with more margin per area.

## Options

### A. Oceanic crust thickness from the spreading rate (now)

**Physics.**
- At slow spreading, conductive cooling from the surface reaches into the upwelling mantle and
  cuts off the shallow part of the melting column (Reid & Jackson 1981; Bown & White 1994).
- Below ~2 cm/yr full rate the crust thins: on Earth ~4 km at ~1 cm/yr, and 2–3 km on average
  at ultraslow ridges, with amagmatic segments of exposed peridotite (Dick et al. 2003).

**Form.** One function, the single source of the ridge crust thickness:

```rust
/// Thickness (m) of crust made at a ridge with full spreading rate `rate` (cm/yr) over mantle
/// `excess` K hotter than the reference (0 until #208 phase 3).
pub fn ridge_crust_thickness(rate: f64, excess: f64) -> f64 {
    let melt = OCEANIC_THICKNESS * melt_factor(excess);   // phase 3: McKenzie & Bickle
    melt * (1.0 - (-rate / RATE_SCALE).exp())            // RATE_SCALE ≈ 0.7 cm/yr
}
```

This gives 94% of 7 km at 2 cm/yr, 76% (5.3 km) at 1 cm/yr and 51% (3.6 km) at 0.5 cm/yr, the
model's minimum spreading rate. The shape fits Bown & White's compilation within its scatter;
the one free scale, 0.7 cm/yr, comes from the literature and is not tuned to the model.

**What the model has.** At the only ridge creation site (`boundaries.rs`, gap filling) the full
rate `opening` is already computed and binned (#202). Couplings to change:
1. `new_oceanic_crust(time)` gets a thickness argument. The other callers (initial ocean,
   tests, events) keep 7 km.
2. Carbon (#240/#241): `NEW_CRUST_AREAL_MASS` converts new crust mass into new sea floor area.
   With variable thickness, pass the new sea-floor **area** from the tectonics instead (a new
   driver, or the per-rate bins in m²).
   - Ridge degassing stays per kg of new crust, which is right because it scales with the melt.
   - Seafloor uptake stays per m², with the sample cap `X_cat ρ min(d_alt, H)`.
3. Serpentinite (`reduced.rs`) is per kg of new crust, which would wrongly *fall* where crust
   thins at slow ridges. Make it per m² of new floor; it already rises at slow rates.
4. Ridge magma (`activity.rs`, `opening × OCEANIC_THICKNESS`): use the thickness from the rate.
   This is a magmatism diagnostic and the input of plume/ridge CO₂ (#229).
5. `COMPENSATION` stays a reference, calibrated so that old 7 km crust lies at 5651 m. Thinner
   crust then lies deeper by Airy isostasy: 3.6 km crust lies ~600 m deeper (×1.45 water
   loading). That is the right sign; ultraslow ridges are deep.
6. The subduction erosion floor `min(thickness, 7 km)` needs no change now; phase 3 should make
   it the sample's own ridge thickness.
7. Found by the independent check:
   - The second creation site (open sea floor away from other plates, `boundaries.rs`
     ~l.941) has no rate: give it the reference thickness.
   - The `NewSeaFloor` ledger records must use the same H.
   - `rates.ridge` (mass) is converted to area in `carbon.rs` (~l.1195).
   - `slab_carbon` is per kg of 7 km crust.
   - `warn_thin_alteration` (`planet.rs`) assumes new crust is thicker than d_alt.
   - Tests: crust.rs, carbon.rs, boundaries.rs.
   - The initial ocean and the `initial_sediment` depth reference keep 7 km.

**Interaction with #241's cap.**
- The alteration depth is 0.5–2 km depending on pCO₂.
- With A, most slow-ridge crust is 3.6–6.5 km thick, so `min(d_alt, H)` rarely bites. The
  independent check found ~1% of the ridge records below 0.24 cm/yr; there H < 2 km, and at
  high pCO₂ the cap applies (and `warn_thin_alteration` fires).
- Truly amagmatic floor is sub-grid here: a ~110 km cell averages magmatic and amagmatic
  segments.
- Exposed peridotite carbonates too, with more Mg per kg than basalt (Kelemen & Matter 2008,
  *mem.*). Keeping the min() (Sebastian's decision) underestimates uptake only where crust is
  thinner than the alteration depth, which is rare with A (~1% of the ridge length).

**Effort.** Small: about a day including tests and an 8-seed check. The work is the function,
one call site, the area plumbing in carbon, serpentinite per m², and the magma volume.

**Risk.** Low, from the measured distribution:
- Only ~2% of the new crust (~12% of the ridge length) comes from ridges slower than 2 cm/yr.
- The production-weighted mean new-crust thickness falls from 7000 to 6964 m (−0.5%; the
  independent check computed this from the measured rates).
- That deepens mature sea floor by ~6 m under water load, so the sea level falls ~4–6 m
  relative to the continents once the floor has turned over. Freeboard is unaffected.
- The age-dependent thickening already in the model (oceanic mean 7.29 km) is ~8× larger.
- Calibrated tectonics: slightly denser slow-ridge crust subducts marginally more easily. This
  is negligible.

**Expected effect.**
- Visible: thin (3.6–6.5 km), deeper stripes along slow ridges and their flanks, and a thin
  oceanic tail that starts at the ridge rather than only on old floor.
- Small in the statistics: oceanic p5 moves little, because the model's plates are fast
  (median 5.5–6.4 cm/yr full).
- Not a large visual change on this planet; the gain is mostly the right structure for phase 3.

**Wait for #208 phase 3?** No. It is independent, cheap and low-risk, and it puts in place the
hook (`ridge_crust_thickness(rate, excess)`) and the carbon area plumbing that phase 3 needs
anyway. Phase 3 is large and `complexity: high`, so landing the plumbing separately de-risks it.

### B. Oceanic crust thickness from mantle temperature (with #208 phase 3)

**Physics.**
- Hotter mantle starts melting deeper, so the melt column is longer: ~+1 km of crust per
  10–15 K near ambient (McKenzie & Bickle 1988, *mem.*).
- A 4.0 Ga mantle 100–200 K hotter gives 15–25 km of crust if fertile, less if depleted and dry
  (Korenaga 2006, *mem.*).
- Hotter mantle also weakens the spreading-rate effect: melting begins deeper than the
  conductive lid reaches. So `melt_factor(excess)` multiplies the melt column, and
  `RATE_SCALE` can shrink with the excess temperature. This is a refinement, not needed at
  first.

**What the model has.** Nothing yet: mantle temperature is phase 3 state. A gives the function
to fill in.

**Effort.** Small for the function itself; large for the consequences. All of these are phase
3's scope:
- **Classification.** 15–25 km oceanic crust would be "transitional": `MAX_OCEANIC_THICKNESS`
  is 12 km. It must become relative to the current ridge crust thickness, or be decided by
  density and felsic fraction only.
- **Subduction resistance.** Basaltic crust thicker than ~16.5 km resists subduction
  (`SUBDUCTION_RESISTANCE_BUOYANCY`, Cloos 1993). Hot-mantle crust would stop subducting until
  it eclogitises, which is exactly the Archean "buoyant thick crust" debate (Davies 1992;
  van Hunen & van den Berg 2008, *mem.*). Phase 3 must decide this deliberately: eclogite
  transition by depth or temperature.
  - At ~25 km, basaltic crust also passes `CONTINENTAL_BUOYANCY`. `is_continental()` (buoyancy
    only) turns true and the thermal subsidence starts to fade.
  - The model has no slab eclogitisation (3400–3500 kg/m³). Without it, "hot mantle → no
    subduction" would be an artefact of the thresholds.
- **Ridge depth and freeboard.** 20 km crust stands ~1.6 km dry, ~2.3 km wet, higher than
  7 km crust. The basins become shallower and the continents flood. That is the reason #208
  wants to revisit the 1.5× start ocean together with this.
- **Ridge magma, degassing and new crust mass** scale with H automatically once A's plumbing
  is in.

**Risk.** High: tectonics and sea level move together. That is why phase 3 is
`complexity: high`.

**Expected effect.** Large for epoch 0: thick, buoyant early oceanic crust, thinning over the
run as the mantle cools. This, not A, is the main source of oceanic thickness variety over
planetary time.

**Wait for #208 phase 3?** Yes. It is part of it.

### C. Oceanic plateaus from plumes and LIPs (already done, #106; no change)

- LIPs and plume tails already add plateau crust (25 km footprint thickness, 40 km mafic
  limit), and tails thicken crust at ridges (Iceland type).
- Measured: oceanic plus transitional crust thicker than 15 km covers 2.7–3.5% of the surface,
  and the 20–30 km transitional columns are mafic at −3 km. That is a plausible plateau tail.
- Open, but outside #141: collision-stacked mafic columns above 40 km (~0.3% of the surface,
  known from #106) should eclogitise and founder. This belongs in phase 3's eclogite rule (see
  B), not here.
- With phase 3, plume crust should also follow the plume's excess temperature.

### D. Thin tail of old oceanic crust from the sheet transport (accept)

- 7% of oceanic cells are < 6.9 km, mostly on old floor: diverging sheet flow and mixing.
- Real oceanic lithosphere hardly deforms internally (rare exceptions: Central Indian Ocean).
- The effect is small: p1 ≈ 5.3 km, and it does not touch the ridge.
- Fixing it would mean stiffening oceanic lithosphere in the sheet (#70), a calibrated part.
- Recommendation: accept. Revisit only if the sheet is reworked for another reason.

### E. Continental crust: no change now; revisit with phase 3

**Physics and literature.**
- Present continents average 39–41 km (Christensen & Mooney 1995; Rudnick & Gao), excluding
  margins.
- Archean crust is ~35 km typical (27–40 km) against 40–55 km for Proterozoic (Durrheim &
  Mooney 1991, 1994), though a newer compilation finds similar means.
- Hot, weak early lithosphere limits crustal thickness and relief by collapse (Rey & Coltice
  2008).
- The model's 34 km mean (35.5 km with sediment), with ~34.5 km interiors, is plausible for an
  Earth-like planet at ~4.0 Ga, arguably more so than 40 km.

**What thins continents in the model.**
- Margin stretching: the first ring falls from 25 to 21 km.
- Erosion with isostatic rebound, collapse of orogens above 40 km, and the 75 km cap.
- Thickening by collision balances them, so the median stays flat.
- Delamination is not modelled; it is implicit in the dense lower crust below 50 km.

**Possible changes and why not now.**
1. Raise the interior thickness to 38–40 km.
   - Every continental reference in the deformation code assumes 35 km
     (`REFERENCE_THICKNESS`, crustal flow at 40 km, stretching weight). Without changing them
     the extra thickness would collapse away. Changing them retunes the calibrated orogen and
     plateau model.
   - It would also raise the continents by ~0.5–0.8 km (dry, Airy) and greatly reduce
     flooding. That conflicts with the barren epoch 0 freeboard that #208 phase 1 calibrated
     against (continents largely under water).
   - Risk high, physical gain doubtful at 4 Ga.
2. A narrower initial margin ramp (1000 km → 300–500 km).
   - It would raise the t = 0 mean to ~33–34 km, but the margins re-form by rifting within
     ~200 Myr anyway (results: the first ring at 21 km after 1000 Myr).
   - Cosmetic for t = 0 only.
3. With phase 3: make the continental reference thickness (and the collapse threshold) depend
   on mantle and Moho temperature. A hot early mantle would support thinner crust, thickening
   as the mantle cools (Rey & Coltice 2008; Durrheim & Mooney's secular trend).
   - This is the physically motivated route to the Archean-to-modern change.

**Wait for #208 phase 3?** Yes, for any change.

## Recommendation

1. **Do A now** as a small PR: `ridge_crust_thickness(rate, excess = 0)` at the ridge, new
   sea-floor area passed to the carbon cycle, serpentinite per m², and ridge magma from the
   real thickness.
   - Low risk: −36 m mean new crust and a sea level ~4–6 m lower.
   - It gives the right ridge structure and the hook for phase 3.
   - Expect a modest visible change, because the model's ridges are fast.
2. **B and E (continental reference thickness) go into #208 phase 3**, with the
   oceanic-classification and eclogite and subduction-resistance changes they require. Add
   them to phase 3's checklist.
3. **C and D: no action.** Plateaus exist and are plausible. The sheet thin tail is small and
   accepted.
4. **The continental half of #141 is answered by the re-measurement.**
   - p50 is ~34 km and the mean ~34–35.5 km on current main.
   - That is plausible for an Earth-like planet at 4.0 Ga; Archean crust was ~35 km.
   - Nothing to fix before phase 3.
