# #274: independent review of plan.md

Reviewed: [plan.md](plan.md), [research.md](research.md), [potential.py](potential.py) against main
`f457382` (worktree `issue-274`). Read-only; no builds, runs or GitHub writes. Numbers below were
recomputed from the code's constants (`weak_zones.rs`, `underplating.rs`, `crust.rs`, `sheet.rs`,
`eclogite.rs`) with a small Python script.

## Verdict

The direction is right and the plan is unusually well grounded: one extensive residue quantity
transported where the model moves lithosphere, formation from the model's own melting law, a
passive census before any coupling, and every coupling behind its own switch. The code map is
accurate (every line reference I checked holds). **It is not executable as written**, because of one
blocker: what `keel.thickness` measures (depth of the dry layer's base, or residue below the
Moho) is undefined, and the two readings give different numbers everywhere and need different
transport rules. Seven major findings follow. Most can be fixed in the text. The census and
acceptance need one more diagnostic (initial vs formed residue) so that they cannot pass on the
#256 nuclei alone.

## Findings

### Blocker

**B1. The residue thickness has two incompatible meanings.** §3.1 calls `keel.thickness` the
"thickness of the dry residue column". §3.2 sets it to `z_s` for a ridge. §3.4 compares it
directly with the *lithosphere* thickness (110/250 km, crust included: `continental_lithosphere_thickness`,
`weak_zones.rs:287`; `elastic_thickness` measures depth from the surface, `:240`).
- As the *depth of the dry layer's base* (crust + residue; for a ridge `z_s + h_r(1 − ρ_r/ρ_m)` ≈ `z_s`,
  as `LidShape::dry` uses it, `lithosphere.rs:455`), §3.3's rule "crust-only operations: unchanged" is
  wrong. Arc crust and collision crust stacked at the bottom (`Placement::Bottom`,
  `boundaries.rs:583`, `:667`), underplating, erosion and foundering all move the base. The
  delamination source of §3.2 would then double count: a foundered root is replaced in place
  by mantle, so the base does not move, yet the plan adds `m/(ρ_m F̄)` ≈ 9.8 km per 10 km
  foundered (at 1575 °C, Moho 50 km, lid base 110 km).
- As the *residue below the Moho* (R), the crust-only rules and the delamination rule are right.
  But then `L_dry = h_c + R`, and a ridge has `R = z_s − m/ρ_m` (99.6 km at 1575 °C, not 122 km).
  The initial fertile continents get `c` = 0.14–0.18 (35–40 km crust at 1550 °C), not 0.04. All
  arcs, terranes and continents start at `c` ≈ 0.2 at the model's T_p. 70 km crust on fertile
  residue reaches `c` = 0.43, which is nearly the saturation of the healed gain (it saturates at
  `c` ≈ 0.45, see M5).

*Change:* define **R = residue mantle below the Moho** (extensive, untouched by crust-only
operations). Read it as `L_ss = clamp(h_c + R, 110, 250 km)`. Use `R_ridge = z_s − m_crust/ρ_m`,
and for a delamination residue the replaced volume (`foundered/ρ_root`) instead of `m/(ρ_m F̄)`.
State `R0` for the initial continents explicitly. Then recompute §3.2's last row, §3.4's examples,
§8, R2, R4 and tests 1 and 11. The other reading (the base depth) would need every crust-only
operation edited and is not recommended.

### Major

**M1. Diffuse shortening must carry the residue in every mode.** §3.3 drops the residue of the
`AdditionKind::Shortening` addition by default. The code says the opposite of subduction there:
"the lower plate does not subduct … Nothing goes into the mantle" (`boundaries.rs:519-527`). It is
pure-shear thickening of oceanic lithosphere, which is the plan's own formation mechanism
(research §2, path 3). *Change:* Shortening always passes the consumed sample's residue on with
its crust, split by the crust share each receiver gets. Only `Collision` (and `add_crystalline`)
stays under `keel.underthrust`.

**M2. The census and criterion 1 can pass on the initial nuclei alone.** With `keel.strength`, the
#256 nuclei (R at the cap) get the sheet gain 1.59 (strength 0.795 instead of main's 0.5) from
step 0. That is a sheet change of the initial cratons, which #214 avoided. It is not keels forming
during the run, which is what #274 asks for. The census band (10–80 % with `L_ss` ≥ 150 km) can
likewise be met by the nuclei plus `c` ≈ 0.2 everywhere (B1). Screening at 200–400 Myr comes
before most formed keels have healed (research §5: 100–300 Myr), so A and B mostly measure the
nuclei. *Change:* carry a diagnostic split of the extensive residue, `Keel { thickness, melt,
initial }`. `initial` is the part present at t = 0, transported and lost by the same rules, and
read by nothing. With it:
- report the census for formed residue only;
- attribute c16: the paired difference restricted to cells whose `L_ss ≥ 150 km` comes from
  formed residue;
- state criterion 1 as "c16 falls *and* at least half of the fall is on cells keeled by formed
  residue". Otherwise the result is "nuclei stiffened", not "keels formed".

It costs no runs.

**M3. The issue's main mechanism is off by default and gets no data.** The issue names
"collisional stacking and underplating of depleted mantle lithosphere". In the default, every
`Collision` (including terranes: thick arcs consumed at `boundaries.rs:593-600`) and every merge
without a free vertex loses the lower residue. Keels then form only by sheet shortening, so "keels
nowhere" at the census is a real risk, and the plan answers it only with "stop and wait". In the
passive state nothing reads the residue, so **both rules can be traced in the same P runs at
zero cost**: a second diagnostic `Keel` that follows the underthrust rules, or `P-U` as a passive
arm with the same state hash. *Change:* do one of these. Pre-register that if the default census
fails and the underthrust census passes, the underthrust rule becomes the candidate default and
goes to Sebastian as D3 with numbers. It also makes the optional U arm unnecessary.

**M4. `effective_craton(keel_on)` cannot be called "with unchanged signatures".** The readers are
free functions without parameters: `StrengthTerms::of` (`weak_zones.rs:202`) behind
`lithosphere_strength`, which is called from `breakup.rs:338`, `deformation.rs:52` (collision
bands) and `weak_zones.rs:181`; `melt_strength` and `unheated_lithosphere_thickness`
(`:299`, `:370`); and `events.rs:1054`. *Change:* name the mechanism. Recommended: a `keel: bool`
in `Lid` (`lithosphere.rs:513`), which every one of these already receives or can receive from
`coupling()`; or pass it explicitly. Either way, with `c` from `h_c + R` (B1) the function takes the
crust. With B1 the same applies to the tests of §5.11.

**M5. "Active belts stay weak" holds only at deficit 1.** Recomputed gains with a full keel and
35 km crust:

| deficit | 1 | 0.86 | 0.7 | 0.5 | 0.3 | 0 |
|---|---|---|---|---|---|---|
| g | 1.00 | 1.32 | 1.75 | 2.01 | 1.94 | 1.59 |
| sheet strength | 0.125 | 0.234 | 0.415 | 0.629 | 0.751 | 0.795 |

The plan's table is right. But on a full keel a sample is rigid (≥ 0.2817) for every deficit below
~0.83, against 0.58 on main (fixes.py's `oro59`). The sheet marks deficits in proportion to strain
(`sheet.rs:1958`), so belts shortened diffusely on keels lock up after strains of ~0.2. Only
collision bands (deficit 1) stay weak. Likewise R1's "the gain is 1.59, not 2" understates the
risk: at deficit 0.5, crust is rigid up to 52 km on a keel (main: 37 km). *Change:* restate the
claim in §1, §3.5 and R1 as "fresh collision belts stay weak; partly reworked keel lithosphere
stiffens". Add to criterion 2 the weak share of cells with deficit 0.3–0.9, reported by keel
class. That this is physical (Lenardic et al.: keels resist reactivation) belongs in §10, not in
a guarantee.

**M6. The census gate's second condition points the wrong way.** "`L_ss` ≥ 150 km more often on
lithosphere quiet ≥ 200 Myr than on young belts". Shortening raises `L_ss` at the moment it
marks the belt, so young belts carry the *thickest* residue, and the condition can fail for
correct physics. *Change:* test it on the current `L` (deficit included), or drop it. Make the band
numeric (for example 10 % ≤ formed-keel share ≤ 80 % at 1000 Myr, ≤ 5 % of non-nucleus cells at
the cap), so that the stop decision is not a judgement call.

**M7. The R1 fallback is undefined on current main.** #298 reports continental Mohos at
~1046 °C on main (1248 °C under thick crust) and T_p ≈ 1591 °C. With
`clamp((700 − T_moho)/(700 − T_ref), 0, 1)`, almost every continental sample gets factor 0, so
the "fallback" silently switches the sheet coupling off. It is also unclear which Moho
temperature is meant: the relaxed field `Crust::moho_temperature` or the steady
`eclogite::moho_temperature`. With `heat_flow` on, both drop ~300 K under keels. *Change:* name
the field (the relaxed one, which is what the crust has), state that the fallback is valid only
on a main where #298's fix is merged, and pre-register: without #298 merged, the fallback is
"ship strength in the breakup only".

### Minor

1. **Plume and rift residue.** `m/(ρ_m F̄(T_p))` contradicts §3.1's argument that a few per cent of
   melting dries the residue (the dry thickness is geometric, `z_s − L`, not mass over mean
   fraction). Plumes also melt from `volcanism.melting_depth` (180 km, `volcanism.rs:113`), not
   from `z_s`. Keeping the mass rule is defensible as conservative (research §2: plume residue is
   not the main source), but say so, and drop the unexplained "≤ 0.5 % of the melt flux".
2. **Heat flow scaling.** The derivation uses `k ΔT/(L − h_c)` (factor 75/215 = 0.35 at
   250 km), but the law uses `110/L` (0.44). Choose one and say why. Also note that fertile
   continents are 110 km here but 130 km in `Melting::lid` and `volcanism.continental_lid`.
3. **Isostasy.** The formula with `M_ref` gives −1.09 km for the research example, not −0.9 km.
4. **Books.**
   - "+ underthrust" is a transfer: write it as collision consumed (−) and underthrust received (+).
   - Also book unplaced additions (`additions_unplaced_events`, `boundaries.rs:1375`), band and
     spill leftovers, and the replaced sample at `boundaries.rs:1096`.
   - Log the continental-origin inventory separately: oceanic residue (~120 km on ~70 % of
     samples) dominates both the totals and the 10⁻⁹ closure.
5. **Keel off.** `new_ridge_crust` (`crust.rs:1262`) has no switch. Say whether callers set the
   residue afterwards, so that test 15's "no residue when off" holds.
6. **Hash checks.**
   - A 60 Myr local run (~4 min) is above the 2-minute quick-check rule: use 30 Myr, or `runs`
     with local placement.
   - If P is built on the baseline's sha, compare all of P's snapshot state hashes with
     `~/baselines/runs/f457382-main-8x1000`: a free 8 × 1000 Myr test of "passive = main" over
     collisions, merges, plumes and rifts that 60 Myr do not reach.
7. **Dump.** Keep `craton` as the raw tracer, and add `eff_craton` and `sheet_strength` columns.
   The evaluation then does not re-implement `continental_strength` in Python, and P's and C's
   `craton` columns stay comparable.
8. **potential.py.** "Rigid at factor F" replaces 0.5 uniformly. The plan's law is `g(deficit, c)`
   (1 at deficit 1, up to 2.0). Add `g(o, 1)` as the upper bound.
9. **Effort.** Plumbing the residue through `resolve_ownership`'s two addition kinds,
   `apply_additions_inner`'s band passes and spills, `spread_crust`, books and log is likely
   1000–1500 lines, not 700–1000.
10. **Scope against the issue.** The issue also asks for buoyancy and for resistance to
    subduction and foundering. §3.10 leaves these out with reasons, but D1 does not say so. Add
    it to D1 (or a D7), so that Sebastian accepts the narrower scope explicitly.
11. **Fallback inputs.** T_p on main is ~1591 °C (#298), not 1575: `z_s` is 126.5 km and `c` of a
    ridge column 0.12 (plan reading). Use the measured T_p in §8.

## What §9.2 must contain for §9.5 to make sense

From `potential.py` on `f457382-main-8x1000`, 200–1000 Myr:
- c16 on main;
- the share of the deforming continental crust that is weak only through the factor 0.5, i.e.
  rigid under `g(o, c = 1)`: the **upper bound** of what any keel can do;
- that bound restricted to quiet lithosphere (no orogeny ≥ 200 Myr, deficit < 0.3): what *formed*
  keels can plausibly reach;
- the part already on the #256 nuclei (`craton` ≥ 0.5), which M2 must subtract;
- the share deforming because of crust > 46.6 km, and the share > 50 km that the gain would make
  rigid (the exposure for R1).

If the quiet, non-nucleus bound is only a few points, say so: criterion 1 (2 SE in ≥ 6/8 seeds)
then tests mostly the nuclei, and the honest outcome is §9.5's "keels do not reduce the deforming
area".

## Checked and found correct

- Line references in §2: `craton` at crust.rs:237–245, `mix_orogeny` :761, `sheet_strength`
  :662, `scaled` :582, `transport_crust` :1818, `move_fronts` :1994, `stretch_rift_marking`
  :1885, `heal_gap` :2070, `add_crystalline`/`merge_plates_inner`/free vertex in topology.rs,
  consumption at boundaries.rs:498–500, `CrustAddition` :2185, `apply_additions_inner`,
  `moho_temperature` :358, `cell_heat_flow` :665/677, `state_hash` planet.rs:1092, codec
  `VERSION = 24` :500.
- The transport rules are conservative where the plan says so:
  - `Mixture::add` sums by `share`, and the receiver's own column enters with `1 − outflow`;
  - `move_fronts` vacate mixes `receiver × 1 + crust × share`;
  - `scaled` copies `..*crust`, so it really would double an extensive field;
  - the cap factor applies to the share, so the residue follows the crust;
  - `mix_orogeny` zeroes only the intensive tracers.

  No other production path clones a sample: `basement()` and `reference_equivalent()` are never
  stored back; splits and merges to free vertices move whole samples.
- The numbers:
  - `z_s` 61.8/115.5/122.2 km at 1350/1550/1575 °C;
  - F̄ 0.10/0.18/0.185;
  - `c` of a ridge column 0.09, ×1.5 → 0.52, ×2 → 0.96;
  - the gain table, rigid at 0.2817, re-rigid after 41.5/58.5/108.5 Myr (full/half/no keel);
  - 58.8 / 46.6 / 65.9 km rigid thick-crust limits;
  - fertile healing to 0.629;
  - Moho −300 K (−315 K, 40 km crust, `k` 2.5);
  - isostasy terms 6.0·10⁶ / −8.8·10⁶ kg/m² and sea floor +0.66 km;
  - cooling times 39/200 Myr.
- "Passive = main": nothing is hashed except thickness, density, birth, sediment, felsic,
  metasediment, layers and Moho (planet.rs:1103–1135). Adding a `Copy` field and summing it in
  `Mixture` does not reorder any existing floating-point operation. It holds if the residue is
  only written. M4's flag must default so that off reads `craton`.
- Run plan: 32 mandatory plus 16 and 8 optional = 56, within the ~48–60 cap. 6 subdivisions, 8
  seeds first, the baseline registered (`INDEX.tsv` row for `f457382-main-8x1000`), and C chosen
  by a pre-registered rule (B unless a guard fails).
- Physics: ridge residue as the melting column, keels as hot-mantle residue thickened by
  shortening, and `L_ss = max(plate, dry layer)` all match Korenaga 2003 and the code's
  `LidShape::bending`. No constant is fitted. The 250 km cap and 110 km plate are existing
  constants at which the strength already saturates.
