# #298: independent plan review (summary)

Reviewer: a separate agent, given the plan and the code only. Its findings, and what was done (see `plan.md` §6):

- Reference check verified: R/k = 113.6 K, q_m = 30.9 mW/m² (plan said 30.7), Moho 557 °C;
  full keel 14.1 mW/m². 2·erf⁻¹(0.9) = 2.326 right.
- Diagnosis right: `steady.max(cooling) + radiogenic` double-counts (the half-space profile
  already fixes the deep temperature); a fixed q_b lets thick radiogenic crust run to T_p.
  Minor contributors: `reheated` takes the latest age when samples mix; underplating and latent
  heat raise the lagged Moho; the geotherm ignores the sediment blanket (cooling).
- **must-fix (done):** an absolute 2.33√(κt) thinning contradicts the model's own thinned
  lithosphere (`L_steady · thermal_strength(age)`) and would thin a 250 km keel to 65 km after a
  plume → use `thermal_strength`.
- should-fix (moot after the above): mixed isotherm definitions of L and T_L.
- note: leaving out the orogenic deficit is a choice; say so (done).
- note: q_m clamped at 0 when R/k > T_L − T_s; document (done).
- **must-fix (kept):** `cell_heat_flow` must use `eclogite_heat_params()` (the step's heat); add a
  test that both call sites agree (done: `continental_heat_flow_follows_the_geotherm`).
- should-fix: transitional columns (thermal_weight by buoyancy, not origin): documented.
- **must-fix (done):** off branch operation order `(1 − w) · scale · q_b` for bit-for-bit.
- should-fix: `founder`'s delamination melting uses its own lid base: noted as out of scope.
- should-fix: pre-register guardrails (T_p, foundering, felsic melt, crust mass): done.
- note: dump `cls 0` = `is_continental_origin`: confirmed.
