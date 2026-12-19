# #277 plan review (independent)

Reviewed: `notes/issue-277/plan.md` (5b5cc0b) against `src/tectonics/` on main 8698799 and
`notes/issue-267/results.md` §11–12, `notes/issue-285/results.md`. Frame: Earth-like planet,
physical plausibility and conservation, no knobs fitted to targets.

**Verdict:** the physics of both sources is sound in form and the magnitudes are plausible for
a hot (T_p ~1590 °C) mantle. Leaving arcs and plumes unchanged is justified. Two things should
be settled before the seed runs: the incremental φ-based rift melt is not path-independent
in the sheet, so noise and creep/healing cycles can "pump" melt (B1), and full underplating
conflicts with the thickness-based breakup criterion (B2). Several "should" items concern the
heat magnitude (#298), consistency between hooks, and the statistics.

## Blocking

1. **Rift melt is pumped by zero-mean strain noise and by stretch-and-heal cycles.**
   `ΔM = M(L(φ_after)) − M(L(φ_before))` telescopes only while φ only rises. In the model φ
   heals with age, and shortening never lowers it (`sheet.rs` ~1790: only `strain > 0`
   heats; `new.birth.max(...)`). So (a) a dilatation that switches sign from step to step
   (velocity-solve noise, diffuse deformation) makes net melt, and (b) slow background
   stretching balanced by healing gives a steady melt flux with no net thinning. The sheet
   applies β to *every* positive dilatation, not only above `RIFT_FABRIC_MIN_RATE`
   (1e-15 /s, ~3 %/Myr). The threshold is low: at T_p 1591 °C `z_s` ≈ 127 km against
   `L_c` = 130 km, so any continental lithosphere with φ > 0.023 (thermal age ≲ 130 Myr)
   melts at the first increment. (c) Re-stretching the healed lid re-melts residue that
   already gave its melt (depleted mantle), which the formula does not know about.
   *Needed:* (i) the model's own rate dependence of ridge melting
   (`ridge_crust_thickness`: `1 − exp(−rate / 1 cm/yr)`, Bown & White 1994), applied to the
   equivalent opening rate (strain rate × cell width). This is the same physics as the
   plan's caveat on slow rifts (conductive loss), not a new knob, and it removes most of the
   noise. And/or (ii) the rift-fabric threshold the sheet already uses. (iii) A diagnostic that
   splits the rift melt by strain-rate class (below/above `RIFT_FABRIC_MIN_RATE`) and by hook,
   checked in the 100 Myr sanity run *before* the 8-seed arms. If more than a small share
   comes from sub-threshold samples, the result is an artefact.

2. **Interaction with breakup (thickness criterion) is not analysed.** `M(L→0) = h_r`, which
   is 26 km at T_p 1590 °C, above `breakup_thickness` = 15 km. In `stretch` the donors are
   thickened by their underplate each time they give crust, so `given` stays above
   `breakup_thickness`. The rift can then go on widening as mafic-rich "continental" crust
   until the donors' bulk felsic falls below 0.315 (`continental_share` = felsic/0.63 < 0.5 →
   no longer donors) rather than breaking up as before. This can change breakup timing,
   plate count, continental area and margin subduction (`crust_resists_subduction` reads
   buoyancy). Physically, volcanic margins do break up with 15–25 km of igneous crust. The
   breakup criterion should look at the stretched *pre-existing* crust (β), not at the
   thickness including new underplate, or the plan should argue why it doesn't matter.
   *Needed:* decide this in the plan; log breakups (count, rift-to-breakup time) and plate
   count as secondary metrics; check them in the sanity run.

## Should

3. **The new rift-gap sample's φ_before is unspecified, and the hooks read different ages.**
   For the new sample in `stretch` (boundaries.rs ~1975–1982) its φ is derived from the
   donors' *post*-stretch fraction with a second β. For melt to telescope, φ_before must be
   the donors' *pre*-stretch mass-weighted φ, not 0 (overcounts) and not their post value
   (undercounts). Also read φ_before before `crust.birth` is overwritten (line 1953–1954).
   `stretch` and the sheet use `crust.age` (birth). `creep_sections` uses `strength_age`
   (birth or plume/creep `reheated`) and changes only `reheated`. So a creep increment's
   heating is invisible to a later sheet/stretch φ_before, and the same thinning melts twice.
   Creep also thins "in its strength only: no crust moves, the column is not thinned and not
   lifted" (breakup.rs 809–816). Adding melt there contradicts the model's own description.
   **Recommend dropping the creep hook.** It is off by default (`creep: false`), so it is
   dead code in the runs anyway.

4. **Heat: magnitude and intrusion temperature (#298).** Sensible heat from T_p overstates
   it. Primary melts arrive at the Moho at ~1250–1350 °C after adiabatic decompression and
   melting, not at T_p 1590 °C. Using T_p adds ~0.3 MJ/kg, the same size as the latent heat.
   Magnitude with the plan's numbers (β = 2, T_p 1590, ~5.6 km underplate under ~20 km
   stretched crust): `latent_moho_change` gives ΔT_Moho ≈ 2·1.1 MJ/kg·1.6e4 kg/m² /
   (2.5e6·2.6e4) ≈ **+500 K**. On main the continental Moho is already ~1046 °C and that of
   crust > 50 km ~1248 °C (#285). *Needed:* use the melt's temperature (or the model's
   liquidus, e.g. 1250–1300 °C); clamp the Moho temperature after the pulse to at most that
   temperature; use the post-addition thickness. Report the rift-zone Moho temperature and
   felsic melting next to #298's metrics. The added felsic melting also makes restite, which
   counteracts the primary metric. Report it.

5. **Delamination geometry is internally inconsistent; it is not a "lower bound".** The melt
   assumes asthenosphere rises from `z_s` to the Moho, but the volume is only the crustal
   drip's, and the lithosphere's thermal state (φ, strength age) is not reset where
   asthenosphere now sits at the Moho. If only the crustal root goes, mass balance lifts the
   lithosphere base by Δh at ~130 km (below `z_s`), which gives ~no melt. If the mantle
   lithosphere goes too (Kay & Kay 1993; Jull & Kelemen drips carry the lower lithosphere),
   the volume is larger *and* the column should be reheated (uplift, weakening). That also
   prevents a later rift at the same place from melting the same mantle again. Pick one
   consistent picture and state it. Minimum: call it an approximation with a stated
   geometry, not a lower bound. Small corrections: the replaced volume is the removed crust
   thickness (`remove_mafic` at `MAFIC_DENSITY.max(density)`), not `m_f/ρ_e` (~15 % less).
   At 1350 °C/50 km the formula gives ~0.037, not ~0.05.

6. **Delamination underplate in thick, hot crust re-founders quickly; report net, not gross.**
   It is added below the transition where the Moho is ~1250 °C (fast foundering). Most of it
   goes again within a few steps. The ledger's gross "delamination melt" then inflates
   because of the geometric series, and both foundering and tonalite (`mafic_melt_fraction`
   of the re-foundered basalt) rise. Report net residence (underplate mass present in the
   lower crust) and the re-foundered fraction. Also state whether the hook is restricted to
   continental lithosphere: `founder_eclogite` runs on *every* sample, including oceanic
   plateaus and oceanic arcs.

7. **Thickness cap with Top placement can remove old lower crust.** `add_crust_with` ends in
   `thin_from_below`. The erupted 1/11 on top of a capped column removes the column's
   *bottom* (restite-rich lower crust), a spurious mafic shift of the primary metric. Add the
   intrusive part first and let the cap trim that, or skip/record as `AdditionsLost` at the
   cap. Rare (cap columns ≤ 0.002 %), but cheap to get right.

8. **Statistics cannot pass Holm with 8 seeds as specified.** The exact two-sided Wilcoxon
   signed-rank test at n = 8 has a minimum p of 0.0078. Holm over #285's ~51 metrics makes
   nothing significant, and pairing by seed means little after the runs diverge. Make the
   Holm family the primary metrics only (lower-crust felsic, lower-crust silica index,
   optionally bottom-layer felsic). Use Mann–Whitney as the main test (8 v 8 min p 1.6e-4)
   and report secondaries descriptively. For context: the seed spread of the bottom-layer
   silica index was 0.18–0.38 (#267 §12). Give a priori an effect size you expect (see 9) to
   judge whether 8 seeds can resolve it before the 16-seed extension.

9. **Continental mass and classification side effects need an a-priori estimate.** 2–4 Gt/yr
   over 1 Gyr is 2–4 × 10²¹ kg, of order 10–20 % of an Earth-like continental mass. It lowers
   bulk felsic, and with it `continental_share` (felsic/0.63), which drives
   `is_continental_origin`, donors, buoyancy and subduction resistance. Stretched margins with
   much basalt can flip to non-continental. The plan lists volume/area/bulk felsic (good).
   Add the continental *mass*, the share of samples near the 0.5 continental-share threshold,
   and a simple box-model estimate of the expected lower-crust felsic change (supply vs the
   4.6 Gt/yr mafic-only foundering and the restite accumulation) so the outcome can be read
   against an expectation.

## Minor

10. **McKenzie & Bickle check** maps their T_p 1280 °C onto the model's reference (1350 °C →
    `z_s` 62 km). That is a recalibration; the model's own `z_s` at 1280 °C would be ~43 km.
    Say so. The numbers at 1590 °C check out (1.2 km at β 1.3, 6.2 km at β 2).
11. **Threshold sensitivity:** with `z_s` (0.27 km/K) ≈ 127 km and `L_c` = 130 km, onset
    depends on T_p within ~10 K. Report T_p alongside the rift melt. `L_c` is the plume
    module's parameter, not fitted here; fine, but note it. The plume `lid_factor` keeps
    130 km for stretched continents (pre-existing; no double counting, since the rift melt
    uses ambient T_p).
12. **Activity view:** `RIFT_MELT_SHARE` (0.1 of a ridge) will disagree with the simulated rift
    melt. Show the simulated one, or note the discrepancy.
13. **Early hot phase:** the metric window is 500–1000 Myr with 100 Myr snapshots. The
    differentiation pulse is at 100–400 Myr (#267 §12). Report 0–500 Myr means as a secondary
    from the same runs (no extra runs).
14. **Baseline:** `~/baselines/INDEX.tsv` has no entries. The main 8698799 arm must actually be
    run and registered (it is in the 16-run count, fine).
15. **Off-switch / determinism:** all hooks are in serial loops, no RNG; no new crust state,
    so no codec change. Make the off path skip the hook entirely rather than add `+0.0`
    (−0.0 corner cases), and keep the 20 Myr state-hash check against main. Donor
    selection uses `is_continental_origin_column`, the sheet uses `is_continental_origin`;
    keep that as is but be explicit about which hook applies to which.

## Arcs and plumes: justified

The continental arc addition is already the crust that stays (bulk 0.63, lower 39 % at 0.2,
`Placement::Wrapped`). Adding its ultramafic/garnet-pyroxenite cumulate complement as
2950 kg/m³ crust would be wrong (it is mantle-dense; Jagoutz & Schmidt 2013). Plume crust is
already all at the base. Neither double-counts the new sources. The lever that matters most
for the lower crust is still the plan's point 1: foundering takes the mafic component and
leaves felsic restite, so any mafic supply is removed preferentially while restite
accumulates. Underplating can only dilute that. The plan is right to leave it to Sebastian.
The report should give him a number for it (how far underplating got vs the 0.2 reference).
