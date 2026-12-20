# True polar wander (#219): research

Scope: the physics of true polar wander (TPW) with citations, what the model has to drive it, and
what an offline estimate from the model's own mantle says about its size. The implementation
plan is in [plan.md](plan.md). Numbers for Earth are orientation for an Earth-like planet, not
targets.

Sources I read in full for this note: Cambiotti, Ricard & Sabadini (2011), Tsai & Stevenson
(2007), Chan et al. (2014), Raub, Kirschvink & Evans (2007). Everything else is cited from
memory of the literature and from these papers' own summaries; those citations are marked †
and should be treated as pointers, not as checked numbers.

## 1. Summary

- TPW is a rigid rotation of the whole solid planet relative to its spin axis. The spin axis
  follows the axis of largest **non-hydrostatic** moment of inertia: the inertia left after the
  rotational bulge is taken out. The bulge itself does not stabilise anything in the long run,
  because it relaxes to wherever the axis is. It only delays the motion.
- The inertia that counts is that of the mantle's density anomalies **together with the
  boundary deflections they cause** (dynamic topography at the surface and at the core–mantle
  boundary). The sum is small and can have either sign. For Earth-like viscosity profiles the
  degree-2 response to a dense body is **negative through most of the mantle**: a slab
  graveyard is a geoid low and moves to the **pole**; regions without slabs (and hot
  upwellings) are geoid highs and move to the equator. This differs from the wording of the
  issue ("rings of subduction zones are geoid highs, which TPW turns towards the equator"):
  that holds for upper-mantle slabs at degrees 4–9, not for the degree-2 sum (section 3).
  The outcome is still the Earth-like one: the girdle of past subduction passes through the
  poles, and a supercontinent surrounded by subduction sits on the equator, as does the ocean
  hemisphere opposite to it.
- Rate: the pole chases the maximum-inertia axis with a relaxation time
  `T_i = T · (C − A)_hydrostatic / (C_3 − C_i)`, where `T ≈ 30 kyr` is the bulge's viscous
  readjustment time and the ratio is ~100 for Earth, so `T_i ≈ 3 Myr` (Cambiotti et al. 2011).
  The speed limit is `(C_3 − C_i) / (2 T (C − A))`, 2.4°/Myr for Tsai & Stevenson's nominal
  values. Typical rates are 0.1–1°/Myr, set by how fast the mantle's density structure changes.
- The model has the main driver: the mass of sunken slabs in four depth stages down to the
  core–mantle boundary, and a propagator code for the viscous response. It has no deep
  thermochemical piles (LLSVPs) and no lateral mantle temperature; section 6 says what that
  costs.
- Offline estimate from 8 model runs of 1000 Myr (section 7): the model's slabs give
  non-hydrostatic inertia differences of 0.8–1.5 and 0.3–0.7 × 10⁻⁵ M a² (Earth: 1.48 and
  0.78), a mean TPW rate of 0.2–0.4°/Myr with peaks of 1–5°/Myr, 40–90° of net wander per
  Gyr and excursions of 50–90° within 100 Myr. Plume heads and the lithosphere add < 3%.

## 2. Why a planet reorients

A freely rotating body with internal dissipation ends up spinning about its axis of largest
moment of inertia (Gold 1955†). For a planet that can flow, the equatorial bulge is itself a
response to the rotation and follows the axis. Goldreich & Toomre (1969†) concluded that only
the non-hydrostatic part of the inertia tensor decides where the axis sits in the body, and
that slow changes of the mantle's density move the pole by large angles ("the beetle on the
sphere" of Gold). Angular momentum is conserved: the spin axis stays fixed in space and the
solid planet turns under it.

In the frame of the solid planet, with spin direction `n`, the condition is that `n` is the
eigenvector with the largest eigenvalue of `B + C` (Munk & MacDonald 1960†; Cambiotti et al.
2011, eq. 7), where `C` is the inertia tensor of mantle convection and `B` that of the
rotational bulge.

### 2.1 The bulge and its delay

On Myr time scales the bulge is that of a fluid planet plus a small delay (the "quasi-fluid"
approximation, Ricard, Spada & Sabadini 1993a†; Spada et al. 1992†). Cambiotti et al. (2011,
eq. 8, A.1–A.3):

```
B = β ω² [ (n⊗n − 1/3) − T (n⊗v + v⊗n) ],      β = k_f a⁵ / (3G),      v = dn/dt
```

- `β ω²` is the difference between the polar and the equatorial moment of inertia of the
  hydrostatic bulge: `1.0712 × 10⁻³ M a²` for Earth today (Chambat et al. 2010†, quoted by
  Cambiotti et al., eq. 11), which corresponds to a fluid Love number `k_f ≈ 0.93`. It scales
  with `ω²`: at a 13.2 h day (the model's epoch 0, #255) it is 3.3 times larger.
- `T` is the time the bulge needs to readjust. It follows from the viscosity profile and is
  proportional to the viscosity: 1–100 kyr over the plausible range (Ricard et al. 1993a†);
  **30 kyr** for an upper-mantle viscosity of 10²¹ Pa s with a lower mantle 30 times and a
  lithosphere 10 times more viscous; 100 kyr for 3.3 × 10²¹ Pa s (Cambiotti et al. 2011,
  section 4). Tsai & Stevenson (2007, eq. 18) imply 36 kyr for a mean mantle viscosity of
  3 × 10²² Pa s. Fitting today's pole motion with the tomographic inertia tensor alone would
  need 13 kyr (Cambiotti et al., section 5); glacial rebound explains part of that motion.

Putting `B` into the eigenvector condition gives the equation of motion used in the plan
(the nonlinear form behind Cambiotti et al.'s linearised eq. 9–10; it is Ricard et al. 1993a's
eq. 10 and Steinberger & O'Connell 1997's† eq. 3 solved for the velocity):

```
dn/dt = [ C n − (n·C n) n ] / (T β ω²)
```

Check against the sources: for `n` close to the maximum-inertia axis `e₃`, the component of
`n` along `e_i` decays with `T_i = T β ω² / (C₃ − C_i)` (Cambiotti eq. 10). For `n` at an
angle `θ` from `e₃` in the plane of `e_i`, the speed is `(C₃ − C_i) sin θ cos θ / (T β ω²)`,
largest at 45°: `(C₃ − C_i) / (2 T β ω²)`, which is Tsai & Stevenson's eq. 18.

For Earth the non-hydrostatic differences are `C₃ − C₁ ≈ 1.48 × 10⁻⁵ M a²` and
`C₃ − C₂ ≈ 0.78 × 10⁻⁵ M a²` (Chambat & Valette 2001†, quoted in Cambiotti eq. 12): about
1/100 of the bulge. So `T_i ≈ 2–4 Myr` for `T = 30 kyr` and 7–14 Myr for 100 kyr. Three
consequences (Cambiotti et al. 2011; Tsai & Stevenson 2007):

1. The pole lags the maximum-inertia axis by `T_i ×` (the axis' speed): 0.8° on average over
   the last 100 Myr and 3.4° today for `T = 30 kyr` in their slab model.
2. TPW is a low-pass filter. Changes of the inertia tensor faster than `T_i` are smoothed;
   their present-day rate drops from 1.24 to 0.85°/Myr (30 kyr) and 0.55°/Myr (100 kyr).
3. There is a speed limit. With `δC / (C − A) = 0.003` and a mean viscosity of 3 × 10²² Pa s,
   Tsai & Stevenson get at most 2.4°/Myr (27 cm/yr), held only in the middle of an event; at
   most 8° in 10 Myr and 61° in 100 Myr for a sinusoidal forcing.

### 2.2 Remnant bulge of an elastic lithosphere

An unbroken elastic lithosphere that formed around an earlier bulge keeps part of that shape
when the pole moves. This "remnant bulge" pulls the pole back and limits TPW to a finite
equilibrium angle (Willemann 1984†; Matsuyama et al. 2006†; time-dependent theory in Chan et
al. 2014). It matters on one-plate planets: Mars, with an elastic lithosphere of several
hundred km, the Moon, icy moons.

On a planet with plate tectonics the lithosphere is broken into plates with weak boundaries.
Finite-element models give an effective elastic thickness for rotational stability more than
ten times smaller than the mean plate thickness, below ~10 km (Creveling et al. 2012†, as
summarised by Chan et al. 2014, who use 15 km as a generous upper case). Tsai & Stevenson
(2007, §3) make the same point: the fragmented lithosphere lets great circles change length
by the 0.3% that a reorientation needs. **For an Earth-like planet with plates the remnant
bulge is small; the plan leaves it out** and says so. Creveling et al. propose two ways to get
the oscillatory (there-and-back) TPW that some records suggest: this weak elastic term, or a
stable excess ellipticity from a long-lived mantle structure such as the two LLSVPs. The
second is a property of the convective inertia tensor itself (section 6).

### 2.3 Inertial interchange

If the two largest principal moments of `C` approach each other and cross, the
maximum-inertia axis jumps by 90° about the minimum axis: "inertial interchange" TPW
(IITPW; Kirschvink et al. 1997†; Evans 1998†, 2003†). The equation of motion above needs no
special case for it. Near the crossing `C₃ − C₂ → 0`, so `T_i → ∞`: the drive vanishes just
when the target jumps, and the pole only speeds up as the gap reopens. Tsai & Stevenson
conclude that IITPW "does not have a different character than TPW": same driver, same brake,
same speed limit, just a potentially larger total angle. Rose & Buffett (2017†) find the same
in convection models and expect such events to have been more frequent in a hotter, less
viscous mantle.

A planet whose intermediate and largest moments stay close (a prolate non-hydrostatic figure,
e.g. two antipodal upwellings on the equator) lets the pole swing easily along the great
circle perpendicular to the minimum axis. This is the proposed setting of Earth's TPW about an
equatorial axis through the LLSVPs (Evans 2003†; Steinberger & Torsvik 2008†, 2010†).

## 3. The inertia tensor of a convecting mantle

### 3.1 Mass anomalies and their compensation

A point mass `m` at radius `r` and direction `r̂` adds `m r² (1 − r̂⊗r̂)` to the inertia tensor.
Only the trace-free part matters for the axis: `−m r² (r̂⊗r̂ − 1/3)`. It is equivalent to the
degree-2 gravity coefficients (MacCullagh's formula): the inertia tensor is the degree-2
geoid.

In a viscous mantle a dense body drives flow that pushes the surface and the core–mantle
boundary (CMB) down. These deflections are mass deficits that nearly cancel the body's own
attraction (Pekeris 1935†; Hager 1984†; Richards & Hager 1984†; Ricard, Fleitout & Froidevaux
1984†). The net effect per unit mass is the **geoid kernel**

```
G_l(r) = (r/a)^l − K_s,l(r) − K_c,l(r) (r_c/a)^l
```

with `K_s` and `K_c` the shares of the body's weight carried by the surface and the CMB. The
effective inertia of the body is `−G_2(r) m a² (r̂⊗r̂ − 1/3)`. `G` vanishes for a body at the
surface (fully compensated by its own topography) and at the CMB. In between it is a
difference of nearly equal terms, typically within ±0.3, and its sign depends on the
viscosity profile:

- uniform viscosity: negative everywhere. A dense body is a geoid **low**, because the
  boundary deflections outweigh it;
- viscosity increasing with depth: the surface deflects less, and `G` turns positive in the
  upper part of the mantle. Hager (1984†) needed a lower mantle ≥ 30 times more viscous for
  slabs to show as geoid highs at degrees 4–9, as observed;
- a stiff lid acts the other way (more surface deflection, more negative `G`).

The same holds for hot, light bodies with the opposite sign.

**Isostatically compensated surface loads** (continents, mountain belts, sediment, ice sheets
after rebound, the thermal subsidence of the sea floor) have `G = 0` to first order: this is
why "the continents themselves contribute almost nothing". What remains is the dipole moment
of the column: a geoid height `N = −(2πG/g) ∫ Δρ(z) z dz` (Ockendon & Turcotte 1977†; Haxby &
Turcotte 1978†), about +6 m for continents and up to +10 m for young sea floor relative to
old ocean basins, against degree-2 mantle signals of ±50–100 m.

### 3.2 Degree-2 kernels for the model's mantle

`src/tectonics/kernels.rs` computes `K_s` with the propagator method of Hager & O'Connell
(1981), for the layers in `MantleParams::viscosity_layers` (lithosphere ×100 to 100 km,
asthenosphere ×0.1 to 300 km, upper mantle 1, lower mantle ×30). I reproduced the method in a
script, added the CMB share and self-gravitation (the boundaries deflect relative to the
perturbed equipotentials; exact for a mantle of uniform density), and evaluated degree 2
(`diag/kernels2.py` in the task directory, copied to [diag/](diag/) in this folder).

Gravity is constant with depth, as in the propagator. Check: the self-gravitating kernel for
uniform viscosity has its minimum of −0.37 in the mid-mantle, as in the classical figures
(Hager & Clayton 1989†: about −0.35 to −0.4).

Geoid kernel `G_2` (self-gravitating) by depth:

| depth (km) | uniform | model layers | lid ×10, lower mantle ×30 (Ricard et al. 1993b†, Cambiotti et al. 2011) | no lid, lower mantle ×30 |
|---:|---:|---:|---:|---:|
| 150 | −0.06 | −0.05 | +0.01 | +0.03 |
| 400 | −0.16 | −0.05 | +0.04 | +0.08 |
| 660 | −0.24 | −0.08 | +0.02 | +0.07 |
| 1000 | −0.32 | −0.16 | −0.07 | −0.03 |
| 1500 | −0.37 | −0.24 | −0.16 | −0.13 |
| 2000 | −0.34 | −0.25 | −0.19 | −0.16 |
| 2500 | −0.21 | −0.16 | −0.13 | −0.12 |

Means over the model's four slab stages, including the decrease of the slab's excess mass with
the thermal expansivity (as `stage_kernels` does):

| stage | 100–660 km | 660–1200 km | 1200–2000 km | 2000–2891 km |
|---|---:|---:|---:|---:|
| model layers | −0.040 | −0.084 | −0.110 | −0.060 |
| lid ×10, lower mantle ×30 | +0.026 | −0.029 | −0.076 | −0.048 |
| model layers, lower mantle ×100 | +0.087 | +0.059 | −0.025 | −0.032 |
| model layers, no self-gravitation | −0.020 | −0.043 | −0.060 | −0.032 |

What this says:

- **Slabs are net geoid lows at degree 2** for lower mantles 10–50 times more viscous than
  the upper mantle. At ×100 the upper two stages turn positive and the mass-weighted sum
  nearly cancels: the direction of TPW would then depend on where in the mantle the slabs
  are. The model's ×30 is the classical value, well inside the robust range. Three quarters of the slab mass sits in the lower mantle (residence 186 of 199 Myr),
  where the kernel is negative for all of them. The upper-mantle stage is positive only
  without the stiff lid, and it holds 7% of the mass.
- So TPW moves the regions where slabs have sunk towards the **poles**, and the regions
  without slabs towards the equator. This matches Earth: its degree-2 geoid is low along the
  girdle of Mesozoic–Cenozoic subduction (through the Americas, Antarctica, the Indian Ocean
  and eastern Asia), which contains the poles, and high over Africa and the Pacific
  (Chase & Sprowl 1983†; Richards & Engebretson 1992†; Ricard et al. 1993b†; Steinberger &
  Torsvik 2010†).
- The magnitude depends on the profile by a factor ~2, and self-gravitation almost doubles
  it. The plan therefore includes self-gravitation and uses the model's own
  `viscosity_layers`, so that the geoid and the dynamic topography come from one mantle.
- The stiff lid of the model's profile (×100, treated as a continuous shell) is the least
  Earth-like part for this purpose: real plates move, which acts more like a free surface.
  It makes the upper-mantle kernel negative instead of slightly positive. Because the upper
  stage holds so little mass, this does not change the direction of the result.

### 3.3 Slabs explain most of the tensor

Ricard et al. (1993b†) and Richards et al. (1997†) inject slabs into the mantle from plate
reconstructions, let them sink (4.4 times slower in the lower mantle), and obtain the observed
geoid at degrees 2–3 and the right order of TPW; "the slabs by themselves explain most of the
geoid, which suggests that the LLSVPs should not affect significantly the inertia tensor"
(Cambiotti et al. 2011, section 3). The model's `MantleFlow` is the same kind of kinematic slab
model (sinking at ~5 cm/yr in the upper and ~1.2 cm/yr in the lower mantle, van der Meer et
al. 2010†). Richards et al. (1997†) attribute Earth's rotational stability to the slow change
of this pattern: subduction zones stay in place for 100 Myr and more.

Steinberger & Torsvik (2010†) take the other view: the two LLSVPs give a stable prolate
contribution with its long axis on the equator, the slabs add a changing part, and the pole
moves along the great circle between the LLSVPs as the slab pattern changes. Both views give
the same picture for the model: the slab term is the part that changes and it is modelled; a
stable deep term is missing (section 6).

## 4. Observed rates and amplitudes

For orientation; an Earth-like planet should fall in this range, not match it.

| interval | amount | rate | status | source |
|---|---|---|---|---|
| today (geodetic) | – | 0.925 ± 0.022°/Myr towards 75°W | measured; about half is glacial rebound | McCarthy & Luzum 1996†, in Cambiotti et al. 2011 |
| last 100 Myr, slab model | 4–9° since the early Tertiary | mean 0.5–1.5°/Myr, lag 1–3° | model that fits palaeomagnetic data roughly | Cambiotti et al. 2011; Besse & Courtillot 2002† |
| last ~120 Myr, hotspot and palaeomagnetic frames | – | 0.1–1°/Myr | accepted | Doubrovine et al. 2012† |
| 250–100 Ma | four episodes of ~10–20° each about an equatorial axis near 0°N, 11°E, back and forth; net ≈ 0 | 0.45–0.8°/Myr | widely used | Steinberger & Torsvik 2008†; Torsvik et al. 2012† |
| Late Jurassic "monster shift" | ~30° in ~15 Myr | 1.5–2°/Myr | debated | Kent & Irving 2010†; Kent et al. 2015† |
| Late Cretaceous (~84 Ma) | ~12° there and back | ~3°/Myr | debated | Mitchell et al. 2021† |
| ~800 Ma (Bitter Springs) | > 50° there and back, two events ~10 Myr apart | several °/Myr | proposed | Maloof et al. 2006†, in Raub et al. 2007 |
| Ediacaran–Cambrian | up to 90° in ~15 Myr (IITPW), or several fast oscillations | ≥ 6°/Myr | proposed; a weak or non-dipolar magnetic field is an alternative | Kirschvink et al. 1997†; Evans 1998†; Mitchell et al. 2011†; Abrajevitch & Van der Voo 2010† |

Theory allows the upper rows easily. The fastest claims exceed Tsai & Stevenson's nominal
limit of 2.4°/Myr and need a mean mantle viscosity ≤ ~10²² Pa s or larger inertia changes
(they estimate 2 × 10²² Pa s for a 70° event in 60 Myr). Over Earth's history TPW and plate
motion have contributed comparable amounts to the motion of continents relative to the pole,
with plate motion faster over short and TPW over long times (Tsai & Stevenson 2007, abstract).

## 5. Effects

- **Palaeolatitude.** Every point moves on a small circle about the TPW axis, which lies on
  the equator. Points 90° from that axis change latitude by the full angle; points near it
  only turn in place. The relative positions of the plates are unchanged.
- **Climate.** A continent carried from 60° to 30° crosses from the westerlies into the
  subtropical dry belt in tens of Myr. Ice sheets need land near a pole; TPW can supply or
  remove it. Silicate weathering depends on temperature and runoff, so the latitude of land
  feeds back on CO₂ (#196); Raub et al. (2007) review proposed links to carbon-isotope
  excursions.
- **Supercontinents.** A supercontinent ringed by subduction, and the ocean opposite to it,
  are the slab-free regions; TPW puts both on the equator (Anderson 1982†; Evans 2003†: why
  Pangaea and Rodinia were largely equatorial). With the kernels above this follows from the
  slab girdle alone, without the heating under the supercontinent, which adds to it.
- **Sea level.** While the pole moves, the solid bulge lags the ocean's by `T × rate`, which
  raises sea level in two opposite quadrants and lowers it in the other two (Mound &
  Mitrovica 1998†). For `T = 30 kyr` and 1°/Myr the lag is 0.03°, i.e. ~10 m of the 21 km
  bulge. Out of scope: the model has no ellipsoidal figure.
- **Length of day and tectonics.** None to first order. The spin rate changes by `δC/C` ~
  10⁻⁵. The strain of moving the bulge through the plates is 0.3%; it has been proposed to
  affect stress and volcanism, but that is speculative and not modelled.

## 6. What the model has, and what it lacks

| contribution | Earth | in the model | plan |
|---|---|---|---|
| sunken slabs, upper and lower mantle | the main changing term | **yes**: `MantleFlow::slab_mass`, kg of excess mass per cell of a 2562-cell grid in four depth stages (100–660, 660–1200, 1200–2000, 2000–2891 km), fed by the trenches, mass-conserving, with the excess mass following the thermal expansivity | use, with degree-2 geoid kernels from the same propagator |
| slabs resting on the CMB | none (`G = 0` there) | mass leaving the last stage is dropped | nothing needed |
| return flow, passive upwelling | part of the degree-2 highs | implicit: only the trace-free part of the tensor matters, so "no slabs here" is a relative high | nothing needed |
| plume heads below the lithosphere | small swells | yes: swell height and width per plume | include (tiny; see section 7) or leave out |
| plume conduits, thermochemical piles (LLSVPs), their long-lived degree-2 shape | a stable prolate term; debated size | **no**. Plumes are points placed far from recent downwellings; nothing persists | not in this issue; see below |
| hot mantle under a supercontinent (insulation) | adds to the high over a supercontinent | **no**: the mantle temperature is one global number (`thermal::MantleThermal`) | later, with #215-type lateral temperature |
| phase boundaries at 410/660 km | changes the upper-mantle kernel by tens of % | no | accepted |
| lateral viscosity (weak plate boundaries, slabs as stress guides) | changes kernels, mainly in the upper mantle | no; the lid is a uniform ×100 shell | accepted; see 3.2 |
| lithosphere and crust (isostatic) | ~10% of the mantle term | columns are isostatic by construction; their dipole moment is not computed | optional second step (plan, step 8); estimate in section 7 |
| ice sheets, sediment loads | small on Myr scales | isostatic by construction | none |
| remnant bulge | small with plates | none | none |
| absolute mantle viscosity | sets `T` | **no absolute value** for the convecting mantle. The basal drag (10¹⁵ Pa s/m) corresponds to 10²⁰ Pa s over 100 km of asthenosphere, i.e. 10²¹ Pa s for the upper-mantle reference of `viscosity_layers`; the temperature dependence exists (`lithosphere::Coupling::viscosity`, Arrhenius with 300 kJ/mol about 1350 °C) | `T = 30 kyr` at 10²¹ Pa s, scaled with the existing viscosity factor |

**Is the mantle too crude?** For the direction and the typical rate of TPW, no: the model has
the same ingredients as the slab models that reproduce Earth's degree-2 geoid and TPW
(section 3.3). Three limits should be stated plainly:

1. **No stable deep structure.** Without LLSVP-like piles, the model's non-hydrostatic figure
   is whatever the last ~200 Myr of subduction left. Its largest and intermediate moments can
   cross more freely than Earth's probably do, so inertial-interchange episodes may be more
   frequent, and the long-term "memory" of the TPW axis is missing. This is a plausible
   Earth-like planet (it is Richards et al.'s 1997 Earth), but the outcome may wander more
   than Earth has since the Mesozoic.
2. **The kernel is a small difference.** Its size is uncertain by a factor ~2 with the
   profile; so is the rate at which the pole follows. The direction (slabs to the poles) is
   robust.
3. **Slabs sink vertically and never move sideways**, and the mass is binned on a ~7° grid.
   Fine for degree 2.

To do better, the model would need a lower-mantle temperature or composition field that
persists and is shaped by the slabs (piles swept together away from downwellings, plumes
rising from their edges). That is a separate, larger piece of work, in the direction of #195
and #215, and I would not make TPW wait for it.

## 7. Expected size in this model

Method. A diagnostic build (main f457382 plus log lines only, state unchanged;
[diag/diagnostic-logging.patch](diag/diagnostic-logging.patch)) wrote, every step, the mass
and second moments of the slab mass per stage, the plumes, and the second moments of the
continental cells. 8 seeds × 1000 Myr at 6 subdivisions (4.0–3.0 Ga, mantle at ~1550 °C).
[diag/tpw_offline.py](diag/tpw_offline.py) builds `E` with the kernels of 3.2 and integrates
the rate law of 2.1 with the model's day length. This is TPW as a post-process: exact for
tectonics (which does not feel TPW) but without the feedback through climate and erosion.
The pole starts on the maximum-inertia axis.

Results, range over the 8 seeds (model layers; `T` = 30 kyr scaled with the model's
viscosity factor, i.e. ~2.6 kyr at these mantle temperatures, unless noted):

| quantity | model | Earth, for orientation |
|---|---|---|
| excess slab mass in the mantle | 3.5–4.2 × 10²¹ kg (7% / 24% / 34% / 35% in the four stages) | – |
| `C₃ − C₁`, time mean | 0.8–1.5 × 10⁻⁵ M a² | 1.48 × 10⁻⁵ |
| `C₃ − C₂`, time mean (minimum) | 0.3–0.7 × 10⁻⁵ (0.02–0.25 × 10⁻⁵) | 0.78 × 10⁻⁵ |
| misalignment of the initial mantle with +z | 18–82° | – |
| rate of the maximum-inertia axis, mean (95th percentile) | 0.19–0.42 (0.5–1.4) °/Myr | < 0.2 over 50 Myr; ~1 in the last 10 Myr (slab models) |
| **TPW rate, mean** | **0.19–0.41 °/Myr** (2–4.5 cm/yr at the TPW equator) | 0.1–1 |
| TPW rate, median / 95th percentile / maximum | 0.13–0.20 / 0.5–1.3 / 0.8–5.3 °/Myr | episodes of 0.5–2, claims up to 6 |
| share of time above 1°/Myr | 0–7% | – |
| lag of the pole behind the axis | 0.1–2.8° | 1–3° |
| path length in 1000 Myr | 190–410° | – |
| net wander after 1000 Myr | 38–83° | net ≈ 0 over 250 Myr; ~90° proposed for some intervals |
| largest excursion within any 100 Myr | 50–88° | ~20° (Mesozoic), 30–90° claimed |
| with fixed `T` = 30 kyr: mean rate, lag, relaxation times | 0.17–0.33 °/Myr, 3–25°, 6–13 and 14–33 Myr | – |
| with fixed `T` = 100 kyr: mean rate, lag | 0.12–0.21 °/Myr, 7–44° | – |
| with the lid ×10 profile: mean rate, `C₃ − C₁` | 0.19–0.38 °/Myr, 0.45–0.9 × 10⁻⁵ | – |
| plume heads' share of the tensor | 0.004–0.006 × 10⁻⁵ M a² (< 1%) | – |
| lithosphere (continents 6 m above old ocean in the isostatic geoid) | 0.016–0.021 × 10⁻⁵ M a² (1.5–3%) | ~10% |
| mean `sin² φ` of continental crust (1/3 = uniform): without → with TPW | 0.34 → 0.32 (lower in 6 of 8 seeds) | 0.29 for today's land |

Reading:

- **The model's mantle gives an Earth-like non-hydrostatic figure without any tuning**: the
  principal differences are within a factor 2 of Earth's.
- **The rate is set by how fast the slab pattern changes, not by the viscosity.** The pole
  tracks the axis closely when `T` follows the hot mantle; fixed 30 or 100 kyr lowers the
  mean rate by 15–40% and smooths the peaks (the low-pass filter of 2.1).
- **TPW is slower than the plates on average** (plates: several cm/yr; TPW: 2–4.5 cm/yr on the great
  circle 90° from its axis, less elsewhere) **but it adds up**: tens of degrees of latitude change for whole
  hemispheres within 100 Myr, a few times per Gyr. That is more than Earth's best-documented
  record and within the range of the debated fast events; the missing stable deep structure
  (section 6) is the likely reason. In four of eight seeds `C₃ − C₂` drops below a
  tenth of its mean at least once: near inertial interchanges.
- **Statistically the land moves slightly towards the equator** (mean `sin² φ` 0.34 → 0.32).
  The effect on a single continent at a given time is large; the effect on the long-term
  mean latitude of land is small, because continents are as often beside the slab girdle
  as inside it.
- Plume heads and the lithosphere's dipole moment are negligible next to the slabs.

## References

Read for this note:

- Cambiotti, G., Ricard, Y. & Sabadini, R. (2011). New insights into mantle convection true
  polar wander and rotational bulge readjustment. *Earth Planet. Sci. Lett.* 310, 538–543.
- Chan, N.-H., Mitrovica, J. X., Daradich, A., Creveling, J. R., Matsuyama, I. & Stanley, S.
  (2014). Time-dependent rotational stability of dynamic planets with elastic lithospheres.
  *J. Geophys. Res. Planets* 119, 169–188.
- Raub, T. D., Kirschvink, J. L. & Evans, D. A. D. (2007). True polar wander: linking deep and
  shallow geodynamics to hydro- and bio-spheric hypotheses. *Treatise on Geophysics* 5,
  565–589.
- Tsai, V. C. & Stevenson, D. J. (2007). Theoretical constraints on true polar wander.
  *J. Geophys. Res.* 112, B05415.

Cited from memory or through the papers above (†):

- Abrajevitch, A. & Van der Voo, R. (2010). *Earth Planet. Sci. Lett.* 293, 164–170.
- Anderson, D. L. (1982). Hotspots, polar wander, Mesozoic convection and the geoid. *Nature*
  297, 391–393.
- Besse, J. & Courtillot, V. (2002). *J. Geophys. Res.* 107, 2300.
- Chambat, F. & Valette, B. (2001). *Phys. Earth Planet. Inter.* 124, 237–253.
- Chambat, F., Ricard, Y. & Valette, B. (2010). Flattening of the Earth: further from
  hydrostaticity than previously estimated. *Geophys. J. Int.* 183, 727–732.
- Chase, C. G. & Sprowl, D. R. (1983). The modern geoid and ancient plate boundaries. *Earth
  Planet. Sci. Lett.* 62, 314–320.
- Creveling, J. R., Mitrovica, J. X., Chan, N.-H., Latychev, K. & Matsuyama, I. (2012).
  Mechanisms for oscillatory true polar wander. *Nature* 491, 244–248.
- Doubrovine, P. V., Steinberger, B. & Torsvik, T. H. (2012). *J. Geophys. Res.* 117, B09101.
- Evans, D. A. D. (1998). *Earth Planet. Sci. Lett.* 157, 1–8; (2003). True polar wander and
  supercontinents. *Tectonophysics* 362, 303–320.
- Gold, T. (1955). Instability of the Earth's axis of rotation. *Nature* 175, 526–529.
- Goldreich, P. & Toomre, A. (1969). Some remarks on polar wandering. *J. Geophys. Res.* 74,
  2555–2567.
- Hager, B. H. (1984). Subducted slabs and the geoid: constraints on mantle rheology and flow.
  *J. Geophys. Res.* 89, 6003–6015.
- Hager, B. H. & Clayton, R. W. (1989). In *Mantle Convection* (ed. Peltier), 657–763.
- Hager, B. H. & O'Connell, R. J. (1981). *J. Geophys. Res.* 86, 4843–4867.
- Haxby, W. F. & Turcotte, D. L. (1978). On isostatic geoid anomalies. *J. Geophys. Res.* 83,
  5473–5478; Ockendon, J. R. & Turcotte, D. L. (1977). *Geophys. J. R. Astron. Soc.* 48, 479–492.
- Kent, D. V. & Irving, E. (2010). *J. Geophys. Res.* 115, B10103; Kent, D. V. et al. (2015).
  *J. Geophys. Res.* 120, 983–997.
- Kirschvink, J. L., Ripperdan, R. L. & Evans, D. A. (1997). Evidence for a large-scale
  reorganization of Early Cambrian continental masses by inertial interchange true polar
  wander. *Science* 277, 541–545.
- Maloof, A. C. et al. (2006). *Geol. Soc. Am. Bull.* 118, 1099–1124.
- Matsuyama, I., Mitrovica, J. X., Manga, M., Perron, J. T. & Richards, M. A. (2006).
  Rotational stability of dynamic planets with elastic lithospheres. *J. Geophys. Res.* 111,
  E02003.
- McCarthy, D. D. & Luzum, B. J. (1996). *Geophys. J. Int.* 125, 623–629.
- Mitchell, R. N. et al. (2011). *Am. J. Sci.* 311, 651–663; (2021). A Late Cretaceous true
  polar wander oscillation. *Nat. Commun.* 12, 3629.
- Mound, J. E. & Mitrovica, J. X. (1998). True polar wander as a mechanism for second-order
  sea-level variations. *Science* 279, 534–537.
- Munk, W. H. & MacDonald, G. J. F. (1960). *The Rotation of the Earth*. Cambridge Univ. Press.
- Ricard, Y., Fleitout, L. & Froidevaux, C. (1984). *Ann. Geophys.* 2, 267–286.
- Ricard, Y., Spada, G. & Sabadini, R. (1993a). Polar wandering of a dynamic Earth. *Geophys.
  J. Int.* 113, 284–298.
- Ricard, Y., Richards, M. A., Lithgow-Bertelloni, C. & Le Stunff, Y. (1993b). A geodynamic
  model of mantle density heterogeneity. *J. Geophys. Res.* 98, 21895–21909.
- Richards, M. A. & Engebretson, D. C. (1992). Large-scale mantle convection and the history
  of subduction. *Nature* 355, 437–440.
- Richards, M. A. & Hager, B. H. (1984). Geoid anomalies in a dynamic Earth. *J. Geophys.
  Res.* 89, 5987–6002.
- Richards, M. A., Ricard, Y., Lithgow-Bertelloni, C., Spada, G. & Sabadini, R. (1997). An
  explanation for Earth's long-term rotational stability. *Science* 275, 372–375.
- Rose, I. & Buffett, B. (2017). Scaling rates of true polar wander in convecting planets and
  moons. *Phys. Earth Planet. Inter.* 273, 1–10.
- Spada, G., Ricard, Y. & Sabadini, R. (1992). Excitation of true polar wander by subduction.
  *Nature* 360, 452–454.
- Steinberger, B. & O'Connell, R. J. (1997). Changes of the Earth's rotation axis owing to
  advection of mantle density heterogeneities. *Nature* 387, 169–173.
- Steinberger, B. & Torsvik, T. H. (2008). Absolute plate motions and true polar wander in the
  absence of hotspot tracks. *Nature* 452, 620–623; (2010). Toward an explanation for the
  present and past locations of the poles. *Geochem. Geophys. Geosyst.* 11, Q06W06.
- Torsvik, T. H. et al. (2012). Phanerozoic polar wander, palaeogeography and dynamics.
  *Earth-Sci. Rev.* 114, 325–368.
- van der Meer, D. G. et al. (2010). *Nat. Geosci.* 3, 36–40.
- Willemann, R. J. (1984). Reorientation of planets with elastic lithospheres. *Icarus* 60,
  701–709.
