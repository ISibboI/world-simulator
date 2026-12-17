# Self-review of the megathrust follow-up (#208 step 2, 1(b))

No independent agent this time (the brief asked for none); this is an adversarial review by the
implementer of [plan-megathrust.md](plan-megathrust.md), the code (781a080, a0b45aa) and
[results-megathrust.md](results-megathrust.md). Findings marked **taken** were fixed or written
into the results.

## Code

1. **Signs and blocks.** The pair keeps A's symmetric blocks `±k_pair R² m mᵀ` (p,p)(q,q)(p,q)(q,p);
   the rest adds `(k_b − k_pair) R² m mᵀ` on (p,p) and `m (k_b − k_pair) R (v_m·n)` to p's driving
   torque, the same form as the slab's mantle part a few lines above (`−k ((v_p − v_m)·n) n`).
   The sheet's forces match term by term (pair on cell and neighbour with opposite signs, rest on
   the trench cell against the mantle velocity). Power: `k_pair u² ≥ 0`, the rest as the slab's
   mantle part. OK.
2. **The cap.** `megathrust_pair` gives `k_pair |u| ≤ F` exactly; the torque balance iterates it
   (damped Picard, tolerance 2% of F), the sheet clips it at the final rotations, so the sheet
   never exceeds F and the torque balance by ≤ 2% when converged. When the active-set loop
   does not converge (100 iterations), the last iterate is used and may exceed F by more:
   counted as "unsettled velocity solves", 4 per 100 Myr with the drag on, 0.8 with it off
   (abc 0.01). A few solves in thousands; **taken** (caveat).
3. **Warm start.** The first pair coupling comes from the plates' rotations before the solve
   (the last step's); the boundaries are computed in the same call, so their plate indices are
   valid. Deterministic. OK.
4. **Old behaviour.** `megathrust=0` takes the old code path (blocks in `base`, sheet's `pair ==
   bending`, rest 0): state hashes equal to 18aff7e at 0/10/20 Myr for the default evolving run
   and a fixed 1550 °C run. With `bending_convergence=0` the limit is inactive by construction.
5. **A crash in the first submission** (index out of bounds in the new diagnostics, seed-
   dependent: they read the last force balance's boundaries at the snapshot, whose plate indices
   are stale after plate events). Fixed by computing the diagnostics inside the torque balance
   (a0b45aa); the state is unchanged (the crashed seed re-run has the same hashes). The sheet's
   use of the balance is unchanged and runs right after the torque balance. **Taken**; all runs
   in the results are from a0b45aa.
6. **Diagnostics are not the old power diagnostic.** The bending share uses gross drag power
   `c|v|²` and the slab terms at the trench cells' rotation speeds like the A–B–C diagnostic,
   but it is sampled at every torque balance's end, not averaged over 5 Myr bins. At 1350 °C it
   gives 42% (the old diagnostic 42% for abc): consistent.
7. Tests: the cap (`megathrust_pair_never_exceeds_the_cap`) and the two-plate behaviour
   (`megathrust_limits_the_pair`: unlimited = A to 1e-9, weak interface pushes less, every
   cell's force ≤ F). There is no direct test that the sheet's pair forces sum to zero; they do
   by construction (`force[cell] −= x; force[neighbor] += x`). Acceptable.

## Conclusions

8. **"The continents survive" needs a qualifier.** Mass yes (felsic 16.1 vs 16.6 × 10⁹ Gt), area
   −5.5 points, and the continental crust is thickened to a uniform ~48 km with 2% flooded
   (base 38 km, 34%). That is a side effect of the pair (bc0-nodrag looks like base) and not
   Earth-like. **Taken**: own section in the results and decision 1.
9. **The direction depends on the megathrust's strength.** The cap binds at 93–99% of the trench
   cells, so the strength sets how much of the bending is paid by the convergence. 1 × 10¹²:
   neutral (n 0.28), 4 × 10¹²: Korenaga (n −0.39). The value was fixed from the literature
   before the runs, but a reader should know the lean is not robust to the low end. Moreover
   the strength is held constant with T_p; a hotter subduction interface would have a
   shallower brittle–ductile transition, i.e. a narrower coupled width and a weaker interface,
   which would move a hot mantle towards the neutral end. **Taken** (sensitivity table; this
   point added to the caveats below).
10. **"Korenaga's shape" of T_p (warming ~500 Myr, then cooling).** Depends on the start
    (1550 °C at 4.0 Ga) and the radiogenic heat; it is the model's outcome, not a fit, but one
    trajectory shape from one start is weak evidence. Worded as "not forced" only. OK.
11. **Drag on is still classical**, more weakly (n 1.4 vs 3.3) — reported as such; the evolving
    mt (T_p −19 K vs base) is classical, and it loses continental area through the step-2
    mechanism (fast deforming plates), not A's (stacking 201 vs step 2's 169; abc's
    deformation 21 cm/yr is gone). OK.
12. **Calibration.** Only the 2 × 10¹² variant is checked at 1350 °C (all within the plan's
    tolerances; plates +14%). The sensitivity variants and bc0 are not recalibrated; bc0 happens
    to be within the tolerances too. The 1 × 10¹² variant is not (age +22%), so its "neutral" is
    partly a changed present day. **Taken** (noted under the sensitivity table).
13. **Statistics.** Evolving comparisons are 8 paired seeds, Holm over four primaries; the
    sweeps are 4 seeds and descriptive. No seeds were excluded (no climate failure in 52 seeds),
    so there is no selection. OK.
14. **The net rotation of 0.5–1.3 cm/yr** is a mantle-frame quantity of a model without a
    defined hotspot frame; Earth's 1–4 cm/yr depends on the frame. Only the comparison with
    A's ~12 cm/yr is meaningful. Worded so.

## Verdict

The implementation does what the plan says, reproduces A when off, and the cap holds. The
main result (megathrust-limited A with the drag off: Korenaga-leaning, continental mass kept,
no runaway) holds in paired tests; its two qualifiers are the thickened continents and the
strength dependence of the lean. Both are in the results and the decisions.
