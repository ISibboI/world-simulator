# #279 independent evaluation of the results

Scope: I checked `analyse-evolving.txt`, `sweep.txt`, `stability.txt`/`stability.py`, the raw logs
under `agent-scratch/runs/` and `agent-scratch/dbg/`, and the code (`git diff origin/main...HEAD`,
plus `mod.rs` `begin_step` and `sheet.rs` `transport_crust`). I did not start any runs. I judged by
physical plausibility for an Earth-like planet; grid effects are accepted.

## 1. Direction: classical. Supported for the central parameters, moderately strong

- **Fixed-mantle sweep (cleanest evidence).** The derived arm gives n(Q) = 1.51 (90% 1.22–1.78).
  It comes from runs that pass the stability thresholds: sweep-derived-1450 and -1550 had 0 of 4
  unstable seeds, though -1550 already had 2–9 unconverged solves per seed. Base gives −0.20
  (−0.39…0.00). So the shift is about +1.7 in n, and that is robust.
  - Caveat: n(Q per ocean area) = 1.05 (0.80–1.31) straddles 1, which reads as neutral by the
    sweep's own rule. Part of the "classical" Q comes from the ocean growing as continents shrink
    (29.8 → 25.2 % at 1550 °C). The honest summary is "classical in the total heat loss,
    borderline classical/neutral per area of sea floor".
- **Evolving runs (n = 14).** Every primary moves the classical way, with Holm p < 0.001:
  - T_p −42 K mean (−64 K at the end), loss_ref +13 TW (+40 %), age −34 Myr, speed ×2.2.
  - These are not artefacts of the speed spikes. Per-seed **medians** over 200–1000 Myr give
    4.3–6.7 cm/yr (derived) against 2.6–3.3 (base), and median loss 41–55 TW against 35–40 TW.
    The spikes are single 50-Myr snapshots (1 of 17) that recover.
  - Excluding the hung seeds 0 and 6 adds a small survivor bias. Both were running at least as
    fast as the others before they hung, so it biases against the classical result, not for it.
- **Strength.** "Classical at the central values" holds. "Classical" as a property of the derived
  drag does not hold in general:
  - e140 (n = 0.42, 0.26–0.58) and water03 (0.47, 0.28–0.66) are both neutral, and both stable.
  - The plan itself names activation energy (140–480 kJ/mol) and the early mantle's water as the
    open levers. Inside their plausible ranges the direction spans neutral to strongly classical.
  - The classical arm (n = 3.15, CI 1.26–5.89) is contaminated: 2 of 4 seeds were unstable, and
    seed 3 reached a mean of 105 cm/yr. Use it only as a bracket.
  - The e140, water03 and classical arms have only two temperatures each, so their n values are
    two-point slopes.
- **Error: the water03 1350 °C point is not "identical by construction".**
  - `derived_drag` normalises to today's water (`water: 1.0`). With `asthenosphere_water=0.3` the
    drag at 1350 °C would be about ×3.25 (drag.py), not 1.
  - `sweep-water03-1350` is just a copy of base-1350 (its summary points to sweep-base-1350).
  - So the water03 slope compares wet-today against dry-hot (0.317× drag). That is a reasonable
    "the early mantle was drier" scenario, but it must be described as that. At constant water the
    temperature dependence is unchanged (0.098×).
  - The e140 arm is fine: its reference keeps the same activation energy, so it gives 1 at
    1350 °C.

## 2. Stability: it fails. The verdict is supported, but the counts need correcting

- **The pass rule is clearly failed.** Plan §4 says no failed seed and no snapshot above 20 cm/yr
  mean speed.
  - Evolving: 2 seeds hung, and 4 had a mean speed above 20 (seeds 1, 2, 14, 15; up to 51 cm/yr).
  - fixed1600: seeds 4 and 7 hung, and every seed crossed a threshold.
  - The c3 log shows the scale of the excursions: mean 358 cm/yr, sheet rms 1612, max
    10 248 cm/yr. They are unphysical by any reading.
- **Fairness of the thresholds.**
  - They were fixed before the runs and read from every snapshot. Counting episodic spikes that
    recover is correct: a state at 10⁴ cm/yr is wrong even if it recovers.
  - With 50-Myr snapshots most spikes are probably missed, so all the counts are **lower
    bounds**. The review asked for per-step criteria.
  - The sheet-rms > 10 cm/yr criterion is weaker evidence. Deformation speed scales roughly as
    1/drag, so at drag ≈ 0.1 the steady sheet rms sits near the threshold (per-seed medians
    3.6–6.7 against base 0.4–1.0).
  - 7 of the 14 "unstable" evolving seeds fail **only** on sheet rms (3, 4, 5, 7, 10, 12, 13;
    seed 10 at 10.2). The hard count (hang or speed criterion) is **7 of 16** (0, 1, 2, 6, 9, 14,
    15). Report both. Either way it fails.
- **Corrections to `stability.txt`.**
  - fixed1600-derived says "6 of 6". It is **8 of 8**: the glob misses seeds 4 and 7, which hung
    and have no directory.
  - The "unconverged" column is inflated. `sheet.unconverged` is a running total
    (`sheet.rs:374–377`), and `stability.py` sums it over the snapshots. The real final totals are
    1–16 per derived seed (for example seed 1: 16, not 250).
  - The `unconverged` mean in `analyse-evolving.txt` is likewise a mean of running totals. The
    direction is right; the label is misleading.
- **What the ablations show** (classical seed 3 at 1550 °C, 300 Myr, one seed, chaotic, so the
  evidence is indicative):
  - c3: blows up at 180 Myr and again at 295–300 Myr. The episodes are recurrent.
  - nosheet: stable throughout (3.3–4.4 cm/yr). **The deforming sheet is necessary for the
    runaway.**
  - minv (viscosity floor 10²⁸): no runaway, sheet rms < 1. But unconverged solves climb from 2 to
    176 (running total), so this is not a free fix. It does implicate power-law softening down to
    the floor, with only the weak drag to restore.
  - pA (boundary couplings scaled with the drag): still blows up, at 210 Myr with a mean of
    590 cm/yr. The review's first suspect, the unscaled lagged coupling, is **not the sole
    cause**.
  - dt 0.25: only a mild excursion at 175 Myr (rms 34), with no catastrophe in 300 Myr. A
    dt-dependent excursion points to a **numerical** instability (explicit or lagged coupling
    between the velocity solve and the softening sheet), not a physical runaway. On one seed this
    is suggestive, not proven.
  - pt0/pt1: plume traction puts plates at 23–28 cm/yr within 5 Myr. It was rightly turned off,
    and nothing under `runs/pt/` should feed a verdict. Plume traction is not the root cause
    either: with it off, the evolving runs are just as unstable.
  - **Root cause:** sheet numerics exposed by a low drag. The drag derivation itself is not at
    fault. It behaves like Arrhenius with E_eff ≈ 288 kJ/mol, and the classical bracket fails the
    same way. Any classical drag will hit this until the sheet is fixed.
- **Hangs: plausibly livelocks, not NaN. Not proven.**
  - In derived seed 0 the wall time per simulated Myr grew from 7 s to 48 s, 4.6 min and then
    12 min before the hang. The aerosol source rose ×46–114 (runaway spreading) and the climate
    collapsed (−45, −140, −827 °C). In c3's blow-up step the transport time went from 17 s to
    170 s.
  - Both loop counts are unbounded and grow with velocity: `substeps = (max_angle/…).ceil()
    .max(1.0) as usize` (`mod.rs:1328`) and `cycles = (largest/0.5).ceil().max(1.0) as usize`
    (`sheet.rs:1691`).
  - +inf saturates to `usize::MAX`, and a huge finite value is a livelock in practice. NaN does
    *not* hang these loops: `f64::max` drops NaN, so they give 1. NaN instead panics elsewhere
    (e480 seed 0: "min > max, or either was NaN").
  - No stack sample was taken before the runs were cancelled. Recommendation: cap both counts and
    abort with a diagnostic, assert that velocities are finite, and sample a stack (gdb/perf)
    before cancelling a future hang. This is a robustness fix, not tuning.

## 3. The derived arm's other metrics: mostly contaminated

- **Interpretable**, because they follow the speed and the medians confirm the shifts: new sea
  floor ×2.1, arcs ×2.1, bending share 72 → 89 % (the drag's share of the resisting power falls
  as expected), q +24 mW/m², pCO₂ +0.3 bar. T unchanged.
- **Contaminated, not physics:**
  - stacking ×9 (min 129 against base max 65) and deform_rms ×10. These are sheet quantities on
    the unstable path.
  - A persistent sheet rms of about 6 cm/yr, comparable to plate speed, means the plates are no
    longer rigid. That is implausible for plate tectonics and follows from `sheet.rigid_viscosity`
    being calibrated against today's drag (review B1.3).
  - foundering ×3.4 (eclogite in crust thickened by stacking).
  - Continental area −6.7 points and felsic −2.2. These may come partly from stacking or
    foundering and partly from faster recycling; they cannot be separated.
- **Unclear:** net rotation ×2.7 (plausible with weak coupling, but sheet-affected), and the fewer
  continental losses (follow from the smaller continental area).
- Do not use the derived arm's continent, stacking, deformation or foundering numbers for
  decisions until the sheet is stable at low drag.

## 4. Caveats, overstatements, framing

- Errors and overstatements to fix:
  1. fixed1600 "6 of 6" should read 8 of 8.
  2. The "unconverged" sums are wrong (running totals).
  3. The water03 1350 point is not identical by construction; describe the arm as a
     wet-today/dry-past scenario.
  4. "14 of 16 unstable" mixes hard failures (7 of 16) with sheet-rms crossings that partly
     reflect 1/drag scaling. State both.
  5. Do not call the direction "classical" without the per-area n (≈ 1.05, neutral-borderline)
     and the fact that the E/water levers make it neutral.
  6. The code comment for `plume_traction` cites `notes/issue-279/results.md`, which does not
     exist yet.
- Single-seed ablations, 300 Myr, chaotic trajectories: the root-cause attribution (sheet:
  certain; dt-dependence: likely; coupling scaling: ruled out as sole cause) is indicative.
- One observation to check, not a conclusion: with no sheet the classical bracket ran at only
  3.3–4.4 cm/yr at 1550 °C (base with sheet: 3.06). The rigid-plate response to the drag may be
  modest, with much of the speed-up going through sheet/boundary coupling. A base-nosheet arm
  would settle it, and it matters for how much of "classical" is physics versus sheet behaviour.
- **Framing for Sebastian.** He is not choosing between "derived on" and "derived off". The
  findings and the decisions are:
  - (a) The physics is sound and gives a classical drag at the central values: n(Q) ≈ 1.5, neutral
    per area of sea floor, and neutral for E = 140 kJ/mol or a drier past mantle.
  - (b) The model cannot currently run with any classical-strength drag. The deforming sheet goes
    numerically unstable (hangs and 10⁴ cm/yr spikes), independent of how the drag is derived.
  - Recommendation: keep `drag_derived` **off** by default and merge it as an option. Open a
    follow-up to make the sheet robust at low drag: an implicit or semi-implicit coupling, a
    rigid_viscosity consistent with the drag, and capped loop counts with an abort. Then re-run
    the evolving comparison with per-step stability criteria.
  - The open physics choice for Sebastian is the effective activation energy and whether the early
    mantle was drier. That choice, not the column law, decides classical versus neutral.
  - "Lean Korenaga" gives no reason to force either choice. The plan already notes that
    Korenaga's slower plates come from bending, not from the drag.
