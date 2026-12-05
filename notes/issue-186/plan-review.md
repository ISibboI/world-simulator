# Review of notes/issue-186/plan.md (sea-ice evaporation)

Reviewed against the worktree at 875afa7 (plus the uncommitted temperature.rs work in progress).
Read-only; nothing built or run.

## Verdict

**Approve with changes.** The direction is right: scale ocean evaporation by the model's own open
share, the same share the albedo and aerosols use, and mirror #173. Two things need fixing before
implementation: (1) with perennial thick ice the open share is exactly 0, so polar ocean
evaporation goes to zero, and the claim that leads and sublimation "partly offset" does not hold
there; (2) the description of the NaN fallback is wrong. Also watch one ordering trap in
`month_inputs`.

## Findings

1. **High (physics): with cover = min(h/0.5 m, 1), E goes to 0 over perennial or winter pack
   ice; leads are dropped completely, not "underestimated".** Ice thicker than 0.5 m gives c = 1,
   so (1 − c) = 0. In reality, the winter latent flux over pack ice comes mostly from leads
   (about 1–3 % of the area), where the surface water is at about −1.8 °C under air at about
   −30 °C. Per unit area of lead: E ≈ ρC_E|U|·(q_sat(−1.8) − q_air) ≈ 8–9 m/yr, so about
   10–20 cm/yr averaged over a 1–2 % lead fraction. That is larger than the bulk-at-ice-surface
   value of 2–3 cm/yr that the plan removes. Observed basin-wide evaporation over the Arctic Ocean
   is of order 10 cm/yr (budget estimates such as Serreze et al. 2006; please check the exact
   figure). The current code (main) gives about 2–3 cm/yr in winter and 20–30 cm/yr at melt, an
   annual value that is not far from that. The proposed change could make the ice-covered polar
   ocean *too dry*, worse than now, which is the opposite of the issue's intent. The offset
   argument in "Why this form" only works for c < 1.
   *Suggestion (physics, not tuning):* evaluate the open part at the temperature of water, not
   of the ice surface: `E = (1 − c)·ρC_E|U|·(q_sat(max(T, T_f)) − RH·q_sat(T − ΔT))` with
   T_f = −1.8 °C, the freezing point the ocean column already uses (`WaterColumn::freezing`).
   Under ice, T is the ice surface temperature, which is a fair proxy for the cold air, so the
   deficit over leads comes out large, as it should. Combine this with a small lead floor:
   effective cover ≤ 1 − f_lead, f_lead about 0.01–0.02 for thick drifting pack (a literature
   value, not a fit; it could be a `ClimateParams` field). The polar result then rests on a
   process and not on a zero. If you keep the plan's form instead, state plainly that
   perennial-ice ocean has E = 0, and make the evaluation check that polar ocean E stays
   plausible (finding 6).

2. **Medium (plan text and fallback logic): the NaN fallback case does not occur as described.**
   The temperature model counts a cell as a lake only where `depth ≥ LAKE_DEPTH && elevation ≥ 0`
   (temperature.rs:847-850), on the same `view` the climate gets (planet.rs:1170-1195). Lake cells
   the climate sees as ocean (#168, view < 0) are therefore **ocean cells to the temperature
   model**. They get an interpolated `monthly_sea_ice` value, not NaN, and their
   `monthly_lake_ice` is NaN. "Fall back to the lake ice" never triggers for them. NaN or empty
   happens only with an empty field (unit tests, `Climate::update` callers that pass `&[]`). It
   does no harm, but fix the text. For the empty or NaN case, consider the existing
   `open_water(T, None)` fallback (`ice_free(T)`) rather than "no factor". That keeps one rule for
   lakes and the sea, and a cold ocean cell without data does not evaporate as if it were open.

3. **Medium (implementation trap): the `lake_potential` of lake-on-ocean cells is computed from
   `evaporation[cell]`** (climate.rs:677:
   `lake_potential[cell] = evaporation[cell] * ice_free(T)`). If the ice factor is applied to
   `evaporation[cell]` before that line, the lake potential is scaled twice. That changes the
   lake water balance in erosion (planet.rs:1275), which the plan says stays unchanged. Compute
   the bulk value into a local variable, derive `lake_potential` from it, then scale
   `evaporation`. Add a unit-test assertion that `lake_potential_evaporation` does not change
   with `sea_ice_evaporation` on or off.

4. **Low (indexing): confirm month mapping.** `Climate::update` solves `params.months` = 4
   months, `months[slot] = slot·12/4` → January, April, July and October as single months, not
   seasonal means. `monthly_sea_ice` must be indexed by `months[slot]` exactly like
   `lake_ice`/`monthly_temperature` (climate.rs:404, 432-435), never by `slot`. Note in the notes
   that annual E samples only these four months: the March and September extremes of the
   diagnostics are not months the climate solves. That is fine, but don't compare the "ice
   removed" diagnostic with an extent for March or September as if they were the same months.

5. **Low (consistency, OK): cover definition, coarse and fine.** Accumulating
   `min(h/ice_albedo_thickness, 1)` per substep into `seasonal_sea_ice` (now at
   temperature.rs:1429-1432), taking monthly means, and interpolating with `self.interpolate`
   like `annual_sea_ice` matches the albedo (`WaterColumn::albedo`) and the aerosol open share.
   Small known differences, all acceptable: the albedo uses the enthalpy before the step and the
   accumulation uses it after; (1 − c̄)·E(T̄) is a product of separately interpolated monthly
   means (coarse-grid and monthly-averaging effect); coarse cells that are almost all land still
   carry a virtual ocean column that feeds the interpolation, as for the temperatures. Fields come
   from the last simulated year (the seasonal arrays are reset each year), so they match
   `monthly`. Nothing is missing here.

6. **Medium (evaluation): add physical acceptance checks, not only branch-vs-main deltas.**
   - Report the **ocean-only** E poleward of 60° (and over ice-covered ocean, annual cover > 0.5)
     for main and the branch, against a plausible range (order 5–20 cm/yr for an ice-covered
     polar ocean incl. leads; orientation, not a target). That is the check finding 1 needs.
   - Use the `sea_ice_evaporation` switch for a **paired run at the same commit** (on/off, same
     seeds). It isolates the change from any other difference between branch and main and makes
     the ~1 % global effect visible above chaotic seed divergence. Compare distributions over
     seeds, and state beforehand what counts as "within noise".
   - Without latent heat in the energy balance, the coupling to temperature is weak, so 500 Myr
     probably suffices for the paired comparison. Keep the 1000 Myr branch-vs-main runs if
     budget allows.
   - Check that P = E still closes and that `total_lake_evaporation` and lake potential do not
     change (finding 3).

7. **Low: neglecting sublimation is fine.** The deficit arithmetic checks out:
   0.8·q_sat(T−1)/q_sat(T) ≈ 0.744, so the deficit is ≈ 0.26 q_sat. The rates do too: about
   2 cm/yr at −30 °C and about 24 cm/yr at 0 °C with transfer ≈ 1.2·1.2e-3·~5.4 m/s. The SHEBA
   argument (net latent flux of a few W/m², hoar frost in winter) is sound. The bulk formula
   also uses q_sat over *water* (Magnus) at ice temperatures, about 30 % too high at −30 °C.
   That is one more reason not to keep it as a sublimation proxy. The plan's claim that the bulk
   formula under ice acts as sublimation at the ice surface temperature is correct for the
   current code: `WaterColumn::step` returns the ice surface temperature under ice, and
   `seasonal_ocean` stores it.

8. **Low (expected effect wording):** "less snow on high-latitude land → lower albedo → slightly
   less ice" is plausible. With finding 1 unaddressed, though, polar-ocean P could drop by much
   more than "noticeably" (all polar-ocean E gone). State an expected magnitude for P poleward
   of 60° so the evaluation can falsify it.

## Simpler or better alternatives

- The **best small change** is the plan plus finding 1's two pieces: open-water temperature
  `max(T, T_f)` and a lead floor. Both are one-liners in `month_inputs` and use only existing
  quantities (`T_f` would need to reach the climate as a constant or a parameter).
- Simpler still, but weaker: use `open_water(T, ice)` from #173 for the ocean too, with
  `ice_free(T)` as the fallback. That is the plan as written, and it shares the E = 0 problem
  under thick ice.
- Not recommended now: a separate air temperature and humidity (#155/#184 scope), as the plan
  rightly defers.
