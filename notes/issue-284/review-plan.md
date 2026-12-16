# #284 plan review

An independent reviewer (fresh subagent) read the first plan and the uncommitted code (layers.rs,
thermal.rs and every call site) without my conclusions; read-only, nothing run. Its findings
and what I did with them.

**Verdict:** implementation correct: every production merge path gets the weights, the switch-off
arithmetic is identical to main's, conservation unaffected. Weak points: one claim of the plan,
tests that would not catch dropped weights, overstated physics framing, no direct measure of the
effect.

## Major

| # | Finding | Response |
|---|---|---|
| M1 | With `h` as the third coordinate, fertile layers have h = f, so Δf² counts twice for fertile pairs while Δr² counts once: merges of layers with similar heat but different composition get relatively cheaper than in #282, even without any heat separation. Suggests `h − f` (heat anomaly against fertile crust of the same f): exactly #282 where heat follows composition, same scale, no parameter. | **Adopted.** The coordinate is now η = h − f (plan §2, `Part::heat_anomaly`). |
| M2 | Tests only check conservation with weights; a lost weight in `mixed`, `LayerMix::add` (first contribution), `LayerMix::layers` or `Layers::add` would pass. Wants placement/LayerMix tests where the choice differs, a `layer_merging()` switch test; the synthetic "depleted granite" has r = 0. | **Adopted** (tests `heat_aware_merges_reach_placements`, `layer_mixes_keep_their_merging`, `layer_merging_follows_the_switches`). With η the synthetic test is a pure heat contrast at equal composition, which is the case at issue; kept. |
| M3 | No direct measure of the effect; expected effect small; side effects of §5 unmeasured; no early window; hash check only for one switch. Suggests a merge-error diagnostic or the share of merges whose pair the heat changes; bottom-layer felsic/restite/depletion, layer counts, foundering, tonalite; 25 Myr early window; hashes also with `crust_heat_layers=0` and `crust_layers=2`. | **Adopted**: log line "crust layer merges" (layers per column, bottom felsic/restite/depletion, heat-aware merges and the share whose pair changed); early runs 0–300 Myr at 25 Myr; three hash checks. The heat-moment error per merge needs column thicknesses inside the layer algebra; not done (the changed-pair share answers "do the weights act"). |

## Minor

| # | Finding | Response |
|---|---|---|
| m1 | §1's ΔT_M = d_a d_b ΔH/2k is an upper bound (heat concentrated towards each layer's top). | Said in plan §2. |
| m2 | "Weight 1, no free parameter" is a shared normalisation, not a derivation; suggests a weight-0.5/2 side run. | Reworded. Side run not done: a weight knob invites tuning; the effect is reported with the share of changed merges instead. |
| m3 | Restite and heat both see depletion (double counting). | Stated as intended (fertility and heat are distinct properties). |
| m4 | "Element-rich metasediment" risk is wrong: metasediment enters with h = f. | Risk rewritten (#285). |
| m5 | `From<usize> for Merging` lets a future call site silently drop the heat. | Now `#[cfg(test)]`. |
| m6 | `LayerMix` takes the weights twice (`new` and `layers`). | `LayerMix::new(Merging)`, `layers()` without argument. |
| m7 | Module docs stale. | Updated. |
| m8 | Runtime estimate low but negligible. | Noted. |

## Nits

Renamed `Merging::heat` → `heat_weights` (clash with `Mixture::heat`); the test weights match
`crust_element_factors(0)` (kept as a constant, checked by the thermal test).
