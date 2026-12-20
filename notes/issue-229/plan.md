# #229: tie the plume (hotspot-tail) CO₂ to the tail magma flux — plan

## Current state (main f457382)

- `carbon.rs`: plume source = `plume_carbon · Σ plume.flux()` + `lip_carbon · LIP crust rate`, with
  `plume_carbon = 1e12 / 0.036` mol/yr per m²/s ("1 Tmol/yr for ~9 plumes"). `plume.flux()` is the
  plumes' buoyancy/area flux (m²/s) and knows nothing about the lithosphere above.
- `volcanism.rs` (#106/#221): each plume older than `lip_age` adds tail crust
  `tail_volume_flux · plume.flux() · lid · dt` (km³), `lid` the lid factor of the surface crust above
  it (thick lithosphere → less decompression melt). Emplaced at `PLUME_CRUST_DENSITY` = 2950 kg/m³,
  capped at the 40 km mafic column limit (deeper magma freezes as eclogite and founders, not added).
  The ledger term `plume_tails` holds the emplaced mass. Typical tail magmatism in recent logs
  0.2–0.5 km³/yr (≈ 0.6–1.5 × 10¹² kg/yr).
- So today the plume CO₂ (~0.8–0.9 Tmol/yr without LIP pulses) over ~1 × 10¹² kg/yr of tail magma is
  ~0.8 mol C/kg ≈ 3.5 wt% CO₂: 5–10× the plume-enriched end of primary basalt (0.3–1 wt%).
- LIPs book 0.07 mol/kg (0.3 wt%) per kg of LIP crust in the step they erupt (#106/#221).
- φ is **no longer calibrated** (#232): it is fixed at 1, and where the sinks don't balance the
  degassing, the CO₂ moves. So the issue's "φ re-calibrates" now means: pCO₂ (and with it T and
  the weathering) re-balances; φ stays 1.
- The mantle temperature (#269/#275) does not enter `plume.flux()`; it changes the tail magma only
  through the lid factor (lithosphere thickness). Tying the CO₂ to the emplaced tail mass makes the
  CO₂ follow any present or future dependence of the tail magma (mantle temperature, lid).
- Volcanic H₂/CO/S (#202/#223) and the volcanic aerosol (#204) scale with
  `arc_plume_mantle_degassing`, which includes the plume source; they follow automatically.

## Change

- New driver `TectonicDrivers::tail_crust` (kg so far) = `ledger.plume_tails · cell_area` (the tail
  magma actually emplaced, like `lip_crust` for LIPs).
- New `CarbonParams::tail_carbon` (mol C per kg of tail magma) = **0.5 wt% CO₂ = 0.114 mol/kg**:
  middle of the plume-enriched primary-melt range 0.3–1 wt% (Dasgupta & Hirschmann 2010; Kīlauea
  primary ~0.7 wt%, Gerlach et al. 2002; Iceland and other OIB ~0.3–1 wt%). Higher than the LIPs'
  0.3 wt% because tails melt less (smaller melt fraction → more enriched melt). Not fitted to any
  target; the full range 0.3–1 wt% is reported as the uncertainty.
- New switch `CarbonParams::tail_magma_carbon` (default **on**; `--set carbon.tail_magma_carbon=0`
  restores main bit for bit): plume source = `tail_carbon · d(tail_crust)/dt + lip_carbon · LIP rate`.
  The tail rate is the step's emplaced mass / step years, like the LIP rate (not smoothed: the
  plume fluxes are already smooth over Myr, and the old term was the instantaneous flux too).
- All tail magma is booked as degassed (erupted and intruded; intrusions in the crust exsolve their
  CO₂ at crustal pressures). Magma beyond the mafic column limit is not added as crust and not
  degassed (it freezes as eclogite at ≥ 1.2 GPa and founders with its carbon) — same as LIPs.
- `arc_plume_mantle_degassing` and the mantle-degassing budget use the new plume source.
- Log line: plume source split into tails and LIPs is not needed; the carbon log line already shows
  `plumes`.

Expected: tails ~1 × 10¹² kg/yr × 0.114 → **~0.1 Tmol/yr** (range 0.07–0.25 over 0.3–1 wt%), vs
~0.85 Tmol/yr now: total degassing falls by ~0.7 Tmol/yr of ~10–13 (5–7 %). With the barren laws
(land CO₂ exponent 0.3, seafloor 0.23) pCO₂ should fall by roughly 15–25 % and the surface cool by
a fraction of a kelvin to ~1 K. Volcanic reductants (#223) fall in proportion to the arc+plume
mantle CO₂ (plume share ~40–50 % → ~10 %).

## Tests

- Unit: with the switch on, the plume source equals `tail_carbon · Δtail_crust / years` (+ LIPs),
  independent of `plume_flux`; with it off, the old term.
- Tectonics: `carbon_drivers().tail_crust` equals the ledger's tail mass × cell area and grows when
  tails erupt.
- Off = main: a short headless run (seed 0, 6 subdivisions, ~30 Myr) with
  `--set carbon.tail_magma_carbon=0` gives main's state hash.
- CI set: fmt, clippy (all targets/features, wasm32), doc, tests with warnings denied.

## Runs (barren default, 6 subdivisions)

| arm | seeds | duration | runs | source |
| --- | --- | --- | --- | --- |
| off = main | 0–7 | 1000 Myr | 0 | reuse `~/baselines/runs/f457382-main-8x1000` (#298), same args |
| on (0.5 wt%) | 0–7 | 1000 Myr | 8 | this branch |

Args: `--duration 1000 --snapshot-interval 100 --cell-dump` (identical to the baseline).
If the 8-seed differences are inconclusive against seed scatter, add seeds 8–15 to both arms
(+16; total ≤ 24). The 0.3 and 1 wt% bounds are linear in the source and are estimated from the
logged tail magma rather than run (no variant arms).

Report per arm (mean ± sd over seeds, at 100-Myr snapshots and late mean 500–1000 Myr): plume
source, total degassing, pCO₂, global mean temperature, sinks, φ (1), volcanic H₂ capacity /
reductant shares, tail magmatism (km³/yr). Paired per-seed differences: the runs diverge chaotically
after the first steps, so compare distributions, and note this.

## Independent plan review (subagent, 2026-12-19) and what changed

- *Off switch order of summation* (must-fix): `arc_plume_mantle_degassing` keeps main's
  `wedge + tails + lips` order; a unit test checks it with `to_bits`, and a short run checks main's
  state hash.
- *Emplaced vs nominal tail magma* (must-fix: does the mafic column / thickness cap cut the tail
  magma that degasses?): checked on an existing main run (issue-302 base-default, seed 0, 50-Myr
  snapshots): the ledger's emplaced tail rate equals the nominal `tail_volume` increments to < 1 %
  (e.g. 0.550 vs 0.550, 0.473 vs 0.474 km³/yr). The cap practically never cuts tail magma, so the
  emplaced mass is kept (consistent with LIPs). Re-checked in the evaluation runs.
- *H₂ and S per mol CO₂* (suggestion): #223's volcanic reductants and sulfur scale with the arc +
  plume mantle CO₂, so the plume share of H₂/S falls ~7× with the CO₂, although H₂ and S per kg of
  basalt do not follow CO₂ enrichment. Reported as a known side effect / follow-up, not changed here.
- *Hotspot flux low against Earth estimates* (suggestion): ~0.1 Tmol/yr is below the common
  0.3–3 Tmol/yr hotspot estimates (Marty & Tolstikhin 1998); the reason is the model's tail
  magmatism (0.1–0.6 km³/yr), not the CO₂ content. Reported, not tuned.
- *Runs*: unchanged (8 × 1000 Myr on, baseline reused). The direct effect (plume source, total
  degassing) is read at the first snapshots before chaos dominates; seeds 8–15 only if the pCO₂
  difference is inside the seed scatter.
