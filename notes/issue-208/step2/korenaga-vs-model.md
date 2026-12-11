# Why the model gets faster plates in a hotter mantle while Korenaga predicts slower ones

#208 step 2 (PR #275). Question (Sebastian): *"Investigate why our model gets faster plates
while Korenaga predicts slower. What different assumptions do they make?"*

Inputs: [results.md](results.md) and [evaluation.md](evaluation.md); the code at 185d875
(`src/tectonics/lithosphere.rs`, `dynamics.rs`); and a new **power-budget diagnostic** (below).
The goal is an Earth-like planet, not Earth: this note judges physical plausibility, not
present-day numbers.

## Verdict

The model goes the classical way. The reason is not that Korenaga's mechanisms are missing: they
are all in the code. It is that **three of his structural assumptions are implemented
differently**.

1. **Bending is a small resistance in the model's present-day calibration.**
   - In the model at 1350 °C, bending takes **16%** of the plates' dissipation. Basal drag takes
     54%, and the mantle's resistance to slabs 24%.
   - Korenaga's energy balance (K06's coefficients, a 100 km plate) gives bending ~70% of the
     global dissipation. Conrad & Hager (1999a) give ~60% of one 100 km slab's energy release.
   - Most later dynamic and laboratory models give 5–30%. The share is contested.
2. **The bending's dependence on thickness is relative to the reference at each slab age, not
   absolute h³.**
   - At 1350 °C the slab-resistance coefficient is the same for every slab age, so a 25 Myr,
     ~62 km plate is calibrated to bend as expensively as a 100 Myr, 127 km one.
   - At a hotter T_p the factor is `(max(h_th, h_dry) / max(h_th,ref(age), h_dry,ref))³` at the
     slab's age, which gives:
     - **young slabs:** ×6.5 for slabs < 25 Myr at 1550 °C, against today's *young* plate;
       Korenaga's absolute h³ would give ~×1.7–3.4 against today's typical plate;
     - **old slabs:** ×1.08 at 80 Myr, and ×0.63–0.75 at 1450 °C for 60–100 Myr, where Korenaga
       would give ~×3.4.
   - Korenaga's plate at the trench thickens from ~100 km today (capped by small-scale
     convection) to ~150–170 km at 1550–1600 °C (following the wet-to-dry transition).
   - The model's lids differ on both counts:
     - its reference is the uncapped half-space isotherm (126 km at 100 Myr);
     - its dry layer reaches only the depth where *dry* melting starts: 62 km today, 116 km at
       1550 °C.
   - So the model overstates Korenaga's bending for young slabs and understates it for old ones.
3. **Bending resists the subducting plate's motion against the mantle flow, not the convergence
   at the trench.**
   - In Korenaga's model a single velocity U is the plate speed, the subduction rate and the
     spreading rate: all plate motion pays for the bending.
   - In the model (`dynamics.rs:330–341`), the resistance acts on `(v_p − v_mantle)·n` of the
     subducting plate only. Two things therefore escape it:
     - the overriding plate's motion towards the trench;
     - the part of the subducting plate's motion carried by the slab-driven mantle flow.
   - Measured at a fixed 1550 °C against 1350 °C (2 seeds, mantle frame):
     - the subducting plates' speed towards the trench stays at **4.0 cm/yr** (3.9);
     - with a bending share of 0.95 it falls to **2.9 cm/yr**, Korenaga's direction;
     - the overriding plates' advance rises from 0.8 to **2.7 cm/yr**;
     - so the convergence, which is the same in any frame, rises from **4.7 to 6.7 cm/yr**, and
       the sea floor is made and consumed faster.

**Bending already dominates at 1550 °C.** It is **59%** of the dissipation there, because the
slabs arriving are young (resistance-weighted 25 Myr) and difference 2 makes young slabs very
stiff. The plates still speed up:
- the convergence escapes the bending through difference 3;
- the basal drag that held all plates today is 11× weaker.

**The lid's strength factor adds a classical-direction term.** At ×0.76 it weakens all
lithosphere in a hot mantle and gives more plates. Korenaga argues the opposite: thicker depleted
lithosphere "needs to be strong enough", and "the concept of many small plates covering Archean
ocean basins is … physically implausible" (Korenaga 2006).

**Mantle water is missing** (#235). Korenaga's argument for a drier, and therefore stiffer,
Archean mantle (Korenaga 2008b, *Terra Nova*; 2013) has no counterpart in the model.

## 1. What the two views assume

### The classical (boundary-layer) view

- **Scaling.** Parameterised convection with `Nu ∝ Ra^β` and β ≈ 1/3, so `Q ∝ T^(1+β) η(T)^(−β)`
  (Schubert et al. 1980; Davies 1980; Schubert, Turcotte & Olson 2001).
- **Heat flux.** β = 1/3 makes the heat flux independent of the system's depth, so it is set
  by the top boundary layer alone (Howard 1966).
- **Viscosity.** With an Arrhenius viscosity (300 kJ/mol), Q rises ×2.7 from 1350 to 1550 °C.
  That is an apparent exponent n ≈ 7 in `Q ∝ ΔT^n` (results.md; Korenaga 2006 Fig. 1:
  `Q ∝ T_i^6.5` at 300 kJ/mol).
- **Plate thickness.** The plates are the thermal boundary layer. A hotter, less viscous mantle
  makes them thinner and faster.
- **Weak coupling.** Christensen (1985) found β < 0.1 for convection with strongly
  temperature-dependent viscosity. Gurnis (1989) showed that this applies to stagnant-lid-like
  convection, not to mobile plates (as K03 notes).

### Korenaga's view

Korenaga (2003, GRL 30, 1437; 2006, AGU Monogr. 164, 7–32; 2008a, Rev. Geophys. 46, RG2007;
2008b, Terra Nova 20, 419–439; 2010, JGR 115, B11405; 2013, Annu. Rev. 41, 117–151) makes these assumptions:

- **Energy balance.** The potential-energy release `Φ_pe = C_pe α ρ₀ g T_i D h U` (∝ the plate
  thickness h) is consumed by two terms:
  - mantle-wide viscous dissipation `C_M η_M U²`, with η_M ≈ the **lower-mantle** viscosity;
  - bending at subduction zones, `C_S η_L (h/R)³ U²`.

  Fault dissipation (~10% in Conrad & Hager 1999a) is neglected. There is no separate
  asthenosphere drag term (K06 eqs. 14–17).
- **Heat flow.** `Q ∝ T_i √U`, from half-space cooling at plate speed U (K06 eq. 18). Hence
  `Q = a [C_pe α ρ₀ g T_i³ D h / (C_M η_M + C_S η_L (h/R)³)]^½` (K06 eq. 19).
- **Constants.**
  - η_L ≈ 10²³ Pa s, an "effective" lithospheric viscosity that includes brittle weakening. It is
    **independent of T_p**, because the lid is always cold.
  - η_M = 10²¹ Pa s today, Arrhenius with 300 kJ/mol.
  - R = 200 km, **constant** (Bevis 1986; Levitt & Sandwell 1995).
  - L/D = 2.
- **Plate thickness h at the trench (the key assumption).**
  - Today it is set by the onset of small-scale convection (Korenaga & Jordan 2002; K06's 2002a).
  - In a hotter mantle the residue of deeper melting is dehydrated, which suppresses the
    instability. The stiffening is:
    - Korenaga (2003): ~30× at the wet-to-dry transition, then ~5× per further 10% of melting
      (after Phipps Morgan 1997);
    - Korenaga (2006): 100×, then 3× per 10%.
    - The dehydration starts at the wet solidus, ~50 km below the dry one: ~100 km today
      against ~60 km for the dry solidus (K06, after Hirth & Kohlstedt 1996).
  - Above ~1400 °C, "plate thickness roughly follows the depth of the wet-to-dry transition"
    (K03). It is ~170 km at 1600 °C, against ~40 km without the stiffening (K06). The minimum
    of h(T_p) lies near today's mantle (K06 Fig. 5).
- **Results.**
  - K03 gives β ≈ −0.15 with the dehydration, and recovers β ≈ 0.3 without it, with thermal
    thinning only. K03 also says that Conrad & Hager's β ≈ 0 "results from the assumption of a
    constant plate thickness".
  - K10, convection with pseudoplastic yielding and a dehydration contrast of 10²: the flux
    falls with T_p only between ~1450 and ~1600 °C. (K03/K06 give one β over the whole range;
    K10 restricts the inversion to that range.)
- **Plate speed.** It falls with T_p in Korenaga's model. In K06 it accelerates until
  ~0.3 Ga, consistent with shortening supercontinent cycles. The thick depleted lid must be
  strong; "the concept of many small plates covering Archean ocean basins is thus physically
  implausible" (K06).
- **Mantle water** (K08b, K13). Gradual hydration of the mantle by subduction means the past
  mantle was "not only hotter but also drier", which offsets the Arrhenius softening.

### Critiques and alternatives

- **Davies (2009,** EPSL 287, 513–518). Bending matters "only … if plate thickness is
  determined mainly by dehydration stiffening … rather than by conductive cooling". It is
  "quite sensitive to the radius of curvature". Observed radii range "up to 600 km or more", and
  they "tend to adjust so as to prevent bending resistance from becoming large".
- **Bending is small in most numerical and laboratory models.** Some of these numbers are
  from abstracts or secondary sources, not the full texts.
  - Leng & Zhong (2010), numerical: 10–20% of dissipation.
  - Wu et al. (2008): ~25% of the forces, mean R ≈ 390 km.
  - Irvine & Schellart (2012), laboratory: 4–10% of the slab's buoyancy energy, with R growing
    linearly with thickness.
  - Capitanio et al. (2007): ~3–20%.
  - Buffett (2006): the bending force is ~40% of the upper-mantle slab buoyancy force. This is a
    force ratio, not a share of dissipation.
  - Rose & Korenaga (2011): with realistic rheology the effective-radius scaling weakens. Their
    global estimate, ~30–50% of 3.2 TW, is one they say bears little significance.
- **Labrosse & Jaupart (2007,** EPSL 260, 465–481). The heat loss follows the age distribution
  of the sea floor. The maximum sea-floor age "has not changed by large amounts over the last
  3 Ga", which gives a weak temperature dependence without assuming any convective dynamics.
- **Herzberg, Condie & Korenaga (2010,** EPSL 292, 79–88). T_p peaked at ~1500–1600 °C at
  2.5–3.0 Ga, "very similar to … a low Urey ratio and more sluggish mantle convection in the
  past". This is consistent with Korenaga's view, but it constrains the T_p history, not the
  mechanism.
- **Seales, Lenardic & Moore (2019).** β = −0.15 makes thermal histories very sensitive to the
  initial conditions. They neither support nor refute it.

### Side by side

| Assumption | Classical | Korenaga | The model (step 2) |
|---|---|---|---|
| What resists the plates | mantle viscous dissipation (∝ η_M) | bending (~70% today) + whole-mantle dissipation (η_M ≈ lower mantle); faults neglected | basal drag 54%, slab sinking 24%, bending 16%, boundary shear 3%, initiation 3% (1350 °C, measured below) |
| What the resistance acts on | the plate speed | one U = plate speed = subduction rate = spreading rate | drag on every plate against the mantle flow; slab resistance and bending only on the **subducting** plate's motion against the mantle, not on the convergence |
| Plate thickness h vs T_p | thermal boundary layer, thinner when hotter | ~100 km today (small-scale convection); wet-to-dry transition when hotter, ~150–170 km at 1550–1600 °C | thermal: half-space 1200 °C isotherm (126 km at 100 Myr today, ×0.76 at 1550 °C); dry: from the **dry** solidus, 62 → 116 km; bending uses `max` against today's **uncapped** half-space lid |
| Lid viscosity | T-dependent (in pure thermal convection: stagnant lid) | η_L fixed (cold, effective), dehydration stiffens the residue | strength ×0.76 (thinner thermal lid, weaker); bending ∝ h³ only |
| Asthenosphere / mantle viscosity | Arrhenius | Arrhenius (lower mantle); past mantle drier (K08b, K13) | Arrhenius 300 kJ/mol, wet olivine, fixed water; scales drag and 60% of the slab resistance |
| Bending vs thickness | – | ∝ η_L (h/R)³, R constant | ∝ (h/h_ref)³ (exponent 1 as a sensitivity), share 0.4 of the slab resistance |
| Slab buoyancy of thick crust | – | thicker crust and residue: buoyant, need to cool longer; less driving per plate | in (#271): slab column with eclogite, 13% of trenches buoyant |
| Driving force vs h | ∝ ΔT h | Φ_pe ∝ T h U: the thicker plate pulls more (∝ h) but bends more (∝ h³) | slab pull ∝ αΔT √age: not tied to the dry lid |
| Heat flow | ∝ ΔT^(1+β) η^(−β), β ≈ 1/3 | ∝ T √U; β ≈ −0.15 (K03) | GDH1 by sea-floor age × ΔT: speed-controlled like Korenaga's |
| Apparent n in `Q ∝ ΔT^n` | ~7 | < 1 (β ≈ −0.15 in K03; inverse only over ~1450–1600 °C in K10) | 3.3 (results.md) |
| Plate speed with T_p | faster | slower | faster (evolving runs, results.md: 7.0 vs 4.0 cm/yr; fixed mantle, §3: 6.2 vs 3.9) |

## 2. Mapping to the code

| Assumption | Where | Status |
|---|---|---|
| Arrhenius asthenosphere, 300 kJ/mol | `lithosphere.rs:54`, `:177–181`, `:395–403` | same as both views (as η_M). Korenaga's η_M is the *lower* mantle's; the model applies it to the asthenosphere's drag |
| Basal drag ∝ η | `lithosphere.rs:413–417` (`drag`), `dynamics.rs:791–793`; used in the torque balance `dynamics.rs:311–322`, the sheet `sheet.rs:638, 851`, breakup `breakup.rs:547` | Korenaga has no separate drag; his mantle dissipation also ∝ η_M. **Implemented differently, but not the sign flip by itself** (see the budget) |
| Mantle-flow traction (driving) ∝ the same coefficient | `dynamics.rs:320` | the slab-driven flow `mantle.rs:434` does not speed up as η falls, while its coefficient falls with η, so the hot mantle loses its traction (26% → 1% of the driving power). Not in either view |
| Slab resistance = (1−s) η + s λ^n, s = 0.4, n = 3 | `lithosphere.rs:136–137`, `:471–478`; coefficient `dynamics.rs:691–703` | bending ∝ h³, but **relative to today's lid at the same slab age**: at 1350 °C every slab age bends equally expensively (Korenaga: absolute η_L (h/R)³); **share at the reference much smaller** |
| Slab resistance on the subducting plate's velocity against the mantle | `dynamics.rs:330–341` (`−k ((v_p − v_mantle)·n) n` on `boundary.plate` only) | **differs:** in Korenaga's energy balance the convergence U pays for the bending; here the overriding plate's advance does not |
| Dry lid from the dry solidus, ∝ (T_p − 1120 °C) | `lithosphere.rs:58`, `:63`, `:197–198` | **differs:** Korenaga's stiff layer reaches the wet-to-dry transition (~50 km deeper) |
| Reference bending thickness = uncapped half-space isotherm at the slab's age | `lithosphere.rs:67`, `:71`, `:203–212`, `:263–268` | **differs:** Korenaga's present plate is capped by small-scale convection, ~100 km, so the hot dry lid exceeds it at every age |
| Lid strength × thinner thermal lid (×0.76 at 1550 °C) | `lithosphere.rs:251–256`, `weak_zones.rs:157–164` | **classical direction**; Korenaga: the depleted lid is strong |
| Unscaled boundary shear, regularisation, collisions | `dynamics.rs:350`, `:386`, `:405` | faults: neither view scales them; with the drag 11× weaker they become a larger share (3% → 12%) |
| Slab pull ∝ αΔT √age, ridge push ∝ αΔT | `dynamics.rs:629–643`, `lithosphere.rs:436–437` | the driving force does not grow with the dry lid (Korenaga: ∝ h) |
| Heat flow from sea-floor age (GDH1 × ΔT) | `thermal.rs:118–140`, `:310–316` | as Korenaga (speed-controlled); GDH1's plate thickness is fixed |
| Mantle water | – (#235) | **lacking** |

### The lid's numbers (from the code, 1550 °C)

| slab age (Myr) | 10–20 | 40 | 60 | 80 | 100 |
|---|---|---|---|---|---|
| today: `max(h_th, h_dry)` (km) | 62 | 80 | 98 | 113 | 126 |
| 1550 °C: `max(h_th, h_dry)` (km) | 116 | 116 | 116 | 116 | 116 |
| bending factor λ³ | 6.5 | 3.1 | 1.7 | 1.08 | 0.77 |
| slab resistance (0.6 η + 0.4 λ³) | 2.7 | 1.3 | 0.72 | 0.48 | 0.36 |

At 1450 °C the dry lid is 89 km. For slabs of 60 Myr or more the bending factor is then
**below 1** (λ³ = 0.63–0.75): the slab resistance falls with T_p on both counts.

With Korenaga's thicknesses (~100 km today, ~150 km at 1550 °C), λ³ ≈ 3.4 at every slab age.
That is **higher** than the model's for slabs older than ~50 Myr, but **lower** than its ×6.5 for
young slabs. The model's per-age normalisation makes a young slab today as stiff as an old one;
in absolute h³ a 25 Myr, 62 km plate would bend (62/98)³ ≈ 0.25× as expensively as today's
resistance-weighted 59 Myr, 98 km slab.

## 3. The force budget measured (power diagnostic)

**Setup.**
- A diagnostic build (temporary branch `tmp/issue-208-korenaga-diag`, not pushed) logs every
  5 Myr the power of each force on the plate motions (W, Σ F·v) from the solved velocities.
  - Resisting terms:
    - basal drag `c A |v|²`, oceanic and continental;
    - the slab resistance, split into the mantle's and the bending's parts by their shares in
      `Coupling::slab_resistance` at the slab's age;
    - the boundary shear coupling;
    - the initiation contacts.
  - Driving terms:
    - slab pull;
    - ridge push;
    - the mantle-flow traction `c A v_m·v`.
  - It also logs, at the trench cells:
    - the subducting plate's trench-normal speed;
    - the overriding plate's advance;
    - the convergence.
- Runs: fixed mantle (`thermal.evolve=0`), seeds 0–1, 200 Myr, means over the 100–200 Myr
  samples (40 per run).
- Net accounting: the slab resistance's power is `k (v_n − v_m,n) v_n`, which includes the
  mantle flow's carrying of the slab. The driving power (pull, push, mantle traction) is 2–12%
  below the resisting power (−2% at 1350 °C, −11% at 1550 °C, −12% with share 0.95).
- The remainder is unevaluated terms:
  - the active collision coupling (`dynamics.rs:405`, `:487–514`);
  - the regularisation;
  - the lagged deformation terms;
  - the plastic contacts' Picard iteration.
- The diagnostic does not change the dynamics: two separate builds gave identical numbers.

**Results** (shares of the resisting power, except the driving row, which gives shares of the driving power; speeds in cm/yr, in the mantle frame except the convergence).

| | 1350 °C | 1550 °C (step 2) | 1550 °C `drag_viscosity=0` | 1550 °C `viscosity=0` | 1550 °C `bending_share=0.95` |
|---|---|---|---|---|---|
| basal drag (oceanic + continental) | **54%** (37 + 17) | 13% (8 + 5) | 51% | 46% | 13% |
| slab sinking (mantle part) | 24% | 3% | 2% | 20% | 0% |
| **bending** | **16%** | **59%** | 35% | 27% | 64% |
| boundary shear / initiation | 3% / 3% | 12% / 13% | 4% / 8% | 3% / 4% | 10% / 13% |
| driving: pull / push / mantle traction | 52 / 19 / 29% | 61 / 37 / 1% | 54 / 22 / 24% | 60 / 20 / 20% | 61 / 37 / 2% |
| mean plate speed (area) | 3.9 | 6.2 | 4.1 | 3.9 | 5.3 |
| subducting plate → trench | 3.9 | **4.0** | 3.8 | 3.6 | **2.9** |
| overriding plate advancing | 0.8 | **2.7** | 0.4 | – | **2.3** |
| convergence at trenches | **4.7** | **6.7** | 4.1 | – | 5.2 |
| slab age, weighted by resistance (Myr) | 59 | 25 | 34 | 44 | 30 |

(Dashes: not logged in that run.)

**Reading.**
- **Bending is a minor resistance in the calibration.**
  - At 16% of the dissipation it sits at the low end of the numerical and laboratory models:
    - Leng & Zhong (2010): 10–20%. Rose & Korenaga (2011) criticise its temperature dependence
      as too weak for plate-like behaviour.
    - Irvine & Schellart (2012): 4–10% of the slab's buoyancy energy.
  - It is far from Korenaga's ~70% of the global dissipation, and from Conrad & Hager (1999a)'s
    60% of one 100 km slab's energy release. The code's doc comment (`lithosphere.rs:119`)
    cites "~40% in Conrad & Hager (1999)". That figure is Conrad & Hager (2001): "up to 40 per
    cent of the mantle's total convective resistance".
  - The drag is the largest term, partly offset by the mantle flow's traction: the net basal
    coupling is 26% of the dissipation.
- **In a hot mantle bending dominates the dissipation, but partly by construction.**
  - At 1550 °C bending is 59% of the dissipation. The sea floor reaching the trenches is young
    (25 Myr), and the per-age normalisation gives young slabs λ³ ≈ 6.5 (§2). With Korenaga's
    absolute h³ that share would be smaller.
  - The subducting plates' speed towards their trenches stays at ~4 cm/yr. With a bending share
    of 0.95 it falls to 2.9 cm/yr, below today's 3.9, which is Korenaga's direction.
- **The extra convergence escapes the bending.**
  - With the drag at ×0.087, little resists the plates' motion where it is not bending a slab.
    Overriding plates advance on the trenches at 2.7 cm/yr instead of 0.8, and ridge push rises
    from 19% to 37% of the driving power.
  - The overriding plates are mostly driven by their own slabs elsewhere and by ridge push. What
    is missing is a resistance, not a drive.
  - **Mantle-flow feedback.** The bending resists `v_n − v_m,n`, and the slab-driven mantle
    flow toward the trench grows with the subduction rate (`mantle.rs`). Weighted by resistance,
    v_m,n / v_n is 0.20 at 1350 °C, 0.22 at 1550 °C and 0.43 with share 0.95. In that run the
    plates move only ~1.6 of their 2.9 cm/yr against the flow.
  - **Frame caveat.** Only the convergence is frame-independent. The split into
    subducting-plate speed and overriding-plate advance is in the mantle frame. A growing net
    rotation of the lithosphere, with the drag 11× weaker, would shift speed between the two
    terms; it was not logged.
  - The convergence goes from 4.7 to 6.7 cm/yr. The sea floor's production follows it, so the
    sea floor halves its age and the loss rises.
  - In Korenaga's one-velocity energy balance this motion would also have to bend slabs. In the
    model it does not.
- **The mantle-flow traction collapses** (26% → 1% of the driving power). The model scales the
  traction coefficient with η, but not the flow's speed with 1/η. This slows plates that ride the flow,
  so it does not explain the speed-up; it does mean `drag_viscosity` changes two things at once.
- **`drag_viscosity=0`** (the bracket) keeps the drag dominant: 51% drag, 35% bending, and a
  convergence of 4.1 cm/yr.
  - This is "classical drag at today's viscosity", not a Korenaga mechanism. In Korenaga's view
    the dehydrated layer is part of the plate. The plate still shears over (and drives flow in)
    a mantle that follows Arrhenius.

## 4. What the model would need for Korenaga's sign

| Candidate | Physical basis | Settled / contested | Cost | Likely effect |
|---|---|---|---|---|
| **A. Bending (and slab anchoring) resists the convergence at the trench, not the subducting plate's motion against the mantle flow** | The bending rate is the rate at which the plate passes the hinge, i.e. the subduction rate relative to the trench. A slab anchored in the mantle also resists trench advance (rollback / advance resistance). This also removes the mantle-flow feedback (§3). | Settled kinematics; how the resistance splits between trench motion and plate motion is model-dependent | Moderate: make the bending part a plate-to-plate coupling across the trench, as the collision coupling already is (`dynamics.rs:405–` pattern); at 1350 °C it changes only what the overriding plates' 0.8 cm/yr of advance costs, so a recheck of today's speeds, not a recalibration | **Likely large, untested.** It targets the 2 cm/yr of extra convergence at 1550 °C that the bending does not see (subject to the frame caveat of §3). Whether the speed then becomes neutral or falls depends on the bending's share and thickness law (B, C) |
| **B. Korenaga's plate thickness: a present-day plate capped by small-scale convection (~100 km) and a dry layer down to the wet-to-dry transition** | Korenaga & Jordan 2003 (onset of small-scale convection); Hirth & Kohlstedt 1996 (wet solidus ~115 km, dry 60–70 km); K03/K06 | Dehydration stiffening is lab physics (settled). Whether h at the trench follows it, and whether R stays fixed, is **contested** (Davies 2009; Irvine & Schellart 2012; Rose & Korenaga 2011) | Small: `LidShape` constants (`REFERENCE_DRY_DEPTH`, a cap on the reference thermal lid) | **Open, at most medium.** It raises bending for slabs older than ~50 Myr (λ³ ≈ 3.4 instead of ~1) but lowers it for the young slabs that dominate at 1550 °C (3.4 instead of 6.5), unless the reference also becomes absolute h³ across ages (making young slabs cheap today). With `bending_exponent=1` (R ∝ h, Davies' view), only ×1.5 |
| **C. A larger bending share at the reference (with less drag)** | K03/K06 ~70%, Conrad & Hager 1999a 60%, Conrad & Hager 2001 "up to 40%" of the convective resistance in the subduction zone | **Contested:** most numerical and laboratory estimates are 5–30% | Calibration: `basal_drag` and `bending_share` together, rechecking today's speeds | Small alone (`bending_share=0.95` keeps the convergence at 5.2 cm/yr, above today's 4.7, because the drag still falls 11×); large together with A |
| **D. Drag not following the asthenosphere's viscosity** (`drag_viscosity=0`, a dry residue) | In Korenaga's view the dry residue is part of the plate, and the plate still moves over an Arrhenius mantle. His η_M is the lower mantle's. | Not a Korenaga mechanism as such; a bracket | Done (switch) | Neutral: back at base (results.md), not slower |
| **E. Mantle water (#235)** | A drier past mantle (K08b, K13) raises η_M and the asthenosphere's viscosity. Olivine creep depends strongly on water: Korenaga & Karato (2008) find water exponents of ~1–2, and dry olivine is about two orders of magnitude stiffer than wet (Hirth & Kohlstedt 1996; K06) | Mechanism settled in the lab; the past mantle's water content is **contested** | Large: needs the mantle water budget of #235 | Could offset part or all of the 11× softening (a factor of 2 less water gives ~2–4×). It would act on the drag and the slab sinking, i.e. on exactly what drives the classical result |
| **F. The lid's strength from the dry lid, not the thermal one** | K06: thick depleted lithosphere must be strong; dehydrated residue is stiffer | Contested (the strength of the cold top is set by brittle and plastic yield, not by dry creep) | Small (`Lid::strength_factor`) | Small for the speed; it would remove the classical-direction term and the loss of continental crust (results.md) |
| **G. Driving force ∝ the plate's thickness** | K06: Φ_pe ∝ h | Within Korenaga's framework | Small | Opposite sign (faster). It is the reason Korenaga's speed falls only as h⁻² |

**Settled physics:**
- mantle viscosity falls with temperature;
- melting starts deeper in a hotter mantle, and its residue is dehydrated, depleted and stiffer;
- the heat loss follows the sea floor's age distribution;
- bending dissipation scales with η_L (h/R)³ at a given R.

**Contested:**
- how large bending is against the other resistances;
- whether R scales with h;
- whether the plate at the trench is as thick as the dehydrated layer;
- the past water content of the mantle;
- hence the sign of β.

Korenaga's own convection models (K10) give the inverse scaling only between ~1450 and
~1600 °C.

**Recommendation** (for Sebastian's decision in #275):
- The most physical and Korenaga-leaning step is **A, then B**: the bending to resist the
  convergence at the trench, and Korenaga's plate thickness. Neither is a tuning. A is
  kinematics the model currently gets wrong for upper-plate advance, and B is his assumption
  stated in the source.
- **C** is a calibration choice against the published estimates. It should be done only
  with A, and stated as contested.
- **E** belongs to #235.
- The model may still go classical after A and B. If it does, that result is the honest answer
  for this planet's rheology.

## Grid

- At ~110 km cells a trench is one cell wide. The bending and slab resistance act at the trench
  cell's boundary length. The overriding and subducting plates are separate rigid plates in
  the torque balance, so A is resolvable on this grid.
- The 100–200 Myr samples are not fully stationary (results.md: the sweeps still drift 2–5%).
  Two seeds per configuration: the shares are indicative, not tested.

## Diagnostic runs

- `agent-scratch/diagout/{p1350,p1550,p1550nodrag,p1550novisc,p1550share95}` and
  `agent-scratch/diagout2/…` (with the trench kinematics), in the worktree.
- Code: commit 2bdc128 on the local branch `tmp/issue-208-korenaga-diag`. It is not pushed and
  not for merge.

## References

- Bevis, M. (1986), The curvature of Wadati-Benioff zones and the torsional rigidity of
  subducting plates, *Nature* 323, 52–53.
- Buffett, B. A. (2006), Plate force due to bending at subduction zones, *JGR* 111, B09405.
- Capitanio, F. A., Morra, G. & Goes, S. (2007), *EPSL* 262, 284–297.
- Christensen, U. (1985), Thermal evolution models for the Earth, *JGR* 90, 2995–3007.
- Conrad, C. P. & Hager, B. H. (1999a), Effects of plate bending and fault strength at
  subduction zones on plate dynamics, *JGR* 104, 17551–17571.
- Conrad, C. P. & Hager, B. H. (2001), Mantle convection with strong subduction zones, *GJI*
  144, 271–288.
- Gurnis, M. (1989), A reassessment of the heat transport by variable viscosity convection with
  plates and lids, *GRL* 16, 179–182.
- Howard, L. N. (1966), Convection at high Rayleigh number, *Proc. 11th Int. Congr. Appl.
  Mech.*, 1109–1115.
- Levitt, D. A. & Sandwell, D. T. (1995), *JGR* 100, 379–400.
- Phipps Morgan, J. (1997), *EPSL* 146, 213–232.
- Davies, G. F. (1980), Thermal histories of convective Earth models and constraints on
  radiogenic heat production in the Earth, *JGR* 85, 2517–2530.
- Davies, G. F. (2009), Effect of plate bending on the Urey ratio and the thermal evolution of
  the mantle, *EPSL* 287, 513–518.
- Herzberg, C., Condie, K. & Korenaga, J. (2010), Thermal history of the Earth and its
  petrological expression, *EPSL* 292, 79–88.
- Hirth, G. & Kohlstedt, D. L. (1996), Water in the oceanic upper mantle: implications for
  rheology, melt extraction and the evolution of the lithosphere, *EPSL* 144, 93–108.
- Irvine, D. N. & Schellart, W. P. (2012), *JGR* 117, B06405.
- Korenaga, J. (2003), Energetics of mantle convection and the fate of fossil heat, *GRL* 30,
  1437.
- Korenaga, J. (2006), Archean geodynamics and the thermal evolution of Earth, *AGU Geophys.
  Monogr.* 164, 7–32.
- Korenaga, J. (2008b), Plate tectonics, flood basalts and the evolution of Earth's oceans,
  *Terra Nova* 20, 419–439.
- Korenaga, J. (2008a), Urey ratio and the structure and evolution of Earth's mantle, *Rev.
  Geophys.* 46, RG2007.
- Korenaga, J. (2010), Scaling of plate tectonic convection with pseudoplastic rheology, *JGR*
  115, B11405.
- Korenaga, J. (2013), Initiation and evolution of plate tectonics on Earth: theories and
  observations, *Annu. Rev. Earth Planet. Sci.* 41, 117–151.
- Korenaga, J. & Jordan, T. H. (2002), Onset of convection with temperature- and
  depth-dependent viscosity, *GRL* 29, 1923.
- Korenaga, J. & Karato, S. (2008), A new analysis of experimental data on olivine rheology,
  *JGR* 113, B02403.
- Labrosse, S. & Jaupart, C. (2007), Thermal evolution of the Earth: secular changes and
  fluctuations of plate characteristics, *EPSL* 260, 465–481.
- Leng, W. & Zhong, S. (2010), *EPSL* 297, 154–164.
- Rose, I. R. & Korenaga, J. (2011), *JGR* 116, B06404.
- Schubert, G., Stevenson, D. & Cassen, P. (1980), *JGR* 85, 2531–2538.
- Schubert, G., Turcotte, D. L. & Olson, P. (2001), *Mantle Convection in the Earth and
  Planets*, Cambridge University Press.
- Seales, J., Lenardic, A. & Moore, W. B. (2019), *JGR Planets* 124, 2213–2232.
- Wu, B., Conrad, C. P., Heuret, A., Lithgow-Bertelloni, C. & Lallemand, S. (2008), *EPSL* 272,
  412–421.

## Review

An independent review (fresh agent, 2026-12-11) recomputed the lid table and the budget from
the logs (all numbers reproduce) and checked the citations and code references. Taken in:

- the per-age normalisation of the bending (difference 2, §2, candidate B);
- net power accounting and the unevaluated collision term (§3);
- the mantle-flow feedback and the frame caveat on the trench kinematics (§3);
- the hydration hypothesis cited to Korenaga 2008b (*Terra Nova*);
- Conrad & Hager's 60% as a per-slab share, and the 40% figure as Conrad & Hager 2001;
- Korenaga & Jordan 2002;
- the bending estimates labelled as numerical or laboratory models;
- references completed.
