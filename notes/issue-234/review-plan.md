# #234 plan review (independent)

I reviewed [plan.md](plan.md) against the code at `39a4eeb` in this worktree (`src/carbon.rs`,
`src/planet.rs`, `src/tectonics/{crust,boundaries,sheet,topology,mod}.rs`). This was a read-only
review: I did not build or run anything. The standard is physical plausibility for an Earth-like
planet, and grid effects at ~110 km are accepted.

**Verdict:** the approach is sound and I recommend it. Carrying the carbon of the altered crust
per sample removes the phantom source by construction. The weighting by
`exp(−age/τ)` reproduces the law's `U` per kg in steady state (I checked the integral:
`Σw = Rτ`, and crust of age `a` holds `U(1−e^{−a/τ})`). Storing the tracer as a concentration
(mol/kg of crystalline crust) is the right choice: every `..*crust` copy in the code either
scales the thickness (`sheet.rs:491` `scaled`, `crust.rs:513` `basement`) or is a read-only
view. That means none of them duplicates carbon. I found no non-test path that clones a sample
into two live slots. Gap fills that "show the adjacent sample" reuse an `Ownership` and do not
copy the crust (`boundaries.rs:694`, `:817`, `heal_gap` → `return parent`).

There are two major points and several minor ones.

---

## Major

### M1. The initial sea floor and the hold use different per-kg contents. "Most subducts during the ramp-up" is not guaranteed.

Plan §2c sets `c = U₀(1−e^{−age/τ})` with `U₀ = U(φ=1)` and calls it "the law the hold uses".
The hold does not use it, though. While the CO₂ is held, the burial is the degassing split in the
sinks' proportion (`carbon.rs:900-907`), and §2b places exactly that `F`. Take a steady hold with
`s = S₁/(L₁+S₁)` (sinks at φ = 1). The degassing then includes the altered return
`r·F` (r = slab_return), so `F = D·s/(1 − r·s)` per step.

The calibration of §2e solves `L(φ) + (1−r)S(φ) = D`. If both sinks scale ≈ linearly with φ,
this gives `S(φ) = D·s/(1 − r·s)`. That is the same per-kg uptake. So **crust made during the
hold already carries the post-calibration content**, and only the initial crust carries
`U(φ=1) ≈ U(φ)/φ` (φ = 1.15–1.87 in #200).

The ramp-up can end after only 30 Myr (`ramp_up.rs:64`, `min_duration`), and it ends at
150 Myr at the latest. The plan's §1 says the generated ocean takes ~150–200 Myr to subduct, so
a large part of the initial crust is often still on the sea floor when the CO₂ starts to follow
the cycle. For the rest of its life the arc return is short by `(1 − 1/φ)·r·S`, roughly
8–23% of the seafloor sink. That gives a slow net CO₂ drawdown during the first ~100 Myr of the
active cycle. #196 did not have this transient, because `slab_carbon` jumped straight to the
calibrated uptake (`carbon.rs:722`).

**Fix (cheap):** initialise the initial crust with the hold's own per-kg rate rather than
`U(φ=1)`: `U₀ = D_tect·s / ((1 − r·s)·R)`, using the first step's tectonic degassing, sink split
and ridge production. Either run the first `carbon.step` first and then place the initial
tracer and that step's `F`, or compute the split before the step. In steady state the initial
crust then matches both the hold deposits and the calibrated uptake. Keep a caveat line, and
report in the results the arc altered return just before and after the end of the hold.

A smaller related point: the plan places the initial carbon "at the first carbon step". The
first tectonic step has already run by then (`planet.rs:1283ff` runs after the substeps), so
crust subducted in step 1 is counted with zero carbon. That is negligible, but the plan should
say so. Alternatively, initialise right after `Planet::new` if a bottom-water temperature is
available there.

### M2. `lost` is a residual that mixes physically different paths and books all of them into the mantle. Erosion of AOC-bearing crust is the main one, and it should go back to the surface.

§3 defines `lost = initial + deposited − subducted − inventory` and puts all of it into the
mantle. The paths that remove tracer without being subduction are listed below.

| Path | Where | Physically goes to |
|---|---|---|
| Erosion of crystalline crust (`thin_from_top`) | `mod.rs:751-776` `apply_surface_change` | weathering → dissolved load → carbonate (exogenic) |
| Thickness cap in `add_crust` (`thin_from_below`) | `crust.rs:461`; via arcs/collisions `boundaries.rs:1125,1165`, crustal flow `:303`, burial metamorphism `mod.rs:1827`, plumes `volcanism.rs:369` | lower crust / mantle (delamination) |
| Collision / shortening crust that finds no room | `boundaries.rs:1097` (`total_weight <= 0 → continue` drops the whole addition), `:1156-1173` (remaining after the spill is dropped) | (model loss) |
| Hidden sample overwritten by new sea floor | `boundaries.rs:835-837` (`replaced` mass, `Some(new_oceanic_crust)` replaces an existing hidden sample) | (model loss) |
| Hidden crust of removed plates | `topology.rs:429-460` (`Term::RemovedPlates`) | (model loss) |
| Degenerate restart | `boundaries.rs:721` | (model loss) |

Erosion is not rare for this tracer, even though oceanic crust is rarely above sea level. AOC
carbon gets into crust that does erode by several routes:

- diffuse shortening stacks oceanic crust with its carbon (`boundaries.rs:478-491`);
- an intra-oceanic upper plate turns transitional under arc additions and keeps its mol;
- overridden upper-plate arc crust is stacked in collisions (`boundaries.rs:420-430`, `:523`);
- crustal flow then moves it into orogens.

Booking that erosion into the mantle sends carbonate carbon the wrong way. In #200, eroded
sediment carbonate goes back as `recycled` carbonate (`planet.rs:1205`, `precipitate_carbonate`).

**Recommendation:**

1. Count the tracer removed by `apply_surface_change` and give it to `recycled`, as CaCO₃ mass
   = mol × `CARBONATE_MOLAR_MASS`. `apply_surface_change` already has a `carbonate` accumulator
   for this.
2. Count the cap/delamination removals explicitly, into the mantle.
3. Leave only the model losses in `lost` (dropped additions, overwritten samples, removed plates).
4. Report all three separately. "Expected ≪ 1%" then becomes checkable per path, and a negative
   `lost` keeps its meaning as the carbon-creation alarm.

---

## Minor

### m1. Collision additions must carry carbon as mol, not the loser's concentration (risk of creating carbon).

The collision `CrustAddition` (`boundaries.rs:520-536`) has
`thickness = loser.thickness + (sediment − co2)/ρ_meta` and `density = mass/thickness`, where
`mass` includes the metamorphosed sediment. If `CrustAddition::carbon` is the loser's
concentration and is mixed in `add_crust` by `fitting · addition.density`, the stacked carbon is
scaled up by `(crystalline + sediment)/crystalline`. That **creates** carbon.

Define it as `loser.altered · loser.thickness · loser.density / (thickness · density)`, which is
the concentration per kg of the addition, or carry mol/m² and scale by `fitting/thickness`. The
shortening addition (`:478-491`) has the loser's own thickness and density, so it is fine with
the concentration. Add a unit test: a collision of an AOC-bearing sample that carries sediment
must conserve mol.

### m2. Do not clamp the tracer.

`Mixture::crust` clamps `felsic` and `metasediment` to [0, 1] and caps metasediment at felsic
(`sheet.rs:464-474`), and `set_metasediment_mass` clamps too (`crust.rs:482-489`). The carbon
tracer must not be clamped, for example to the law's cap of 0.26 mol/kg. A clamp would destroy
carbon silently. Log the maximum as planned instead.

### m3. Count the subducted carbon from the same copy that is deleted.

Subduction deletes the stored sample (`boundaries.rs:412-414`) and books it from
`contact.loser_crust`, a copy taken at matching (`:372-391`) in the same pass. Nothing modifies
the sample in between, so the two are identical today. Count `subducted_altered` in the same
`else` branch (`:537ff`) and once per consumed sample (the `state` guard at `:406-410`). Do not
count it per contact, because a sample can be the loser at several cells. Only the first
contact consumes it.

### m4. The crustal flow tuple and the sheet sites need an explicit list in the implementation.

Crustal flow carries `(density, felsic, metasediment, floor)` in a tuple
(`boundaries.rs:253-310`). The carbon needs a sixth component: `flow.5 += scaled·density·carbon`,
and the outgoing side keeps its concentration through `crust.thickness -= outgoing`.

In the sheet, besides `Mixture`, `move_fronts` uses `scaled()` for grown fronts
(`sheet.rs:1797-1807`) and `Mixture` for vacated cells (`:1779-1795`). Both conserve carbon once
`Mixture` carries it.

`spread_crust` and `add_crystalline` (`topology.rs:51-134`) are fine once `add_crystalline`
mixes the tracer.

The plan's §2a list is complete apart from `spread_crust` (it names only `add_crystalline`) and
the `move_fronts` paths. Name them for the implementer.

### m5. `heal_gap` gives new samples the youngest neighbour's birth.

`heal_gap` sets `birth = max(neighbour birth)` (`boundaries.rs:1597`). Healed samples next to a
ridge therefore look as young as the youngest neighbour and get a larger `exp(−age/τ)` weight.
The `Mixture` heat-weighted birth (`sheet.rs:451-456`) also shifts ages a little. Both are
sub-grid effects with a small, accepted impact. Mention them as a caveat only.

### m6. Bit-identity with #227 when the switch is off.

This is achievable. The tracer is never read by tectonics or climate, the extra fields don't
change float operations on the existing fields, and `state_hash` (`planet.rs:900-933`) can gate
the tracer like `cohort.carbonate`. Keep the off path of `CarbonCycle::step` literally
unchanged:

- no `+ 0.0 · release` terms inside the existing sums: an added `+0.0` is exact for finite
  values, but reordering a sum is not;
- the old `calibrate` net-sink expression (`carbon.rs:977-980`);
- the old `slab_carbon` update (`:926-930`).

Verify it with a short headless run of #227's head against this branch with the switch off,
comparing the logged state hashes (single seed, a few steps, `--web-math` optional), before the
`runs` sweep. A unit test on its own cannot show identity with #227.

### m7. φ calibration (§2e).

`net sinks = land + (1−r)·seafloor` is the right steady-state closure. It drops the old
implicit assumption that transitional crust carries `U`. The return during the calibration
window is the buffer release of the initial crust and the hold crust, not `r·S(φ)`. That is fine
for the calibration, because `tectonic_degassing` excludes it. M1 removes the post-hold mismatch
as well. Note that with the modern preset φ is clamped at 3 (#200 results), so the closure does
not hold there anyway.

### m8. Physics references.

τ_alt = 10 Myr is consistent with dated vein carbonates, which formed mostly within the first
~10–20 Myr (Coogan & Gillis 2018; Coogan et al. 2016 U–Pb on vein carbonates; Gillis & Coogan
2011). Alt & Teagle (1999) found higher CO₂ in some old crust (Site 801), which allows a longer
tail. The result is insensitive to this: most crust subducts at ages ≫ 20 Myr, so τ only
matters for young subducting crust. One line in the plan saying so would be enough.

slab_return = 0.5 is a fair reading of Kelemen & Manning (2015): input 40–66 Mt C/yr, arc +
forearc output 18–43 Mt C/yr, most of the rest stored in the forearc and the overriding
lithosphere. Kerrick & Connolly (2001) show that AOC by itself devolatilises less than sediment
under subarc conditions. Using one `slab_return` for AOC and `slab_carbonate_return` for
sediment, both 0.5, is defensible. Keeping them as separate parameters, as planned, leaves room
to lower the AOC share later.

The H₂/sulfate coupling (§2f) is correct to leave unchanged: recycled carbonate CO₂ does not
bring mantle reduced gases or sulfur.

### m9. Placement details.

- Use the sample-level elevation (`sample_surface_elevations`, `mod.rs:1722`) for "below sea
  level", so a sample shown at several cells is judged once and deterministically.
- In the fallback (no weighted candidate), say what happens if there is no shown sample with
  mass at all. Book `F` as `lost` rather than dropping it, so that `deposited` still equals
  `seafloor_burial · years`.
- With `--no-carbon-cycle`, the cycle is inactive and `F` is still the degassing split
  (`carbon.rs:903-907`), so placement goes on. State that this is intended.

### m10. Determinism.

The plan is fine here. Sum Σw and the inventory in `sample_ids` / plate-local order. The
`thinning` map in `erode_overriding_samples` is already sorted before use (`boundaries.rs:103-104`).
Use `crate::math::exp` for the weights.

---

## Simpler alternative (for the record)

The minimal fix keeps the booked reservoir `C` but makes the return first-order in it:
`subducted = C · (subducted oceanic crust mass / oceanic crust mass)`, with `C` seeded with the
initial sea floor's content. That is exactly conserving and never negative, and it is ~50 lines
instead of ~15 tracer sites. It loses the age structure: young crust that subducts carries the
mean content, so the return is slightly too high. It also needs the oceanic/transitional split
of `R_sub`.

The plan's per-sample tracer is more physical and is the base #233's `marble` needs. If #233 is
coming, I prefer the plan. Otherwise the reservoir variant is a valid fallback.
