# #228: independent plan and code review (2026-12-05)

An independent agent reviewed `investigation.md` and the draft `src/tectonics/eclogite.rs` (it read the code and ran only `tools/table.py`). Its verdict: the physics is sound and the books close; one must-fix.

## Must-fix
- **A1. Non-monotonic Moho geotherm.** The basal heat flow was blended by the subsidence `thermal_weight`, which depends on the crust's buoyancy. On young lithosphere, the Moho came out *colder* in thicker crust: 35 km → 1292 °C, 45 km → 979 °C, 50 km → 710 °C. Suggested fix: `T_moho = max(steady continental geotherm, half-space T_s + (T_m − T_s) erf(h / 2√(κt)))`. This rises with thickness, falls with age and scales with T_m. Also add a test at a young age.
- **A2.** Commit the notes and tools. `plan-review.md` was missing.

## Should-fix
- **B1.** Remove mafic mass at a mafic density, `max(2950, ρ)`, and update the column density. Removing it at the mean density underestimates the uplift after the root is lost.
- **B2.** Heat production should be layered (felsic on top): `(A_f h_f² + A_m (h² − h_f²)) / 2k`, not uniform by mass.
- **B3.** Transient isostasy sign. Un-foundered eclogite counts at crust density, so foundering lowers the surface. Only the end state is right. Document this.
- **B4.** Crust that starts continental has `felsic = 1`, so its own mafic lower crust never founders. Tibet/Puna-type delamination is not covered. State this as a known limit.
- **B5.** Report orogen and continental metrics against main.
- **B6.** Pass the mantle temperature into `founder`/`founder_eclogite` now, so #208 phase 3 changes no signatures. Note that the GDH1 subsidence does not scale with T_m.
- **B7.** Reaction times at 250 kJ/mol are ~18 Myr at 700 °C and ~610 Myr at 600 °C. The notes said 13 and 200.

## Nice-to-have
- **C1.** Return an infinite rate (full removal) when the timescale underflows. The draft returned 0.
- **C2.** Clear `floor_birth` when no mafic mass is left.
- **C3.** Cap the temperature in the Clapeyron extrapolation near the mafic solidus (~1100 °C).
- **C4.** Follow-ups: lithosphere reheating after delamination, a dense eclogite layer in the isostasy, slab eclogitisation (#141).
- **C5.** Altered carbon leaves by concentration, but on Earth it sits in the top ~1 km. Note only.

## Checked, fine
- Ledger term, hidden samples included, residual telescoping.
- `altered_foundered` enters `subducted_altered` and the altered partition; carbon closes.
- Felsic, metasediment and marble are conserved; `floor_birth` is unchanged.
- The `exp(−rate dt)` update is dt-stable.
- Determinism: Vec iteration only, `crate::math` for transcendental functions.
- Placement before the sea-level solve.
- Parameter values within the cited literature ranges.

## Response
All of A1, A2, B1, B2, B6, B7, C1, C2 and C3 are implemented in the final version (see `results.md`). B3, B4 and C5 are documented as limits. C4 and B4 are listed as follow-ups.
