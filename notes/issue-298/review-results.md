# #298: independent results review (summary)

A separate agent re-ran `compare298.py` and `metrics277.py` (both windows) and parsed the logs.
- Every number it spot-checked in `results.md` matched. Main's seed-0 hashes equal the off-switch
  hashes (`off-switch-hashes.txt`).
- No must-fix. Should-fixes, all applied to `results.md`:
  - state the mantle's continental heat loss in TW (5.24 → 4.32 TW);
  - explain the foundering by thickness bin. The extra foundering is in 45–55 km crust, whose
    transition was below the crust in main; 55–65 km crust founders the same or less;
  - name main's two felsic-melt outlier seeds and soften the claim;
  - list the small side effects instead of "nothing else moves" (rift underplating, restite,
    pCO₂, breakups).
- Notes, added as caveats or tests:
  - the lid factor of the hotter mantle is not in L;
  - oceanic-origin transitional columns keep q_b;
  - the q_m = 0 clamp now has a test.
- Plausibility judged sound. The guardrails hold: T_p within ±25 K; crust mass −4.2%, worst seed
  −6.7%. Warnings, exit codes and run times are unchanged.
