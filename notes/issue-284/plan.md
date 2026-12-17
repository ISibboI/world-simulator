# #284: heat-aware crust layer merges — plan

Issue: [#284](https://github.com/ISibboI/world-simulator/issues/284). Follows #282 (#278: per-layer
U/Th/K, melt/residue partition, latent heat), merged into main as b4b1c64.
Review: [review-plan.md](review-plan.md). Results: [results.md](results.md).

## 1. Problem

Each column keeps at most K = 4 layers. When an operation makes the stack longer (placements on
top or at the base, mixing by relative depth, the 8-layer mixing accumulator), adjacent layers
merge, cheapest first, by Ward's criterion on the felsic fraction `f` and the restite fraction `r`:

    cost(a, b) = m_a m_b / (m_a + m_b) · ((f_a − f_b)² + (r_a − r_b)²)

the loss of the column's within-layer variance in `(f, r)`. Since #282 every layer also carries
U, Th and K, and melting moves them up. The criterion does not see them, so an element-rich layer
(fresh melt, fertile metasediment) and an element-poor one of similar composition can merge, and
the merge moves heat downwards. For two adjacent layers of thickness `d_a` (above) and `d_b` and
heat production `H_a`, `H_b`, homogenising them conserves the heat but shifts its centroid; the
steady conductive Moho temperature (`T_M = T_s + q_M L/k + (1/k) ∫₀ᴸ z H(z) dz`) changes by

    ΔT_M = d_a d_b (H_a − H_b) / (2k)

e.g. 10 km of 1.4 µW/m³ over 10 km of 0.3 µW/m³ (k = 2.5 W/m/K): +22 K. Merges are frequent
(every mixing step of the deforming sheet ends in one), so the bias accumulates.

## 2. Change

Add the layer's **heat anomaly** as a third coordinate of Ward's criterion:

    cost(a, b) = m_a m_b / (m_a + m_b) · ((f_a − f_b)² + (r_a − r_b)² + (η_a − η_b)²)
    η = h − f,   h = Σⱼ wⱼ eⱼ,   wⱼ = Fⱼ(t) / Σᵢ Fᵢ(t)

- `eⱼ` is the layer's inventory of element j per unit mass, in the model's unit: felsic-mass
  equivalents of new felsic crust of the reference epoch (fertile new crust of felsic fraction f
  has eⱼ = f).
- `Fⱼ(t)` is element j's share of bulk continental crust's heat production decayed to the run
  time (`thermal::crust_element_factors`, the same factors the heat production uses). So `h` is
  the layer's felsic heat production per unit mass **in units of new felsic crust's**, at the
  present isotope mix, and `η = h − f` is what the layer produces beyond (or below) fertile new
  crust of its own composition: > 0 for melt-enriched layers (pure melt ≈ +1.3 at the #278
  partition), < 0 for depleted restite (HT ≈ −0.2 r, UHT ≈ −0.5 r) and for the refractory lower
  layer of new crust (f = 0.2: η ≈ −0.12), 0 for crust whose heat follows its composition.

**Why η and not h (review M1).** With `h` itself as the coordinate, fertile layers have h = f, so
every fertile pair's Δf² would count twice while Δr² counts once: merges between layers of similar
heat but different composition would get relatively cheaper than in #282 even where melting
never separated heat from composition, a route to blurring the felsic/restite stratification
that has nothing to do with the issue. With η the criterion is exactly #282's wherever the heat
follows the composition, and only the separation that melting (and the refractory residue of new
crust) creates adds cost. A heat contrast that follows the composition (f = 0.9 over f = 0.3) is
still penalised, through Δf², as before.

**Weight 1: a shared normalisation, not a fit.** η is measured against the same material as f:
new felsic crust has f = 1 and h = 1. The criterion compares quantities on one scale, so it needs
no exchange rate, and nothing is fitted. This is a choice of normalisation (the one f already
uses), not a derivation from the thermal problem; after `rescale_elements` (2.8–2.0 Ga, not
reached in 1000 Myr) the scale follows the epoch's new crust like f. The heat and restite terms
both see depletion (melt extraction raises r and lowers η): intended, since fertility (what melts
next) and heat production (what heats) are distinct properties the model reads.

**Time-dependent weights** give the heat that matters now: at 4.0 Ga U ≈ 0.43, Th ≈ 0.16,
K ≈ 0.41 of the crust's heat; today 0.39, 0.45, 0.16. A Th-retaining, K- and U-depleted HT
restite counts as more depleted early on, when K and U dominate the heat.

**Alternative considered: the Moho-temperature error.** The cost could be `|ΔT_M|` from §1
directly (kelvin). It is in other units than the compositional variance, so combining it with
`(f, r)` needs an exchange rate (K per unit of compositional variance), which could only be chosen
or fitted. Not done. (§1's ΔT_M is an upper bound: the model concentrates each layer's heat
towards its top with #263's decay length, so a merged rich-over-poor layer keeps part of its
upward concentration.)

**Alternative considered: the three inventories separately.** That weights U, Th and K equally
whatever their heat; the thermal state depends on their heat-weighted sum.

## 3. Implementation

- `layers::Merging { k, heat_weights: Option<[f64; 3]> }` replaces the bare `k` in every merging
  call (`Layers::add`, `Layers::merge_to`, `LayerMix::new`, `Crust::add_crust_with` and the tectonic
  call sites). `Merging::composition(k)` is #282's merge; `From<usize>` exists only in tests
  (review m5: a production call site passing a bare `usize` would silently lose the heat).
- `Profile` carries the weights, so the merges inside mixing (the 8-layer accumulator when
  full, `push_*`) are heat-aware too; `Profile::cost` adds the term only with weights.
  `LayerMix` stores its whole `Merging` (review m6), `layers()` takes no argument.
- `Simulation::layer_merging()` builds it from `crust_layers` and, when
  `thermal.heat_aware_merges` (default on) and the layers carry the heat
  (`Simulation::layer_heat`, i.e. `thermal.crust_heat_layers` with decay and composition), the
  normalised element factors of the current time.
- Switch: `thermal.heat_aware_merges=0` → #282 bit for bit: the cost is computed with the same
  operations in the same order when no weights are given. Check with state hashes (seeds 0 and 1,
  100 Myr, against b4b1c64) for `heat_aware_merges=0`, `crust_heat_layers=0` (weights `None`
  through `layer_heat`) and `heat_aware_merges=0 tectonics.crust_layers=2`.
- No new state, no codec change. Diagnostics: a log line "crust layer merges" with the
  continental layers per column, the bottom layer's felsic, restite fraction and depletion, and
  the number of heat-aware merges since the last log with the share whose pair the heat changed
  (a process-wide relaxed counter; it does not touch the state).

Tests: (1) a granite and a depleted granite of the same composition over a slightly different
layer: composition-only merges the heat-different pair, heat-aware keeps it apart; (2) fertile
stacks merge the same way with and without weights; (3) `Layers::add` (placement on top) and
`LayerMix` (first contribution and after mixing) get the weights; (4) conservation of all
inventories under heat-aware merges (the property test of #267/#278 run in both modes);
(5) `Simulation::layer_merging` follows the switches and the decayed factors.

## 4. Measurement

8 seeds × 1000 Myr, barren default (`--duration 1000 --snapshot-interval 100 --cell-dump`),
paired by seed: **base** = main b4b1c64 (#282), **ham** = this branch. Early phase 0–300 Myr with
25 Myr snapshots for both (melting peaks at 300–400 Myr, when merges matter most). Per-seed means
over 500–1000 Myr; exact Mann–Whitney and Wilcoxon signed-rank paired by seed, Holm over the
metrics (#278's `metrics278.py tests`). Metrics: continental Moho temperature (log and dumps),
Moho of crust > 50 km, heat production top/bottom layer and the top layer's share of the felsic
heat, bottom-layer temperature, continental surface heat flow, felsic melt (total, from restite),
the melt's heat per mass, eclogite foundering and its tonalite, withheld heat in the mantle,
T_p, volume / land / sea level, budget closure (ledger residuals, carbon closure), runtime
(GitHub seconds and a local side-by-side seed 0, 100 Myr). Side effects (review M3): layers per
column, the bottom layer's felsic and restite fraction and depletion, and the share of merges
whose pair the heat changed (direct evidence that the change acts; ham only).

Expectation: a modest effect. The HT restite is only mildly depleted (η ≈ −0.2 r) and its
restite term already separates it from fertile layers; the targets are mostly a melt-enriched
top layer, or a former top layer buried by placements on top, next to similar fertile material.
Acceptance does not depend on the size: the change is accepted on its physics if conservation
holds and nothing else moves implausibly; a non-significant Moho change with a clear share of
changed merges means the homogenisation by merges was a small part of #282's warm lower crust.

## 5. Risks

- Merges driven by heat pair layers of more different composition where η differs: the
  compositional stratification may blur. Measured by the bottom layer's felsic and restite
  fraction and foundering (which reads the bottom layer's mafic mass).
- Metasediment has no element state of its own (h = f, #285): eroded enriched top material comes
  back neutral; this limits what any merge rule can keep at the top.
- 1000 Myr from 4.0 Ga stays before 2.8 Ga, so `rescale_elements` (old vs new crust) is not
  exercised in the runs.
- Runtime: two heat anomalies per pair evaluation (a few multiplies), plus the diagnostic second
  argmin in heat-aware merges; negligible against the step.
