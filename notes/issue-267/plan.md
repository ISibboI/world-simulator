# #267: layered crust — plan

Stacked on #266 (PR for #263, head 51a95f3). Project goal: an Earth-like planet, not Earth.
Physics over tuning; columns are ~110 km cell means. Barren preset, epoch-0 start, no initial
sediment.

Sebastian's decisions (2026-12-06): a per-sample stack of layers, several supported, initialised
with 2 (felsic-dominated upper blend over mafic-dominated lower blend); on the layers: thermal
lag, erosion from the top (sediment carries the composition), basal melting; eclogite
foundering moves onto the layers; arc composition as in #266 but placed physically (melt up,
cumulates at the base); K a parameter (default 2, show K = 3); every merge rule conserves mass,
felsic mass and carbon exactly.

## 1. Data structure

### `Layers` (new `src/tectonics/layers.rs`)

```rust
pub const MAX_LAYERS: usize = 3;          // capacity; K = TectonicParams::crust_layers ≤ 3
pub struct Layers { len: u8, share: [f64; MAX_LAYERS], felsic: [f64; MAX_LAYERS] }
```

- Ordered top to bottom. `share[i]` is the layer's **mass fraction of the crystalline column**
  (Σ = 1), `felsic[i]` its felsic mass fraction (the two end members of #263: felsic = upper
  crust, 66.6 wt% SiO₂; mafic = basalt/gabbro).
- All layers of a column share the column's density (`Crust::density` stays the one isostatic
  density, unchanged from main/#266), so a layer's thickness is `share × thickness` and depth
  fractions equal mass fractions. Densities stay independent of the composition, as on main:
  isostasy, `is_continental`, subduction resistance are untouched by the layering (only by what
  the processes remove or add).
- **`Crust::felsic` (field) is removed**; `Crust::felsic()` = Σ share·felsic derives the old
  scalar for every existing consumer: `continental_share()` (thresholds, weathering, O₂,
  regolith, colours, viewer flag), radiogenic heat (`moho_temperature`), `basement()`,
  `is_continental_origin`, FloorMix, statistics, dumps. Removing the field makes the compiler
  find every writer; nothing can set the bulk without the layers.
- `metasediment`, `carbon` (altered, marble), `cohort` stay **per column** (metasediment and
  marble lie in the upper crust by construction already; the altered-crust carbon is a
  concentration of the whole column). Per-layer tracers can be added later (issue text: "later
  possibly"). Every layer operation keeps them as on #266.
- Size: +7 f64 per sample (layers) +1 (Moho temperature, §3) +1 (sediment composition, §4);
  Crust grows from 128 to ~200 bytes. Runtime is measured.

### Layer operations (all exact in mass and felsic mass; carbon is per column and untouched)

| operation | used by | rule |
|---|---|---|
| `uniform(f)` | ridge crust, plume crust | one layer |
| `continental()` | start continents | 2 layers, §1.1 |
| `add_top(M, m, layers, k)` | metasediment (burial, wedges), arc melt | new layers above; merge to k |
| `add_bottom(M, m, layers, k)` | arc cumulates, plume underplating, collision/shortening underthrust | new layers below; merge to k |
| `mix(M_a, a, M_b, b, k)` | sheet flow, crustal flow, rift stretching, gap healing, plate merges | relative depth, §2 |
| `remove_top(x)` | erosion (`thin_from_top`) | removes the top mass fraction x, returns its felsic mass fraction |
| `remove_bottom(x)` | thickness cap, subduction erosion (`thin_from_below`) | from the base |
| slice removal | outgoing lateral flow, rift donors, heal-gap donors, sheet outflow | a vertical slice: shares unchanged |
| `remove_mafic(i, m)` | foundering | mafic mass from layer i |
| `move_felsic_up(i, m)` | basal melting | felsic mass from layer i into layer 0 |
| `merge_to(k)` | after any operation that grows the stack | Ward's criterion, §2 |

`k` is `TectonicParams::crust_layers` (`--set crust_layers=3`), passed explicitly (no global
state; parallel tests may use different k).

### 1.1 Initial continents

Rudnick & Gao (2003) with the #263 end members: upper crust all felsic (31.7% of the mass),
middle 0.8 (29.6%), lower 0.2 (38.7%). Two layers: **upper = upper + middle, share 0.61,
felsic 0.905; lower share 0.39, felsic 0.20**; bulk 0.61·0.905 + 0.39·0.2 = 0.630 =
`CONTINENTAL_FELSIC` (start state and topography identical to #266). K = 3 starts from the same 2
layers (Sebastian: initialised with 2).

### 1.2 Additions (`CrustAddition` carries `layers`, a `Placement` and an optional Moho temperature)

- **Arcs** (#266 composition, placed physically): the net arc crust of bulk felsic `f_a`
  (0.63 on thickened crust, 0.25 intra-oceanic) is split into a melt part of the upper
  composition (0.905) **added on top** (volcanics and plutons of the upper/middle crust) and a
  cumulate part of the lower composition (0.2) **added at the base**, with the melt share
  `(f_a − 0.2)/(0.905 − 0.2)`: 0.61 for continental arcs, 0.071 for intra-oceanic arcs (IBM:
  a thin tonalitic middle crust over gabbro). The cumulates that founder during arc activity
  stay implied as on #266 (2 × the arc crust, a diagnostic), so this is the same mass and bulk
  composition as #266, now in the right place: erosion of an arc takes its felsic top, foundering
  its mafic base.
- **Collisions and shortening:** the lower plate's crust **underthrusts**: its whole stack
  (with its own layers, and the stacked sediment as a felsic-or-not top layer of it, §4) is
  added below the upper plate's stack, then merged down to K.
- **Accretionary wedges** (metasediment) and **burial metamorphism**: on top.
- **Plume crust** (LIPs): underplated at the base (most LIP volume is intrusive; flood basalts
  on continents would put mafic rock on top, a simplification noted).
- **Lateral crustal flow** of thick crust (a channel of the source column): mixed by relative
  depth with the source's layers.
- **Hidden/duplicated-sample residuals** in `apply_surface_changes` are surface changes: they go
  through `thin_from_top` / sediment like any other erosion.

### 1.3 History codec and viewer

- `CellInfo` gains `felsic` (bulk), `top_felsic` (exposed layer), `layers` count and `moho_temperature`
  (°C); the cell panel shows them ("crust layers: 0.91 / 0.20 felsic, Moho 610 °C").
  Codec `VERSION` 18 → 19, channels added. UI: two text rows in the existing panel, no new
  widgets (the touch-size and responsive rules of the UI guidelines are unaffected).
- The cell dump (`--cell-dump`) gains `top_felsic`, `bottom_felsic`, `upper_share`, `moho_t`.

## 2. Merge rule: by relative depth (chosen)

Two columns A (areal mass M_a) and B (M_b) mixed into one (a lateral mixture of cell shares,
i.e. a cell mean): cut both at the union of their layer boundaries in relative depth (mass
fraction from the top), mix each interval by mass, then merge neighbours down to K.

**Worked example** (K = 2): A = continent, M_a = 1, layers [0.61 @ 0.905, 0.39 @ 0.20];
B = oceanic crust, M_b = 0.25 (7 km at 2900 against 35 km at 2800 ≈ 0.21; 0.25 for round
numbers), one layer [1.0 @ 0].
- Boundaries: A {0, 0.61, 1}, B {0, 1} → intervals [0, 0.61], [0.61, 1].
- Interval 1: felsic (1·0.61·0.905 + 0.25·0.61·0)/(1.25·0.61) = 0.724, share 0.61.
- Interval 2: (1·0.39·0.2 + 0)/(1.25·0.39) = 0.16, share 0.39.
- Check: felsic mass 1.25·(0.61·0.724 + 0.39·0.16) = 0.630 = 1·0.630 + 0.25·0 ✓.

By layer index B's single layer would have gone wholly into the upper layer (upper
(0.552 + 0.25·0)/(0.61 + 0.25) = 0.642, lower 0.20): mafic crust pushed into the upper crust
and the lower crust left untouched. For two columns with different K or very different
proportions (a 7 km oceanic slice into a 60 km orogen) index mixing puts material at the wrong
depth. Relative depth is what a cell mean of laterally juxtaposed columns looks like at each
relative depth, needs no assumption about layer identity, and works for any K. It costs one
sort of ≤ 2K boundaries.

**Merging down to K** (stack too long after a mix or addition): repeatedly merge the adjacent
pair with the smallest Ward cost `m_i m_j/(m_i + m_j) (f_i − f_j)²` (the loss of compositional
variance, so similar or thin layers merge first); layers below a share of 1e-9 merge first.
The merged layer has the summed share and the mass-weighted felsic fraction: exact.
**Many contributors** (sheet flow, gap healing): pairwise, in their deterministic order, through an
accumulator of capacity 8 (merged by the same rule when full), then to K.
**Underthrusting**: concatenation (upper plate's stack over the lower plate's), then merge to K.

Test (`layers.rs`): the worked example; random stacks mixed in random orders and with
additions/removals conserve mass and felsic mass to 1e-12; mixing a column with itself returns it.

Expected side effect, said openly: with K = 2 every mix and merge blurs the layer boundaries a
little (a mild numerical diffusion of the composition profile). K = 3 shows how much this
matters.

## 3. Thermal lag

New per-sample state `Crust::moho_temperature` (°C; NaN = not yet set → the steady value at the
next update, used for new ridge crust and the start state, so the start is in equilibrium).

- The steady value `T_ss` is #266's `moho_temperature()` (steady continental geotherm or
  half-space cooling, plus radiogenic heat of the bulk felsic fraction), renamed
  `steady_moho_temperature`.
- Each step (in the deep-crust pass that also does the foundering):
  `T ← T_ss + (T − T_ss)·exp(−dt/τ)`, with **τ = 4h²/(π²κ)** (the slowest conductive mode of a
  layer of thickness h with a fixed-temperature top; κ = 10⁻⁶ m²/s): **35 km 16 Myr, 50 km
  32 Myr, 65 km 54 Myr, 70 km 62 Myr** (England & Thompson 1984: thickened crust reaches its
  peak temperatures 20–50 Myr after thickening). Thin oceanic crust (7 km, 0.6 Myr) is
  effectively steady, so ocean-floor cooling is not delayed.
- Thickness changes do not change T at once: a column thickened by stacking keeps its Moho
  temperature (the base is the old, cool base or the underthrust plate's base) and warms
  towards the hotter steady value of the thick column over τ; an eroded or thinned column
  cools over τ.
- Mixing: by mass (heat content), NaN contributions ignored. Underthrust crust brings its own
  Moho temperature; additions without a thermal state of their own (arcs, plume crust,
  metasediment) take the receiver's (no magmatic heat: sub-grid, as on #266; caveat).
- Used by: transition depth, foundering rate, basal melting. Not used by isostasy (the
  thermal uplift of the lithosphere stays `birth`-based).

## 4. Erosion from the top, sediment that carries its composition

- `thin_from_top` removes from the top layer down (metasediment first, as before) and returns
  the felsic mass removed. A continent erodes its 0.905 upper layer, an arc its melt top.
- **Sediment composition:** `Cohort` gains `mafic` (mafic mass fraction of the sediment; 0 =
  felsic, the old meaning, so `Cohort::NONE`, carbonate and all existing paths keep their
  behaviour). It mixes by mass and keeps its fraction on removal, like the carbonate fraction.
  Where sediment becomes crust (burial metamorphism, collision stacking, accretionary wedges)
  the new crust's felsic fraction is `1 − mafic` instead of 1.0. Metasediment (the tracer
  that marks crust formed from sediment, which `basement()` takes from the felsic part) counts
  only the felsic part of the converted sediment, so `metasediment ≤ felsic` holds.
- **Deposits:** the erosion model (`src/erosion.rs`) routes masses, not compositions. Deposits
  of a step get the mean composition of the material eroded in the previous step (bedrock from
  the layers plus removed sediment), corrected by the felsic still "in transit":
  `f_dep(n) = (F_eroded(n−1) + I(n−1)) / M_eroded(n−1)`, where `I` = Σ felsic eroded − Σ felsic
  deposited so far. Felsic crust + felsic sediment + I is then conserved exactly by the surface
  processes, and I stays bounded (one step of transit). Simplification, said openly: one global
  mean, so mafic sediment from arcs and islands can end up on continental shelves (rivers
  mostly stay on their plate). Routing a composition channel through the erosion is a larger
  change and left out.
- The material budget gains the felsic part of the sediment, so its line shows the
  mafic↔felsic conversion per phase: surface processes and metamorphism should convert ~0
  (the #266 artefact was +1.4–1.8 Gt/yr).

## 5. Eclogite foundering on the layers

Per sample, with the lagged Moho temperature T: transition depth as on #266; the eclogite is the
mafic part of each layer's portion below the transition depth (`Σ_i (1 − f_i) × thickness of
layer i below z_t`), not "all mafic at the base". Removal `E·(1 − e^{−r dt})` (rate as #261),
taken from the layers in proportion to their eclogite, at `max(MAFIC_DENSITY, ρ_column)` as on
#266. A continental lower layer of 0.2 felsic has 20% less eclogite than #266's pure mafic
base; the felsic part stays and moves up only by melting (§6). The #208 phase 3 hook
(`eclogite_mantle_temperature`) is kept as it is.

## 6. Basal melting

With a linear geotherm between the surface (10 °C) and T at the Moho, depth z is at
`T(z) = 10 + (T − 10) z/h`.

1. **Felsic melting (fluid-absent mica dehydration melting, 700–800 °C;** Clemens & Vielzeuf
   1987, Patiño Douce & Harris 1998): felsic material deeper than the felsic solidus depth (700 °C)
   is mobilised as melt with the fraction `φ_f = clamp((T(z) − 700)/100, 0, 1)` and rises into
   the top layer with the segregation time **τ_seg = 1 Myr** (melt extraction from partially
   molten crust is fast, 10⁴–10⁶ yr; Sawyer 1994, Brown 2007). Per layer i with the part below
   the solidus depth: `ΔF = F_i · portion_i · φ̄_f · (1 − e^{−dt/τ_seg})`. Mass moves from layer i to
   layer 0 (composition changes, mass and felsic mass conserved, density/isostasy unchanged).
   Self-limiting: a layer that has lost its felsic part has nothing more to melt.
2. **Mafic melting (amphibolite dehydration melting, 850–1000 °C;** Rapp & Watson 1995,
   Wolf & Wyllie 1994): below the eclogite transition (garnet stable: the residue is garnet
   pyroxenite/eclogite, denser than the mantle) mafic rock hotter than 850 °C yields a felsic
   (tonalitic, TTG) melt fraction `φ_m = 0.4 · clamp((T − 850)/150, 0, 1)` (10–40% at
   900–1100 °C). Coupled to the foundering: of the eclogite mass that founders in the step, the
   fraction φ_m separates as melt before the drip leaves and rises into the top layer as felsic
   material; only the residue `(1 − φ_m)` leaves the crust (ledger: eclogite foundering). This is
   "the dense residue feeds foundering" and the only mafic→felsic conversion of the model
   besides arcs (logged as `basal melt`).
3. Thresholds by temperature only, so it acts wherever the base is hot: with the steady geotherm
   the felsic solidus is reached at the base of ~50 km continental crust (T_ss ≈ 800 °C),
   mafic melting at ~55–60 km; with the lag only after tens of Myr.

**How much melt** (estimate for a 65 km continental column at its steady T ≈ 1180 °C): the
felsic solidus lies at 63% of the depth, so the lower layer (39%, 25 km at 0.2 felsic) gives
~5 km of felsic material to the upper layer within a few Myr; the eclogite below the
transition (~55 km at 1100 °C, ~10 km, 8 km of it mafic) founders with 40% of it rising as melt
(~3 km felsic) and 5 km of residue lost. On #266 the same column lost all 10 km. Global flux
estimate: #266's continental foundering was 2.6 Gt/yr; if a third of it happened hot enough,
~0.3 Gt/yr of melt would replace that much loss. The runs give the real number.

## 7. Process order per step

Unchanged except the deep-crust pass (`founder_eclogite` → `evolve_deep_crust`): per sample
(1) relax T, (2) felsic melting, (3) foundering with mafic melt extraction. Ledger: foundered
residue as `EclogiteFoundering`; melt is internal (diagnostics: felsic melt moved up, mafic
converted). The order relative to erosion and the substeps is #266's.

## 8. What else changes

- `remove_mafic_from_below`, `thin_from_*`, `add_crust*`, `basement()`, FloorMix and all mixing
  code (sheet `Mixture`, `stretch_rift_marking`, `heal_gap`, `add_crystalline`, crustal flow,
  boundaries' consumed-sample shares) go through `Layers` and a `ColumnMix` accumulator (layers
  + Moho temperature), replacing five copies of the same mass-weighted sums.
- `state_hash` hashes the layers and T (bulk felsic as before).
- `felsic_and_sediment()` and the composition log line: felsic in crust and in sediment;
  per-layer blends of continental crust (mass-weighted upper/lower felsic), melt fluxes.
- #266's caveat "some of the arc root founders twice" stays: the cumulate part at the base
  (0.39 of the continental-arc crust at 0.2) founders through §5 where the crust is thick and hot
  enough; with the lag this needs tens of Myr.

## 9. Evaluation

8 barren seeds × 1000 Myr, snapshots and cell dumps every 100 Myr
(`--duration 1000 --snapshot-interval 100 --cell-dump`):
- `main`: 2ec91d0 (new run; main moved since #266's baseline);
- `pr266`: #266's `final` runs (ff6b274; 51a95f3 differs only in a log line);
- `k2`: this branch, K = 2 (the PR); `k3`: `--set crust_layers=3`;
- budget runs: seeds 0–1 with `--material-budget` on k2 (and the #266 `final-mb` for reference).

Metrics: **continental volume over time** (dump class 0, km·cells; #266 −16% vs −4% on main at
1000 Myr); felsic fraction of continental crust and per-layer blends over time; eclogite
foundering (all, continental), felsic melt moved up, mafic melt converted; the mafic↔felsic
conversion per phase (material budget); crust > 50/60/75 km, thickest column, highest land and
land p50/p90/p99; sea level, land, T, pCO₂, plates; ledger closure and carbon closure; runtime.
Statistics: per-seed means over 500–1000 Myr, Mann–Whitney U on per-seed means (two-sided);
seeds added after a first look are tested as a separate batch. An independent evaluation by a
subagent before the PR.

Decision rule for K: K = 3 becomes the default only if it changes a headline metric
(continental volume, felsic fraction, foundering) by more than the seed spread and the change
is attributable to less blending; otherwise K = 2.

## 10. Unit tests

Layer algebra (conservation, worked example, Ward merge, self-mix identity); erosion takes the
top layer's blend and the sediment carries it; metamorphism of mafic sediment conserves felsic
mass; thermal lag (thickened column warms with τ, NaN → steady); felsic melting moves felsic
up and conserves mass; mafic melting converts φ_m of the foundered mass; underthrusting puts the
lower plate's crust below; K = 3 keeps 3 layers; the existing #266 tests (cap, foundering,
heat) adapted.

## 11. After the plan review (`plan-review.md`)

Changes made in response (numbers refer to the review's findings):
- **Felsic melting (blocker 1):** only felsic material above a residual fraction melts
  (`eclogite.residual_felsic`, default 0.2 = the lower layer's composition: the mafic granulite
  lower crust is already a residue). The start continents' lower layer therefore does not
  melt; what melts is fertile felsic material carried down (underthrust upper crust,
  metasediment, arc melt mixed down). The "~5 km" estimate of §6 is withdrawn: for the start
  composition the felsic melt is ~0, and the mafic melt of foundering eclogite (§6.2) is the
  main melt flux.
- **Deposit composition (blocker 2):** a same-step pool instead of the lagged formula.
  `apply_surface_change` returns the felsic and mafic mass it eroded (bedrock from the top
  layers, removed sediment with its mafic fraction) and the sediment it deposited; after all
  samples the deposits get `mafic / deposited` (at most the eroded mafic share), and whatever
  the deposits do not take (more eroded than deposited, clamping) stays in a transit pool
  (felsic and mafic) that the next step's deposits draw from and that the material budget
  counts with the felsic sediment. Exact. The dissolved clastic load (`exchange_carbonate`)
  removes clastic sediment with its mafic share: a real sink, booked in the surface phase.
  Per-plate pools were not done (rivers mostly stay on their plate; one global pool is the
  simplification).
- **Baseline (major):** this branch stays on #266 (8972099 + #266) and is not merged with
  main (not my branch to rebase; Sebastian holds #266). The evaluation therefore reports
  three references: main 2ec91d0 (new runs, includes #257), main 8972099 (#266's `base`, the
  same code base as this branch) and #266 (`final`). The codec version goes to **20** (main
  already uses 19).
- **K and ties (major):** `MAX_LAYERS = 4`, so K = 3 and K = 4 can be compared. Ties in Ward's
  cost merge the upper pair (first minimum, deterministic). Collisions and diffuse shortening
  both underthrust (`Placement::Bottom`); only lateral mixing uses relative depth.
- **Layer 0 / partly hot layers (major):** kept as is and documented (resolution effect,
  shown with K = 3/4); the residual fraction makes it much smaller, since a partly hot lower
  layer of the start composition has nothing fertile.
- **Latent heat (major):** melt (felsic and mafic) lowers the Moho temperature by
  `L/c · melt/column mass` (L = 3.5×10⁵ J/kg, c = 1100 J/(kg K)).
- **Thermal lag (major):** kept as absolute Moho temperature with a by-mass mix and a NaN
  sentinel (set at the first deep-crust pass, so the start is in equilibrium). Stretching heats
  advectively, but rifted crust is thin (20 km: τ ≈ 5 Myr), so the lag there is short; noted
  as a caveat rather than a thermal-thickness state.
- **Mafic melt (major):** the melt is added at the felsic end-member density (2719 kg/m³), so it
  adds volume; `eclogite.mafic_melt_fraction` (0.4) is a parameter, an ablation with
  `basal_melting=0` is run. The arc cumulate base (0.2 felsic, 39% of the continental-arc crust)
  can founder again where arcs thicken, as on #266 (caveat kept).
- **`Cohort::mafic`:** kept as a fraction of all sediment but bounded by `1 − carbonate` and
  carried by `remove_clastic` as part of the clastic sediment, which is equivalent.
- **Metasediment:** invariant `metasediment ≤ bulk felsic`; `basement()` removes the
  metasediment from the felsic part of the top layers (`Layers::remove_felsic_from_top`).
- **Evaluation (major):** ablations `lag0` (`eclogite.thermal_lag=0`) and `melt0`
  (`eclogite.basal_melting=0`) on K = 2, plus K = 3; the foundered mass by column thickness
  (< 40/40–45/45–50/50–55/55–65/> 65 km) is logged. **Prediction** (before the runs): the lag
  removes most foundering from transient thickening above 50 km but little from 40–50 km
  columns (#266's deficit was 34% from 40–45 km and 52% from 45–50 km, where τ = 21–32 Myr is
  shorter than the residence time); continental loss should fall from −16% towards −10%, not
  to main's −4%. If it stays well above main, the next suspects are the "all mafic below the
  transition is eclogite" assumption (plagioclase-rich granulite stays lighter) and the
  continental-arc cumulates foundering twice.
- Minor: radiogenic heat stays on the bulk felsic fraction (Sebastian: keep the scalar for heat);
  weathering sees the bulk too (likewise); a cell-info row ("Crust layers": top over bottom felsic,
  base temperature) without new widgets; a test constructor was not added, the test literals
  were converted.
