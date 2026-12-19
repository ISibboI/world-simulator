# #277: mafic underplating of continental crust — plan

Issue: <https://github.com/ISibboI/world-simulator/issues/277>. Follows #270 (layered crust with
restite, `notes/issue-267/`), #282/#281 (heat by layer and composition), #288, #290 (merged).
Base: main 8698799.

Frame: an Earth-like planet, not Earth; physical plausibility, conservation, plausible ranges;
grid effects (~110 km cells) accepted (#64). Barren planet first. Mantle and plate thermal
questions lean towards Korenaga. **No knob fitted to a target**: every number below comes from
the model's existing melting model or from the literature, none is tuned to the lower-crust
composition.

## 1. The problem and where it comes from

On main (b4b1c64, #285's baseline; 8 seeds, 500–1000 Myr) the bottom layer of continental crust
is 0.47 felsic, of which 0.456 is restite and 0.013 fertile; its silica index (restite at its
mass-balance silica) is 0.31. Earth-like lower crust is ~0.2 on this scale (Rudnick & Gao 2003:
53.4 wt% SiO₂). Continents start with 0.2 in their lower 39%, and arcs on continental crust add
the same profile (`Layers::differentiated(0.63)`: 61% at 0.905 on top, 39% at 0.2 at the base).
So the lower crust *becomes* felsic while the model runs:

1. **Foundering takes only the mafic part** of each layer below the eclogite transition
   (`mafic_below`, `Layers::remove_mafic`); the felsic part and the restite stay. Continental
   crust loses ~4.6 Gt/yr of mafic mass this way (main, #285), most of it from the bottom layer.
2. **Melting** turns fertile felsic material into restite, which stays at depth and counts as
   felsic (#270).
3. **Mixing and merges** blur the boundary between the felsic top and the mafic base.

Against this, the mafic supply to the continental lower crust is: the lower 39% of arc crust on
continental upper plates (~1 Gt/yr of mafic mass, rough estimate from the arc mass budget),
plume crust (LIPs, tails; already underplated at the base, `Placement::Bottom`) and underthrust
crust in collisions. Two physically expected supplies are missing:

- **Decompression melting under stretching continental lithosphere** (rifts, extending
  continents). The activity view shows a rift magma supply (`activity.rs`, 10% of a ridge's), but
  the simulation adds no rift magma: stretching is mass-conserving and only heats the
  lithosphere (McKenzie's β).
- **Melting of the asthenosphere that replaces foundered roots** (post-delamination magmatism:
  Kay & Kay 1993; Sierra Nevada, Puna, Tibet; Ducea 2001). The model removes the eclogite and
  nothing comes back.

Both are decompression melts of the mantle the model already describes: the ridge crust
thickness `h_r(T_p)` (`normal_ridge_thickness`, 7 km + 80 m/K of excess, 26 km at 1590 °C) and
the depth at which melting starts, `z_s ∝ T_p − T_sol` (`thermal.rs`, `lithosphere.rs`: ~2 GPa
at 1350 °C, ~3.7 GPa at 1550 °C; `T_sol` = 1120 °C).

**Arcs are not changed**, deliberately: the model's arc addition is already the crust that stays,
with its gabbroic lower crust at the base (39% at 0.2, `Placement::Wrapped`). What it leaves out
(`ARC_CUMULATE_RATIO` = 2, a diagnostic) is the ultramafic and garnet-pyroxenite cumulate
complement (Jagoutz & Schmidt 2013; Behn & Kelemen 2006), which is as dense as the mantle or
denser at any depth (3.25–3.45 g/cm³) and seismically mantle; adding it as crust of 2950 kg/m³
would be wrong. **Plumes are not changed**: their crust is already underplated, and their
column limit (eclogite founders) stays.

Point 1 is a separate question: real foundering takes rock, not a component (a 0.2-felsic
granulite as eclogite is ~3380 kg/m³, denser than the mantle, and goes whole; a 0.47-felsic one
is ~3260 and stays). Changing it reverses a #270 decision; it is listed as a decision for
Sebastian, not done here.

## 2. Mechanism

Common to both sources: the melt is basalt (the mafic end member, felsic 0, no restite, no
heat-producing elements beyond the mafic heat the model already gives mafic crust). The
continental intrusive-to-extrusive ratio I/E ≈ 10 (Crisp 1984; White, Crisp & Spera 2006; the
`CONTINENTAL_ERUPTED` = 1/11 of `activity.rs`, moved to the new module and shared) splits it:
10/11 is underplated at the base (`Placement::Bottom`), 1/11 erupts on top (`Placement::Top`,
mafic: continental flood basalt that erosion takes first). Density `PLUME_CRUST_DENSITY`
(2950 kg/m³, the mafic end member). The thickness cap applies as for all additions
(`add_crust_with`).

### 2a. Rift melting

Uniform stretching (McKenzie 1978; McKenzie & Bickle 1988; White & McKenzie 1989): the
lithosphere's base rises from `L` to `L/β`, and the asthenosphere melts by decompression once it
rises above `z_s`. The melt of a column whose top rises to `L` is

    M(L) = h_r(T_p) · ((z_s − L) / z_s)²₊

(`M(0) = h_r`: a ridge; the square because both the melting column and its mean melt fraction
grow with `z_s − L`). This is the form the plumes already use (`volcanism::lid_factor`, White &
McKenzie 1989). Check against McKenzie & Bickle (1988) at T_p 1280 °C, L = 125 km (z_s ≈ 62 km,
h_r ≈ 7 km): no melt below β ≈ 2, ~2.5 km at β = 5. At T_p 1590 °C (z_s ≈ 126 km, h_r ≈ 26 km):
~1.3 km at β = 1.3, ~6 km at β = 2, i.e. volcanic rifted margins as on a hot Earth (White &
McKenzie 1989).

The model already tracks the lithosphere's thermal state where it stretches: every stretching
site turns the thermal fraction φ (1 for a ridge, 0 for cold lithosphere; `thermal_fraction`)
into `1 − (1 − φ)/β`. So the lithosphere's base is `L = L_c (1 − φ)` with `L_c` the continental
lid (`volcanism.continental_lid`, 130 km), and the melt of one stretching increment is

    ΔM = M(L_c (1 − φ_after)) − M(L_c (1 − φ_before))

per unit area of the stretched sample. Thermal healing of the lithosphere is included through φ
(it decays with age); old continents (φ ≈ 0, L = 130 km ≥ z_s at T_p ≤ 1600 °C) make no melt
until stretched. Hooks: the four places that apply McKenzie's β to continental lithosphere:
`stretch` in `boundaries.rs` (each donor and the new sample of a rift gap), the deformation
sheet's transport (`sheet.rs`, positive dilatation), and `creep_sections` in `breakup.rs`.

### 2b. Post-foundering (delamination) melting

What founders is replaced by asthenosphere rising from the lithosphere's base to the base of the
crust. Each parcel melts by the fraction that decompression from `z_s` to the Moho depth `z_m`
gives, consistent with 2a (`dM/dz` of `M`):

    F(z) = (2 h_r ρ_c / (z_s ρ_m)) · (z_s − z)/z_s        (mass fraction of the mantle)

and the melt mass is `(m_f / ρ_e) · ρ_m · (F(z_m) − F(z_src))`, with `m_f` the foundered mass,
`ρ_e` the eclogite density (the drip's volume is replaced), `z_src = max(z_m, min(z_s, L))` the
source depth (mantle that rose from the lithosphere's base; if that is shallower than `z_s` it
had already started to melt). `ρ_c` = 2900 (ridge crust), `ρ_m` = 3300. At T_p 1590 °C and a
Moho at 50 km: F ≈ 0.22, ~0.21 kg of basalt per kg foundered; at 1350 °C and 50 km: ~0.05. Only
the crustal root is replaced (the model does not remove mantle lithosphere with it), so this is
a lower bound. Hook: `eclogite::founder`, after the eclogite has left. Underplate that lies
below the transition founders again in later steps, as the issue proposes; the series is
geometric (ratio ~0.2) and its tonalite melt follows the existing rule for foundering eclogite.

### 2c. Heat

Basalt crystallising at the base releases its latent heat (4 × 10⁵ J/kg; Turcotte & Schubert)
and its sensible heat from the intrusion temperature (the mantle potential temperature) to the
Moho temperature (`c_p` 1000 J/(kg K)). It is applied to the lagged Moho temperature with the
existing projection `latent_moho_change` (release at the Moho, `from = None`). This is what lets
the underplate heat the lower crust and drive partial melting (the issue's "interplay"); the
erupted part takes its heat to the surface (none to the crust).

## 3. Code

- New module `src/tectonics/underplating.rs`: `UnderplatingParams` (prefix `underplating.`:
  `enabled`, and `rift` / `delamination` to switch each source for ablations, all default on),
  `melting_depth(T_p)`, `rift_melt(params, excess, φ_before, φ_after)`,
  `delamination_melt(...)`, the I/E split, the heat, and `Crust::underplate(...)` that adds the
  basalt (base + top) and returns the added mass. Unit tests of each.
- Hooks as listed; each records the added mass in a new ledger term
  `Term::Underplating` (the sheet subtracts it from its deformation change so that its own
  conservation check stays). Diagnostics in the ledger: rift and delamination melt separately.
- Log: one line, "underplating (#277): rift x Gt/yr, delamination y Gt/yr, heat z TW", and a
  merge-independent lower-crust composition: felsic and restite of the lowest 38.7% of the mass
  of continental columns (Rudnick & Gao's lower-crust share), because the bottom layer's
  composition depends on how the merges cut the stack (a thin underplated layer at the base
  would read 0 felsic).
- No new state in `Crust` (the melt is added where it forms), so no codec change.

## 4. Switch

`underplating.enabled=0`: no hook adds anything, no heat; the state is main's bit for bit.
Checked with the state hash of a short run (seed 0, 6 subdivisions, 20 Myr) against main, and
by the existing determinism tests. Default **on** in the PR.

## 5. Metrics

Per-seed means over 500–1000 Myr (log snapshots and cell dumps every 100 Myr), mean over seeds;
exact two-sided Mann–Whitney U and Wilcoxon signed-rank paired by seed; Holm over the metrics.
Tools: `notes/issue-285/tools/metrics285.py` (chains #278/#268/#267's), plus a small extension
for the lower-crust metrics from the dumps' `layer_parts`.

Primary:
- **lower crust (lowest 38.7% of the mass) of continental columns: felsic fraction and silica
  index** (restite at its mass-balance silica, as `analyse.py`'s bottom-layer index);
- bottom layer felsic / restite / silica index (continuity with #270/#285).

Secondary:
- underplate by source (Gt/yr), its share of the continental mafic loss by foundering;
- continental volume and area, bulk felsic fraction of continental crust (Earth ~0.63), crust
  thickness percentiles, > 50 / > 60 km shares, thickest column;
- eclogite foundering (all / continental), felsic melt, tonalite of foundering eclogite;
- **Moho temperature of continental crust, of crust > 50 km, bottom-layer middle temperature**
  (#298: does underplating change the hot lower crust?);
- land %, sea level, highest land, T, pCO₂, plates, ledger residual, runtime.

Expected size: rift melt at T_p ~1590 °C of the order of 1–3 Gt/yr (continental opening
~0.08 km²/yr by rift gaps alone, β 1.3–2, 1–6 km of melt), delamination melt ~1 Gt/yr (0.2 of
the ~6 Gt/yr foundering). That is comparable to the continental mafic loss (4.6 Gt/yr), so the
lower crust should become measurably more mafic, but not necessarily reach 0.2; whatever it
reaches is the result, not a target.

## 6. Runs

All 6 subdivisions, barren default, `--duration 1000 --snapshot-interval 100 --cell-dump`.

| run | what | seeds |
|---|---|---|
| `main` | main 8698799 (registered in `~/baselines/INDEX.tsv`) | 8 |
| `up` | this branch, default (underplating on) | 8 |
| if inconclusive on the primary metric | both arms to 16 seeds | +16 |
| only if the conclusion depends on which source acts | `underplating.delamination=0` (rift only) | +8 |

Local quick checks outside the count: the off-hash check (seed 0, 20 Myr) and a 100 Myr sanity
run of seed 0 with underplating on (rates, ledger). Planned 16 seed runs, at most 40, within the
task's cap of ~48–60.

## 7. Caveats known in advance

- Lithosphere stretching β is applied per step and per sample; McKenzie's instantaneous
  stretching gives the same melt for slow rifting only if the mantle melts as it rises
  (conductive cooling during slow stretching lowers it; Bown & White 1995): an upper bound for
  slow rifts.
- The delamination melt replaces only the crustal eclogite (lower bound), and assumes the
  replacing asthenosphere rises from the lithosphere's base.
- Underplate is uniform basalt; its own differentiation (gabbro over ultramafic cumulates) is
  not resolved.
- The mantle's heat balance does not lose the latent and sensible heat that the melt takes into
  the crust (as for ridge and arc magma now).
- Grid: ~110 km cells; a rift is a few cells wide, so the melt is spread over the cell mean.

## 8. Revision after the review (`review-plan.md`)

1. **Pumping of rift melt** (blocking): the sheet's stretching melts only where it rifts, at
   least `RIFT_FABRIC_MIN_RATE` (1e-15/s, the threshold the sheet already uses for the rift
   fabric); slow background creep balanced by the lid's healing does not. Rift gaps always melt
   (they are rifts by construction). Re-stretching a healed lid still melts the mantle that has
   become lithosphere again (depleted on Earth, fertile here): a caveat, and the diagnostic
   rates tell how much it matters.
2. **Breakup** (blocking): the underplate thickens rift donors, which may delay breakup. Checked
   in the sanity run and in the seed runs (breakups, plates, rifting); if breakups drop
   markedly, the breakup thickness test will be made on the crust without its new basalt.
   Physically, magma-rich rifts break up rather faster (dyking weakens them), so a strong delay
   would be an artefact.
3. **Hooks**: the creep hook (`breakup::creep_sections`) is dropped (it thins only the strength;
   no crust moves). The new rift-gap sample melts from the donors' mass-weighted thermal
   fraction *after* their own stretch to its own (so the donors' and the sample's increments add
   up without double counting).
4. **Heat**: the intrusion temperature is the magma's liquidus at the Moho, 1250 °C, not T_p;
   the Moho is capped at it; the post-addition thickness is used.
5. **Delamination geometry**: the replaced volume is the thickness the residue took in the
   column (its mass over the removal density), not the eclogite volume; described as an
   approximation (only the crustal root's space is filled), not a lower bound.
6. **Re-foundering**: the log gives the gross rates; the evaluation reports the net change of
   continental mafic mass and the foundering change. The hook acts on all crust (the physics
   does not depend on the crust type); continental and other rates are compared.
7. **Thickness cap**: the intrusive part goes first; the lavas on top only where they fit below
   the cap (else the cap would trim the lower crust).
8. **Statistics**: Holm only over the two primary metrics (lower-crust felsic fraction and
   silica index); Mann–Whitney is the main test, Wilcoxon paired as support; secondaries are
   reported descriptively with their p values.
9. **Side effects, a box model**: continental mass ~1.5 × 10¹⁰ Gt. 2–4 Gt/yr of underplate over
   1 Gyr is 13–27% of it, but much of the delamination melt re-founders, so net perhaps 5–15%.
   The lower 39% (~6 × 10⁹ Gt) at 0.47 felsic would fall to ~0.47/(1 + x) with x the added
   mafic share of it: 0.40 at x = 0.2, 0.34 at x = 0.4. So a shift of −0.05…−0.15 is expected,
   not 0.2. Bulk felsic of continental crust falls by a similar relative amount (×0.85–0.95).
   Reported: continental mass and area, bulk felsic, share of continental samples near the
   classification threshold.

Minor: the McKenzie & Bickle check is a recalibration to the model's own reference
(`z_s` and `h_r` from the model); rift onset depends on T_p within ~10 K, so T_p is reported
with the melt; the activity view keeps its fixed rift share (display only; noted); 0–500 Myr
means are reported from the same runs; the main baseline is run and registered; off adds
nothing (the hooks get `None`).

## 9. Change after the sanity run (seed 0, 100 Myr)

With the thermal fraction as the lithosphere's thickness, rifts made 12–14 Gt/yr of basalt in
the first 50 Myr: φ heals within ~10 Myr, so every further stretch of a rift melted the same,
re-cooled mantle again (the pumping of review finding 1, which the rate threshold did not stop).
The lithosphere's thinning is now taken from the crust's: in uniform stretching the mantle
lithosphere thins by the same β as the crust, `L = L_c h / h_c` (`h_c` = 35 km, the model's
normal continental crust, `weak_zones::REFERENCE_CONTINENTAL_THICKNESS`; `L_c` = 130 km), and one
increment melts `M(L_c h_after / h_c) − M(L_c h_before / h_c)`. The crust does not heal, so the
total melt of a rift is bounded by its total thinning (the mantle that melted and cooled back
does not melt again); underplate that thickens the crust lowers later increments (conservative,
no pumping). Thermal fraction and its healing still set subsidence and strength as before.
Sites: rift-gap donors (their thickness before and after giving), the new gap sample (the donors'
mean thickness after their stretch → its own), the sheet (`β h` → `h`, rifting rates only).

Sanity run after the change: underplating 13–15 Gt/yr over 0–50 Myr (the initial supercontinent
rifts over 1550 °C mantle: 1187–3265 gap-stretched cells by 25–100 Myr, β up to ~2.3), 4.6 and
3.2 Gt/yr at 75 and 100 Myr (rifts 2.7–4.2, foundered roots 0.2–0.6); the ledger closes; no
breakup in 100 Myr in either main or this run. The early burst is bounded by the thinning; it is
the hot-mantle regime (melting starts at ~115 km, under the 130 km lid), not a numerical
artefact, but it is large and is reported separately (0–500 Myr window).
