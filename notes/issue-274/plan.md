# #274: keels that form during the run — implementation plan

Physics and citations: [research.md](research.md). Independent review of this plan:
[review-plan.md](review-plan.md); what changed because of it is in §12. Written on main
`f457382` (after #300 and #301; #305, merged since, changed only docs and notes). Line numbers are of that commit: re-find by name if main moved.

Framing (Sebastian): an Earth-like planet, not Earth; physical plausibility, not Earth's
numbers. Grid effects at ~110 km cells are accepted and explained (#64; §10). Barren planet.
Lean towards Korenaga's mechanisms. Physics over tuning: every constant below is either
already in the code or a literature value, and no constant is to be fitted to the acceptance
metric.

## 1. Summary

- **State.** Every crust sample carries the residue of mantle melting in its lithosphere: the
  thickness (m) of dry residue mantle **below its Moho** and the melt mass taken from it
  (kg/m²), plus a diagnostic part "present at the start". All are column quantities like the
  crust thickness.
- **Formation.** A sample is born with the residue column of its ridge: the mantle down to the
  depth where the mantle of that time starts to melt (`z_s(T_p)`: 62 km today, 122 km at
  1575 °C), less the melt that became its crust (56 km of residue today, 100 km at 1575 °C),
  depleted by exactly that crust. Plume, rift and post-delamination melts add their residue.
- **Thickening.** The residue thickens and thins with the lithosphere: by the thin sheet's
  transport and by diffuse shortening (the "lateral compression" of the literature) and by
  rift stretching. Whole samples that change plate keep it. It is lost with subducted samples.
- **Keel.** Continental lithosphere whose dry layer (crust + residue) reaches deeper than a
  normal plate (110 km) can cool to that depth, up to 250 km: that replaces the prescribed
  `Crust::craton` tracer of #256. A hot mantle's residue doubled by shortening is a keel;
  today's is not. Keels are Archean because of the mantle temperature, not because of a rule.
- **Couplings**, each behind its own switch: (a) strength, in the breakup proxy and in the
  sheet; (b) the mantle heat flow into the crust and out of the mantle, ∝ 1/lid thickness;
  (c) the lid that plume, rift and delamination melting see; (d) optional: isostasy; (e)
  bracket: underthrusting in collisions.
- **Off = main bit for bit**; with the tracer on and no coupling the dynamics are also main's
  (same state hash), which gives a census of keels before anything depends on them.
- **The #230 remainder is not a keel problem** (§9.2, a diagnostic on main's baseline): old,
  quiet interiors already hold only 0.6 % of the continental deformation. What deforms is
  recently reworked belts. Keels are planned for their own physics; the deforming share is
  measured, not promised to fall (D6).
- **Size:** ~1000–1500 lines of Rust with tests, one codec version, 40 seed runs (up to 56).

## 2. Code map (main f457382)

### 2.1 The #256 keel tracer and its readers

| what | where |
|---|---|
| `Crust::craton` (0–1, "mass fraction of the lithosphere on a keel") | `src/tectonics/crust.rs:237-245` |
| set at the start from the generator's craton term | `Simulation::new`, `mod.rs:1111`, `:1178-1179`; `generation::continents`, `generation.rs:239` |
| initial deficit of the same term | `weak_zones::initial_thermotectonic_deficit`, `weak_zones.rs:107` |
| mixed by crust mass, reset to 0 when the mixture is not continental | `Crust::mix_orogeny`, `crust.rs:761`; callers `topology.rs:52 add_crystalline`, `boundaries.rs:1885 stretch_rift_marking`, `boundaries.rs:2070 heal_gap`, `sheet.rs:446-578 Mixture` |
| **reader 1**: steady lithosphere thickness `110 + 140·craton` km → elastic thickness → breakup strength | `weak_zones::continental_lithosphere_thickness`, `continental_strength`, `StrengthTerms::of` (`weak_zones.rs:204`, `:300-317`) |
| **reader 2**: plume melt gate | `weak_zones::unheated_lithosphere_thickness`, `melt_strength` |
| **reader 3**: split-boundary log | `events.rs:1054` |
| readers 4–5: cell dump, test helper | `main.rs:2782`; `matching.rs:610` (`assert_same_state`) |
| **not read** by the sheet | `Simulation::sheet_strength`, `sheet.rs:662` (constant `continental_strength` 0.5, `(1 − 0.75·orogenic)`, `(35 km/h)²`) |
| not read by isostasy, heat flow, foundering, volcanism, subduction | — |

Known defects of the tracer (`notes/issue-214/results.md`): nothing forms it, and it is diluted
by crust added on top (its median falls 0.46 → 0.17 in 1000 Myr), because it is a mass fraction
of the *crust*.

### 2.2 The model's mantle melting (used as is)

| what | where |
|---|---|
| ridge crust `h_r(T_p)`, density, the `excess_melt` tracer | `crust.rs:48-100`, `new_ridge_crust` `crust.rs:1262` |
| melting depth `z_s(T_p)` | `underplating::melting_depth`, `underplating.rs:93` |
| melt column and melt fraction with depth, rift and delamination melt | `underplating::Melting`, `underplating.rs:101-228`; `Simulation::melting`, `:233` |
| dry-layer depth for the plates' bending (same law) | `lithosphere::LidShape::of`, `lithosphere.rs:455` |
| depletion buoyancy of the slab from `excess_melt` | `lithosphere::depletion_buoyancy`, `lithosphere.rs:949`; `DEPLETION_BUOYANCY` = 0.04 |
| mantle temperature of the step | `Simulation::mantle_temperature`, `mantle_excess`, `thermal.rs:495`, `:510` |
| plume melting under a lid | `volcanism::lid_thickness`, `lid_factor`, `volcanism.rs:148-164` (`continental_lid` 130 km fixed) |

### 2.3 Where samples are made, moved, mixed and removed

Production `Crust { … }` literals (there is no `Default`; the compiler finds every literal):
`crust.rs:1276` (`new_ridge_crust`; callers `boundaries.rs:968`, `:1047`, `:1101`,
`mod.rs:1185`, `:1231`), `mod.rs:1179` (initial continents), `boundaries.rs:2027`
(`stretch_rift_marking`), `boundaries.rs:2161` (`heal_gap`), `sheet.rs:554` (`Mixture::crust`).
About 50 test literals (crust, boundaries, events, polarity, dynamics, deformation, weak_zones,
topology, volcanism, breakup, mod).

| operation | function | what moves |
|---|---|---|
| sheet transport | `Simulation::transport_crust`, `sheet.rs:1818`; `Mixture::add/crust`, `:446-578` | a `share` of the donor's column per face and cycle |
| moving fronts | `move_fronts`, `sheet.rs:1994`; **`scaled()`, `sheet.rs:582`** (copies with `..*crust`) | a column split into two parts |
| rift stretching into a gap | `stretch_rift_marking`, `boundaries.rs:1885` | each donor gives `share` of its thickness |
| healing a gap | `heal_gap`, `boundaries.rs:2070` | each of k neighbours gives 1/(k+1) |
| plate merge (suture, terrane, capture) | `merge_plates_inner`, `topology.rs:387`: whole sample to a free vertex (`:420`), else `spread_crust` → `add_crystalline` (`:52`) | whole sample, or its crust mixed into other samples ("the receiver keeps its lithosphere") |
| plate split | `split_plate_inner`, `topology.rs:277` | whole samples |
| subduction, collision, diffuse shortening | `resolve_ownership`, `boundaries.rs:395`: the lower sample is consumed whole (`:498`); its crust becomes a `CrustAddition` (`:2185`; kinds Collision `:679`, Shortening `:571`, Arc, Accretion) applied by `apply_additions_inner`, `:1269` | crust only; the lithosphere goes down |
| crust-only changes | `Crust::add_crust_with` (`crust.rs:853`: arcs, stacking, crustal flow, metamorphism, underplating, volcanism), `thin_from_top/below`, `erode_overriding_samples` (`boundaries.rs:35`), `founder` (`eclogite.rs:764`) | no lithosphere |
| other sinks | `remove_dead_plates` (`topology.rs:471`), hidden samples replaced by new sea floor (`boundaries.rs:1096`) | whole samples |
| derived views (not stored) | `Crust::reference_equivalent` (`crust.rs:635`), `Crust::basement` (`crust.rs:1151`) | copies |

Samples are never remeshed: matching only changes which sample a cell shows.

### 2.4 Readers the couplings change

| coupling | where |
|---|---|
| breakup strength | `weak_zones.rs` (§2.1 readers 1–2) |
| sheet strength | `Simulation::sheet_strength`, `sheet.rs:662` |
| heat flow into the crust | `eclogite::moho_temperature`, `eclogite.rs:358` (`continental_basal_heat_flow` 30 mW/m² × `(T_p − T_s)/(T_ref − T_s)`); params of the step from `Simulation::eclogite_heat_params`, `:847` |
| heat flow out of the mantle | `Simulation::cell_heat_flow`, `thermal.rs:664` (`continental` at `:677`) |
| melting under a lid | `volcanism::lid_thickness`; `Melting::lid`, `lithosphere_base`, `rift_melt` (`underplating.rs`); `eclogite.rs:818` |
| isostasy (optional) | `Crust::dry_elevation`, `crust.rs:553` (`thermal_weight` is 0 for continents) |

### 2.5 Parameters, output, books

- `--set`: `TectonicParams::set`, `mod.rs:524` dispatches prefixes (`sheet.`, `lithosphere.`,
  `eclogite.` …) at `:525-549`; pattern to copy: `LithosphereParams` (`lithosphere.rs:138`,
  `set` at `:299`). The viewer's parameter panel takes the same lines.
- State hash: `Planet::state_hash`, `planet.rs:1092`; `craton`, `orogenic`, `rifted` are not in
  it.
- History codec: `viewer/history/codec.rs`: `CHANNELS` (`:56`), `attributes` (`:192`),
  `Planes::cell_infos` (`:408`), `VERSION = 24` (`:500`), byte counts in the module docs (and
  `history/mod.rs:5`), tests `cell()`, `assert_close`, `frame_sizes`; `CellInfo`
  (`viewer/cell_info.rs:18`, producer `:570`; explicit literals at `cell_info.rs:1431`, `:1560`,
  `:1702`, `history/mod.rs:539`, `modes/crust_age.rs:436`, `:534`, `codec.rs:472`, `:746`).
  `craton` is not stored; the continental strength term (channel 7) is.
- Cell dump: `write_cell_dump`, `main.rs:2635` (header `:2672`, format `:2697`, values
  `:2702-2795`). Snapshot log: `snapshot()`, `main.rs:1071`; the deformation line `:1685`.
- Deformation statistics: `SheetStatistics`, `sheet.rs:394`; `update_sheet_statistics`, `:1781`.
- Books: `ledger.rs`: `MassLedger`/`Term` for crust mass; inventory-plus-flows books without a
  `Term` (`MarbleFlows`, `AlteredCarbonFlows`, `:246-346`; `Simulation::marble_flows`,
  `mod.rs:1910`) are the model for the keel's books. Closure tests: `crust_mass_ledger_closes`
  (`mod.rs:3887`), `marble_closes_the_carbon_books` (`planet.rs:2805`),
  `transport_conserves_mass…` (`sheet.rs:2413`), `moving_fronts_conserve_mass` (`sheet.rs:2566`).

### 2.6 What the diagnostic on main says

`notes/issue-274/potential.py` on the 8-seed main baseline: old, quiet interiors already hold
only 0.6 % of the continental deformation; see §9.2 for the numbers and what they mean for the
issue's acceptance check.

## 3. Design

### 3.1 State

```rust
/// The residue of mantle melting in the sample's lithospheric mantle (#274).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keel {
    /// Thickness (m) of dry residue mantle below the sample's Moho.
    pub thickness: f64,
    /// Melt mass (kg/m²) extracted from it: ρ_m ∫ F dz.
    pub melt: f64,
    /// The part of `thickness` (m) that was there at the start of the run. A diagnostic:
    /// moved and lost by the same rules, read by nothing but the log and the dump.
    pub initial: f64,
}
```

**`thickness` is mantle below the Moho, not a depth** (review B1). The dry layer's base lies at
`crust.thickness + keel.thickness`. Only this reading makes "crust-only operations leave the
residue alone" (§3.3) correct: arc crust, stacked crust, underplate, erosion and foundering
change the crust above the residue, and the base depth follows by itself.

`Crust::keel: Keel`, with `Keel::NONE`, `Add`, `AddAssign`, `Mul<f64>` (as `CrustCarbon` has).
Both numbers are per unit area of the sample, like `Crust::thickness`: a share `s` of a column
carries `keel * s`; two columns stacked on one area add.

Two numbers, because the two effects need different ones: the lid's thickness follows the *dry*
thickness (a few per cent of melting dry the residue), the buoyancy follows the *melt mass*. Their
ratio gives the mean melt fraction of the original column, `melt / (melt + ρ_m · thickness)`,
0.10 for today's mantle and 0.19 at 1575 °C: it changes as the mantle cools, so one number
cannot stand for both. Without the
optional isostasy only the log and the view read `melt`; it is kept because it is the conserved
quantity (melt out = residue in) and makes the books exact.

`Crust::craton` stays in the struct for the off state and is not read when the keel is on. It
can be removed with the switch once the keel is the default (a later cleanup, not this PR).

### 3.2 Formation (sources)

With the step's mantle temperature `T_p`: `z_s = underplating::melting_depth(T_p)`,
`h_r ρ_r = normal_ridge_thickness(ΔT) · ridge_crust_density(ΔT)`,
`F̄(T_p) = h_r ρ_r / (z_s ρ_m)` (`MANTLE_DENSITY`): the melt as a share of the original column.

| source | residue added | reason |
|---|---|---|
| new ridge crust (every `new_ridge_crust` caller, the initial ocean included) | `melt = m = crust.thickness · crust.density`, `thickness = R_ridge = z_s − m/ρ_m` (≥ 0) | the melting column of the model less the melt that left it; exact mass balance. Slow ridges make less crust (the top of the column does not melt), so their residue is slightly thicker and less depleted. 55.6 km at 1350 °C, 94.8 at 1550, 99.6 at 1575, 102.5 at 1590 |
| plume crust (LIPs, tails: `volcanism.rs` `add`, `:319/:372`) and rift melt (`Melting::rift`) of mass `m` actually added | `melt += m`, `thickness += m (1 − F̄) / (ρ_m F̄)` | decompression melt of asthenosphere that then becomes lithosphere. The mass rule (residue at the ridge column's mean depletion) gives less thickness than the geometry of the melting zone would (`x²` against `x` of the column that melts) and ignores that plumes start to melt deeper (`volcanism.melting_depth`, 180 km): a deliberate lower bound, since plume residue is not the main source of keels (research §2) |
| delamination melt (`Melting::delamination_melt` at `eclogite.rs:818`) of mass `m` added | `melt += m`, `thickness += min(m (1 − F̄)/(ρ_m F̄), foundered / ρ_root)` | the mantle that replaces a foundered root is at most the root's volume |
| arc crust, accretionary wedges, metasediment, felsic and mafic crustal melts | none | arc melt is flux melting of the wedge, whose residue leaves with the corner flow; the others are not mantle melts |
| initial continents (crust `h_c`, craton term `c₀`) | `thickness = R_ridge(T_p0) + (250 km − h_c − R_ridge(T_p0)) · c₀` (≥ `R_ridge`), `melt = ρ_m · thickness · F̄/(1 − F̄)` at `T_p0`, `initial = thickness` | no lithosphere at the start has less residue than a new plate; the nuclei of #256 keep full keels (dry base at 250 km). **The start changes** (§10 R4): with 35 km crust the effective keel is `0.14 + 0.86·c₀` instead of `c₀` |

`new_ridge_crust` (`crust.rs:1262`) has no access to the switch: it leaves `Keel::NONE`, and its
five production callers set the residue through one `Simulation` helper when the keel is on.
The initial ocean's residue also counts as `initial`.

Melt that does not fit under the crust's thickness cap is not added to the crust; its residue is
not added either (use the mass actually added).

### 3.3 Transport and loss (conservation rules)

One rule: **the residue belongs to the lithosphere, not to the crust.** It moves where the
model moves lithosphere and stays where the model moves only crust.

| operation (§2.3) | residue |
|---|---|
| whole sample moves or changes plate (split, merge to a free vertex, terrane, capture) | unchanged |
| sheet transport (`Mixture`) | summed by `share`: `keel += crust.keel * share` in `Mixture::add`, written back unnormalised in `Mixture::crust` |
| `scaled()` in `move_fronts` | `keel * share` (else it is doubled) |
| `stretch_rift_marking`, `heal_gap` | each donor loses `keel * share`; the new sample gets the sum |
| `add_crystalline` (merge without a free vertex) | default: the absorbed sample's residue is **lost** (the receiver keeps its lithosphere, as it keeps its `birth`); with `keel.underthrust`: added to the receivers by the share of the crust thickness each gets |
| diffuse shortening (`CrustAddition` kind Shortening, `boundaries.rs:519-586`) | **always carried**: the code's own comment says the lower plate does not subduct there and nothing goes into the mantle. The addition carries the consumed sample's residue; each receiver gets the share of the crust it gets. This is pure-shear thickening, the plan's main formation path |
| collision (`CrustAddition` kind Collision, `boundaries.rs:597-705`, terranes consumed at a trench included) | default: **lost** with the consumed lower sample (its mantle lithosphere subducts; the crust is scraped off); with `keel.underthrust`: carried like shortening |
| additions that find no receiver or do not fit (`additions_unplaced_events`, `boundaries.rs:1375`; band and spill leftovers; `Term::AdditionsLost`) | lost, booked |
| subduction, `remove_dead_plates`, replaced hidden samples | lost |
| crust-only operations (`add_crust_with`, erosion, subduction erosion, foundering, crustal flow, cap thinning from below) | unchanged |
| `mix_orogeny` on a mixture that is not continental | **unchanged** (it resets the intensive tracers only; oceanic samples carry residue too) |
| cap | once per step, where `crust.thickness + keel.thickness > CRATONIC_LITHOSPHERE_THICKNESS` (250 km, `weak_zones.rs`): all three numbers scaled so that the base is at the cap, the rest booked as eroded. Mantle tractions and convective erosion limit roots to ~225–300 km (research §4); the model resolves neither, so the observed limit is the bound. It is not a tuning knob: the strength already saturates at this thickness |

No other sink: slow convective erosion (> Gyr) and rehydration are left out (research §7).

**Books** (`KeelFlows`, inventory plus flows, like `MarbleFlows`; thickness and melt): initial +
ridges + plumes + rifts + delamination − subducted − collision consumed + collision received
(underthrust) − shortening consumed + shortening received − merges − additions lost − replaced
or removed samples − capped = inventory (`plates_keel`: the sum over all samples of all plates,
hidden ones included). Transfers are booked on both sides so that a dropped or doubled share
shows. The inventory and the residual are logged for all samples and for continental-origin
samples separately (oceanic residue, ~100 km on ~70 % of the samples, would hide a continental
error); a test asserts closure to 10⁻⁹ of the inventory.

### 3.4 The keel and the lid's thickness

For continental-origin lithosphere (`Crust::is_continental_origin`), with the existing
constants `PLATE_THICKNESS` (110 km), `CRATONIC_LITHOSPHERE_THICKNESS` (250 km),
`HOT_LITHOSPHERE_THICKNESS` (60 km):

```
L_ss = clamp(crust.thickness + keel.thickness, 110 km, 250 km)   steady thickness
c    = (L_ss − 110 km) / 140 km                     the "effective craton", 0–1
L    = L_ss − (L_ss − 60 km) · orogenic             current thickness (existing formula)
```

`L_ss = max(plate, dry layer)` is the form the code already uses for the bending lid
(`LidShape::bending`; Korenaga 2003): damp fertile mantle is held at the plate thickness by
small-scale convection, dry residue is not. No thermal sublayer below the residue is added (it
would be a new constant; the choice is conservative, keels come out ≤ 30–50 km thinner).

`Crust::effective_craton(&self, keel_on: bool) -> f64` returns `c` when the keel is on and
`craton` when it is off. `continental_strength` and `continental_lithosphere_thickness` keep
their formulas and take that value. **The readers are free functions without the switch**
(review M4): `lithosphere_strength` → `StrengthTerms::of` (`weak_zones.rs:181`, `:202`; called
from `breakup.rs:338`, `deformation.rs:52` and `Simulation::lithosphere_strength`),
`melt_strength` → `unheated_lithosphere_thickness` (`:299`, `:370`) and `events.rs:1054`. Give
each a `keel: bool` argument next to `lid` (from `self.params.keel`, off in the tests that
exist). Do not fold the flag into `Lid`: `Lid::new` returns the constant `Lid::REFERENCE` at the
reference mantle and `lid_strength` compares with it, so a flag there would be dropped or would
change that comparison.

Becoming a keel takes time through the existing deficit: shortening that thickens the residue
also marks `orogenic`, which heals with 200 Myr.

What comes out without tuning, at 1575 °C (1590 °C, main's T_p in #298's baseline, gives
+3 km): sea floor (25 km crust + 100 km residue) has its dry base at 125 km, `c = 0.10`
(unused: oceanic strength does not read it); an arc or young continent of 35–40 km crust
`c = 0.18–0.21`; the same lithosphere shortened ×1.5 and its crust back at 38 km, `c = 0.55`;
×2, `c = 0.91`. Today's residue (56 km) under 38 km of crust is below the plate thickness; ×2
gives `c = 0.28`. Thick crust counts: the dry base under 70 km of crust on unshortened residue
is at 170 km, `c = 0.43` (it is that deep; §10 R1 watches what it does to the sheet).

### 3.5 Coupling (a): strength — `keel.strength`

- **Breakup proxy, collision bands, splits** (`weak_zones::lithosphere_strength`): through
  `effective_craton`, nothing else changes. Fertile lithosphere heals to 0.63, a full keel to 1.
- **Plume melt gate** (`melt_strength`): through `effective_craton` (keels divert plume melt).
- **The sheet** (`Simulation::sheet_strength`): for continental-origin samples the strength is
  multiplied by the keel's gain
  `g = continental_strength(orogenic, c, 35 km) / continental_strength(orogenic, 0, 35 km)`
  (the ratio of the elastic thickness with and without the keel at the same deficit and
  normal crust; `weak_zones::continental_strength` as it is), and the result is capped at 1.
  Everything else in the recipe stays: the linear deficit term, the rift fabric, the constant
  0.5 and `(35 km/h)²` for thick crust.
  - `g = 1` exactly for `c = 0`: lithosphere whose dry base is no deeper than the plate
    deforms as on main. In the hot mantle no continental lithosphere is quite there: healed
    `c = 0.2` has `g = 1.26`, strength 0.63.
  - `g = 1` at `orogenic = 1` for any keel (both lids are 60 km): a **fresh collision belt**
    (full mark, repeated while the collision lasts) is as weak on a keel as off it.
  - **Partly reworked keel lithosphere stiffens** (review M5): the gain peaks at 2.0 near
    deficit 0.5, and a full keel is rigid for every deficit below 0.81 (main: 0.58). The sheet
    marks its own shortening in proportion to the strain, so a belt shortened diffusely on a
    full keel locks after a strain of ~0.2 unless it keeps being marked. That keels resist
    reactivation is physical (Lenardic et al. 2000, 2003: strain goes to the belts around
    them), but it is a consequence to measure (§9.5 criterion 2), not a guarantee that belts
    stay weak.
  - Healed, `c ≥ 0.45`: `g = 1.59` (the elastic thickness saturates at old ocean's), strength
    0.79 (main: 0.5; old ocean: 1).
  - Values for a full keel: deficit 1 / 0.86 / 0.7 / 0.5 / 0.3 / 0 → g = 1 / 1.32 / 1.75 /
    2.0 / 1.9 / 1.59, strength 0.125 / 0.23 / 0.42 / 0.63 / 0.75 / 0.79. A sample is rigid
    from 0.2817 (`(rigid_viscosity/strong_viscosity)^(1/6)`): a marked belt on a full keel is
    rigid again after ~42 Myr of healing instead of ~109 Myr (a half keel, 180 km: ~60 Myr; healed, a half keel is already at the full 0.79).
  - Thick crust on a healed keel is rigid up to 58.8 km (main: 46.6 km; #214's rejected
    "unified sheet": 65.9 km); at deficit 0.5, up to 52 km (main: 37 km). This is the plateau
    risk (§10 R1).

The sheet's viscosities stay calibrated: nothing is refitted.

### 3.6 Coupling (b): heat flow — `keel.heat_flow`

The mantle's heat flow through a conductive lid is ∝ 1/thickness. The existing
`continental_basal_heat_flow` (30 mW/m², scaled with `T_p − T_s`) is that of ~110 km
lithosphere (`k ΔT / (L − h_c)` = 3 × 730 / 75 km = 29 mW/m²); a 250 km lid gives 12–13,
what shields measure (12–18 mW/m², research §1). So, for continental-origin samples,

```
q_b = q_ref · scale · 110 km / max(110 km, L)       L from §3.4
```

in both places that use it: the steady term of `eclogite::moho_temperature` and `continental`
in `Simulation::cell_heat_flow`. `110 km / L` (0.44 at 250 km: 13 mW/m², 15 with the hot
mantle's scale) stands for the full conductive expression `k (T_b − T_moho)/(L − h_c)`: the
geometric factor alone is 75/215 = 0.35, and the Moho under a keel is ~150 K cooler, which
raises the temperature drop across the mantle lid by ~1.2; the product is 0.42. The simple
ratio avoids a circular dependence on the Moho temperature it is used to compute. (The
volcanism and the underplating use 130 km for fertile continental lithosphere,
`continental_lid`; the strength uses 110 km. The plan keeps both as they are.) Lithosphere thinner than 110 km (belts) keeps today's value, so
samples without a keel are unchanged. Consequences, all through existing physics: a cooler Moho
under keels (~−300 K for 40 km crust at 1575 °C), so less basal melting and slower eclogite
reaction and foundering there; and less heat out of the mantle under keeled continents
(continental insulation; continents carry ~4 of ~46 TW, so T_p moves by a few K at most).

Implementation note: `moho_temperature` is a free function over `EclogiteParams` and `Crust`;
pass the switch like `layer_heat` (a field set per step in `eclogite_heat_params`).

This coupling touches #298 (hot lower crust, in work): see §10 R3 and §11 D4.

### 3.7 Coupling (c): melting under the lid — `keel.melting`

Where the code uses a fixed continental lid, use the sample's own when it is thicker:
`lid = max(volcanism.continental_lid, L)` for continental-origin samples, in
`volcanism::lid_thickness` (plumes melt less under keels: nothing where `L ≥ melting_depth`,
180 km), `Melting::rift_melt` (the base `lid · h/35 km`) and `Melting::lithosphere_base` /
`delamination_melt` at `eclogite.rs:818` (asthenosphere rising under a keel starts below the
melting depth, so it does not melt). `max` keeps samples without a keel unchanged. `Melting::lid`
is one number per step today; it becomes a per-sample argument of those three methods.

### 3.8 Coupling (d), optional: isostasy — `keel.isostasy` (default off; §11 D2)

Today the isostasy gives continental lithospheric mantle no weight (isopycnic everywhere). The
consistent version adds both terms to `Crust::dry_elevation`:

```
Δe = [ β · (keel.melt − M_ref) − ρ_m α (T_b − T_s)/2 · (L − 110 km) · (1 − thermal_weight) ] / ρ_m
```

with `β = DEPLETION_BUOYANCY` (0.04), `M_ref = OCEANIC_THICKNESS · OCEANIC_DENSITY` (today's
ridge column: the reference of `excess_melt` and of the isostasy's calibration), `α` =
`MANTLE_EXPANSIVITY` (3·10⁻⁵), `T_b` = `LITHOSPHERE_BASE_TEMPERATURE` (1330 °C), and the
depletion term for every sample (hot-mantle sea floor too: +0.65 km dry at 1575 °C). Expected:
keeled interiors −1.1 km dry within ±1 km (the range of β), sea floor +0.65 km, both towards
more flooding (main: ~53 %, accepted on #299). It changes the sea level and needs the sea-level
budget's books (`sea-level budget` log line: a new term or the "tectonics" one). Because the
sign is uncertain within β and the effect is on flooding, not on keels, it is specified here but
**not part of the default arm**; it runs only if Sebastian wants it.

### 3.9 Coupling (e), bracket: underthrusting — `keel.underthrust` (default off; §11 D3)

In a collision the lower plate's mantle lithosphere either subducts (the default: the model
consumes the lower sample and scrapes its crust onto the upper plate) or is thrust under the
upper plate (India under Tibet; the imbrication models). The grid cannot tell (research §7).
The switch moves all of the consumed sample's residue with its crust (§3.3), for collisions and
for merges without a free vertex. It is the one real ambiguity of the transport rules, so it is
a yes/no bracket and not a fraction to tune. The issue names collisional stacking as the
thickening mechanism, so the bracket is **measured in the census** (arm PU, §9.3): nothing
reads the residue in the passive state, so both rules can be traced on identical dynamics. If
the default's census fails the gate and the underthrust census passes it, underthrusting
becomes the candidate default and goes to Sebastian with both tables (D3).

### 3.10 Not changed, and why

- **Slab buoyancy and the subduct-or-resist decision** (`lithosphere.rs`): they already count
  the residue's buoyancy through `excess_melt` (`depletion_buoyancy`), which equals
  `β (keel.melt − reference)` for a new ridge column. Continental crust resists by its crust.
  Unifying the two tracers is a later cleanup; doing it here would change oceanic dynamics.
- **Foundering**: coupled only through the Moho temperature of (b). No rule removes a keel
  when the crust's root founders: the model has no delamination of mantle lithosphere.
- **`lithosphere.lid_continents`** (off: continents keep today's thermal strength in a hot
  mantle, "standing in for depleted keels"): left off. With explicit keels it could be turned
  on for lithosphere without one (§11 D5).
- **The oceanic lid** (strength, bending, drag): already follows the dry layer.

### 3.11 Switches

`KeelParams` in `src/tectonics/keel.rs`, prefix `keel.` (dispatch in `TectonicParams::set`):

| switch | default in the PR | off means |
|---|---|---|
| `keel.enabled` | on, if the evaluation passes | no residue is carried, `craton` is read: main bit for bit |
| `keel.strength` | on | strengths read `craton` (breakup) and no gain (sheet) |
| `keel.sheet` | on | with `strength`: the keel acts in the breakup proxy only, the sheet has no gain (R1's fallback, and the ablation that separates the two) |
| `keel.heat_flow` | on | fixed basal heat flow |
| `keel.melting` | on | fixed continental lid |
| `keel.isostasy` | off | no weight |
| `keel.underthrust` | off (see §3.9) | collisions and merges lose the lower residue |

`keel.enabled=1` with the four couplings off is the **passive** state: the residue is carried
and logged, nothing reads it, and the state hash equals main's (the residue is not hashed, like
`craton`, `orogenic` and `rifted`). The couplings need `enabled`.

## 4. Codec, versions, output

- **History codec:** one new per-cell channel, the depth of the dry base
  (`crust.thickness + keel.thickness`) in km (0–250, one byte,
  an `Unsigned` code with a 1 km step as the neighbouring integer channels); `VERSION` 24 → 25
  with a line in its history; byte counts in the two module docs; `CellInfo::keel: f32`; the
  codec tests (`cell()`, `assert_close`, `frame_sizes`). The mean melt fraction is not stored
  (derivable only with `melt`; the cell dump has it). Old recordings: as for every version bump.
- **View:** one row in the cell panel ("Dry lithosphere to 183 km") next to the strength
  terms, and the strength mode's legend text ("cratonic keel" now means the carried one). No
  new mode. UI rules (Sebastian, 2026-11-21): the row is text in the existing shared egui
  panel, so desktop, web and touch need nothing extra.
- **Cell dump:** columns appended at the end: `keel` (m), `keel_melt` (kg/m²), `keel_initial`
  (m), `eff_craton` (`effective_craton`) and `sheet_strength` (`Simulation::sheet_strength`).
  The `craton` column stays the raw #256 tracer, so P's and C's dumps stay comparable with
  main's, and the evaluation scripts read the strengths instead of re-implementing them.
- **Snapshot log**, one line: share of the continental crust with `L_ss` ≥ 150 / 200 km and with
  current `L` ≥ 150 km, each also for residue formed during the run (`thickness − initial` alone
  would reach it); mean melt fraction of continental keels; mean residue thickness of oceanic samples;
  the books (formed by source, lost by sink, capped) per Gyr and their residual.
- **State hash:** unchanged (see §3.11). **Web:** no entry-point change; the wasm check runs in
  CI. **Determinism:** only `math::` functions; no new hash-map iteration.

## 5. Tests

Unit tests (names are suggestions):

1. `keel_of_a_ridge_is_its_melting_column`: thickness `z_s − m/ρ_m` (55.6 / 99.6 km at 1350 /
   1575 °C within 0.5 km), melt = crust mass, also at a slow ridge; melt fraction of the
   original column 0.10 / 0.19 within 0.01.
2. `keel_ops_scale_and_add`: `Keel` arithmetic, `initial` included; `scaled()` halves it.
3. `sheet_transport_conserves_the_keel` (beside `transport_conserves_mass…`): the summed keel
   is unchanged to 10⁻¹², and converging crust thickens its keel by the same factor as its
   crust.
4. `moving_fronts_conserve_the_keel`.
5. `stretching_thins_the_keel` (`stretch_rift_marking`, `heal_gap`): donors + new sample = before.
6. `a_mixture_that_turns_oceanic_keeps_its_keel` (`mix_orogeny`).
7. `collisions_lose_or_underthrust_the_keel`: default, the receivers' keels are unchanged and
   the books record the loss; with `underthrust`, receivers gain exactly what was consumed
   minus what the cap lost. `diffuse_shortening_always_carries_the_keel`: in both modes.
8. `merges_keep_whole_samples_keels` and the `add_crystalline` path in both modes.
9. `keel_books_close`: 40 steps of a seeded simulation (as `crust_mass_ledger_closes`), residual
   < 10⁻⁹ of the inventory, both numbers; and once with `underthrust`.
10. `the_cap_erodes_the_excess`.
11. `effective_craton_follows_the_dry_base`: crust + residue 110 km → 0, 180 → 0.5, ≥ 250 → 1;
    thicker crust on the same residue raises it; equals `craton` with the keel off.
12. `the_gain_is_one_without_a_keel_and_on_fresh_belts`, `…_is_monotonic_in_the_keel`; the table
    of §3.5 within 0.02; `sheet_strength` ≤ 1.
13. `keels_lower_the_basal_heat_flow`: factor 1 at ≤ 110 km, 0.44 at 250 km; the Moho of 40 km
    crust is cooler on a keel; the mantle's continental heat loss falls.
14. `plumes_and_rifts_do_not_melt_under_a_keel`; unchanged without one.
15. `keel_off_is_main`: with `keel.enabled=0` no sample carries residue after 20 steps and a
    fixed-seed state equals the one recorded before the change (the existing regression tests
    cover this; add the residue assertion).
16. `passive_keel_does_not_change_the_state`: 20 steps, `enabled=1` and couplings off against
    `enabled=0`: `assert_same_state` minus the keel (and the state hash).
17. `matching.rs assert_same_state` gets the two numbers.
18. Codec round trip of the new channel; the `--set keel.*` parser; the parameter panel tests.
19. With `isostasy`: a keeled column's elevation changes by the two terms; zero for a 110 km
    lid with today's residue.

CI-clean with `CARGO_BUILD_WARNINGS=deny`: fmt, clippy, tests, doc, wasm check.

## 6. Steps (each checkable on its own)

Work in `~/worktrees/issue-274` on `agent/issue-274` (the notes are already there). Builds and
tests through `cores run N --name "issue-274: …" -- …` (N ≤ 3–4, `-j $CORES`),
`export TMPDIR=~/tasks/issue-274/tmp`.

1. **State and switch.** `keel.rs` (`Keel`, `KeelParams`, the melting helpers of §3.2), the
   field in `Crust` and in every literal (tests: `Keel::NONE`), `keel.` in `--set`. Check: all
   tests pass; seed 0, 30 Myr, default args: state hash equals main's (run both; ~1 min each
   with `cores run 1`).
2. **Sources.** Ridges, initial state, plumes, rift and delamination melt; behind `enabled`.
   Check: tests 1; off hash equal.
3. **Transport and loss, books.** Every row of §3.3, `KeelFlows`, the log line, the dump
   columns. Check: tests 2–10, 15–17; **passive hash equals main** (seed 0, 30 Myr), with and
   without `keel.underthrust`; books residual in the log ~10⁻¹².
4. **Passive census runs** (arms P and PU, §9.3). Check: every snapshot's state hash of P and
   PU equals the main baseline's of the same seed (a free 8 × 1000 Myr test of "passive =
   main" through collisions, merges, plumes and rifts), then the census tables of §9.4. *Stop
   and report on the issue if the gate of §9.5 is not met* before coupling anything.
5. **Strength** (§3.4–3.5). Check: tests 11–12; `keel.strength=0` hash equals passive.
6. **Heat flow and melting** (§3.6–3.7). Check: tests 13–14; each switch off restores the
   previous step's hash.
7. **Codec and view** (§4). Check: codec tests; a `vscreen` look at the cell panel is optional
   (text only).
8. **Screening and confirmation runs** (§9.3), results to `notes/issue-274/results.md`,
   independent evaluation to `notes/issue-274/evaluation.md` (repo rule).
9. **Optional arms** only after Sebastian's answers (§11): isostasy (§3.8, test 19),
   underthrust.
10. **PR** to `main` with `Closes #274`, short description, links to these notes; defaults per
    the evaluation.

Steps 1–3 and 7 change no result and can be reviewed alone.

Before step 1: read #298 and #299 on GitHub for their state (§10 R3, D4) and rebase on the main
that has #298's fix if it is merged.

## 7. Effort

~1000–1500 lines of Rust (the review's estimate; mine was lower): `keel.rs` ~300 with tests;
~50 mechanical test-literal edits; transport and books ~400 (`resolve_ownership`'s two addition
kinds, `apply_additions_inner`'s band passes and spills, `spread_crust`); couplings ~200;
codec/view/log/dump ~200. The delicate part is step 3 (the
extensive quantity through `Mixture`, `scaled`, `CrustAddition`, `add_crystalline`): the books'
closure test is the guard. Evaluation: 40 seed runs, ~35 min each on GitHub runners.

## 8. What "keels form" should look like (expectations, not targets)

- At the start: nuclei with full keels (as #256), the rest at `c ≈ 0.14–0.2`.
- Sea floor: 95–103 km of residue everywhere (the hot mantle), no keel effect (oceanic
  strength does not read it).
- Arcs and terranes: born on sea floor, so the same residue, `c ≈ 0.15–0.2` under their thicker
  crust; a keel (`c ≥ 0.5`) only after shortening by ≥ 1.4–1.5.
- Shortened belts: residue thickened with the crust; ~100–300 Myr after the last marking the
  lid has grown to it. The crust thins back by erosion, foundering and crustal flow; the
  residue does not: the model's version of McKenzie & Priestley (2016) and Wang et al. (2018).
- Stretched margins and rifts: keel thinned by β.
- Over Gyr: as T_p falls, new residue is thinner and less depleted; keel formation fades by
  itself (the 5000 Myr run of #299 is the place to look, not this evaluation).

## 9. Evaluation

### 9.1 Standing run rules (Sebastian 2026-12-17)

8 seeds per arm first, 16 only if inconclusive; always 6 subdivisions; screen by duration only;
reuse and register baselines in `~/baselines/INDEX.tsv` with results under `~/baselines/runs/`
(`runs submit --out`), never in a worktree; cap ~48–60 seed runs per task; run counts stated
before any run. All runs: barren default, `--snapshot-interval 100 --cell-dump`, through `runs
submit` (commit first) and `runs wait` in the background.

Baseline now: `f457382`, seeds 0–7, `--duration 1000 --snapshot-interval 100 --cell-dump`,
`/home/agent/baselines/runs/f457382-main-8x1000` (registered by issue-298). If main has moved
when the work starts, look for a row of the new main; the passive arm P is a main baseline in
any case (same state hash) and is registered as one if none exists.

### 9.2 Where main stands (diagnostic, no new runs)

[potential.py](potential.py) on `~/baselines/runs/f457382-main-8x1000` (8 seeds, snapshots
200–1000 Myr; the sheet's strength recomputed from the dump; means over seeds, range of seeds):

| | |
|---|---|
| continental crust deforming at ≥ 10⁻¹⁶ s⁻¹ (c16) | 24.5 % (13–37) |
| continental crust weak in the sheet (strength < 0.2817) | 37.9 %; 96 % of what deforms is weak |
| deforming crust that one term alone keeps weak: deficit / thick crust / thermal age / fabric | 18 / 12 / 12 / 2 %; **62 % is weak through two or more terms** |
| continental crust that is "quiet" (no orogeny for ≥ 200 Myr, deficit < 0.3) | 33.8 % |
| **deforming crust that is quiet** | **0.6 %** (0.1–2.1) |
| deforming crust on a #256 nucleus (`craton` ≥ 0.5; 24 % of the continental crust) | 8.8 % |
| upper bound: deforming crust that a *full* keel under every cell would make rigid (`g(deficit, 1)`) | 33.5 % of it = 7.8 points of the continental crust |
| … of that: quiet / quiet and not a nucleus / on a nucleus | 0.5 / 0.4 / 3.2 % of the deforming crust |
| weak share of cells with an orogeny in the last 50 Myr: main → with a full keel everywhere | 75 % → 41 % |
| weak share of cells with deficit 0.3–0.9: main → with a full keel everywhere | 88 % → 45 % |
| crust > 50 km; of it made rigid by the gain | 3.4 % of the continental crust; 0.4 points |

What this means:

- **Old, quiet interiors already do not deform on main.** A third of the continental crust has
  been quiet for 200 Myr, and it holds 0.6 % of the deformation: healed lithosphere of normal
  thickness is rigid in the sheet with or without a keel (0.5 > 0.2817). The premise of the
  #230 remainder ("keels should stiffen old interiors") does not hold in this model: there is
  nothing left to stiffen there.
- What deforms is recently reworked lithosphere, mostly weak through several terms at once
  (deficit, thick crust, young thermal age).
- Keels can lower c16 only by **stiffening partly reworked belts** that have a keel under them:
  at most ~8 points if every continental cell had a full keel, with the weak share of fresh
  belts falling from 75 % to 41 %. That is the opposite of "active belts stay weak". With
  realistic keel coverage the fall will be a few points at most.
- The plateau risk is small on this main: crust > 50 km is 3.4 % (it was 12–17 % when #214
  ran), and the gain would lock 0.4 points of it.

So the issue's acceptance check cannot be met as written, and the plan does not promise it
(criterion 1, D6). Keels that form during the run are still worth having for what they are:
the lid, heat flow and melting of old continents, their survival, and the secular change with
T_p.

### 9.3 Arms and run counts

| arm | switches | seeds × Myr | runs | purpose |
|---|---|---|---|---|
| P | `keel.enabled=1`, couplings off | 0–7 × 1000 | 8 | census of the residue on main's dynamics (state hash = main). If the main sha has no baseline row, register P as one (`~/baselines/runs/<sha>-keel-passive-8x1000`, note: "state hashes equal main") |
| PU | P + `keel.underthrust=1` | 0–7 × 1000 | 8 | the same dynamics with the other collision rule: the bracket of §3.9 without a coupled arm |
| A | P + `keel.strength=1` | 0–7 × 400 | 8 | screening: strength alone |
| B | A + `keel.heat_flow=1` + `keel.melting=1` | 0–7 × 400 | 8 | screening: all default couplings |
| C | the better of A and B (B unless a guard of §9.5 fails in B and not in A) | 0–7 × 1000 | 8 | confirmation against P |
| | | | **40** | mandatory |
| C16 | P and C, seeds 8–15 × 1000 | | +16 | only if C is inconclusive (§9.5) |
| I | C + `keel.isostasy=1`, 0–7 × 1000 | | +8 | only on Sebastian's request (D2), and only while the total stays ≤ 56 |

Hard cap 56 (40 + 16). A, B and C use the collision rule that the census selects (the default
unless §3.9's pre-registered switch applies). Screening compares A and B with P's snapshots at
200–400 Myr (the same seeds, paired); it can only show guard failures and the early sign of the
effect, because few keels formed during the run have healed by then (research §5): it selects
between A and B, it does not accept. C re-runs the selected arm to 1000 Myr (`runs` has no
resume) and is counted above. Local hash checks of 30 Myr are not seed runs.

### 9.4 Metrics

From the cell dumps with `notes/issue-230/fixes.py` (c16, a16, ovl, oro59, spikes, c16_max,
crust > 50 km, flooded, plate speeds, T_p) and `notes/issue-274/potential.py` extended by the
keel columns; per-seed means over 200–1000 Myr (200–400 for screening), means over seeds,
paired differences ± standard error, n/N seeds moving the same way.

Classes of continental cells, from the dump (P's classes for the paired comparison of an arm
with P are taken in each arm's own dump): **nucleus** (`L_ss` ≥ 150 km would be reached by
`keel_initial` alone), **formed keel** (`L_ss` ≥ 150 km, not a nucleus), **no keel**.

- **The #230 metric:** `c16`, the share of the continental crust deforming at
  ≥ 10⁻¹⁶ s⁻¹, in total and its paired difference split by class (points of the continental
  crust that deform in each class).
- **Belts:** the share that is weak in the sheet (`sheet_strength` < 0.2817) and the share
  deforming at ≥ 10⁻¹⁶, (i) of cells with an orogeny in the last 50 Myr and (ii) of cells with
  deficit 0.3–0.9, each by class.
- **Old interiors:** `c16` restricted to cells quiet for ≥ 200 Myr with deficit < 0.3.
- **Census** (P and PU), per 100 Myr: share of the continental crust that is nucleus / formed
  keel, by steady `L_ss` and by current `L` ≥ 150 km (and ≥ 200 km); share of non-nucleus
  cells at the 250 km cap; mean melt fraction; median time since the last orogeny by class;
  the books by source and sink.
- **Guards:** crust > 50 km (mean and per-seed maximum); largest plate, plate count, breakups;
  mean and RMS plate speed; T_p; continental area, flooded share, land; continental Moho
  temperature (mean and under crust > 50 km) and continental heat flow; foundering and felsic
  melt rates; LIP volume; exits and NaNs; run time; the books' residual.

### 9.5 Acceptance

**Census gate** (step 4, P; before any coupling). All three, at 1000 Myr, means over seeds:

- formed keels by current thickness (`L` ≥ 150 km, not nucleus) cover between 10 % and 80 % of
  the continental crust;
- no more than 5 % of the non-nucleus continental cells are at the cap;
- formed keels are not gone again: their share at 1000 Myr is at least half of its maximum over
  the run.

The band is wide on purpose: an Earth-like planet 1 Gyr after its oceans formed may have few or
many cratons (research §6); it only excludes "keels nowhere" and "everything a keel".
(`L`, with the deficit, not `L_ss`: shortening raises `L_ss` in the very belts it marks, so
young belts carry the thickest residue and a test on `L_ss` would fail for correct physics.)
If P fails and PU passes: continue with `keel.underthrust=1` as the candidate default and say
so on the issue (D3). If both fail: stop, report both tables on the issue and wait; the
transport rules or the initial state are then wrong for this model, and coupling would hide it.

**Confirmation** (C against P):

1. `c16` is **measured, not required to fall** (§9.2: old interiors hold 0.6 % of the
   deformation on main, so keels cannot lower it there). It must not rise (paired difference
   not positive by more than 2 standard errors). Its change is reported with the class split
   and named as one of: "no change"; "falls on formed keels"; "falls on nuclei or on lithosphere
   without a keel" (the general stiffening of hot-mantle lithosphere, `c ≈ 0.2`); "falls
   because keels lock partly reworked belts" (most of the fall on cells with deficit 0.3–0.9).
2. Belts: the weak share of cells with an orogeny in the last 50 Myr does not fall by more
   than 5 points. The weak and deforming shares of cells with deficit 0.3–0.9 are reported by
   class; they are expected to fall on keels (§3.5) and that is not a failure, but a fall of the
   *total* deforming area that comes mostly from these cells is named as "keels lock partly
   reworked belts".
3. No plateau runaway: crust > 50 km within the baseline's seed scatter (paired difference
   within 2 standard errors of 0 or negative), and no seed whose maximum exceeds the baseline's
   worst seed by more than 10 points.
4. Guards: plate speeds, largest plate, T_p, continental area within the seed scatter; changes
   of the Moho temperature, flooding and land are reported with their cause (they are expected
   to move with `heat_flow`), not failed.
5. Off equals main; passive equals main (all snapshots of P and PU); the books close (< 10⁻⁹,
   continental inventory too); run time within +5 %.

Inconclusive (→ C16): a guard of 3 or 4, or the rise in 1, between 1 and 2 standard errors.
If 2 fails (fresh belts stiffen by more than 5 points): ship with `keel.sheet=0` (the breakup
proxy, heat flow and melting only) and report. If 3 fails → §10 R1's fallback (one more 8 × 1000 arm, inside the cap only if C16 is not
needed; otherwise ask). The remainder of #230 (26 % of the continental crust deforming) is then
reported as what §9.2 found: reworked belts that are weak through several terms, a matter of
the sheet's material law and of how long belts stay marked, not of missing keels.

## 10. Risks, grid effects, open questions

- **R1. Plateau runaway** (#214's seed 6). Thick crust on a healed keel is rigid up to 58.8 km
  instead of 46.6 km, at deficit 0.5 up to 52 km instead of 37 km, and thick crust itself
  deepens the dry base (`c` = 0.43 under 70 km of crust on unshortened residue). Mitigations in
  the design: the healed gain is 1.59, not 2; it is 1 while a collision keeps marking the belt;
  `(35 km/h)²` stays. §9.2 gives the exposure on main. Fallback if criterion 3 fails, decided
  now so that it is not tuned afterwards:
  - *If #298's fix is merged* (continental Mohos back in a plausible range): the keel's mantle
    lid carries strength only below a Moho cooler than the mantle's competent temperature
    (`MANTLE_COMPETENT_TEMPERATURE`, 700 °C, existing): gain
    `1 + (g − 1) · clamp((700 °C − T_moho) / (700 °C − T_ref), 0, 1)` with `T_moho` the sample's
    relaxed state `Crust::moho_temperature` and `T_ref` the steady
    `eclogite::moho_temperature` of the same column with 35 km of crust. It is the physically
    better law (hot thick crust decouples from its root, as under Tibet).
  - *If not* (main's Mohos are ~1046 °C on average, #298: the factor would be 0 nearly
    everywhere and silently switch the coupling off): no fallback law; `keel.strength` then
    acts in the breakup proxy only (a sub-switch `keel.sheet`, off), and the sheet's part waits
    for #298.
- **R2. Keels everywhere, or nowhere.** If the sheet and diffuse shortening thicken most
  continental lithosphere by ≥ 1.5 within a few hundred Myr, everything becomes a keel and the
  continents freeze; if collisions (which lose the lower residue by default) do most of the
  model's thickening, none form. The census gate (step 4, P and PU) measures both before
  anything is coupled; strength then limits further thickening (strong lithosphere does not
  shorten), and the cap bounds it.
- **R3. Overlap with #298** (hot lower crust, in work). `keel.heat_flow` cools the Moho under
  keels by up to ~300 K; #298 may change the same function. Merge order and who rebases: D4.
  The executor reads #298's state first and builds on main after it; if #298 changes
  `moho_temperature`'s steady term, §3.6's factor is applied to whatever mantle heat flow that
  term then uses. #299: only the optional isostasy (§3.8) touches it.
- **R4. All hot-mantle continental lithosphere is somewhat stronger from the start.** With
  35–40 km of crust on a 1550 °C ridge residue, `c` = 0.14–0.2 instead of 0: breakup strength
  0.74–0.79 instead of 0.63 when healed, sheet strength 0.59–0.63 instead of 0.5; the nuclei get
  the sheet's gain from step 0 (0.79 instead of 0.5), which #256 avoided. This is the dry lid
  of a hot mantle (Korenaga's direction, and what `lithosphere.lid_continents = off` stood in
  for), not keel formation; the class split of §9.4 keeps the two apart. Watch the
  first-100-Myr deforming area and breakups, and the largest plate.
- **R5. Belts re-stiffen faster on keels** (~42 instead of ~109 Myr after the last marking).
  Physically defensible (cratons are reworked only at their edges) but it is the sheet's linear
  deficit term meeting the elastic-thickness gain; criterion 2 watches it.
- **R6. Books.** An extensive quantity through `Mixture`, `scaled`, `CrustAddition` and
  `add_crystalline` is easy to double or drop; the closure test and the log residual guard it.
- **R7. Run time and memory.** Two more `f64` per sample (16 bytes on ~150): negligible.
- **Grid effects (#64), to state in the PR:** a keel ends at a cell edge; the sheet's upwind
  transport smears keel thickness across deforming zones by about a cell per cell travelled;
  whether a collision underthrusts or subducts the lower lithosphere cannot be resolved
  (bracket); the rigid threshold acts per cell, so the deforming share keeps its dependence on
  resolution; craton margins (edge convection, erosion of the sides) are sub-grid.
- **Open questions** the runs answer: how much of the continent the census finds keeled, by
  shortening alone and with underthrusting (R2); how much keels stiffen partly reworked belts
  (§9.2 gives the bound); whether the heat-flow coupling alone fixes part of #298.

## 11. Decisions for Sebastian

- **D1. Scope.** Recommended: residue tracer + strength + heat flow + melting on by default if
  the evaluation passes; `craton` kept only for the off state. Of the issue's list, three items
  are deliberately **not** new code (§3.10): buoyancy (the isostasy already treats continents as
  isopycnic; see D2), resistance to subduction (the slab's column already counts the residue
  through `excess_melt`), and resistance to foundering (only through the cooler Moho; the model
  has no delamination of mantle lithosphere). OK to accept this narrower scope?
- **D2. Isostasy (§3.8).** Recommended: not now. It is ±1 km with an uncertain sign for keels
  and +0.65 km for all hot-mantle sea floor, both towards more flooding (53 % on main, accepted
  on #299). It fits better as one package with #299's other isostasy terms. Say so if you want
  it as an arm here (+8 runs).
- **D3. Collisional stacking (§3.9).** The issue names it as the thickening mechanism. The plan's
  default is that the lower plate's mantle lithosphere subducts in collisions and keels thicken
  by shortening (the sheet and diffuse zones); stacked ("underthrust") residue is a switch, and
  the census measures both. Recommended: let the census decide as pre-registered (default
  unless it forms no keels and underthrusting does). If you prefer underthrusting as the
  default regardless, say so.
- **D4. Order with #298.** Recommended: #298 first (it re-measures the Moho on current main),
  then this on top; the heat-flow coupling interacts with it, and R1's fallback needs it.
- **D5. `lithosphere.lid_continents`.** Its "off" stands in for keels. With real keels it could
  be turned on for lithosphere without one (continental strength × 0.74 in the hot mantle, more
  deformation of young continents). Recommended: leave off here, decide after the results.
- **D6. The #230 check cannot be met as written.** On main, lithosphere quiet for ≥ 200 Myr is a
  third of the continental crust and holds 0.6 % of its deformation: old interiors are already
  rigid. What deforms (24.5 %) is recently reworked belts. Keels can lower that number only by
  stiffening such belts (at most ~8 points with a full keel under every cell), which is the
  opposite of "active belts stay weak". Recommended: build keels for their own physics (D1),
  require only that the deforming share does not rise and that fresh belts stay weak, and
  treat the remaining excess over Earth as a question for the sheet's material law (a new
  issue, if you want it). The alternative is to accept that keels lock partly reworked belts
  and count that as the fix.

## 12. Review

[review-plan.md](review-plan.md) (independent agent, read-only, recomputed the numbers from the
code's constants): direction and code map sound, every checked line reference and number
correct; one blocker and seven major findings, all accepted.

| finding | what changed |
|---|---|
| **B1** `keel.thickness` meant both "depth of the dry base" and "residue below the Moho" | defined as residue mantle **below the Moho** (§3.1); ridge residue `z_s − m/ρ_m`; `L_ss` from `crust + residue`; initial state, delamination source, cap, examples, §8, R4, tests 1 and 11 recomputed |
| **M1** diffuse shortening dropped the residue although nothing goes into the mantle there | Shortening always carries it (§3.3, test 7) |
| **M2** census and criterion 1 could pass on the #256 nuclei alone | diagnostic `Keel::initial`; classes nucleus / formed keel / no keel (§9.4); criterion 1 reports the change by class (after §9.2 it no longer requires a fall); screening no longer accepts |
| **M3** collisional stacking, the issue's mechanism, off and unmeasured | passive arm PU on identical dynamics; pre-registered switch of the default (§3.9, §9.3, §9.5, D3); the coupled arm U is gone |
| **M4** `effective_craton` could not reach its readers "with unchanged signatures" | explicit `keel: bool` argument, call sites listed; why not in `Lid` (§3.4) |
| **M5** "active belts stay weak" held only at deficit 1 | claim restated (§3.5), deficit 0.3–0.9 class in the metrics and criterion 2, R1 with the 52 km number |
| **M6** census gate tested `L_ss`, which shortening raises in young belts | gate on current `L`, numeric (§9.5) |
| **M7** R1's fallback undefined on a main with 1046 °C Mohos | fallback names the field and is conditional on #298; otherwise breakup-only (§10 R1) |
| minor 1 (plume/rift residue rule) | kept as a stated lower bound; "≤ 0.5 %" dropped; delamination capped by the root's volume (§3.2) |
| minor 2 (heat-flow factor) | `110/L` justified against the full expression; the 110/130 km difference noted (§3.6) |
| minor 3 (isostasy −1.1 km), 11 (T_p 1590 °C) | corrected (§3.8, §3.4) |
| minor 4 (books) | transfers booked on both sides, lost additions and replaced samples booked, continental inventory separate (§3.3) |
| minor 5 (`new_ridge_crust` has no switch) | callers set the residue (§3.2) |
| minor 6 (hash checks) | 30 Myr local; all snapshots of P and PU against the baseline (§6 step 4) |
| minor 7 (dump) | raw `craton` kept; `eff_craton`, `sheet_strength`, `keel_initial` added (§4) |
| minor 8 (`potential.py`) | upper bound with `g(deficit, c = 1)`, quiet and nucleus parts added (§9.2) |
| minor 9 (effort) | 1000–1500 lines (§7) |
| minor 10 (scope against the issue) | D1 states what is not new code |

Not taken: tracing the underthrust rule with a second residue in the same runs (review M3's
first option). It would save 8 runs but needs a duplicate of every transport rule that is
deleted afterwards; the separate passive arm PU costs no extra code.


## 13. Implementation notes (2026-12-20, after Sebastian's decisions)

Decisions (2026-12-19): D1 the narrower scope; D2 no isostasy (later, on top of #208's piece A,
PR #314); D3 the census decides as pre-registered; D4 build on #298 (merged as #308); D5
`lithosphere.lid_continents` stays off; D6 keels for their own physics, the #230 criterion is
"the deforming continental share must not rise, fresh belts stay weak". Implemented on main
13bd15e (= 251f63e's source tree). Where the code differs from the sections above:

- **§3.6 heat flow, adjusted to #308.** #308 replaced the fixed basal heat flow by a conductive
  column: crust over a mantle lid down to the steady continental lithosphere
  (`weak_zones::continental_lithosphere_thickness(0, craton)` times the thermal term of the
  strength age) at a fixed base temperature (`eclogite::continental_geotherm`), used for the
  Moho temperature and for the continental mantle heat flow (`Simulation::cell_heat_flow`). That
  is the full conductive expression that §3.6's `110 km / L` factor only approximated. So
  `keel.heat_flow` does not add a factor: it makes the geotherm's lithosphere the carried keel's
  (`keel::effective_craton` instead of `Crust::craton`), i.e. `L_ss = clamp(crust + residue,
  110, 250 km)`. The keel thereby sets the thickness of #308's lithosphere physically: 110 km
  where the dry layer is no deeper than a plate, the dry base where it is deeper, 250 km at
  most; plume heating and stretching still thin it through the strength age as on main. A full
  keel takes ~14 mW/m² at the reference mantle (test `keels_lower_the_basal_heat_flow`). With
  `eclogite.lithospheric_geotherm=0` (main before #308) `keel.heat_flow` has no effect. The
  switch is passed as `EclogiteParams::keel`, set per step by `eclogite_heat_params`.
- **R1 fallback, adjusted to #308.** #308 is merged, so continental Mohos are back in a
  plausible range and the first branch of R1 applies: if criterion 3 fails, the sheet's gain is
  scaled by `clamp((700 °C − T_moho) / (700 °C − T_ref), 0, 1)` with `T_moho` the sample's
  relaxed `Crust::moho_temperature` and `T_ref` the steady `eclogite::moho_temperature` of the
  same column with 35 km of crust (hot thick crust decouples from its root). The
  `keel.sheet=0` branch stays the fallback of criterion 2.
- **Initial residue (§3.2).** Only the continents' residue at the start counts as
  `Keel::initial`, not the start's sea floor (arcs built on it form during the run and would
  otherwise count as nuclei). A **nucleus** (§9.4) is a cell whose initial residue alone makes
  a keel under crust of the reference thickness: `35 km + keel_initial ≥ 150 km`.
- **Rift melting under a keel (§3.7).** As written: the lid of the rift formula is
  `max(continental_lid, L)` (`Melting::lid_of`) on the 35 km reference, `lid · h / 35 km`.
- **Books (§3.3).** One `KeelFlows` (thickness, melt and the initial part): initial, ridge,
  plume, rift, delamination; subducted, collision lost, merge lost, removed (dead plates and
  replaced samples), additions lost (no receiver or rounding), capped; consumed and received
  for the transfers (shortening; collisions and merges with `keel.underthrust`). The residual is
  logged relative to the inventory and tested at < 10⁻⁹ (`keel_books_close`, both collision
  rules, with erosion-like crust-only changes). The continental inventory is logged; a separate
  continental residual is not computed, because samples change class (arcs become continental)
  without a flow.
- **History codec.** Channel 50, the dry base, as `Unsigned(10 m)` (2 bytes; there is no
  1-byte linear code), 76 bytes per cell, `VERSION` 25. `CellInfo::dry_base` (NaN with the keel
  off), a cell-panel row "Keel" ("dry to 183 km"). #316 also bumps the codec to 25: whichever
  merges second takes 26.
- **Not implemented:** the isostasy arm (§3.8, D2) and its test 19.
- **Switch defaults during the evaluation:** `keel.enabled=0` (main bit for bit), the
  couplings on (they need `enabled`); the passive state is `keel.enabled=1 keel.strength=0
  keel.heat_flow=0 keel.melting=0`.
