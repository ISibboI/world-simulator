# #278: heat-producing elements move up with crustal melt; latent heat — results

Plan: [plan.md](plan.md), review: [review-plan.md](review-plan.md), evaluation:
[evaluation.md](evaluation.md), tables: [tables.md](tables.md), tools: [tools/](tools/).

## 1. What changed

- **Element inventories per layer.** Each crust layer carries U, Th and K (in felsic-mass
  equivalents of new felsic crust of the reference epoch), carried exactly by every layer
  operation (mixing, placements, merges, removal from top and bottom, foundering, erosion).
  Heat production per layer = 1.31 µW/m³ × E × Σ (element share decayed by its own isotopes)
  × inventory; a fertile layer gives exactly #281's value.
- **Melt carries them up** by batch melting with temperature-dependent partition coefficients
  (residue/melt): U 0.3, Th 1.0, K 0.5 below 900 °C (monazite keeps Th, zircon releases U;
  Smye & Kelemen 2025, Alessio et al. 2018), U 0.1, Th 0.1, K 0.5 above 950 °C (UHT: biotite
  gone, monazite dissolves), linear in between. The restite's share follows from its degree of
  melting. Each element is conserved per column exactly.
- **Where the heat sits:** the Moho temperature uses each layer's heat, concentrated within the
  layer with #263's decay length (for one felsic layer #263's formula). The start continents'
  lower layer and arc cumulates are refractory granulite holding the UHT residue's share (U, Th
  0.18, K 0.67 of the source); the column's inventory is #281's.
- **The mantle** holds the complement of each element against today's crust composition (as
  #281); the planet's inventory is unchanged.
- **E per layer:** the inventories refer to the epoch's E and are rescaled when E changes
  (2.8–2.0 Ga), so old crust keeps its heat production and new crust gets the new E (fixes
  #281's caveat; unit-tested; not reached in a 1000 Myr run).
- **Latent heat** 3e5 J/kg (Leitch & Weinberg 2002): taken at the melting layer, released in the
  top layer, projected onto the lag's slowest conductive mode (`ΔT = 2Lm(φ(z_top) − φ(z))/ρch`);
  the tonalite of foundering eclogite releases it in the top layer.
- **Switches:** `thermal.crust_heat_layers`, `eclogite.latent_heat`, `eclogite.hpe_d_{u,th,k}_{ht,uht}`,
  `eclogite.hpe_uht_onset/full`. Both main switches off = #281 bit for bit (state hashes of
  seeds 0 and 1, 100 Myr, identical).
- Diagnostics: log line "crust heat layers" (top layer's share of the felsic heat, heat
  production of top and bottom layers, bottom layer temperature, heat per felsic mass), the
  melt's heat per mass; dump column `layer_heat`; viewer: the bottom layer's heat production in
  the crust-layers row (history codec **v24**; #275 may bump too: renumber at merge).

## 2. Runs

8 seeds × 1000 Myr, barren default, `--duration 1000 --snapshot-interval 100 --cell-dump`
(GitHub runners), b09f4dc:
**hp** (default), **hp-mig** (migration only, no latent heat), **hp-lat** (latent heat only,
#281's heat), **hp-inc** (classical partition: all D = 0.1), **hp-d1** (layered heat without
migration: all D = 1, no latent heat). **ref** = #281's runs `ch` (902c56d; 16424a3 only adds
notes, identical code). Early phase 0–300 Myr, snapshots every 25 Myr: hp-early vs ref-early
(#281's `ch-early`). Per-seed means over 500–1000 Myr, exact MW and Wilcoxon paired by seed,
Holm over the metrics of a comparison.

## 3. Key numbers (500–1000 Myr; * = Holm-significant; † = all 8 seeds the same sign, paired p 0.0078)

| | ref (#281) | **hp** | hp-mig | hp-lat | hp-inc | hp-d1 |
|---|---|---|---|---|---|---|
| Moho of continental crust, °C (log) | 785 | **830** | 852 | 758 | 796 | 917 |
| … dumps | 758 | **795** | 814 | 735 | 765 | 872 |
| Moho of crust > 50 km, °C | 1032 | **1141** | 1157 | 1019 | 1085 | 1223 |
| bottom layer, middle, °C | 606 | **644** | 648 | 586 | 622 | 694 |
| top layer's share of felsic heat | 0.69 | **0.58*** | 0.54* | 0.72 | 0.64 | 0.40* |
| heat production top / bottom layer | 31¹ | **4.6*** | 4.2* | 29¹ | 7.0* | 1.9* |
| … top, bottom layer, µW/m³ | –¹ | **1.42, 0.33** | 1.42, 0.35 | 1.84, 0.08¹ | 1.50, 0.23 | 1.21, 0.69 |
| felsic melt's heat per mass vs new crust | (1) | **2.26** | 2.27 | – | 3.00 | 1 |
| felsic melt moved up, Gt/yr | 2.93 | **3.45** | 3.82 | 1.97 | 2.60 | 4.61 |
| … at the largest melt fraction / from restite | 2.15 / 0.51 | 2.51 / 0.64 | 2.90 / 0.65 | 1.37 / 0.37 | 1.79 / 0.54 | 3.54 / 0.86 |
| tonalite from foundering, Gt/yr | 0.59 | 0.90 | 0.81 | 0.47 | 0.70 | 1.03 |
| eclogite foundering (continental), Gt/yr | 3.92 (2.83) | 3.75 (2.73) | 3.42 (2.57) | 3.77 (2.74) | 3.52 (2.48) | 3.94 (2.85) |
| T_p, °C | 1556 | 1560 | 1557 | 1561 | 1560 | 1555 |
| withheld in the mantle, TW | 6.96 | **7.42*** | 7.51* | 7.05 | 7.49* | 7.16 |
| crust radiogenic heat, TW | 11.46 | 11.31 | 11.20 | 11.59 | 11.17 | 11.53 |
| continental surface heat flow, mW/m² | 81.0 | 79.4 | 79.6 | 80.3 | 78.7 | 82.8 |
| restite in continental crust | 0.27 | 0.27 | 0.30 | 0.26 | 0.26 | 0.33 |
| continental volume at 1000 Myr (km·cells) | 5.29e5 | 5.32e5 | 5.32e5 | 5.22e5 | 5.15e5 | 5.24e5 |
| continental > 50 km, % of cells | 0.55 | 0.71 | 0.69 | 0.38 | 0.65 | 1.09 |
| land %, sea level (m) | 20.3, 1398 | 19.7, 1388 | 20.0, 1393 | 22.1, 1394 | 19.5, 1380 | 18.7, 1369 |
| carbon closure (largest per seed, mean), mol; ledger residuals | 2.0e8; 0 | 1.9e8; 0 | 1.9e8; 0 | 1.7e8; 0 | 1.8e8; 0 | 2.4e8; 0 |

¹ #263's fixed profile (exponential over the column's felsic thickness, ~10 km), computed from
the dumps; it puts almost no heat into the bottom layer whatever material is there.

Against hp-d1 (the same representation without migration and latent heat), hp's Moho is
**−88 K**† (917 → 830 °C), > 50 km −82 K†, the bottom layer's heat production halves
(0.69 → 0.33 µW/m³*), the top/bottom ratio rises 1.9 → 4.6*. Migration alone (hp-mig): −65 K;
latent heat adds −23 K. Latent heat alone on #281 (hp-lat vs ref): −27 K (n.s.).

**Time course (8-seed means of the snapshot rates, Gt/yr, and continental Moho, °C):**

| t, Myr | 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900 | 1000 |
|---|---|---|---|---|---|---|---|---|---|---|
| melt ref | 3.0 | 5.0 | 8.2 | 7.5 | 4.5 | 3.4 | 3.0 | 2.2 | 2.3 | 2.3 |
| melt hp | 3.3 | 5.0 | 6.6 | 6.9 | 3.9 | 3.6 | 4.1 | 3.8 | 2.9 | 2.5 |
| melt hp-d1 | 3.3 | 6.5 | 10.8 | 9.4 | 7.1 | 6.2 | 4.6 | 3.9 | 3.4 | 2.4 |
| Moho ref | 822 | 813 | 863 | 888 | 839 | 792 | 776 | 763 | 773 | 767 |
| Moho hp | 853 | 845 | 872 | 903 | 866 | 845 | 851 | 806 | 809 | 800 |
| Moho hp-d1 | 872 | 893 | 961 | 994 | 982 | 967 | 931 | 901 | 877 | 844 |
| Moho hp-lat | 823 | 827 | 874 | 876 | 823 | 784 | 762 | 739 | 719 | 720 |

Early phase (hp-early vs ref-early, 25 Myr snapshots, `tables.md`): Moho of continental crust
797/853/848/845/847/872 °C at 50–300 Myr against 780/822/818/813/837/863; felsic melt
2.9/5.1/4.7/5.5/6.0/7.6 against 2.3/4.4/5.6/4.9/8.2/9.2 Gt/yr; the top layer holds 0.95 of the
felsic heat at the start (#263's profile 0.99), 0.74 at 300 Myr (0.83); the melt carries
1.8–2.0× the heat per mass of new crust.

## 4. Findings

1. **Migration works as intended and is sizeable.** With the same representation, moving the
   elements with the melt cools the continental Moho by 65 K (latent heat another 23 K), thick
   crust by ~80 K, and halves the bottom layer's heat production. The melt carries 2.3× the heat
   per mass of new felsic crust (classical D = 0.1: 3.0×); the bottom layer ends at 0.33 µW/m³,
   the top layer at 1.42 (ratio 4.6) — compare Rudnick & Gao's today 1.65 upper vs ~0.2 lower
   crust (whose lower crust is also more mafic). Differentiation now *emerges*: the melting
   columns stratify their heat, and the more so the hotter they melt (UHT partition).
2. **But #281's fixed profile was already "perfectly differentiated".** #263's exponential
   puts the felsic heat into the top ~10 km of every column whatever its layers hold (top/bottom
   ratio 31). With per-layer heat, felsic material that tectonics buries — underthrust and
   stacked crust at the base, mixing by relative depth, restite-rich lower layers — keeps its
   heat at depth. Without migration (hp-d1) the column homogenises (ratio 1.9) and the Moho is
   **+132 K** warmer than #281. Migration takes back two thirds of that: **hp is +45 K warmer
   than #281** (830 vs 785 °C; MW 0.13, paired 0.078, not significant), thick crust +109 K
   (MW 0.021, not Holm-significant). The lower crust is not cooled below #281's level; it is
   brought back near it by a physical process instead of an assumed profile.
3. **The melt pulse is unchanged in kind.** Felsic melt 3.4 Gt/yr (ref 2.9, n.s.), peak
   6.9 Gt/yr at 300–400 Myr (ref 8.2), a longer tail at 600–800 Myr (3.6–4.1 vs 2.2–3.4).
   The pulse is set by fertility and thickness (#270, #281); migration makes it smaller and
   longer, not absent.
4. **Latent heat is a real buffer** (−23 to −27 K at 500–1000 Myr), larger than the plan's
   estimate of a few K: columns that keep melting stay below their steady temperature by the
   heat the melt carries up each step (it is the advected heat of the melt, in effect).
5. **The partition is not critical in direction, but in size.** The classical view (all
   D = 0.1, hp-inc) cools 34 K more than hp (796 °C, at #281's level); the HT retention of Th
   keeps hp warmer. Smye & Kelemen's data favour hp's values for metasediments.
6. **Nothing else changes significantly:** foundering, tonalite, volume, felsic fraction,
   restite share, thickness distribution, land, sea level, T_p (+4 K n.s.); the mantle holds
   0.5 TW more (Holm-significant: eroded enriched top-layer material, see caveats); ledger
   and carbon closure as before; continental surface heat flow 79 vs 81 mW/m² (n.s.).
7. **Runtime:** +8.6% locally (seed 0, 100 Myr, side by side: 131.7 vs 121.6 s); GitHub
   1808 s vs 1733 (hp-d1), noisy.

## 5. Caveats

- **Sediment has no element state.** Erosion removes the top layer's (enriched: 1.17× new
  crust per felsic mass) elements exactly, but sediment carries none; the planet's complement
  books them in the mantle until metasediment returns at the epoch's composition. Result: the
  crust holds 0.95 of its felsic mass's inventory, the mantle +0.5 TW. Real sediment is
  HPE-rich (Reimink & Smye 2024). An element state for sediment would touch the whole sediment
  routing (follow-up).
- **Ward's merge criterion ignores the heat.** Layers merge by felsic and restite similarity;
  a heat-rich and a heat-poor layer of similar composition merge and homogenise. Adding the
  element concentrations to the criterion would keep more stratification (cooler), but would
  break the bit-for-bit switch (follow-up option).
- **Partition data are mostly metapelites** (monazite controls Th); Archean TTG crust has
  allanite/titanite hosts and less documented HT behaviour. hp-inc brackets the strong end.
  D_K = 0.5 is the weakest constraint (0.2–1).
- The within-layer exponential is an assumption for the unresolved upward concentration; with
  uniform layers the Moho would be ~70 K warmer at the start (plan derivation).
- Grid: Moho values are means over ~110 km cells; > 50 km crust is ~0.7% of the cells; layer
  temperatures are at their middle on a linear geotherm. E per layer is not exercised within
  1000 Myr (E constant until 1200 Myr); unit-tested.
