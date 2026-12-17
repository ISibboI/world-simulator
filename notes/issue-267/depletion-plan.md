# #267: per-layer depletion — plan (Sebastian, 2026-12-10)

Goal: remove the numerical churn of felsic basal melting (~5 Gt/yr on k2b, 9 Gt/yr on k3b;
`results.md` §2, §8, evaluation finding 5) with a per-layer depletion state, and make K = 4 the
default (decided the same day). Project goal: an Earth-like planet, not Earth; columns are
~110 km cell means.

## Diagnosis: why the flux churns

`melt_felsic` (eclogite.rs) moves, every step, `fertile × mobile(T) × rise` of each layer's
felsic mass into the top layer, with `fertile = share × (felsic − residual_felsic)` and
`mobile = clamp((T_mid − 700 °C) / 100 K, 0, 1)`. The fertile part is recomputed from the
current composition each step, so **at a constant temperature a layer keeps draining**: with
`rise ≈ 1 − e^{−dt/1 Myr}` it loses the fraction `mobile × rise` of its remaining fertile felsic
every step and goes to the floor (0.2) within a few steps, whatever `mobile` is. `mobile` sets
only the speed, not how much the rock can give. In equilibrium everything that mixing brings
back into a hot layer (relative-depth mixing at a different boundary depth, Ward merges of the
interval layers to K, underthrusting) is drained again: the flux is the re-fertilisation rate.

Physically, dehydration melting at a temperature T gives a melt fraction F(T); once that melt
is extracted the residue is refractory at T and melts again only if it gets hotter (or gains
fresh fertile material). That memory is what is missing.

## State

`Layers` gets a third per-layer array `depletion: [f64; MAX_LAYERS]`, δ ∈ [0, 1]: the degree of
melting the layer's material has already given up, on the same scale as `mobile` (the share of
its fertile felsic, above the refractory floor, that it has lost; 0 = fertile, 1 = drained to
the floor). `Profile` carries it as an extensive quantity `d = mass × δ` next to `mass` and
`felsic`, so every operation that already handles mass and felsic mass handles it too:

- `push_top/push_bottom` take `(mass, felsic, depleted)`;
- `merge_to` (Ward) adds `d`; the Ward cost stays composition-only;
- `mixed` (relative depth) mixes `d` per interval by mass, exactly like the felsic mass, with
  the same exact-total correction (on the largest layer, clamped to 0..mass);
- `to_layers`: `δ = d / mass`, clamped to 0..1;
- `remove` (top/bottom) removes `d` in proportion to the mass taken;
- `remove_mafic` (foundering) keeps δ of the remaining layer (removes `d` in proportion to the
  mass);
- `remove_felsic_from_top` keeps δ (proportional);
- `add_felsic_on_top` (tonalitic melt of foundering eclogite) and the melt moved up by
  `move_felsic_up` arrive fertile (δ = 0): melt that crystallised to granite is fertile again.

**New material is fertile:** `uniform`, `from_parts`, `continental`, `differentiated` give δ = 0
(arc melt and cumulates, plume crust, underthrust crust carries its own δ, metasediment and
accreted wedges δ = 0 via `uniform`). The start continents' lower layer is at the floor
(felsic 0.2), so it has nothing to melt either way. Underthrust upper crust keeps the δ of its
layers (it was fertile because cold); collisions, rifts, the sheet and plate merges go through
`add`/`LayerMix`, so they mix δ by mass without new code.

Mixing by mass (not by fertile felsic mass) is a choice: when a drained residue and fresh
granite share a cell-mean layer, the mixture gets an intermediate δ and gives up less melt than
the fresh part alone would. That under-extracts for a true mixture of the two rocks, but most
of this mixing is the numerical diffusion of the layer boundaries (cutting columns at different
relative depths, merging interval layers to K), which should not create fertility. Weighting by
the fertile felsic mass would give the drained residue no weight and bring the churn back.

## Melting with depletion

For a layer whose middle is above the solidus, with `m = mobile(T_mid)`, current fertile felsic
`φ = share × max(felsic − f_res, 0)` and depletion δ:

- if `m ≤ δ`: nothing melts (the residue is refractory at this temperature);
- else the target degree rises over the segregation time, `δ' = δ + (m − δ) × rise`, and the
  layer gives up `φ × (δ' − δ) / (1 − δ)` (the fertile felsic it still had is the share
  `1 − δ` of what it started with; at `m = 1` all of it leaves, as now);
- the residue's δ becomes δ' (set through a new `Layers::extract_melt(index, amount, depletion)`
  that moves the felsic mass up and sets the residue's `d = mass_after × δ'`); the top layer
  gains fertile felsic mass (its δ is diluted by mass).

Cooling never lowers δ. A switch `eclogite.depletion` (default on) treats δ as 0 everywhere
(the k2b behaviour) for the `k4` comparison run.

**Refractory floor and scale.** `residual_felsic = 0.2` stays: it is Rudnick & Gao's (2003)
mafic-granulite lower crust (53.4 wt% SiO₂), the observed product of intracrustal melting, and
the residue of 20–40% fluid-absent melting of metagreywacke/tonalite at 850–950 °C is a
plagioclase–pyroxene–garnet granulite of 53–58 wt% SiO₂ (Vielzeuf & Montel 1994; Skjerlie &
Johnston 1996; Patiño Douce & Beard 1995), i.e. 0.2–0.45 on our felsic scale. The solidus
(700 °C) and range (100 K) are not changed here; the literature would put full extraction of the
fertile part nearer 950–1000 °C (muscovite melting gives little melt; biotite and hornblende
dehydration 800–900 °C gives the bulk; Clemens & Vielzeuf 1987; Patiño Douce & Harris 1998).
That is a separate calibration question; noted, not changed (it would change the flux by
itself and confound the comparison).

## Latent heat

`cool_by_melting` lowered the Moho temperature by `L/c × melt/column mass` for the felsic melt
that moved up and for the tonalitic melt of foundering eclogite. Both crystallise in the same
column: the latent heat taken at depth is released higher up, so the column's heat content is
unchanged. The Moho temperature is the column's base temperature relaxed towards the steady
geotherm; moving a few kJ/kg upward would cool the base only transiently, within the thermal
time constant. So: **no net cooling** — `cool_by_melting` is removed for both melts
(documented in `melt_felsic`/`founder`). The heat of the residue that founders leaves with it
at the column temperature, as before.

## Bookkeeping

- `Layers::depletion_of(i)`, `bottom_depletion()`.
- Cell dump: a `bottom_depletion` column; the log line "layers: …" gets the continental bottom
  layer's mean δ. CellInfo: the "Crust layers" row shows the bottom layer's δ when > 0.005;
  codec v21 with one more `Share` channel.
- State hash (`planet.rs`) includes δ.
- Tests: random stacks and operations conserve mass, felsic mass and keep δ ∈ [0, 1];
  `d` is conserved by `mixed`/merges; a hot layer at constant T gives up a finite amount and
  then nothing (the churn test), more when T rises; fresh material mixed in re-fertilises in
  proportion; the switch restores the old drain.

## Runs (8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 100 --cell-dump`)

- `k4d`: K = 4 with depletion (the candidate, the new default);
- `k4`: K = 4, `--set eclogite.depletion=0`;
- references: `k2b`, `k3b`, `main` (existing runs).

Compare with `tools/analyse.py` and `tools/volume_tests.py` (Mann–Whitney and Wilcoxon paired
by seed): felsic melt flux, continental volume at 1000 Myr and 500–1000 Myr, area, land,
foundering, bottom-layer felsic, Moho > 50 km, thickest column, runtime; plus a local
back-to-back timing of one seed at K = 2 and K = 4. If the flux does not drop, find out why
rather than tune.

## Revision after the review (`depletion-plan-review.md`)

- **State changed (review B2).** Mass-weighted δ gave melt from rock that has none: basalt,
  cumulates or floor granulite mixed into a partly depleted layer diluted δ, and the layer then
  melted as if granite had been added. Each layer now carries the **melt it has given up**,
  `e` (per unit of its mass; extensive in `Profile`, so mixing, merges and removal handle it
  like the felsic mass), and the depletion is derived: `δ = e / (e + φ)` with `φ` the fertile
  felsic mass it still has. The extraction formula is the same; the extracted amount is added
  to `e`. Material at or below the floor changes neither `e` nor `φ`, so it leaves δ alone;
  granite mixed in dilutes δ by exactly its fertile felsic mass. Foundering (removing mafic
  mass) keeps `e` (the felsic residue stays). The paragraph above arguing for mass weighting is
  superseded.
- **Expected effect restated (review B1).** Depletion stops the drain of a residue below the
  equilibrium of its temperature (`m < 1`). Fertile felsic material carried into a hot layer by
  mixing still melts by that layer's `m`, and where `m = 1` (a layer's middle above 800 °C)
  nothing changes: there the flux is the numerical diffusion of relative-depth mixing, which
  depletion cannot cure. The log now splits the felsic melt flux into the part from fully
  mobile layers; the runs are judged by the bottom-layer felsic fraction and foundering as well
  as by the flux.
- Other churn sources noted, not changed: foundering raises a floor residue above 0.2 (the floor
  is a felsic fraction), creating fertile material of up to ~0.2 × the foundered mass; Ward's
  cost ignores δ.
- `mixed`: the extracted mass is corrected to the exact total like the felsic mass; it is only
  bounded below (`e / mass` can exceed 1 for a heavily drained residue; δ stays in 0..1).
- Literature scale: on the code's scale (50.5 → 0, 66.6 → 1 wt% SiO₂) 53–58 wt% SiO₂ is
  0.16–0.47; the residue and melt-fraction figures are syntheses "after" the cited papers.
- Latent heat: removal confirmed for both melts (for the tonalitic melt the old cooling even had
  the wrong sign: that heat comes from below the crust).
- The dump column `bottom_depl` and CellInfo show δ of the bottom layer (with
  `eclogite.residual_felsic`); the codec carries it (v21). The state hash includes `e`.
