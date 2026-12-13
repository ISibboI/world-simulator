# #268 (part): crust heat production by composition and epoch

Issue: <https://github.com/ISibboI/world-simulator/issues/268> (scope note 2026-12-12: revisit
the crust heat production at 4.0 Ga). Follow-up of #269 (#208 phase 3) and #270 (#267, layered
crust, partial melting). Not here: moving the heat sources up with the melt and latent heat
(#278, to stack on this), TTG production, more mafic arcs, arc cumulate melting (rest of #268).

Project frame: an Earth-like planet, not Earth; physical plausibility, conservation, plausible
ranges; grid effects (~110 km cells) accepted. Barren planet, epoch 0 = 4.0 Ga. Lean Korenaga
where the mantle's thermal evolution is open. Physics over tuning: the numbers below come from
the literature, none is fitted to a temperature.

## 1. The problem

#269 multiplies all crust's heat production by the bulk silicate Earth's (BSE) decay factor
(3.70 at 4.0 Ga): felsic crust 1.31 µW/m³ today → 4.84 µW/m³ at the start, mafic 0.2 → 0.74.
After #270 the continental Moho sits at 870–1030 °C for ~600 Myr (909 °C mean over
500–1000 Myr), +310 K of it from crustal heat (#270 results §12). Two things are wrong with the
factor for continental crust:

1. **Enrichment.** Today's felsic crust holds K, Th, U collected over ~4 Gyr of crust formation
   and reworking (late-Archean and Proterozoic K-rich granites, sediment recycling). Archean
   felsic crust was dominated by sodic TTG (Na₂O > 4, K₂O < 2 wt%; Laurent et al. 2024,
   *Elements* 20:174) and was poorer in all three elements.
2. **Isotope mix.** The BSE factor applies the BSE's K/U and Th/U. Crust has its own ratios, and
   ⁴⁰K (1.25 Gyr) and ²³⁵U (0.70 Gyr) make most of the factor.

## 2. Literature (checked on the web, 2026-12-12)

| quantity | value | source |
|---|---|---|
| bulk continental crust | U 1.31 ppm, Th 5.61 ppm, K 1.52 wt% (Th/U 4.3, K/U 11 600), 6.8 TW | Huang et al. 2013 (G³ 14, reference model; Table 8, read from the arXiv version) |
| same, Rudnick & Gao 2003 (recomputed by Huang) | U 1.43, Th 6.23, K 1.61 wt%, Th/U 4.3, K/U 11 200 | Huang et al. 2013, Table 8 |
| upper crust (Rudnick & Gao 2003) | U 2.7, Th 10.5, K 2.32 wt% → 1.68 µW/m³ | Huang et al. 2013, Table 7 |
| lower crust (Rudnick & Gao 2003) | U 0.2, Th 1.2, K 0.50 wt% | Huang et al. 2013, Table 7 |
| BSE | Th/U 3.9, K/U ~12 400–14 000 | McDonough & Sun 1995; Arevalo et al. 2009 (as cited by Huang) |
| **Archean felsic rocks** (> 60 wt% SiO₂, TTG-dominated), heat production at 2.8 Ga | **median 1.28 µW/m³** (s.d. 1.76, 75th percentile 2.2, n = 2433) | Reimink & Smye 2024, *Nature* (accepted manuscript, par.nsf.gov 10514606) |
| Archean low-SiO₂ rocks at 2.8 Ga | median 1.13 µW/m³ | same |
| Archean sediments (felsic sources) at 2.8 Ga | median 2.54 µW/m³ | same |
| thickened pure TTG crust (1.4 µW/m³ at 2.8 Ga, 30 → 60 km) | barely reaches the TTG solidus (700–800 °C) in 50 Myr, < 2% melt | same |
| granitic heat production 4.0 → 2.0 Ga | rises nearly monotonically, from calcic TTG-like to alkalic compositions | Hasterok, Gard, Cox & Hand 2019, *Precambrian Res.* 331 (abstract) |
| Archean / Early Proterozoic granites today | 1.67 ± 1.49 / 1.25 ± 0.83 µW/m³ (Middle Proterozoic peak 4.36) | Artemieva et al. 2017, *Earth-Sci. Rev.* 172 (abstract) |
| continental heat production through time | deficit in the Archean and Palaeoproterozoic, rapid rise of HPE concentrations up to ~2.7 Ga | Gard et al. 2019, *Lithos* 342–343 (abstract) |

Reimink & Smye's numbers are exactly what the model needs: rock-based heat production of
Archean felsic crust, computed per isotope from measured U, Th and K. Their "high-Si" group
(> 60 wt% SiO₂) matches the model's felsic end member (upper-crust composition, 66.6 wt% SiO₂,
#263). Their conclusion is the same as #270's problem: pure TTG crust is too cold to melt
much; Neoarchean crustal melting needed sediment (concentrated HPE).

## 3. The model

Present-day-equivalent concentrations ("what it would produce today"), decayed per isotope:

- **Felsic crust:** `A_f(t) = A_f,today × E(age) × F_cc(age)`
  - `A_f,today` = 1.31 µW/m³ (unchanged, #263: bulk 0.9 µW/m³ with mafic 0.2).
  - `F_cc(age) = Σ sᵢ exp(λᵢ age)` with the shares of bulk continental crust (Huang et al.
    2013: ²³⁸U 0.375, ²³⁵U 0.016, Th 0.451, K 0.158) → **3.54 at 4.0 Ga**, 2.10 at 2.8 Ga, 1
    today (BSE 3.70, 2.17).
  - `E(age)`, the enrichment relative to today's felsic crust: **0.465 for age ≥ 2.8 Ga**,
    linear to 1 at 2.0 Ga, 1 after. The anchor: Reimink & Smye's 1.28 µW/m³ at 2.8 Ga is
    1.28 / 2.10 = 0.61 µW/m³ today-equivalent, 0.465 of the model's 1.31. Constant before
    2.8 Ga: Hasterok et al.'s rise is monotonic from 4.0 Ga, so for older felsic crust this is
    an upper bound (conservative: it removes less heat than the data would allow). The rise to
    1 at 2.0 Ga follows Hasterok et al. (and Gard et al.'s "rapid rise to ~2.7 Ga").
  - At 4.0 Ga: 1.31 × 0.465 × 3.54 = **2.16 µW/m³** (#269: 4.84). Sensitivity to the unknown
    K/U of TTG: halving or doubling K/U changes the 4.0 Ga value by −4% / +4% (the anchor is at
    2.8 Ga; only the extrapolation 2.8 → 4.0 Ga depends on the isotope mix).
- **Mafic crust:** unchanged, 0.2 µW/m³ × BSE factor. Its HPE come from the mantle, and its
  heat is already subtracted from the mantle's. (A possible refinement, not done: the thick
  ridge crust of a hot mantle is extra melt that dilutes the incompatible elements; the per-area
  inventory follows the melting column, like the CO₂ of #208's `ridge_carbon_per_melt`. Listed
  as a decision.)
- **One E for all felsic crust of an epoch.** The crust keeps no memory of when its felsic part
  formed. Within the first 1.2 Gyr of a run (4.0–2.8 Ga, the whole evaluation window) this is
  exact by construction: all felsic crust is Archean. Later all felsic crust enriches together
  over 2.8–2.0 Ga, while real old TTG crust stays poor and new granites are rich. #278 makes the
  heat production per layer state; it can then carry E per layer (the representation below is
  designed for it).

### Restite vs fertile

The brief lists restite vs fertile as composition. Restite is depleted in K, Th, U (they go into
the melt), but without heat production as per-layer state a depleted restite would make the
column **lose** HPE every time it melts (restite gets less, the melt on top gets only the fertile
concentration). Conserving the column's HPE while melt moves is #278 ("conserve total heat
production per column when melt moves within the column"). So here the column's **amount**
changes (composition = felsic fraction, epoch), its **depth distribution** stays #263's
(exponential within the felsic part, `h_r` = 10 km per 35 km of crust). This keeps the two
effects separable in the evaluation: this PR changes how much, #278 where.

### Representation (for #278)

`thermal::CrustHeatFactors { felsic, mafic, withheld }` per step: multipliers on today's felsic
and mafic heat production, and the felsic deficit that stays in the mantle. The eclogite step
(Moho temperatures, melting, foundering) and the surface heat flow read `felsic` and `mafic`;
`compute_heat_flow` adds `withheld` to the mantle's production. #278 can replace the column's
`felsic × A_f × factors.felsic` by a sum over layers of a per-layer state (present-day-equivalent
heat production, decayed by `F_cc`), with `E` as the initial value of new felsic material.

## 4. Where the heat enters

1. **Moho and layer temperatures** (`eclogite::moho_temperature`, via the scaled
   `felsic_heat_production` in `founder_eclogite`): felsic heat smaller → Moho cooler →
   less partial melting (`melt_felsic`), slower foundering, less tonalite from foundering.
2. **Eclogite step**: same temperatures (foundering rate, transition depth via the Clapeyron
   slope, mafic melt fraction).
3. **Continental basal heat flow**: unchanged; it scales with T_p (so a hotter mantle partly
   compensates, see 4).
4. **Mantle budget**: `H_m = 13 TW × F_BSE − mafic + withheld`, `withheld = Σ (1 − E) F_cc A_f
   h_f area`. Estimate: felsic crust today-equivalent ~6 TW (35 km, 40% of the area, 0.63
   felsic) → at 4.0 Ga ~11 TW withheld, ~9 TW on average over the first Gyr. With C = 5e27 J/K:
   **T_p ~+50 K by 1000 Myr** (the loss rises ~0.03 TW/K, a time constant of ~5 Gyr, so it is
   not damped within the run). That feeds back into thicker ridge crust, faster foundering
   (density contrast) and a warmer continental base.
5. **Surface heat flow** (#265's energy budget, logs, cell dumps): crust part smaller,
   continental heat flow lower (expected ~150 → ~100 mW/m² for normal continental crust at
   4.0 Ga); the mantle's loss rises slowly with T_p.

### Conservation

The planet's inventory of each isotope is that of the model with today's crust composition:
felsic crust + withheld = `A_f h_f F_cc` (per isotope: the deficit `(1 − E) sᵢ` of each isotope
decays with its own λᵢ in the mantle as it would in the crust). Against #269 the planet's total
differs only by the crust's own isotope mix (`A_f h_f (F_cc − F_BSE)`, −0.16 × today's felsic
heat at 4.0 Ga, ~−1 TW of ~70): #269 gave the crust the BSE mix, which was the approximation.
Not conserved, as before: when felsic crust mass changes (arcs, foundering does not take felsic,
erosion to sediment that is not crust), the planet's HPE inventory changes with it (inherited
from #269; the mantle is not debited for new felsic crust). Ablation switch
`thermal.crust_deficit_to_mantle=0` drops `withheld` (the crust is poorer and nothing is warmer).

Is "the mantle holds it" physical? With Korenaga's constant crust volume, a crust that is less
enriched means the HPE have not been extracted yet; they are in the mantle (in its depleted and
enriched parts together). Their later extraction is how the crust enriches (Hasterok et al.: the
granites' heat production tracks that of coeval basalts, a mantle control). So yes.

## 5. Switches and today's values

- `thermal.crust_heat_composition` (default 1): 0 restores #269 bit for bit (same `factor`
  products in the eclogite step, `withheld` not added, same summation order in the mantle).
- `thermal.archean_felsic_enrichment` (default 0.465), `thermal.crust_deficit_to_mantle`
  (default 1). `thermal.crust_heat_decay=0` keeps today's values for all crust (as before).
- Today (age 0): E = 1, F_cc = 1 → felsic factor 1, withheld 0; identical to #269.
- No new state, no history-codec change (main's v23 stays; #275 will bump separately).

## 6. Tests

- Each isotope halves over its half-life; crust shares sum to 1; `F_cc` 3.54 at 4.0 Ga, 2.10 at
  2.8 Ga, 1 today, below the BSE factor.
- `E`: 0.465 up to 2.8 Ga, midpoint at 2.4 Ga, 1 from 2.0 Ga on, monotonic; the default equals the
  Reimink & Smye anchor.
- Factors: felsic + withheld = `F_cc` at every time; today 1/1/0; composition off = BSE for both,
  decay off = 1.
- Heat budget of a simulation: crust heat = felsic × factor + mafic × BSE; withheld = deficit;
  crust + mantle = `F_cc` felsic + 13 TW × BSE; surface flows sum to the surface heat flow;
  composition off = #269's budget.
- Bit-for-bit: main and the branch with `thermal.crust_heat_composition=0` give the same state
  hashes (quick run).

## 7. Evaluation

8 seeds × 1000 Myr, barren default, `--duration 1000 --snapshot-interval 100 --cell-dump`, branch
(**ch**) vs main (**main**, 6c7b55b), plus the ablation **ch-nm** (`crust_deficit_to_mantle=0`)
to separate the crust's cooling from the mantle's warming, and **ch-e60**
(`archean_felsic_enrichment=0.6`, the upper end of the anchor's uncertainty; added after the
review, `review-plan.md` §1). Early phase: 8 seeds × 300 Myr with
snapshots and dumps every 25 Myr for ch and main. Metrics as in #267 §12: Moho (continental /
> 50 km), felsic melt flux (total, at the largest fraction, from restite), eclogite foundering
(continental), tonalite from foundering, continental volume, bottom-layer felsic, restite,
fertile, silica index, thickness distribution (> 50, > 60, > 70 km, cap), surface and
continental heat flow, T_p, withheld TW, land, sea level, carbon closure, crust-ledger residuals.
Per-seed means over 500–1000 Myr, exact Mann–Whitney U and Wilcoxon signed-rank paired by seed,
Holm over the metrics of one comparison (#267's tools, extended).

Expectations (not targets): Moho of continental crust ~150 K cooler at the start (felsic
crustal heat 310 K → ~140 K), partly offset by a warmer mantle; much less felsic melt early
(the 800 °C solidus is crossed by fewer columns); less tonalite from foundering; possibly less
foundering (cooler Moho) but a larger density contrast (hotter mantle).
