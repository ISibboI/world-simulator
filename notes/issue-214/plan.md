# #214: weaker non-cratonic continental lithosphere — plan

> **Revised after the [plan review](plan-review.md)** — see "Revision" at the end; it
> supersedes the earlier sections where they differ (normalisation, keel, collision fronts).

Background: #144 ([causes.md](https://github.com/ISibboI/world-simulator/blob/agent/issue-144/notes/issue-144/causes.md),
[results.md](https://github.com/ISibboI/world-simulator/blob/agent/issue-144/notes/issue-144/results.md)),
main 875afa7. Literature from memory is marked *mem.*

## Problem

`weak_zones::lithosphere_strength` (the proxy used by stress breakup, min-cut splits and
collision bands) has no lasting continental term. Every continent without a recent event is as
strong as 100 Myr old ocean; orogenic weakening is a linear `1 − 0.75·orogenic` that heals
with τ = 200 Myr; initial continents all start at full strength (40 % of continental cells at
s ≥ 0.95 at 100 Myr); thin initial coasts (~22 km) stay at s ≈ 0.63 forever (`basement / 35 km`).
`Simulation::sheet_strength` uses a different recipe (× 0.5 for continents, `(35 km/h)²` for
thick crust, no thin-crust weakening, oceanic floor 0.35).

## Physics

The depth-integrated strength of continental lithosphere is set by its geotherm: competent
upper crust down to the ~350–400 °C isotherm (quartz/feldspar creep) and a competent mantle lid
from the Moho down to the ~700 °C isotherm (olivine). Where both layers are decoupled by a weak
lower crust, the effective elastic thickness is `Te = (h_c³ + h_m³)^{1/3}` (Burov & Diament
1995). With a conductive geotherm across a thermal lithosphere of thickness L (base 1330 °C),
`h_c = min(L·400/1330, h_crust)`, `h_m = max(L·700/1330 − h_crust, 0)`.

- Hot lithosphere of young mobile belts and back-arcs: L ≈ 50–60 km (Hyndman, Currie &
  Mazzotti 2005; Currie & Hyndman 2006, *mem.*): the 700 °C isotherm lies above the Moho, no
  mantle lid, Te ≈ 18 km.
- Cratons: L ≈ 200–250 km: Te ≈ 90–100 km. Observed: Te > 60–100 km under cratons, < 20–30 km
  in Phanerozoic belts (Audet & Bürgmann 2011; Pérez-Gussinyé et al. 2009, *mem.*); integrated
  strength 10¹³–10¹⁴ vs 10¹²–10¹³ N/m (Kusznir & Park 1987; Burov 2011; Jackson 2002, *mem.*).

The relative strength `C = Te(L)/Te(L_craton)` is then 0.18 (L = 60 km), 0.33 (100), 0.51
(150), 0.74 (200), 1 (250 km). Checked numerically: adding crustal heat production
(exponential, A₀ = 1–2 µW/m³, D = 10 km) or choosing 350/650 °C instead of 400/700 °C changes
C by ≤ 0.03 (script `te.py`), so the closed form with a linear geotherm is used.

**Thermotectonic state.** After an orogeny the lithosphere re-thickens by conduction from L₀ ≈
60 km towards L_c = 250 km; the first mode decays with `τ = L_c²/(π²κ) = 200 Myr` — exactly the
existing `OROGENIC_HEALING_TIME`, and `Crust::orogenic` (1 at the event, `exp(−t/τ)` later,
mixed by mass) is exactly this normalised thermal deficit. So the lithosphere thickness is
`L = L_c − (L_c − L₀)·orogenic`, and C(orogenic) replaces the linear orogenic term: fresh belt
0.18 (was 0.25), after 100 Myr 0.50 (0.55), 300 Myr 0.78 (0.83), 500 Myr 0.92 (0.94). Healing
over ~300–500 Myr as in the brief; Currie & Hyndman 2006: regions with a thermotectonic age
> ~300 Ma are cold and thick.

Why heal towards *craton* and not a lasting fertile-lithosphere ceiling? The run spans 4.0 →
3.0 Ga, the era in which Archean lithosphere — depleted by the high-degree melting of a hotter
mantle — stabilised into cratons after its last orogenies (cratonisation of Kaapvaal, Pilbara,
Superior ~3.1–2.6 Ga, typically 100–300 Myr after their last major orogeny/granite bloom;
Jordan 1978; Lee, Luffi & Chin 2011, *mem.*). A permanent fertile-vs-depleted keel tracer would
be the next step if later eras are simulated (see "Not done").

**Initial field.** The planet is ~0.5 Gyr old at the start (epoch 0 ≈ 4.0 Ga): no continental
lithosphere can have a thermotectonic age above ~400–500 Myr (oldest zircons 4.4 Ga, Wilde et
al. 2001; oldest rocks ~4.0 Ga, Bowring & Williams 1999, *mem.*). Cratons were only beginning to
form. The initial continents come from a field of large random "craton" nuclei
(`generation::continents`, Gaussian `exp(−x²)` caps) plus fBm detail. Each initial continental
cell gets a thermotectonic age `a = A_MAX · n`, `n` = the nucleus term (0–1), `A_MAX` = 400 Myr,
and `orogenic = exp(−a/τ)`: nucleus centres d ≈ 0.14 (C ≈ 0.86, still stabilising), their
edges (x = 1) d ≈ 0.48 (C ≈ 0.55), the seams between nuclei, peninsulas and microcontinents
(young accreted belts) d → 1 (C ≈ 0.2). `orogeny` stays `NO_OROGENY` (marble decarbonation
reads it). The initial continental area is not changed; only its strength history.

**Crust thickness.** Thick crust: `(35 km/h)²` above 35 km (hot radiogenic lower crust
replaces the strong mantle lid; the sheet's existing term, now in the proxy too). Thin
(stretched) crust: no lasting term — the stretching weakens through the thermal age (birth
reset by McKenzie β) and the rift fabric; once cooled, thin crust over a mantle lid is not
weaker (in the Te model it is stronger, capped at 1). This removes the `basement/35 km`
thinning term (coasts at ~0.63 forever).

## Changes

1. `weak_zones`:
   - `orogenic_strength(d)` → the Te model above (constants with physical basis:
     L₀ 60 km, L_c 250 km, 400 °C, 700 °C, 1330 °C, 35 km reference crust; `SUTURE_WEAKENING` removed).
   - `StrengthTerms.thinning` → `crust`: `(35 km/h)²` for thick continental-origin crust, 1 otherwise.
   - `lithosphere_strength = max(0.05, thermal · crust · C(orogenic) · fabric(rifted))`.
   - Docs: `Crust::orogenic` becomes the thermotectonic deficit (orogeny, sutures, accretion,
     sheet shortening, initial belts).
2. `sheet_strength` = `lithosphere_strength`, with the oceanic floor (0.35) kept for crust not of
   continental origin (ridges are boundaries; the sheet must not deform young sea floor —
   a sheet-specific kinematic choice, not a strength). `sheet.continental_strength` (0.5)
   removed: the Te model is the continental factor. Old cratons go from 0.5 to 1 in the sheet
   (rigid either way, 2×10³¹ vs 3×10²⁹ Pa·s·m > 10²⁸); fresh 35 km belts 0.125 → 0.18.
3. Initial field in `Simulation::new` (`generation::continents` also returns the nucleus term).
4. Viewer: the "Thinning" term becomes "Thick crust", "Orogenic" becomes "Mobile belts"
   (thermotectonic); same storage (no codec layout change), labels and docs updated.
5. Cherry-pick the `split_boundary` diagnostic (8804b32); its `thinning` column now carries
   the thick-crust term. Keep it in the PR (logging only, debug target).

Not done: lower-plate rings at collisions (#144 option D; the foreland is physically strong and
the full-strength fronts were mainly the start transient, which the initial field addresses),
plume melt weakening (#216), #215, a compositional keel tracer, hotter Archean mantle.

## Evaluation

Barren default, 8 seeds × 1000 Myr, `--snapshot-interval 100 --cell-dump`,
`RUST_LOG=info,split_boundary=debug,world_simulator::tectonics::breakup=debug`, against the #144
runs on main+diagnostic (same commit base, logs kept in `agent-scratch/runs1` of the #144
worktree; cell-dump numbers from #144 results.md). With `cells.py` / `splits.py` /
`largest.py` from #144 (category `c_thin` becomes `c_thick`):
- breakups through belts vs ridge flanks (split table), weak-zone composition;
- largest plate (mean, max), plate count, supercontinent dispersal (largest continental mass);
- collision length, felsic balance, sea level, land, temperature, pCO₂, carbon closure, runtime;
- sheet deformation share and sheet splits (the sheet changes too).

Expected: stress breakups shift from ridge flanks to continental belts; continental full-strength
share at 100 Myr well below 40 %; largest plate smaller or unchanged. Risk: more continental
fragmentation and more sheet stiffness in thin fresh belts.

## Revision (after the plan review)

| Review point | Decision |
|---|---|
| R1 normalisation | **One scale with the ocean.** The proxy's ocean term is ∝ thermal thickness ≈ Te of oceanic lithosphere, normalised at 100 Myr. The continental term is now `Te(L, h) / Te_ocean(100 Myr)`, capped at 1, with Te_ocean = depth of the 700 °C isotherm of the 110 km plate (95–125 km: Stein & Stein 1992; Parsons & Sclater 1977) = 57.9 km. Fresh belt 0.31 ≈ 11 Myr ridge flank (0.33); cratons ≥ 1 → 1 = old ocean. |
| R2 Te vs integrated strength | Te kept: the ocean term (`√age`) is ∝ thickness too, and `breakup.strength` is calibrated on that scale; squaring only the continent would mix measures. Squaring both would change the ocean too (out of scope). |
| O3 healing to craton | With one scale, healing to 250 km would restore full strength within ~170 Myr (stronger than main). **Added a cratonic keel tracer `Crust::craton`** (0–1, mass-mixed like `orogenic`): steady thickness `L_ss = L_plate + craton·(L_c − L_plate)`; fertile lithosphere is held at the plate thickness by small-scale convection (Parsons & McKenzie 1978; Jordan 1978), so it heals only to 0.63; cratonic keels to 1. Initial keel = the generator's craton term. No keel formation or destruction (limitation, noted). |
| R3 sheet | Unification kept (brief). With the new scale: old fertile continents 0.5 → 0.63, cratons 0.5 → 1 (rigid both), fresh 35 km belts 0.125 → 0.31 (rigid threshold 0.28), 45 km belts 0.076 → 0.19. Quantified in the runs (deforming share, crust > 50 km, land, sea level) **plus an attribution run with the old sheet** (`--set sheet.continental_strength` is gone, so via a temporary commit). |
| R4 thick crust | Te now uses the actual crust thickness (Moho depth). `(35/h)²` kept on top: the steady geotherm misses the transient heating of thickened radiogenic crust (England & Thompson 1984), which is what makes orogens collapse; for hot belts (no mantle lid) Te hardly depends on h, so there is little double counting. Band localisation is bounded by `MIN_BAND_STRENGTH` 0.5. |
| R5 meaning of `orogenic` | Documented as a thermotectonic-reworking proxy (thermal + hydration/fabric), healing with one τ = 200 Myr. |
| O1/O2 | Stretching and plumes keep acting through the thermal term only (no double counting: they do not touch `orogenic`). |
| O4 initial field | d distribution reported (E1). |
| O5 | `breakup.strength` unchanged. |
| E1–E6 | s/d distributions, first-100-Myr breakups separately, sheet/thickness/flooding, attribution run, criteria below, unit tests updated. |

**Collision fronts (now required, #144 point 2):** the lower plate's continental cells next to a
continental collision contact are marked reworked (`orogenic = 1`, not `orogeny`, so marble
decarbonation timing is unchanged), one ring (~110 km ≈ the Lesser/Sub-Himalayan thrust belt of
the lower plate); the foreland beyond stays strong.

**Success criteria (against the #144 runs on main):** share of stress-breakup boundary on young
ocean clearly below 61 % and on continental belts above 19 %; continental full-strength share at
100 Myr well below 40 %; full-strength lower-plate collision fronts at 100–200 Myr well below
12–14 %; largest plate not larger (mean ~30 %, max 52 %); no regressions beyond noise in land,
sea level, temperature, pCO₂, carbon closure; runtime within ~10 %.

**Final decision on R3 (after the runs):** the unified sheet produced a plateau runaway in one of 8
seeds (thick crust on healed keels rigid in the sheet); the deforming plates keep main's recipe
(on the new state: deficit, fabric, thermal age) until the sheet is recalibrated on the new scale.
See [results.md](results.md).
