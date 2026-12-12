# #267: restite per layer, melt onset 10% — plan addendum (Sebastian, 2026-12-11)

Decisions (Sebastian, 2026-12-11, on PR #270):
1. **Track the restite per layer**, so that extracting melt leaves a residue of the right
   composition, and make the foundering bookkeeping exact with it; replace the `f_res` floor
   and the "apparent fertile gain → recorded as extracted" fix (6e14d71) where the new state
   allows it.
2. **Melt fraction at 800 °C: 10%** (`felsic_melt_onset` 0.1), still linear to 50% at 950 °C.

Project goal: an Earth-like planet, not Earth; physics, not tuning. Grid effects at ~110 km are
accepted and named.

## The problem (pm2)

Melting moves felsic end-member material from a layer into the top layer, and the layer keeps
a felsic fraction near its old one (50% melting of f = 0.9 leaves f ≈ 0.82), because the two end
members (felsic = upper-crust composition, mafic = basalt) cannot express a residue. The bottom
layer ends at 0.40 felsic. The fertile source of a layer was inferred from its felsic fraction
above a refractory floor `f_res` = 0.2, so foundering (which removes mafic mass) raised the
inferred source and needed the 6e14d71 patch.

## What melt and residue are (literature)

- **Melt:** fluid-absent (dehydration) melting of metapelites, metagreywackes and
  biotite gneisses/tonalites gives peraluminous granitic to leucogranitic melt, ~70–75 wt% SiO₂
  anhydrous, low in FeO + MgO (≲ 2–3 wt%), carrying most of the K₂O, H₂O, Rb, U and much of
  the Th (Clemens & Vielzeuf 1987; Vielzeuf & Holloway 1988; Patiño Douce & Johnston 1991;
  Vielzeuf & Montel 1994).
- **Residue:** granulite — in pelites garnet + sillimanite/kyanite + plagioclase + quartz
  (± spinel, ilmenite/rutile); in greywackes and tonalites garnet and/or orthopyroxene +
  plagioclase + quartz (Vielzeuf & Holloway 1988; Vielzeuf & Montel 1994; Patiño Douce &
  Johnston 1991). By mass balance with an upper-crust source (66.6 wt% SiO₂, 5.0 FeOᵗ,
  2.5 MgO; Rudnick & Gao 2003) and a melt of ~72.5 SiO₂, ~1.5 FeOᵗ, ~0.4 MgO, the residue of
  F = 0.3 has ~64 SiO₂, 6.5 FeOᵗ, 3.4 MgO; of F = 0.5 ~61 SiO₂, 8.6 FeOᵗ, 4.6 MgO. So the
  residue is **intermediate in silica but mafic in its Fe–Mg and its mineralogy** (garnet,
  pyroxene, plagioclase; ~2.9–3.1 g/cm³ at lower-crust conditions), and it has lost most of
  its K, U and H₂O.
- **Earth's lower crust** (Rudnick & Gao 2003: 53.4 wt% SiO₂; ~0.2 on the model's felsic
  scale) is mostly **mafic** granulite (underplated and cumulate basalt), with felsic granulites
  (restites and dry metaigneous rocks) a minority. A felsic restite alone therefore does not
  make a lower crust of 0.2 on the silica scale; mafic material does.

## The new state

Each layer carries, per unit of its mass (all three extensive, mixed by mass like the felsic
fraction):

- `felsic` f — **felsic-derived** material, as before: the felsic end member *including* its
  restite. It is the quantity the rest of the model reads (classification, heat, budgets,
  erosion), and it is conserved by melting (melt and residue both stay felsic-derived).
- **new `restite` r** (0 ≤ r ≤ f) — the part of f that is granulitic residue of felsic melting
  (or dry granulite, below). `p = f − r` is the **fertile** felsic material (upper-crust-like
  rock with micas: greywacke, pelite, granitoid, metasediment, fresh melt).
- `extracted` e — melt the layer's restite has given up (memory, not material); the restite's
  source is `r + e`, its **degree of melting** `D = e / (r + e)`.

Mafic = 1 − f, as before.

### How restite maps onto the model's tracers (decision, with reasons)

| use | restite counts as | why |
|---|---|---|
| bulk felsic fraction (continental classification, `continental_share`, felsic budget/ledger, sediment from erosion) | felsic | it is continental crust and intermediate in silica (~61–64 wt%); melting must not turn continental into "oceanic" crust or change the felsic budget |
| radiogenic heat (Moho temperature) | felsic | the melt takes the residue's K, U, Th upward **in the same column**; the model's heat already uses the column's bulk felsic mass with a fixed decay profile, so counting the restite as felsic keeps the column's heat production (counting it as mafic would destroy heat producers) |
| eclogite / foundering | **not** mafic: it does not founder | felsic restites keep quartz and plagioclase (or their high-pressure products) and stay at or below mantle density (~2.9–3.1 g/cm³; only compositions near or below ~53 wt% SiO₂ with abundant garnet + pyroxene exceed the mantle: Jull & Kelemen 2001; Behn & Kelemen 2006; Hacker et al. 2011). Foundering keeps taking only the mafic part |
| density / isostasy | (no change) | all layers have the column's density in this model; composition does not set density |
| melting | refractory up to its degree | a restite melts only to the melt fraction of a higher temperature: `F(T)(r + e) − e` |
| erosion → sediment | felsic sediment, **fertile again** | weathering turns granulite into clays and micas: metasediment made from it is fertile |
| reporting (comparison with Earth's lower crust) | separately: fertile / restite / mafic | plus a silica index with the restite at its mass-balance composition (notes only) |

So the bulk felsic fraction of a layer (what pm2 reported as "bottom layer felsic 0.40") does
not fall by melting: melt and residue are both felsic-derived. What changes is that the residue
is now **labelled**: the fertile felsic part of the bottom layer is what melts, and the
restite part is reported. On a silica scale (felsic = 66.6 wt%, mafic = 50.5) the restite is
~0.95 (F = 0.1), ~0.84 (F = 0.3), ~0.63 (F = 0.5), so a bottom layer of 0.40 felsic-derived with, say, half of it restite reads
~0.35 in silica — still above Rudnick & Gao's 0.2, because the model's bottom layer has less
mafic material than Earth's (no basaltic underplating other than plumes and arc cumulates).
This will be stated as a finding, not tuned.

### Refractory crust at the start and in arc roots

The `f_res` floor made the first 0.2 of every layer's felsic fraction non-fertile. With
explicit restite the floor goes, but the start continents' lower layer (0.2 felsic,
Rudnick & Gao's dry granulite lower crust) and the lower part of arc crust
(`Layers::differentiated`: cumulates of 0.2) must stay non-fertile: their felsic part is
**restite at the largest melt fraction**: `r = f`, `e = r · D₀ / (1 − D₀)` with `D₀` = 0.5
(the default largest melt fraction), so they never melt on the curve. `D₀` is one constant
(`REFRACTORY_DEGREE`) that is also the default of `felsic_melt_fraction`; raising that
parameter above it makes the start granulite melt too (documented and tested, review 2).
`D₀ = 0.5` is the smallest degree that keeps it inert, so it also suppresses the least when
lumped with new restite (review 11). Every other new felsic
material (upper continental crust, arc melt, metasediment, accreted sediment, felsic melt of
foundering eclogite, melt moved up) is fertile (`r = 0`).

Consequence: crust that is a mixture of fertile felsic material and basalt (f = 0.5, say) is
now fertile in all its felsic part (it was `(0.5 − 0.2)/0.8` before). That is the physical
reading; it may raise the melt flux somewhat.

## Melting (replaces the floor and the 6e14d71 fix)

At the temperature T of a layer's middle (as before), `F = F(T)`, `rise = 1 − e^{−dt/t_seg}`:

- **Fertile part:** the share `rise` of the fertile material is processed this step:
  `q = p · rise`. It gives `F q` melt; its residue `(1 − F) q` becomes restite and its melt is
  recorded, `e += F q`, so the new restite has degree F.
- **Restite part:** `y = max(0, F (r + e) − e) · rise` more melt from the restite;
  `r −= y`, `e += y`.
- Melt `x = F q + y` rises into the top layer as fertile felsic material. The layer's f falls
  by x, its mass by x; the top layer gains x. Column mass, felsic-derived mass and mafic mass
  are unchanged; restite is created (`(1 − F) q − y`); the restite source `r + e` grows by
  exactly `q`.

At constant T: fertile material drains into restite of degree F over a few steps with total
melt `F p₀`; the restite gives nothing more. Heated to F₂: `(F₂ − F)(r + e)` more. Cooled: no
change. Fertile material mixed in: melts by its own F, not suppressed by the layer's restite
(the fertile part is tracked separately). Basalt mixed in: changes none of p, r, e (no
clamping any more). Foundering removes mafic mass only: p, r and e are unchanged, so it cannot
refertilise (the 6e14d71 patch goes, `residual_felsic` goes).

`eclogite.depletion` is **removed** (review 1): with "no memory" the refractory start
granulite would drain to basalt, so the switch would compare a different start crust; its
comparison was already made in §9–10. `eclogite.residual_felsic` goes with the floor (`set`
rejects both names now). `eclogite.basal_melting=0` stays.

**Approximation named:** one degree per layer for all its restite (conservative: because
`max(0, Σ F(rᵢ+eᵢ) − eᵢ) ≤ Σ max(0, F(rᵢ+eᵢ) − eᵢ)`, a lumped layer never gives more melt than
separately tracked restites would). Restites of different
degrees mixed into one layer (e.g. the start granulite at D = 0.5 and new restite at
D = 0.2 at 875 °C, F = 0.3) are lumped: the over-depleted part suppresses the remelting of the
under-depleted part by up to `(D₀ − F)/(1 − D₀) · r₀`. Fertile material is not affected.
Remelting of restite needs heating past the temperature it last melted at, which in the
model happens mostly when thickened crust warms.

### Melt fraction curve
`felsic_melt_onset` = **0.1** (Sebastian): 10% at the solidus (800 °C, the muscovite step;
5–15% in pelites, less in greywackes and tonalites), linear to 50% at 950 °C (biotite
breakdown), 50% above, 0 below. This moves the onset inside the literature range noted as a
caveat in §10.

## Mixing and the other operations

The working profile carries mass, felsic, restite and extracted (all extensive):
- **Mixing by relative depth, placements, `LayerMix`, merges:** additive per interval;
  the rounding correction puts the restite and extracted totals back like the felsic one
  (restite clamped to `[0, felsic]`).
- **Ward's criterion** for merges: `m_i m_j / (m_i + m_j) [(Δf)² + (Δr)²]` (the composition
  distance in the felsic-derived and restite fractions), so a restite-rich layer is not merged
  with a fertile one of the same f first.
- **Erosion (`remove_top`), thinning from below (`remove_bottom`):** restite and extracted in
  proportion to the mass taken.
- **Foundering (`remove_mafic`):** mafic mass only; restite, extracted and felsic unchanged
  (exact; no residual floor).
- **Metasediment removed from the top (`remove_felsic_from_top`, basement and marble CO₂):**
  from the fertile part first (metasediment and marble are fertile), then restite; the
  extracted melt scales with the restite removed.
- **Felsic melt of foundering eclogite (`add_felsic_on_top`):** fertile.
- **Sediment, metasediment, accretion:** new fertile layers (`Layers::uniform`).
- Invariants checked: `0 ≤ r ≤ f ≤ 1`, `e ≥ 0`.

## Codec, logs, dumps, viewer

- State hash: the restite of each layer is added.
- History codec: one new per-cell value, the bottom layer's restite fraction (viewer "Crust
  layers" row) → **v22 on this branch** (it was v21). Main is at v22 as well, so a merge with
  main will need renumbering (to v23).
- Log line: bottom layer felsic, **restite**, and the restite's degree (`depletion`, now
  `e/(r + e)` of the bottom layer: for the start granulite 0.5); felsic melt up, split into
  the part from fertile material and the part from restite (replacing "at the largest melt
  fraction"? — no: keep it, add the restite part).
- Cell dump: per layer share, felsic, restite and extracted (`l0_share … l3_extr`).
- Viewer: "Crust layers: 0.90 / 0.40 felsic (0.25 restite, 0.33 depleted)".

## Tests

- Mass, felsic-derived, mafic and restite (+ restite source `r + e`) conservation through
  melting, foundering, mixing (all placements, `LayerMix`, merges) and erosion (random stacks).
- No re-fertilisation: foundering, basalt addition and cooling leave the fertile mass and
  the melt potential `F p + max(0, F(r+e) − e)` unchanged or lower; restite at its degree
  gives nothing at the same T.
- The onset: F = 0 at 800 °C, 0.1 just above, 0.3 at 875 °C, 0.5 at ≥ 950 °C.
- Residue after melting: a fertile layer of f = 0.9 (mass 1) at T ≥ 950 °C converges to
  mass 0.55, all of its felsic part restite (0.45, i.e. 0.818 of the layer), fertile 0,
  mafic 0.1, degree 0.5; at 875 °C to degree 0.3.
- Start crust: the continental lower layer and arc cumulates do not melt.

## Runs

`rs`: 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 100 --cell-dump` (as pm2),
compared with pm2, k4d and main (`tools/analyse.py`, `tools/metric_tests.py`,
`tools/volume_tests.py`): per-layer felsic and restite, bottom layer silica index, melt flux,
volume, felsic mass, foundering, thickness statistics, relief, sea level, land, Moho
temperatures, runtime. Per-seed means 500–1000 Myr, exact Mann–Whitney and paired Wilcoxon,
Holm.

## Review (fresh general-purpose agent, code + plan only) and what was done

Verdict: approve with changes; the bookkeeping conserves what it should, lumping is
conservative. Findings and actions:

1. *`depletion=0` would drain the start granulite* → switch removed (above).
2. *`D₀` tied to a default* → one constant, the parameter's default; documented; test
   `refractory_granulite_does_not_melt` (also shows it melts at `felsic_melt_fraction` 0.6).
3. *Rounding correction in mixing* → felsic corrected first, restite clamped to the corrected
   felsic; fertile part always `max(0, f − r)`; `assert_valid` checks `r ≤ f`; random stacks
   include `r = f` layers.
4. *Resets to `uniform` lost restite labels* → `remove` (all), the zero-mass fallback of
   `to_layers` and `remove_mafic` keep restite and extracted.
5. *Silica index* → for the bottom layer only, in the notes; the column total is not meaningful
   (the melt stays at the felsic end member); range corrected.
6. *Reported depletion jumps to 0.5 for the start granulite* → stated in the results: the
   bottom-layer "depletion" is now the degree of all restite including the start granulite
   (not comparable with pm2's); the restite fraction and the melt from restite are the
   comparable measures.
7. *Removed parameters* → call sites changed; old notes that mention them are left as archive.
8. *Constructors* → `from_parts` (fertile), `from_parts_with_restite`, `Part::refractory`;
   `differentiated(f ≤ 0.2)` is one fertile layer (stated in its doc).
9. *Ward's criterion with the degree* → not added (kept to felsic and restite; named).
   Merges differ from pm2 even with `basal_melting=0`.
10. *Literature*: Th partly stays in residual monazite/zircon (Bea 1996) — irrelevant to the
    model (heat is by column); restite-derived sediment is fertile again only in part (lost K)
    — named as a caveat.
12. *Checklist* (hash, codec v22, CellInfo defaults, dump, viewer string) → done; the viewer
    line stays one row ("0.90 over 0.40 felsic (0.25 restite, 0.33 melted), base 812 °C").
13. *Melt cycling through merges* → the constant-temperature tests reach a fixed point (no melt
    after convergence); melting itself never merges (it keeps the layer count).
