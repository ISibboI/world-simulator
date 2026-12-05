# #144: causes and options

Numbers: [results.md](results.md) (main at 875afa7 plus a logging-only diagnostic, barren
default, 8 seeds × 1000 Myr). Literature cited from memory (*mem.*); check before quoting
exact values.

## How the model computes strength

There are **two strength models**:

| | `weak_zones::lithosphere_strength` (the "proxy") | `Simulation::sheet_strength` |
|---|---|---|
| Used by | stress breakup (`breakup.rs`: `F·s` per metre of section), min-cut splits (initiation, plume rifts), collision-band weights (`deformation::band_strength`, floor 0.5), the render mode and the cell dump | the viscosity of the deforming plates (`B·s⁶`) |
| Thermal term | `√(strength_age / 100 Myr)`, ≤ 1, the same for ocean and continent | same |
| Composition | none | continental × 0.5 (`sheet.continental_strength`) |
| Crust thickness | stretched continent weaker: `min(basement / 35 km, 1)` | thick crust weaker: `(35 km / h)²` above 35 km; thin crust **not** weaker |
| Ocean floor | none (down to 0.05) | ≥ 0.35 (`sheet.oceanic_min_strength`) |
| Orogenic, rift fabric | × (1 − 0.75·orogenic) × (1 − 0.5·rifted) | same |
| Magma | not in `s`; breakup multiplies the *opening* strength by `magma_weakening` (0.1 at full plume supply) | viscosity × magma factor |

So the sheet already treats continental lithosphere as weaker than oceanic and keeps young sea
floor fairly strong, while the proxy that decides where plates **break** does the opposite:
young ocean is the weakest lithosphere outside ridges, and every continent whose thermal age is
above 100 Myr is as strong as 100 Myr old ocean. Continental crust starts with `birth = −1000`
(thermally old); only stretching (`birth` reset by McKenzie β), plumes (`reheated`), orogeny and
the rift fabric weaken it.

## What the strength of real lithosphere depends on (physics the proxy is missing)

The integrated strength of a lithosphere is the integral of its yield-stress envelope: brittle
(Byerlee) friction in the cold top, power-law creep below, each layer with its own rheology
(Kohlstedt, Evans & Mackwell 1995; Burov 2011; Bürgmann & Dresen 2008, *mem.*).

1. **Thermal state and age.** Oceanic lithosphere: the base of its mechanical layer follows the
   ~600 °C isotherm, whose depth grows as √age (half-space / plate cooling; elastic thickness
   ≈ the 600 °C isotherm, Watts 2001; McKenzie, Jackson & Priestley 2005, *mem.*). The proxy's
   `√(age/100)` is a fair *relative* model for the ocean. For continents, the relevant age is
   the **thermotectonic age** (last major heating), and the geotherm also depends on crustal heat
   production; regions younger than ~300 Ma have hot, 50–60 km lithosphere, older ones
   150–250 km (Hyndman, Currie & Mazzotti 2005; Currie & Hyndman 2006, *mem.*). The model
   gives every unheated continent the old-ocean thermal state.
2. **Composition and rheology.** Oceanic lithosphere is olivine all the way up (6–7 km of
   basalt/gabbro, also strong), mostly dry below the alteration zone: for a given geotherm it is
   the strongest kind (Kohlstedt et al. 1995). Continental lithosphere has 30–45 km of
   quartz/feldspar crust, which creeps at a fraction of olivine's stress above ~300–400 °C; with
   a warm Moho (> ~600 °C) the lower crust is weak and the mantle lid thin, and wet olivine
   (hydrated mantle of mobile belts and former back-arcs) is ~10× weaker again (Hirth &
   Kohlstedt 2003; Bürgmann & Dresen 2008, *mem.*). Thicker crust is weaker (more weak quartz,
   hotter Moho): the sheet's `(h₀/h)²`. Thin crust over a cooled mantle lid is *stronger* per
   unit thermal state, not weaker (passive margins, once cool, are strong).
   Integrated strengths: old ocean and cratons ~10¹³–10¹⁴ N/m; Phanerozoic continental
   lithosphere ~10¹²–10¹³ N/m (Burov & Diament 1995; Burov 2011; Jackson 2002, *mem.*). So
   **young ocean (10–50 Myr) is comparable to or stronger than non-cratonic continental
   lithosphere**, not weaker, which is why oceanic plates break internally so rarely (Wilson
   cycle: rifts open in continents, along old belts; Wilson 1966; Buiter & Torsvik 2014).
3. **Cratons vs mobile belts.** Elastic thickness of continents is bimodal: > 60–100 km under
   Archean–Proterozoic cratons, < 20–30 km in Phanerozoic mobile belts and orogens, with sharp
   steps at their edges (Audet & Bürgmann 2011, *mem.*; Pérez-Gussinyé et al. 2009). Cratons
   are cold and **compositionally** buoyant and dry (depleted, low-Fe, dehydrated keels; Jordan
   1978; Lee, Luffi & Chin 2011, *mem.*), so they stay strong regardless of tectonic events
   around them. Rifts nucleate in the mobile belts around cratons (Vauchez et al. 1998; Tommasi
   & Vauchez 2001; East African Rift around the Tanzania craton).
4. **Inheritance.** Sutures and old belts stay weak long after their thermal anomaly has gone:
   mantle-lithosphere fabric (olivine CPO, viscous anisotropy; Tommasi & Vauchez 2001), crustal
   shear zones, hydrated and metasomatised mantle, compositional heterogeneity
   (Heron, Pysklywec & Stephenson 2016; Manatschal et al. 2015; Buiter & Torsvik 2014, *mem.*).
   The model has a decaying `orogenic` (τ = 200 Myr) and `rifted` term; the permanent part is
   not modelled.
5. **Strain weakening.** Faults and shear zones soften with strain (friction loss, grain-size
   reduction, fabric; Huismans & Beaumont 2003; Bercovici & Ricard 2012, *mem.*). The model
   has it for extension (`rifted`) and for sheet shortening (`orogenic += shortening`); not for
   shear (transforms) or for the lower plate of a collision.

## Point 1: young ocean dominates the weak zones

Measured ([results.md](results.md#1-weak-zones-by-type)): young ocean (< 50 Myr) is 55–67 % of the
weak lithosphere (67–78 % at 100 Myr), orogenic belts 16–23 %. Stress breakups put 61 % of their
new boundary cells on young ocean (mean s 0.33, ~11 Myr, i.e. along ridge flanks) and 19 % on
orogenic belts; 61 % of stress breakups are purely oceanic.

Causes, in order of weight:

1. **No compositional term in the proxy (main cause).** `lithosphere_strength` uses the same
   `√(age/100 Myr)` for ocean and continent and nothing else for composition. So every
   continent whose thermal age is > 100 Myr (all initial continents, `birth = −1000`) is as
   strong as 100 Myr old ocean, and young ocean is the weakest lithosphere outside ridges. In
   nature the order is roughly: old ocean ≈ craton (10¹³–10¹⁴ N/m) > young ocean (> ~10 Myr)
   ≳ Phanerozoic continent (10¹²–10¹³ N/m) > hot, thick or hydrated mobile belts and rifts
   (Burov 2011; Kohlstedt et al. 1995; Jackson 2002; Audet & Bürgmann 2011, *mem.*). The
   proxy only weakens continents through *events* (orogeny, stretching, plumes), which then
   heal (`OROGENIC_HEALING_TIME` = 200 Myr, thermal age 100 Myr) back to s = 1. There is no
   lasting difference between craton and mobile belt (the thermotectonic age and the
   compositional keel), and no quartz-rich-crust weakening.
2. **Inconsistency with the sheet.** `sheet_strength` already has `continental_strength = 0.5`,
   `(35 km/h)²` for thick crust, and an oceanic floor of 0.35 — physically closer — but only
   for the viscous deformation, not for where plates break. The deforming plates thus see weak
   continents and strong young ocean, the breakup the opposite.
3. **The young-ocean part itself is not the error.** Young sea floor *is* weaker than old sea
   floor: its mechanical thickness grows as √age, and brittle strength grows even faster with
   thickness (∝ h², Byerlee friction rising with depth), so `s ∝ h` if anything overestimates
   10 Myr old ocean. Ridges are weak. The issue is only the comparison with continents. That
   most new boundaries hug existing ridges (s 0.33 ≈ 11 Myr) is partly a grid effect: a ridge
   is 1–2 cells (110–220 km) wide and the break may wander 3 cells from the overloaded section,
   so a ridge-parallel strip is a cheap path. On Earth this resembles ridge jumps and microplates
   (Easter, Juan Fernández), which do occur but are small.
4. **Thinning term relative to a fixed 35 km** (`REFERENCE_CONTINENTAL_THICKNESS`): thin
   continental crust counts as weak even after its lithosphere has cooled (the sheet says the
   opposite, rightly: cooled thin crust over a thick mantle lid is strong). It never heals:
   the initial continents are ~22 km thick at their coasts (factor ~0.63 while thermally old),
   so their margins are weak from the start and stay so. Minor: basement median 33–34 km,
   `c_thin` 7–15 % of the weak lithosphere with median s ~0.8; weak by thinning alone 4–8 %.
5. **Young ocean floor.** The model's ocean is younger than Earth's (median crust age
   38–44 Myr vs ~60 Myr, *mem.*), so more of it is below 56 Myr (s < 0.75): a part of the
   share is the ocean-age distribution, not the proxy.

Why it matters for #214: the largest plate (30 % mean, up to 52 %) is 70–80 % continental with
continental strength p50 0.68–0.84 — already weakened by events, but its weakest sections still
cost about twice a young-ocean section, and only plates rich in young ocean break often.

## Point 2: one side of collision fronts unweakened

Measured ([results.md](results.md#2-collision-fronts)): 14 % / 12 % of continental collision
front cells at full strength at 100 / 200 Myr, 1–3 % from 400 Myr on; ≥ 95 % of them on the
**lower** plate, mostly never deformed; crust ~35 km (not thickened).

Causes:

1. **Only the overriding plate is marked.** In `boundaries.rs`, a collision stacks the lower
   plate's crust onto a band of the overriding plate and `mark_orogeny` marks the band cells it
   thickens (> 35 km, ≥ 1 % strain). The lower plate's remaining front cells are marked only by
   `mark_suture` when the plates merge or a terrane is accreted, by sheet shortening (rare: an
   undeformed continent is rigid in the sheet, viscosity 2×10³¹ × 0.5⁶ ≈ 3×10²⁹ Pa·s·m >
   10²⁸), or by earlier events.
2. **It is partly physical and partly grid.** The lower plate's deformed leading edge (thrust
   belt, underthrust crust — the Himalaya are largely Indian crust) is exactly the crust the
   model removes and stacks onto the upper plate, so the next lower-plate cell is the foreland,
   which on Earth is flexed but strong (Indian shield, elastic thickness ~40–80 km under the
   Ganges foreland; Jackson, McKenzie & Priestley 2008, *mem.*). The weak suture zone on the
   lower side is narrower than a cell.
3. **The front advances into the never-marked lower plate.** Every step the lower plate's
   contact cells are consumed and stacked onto the upper plate, so its new front cell is the
   next, undeformed one; this is also why these cells have ~35 km crust, not thickened crust.
4. **Start transient.** Initial continents carry no orogenic history; once collisions have
   cycled through, most lower-plate fronts are weak from earlier events (78–90 % below 0.5 from
   500 Myr on). The #55 triage's 2–3 % was a late-time figure.
5. Minor details: band cells at `max_crust_thickness` (75 km) get no share and are not
   re-marked while the collision continues; the spill is never marked.

## Point 3: plume weakening

Measured ([results.md](results.md#3-plume-weakening)): plume-reset lithosphere 4–12 % of the
planet, median s 0.5–0.75 (2–4× the area of #101, weaker); the reset alone makes 2–6 % of the
weak lithosphere.

Causes: the thermal reset is to 25 Myr (s 0.5) at the head centre, tapering as `1 − (d/R)²`
and with flux; after 20 Myr only the tail (500 km) heats; reset lithosphere recovers within
100 Myr; on young ocean it does nothing. The main plume weakening is not in `s` at all: the
magma weakening (× 0.1, opening only, mantle frame) applies only in the breakup analysis.
Physics: thermal rejuvenation of oceanic swells is small (normal heat flow on the Hawaiian swell,
Von Herzen et al. 1989; swells are mostly dynamically supported, Ribe & Christensen 1994, *mem.*);
continental plume heads weaken mainly through melt and metasomatism — a few % melt cuts creep
strength by ~10× (Kohlstedt & Zimmerman 1996; Hirth & Kohlstedt 2003) — which is #216. The
thermal part is plausible as is.

## Options

| # | Option | Physics | Effort | Risk | Covered by |
|---|---|---|---|---|---|
| A | **Compositional/thermotectonic term for continental lithosphere in the proxy**: cratons (long since their last tectonic event, thick cold lithosphere) keep s ≈ 1; non-cratonic continental lithosphere (orogenic, accreted, stretched or plume-heated within the last ~300–500 Myr) gets a persistent factor ~0.1–0.4 that heals on the thermotectonic time scale (Currie & Hyndman 2006) | strong (Audet & Bürgmann 2011; Burov 2011) | medium | plate count / continental fragmentation; recalibration of `breakup.strength` should not be needed but must be checked | **#214** |
| B | One strength function for sheet and breakup (the proxy gets the sheet's continental factor and thick-crust weakening; the sheet gets the thermotectonic term; drop the "thin = weak" term for cooled crust) | consistency | small–medium, with A | changes the deforming plates too | do inside #214 |
| C | Integrated yield-strength envelope from a geotherm (Moho temperature from crust thickness, heat production and thermal age; quartz/wet- or dry-olivine creep laws) instead of factors | best | high | many parameters, cost per step | later, if A is not enough |
| D | Mark the first 1–2 rings of the lower plate behind the collision contact as orogenic (its thinned leading edge and the lower side of the suture; at 110 km one ring already spans a margin thrust belt) | moderate (foreland interior stays strong) | small | low | not covered; can ride along with #214 |
| E | Melt weakening of sliding/closing above plumes | strong | small–medium | plume rifts may become common | **#216** |
| F | Larger thermal plume reset (younger centre age) | weak (swell heat flow argues against) | trivial | tuning | not recommended |
| G | Make young ocean stronger (an oceanic floor in the proxy as in the sheet) | weak as a fix: young ocean is weaker than old ocean | trivial | hides the real cause | not recommended; A fixes the ordering |

## Recommendation

- **Point 1 is real and is #214's job** (option A, with B). Young ocean being weak is fine; the
  missing piece is that non-cratonic continents should be weaker than young ocean and cratons
  should not be. Re-measure with this diagnostic afterwards: expected outcome, stress breakups
  shift from ridge flanks to continental mobile belts, `c_orog`/non-cratonic categories > young
  ocean in the weak zones.
- **Point 2 is mostly a start transient plus a sub-grid lower-plate suture**; physically the
  foreland is strong. Option D is a cheap addition to #214 (or skip it).
- **Point 3: no change to the thermal reset;** the plume weakening that matters is melt
  weakening, #216.
- **Close #144 as superseded by #214 (points 1, 2) and #216 (point 3)** once #214's brief
  includes the items below; nothing in #144 needs its own PR.

## What #214 should implement (from this investigation)

1. A persistent **non-cratonic factor** in `lithosphere_strength` for continental lithosphere,
   from tracked state: a thermotectonic age = time since the last orogeny (`orogeny`),
   stretching (`birth`) or plume heating (`reheated`), healing over ~300–500 Myr (not the
   200 Myr `orogenic` decay or the 100 Myr plate-model age). Target ordering: non-cratonic
   continent (~0.1–0.4) ≲ young ocean (0.3–0.7) < craton ≈ old ocean (1).
2. **Initial cratons and belts**: initial continents have no history (all s = 1 now; 40 % of
   continental cells at full strength at 100 Myr). Give the start an initial thermotectonic age
   field (old cratonic cores, younger belts between them), else everything starts as craton.
3. **One strength function** for the breakup proxy and `sheet_strength` (continental factor,
   `(35 km/h)²` for thick crust, no permanent weakness for thin but cooled crust).
4. Optional: mark the first 1–2 lower-plate rings at collision contacts as orogenic.
5. Check with the `split_boundary` diagnostic (this branch) and `cells.py`: share of stress
   breakups through continental belts vs ridge flanks, weak-zone composition, largest plate,
   plate count, against these runs (8 seeds × 1000 Myr).
