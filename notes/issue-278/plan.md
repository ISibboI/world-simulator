# #278: heat-producing elements move up with crustal melt; latent heat — plan

Issue: <https://github.com/ISibboI/world-simulator/issues/278>. Stacked on #281 (branch
`agent/issue-268`, 16424a3: felsic crust heat = today's 1.31 µW/m³ × enrichment E(epoch) ×
decay of the crust's own isotopes, the deficit in the mantle). Background: #270 results §10–12
(`notes/issue-267/results.md`), #281 `notes/issue-268/{plan,results,evaluation}-crust-heat.md`.

Frame: an Earth-like planet, not Earth; physical plausibility, conservation, plausible ranges;
grid effects (~110 km cells) accepted. Barren planet, epoch 0 = 4.0 Ga. Physics over tuning:
every number below is from the literature or from the model's own constants; nothing is fitted
to a temperature.

## 1. The problem

The model's crustal heat reads the column's **bulk** felsic mass with a fixed depth profile
(#263: exponential within the felsic thickness, `h_r` = 10 km per 35 km). Melt moving up within a
column therefore changes nothing thermally: the lower crust keeps its heat sources whatever
melts out of it. #281 cut the amount of felsic heat at 4.0 Ga by 55% (Moho 909 → 785 °C over
500–1000 Myr), but the felsic melt pulse barely changed (4.0 → 2.9 Gt/yr, n.s.): it comes from
thick columns (Moho of crust > 50 km ~1030 °C) and from normal columns that reach the 800 °C
solidus as they thicken. The stabilising mechanism of real crust is missing: melt extraction
moves K, U, Th up, the lower crust becomes depleted and cools (Sandiford & McLaren 2002).

## 2. Literature (checked on the web, 2026-12-12)

| quantity | value | source |
|---|---|---|
| HT melting (650–900 °C): Th in residue | **invariant** with peak T up to ~900 °C in Ivrea metapelites that lost up to 40 vol% melt; monazite (the Th carrier) dissolves too slowly (>10⁴ yr per 100 µm grain at 800 °C) and the melt is LREE-saturated | Smye & Kelemen 2025, *Nat. Geosci.* (accepted manuscript, par.nsf.gov 10706951; Methods, Ivrea data of Schnetger 1994) |
| HT melting: U in residue | falls from ~4 to ~2 µg/g with T up to ~900 °C (zircon dissolves fast, ~100 yr at 800 °C) | same |
| HT residues overall | heat production of residual metapelitic granulites not lower than that of their protoliths despite > 20 vol% melt loss (fluid-absent melting) | Alessio et al. 2018, *Geology* 46:335 (abstract) |
| HT: Th vs U | U depleted in the residue, Th slightly enriched (phase-equilibrium + accessory-mineral modelling) | Yakymchuk & Brown 2019, *J. Metamorph. Geol.* 37 (GSA 2018 abstract) |
| UHT melting (> 900 °C) | median heat production of residues about half of HT ones (peraluminous metasediments ~1.6 → ~0.8, evolved meta-igneous ~1 → ~0.3 µW/m³); UHT residua Th < 5 µg/g vs 10–30 in non-UHT rocks; biotite breakdown at 900–950 °C exposes monazite to the melt | Smye & Kelemen 2025 (Fig. 3, Methods) |
| UHT melt | 3–4 wt% of monazite-buffered UHT melt extracted from bulk lower crust explains the U, Th enrichment of the upper crust | same (Ext. Data Fig. 7) |
| K | lower crust depleted in U and Th **relative to K** (and Ba, La); restites (melanosomes) enriched in K (and Th, U) relative to leucosomes | Smye & Kelemen 2025 (Fig. 1); Pacchiega et al. 2025, EGU25-16075 (Ivrea, ICDP DIVE) |
| latent heat of granitic melt | 3 × 10⁵ J/kg | Leitch & Weinberg 2002, *EPSL* 200:131 (model table) |
| element shares of crust heat today | U 0.391 (²³⁸U 0.375, ²³⁵U 0.016), Th 0.451, K 0.158 | #281 (`CRUST_ISOTOPES`, Huang et al. 2013) |

Reading: crustal melting below ~900 °C barely moves Th (most of the heat), moves some U and K;
UHT melting (biotite gone, monazite dissolving) strips U and Th efficiently. The classical view
(all HPE strongly incompatible, D ≪ 1) is contested by the HT data and holds for UHT melting.
K partly stays in residual (peritectic) K-feldspar.

## 3. The model

### 3.1 State: three element inventories per layer

Each layer carries, per element `j` ∈ {U, Th, K}, an inventory `w_j` per unit of the layer's
mass, measured in **felsic-mass equivalents of the epoch's new felsic crust**: fertile felsic
crust of felsic fraction `f` made now has `w_j = f` for all three. Heat production of a layer
(W/m³):

    A = A_f · E_ref · Σ_j g_j(t) · w_j,     g_j(t) = Σ_{isotopes of j} s_i exp(λ_i a)

with `A_f` = 1.31 µW/m³ (today's felsic crust), `g_j` the per-element shares of #281's crust
isotope mix decayed to the age `a` (Σ g_j = F_cc: 3.54 at 4.0 Ga), and `E_ref` the epoch's
enrichment E(t) of #281. A fertile layer therefore produces exactly #281's `A_f E F_cc f`.

Why three elements and not one heat variable: the partition differs strongly between Th (retained
below 900 °C), U (moderately mobile) and K, and their isotopes decay at very different rates
(⁴⁰K 1.25 Gyr is 41% of crust heat at 4.0 Ga, Th 16%). One variable with a fixed isotope mix
would decay a Th-rich restite like average crust. Three `f64` per layer (12 per sample) are cheap
against the 16 the layers already hold.

**E per layer (fixes #281's caveat).** `w` is relative to `E_ref`. When E rises (only at
2.8–2.0 Ga, run time 1200–2000 Myr), the eclogite pass, which visits every sample every step,
rescales all `w` by `E_old/E_new` and sets `E_ref = E_new` (stored in the thermal state). Old
crust keeps its heat production; new felsic crust gets the new E. No creation site needs to
know the epoch. (Within the 1000 Myr evaluation E is constant, so this is tested by a unit test,
not by the runs.)

**Fertile vs restite in a layer.** The layers already carry the restite `r` and its extracted
melt `e` (degree `g = e/(r+e)`). The elements in the restite are not separate state: they follow
from batch melting of a source of the layer's fertile concentration `c_j` to the degree `g`,
restite content `c_j S ρ_j(g)` with `S = r + e` the restite's source and `ρ_j(g) = (1−g) D_j /
(D_j + g(1−D_j))` the share of a source's element that stays in the residue. So `c_j = w_j /
((f − r) + S ρ_j(g))`. This is the same approximation as the existing one degree per layer
(restites of different histories in one layer share one degree); the inventories `w_j` stay
exact.

### 3.2 Partition (melt carries the elements up)

Batch melting with bulk residue/melt partition coefficients `D_j(T)`:

| | D at ≤ 900 °C (HT) | D at ≥ 950 °C (UHT) | basis |
|---|---|---|---|
| U | 0.3 | 0.1 | HT: Ivrea U 4 → 2 µg/g at up to 40 vol% melt loss → residue/source 0.5 at F ≈ 0.4 → D ≈ 0.29. UHT: like Th |
| Th | 1.0 | 0.1 | HT: Th invariant to ~900 °C (Smye & Kelemen; Alessio et al.). UHT: residua < 5 vs 10–30 µg/g → residue/source ~0.25 at F 0.4–0.5 → D ≈ 0.1–0.15 |
| K | 0.5 | 0.5 | residual K-feldspar; lower crust depleted in U, Th relative to K; HT/UHT medians bracket 0.2–1 (weakest constraint; sensitivity run) |

Linear in T between 900 and 950 °C (biotite breakdown, Smye & Kelemen's UHT threshold; 950 °C is
also where the model's melt fraction reaches its largest value 0.5). The degree of a restite maps
to its temperature through the model's melt-fraction curve (10% at 800 °C → 50% at 950 °C).

In `Layers::melt` (per layer `i` below the top, per step):
- fertile material processed `q` at melt fraction `F` takes `c_j q (1 − ρ_j(F))` into the melt,
  leaves `c_j q ρ_j(F)` in its new restite;
- restite melting again from degree `g` to `g'` gives `c_j S (ρ_j(g) − ρ_j(g'))`
  (≥ 0: ρ falls with the degree);
- the melt's elements go into the top layer with the melt (fertile there). Column inventories are
  conserved exactly; the layer's `w_j` falls by exactly what the top layer gains.

### 3.3 Where the heat sits in the column (Moho temperature)

`moho_temperature` uses, with the new switch on, the layers' heat instead of the bulk felsic
fraction: each layer's felsic heat `H_i = h_i Σ_j A_j w_ij` distributed **exponentially within the
layer** with #263's decay length (`h_r` = `RADIOGENIC_DECAY_SHARE` × the column's felsic
thickness, 10 km for 35 km of continental crust):

    ∫ A z dz over layer [a, b] = H_i (a + h_r φ((b − a)/h_r)),   φ(x) = (1 − e^{−x}(1+x)) / (1 − e^{−x})

For one layer this is exactly #263's formula; layers resolve the large-scale stratification
(melting moves heat into the top layer), the exponential stands for the unresolved upward
concentration within a layer (Lachenbruch's profile), so a thin new layer on top does not change
how the heat of the layers below is distributed. Mafic heat unchanged (0.2 µW/m³ × the bulk
silicate factor, uniform below the felsic thickness), as in #281.

**Initial and new crust.** `Layers::uniform(f)`: `w = f`. The refractory granulite of the start
continents' lower layer and of arc cumulates (degree 0.5) gets `w_j = f ρ_j(0.5)/(1 − 0.5)` (the
residue of UHT melting: U, Th 0.18, K 0.67 of the source concentration); the fertile upper part
gets the rest, so the column's inventory is exactly #281's (`w_col = f_bulk`). At 4.0 Ga that
puts ~5% of the start continents' felsic heat in the lower layer (#263's exponential: ~1%) and
warms their steady Moho by ~15 K against #281 (estimate; measured at t = 0 in the runs).
New felsic material (metasediment, tonalite from foundering eclogite, accreted crust) gets the
epoch's composition, `w = f` (as #281).

### 3.4 Surface heat flow and the mantle

Felsic crust heat per cell = `Σ_i h share_i Σ_j A_j w_ij`. The mantle keeps the complement
against today's crust composition per element: `withheld = A_f h Σ_j g_j (f − E_ref w_j,col)`
(#281's `(1 − E) F_cc A_f h f` when `w = f`). The planet's inventory of each isotope stays
#281's (today's crust × felsic volume), whatever the crust does with its elements.

**Erosion and sediment.** Erosion removes the top layer's mass with its elements (exact in the
crust). Sediment has no element state in the model (it produces no heat, as before); its HPE
are booked in the planet's complement (the mantle term) until the sediment becomes crust again
as metasediment at the epoch's composition. Real sediment is HPE-rich (Reimink & Smye 2024:
Archean sediments 2.54 µW/m³ at 2.8 Ga, twice the felsic rocks); giving sediment an element
state would touch the whole sediment routing (erosion, transport, accretion, subduction) and is
left as a follow-up; the eroded HPE flux is logged to size it.

### 3.5 Latent heat

Melting at depth takes `L` per kg of melt from the source layer, crystallisation in the top layer
gives it back. The column's heat content does not change, but heat moves up, where it is lost
faster: the lower crust cools transiently. The model's Moho temperature is one state variable
that relaxes to its steady value with the conductive time constant `τ = 4h²/(π²κ)` of the slowest
mode `φ₁(z) = sin(πz/2h)` (fixed surface temperature, flux at the base). A heat pulse `Q` (J/m²)
at depth `z` projects onto that mode with amplitude `Q φ₁(z) / (ρc ∫φ₁² dz) = 2Q φ₁(z)/(ρc h)`,
and `φ₁(h) = 1` at the Moho, so

    ΔT_Moho = (2 L / (ρc h)) Σ_k m_k (φ₁(z_top) − φ₁(z_k))

for melt masses `m_k` (kg/m²) moved from layer middles `z_k` to the middle of the top layer.
`ρc = k/κ` = 2.5e6 J/(m³ K), the model's own conductivity and diffusivity (consistent with the
lag's `τ`). The tonalite of foundering eclogite (source below the crust) releases `L m φ₁(z_top)`
into the column (its melting heat comes from the mantle drip, ~0.01 TW, not charged). Applied to
the lagged Moho temperature after melting, before foundering; it then relaxes back with `τ`
(without the lag, `eclogite.thermal_lag=0`, it has no effect: the column is in steady state at
once). `L` = 3e5 J/kg (Leitch & Weinberg 2002). Size: 5% of a 35 km column melting from 25 km to
~8 km: ΔT ≈ 2 × 3e5 × 0.05 × 2800 × 35e3 × 0.47 / (2.5e6 × 35e3) ≈ −16 K, i.e. a buffer that
slows the pulse but does not change the steady state (Zen 1988: fusion does not change the long-
term thermal structure unless melt is extracted; here the melt is extracted upward).

## 4. Switches (all default on)

- `thermal.crust_heat_layers` — the per-layer element inventories drive the Moho temperature and
  the heat budget. Off: #281's bulk formula; the inventories are still carried but nothing reads
  them (not hashed either).
- `eclogite.latent_heat` (J/kg, default 3e5) — 0 switches the latent heat off.
- Partition: `eclogite.hpe_d_k`, `hpe_d_u_ht`, `hpe_d_u_uht`, `hpe_d_th_ht`, `hpe_d_th_uht`,
  `hpe_uht_onset` (900 °C), `hpe_uht_full` (950 °C). Setting all D = 1 is "no migration" with
  the layered heat distribution.
- Both off (`thermal.crust_heat_layers=0 eclogite.latent_heat=0`) gives #281 bit for bit (state
  hashes compared on a quick run). Merges (Ward's criterion) do not read the inventories, so the
  layer geometry is #281's in all variants until heat differences change the temperatures.

History codec: a new viewer channel (heat production of the bottom layer, µW/m³) shown in the
cell info's crust-layers row → **v24** (main and #281 are at v23; #275 may also bump —
renumber at merge).

## 5. Tests

- Conservation per element (and of mass, felsic, restite, extracted) through random mixing,
  placements (Top, Bottom, Wrapped, Mixed), merges, removal from top and bottom, foundering and
  melting (extend `restite_and_extracted_melt_are_conserved`); `LayerMix` accumulations.
- Melting partition: HT melting keeps Th (D = 1: melt and residue at the source concentration),
  depletes U; UHT melting strips U and Th to ρ = 0.18 at F = 0.5; restite remelting gives
  `c S (ρ(g) − ρ(g'))`; switching all D to 1 moves elements in proportion to felsic mass.
- Initial crust: column inventory = f_bulk per element; lower layer depleted.
- Decay: `Σ g_j = F_cc` at every time; each element's factor follows its isotopes.
- Moho: layered formula equals #263's for one layer; heat moved up cools the Moho; depleted
  bottom → cooler than undepleted.
- Heat budget: crust heat + withheld = `F_cc A_f` × felsic volume (per element); with `w = f`
  equal to #281's.
- E per layer: a rescale keeps old crust's heat production, new crust gets the new E.
- Latent heat: ΔT equals the mode projection; zero for melt that stays at the same depth;
  energy check `ρc h ΔT / 2 = L Σ m (φ(z_top) − φ(z_k))`.
- Bit for bit: switches off = #281's state hashes (quick run, 2 seeds, 50 Myr).

## 6. Evaluation

8 seeds × 1000 Myr, barren default, `--duration 1000 --snapshot-interval 100 --cell-dump`
(GitHub runners via `runs`):
- **hp**: this branch (default: migration + latent heat);
- **ref**: #281's head 16424a3;
- **hp-mig**: migration only (`eclogite.latent_heat=0`);
- **hp-lat**: latent heat only (`thermal.crust_heat_layers=0`; the inventories are not read);
- **hp-inc**: the classical view, all D = 0.1 at all temperatures (sensitivity to the contested
  partition; replaces a separate K run: it brackets K too);
- **hp-d1**: layered heat without migration (all D = 1, no latent heat): separates the new
  representation and start profile from the migration (added after the review, §2).
Early phase 0–300 Myr, snapshots and dumps every 25 Myr: hp-early, ref-early.

Metrics (as #281 and #270, tools `notes/issue-268/tools/metrics.py` extended): Moho (continental,
> 50 km), bottom-layer temperature, felsic melt flux and its time course (pulse peak and timing),
melt from restite, restite share, **heat production by layer** (top layer vs the rest: share of
the column's felsic heat in the top layer, heat production of the top and bottom layers in
µW/m³, ratio), the melt's HPE enrichment, continental surface heat flow, T_p, withheld,
foundering, tonalite, volume, thickness distribution, land, sea level, ledger and carbon
closure. Per-seed means over 500–1000 Myr; exact Mann–Whitney U and Wilcoxon signed-rank paired
by seed; Holm over the metrics of a comparison.

Expectations (not targets): the bottom layer's heat production falls where melting is UHT
(thick, hot columns, which carry most of the melt), so their Moho cools most; normal columns that
melt at 800–900 °C lose U and K but keep Th: a modest effect. Earth-like crust has most heat in
the upper crust (upper 1.65 vs lower ~0.2 µW/m³ today, Rudnick & Gao); the start crust already
has that; the question is whether melting keeps it so as the crust is reworked. Latent heat:
a transient buffer of the pulse (lower peak, longer tail), a few K in the means.
