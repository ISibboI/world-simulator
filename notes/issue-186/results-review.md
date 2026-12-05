# Independent check of notes/issue-186/results.md (sea-ice evaporation)

Checked against `agent/issue-186` at 62dea77 (code edf030c), the raw logs of `runs/on`,
`runs/off` and main's `issue-245/agent-scratch/runs/main3` (source 875afa75f2, `--duration 1000`,
per `runs status`). Read-only; own parser (`~/tasks/issue-186/tmp/chk/p.py`, `t.py`, `s.py`,
`o.py`), not analyse.py. Nothing built or run.

## Verdict

**Results confirmed; conclusions sound, with small wording fixes.** Every number in the table
and the text reproduces from the logs (window 100–1000 Myr, 19 snapshots per seed, paired SE over
8 seeds). "Off = main" holds more strongly than claimed. The code does what the notes say. The
direct effect is correctly characterised and robust (same sign in all 8 seeds). The "within
noise" reading is justified. Two statements should be qualified: that clipping is unrelated to
the change, and that ice-free ocean is "unchanged".

## Findings

1. **Info (confirms): "off" = main exactly, not only on 672 values.** With timestamps, timing
   figures ("x.x s"), the override line and the new sea-ice line masked, the full logs of all
   8 seeds are identical to main's. The only differences are the "Finished in" times. The
   `state hash` lines match at every snapshot (e.g. seed 0: ...e3e91fb5, c2d6ab72, 85c4f299 in
   both). So the switch is a true no-op, and on − off isolates the change.

2. **Info (confirms): table numbers.** My values: P 1.0474/1.0680, −0.0206 ± 0.0181; prevented
   0.002266 ± 6.5e-5 (34.8 SE); P>60° −0.0156 ± 0.0049 (3.2 SE); E>60° −0.0149 ± 0.0036;
   ocean E>60° 0.2322/0.2525, −0.0203 ± 0.0015 (13 SE); area +0.061 ± 0.096; extents
   3.48/3.06 and 3.34/3.58; land P −0.036 ± 0.036; T −0.30 ± 0.26; polar T (>70°, the
   log's "poles") +0.25 ± 0.30; frozen +0.23 ± 0.14; albedo +0.0037 ± 0.0026; pCO₂ +0.029 ±
   0.017; weathering +0.08 ± 0.12; snow +860 ± 396; closure +2e6 ± 8e6; lakes −608 ± 836 /
   −660 ± 834. All match the table to its rounding. Time series of prevented E: 0.00205–0.00245
   (the text says 0.0021–0.0025; 1000 Myr is 0.00205, so "0.0020–0.0025" would be exact).
   Water: P = E to 2 decimals at 335 of 336 snapshots (exception on/seed 6/900 Myr: P 1.08 vs
   E 1.06, clipped 1.93 %). Non-zero clipping at 18 (on) and 8 (off) snapshots; the largest
   off value is 0.11 %. Carbon: |residual| mean 8.5e7 / 8.3e7 mol over all snapshots, printed
   ratio about 4.9e-14 of the reservoirs in both. All as stated.

3. **Low: the direct effect "≈ 0.17 m/yr over the ice" is about 0.15.** 0.00227 m/yr divided
   by (ice area 1.93 % of ocean × ocean fraction 0.79 from the "ocean xx%" log line) gives
   0.15 m/yr. 0.17 corresponds to an ocean fraction of 0.70. Both values are cell-count based, so
   this is only approximate. Otherwise the characterisation is right. The polar-ocean drop
   (−0.020 m/yr) is what 0.0023 m/yr global concentrated on the ~11 % of the planet that is
   ocean poleward of 60° predicts, so the suppression sits where the ice is. Ocean E>60° is
   lower in all 8 seeds (−0.016 to −0.030) and P>60° in all 8 (−0.0006 to −0.033). "Many
   standard errors" fits ocean E (13 SE); for P>60° it is 3.2 SE ("several").

4. **Low: clipping happens more often with the change; "not a leak of the change" should be
   softened.** On: 18 non-zero snapshots in 7 seeds, including 1.93 % and 0.22 % (seed 6,
   850/900 Myr, a cold phase, T ≈ 15.7 °C). Off: 8 in 5 seeds, at most 0.11 %. In `solve_month`,
   P = E + convergence/area, clipped where negative, i.e. where the vapour solve is not
   converged. Under full ice the change sets E = 0 exactly, which plausibly makes a negative
   residual more likely in a divergent polar cell. That is a pre-existing mechanism, not a
   conservation bug in the new code, and the budget recovers at 950 Myr. But the data do not show
   that the change has no part in it. "A month's Newton solve did not converge" is inferred from
   the clipping, not logged. Suggest: "clipping occurs on main too; it is more frequent with the
   change (18 vs 8 snapshots), possibly because fully iced cells now have E = 0; it is a solver
   convergence issue, tracked separately". Optional follow-up: a unit test with c = 1 cells under
   divergent winds, checking `clipped`.

5. **Low: "within about one SE" is slightly generous; state the detection limit.** N-March
   extent is 1.5 SE and albedo 1.4 SE (albedo is not mentioned in the text). The borderline trio
   is driven by seeds 6 and 7. Seed 7: T −1.8 K, snow +2884 km³, pCO₂ +0.11. Seed 6: snow +2030,
   pCO₂ +0.08. The other seeds scatter around zero (T paired differences range −1.8 to +0.55 K).
   This supports the chaotic-divergence reading. With ~20 metrics, one at ~2 SE (df 7, p ≈ 0.07)
   is expected by chance. A sentence like "effects smaller than ~0.5 K in T or ~0.04 m/yr in
   global P are not resolvable with 8 seeds" would make "no detectable effect" precise.

6. **Low (physics, documented): perennial or thick pack ice now has E = 0, and leads evaporate
   only ≈ 0.26 m/yr.** The implementation took the plan review's `max(T, T_f)` but not its other
   two suggestions. It ties the air humidity to the open-water temperature (`bulk(max(T,
   −1.8))`), not to the ice-surface temperature, and it has no lead floor. results.md explains
   this (air humidity tied to the surface; a lead floor would add < 1 cm/yr, which I confirm:
   2 % × 0.26 m/yr). Earth's leads evaporate more (latent ~50–100 W/m² ≈ 0.6–1.3 m/yr per lead
   area; the review's 8–9 m/yr looks too high), but over 1–2 % lead fraction that is still only
   1–2 cm/yr. Irrelevant on this warm barren planet: its ice is seasonal only, and N-September
   and S-March extents are 0 in every snapshot. For a cold or snowball state the PR should say
   plainly that ice-covered ocean then has no evaporation at all.

7. **Low (code vs text): "Ice-free ocean is unchanged" is only approximately true.** With the
   switch on, open water is evaluated at `max(T, −1.8)`. Where c < 1 but the monthly mean T of the
   cell is below −1.8 °C (monthly averaging of a freezing month, separate interpolation of T and
   c from the coarse mesh), the cell now evaporates more than on main, and `ice_suppressed` is
   locally negative. The NaN/empty fallback (`ocean_open_water` → 1) also uses `max(T, T_f)`,
   so without sea-ice data a cold ocean cell evaporates as open water at −1.8 °C. The review's
   finding 2 suggested the `ice_free(T)` fallback instead. In practice NaN arises only off the
   ocean or with empty fields (unit tests, a climate update before the first temperature update),
   so this is negligible here. The doc comment "the whole cell evaporates" could add "at least at
   the freezing point".

8. **Info (code checks, all OK).**
   - Month indexing: `monthly_sea_ice.get(months[slot])`, the same index as
     `monthly_temperature`/`lake_ice`. Month 0 is January, so the extent indices 2/8 are March and
     September. The logs show the expected hemispheric pattern (N max in March, S max in
     September, zero in the summer months). Note that the climate solves only Jan/Apr/Jul/Oct
     (`months: 4`), so the March/September extents are diagnostics, not solved months, as the
     review's finding 4 says. Not wrong, just worth knowing.
   - Lake potential is computed from the unscaled `surface` (= main's old `evaporation`), so it is
     not double-scaled (review finding 3 addressed).
   - NaN handling: `filter(!is_nan)` then `1 − clamp(c, 0, 1)`; tested.
   - `monthly_sea_ice` accumulates the same `min(h/0.5, 1)` as `annual_sea_ice` per substep and
     season (reset yearly), uses the same monthly means and the same interpolation. NaN on land and
     lakes. Its unit test checks that the 12-month mean equals `fields.ice`.
   - Diagnostics: suppressed = area mean of the annual mean of (bulk(T) − E), 0 when off. Polar
     means are area-weighted with |lat| ≥ 60°, and ocean = climate `elevation < 0`. The sea-ice
     area and extents are cell-count shares of the temperature model's ocean cells. The extents
     are a share of the *global* ocean, not the hemisphere's ocean, which is worth saying in the
     table header.
   - The off branch reproduces main bit for bit (finding 1).

9. **Info (plausibility, Earth-like planet).** A warm barren planet (18 °C, poles −2.4 °C at
   >70°, ~0.5 bar CO₂) with ~2 % seasonal sea ice and ~3.5 % winter extent per hemisphere is
   consistent. The change removes ~0.15 m/yr of evaporation where the ice sits, and polar ocean E
   of 0.23 m/yr with P 0.49 m/yr fits a mostly ice-free subpolar sea. The Earth comparisons
   (Arctic E ~0.1 m/yr, P 0.25–0.3, sublimation a few cm/yr) are of the right order. No coarse-grid
   artefact needs flagging beyond the ~440 km cover interpolation already listed in the caveats.
