# #312 review of the results (branch agent/issue-312 at d532f29)

**Verdict: the root cause is supported, the fix is correct, and the checks are sound. I found
nothing that blocks a PR.** The code and the evidence agree on the 0/0 → NaN → `mass / 1e-9` →
cap-fill → sea-level chain. With only the fix, the failing seed runs to 5000 Myr. Healthy
1000 Myr runs keep main's hashes bit for bit. Points 1–3 below are corrections to the notes and
to one doc comment. Points 4–8 are optional hardening.

## What I verified

- **The chain** (boundaries.rs:641–683, 1425–1426). For a loser with `thickness = 0` and
  `density = 0`, `held = 0·0·marble = 0`, so `co2_marble = 0`. The same holds with marble off.
  The old middle term was therefore `0/0 = NaN`. The thickness was NaN, and the density was
  `mass / NaN.max(1e-9) = mass / 1e-9`. In `apply_additions_inner`,
  `share.min(room)` with `share = NaN` returns `room`, so each reached sample was filled to the
  cap. `remaining <= thickness·1e-9` is false for NaN, so nothing stops it.
- **Evidence.**
  - Probe: every sample is healthy through `rotations` at 4934. After `apply_additions`,
    `bad=271` samples have thickness exactly 75 000 m and density 4.1135e15 kg/m³. That density
    means an addition mass of about 4.1e6 kg/m², which fits `mass / 1e-9`.
  - Dump at 4934: 271 cells with density above 5000 kg/m³, all on plate 1. The dense crust
    reaches 1.147e16 m. 40 961 cells lie more than 100 km above sea level, and one cell lies
    below it, at −1.269e8 m. The log gives an ocean area of 1.245e10 m², which is one cell
    (4πR²/40962), and the lakes hold 3.7246e35 m³. The dumps for 4930–4933 are healthy: relief
    −9.68 to +4.32 km, bedrock density ≤ 2950 kg/m³, isostatic density ≤ 2972 kg/m³, and the
    ocean on 27 595–27 675 cells.
  - The repro is deterministic: it gives the same ERROR value and the same sheet panic
    (9.565e4 sub-cycles at 4935) as the original run.
- **The fixed run** is at 4aa269e, which is f457382 plus the fix; I checked this in
  `runsd.log`. Its state hashes match the original at all 50 snapshots up to 4900 Myr. It
  reaches 5000 Myr with no ERROR and no panic. The global mean stays within 20.49–36.88 °C,
  and pCO₂ ends at 0.0062 bar. All of this matches results.md.
- **Bit identity.** When `co2_marble == ±0` and the density is finite and above 0,
  `x − (±0/ρ) == x − 0.0` exactly. When `co2_marble > 0`, the expression is unchanged.
  - Runs at e2e7ecc (checks and fix), seeds 8–15 × 1000 Myr: 88/88 hashes match
    `251f63e-main-s8-15x1000`. The only change in main between 251f63e and the branch's merge
    base is `sweep.yml`.
  - Runs at 6cd6d7c, seeds 8–15: also 88/88.
  - Runs at 6cd6d7c, seeds 0–7: no ERROR and no panic.
- **Plausibility checks.** They only read the state. `bedrock_densities()` was already computed
  there before this change. The hydrology check reads `ocean_volume()` before
  `set_lake_water`, so it really is the "before" ocean. With these checks, the #312 state would
  stop at 4934, before `erode`.

## Issues, by importance

1. **The origin of density 0 is attributed to the wrong cause.** Three places attribute it to
   "zero ridge crust from a cold mantle (#208)": the doc comment at boundaries.rs:1541–1546,
   results.md ("Mechanism", last paragraph), and the e2e7ecc commit message. The snapshot data
   do not support this. In `f457382-s0-5000myr/seed-0/cells_04900.csv`, 5634 cells have
   `thick == 0`, and 5627 of them have `dens = 2900`; only 7 have `dens = 0`. The dump at 4933
   has 9 cells with density 0. So zero-thickness ridge crust keeps a normal density and is
   harmless.
   - A likely producer of density 0 is `heal_gap` and the neighbour mixing
     (boundaries.rs:2031 and 2165, `density: mass / thickness.max(1e-9)`). These give exactly 0
     when every donor has zero thickness. I have not traced this in a run.
   - #208's zero ridge crust is still the precondition: no zero-thickness neighbours, no
     density-0 gap fill. But the comment should say "a sample without crystalline crust
     (thickness 0; e.g. a gap filled from zero-thickness neighbours, which gets density 0)".
     It should not say that zero ridge crust has no density.
2. **The count "7672 cells at 4900 Myr" is wrong** (results.md, Mechanism, last paragraph).
   The snapshot has 5634 cells with exactly zero thickness and 7674 with thickness ≤ 100 m.
   Only 7 cells have density 0. Say "5634 cells with zero crystalline crust (7 of them with
   density 0)". "None at 4500" is correct: 0 at 4500, 4600, 4700 and 4800.
3. **Smaller mismatches in the "healthy" column of results.md.**
   - Cell annual means: the table says −34…+49 °C, but the 251f63e baseline snapshots go down
     to −46.0 °C (seed 14), −44.7 °C (seed 9) and −41.9 °C (seed 8). −34.0 °C is seed 0's
     minimum only. The −150 °C bound still has a wide margin.
   - Relief −10.4…+5.3 km and density ≤ 2993 kg/m³ match the CSVs (−10 415 m and 5258 m
     for seed 0; 2993.1 kg/m³ for seed 11).
   - Caveat: the CSV `elev` is the cell elevation, not `sample_surface_elevations`, and
     snapshots are taken only every 100 Myr. The surface check itself ran only in the 8 final
     1000 Myr runs (e2e7ecc). The seeds 0–7 run was at 6cd6d7c, which has neither the surface
     check nor the fix. No long run has the new surface check on. The margins (about 10× for
     relief, 1.7× for density) make a false positive unlikely, but results.md should say which
     check ran in which run.
4. **The surface check's message names an innocent cell.** `check_surface`
   (plausibility.rs:84–106) reports the *first* out-of-range cell. At 4934 that is cell 0, a
   healthy cell at +9.35e16 m. The broken cells (for example 31069, or the first one with bad
   density, 38) are named only by the density check, which runs second. Suggestions:
   - check density first, or
   - report the number of failing cells and the most extreme one, as `check_climate` does.

   This would point straight at the broken crust. Also, `check_plausible` (planet.rs:1715)
   states the time twice: "at t = 4934.00 Myr: … at 4934.0 Myr".
5. **Other places where a density-0 sample gives 0/0.** These are latent, and the state stays
   safe today.
   - `mod.rs:3053` (`parts[0]*share[0] / crust.density`) and `mod.rs:3092`
     (`sample.bedrock_mass*keep[0] / crust.density`) pass NaN or ±inf to
     `apply_surface_change` when the recipient has density 0. `new_thickness.max(0.0)` turns
     NaN into 0, so the crust is unchanged. But `expected = NaN·0` makes `clamped`, and with
     it `surface_sharing.clamped` (reported at main.rs:1796), NaN. It is only a diagnostic, but
     it is silent.
   - `mod.rs:915` (`new_sediment·ρ / crust.density`) gives −inf, which `max(0)` clamps.
   - `mod.rs:2180` is guarded by `thickness·density <= 0`.
   - The root fix would be to stop producing density 0, for example by giving a zero-mass mix a
     nominal density. That changes hashes, so it belongs in a follow-up.
   - `apply_additions_inner` also has no guard against a non-finite `addition.thickness` or
     `addition.density`. A `debug_assert!` or skip there would turn any future NaN addition
     into a loud failure instead of 271 samples filled to the cap.
6. **The fix's guard is not bit-identical in theory for a negative `co2_marble`.** That needs
   `carbon.marble < 0`, which I could not find a way to produce, and the hashes show no
   difference. `if co2_marble == 0.0 { 0.0 } else { co2_marble / loser.density }` would be
   identical by construction. This is optional.
7. **Bottom-water check** (planet.rs:1664): `is_finite()` skips ±inf as well as NaN. If NaN
   means "undefined", `!is_nan()` is the better guard, so that infinity is still reported.
   This is minor.
8. **plan.md is stale.** It names the 3b5baa6 baseline (results.md uses 251f63e), and it has
   neither the surface check nor the fix. Also, the repro's `summary.txt` says "cancelled",
   although `artifact/` holds a complete run. A one-line note on where the artifact came from
   would help.

## Not checked

- I did not rerun CI (fmt, clippy, the 780 tests); the brief excluded builds.
- I did not determine which collision event produced the NaN addition, that is, the loser's own
  state. The probe localises the failure to the `apply_additions` phase, and the 0/0 is
  inferred from the code. The fixed run is strong confirmation of that inference.
