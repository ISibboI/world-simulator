# Review of the phase 3 plan (#208): radiogenic heat, mantle temperature, feeds

Reviewer: independent agent, read-only (no builds or runs). Base: `plan.md` and `history.py` in
this folder, the code at `2ec91d0` plus the uncommitted start of the tracer in
`src/tectonics/crust.rs`. Line numbers refer to that tree.

## Verdict

The core of the plan is sound and well sourced. The decay factors, the heat budget, the GDH1
heat-loss bookkeeping, β = 0, the 1550 °C start, 80 m/K and the olivine-cumulate density all
check out (numbers below). The thermal part is ready to implement.

Three parts need changes before implementation:

1. **The crust classification (§5).** Relative classification is defensible in principle, but
   the form proposed here does not work. It uses an intensive temperature tracer and subtracts
   a fixed `80 m/K × excess` of thickness. That gives wrong answers for slow-spreading,
   stacked, stretched, eroded and plateau-loaded crust.
2. **The plumbing test (§3, §9).** As written it cannot reproduce main's hashes bit for bit.
3. **The start-ocean decision (§7).** It is framed as matching main's land fraction. That
   calibrates against an earlier calibration.

Several missing consequences and evaluation gaps are listed below.

## Numbers checked

| item | plan | check |
|---|---|---|
| BSE heat today, shares | 19.5 TW; 0.386/0.017/0.423/0.174 | `history.py` reproduces it. Literature 19–20 TW. OK |
| decay factor at 4.0 Ga | 3.70 | reproduced. Consistent with the half-lives. OK |
| mantle 13 TW, crust ~7 TW | 0.4·5.1e14·35 km·0.9 µW/m³ ≈ 6.4 TW | OK |
| C = 5.0e27 J/K | 4.0e24 kg × 1250 | OK. The core's heat capacity is left out; acceptable with a fixed Q_core |
| GDH1 heat flow | 510 t^-½; 48 + 96 e^(−0.0278 t) | continuous at 55 Myr (68.8 mW/m² both). Cumulative-energy step mean is exact per cell and also handles cells born in the step. OK |
| loss at t = 0 | 31.4 + 6.1 TW at reference, ×1.149 at 1550 °C → ~43 TW | consistent with `history.py` (Q start 43.9 TW). OK |
| reference history | start 1558, peak 1586 at 3.3 Ga, Urey 0.34 | reproduced exactly by running `history.py`. OK |
| Herzberg MgO | 11.3 wt% at 1350, 19.0 at 1550 | 1463 + 12.74·11.3 − 2924/11.3 = **1347.8 °C**, i.e. 11.35 wt% at 1350 (see M2). 19.0 → 1550.6. OK |
| cumulate density | x = 0.20, 2975 kg/m³ | (19.0 − 11.3)/(49.4 − 11.3) = 0.202. Mass-fraction harmonic mean = 2975. OK, and a lower bound as stated |
| freeboard | +2.1 km wet; −0.65e18 m³ | 23 km·325/3300 = 2265 m vs 848 m: Δ 1417 m dry, ×1.45 = 2.06 km wet. Over ~3.2e14 m² of ocean that is ~0.65e18 m³. OK (but see S3) |
| melting onset | 2 GPa at 1350, 3.7 GPa at 1550 | Hirschmann's (2000) solidus 1120.7 + 132.9 P + 5.1 P² against an adiabat of ~15 K/GPa gives 1.86 GPa and **3.2 GPa**. The column ratio is 1.73, not 1.87 (see S2) |
| neutral-buoyancy age at 1550 °C (§10) | ~60 Myr | (23·325 / (7·400))² / 1.149² × 10 Myr ≈ 54 Myr. OK |

## Must fix

**M1. The tracer form for §5: use an extensive or mass-fraction quantity, not a temperature
with a fixed subtraction.**
The plan stores `mantle_excess` (K), mixed by mafic mass, and the classification subtracts
`80 m/K × excess` of thickness, plus "the matching buoyancy". This gives wrong results in
several cases:

- **Slow spreading.** `ridge_crust_thickness` (crust.rs:44–47) multiplies the whole melt by
  `1 − e^(−rate)`, so the excess also thins.
  - At 1 cm/yr and 1550 °C the crust is 14.5 km. Subtracting 16 km leaves −1.5 km.
  - At the model's slowest rate (0.5 cm/yr) the crust is 9 km and the result is −7 km.
  - A plateau of 10 km on such crust would then be judged as 8.5 km instead of ~13 km.
- **Stacking.** Two stacked 23 km hot crusts carry a mean excess of 200 K. Subtracting 16 km
  leaves 30 km, which resists. Two stacked 7 km reference crusts make 14 km, which does not.
  The relative frame should map 2 × 23 km to 2 × 7 km. A hot crust stacked on a cold crust has
  the same problem.
- **Stretching and subduction erosion.** Both thin the crust (deformation.rs; the 7 km floor
  at boundaries.rs:119) but keep the tracer. The fixed subtraction then over-corrects.
- **Plume or arc crust added on top.** This does not enter `FloorMix`, which is correct. But a
  subtraction tied to "mafic thickness" would then count plateau crust as hot ridge excess.

**What I would change.** Make the tracer the mass fraction of the column that is hot-ridge
excess melt: `f_x = excess melt mass / crystalline mass`. New ridge crust gets
`f_x = 1 − (H_ref ρ_ref)/(H ρ)` at the same rate. With slow spreading this is independent of
the rate, because both thicknesses scale with `1 − e^(−rate)`.

Mix it by mass everywhere, like `felsic` and `metasediment`, and keep it as a concentration
where crust is removed. The classification then judges the column with `f_x · mass` removed,
at the ridge density. In detail:

- Thickness: `H − f_x·H·ρ/ρ_hot`.
- Mass and density follow from that.

This needs no new rule for:

- stacking (masses add);
- plateaus on top (they dilute `f_x`);
- slow spreading (it is a fraction);
- stretching and erosion (a concentration).

It also removes the need for the separate "matching buoyancy" clause. `FloorMix`'s mafic-mass
weighting suits a diagnostic age but not a quantity the dynamics read.

**M2. The plumbing test cannot reproduce main's hashes as specified.** §3 and §9 say
`thermal.start_temperature=1350`, `thermal.evolve=0` and today's ocean reproduce main's state
hashes. Four things break that:

- **Ridge density is not exactly 2900 at 1350 °C.** Inverting Herzberg's formula at 1350 °C
  gives MgO 11.35, not 11.3, so the density would not be exactly 2900. Define the density from
  the excess, `x = (MgO(T_p) − MgO(1350)) / (49.4 − MgO(1350))`, and return exactly
  `OCEANIC_DENSITY` for `excess ≤ 0`. This also clamps a cooler mantle to the reference;
  cumulates cannot make the crust lighter.
- **The crust heat factor still applies.** The eclogite step's crust heat production is
  multiplied by 3.7 at 4.0 Ga regardless of `evolve`. The test needs
  `thermal.crust_heat_decay=0` too. Alternatively, define the test as decay off.
- **The state hash changes.** Adding `T_p` to the hash (§2: "in the state hash") changes every
  hash. Hash it conditionally, for example only when it differs from the reference or when the
  thermal model is on. That is the pattern `carbonate`/`altered` already use in
  `planet.rs:1086ff`.
- **The ocean preset changes.** The test in `presets.rs:454` (1.5× ocean) and the
  `ocean_volume` handling must be adjusted with the ocean decision.

State in §9 exactly which switches give the main-equivalent configuration.

## Should fix

**S1. Wedge carbon: use the subducting sample's own tracer, not the current `T_p`.**
§6 scales the subducted mass by `7 km × 2900 / (H ρ)` of the current normal ridge crust. The
crust arriving at trenches formed up to ~200 Myr earlier, and transitional crust (plateaus,
stacks) is also booked in `subducted_crust` (mod.rs:1422). With M1's tracer, book the
area-equivalent per subducted sample: `mass · (1 − f_x)` scaled to reference areal mass, or
directly the subducted area. That is exact and needs no global `T_p`.

The ridge side, which uses the step's `T_p`, is correct: new crust forms in the step.

Note also the fallback path. With `altered_crust_samples = false`, `slab_carbon` per kg
(carbon.rs:986–1004, divided by `NEW_CRUST_AREAL_MASS`) times the subducted mass would scale
×3.3 with hot crust. The default is `true` (carbon.rs:223), but either document this or scale
it the same way.

**S2. Ridge CO₂ per area (×1.87) is an upper estimate.**

- With Hirschmann's parameterisation the dry-solidus column grows ×1.73, not ×1.87 (3.2 GPa at
  1550 °C, not 3.7).
- More importantly, CO₂ leaves the mantle mainly through carbonated or redox melting well below
  the dry solidus (Dasgupta & Hirschmann 2006: ~150–300 km). The depth of that region depends
  much less on `T_p`. Physically, the per-area factor lies somewhere between ~1.1–1.3 and ~1.7.

Keep the per-melt dilution, which is clearly right in direction. Document the range, and keep
an ablation or a parameter for the extraction-depth exponent. Also, the wedge of a hotter
mantle melts more (§10's `∝ T_p − T_sol`). Step 1 scales the ridge per area with `T_p` but not
the wedge, a small asymmetry; state it.

**S3. Freeboard: the opposing omitted effects should be estimated, not only named.** §4 leaves
out the larger subsidence amplitude, which deepens the old floor by ~11% × 3 km ≈ 0.3 km. It
does not mention the depleted residue:

- A deeper melting column leaves a thicker, more depleted harzburgite layer under the crust,
  roughly 110 km at mean F ≈ 0.2 vs 60 km at F ≈ 0.1. Its compositional deficit is ~40 vs
  ~20 kg/m³ (Oxburgh & Parmentier 1977).
- The difference is ~+1 km dry of extra elevation.

The model already counts this residue's buoyancy in `slab_buoyancy` (dynamics.rs:701–716).

Together with the slower plates of Korenaga's view (§7 note), the net omitted effect is of
order ±1 km. That is as large as half of the computed 2.1 km. Put a signed table in the notes:

| effect | sign | ~magnitude |
|---|---|---|
| crust thickness and density | floor rises | +2.1 km |
| depleted residue | floor rises | +0.5…+1.4 km |
| larger subsidence amplitude | old floor sinks | −0.3 km |
| slower plates, older floor | floor sinks | step 2 |

This matters directly for the ocean decision (S4).

**S4. The ocean decision should not be framed as "same land as main".** Phase 1's notes
(`../plan.md`, around line 104) say plainly that the 1.5× was partly chosen *because of* the
freeboard ("at 1× an 8%-continent planet stands entirely dry"). They also say that phase 3
must revisit it or double count. Picking the factor that reproduces main's ~10% land at t = 0
therefore reproduces a calibration, not a physical value.

The clean framing for Sebastian:

- Choose the ocean volume from water-inventory evidence alone: mantle storage (Dong et al.
  2021) and net regassing (Korenaga et al. 2017). That range is ~1.0–1.5× and more, and it is
  independent of freeboard.
- Report the land fraction as the result.
- If 1.5× gives a water world, say what that implies: either the inventory is lower or the
  hot-mantle freeboard is overstated (S3's omitted terms).

The t = 0 sweep (0.75–1.5) and the two 1000 Myr runs are the right measurements. Only the
decision rule ("the code default is the one that keeps the planet Earth-like by the land
criterion") should change. If a land-based guardrail is wanted, make it a failure criterion,
for example "less than ~2% land for most of the run", not a target.

**S5. Relative classification removes the thick crust's buoyancy from the dynamics entirely.
The model already has the physical place for it.** With the relative thresholds and an
unchanged `slab_buoyancy`, hot crust behaves exactly like today's crust in subduction. The
model's `slab_buoyancy` (dynamics.rs:701–716) already represents "the crust floats only to
80–100 km, then eclogite" through `neutral_buoyancy_age`. That is the physical counterpart of
the missing slab eclogite that §5 uses as its argument.

I would not call §5 "a rule that only makes it look physical", as long as it is framed this
way: the binary, crust-only thresholds (Cloos) stay relative; the thick crust's shallow
buoyancy acts through the slab force. Then do one of two things in step 1:

- (a) Move the "neutral-buoyancy age from the trench samples' tracer" item from §10 into step
  1, or
- (b) at least run it as a planned variant.

Note that a neutral age of ~54–60 Myr against a mean sea-floor age of ~60 Myr may slow the
plates considerably. That is Korenaga's direction, so it should be measured, not assumed.

Separately, the PR promises "the alternative (absolute thresholds) … with its effect". Schedule
that run, for example 2 seeds × 200 Myr with relative classification off, so that the effect is
a number.

**S6. Relative frame for `thermal_weight` and the continental test.** `thermal_weight`
(crust.rs:464–468) fades the oceanic thermal uplift out between `CONTINENTAL_BUOYANCY` (3000 m)
and 35 km continental crust. New ridge crust reaches 3000 m dry at ~1640 °C. That is inside the
plan's allowed 1300–1800 °C range and is reached by `--set thermal.start_temperature` or the
sensitivity values: 1748 °C for 10 TW mantle heat.

Above it, the ridge loses its thermal uplift. The heat loss, which is weighted with
`thermal_weight` (§2), also drops, discontinuously. Apply the same normalisation (M1) in
`thermal_weight` and in `is_continental`, and list both explicitly in §5's table.

The same applies to the subduction-erosion floor (boundaries.rs:119,
`max(thickness.min(OCEANIC_THICKNESS))`). It erodes 23 km hot forearc crust down to 7 km; with
M1 the floor should be the normal ridge thickness of that sample: `H·(1−f_x)·…`, or simply keep
`f_x` and let the floor be `OCEANIC_THICKNESS / (1 − f_x)`-equivalent.

**S7. The crust heat factor ×3.7 gives an implausibly hot continental crust; report it.** With
§6's scaling, normal 35 km felsic crust at t = 0 has a Moho temperature of about 900 °C
(`moho_temperature`, eclogite.rs:247–266):

| term | value |
|---|---|
| surface | 10 °C |
| steady basal term | 1.149 × 0.03 × 35 km / 2.5 ≈ 483 K |
| felsic radiogenic term | ~110 K × 3.7 ≈ 407 K |
| Moho | ≈ 900 °C |

That is well above the wet granite/tonalite solidus (~650–750 °C). The continental surface heat
flow becomes ~150 mW/m², which #265 will expose.

In reality such crust melts and moves its heat production upwards (intracrustal
differentiation), so the felsic layer's `RADIOGENIC_DECAY_SHARE` would shrink. Today only mixed
columns founder, because continental crust is all felsic in the tracer, so the dynamic effect
is limited. Still:

- report the Moho-temperature distribution and the continental heat flow at t = 0 in the
  results;
- state the inconsistency in the PR;
- keep the ablation.

The plan's inventory argument (same atoms, same factor) is self-consistent. The physical gap
is the missing differentiation. This links to §11 (TTG are K-poor).

**S8. Audit the `floor_birth` mixing sites.** About 26 non-test sites in 12 files handle
`floor_birth` (sheet.rs, events.rs, deformation.rs, polarity.rs, topology.rs, weak_zones.rs,
volcanism.rs, dynamics.rs, boundaries.rs, mod.rs, eclogite.rs, crust.rs). Its doc says
"Nothing in the dynamics reads it" (crust.rs:101), so approximate handling (copying a parent,
ignoring a contribution) was harmless until now. The new tracer is read by the classification,
so every site must mix it correctly.

With M1's mass-fraction tracer, follow the `felsic` paths instead (`add_crust_with_carbon`,
`thin_from_below`, `remove_mafic_from_below`, the sheet mixtures). Those were written for a
quantity the dynamics read.

**S9. Other places that assume normal oceanic crust.**

- **activity.rs:383** — rift melt `volume = opening × OCEANIC_THICKNESS × RIFT_MELT_SHARE`.
  Rift melt also grows with `T_p`. Scale it with the same melt factor or say why not (activity
  only).
- **activity.rs:384** — `ridge_crust_thickness(-convergence, 0.0)` (planned) and
  **boundaries.rs:904, 947** (planned).
- **boundaries.rs:828** — the degenerate restart uses `new_oceanic_crust`. Harmless, but use
  the ridge crust of `T_p` for consistency.
- **main.rs:901** — the magmatism log converts the ridge mass to km³ with `OCEANIC_DENSITY`:
  2.6% too high at 2975. Use the step's ridge density or log the mass.
- **volcanism.rs:37** — `PLUME_CRUST_DENSITY = 2950` is now lighter than hot ridge crust
  (2975), although plume melts over a hotter mantle are the most picritic. Optional for now
  (plume crust is deferred), but note the inversion. The eclogite step removes at
  `max(2950, ρ)`, which stays consistent.
- **carbon.rs:44, 404–415** — `NEW_CRUST_AREAL_MASS` and the alteration cap. These are fine:
  they are area-based, and the alteration depth of ≤ 2 km is below any ridge crust thickness.
- **Initial subduction choice and `buoyancy()`** (mod.rs:968ff). All sea floor rises uniformly,
  so the comparison is unaffected.

**S10. Determinism and bookkeeping of the heat loss.**

- Sum the cells in a fixed order: a sequential loop, not a rayon reduction.
- Count surface cells only, the `surface_crust` per mesh cell; hidden or overlapped samples
  must not lose heat.
- Weight by cell area.
- `exp` and `erfc` go through `crate::math`; `sqrt` is exact.
- The MgO inversion is a quadratic (`sqrt` only). Fine.
- Log `T_p` with enough digits for the native vs `--web-math` comparison.

**S11. Evaluation design.** The branch differs from main in five coupled ways:

- the ocean factor;
- the crust (freeboard);
- the classification;
- degassing;
- the eclogite crust heat.

"An ablation … if the first look needs it" will almost certainly be needed. Plan these up
front, at 4 seeds each if cores are short:

- (a) `T_p` fixed at 1550 (`evolve=0`), to separate the evolution from the hot-crust state;
- (b) `thermal.crust_heat_decay=0`;
- (c) the per-melt dilution off;
- (d) absolute classification (S5).

Add diagnostics:

- share of new crust classified oceanic and share of trenches subducting hot crust;
- the model's heat loss at t = 0 against the 37.5 TW reference;
- the Moho temperature distribution (S7);
- the Urey ratio over time;
- the mean sea-floor age, which drives the loss.

The statistics plan is fine: paired per-seed differences and Welch's test for an added batch.

## Optional

- **O1.** GDH1's basal temperature is 1450 °C (plate model, 95 km), not 1350 °C. Scaling with
  `(T_p + 100 − T_s)/(1450 − T_s)` instead of `(T_p − T_s)/(1350 − T_s)` gives 1.138 instead
  of 1.149 at 1550 °C. The difference is negligible, but state which is meant.
- **O2.** A constant `Q_core` is acceptable for 1 Gyr. Physically the CMB flux falls as the
  mantle warms; it could scale with `T_core − T_p`. Mention it.
- **O3.** 80 m/K is linear. McKenzie & Bickle's curve is convex, so the linear slope
  underestimates the thickness at the hot end. 23 km at 1550 °C lies within the commonly quoted
  20–30 km (van Thienen et al. 2004; Sizova et al. 2010). Fine for step 1.
- **O4.** The isostatic `MANTLE_DENSITY` stays 3300 while `eclogite::mantle_density` uses the
  hot value. This is consistent for uniform heating, since relative elevations are unchanged.
  One sentence in the notes avoids the question.
- **O5.** §2 says "logged every step" and §8 says "every snapshot". Pick one. Every snapshot
  plus the statistics fields seems enough.
- **O6.** The UI row is fine under the UI guidelines: output only, shared egui panel, no new
  touch targets. Make sure the row wraps on narrow screens like the day-length row.

## Summary of what I would change in the plan

1. §5: replace the temperature tracer and fixed subtraction with a hot-excess mass-fraction
   tracer, mixed like `felsic`. Apply it also in `thermal_weight`, `is_continental` and the
   subduction-erosion floor (M1, S6, S8).
2. §3/§9: define the exact main-equivalent switch set: decay off, density exactly 2900 at
   excess ≤ 0, conditional hashing of `T_p`, and today's ocean (M2).
3. §6: wedge carbon per subducted sample via the tracer. State the per-area ridge CO₂ as a
   range with an ablation (S1, S2).
4. §4/§7: add the signed table of omitted freeboard effects. Reframe the ocean decision around
   the water inventory, with land as the result (S3, S4).
5. §10 → step 1: the slab neutral-buoyancy age from the tracer, as a planned variant. Schedule
   the absolute-threshold run (S5).
6. Evaluation: planned ablations and the extra diagnostics, including Moho temperatures and the
   heat loss at t = 0 (S7, S11).
